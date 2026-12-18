use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
pub struct WavMetadata {
    pub channels: u16,
    pub sample_rate_hz: u32,
    pub bit_depth: u16,
    pub frames: u64,
    pub duration_seconds: f64,
    pub constant_pcm: bool,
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
                "unsupported WAV encoding code {code}; only PCM is supported"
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

pub fn inspect_wav(path: impl AsRef<Path>) -> Result<WavMetadata, WavError> {
    let mut file = File::open(path)?;
    inspect_reader(&mut file)
}

fn inspect_reader(reader: &mut (impl Read + Seek)) -> Result<WavMetadata, WavError> {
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

    let mut format: Option<(u16, u16, u32, u32, u16)> = None;
    let mut data_chunk: Option<(u64, u64)> = None;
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
                if chunk_size < 16 {
                    return Err(WavError::InvalidFormat(
                        "fmt chunk is shorter than 16 bytes",
                    ));
                }
                let mut bytes = [0_u8; 16];
                reader.read_exact(&mut bytes)?;
                let encoding = u16::from_le_bytes([bytes[0], bytes[1]]);
                if encoding != 1 {
                    return Err(WavError::UnsupportedEncoding(encoding));
                }
                format = Some((
                    u16::from_le_bytes([bytes[2], bytes[3]]),
                    u16::from_le_bytes([bytes[14], bytes[15]]),
                    u32::from_le_bytes(bytes[4..8].try_into().expect("fixed slice")),
                    u32::from_le_bytes(bytes[8..12].try_into().expect("fixed slice")),
                    u16::from_le_bytes([bytes[12], bytes[13]]),
                ));
            }
            b"data" => {
                if data_chunk.is_some() {
                    return Err(WavError::InvalidFormat(
                        "multiple data chunks are ambiguous",
                    ));
                }
                data_chunk = Some((chunk_start, chunk_size));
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

    let (channels, bit_depth, sample_rate_hz, byte_rate, block_align) =
        format.ok_or(WavError::MissingChunk("fmt"))?;
    let (data_start, data_bytes) = data_chunk.ok_or(WavError::MissingChunk("data"))?;
    if channels == 0 || sample_rate_hz == 0 || block_align == 0 {
        return Err(WavError::InvalidFormat(
            "channels, sample rate, and block alignment must be non-zero",
        ));
    }
    if !matches!(bit_depth, 8 | 16 | 24 | 32) {
        return Err(WavError::InvalidFormat(
            "PCM bit depth must be 8, 16, 24, or 32",
        ));
    }
    let expected_align = channels
        .checked_mul(bit_depth / 8)
        .ok_or(WavError::InvalidFormat("block alignment overflow"))?;
    if block_align != expected_align {
        return Err(WavError::InvalidFormat(
            "block alignment does not match channel count and bit depth",
        ));
    }
    let expected_byte_rate = sample_rate_hz
        .checked_mul(u32::from(block_align))
        .ok_or(WavError::InvalidFormat("byte rate overflow"))?;
    if byte_rate != expected_byte_rate {
        return Err(WavError::InvalidFormat(
            "byte rate does not match sample rate and block alignment",
        ));
    }
    if data_bytes % u64::from(block_align) != 0 {
        return Err(WavError::InvalidFormat(
            "data chunk ends partway through an audio frame",
        ));
    }

    let frames = data_bytes / u64::from(block_align);
    let constant_pcm = if frames < 2 {
        false
    } else {
        reader.seek(SeekFrom::Start(data_start))?;
        let mut first = vec![0_u8; usize::from(block_align)];
        reader.read_exact(&mut first)?;
        let mut frame = vec![0_u8; usize::from(block_align)];
        let mut constant = true;
        for _ in 1..frames {
            reader.read_exact(&mut frame)?;
            if frame != first {
                constant = false;
                break;
            }
        }
        constant
    };
    Ok(WavMetadata {
        channels,
        sample_rate_hz,
        bit_depth,
        frames,
        duration_seconds: frames as f64 / f64::from(sample_rate_hz),
        constant_pcm,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn wav_with(
        format: u16,
        channels: u16,
        sample_rate: u32,
        bits: u16,
        align: u16,
        data: &[u8],
    ) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"RIFF");
        let riff_size = 4_u32 + 8 + 16 + 8 + u32::try_from(data.len() + data.len() % 2).unwrap();
        bytes.extend_from_slice(&riff_size.to_le_bytes());
        bytes.extend_from_slice(b"WAVEfmt ");
        bytes.extend_from_slice(&16_u32.to_le_bytes());
        bytes.extend_from_slice(&format.to_le_bytes());
        bytes.extend_from_slice(&channels.to_le_bytes());
        bytes.extend_from_slice(&sample_rate.to_le_bytes());
        bytes.extend_from_slice(&(sample_rate * u32::from(align)).to_le_bytes());
        bytes.extend_from_slice(&align.to_le_bytes());
        bytes.extend_from_slice(&bits.to_le_bytes());
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&u32::try_from(data.len()).unwrap().to_le_bytes());
        bytes.extend_from_slice(data);
        if data.len() % 2 == 1 {
            bytes.push(0);
        }
        bytes
    }

    #[test]
    fn inspects_pcm_metadata_and_detects_constant_frames() {
        let mut reader = Cursor::new(wav_with(1, 2, 48_000, 16, 4, &[0; 480]));
        let metadata = inspect_reader(&mut reader).unwrap();
        assert_eq!(metadata.channels, 2);
        assert_eq!(metadata.frames, 120);
        assert_eq!(metadata.duration_seconds, 0.0025);
        assert!(metadata.constant_pcm);
    }

    #[test]
    fn does_not_flag_varying_pcm_frames_as_constant() {
        let mut reader = Cursor::new(wav_with(1, 1, 8_000, 16, 2, &[0, 0, 1, 0]));
        let metadata = inspect_reader(&mut reader).unwrap();
        assert_eq!(metadata.frames, 2);
        assert!(!metadata.constant_pcm);
    }

    #[test]
    fn rejects_non_pcm_encoding() {
        let mut reader = Cursor::new(wav_with(3, 1, 8_000, 16, 2, &[0; 2]));
        assert_eq!(
            inspect_reader(&mut reader),
            Err(WavError::UnsupportedEncoding(3))
        );
    }

    #[test]
    fn rejects_partial_frames() {
        let mut reader = Cursor::new(wav_with(1, 2, 48_000, 16, 4, &[0; 3]));
        assert_eq!(
            inspect_reader(&mut reader),
            Err(WavError::InvalidFormat(
                "data chunk ends partway through an audio frame"
            ))
        );
    }
}
