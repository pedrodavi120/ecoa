use std::fs::File;
use std::io::{self, BufReader, Read, Seek, SeekFrom};
use std::path::Path;

use crate::signal::{SignalAnalyzer, SignalMetrics};

const IO_BUFFER_BYTES: usize = 64 * 1024;
const MAX_METADATA_INSPECT_BYTES: u64 = 64 * 1024;

const KSDATAFORMAT_SUBTYPE_PCM: [u8; 16] = [
    0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x80, 0x00, 0x00, 0xAA, 0x00, 0x38, 0x9B, 0x71,
];
const KSDATAFORMAT_SUBTYPE_IEEE_FLOAT: [u8; 16] = [
    0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10, 0x00, 0x80, 0x00, 0x00, 0xAA, 0x00, 0x38, 0x9B, 0x71,
];

const GUANO_LOCATION_MARKERS: &[&[u8]] = &[
    b"loc position:",
    b"loc elevation:",
    b"gps:",
    b"latitude:",
    b"longitude:",
];
const INFO_LOCATION_MARKERS: &[&[u8]] = &[b"gps", b"lat", b"lon", b"location:"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WavEncoding {
    PcmInt,
    IeeeFloat,
}

impl WavEncoding {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PcmInt => "pcm_int",
            Self::IeeeFloat => "ieee_float",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MetadataPresence {
    pub has_guano: bool,
    pub has_bext: bool,
    pub has_list_info: bool,
    pub location_metadata_detected: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WavMetadata {
    pub encoding: WavEncoding,
    pub channels: u16,
    pub sample_rate_hz: u32,
    pub bit_depth: u16,
    pub valid_bits_per_sample: u16,
    pub frames: u64,
    pub duration_seconds: f64,
    pub constant_pcm: bool,
    pub signal: SignalMetrics,
    pub metadata: MetadataPresence,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WavError {
    InvalidContainer(&'static str),
    UnsupportedEncoding(u16),
    InvalidFormat(&'static str),
    MissingChunk(&'static str),
    Io(String),
}

impl std::fmt::Display for WavError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidContainer(reason) => write!(f, "invalid RIFF/WAVE container: {reason}"),
            Self::UnsupportedEncoding(code) => write!(
                f,
                "unsupported WAV encoding code {code}; only integer PCM, IEEE float, and extensible PCM/float are supported"
            ),
            Self::InvalidFormat(reason) => write!(f, "invalid WAV format: {reason}"),
            Self::MissingChunk(name) => write!(f, "required WAV chunk is missing: {name}"),
            Self::Io(reason) => write!(f, "I/O error: {reason}"),
        }
    }
}

impl std::error::Error for WavError {}

impl From<io::Error> for WavError {
    fn from(error: io::Error) -> Self {
        Self::Io(error.to_string())
    }
}

struct ParsedFormat {
    encoding: WavEncoding,
    channels: u16,
    bit_depth: u16,
    valid_bits_per_sample: u16,
    sample_rate_hz: u32,
    byte_rate: u32,
    block_align: u16,
}

pub fn inspect_wav(path: impl AsRef<Path>) -> Result<WavMetadata, WavError> {
    let file = File::open(path)?;
    let mut reader = BufReader::with_capacity(IO_BUFFER_BYTES, file);
    inspect_reader(&mut reader)
}

pub fn inspect_reader(reader: &mut (impl Read + Seek)) -> Result<WavMetadata, WavError> {
    let mut header = [0_u8; 12];
    reader.read_exact(&mut header)?;
    if &header[0..4] != b"RIFF" || &header[8..12] != b"WAVE" {
        return Err(WavError::InvalidContainer(
            "expected RIFF and WAVE identifiers",
        ));
    }
    let riff_end = u64::from(u32::from_le_bytes(
        header[4..8].try_into().expect("fixed slice"),
    )) + 8;
    let file_end = reader.seek(SeekFrom::End(0))?;
    if riff_end > file_end || riff_end < 12 {
        return Err(WavError::InvalidContainer(
            "declared size exceeds file bounds",
        ));
    }
    reader.seek(SeekFrom::Start(12))?;

    let mut format: Option<ParsedFormat> = None;
    let mut data_chunk: Option<(u64, u64)> = None;
    let mut meta_presence = MetadataPresence::default();

    while reader.stream_position()? + 8 <= riff_end {
        let mut chunk_header = [0_u8; 8];
        reader.read_exact(&mut chunk_header)?;
        let chunk_size = u64::from(u32::from_le_bytes(
            chunk_header[4..8].try_into().expect("fixed slice"),
        ));
        let chunk_start = reader.stream_position()?;
        let chunk_end = chunk_start
            .checked_add(chunk_size)
            .ok_or(WavError::InvalidContainer("chunk size overflow"))?;
        if chunk_end > riff_end {
            return Err(WavError::InvalidContainer(
                "chunk exceeds declared RIFF bounds",
            ));
        }

        match &chunk_header[0..4] {
            b"fmt " => {
                if format.is_some() {
                    return Err(WavError::InvalidFormat("multiple fmt chunks are ambiguous"));
                }
                format = Some(parse_fmt_chunk(reader, chunk_size)?);
            }
            b"data" => {
                if data_chunk.is_some() {
                    return Err(WavError::InvalidFormat(
                        "multiple data chunks are ambiguous",
                    ));
                }
                data_chunk = Some((chunk_start, chunk_size));
            }
            b"guan" => {
                meta_presence.has_guano = true;
                if chunk_contains_any_ascii_ci(reader, chunk_size, GUANO_LOCATION_MARKERS)? {
                    meta_presence.location_metadata_detected = true;
                }
            }
            b"bext" => {
                meta_presence.has_bext = true;
            }
            b"LIST" if chunk_size >= 4 => {
                let mut list_type = [0_u8; 4];
                reader.read_exact(&mut list_type)?;
                if &list_type == b"INFO" {
                    meta_presence.has_list_info = true;
                    if chunk_contains_any_ascii_ci(reader, chunk_size - 4, INFO_LOCATION_MARKERS)? {
                        meta_presence.location_metadata_detected = true;
                    }
                }
            }
            _ => {}
        }

        let padded_end = chunk_end + (chunk_size & 1);
        if padded_end > riff_end {
            return Err(WavError::InvalidContainer("missing RIFF padding byte"));
        }
        reader.seek(SeekFrom::Start(padded_end))?;
    }
    if reader.stream_position()? != riff_end {
        return Err(WavError::InvalidContainer(
            "trailing bytes do not form a complete chunk header",
        ));
    }

    let fmt = format.ok_or(WavError::MissingChunk("fmt"))?;
    let (data_start, data_bytes) = data_chunk.ok_or(WavError::MissingChunk("data"))?;
    validate_format(&fmt)?;

    let block_align_u64 = u64::from(fmt.block_align);
    if data_bytes % block_align_u64 != 0 {
        return Err(WavError::InvalidFormat(
            "data chunk ends partway through an audio frame",
        ));
    }

    let frames = data_bytes / block_align_u64;
    let signal = if frames == 0 {
        SignalMetrics::default()
    } else {
        reader.seek(SeekFrom::Start(data_start))?;
        let mut analyzer = SignalAnalyzer::new(
            fmt.encoding,
            fmt.channels,
            fmt.sample_rate_hz,
            fmt.bit_depth,
            fmt.block_align,
        );
        let align = usize::from(fmt.block_align);
        let buf_len = (IO_BUFFER_BYTES / align).max(1) * align;
        let mut buffer = vec![0_u8; buf_len];
        let mut remaining = data_bytes;
        while remaining > 0 {
            let to_read = remaining.min(buffer.len() as u64) as usize;
            reader.read_exact(&mut buffer[..to_read])?;
            analyzer.push_chunk(&buffer[..to_read]);
            remaining -= to_read as u64;
        }
        analyzer.finish()
    };

    Ok(WavMetadata {
        encoding: fmt.encoding,
        channels: fmt.channels,
        sample_rate_hz: fmt.sample_rate_hz,
        bit_depth: fmt.bit_depth,
        valid_bits_per_sample: fmt.valid_bits_per_sample,
        frames,
        duration_seconds: frames as f64 / f64::from(fmt.sample_rate_hz),
        constant_pcm: signal.constant_pcm,
        signal,
        metadata: meta_presence,
    })
}

fn parse_fmt_chunk(reader: &mut impl Read, chunk_size: u64) -> Result<ParsedFormat, WavError> {
    if chunk_size < 16 {
        return Err(WavError::InvalidFormat(
            "fmt chunk is shorter than 16 bytes",
        ));
    }
    let mut base = [0_u8; 16];
    reader.read_exact(&mut base)?;
    let format_tag = u16::from_le_bytes([base[0], base[1]]);
    let channels = u16::from_le_bytes([base[2], base[3]]);
    let sample_rate_hz = u32::from_le_bytes(base[4..8].try_into().expect("fixed slice"));
    let byte_rate = u32::from_le_bytes(base[8..12].try_into().expect("fixed slice"));
    let block_align = u16::from_le_bytes([base[12], base[13]]);
    let bit_depth = u16::from_le_bytes([base[14], base[15]]);

    let (encoding, valid_bits_per_sample) = match format_tag {
        1 => (WavEncoding::PcmInt, bit_depth),
        3 => (WavEncoding::IeeeFloat, bit_depth),
        0xFFFE => {
            if chunk_size < 40 {
                return Err(WavError::InvalidFormat(
                    "WAVE_FORMAT_EXTENSIBLE fmt chunk is shorter than 40 bytes",
                ));
            }
            let mut ext = [0_u8; 24];
            reader.read_exact(&mut ext)?;
            let cb_size = u16::from_le_bytes([ext[0], ext[1]]);
            if cb_size < 22 {
                return Err(WavError::InvalidFormat(
                    "WAVE_FORMAT_EXTENSIBLE cbSize must be at least 22 bytes",
                ));
            }
            let valid_bits = u16::from_le_bytes([ext[2], ext[3]]);
            let subformat: [u8; 16] = ext[8..24].try_into().expect("fixed slice");
            let enc = if subformat == KSDATAFORMAT_SUBTYPE_PCM {
                WavEncoding::PcmInt
            } else if subformat == KSDATAFORMAT_SUBTYPE_IEEE_FLOAT {
                WavEncoding::IeeeFloat
            } else {
                return Err(WavError::UnsupportedEncoding(format_tag));
            };
            (enc, valid_bits)
        }
        other => return Err(WavError::UnsupportedEncoding(other)),
    };

    Ok(ParsedFormat {
        encoding,
        channels,
        bit_depth,
        valid_bits_per_sample,
        sample_rate_hz,
        byte_rate,
        block_align,
    })
}

fn validate_format(fmt: &ParsedFormat) -> Result<(), WavError> {
    if fmt.channels == 0 || fmt.sample_rate_hz == 0 || fmt.block_align == 0 {
        return Err(WavError::InvalidFormat(
            "channels, sample rate, and block alignment must be non-zero",
        ));
    }
    match fmt.encoding {
        WavEncoding::PcmInt => {
            if !matches!(fmt.bit_depth, 8 | 16 | 24 | 32) {
                return Err(WavError::InvalidFormat(
                    "PCM bit depth must be 8, 16, 24, or 32",
                ));
            }
        }
        WavEncoding::IeeeFloat => {
            if !matches!(fmt.bit_depth, 32 | 64) {
                return Err(WavError::InvalidFormat(
                    "IEEE float bit depth must be 32 or 64",
                ));
            }
        }
    }
    if fmt.valid_bits_per_sample == 0 || fmt.valid_bits_per_sample > fmt.bit_depth {
        return Err(WavError::InvalidFormat(
            "valid_bits_per_sample must be between 1 and bit depth",
        ));
    }
    let expected_align = fmt
        .channels
        .checked_mul(fmt.bit_depth / 8)
        .ok_or(WavError::InvalidFormat("block alignment overflow"))?;
    if fmt.block_align != expected_align {
        return Err(WavError::InvalidFormat(
            "block alignment does not match channel count and bit depth",
        ));
    }
    let expected_byte_rate = fmt
        .sample_rate_hz
        .checked_mul(u32::from(fmt.block_align))
        .ok_or(WavError::InvalidFormat("byte rate overflow"))?;
    if fmt.byte_rate != expected_byte_rate {
        return Err(WavError::InvalidFormat(
            "byte rate does not match sample rate and block alignment",
        ));
    }
    Ok(())
}

fn chunk_contains_any_ascii_ci(
    reader: &mut impl Read,
    chunk_size: u64,
    needles: &[&[u8]],
) -> io::Result<bool> {
    let to_read = chunk_size.min(MAX_METADATA_INSPECT_BYTES) as usize;
    let mut buf = vec![0_u8; to_read];
    reader.read_exact(&mut buf)?;
    for byte in &mut buf {
        byte.make_ascii_lowercase();
    }
    Ok(needles
        .iter()
        .any(|needle| buf.windows(needle.len()).any(|window| window == *needle)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn build_wav(fmt_payload: &[u8], extra_chunks: &[(&[u8; 4], &[u8])], data: &[u8]) -> Vec<u8> {
        let mut body = Vec::new();
        body.extend_from_slice(b"WAVE");
        body.extend_from_slice(b"fmt ");
        body.extend_from_slice(&u32::try_from(fmt_payload.len()).unwrap().to_le_bytes());
        body.extend_from_slice(fmt_payload);
        if fmt_payload.len() % 2 == 1 {
            body.push(0);
        }
        for (id, payload) in extra_chunks {
            body.extend_from_slice(*id);
            body.extend_from_slice(&u32::try_from(payload.len()).unwrap().to_le_bytes());
            body.extend_from_slice(payload);
            if payload.len() % 2 == 1 {
                body.push(0);
            }
        }
        body.extend_from_slice(b"data");
        body.extend_from_slice(&u32::try_from(data.len()).unwrap().to_le_bytes());
        body.extend_from_slice(data);
        if data.len() % 2 == 1 {
            body.push(0);
        }
        let mut bytes = Vec::with_capacity(8 + body.len());
        bytes.extend_from_slice(b"RIFF");
        bytes.extend_from_slice(&u32::try_from(body.len()).unwrap().to_le_bytes());
        bytes.extend_from_slice(&body);
        bytes
    }

    fn standard_fmt(
        format: u16,
        channels: u16,
        sample_rate: u32,
        bits: u16,
        align: u16,
    ) -> Vec<u8> {
        let mut fmt = Vec::with_capacity(16);
        fmt.extend_from_slice(&format.to_le_bytes());
        fmt.extend_from_slice(&channels.to_le_bytes());
        fmt.extend_from_slice(&sample_rate.to_le_bytes());
        fmt.extend_from_slice(&(sample_rate * u32::from(align)).to_le_bytes());
        fmt.extend_from_slice(&align.to_le_bytes());
        fmt.extend_from_slice(&bits.to_le_bytes());
        fmt
    }

    fn extensible_fmt(
        channels: u16,
        sample_rate: u32,
        bits: u16,
        valid_bits: u16,
        subformat: [u8; 16],
    ) -> Vec<u8> {
        let align = channels * (bits / 8);
        let mut fmt = standard_fmt(0xFFFE, channels, sample_rate, bits, align);
        fmt.extend_from_slice(&22_u16.to_le_bytes()); // cbSize
        fmt.extend_from_slice(&valid_bits.to_le_bytes());
        fmt.extend_from_slice(&0_u32.to_le_bytes()); // dwChannelMask
        fmt.extend_from_slice(&subformat);
        fmt
    }

    #[test]
    fn inspects_pcm_metadata_and_detects_constant_frames() {
        let fmt = standard_fmt(1, 2, 48_000, 16, 4);
        let mut reader = Cursor::new(build_wav(&fmt, &[], &[0; 480]));
        let metadata = inspect_reader(&mut reader).unwrap();
        assert_eq!(metadata.encoding, WavEncoding::PcmInt);
        assert_eq!(metadata.channels, 2);
        assert_eq!(metadata.frames, 120);
        assert_eq!(metadata.duration_seconds, 0.0025);
        assert!(metadata.constant_pcm);
    }

    #[test]
    fn does_not_flag_varying_pcm_frames_as_constant() {
        let fmt = standard_fmt(1, 1, 8_000, 16, 2);
        let mut reader = Cursor::new(build_wav(&fmt, &[], &[0, 0, 1, 0]));
        let metadata = inspect_reader(&mut reader).unwrap();
        assert_eq!(metadata.frames, 2);
        assert!(!metadata.constant_pcm);
    }

    #[test]
    fn supports_pcm_8_24_and_32_bit() {
        let fmt8 = standard_fmt(1, 1, 8_000, 8, 1);
        let m8 = inspect_reader(&mut Cursor::new(build_wav(&fmt8, &[], &[128, 160]))).unwrap();
        assert_eq!(m8.bit_depth, 8);
        assert_eq!(m8.frames, 2);

        let fmt24 = standard_fmt(1, 1, 16_000, 24, 3);
        let m24 = inspect_reader(&mut Cursor::new(build_wav(
            &fmt24,
            &[],
            &[0, 0, 0, 0, 0, 0x40],
        )))
        .unwrap();
        assert_eq!(m24.bit_depth, 24);
        assert_eq!(m24.frames, 2);

        let fmt32 = standard_fmt(1, 1, 48_000, 32, 4);
        let mut data32 = Vec::new();
        data32.extend_from_slice(&0_i32.to_le_bytes());
        data32.extend_from_slice(&(i32::MAX / 2).to_le_bytes());
        let m32 = inspect_reader(&mut Cursor::new(build_wav(&fmt32, &[], &data32))).unwrap();
        assert_eq!(m32.bit_depth, 32);
        assert_eq!(m32.frames, 2);
    }

    #[test]
    fn supports_ieee_float_32_and_64_bit() {
        let fmt32 = standard_fmt(3, 1, 16_000, 32, 4);
        let mut data32 = Vec::new();
        for s in [0.0_f32, 0.5_f32, -0.5_f32] {
            data32.extend_from_slice(&s.to_le_bytes());
        }
        let m32 = inspect_reader(&mut Cursor::new(build_wav(&fmt32, &[], &data32))).unwrap();
        assert_eq!(m32.encoding, WavEncoding::IeeeFloat);
        assert_eq!(m32.bit_depth, 32);
        assert_eq!(m32.frames, 3);
        assert!(!m32.constant_pcm);

        let fmt64 = standard_fmt(3, 1, 16_000, 64, 8);
        let mut data64 = Vec::new();
        for s in [0.0_f64, 0.25_f64] {
            data64.extend_from_slice(&s.to_le_bytes());
        }
        let m64 = inspect_reader(&mut Cursor::new(build_wav(&fmt64, &[], &data64))).unwrap();
        assert_eq!(m64.encoding, WavEncoding::IeeeFloat);
        assert_eq!(m64.bit_depth, 64);
        assert_eq!(m64.frames, 2);
    }

    #[test]
    fn supports_wave_format_extensible_pcm_and_float() {
        let fmt_pcm = extensible_fmt(1, 48_000, 24, 24, KSDATAFORMAT_SUBTYPE_PCM);
        let m_pcm = inspect_reader(&mut Cursor::new(build_wav(
            &fmt_pcm,
            &[],
            &[0, 0, 0, 1, 0, 0x20],
        )))
        .unwrap();
        assert_eq!(m_pcm.encoding, WavEncoding::PcmInt);
        assert_eq!(m_pcm.bit_depth, 24);
        assert_eq!(m_pcm.valid_bits_per_sample, 24);

        let fmt_flt = extensible_fmt(1, 48_000, 32, 32, KSDATAFORMAT_SUBTYPE_IEEE_FLOAT);
        let mut data = Vec::new();
        data.extend_from_slice(&0.0_f32.to_le_bytes());
        data.extend_from_slice(&0.25_f32.to_le_bytes());
        let m_flt = inspect_reader(&mut Cursor::new(build_wav(&fmt_flt, &[], &data))).unwrap();
        assert_eq!(m_flt.encoding, WavEncoding::IeeeFloat);
        assert_eq!(m_flt.bit_depth, 32);
    }

    #[test]
    fn rejects_unsupported_encoding_and_partial_frames() {
        let fmt_adpcm = standard_fmt(2, 1, 8_000, 16, 2);
        assert_eq!(
            inspect_reader(&mut Cursor::new(build_wav(&fmt_adpcm, &[], &[0; 2]))),
            Err(WavError::UnsupportedEncoding(2))
        );

        let fmt_bad_ext = extensible_fmt(1, 16_000, 16, 16, [0x99; 16]);
        assert_eq!(
            inspect_reader(&mut Cursor::new(build_wav(&fmt_bad_ext, &[], &[0; 4]))),
            Err(WavError::UnsupportedEncoding(0xFFFE))
        );

        let fmt_partial = standard_fmt(1, 2, 48_000, 16, 4);
        assert_eq!(
            inspect_reader(&mut Cursor::new(build_wav(&fmt_partial, &[], &[0; 3]))),
            Err(WavError::InvalidFormat(
                "data chunk ends partway through an audio frame"
            ))
        );
    }

    #[test]
    fn rejects_invalid_valid_bits_and_truncated_chunk() {
        let fmt_bad_valid = extensible_fmt(1, 16_000, 16, 24, KSDATAFORMAT_SUBTYPE_PCM);
        assert_eq!(
            inspect_reader(&mut Cursor::new(build_wav(&fmt_bad_valid, &[], &[0; 4]))),
            Err(WavError::InvalidFormat(
                "valid_bits_per_sample must be between 1 and bit depth"
            ))
        );

        let fmt = standard_fmt(1, 1, 8_000, 16, 2);
        let mut truncated = build_wav(&fmt, &[], &[0; 10]);
        truncated.truncate(truncated.len() - 4);
        assert_eq!(
            inspect_reader(&mut Cursor::new(truncated)),
            Err(WavError::InvalidContainer(
                "declared size exceeds file bounds"
            ))
        );
    }

    #[test]
    fn detects_guano_bext_list_info_and_location_markers() {
        let fmt = standard_fmt(1, 1, 16_000, 16, 2);
        let guano = b"GUANO|Version: 1.0\nLoc Position: -5.7945 -35.2110\n";
        let bext = b"synthetic-bext-header";
        let mut list_info = b"INFOICMT".to_vec();
        list_info.extend_from_slice(&12_u32.to_le_bytes());
        list_info.extend_from_slice(b"GPS field 01");
        let metadata = inspect_reader(&mut Cursor::new(build_wav(
            &fmt,
            &[(b"guan", guano), (b"bext", bext), (b"LIST", &list_info)],
            &[0, 0, 1, 0],
        )))
        .unwrap();
        assert!(metadata.metadata.has_guano);
        assert!(metadata.metadata.has_bext);
        assert!(metadata.metadata.has_list_info);
        assert!(metadata.metadata.location_metadata_detected);
    }
}
