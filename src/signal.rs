use std::f64::consts::{FRAC_1_SQRT_2, PI};

use crate::wav::WavEncoding;

const FLOOR_DBFS: f64 = -120.0;
const MIN_AMPLITUDE: f64 = 1e-6;
const CLIP_THRESHOLD: f64 = 0.999;
const MIN_CLIPPED_RUN: u64 = 3;
const HIST_BINS: usize = 121; // -120 dBFS ..= 0 dBFS in 1 dB steps
const ACTIVITY_MARGIN_DB: f64 = 12.0;

#[derive(Debug, Clone, PartialEq)]
pub struct SignalMetrics {
    pub constant_pcm: bool,
    pub dc_offset: f64,
    pub peak_amplitude: f64,
    pub peak_dbfs: f64,
    pub rms_amplitude: f64,
    pub rms_dbfs: f64,
    pub crest_factor_db: f64,
    pub clipped_samples: u64,
    pub clipped_runs: u64,
    pub clipping_ratio: f64,
    pub zero_crossing_rate_hz: f64,
    pub noise_floor_dbfs: f64,
    pub active_level_dbfs: f64,
    pub estimated_snr_db: f64,
    pub activity_ratio: f64,
    pub low_freq_energy_ratio: f64,
    pub insect_band_energy_ratio: f64,
    pub high_freq_energy_ratio: f64,
}

impl Default for SignalMetrics {
    fn default() -> Self {
        Self {
            constant_pcm: false,
            dc_offset: 0.0,
            peak_amplitude: 0.0,
            peak_dbfs: FLOOR_DBFS,
            rms_amplitude: 0.0,
            rms_dbfs: FLOOR_DBFS,
            crest_factor_db: 0.0,
            clipped_samples: 0,
            clipped_runs: 0,
            clipping_ratio: 0.0,
            zero_crossing_rate_hz: 0.0,
            noise_floor_dbfs: FLOOR_DBFS,
            active_level_dbfs: FLOOR_DBFS,
            estimated_snr_db: 0.0,
            activity_ratio: 0.0,
            low_freq_energy_ratio: 0.0,
            insect_band_energy_ratio: 0.0,
            high_freq_energy_ratio: 0.0,
        }
    }
}

#[derive(Debug, Clone)]
struct Biquad {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    z1: f64,
    z2: f64,
}

impl Biquad {
    fn lowpass(cutoff_hz: f64, sample_rate_hz: f64, q: f64) -> Self {
        let omega = 2.0 * PI * cutoff_hz / sample_rate_hz;
        let sin_w = omega.sin();
        let cos_w = omega.cos();
        let alpha = sin_w / (2.0 * q);
        let a0 = 1.0 + alpha;
        Self {
            b0: ((1.0 - cos_w) * 0.5) / a0,
            b1: (1.0 - cos_w) / a0,
            b2: ((1.0 - cos_w) * 0.5) / a0,
            a1: (-2.0 * cos_w) / a0,
            a2: (1.0 - alpha) / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    fn highpass(cutoff_hz: f64, sample_rate_hz: f64, q: f64) -> Self {
        let omega = 2.0 * PI * cutoff_hz / sample_rate_hz;
        let sin_w = omega.sin();
        let cos_w = omega.cos();
        let alpha = sin_w / (2.0 * q);
        let a0 = 1.0 + alpha;
        Self {
            b0: ((1.0 + cos_w) * 0.5) / a0,
            b1: -(1.0 + cos_w) / a0,
            b2: ((1.0 + cos_w) * 0.5) / a0,
            a1: (-2.0 * cos_w) / a0,
            a2: (1.0 - alpha) / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }

    #[inline]
    fn process(&mut self, input: f64) -> f64 {
        let output = self.b0 * input + self.z1;
        self.z1 = self.b1 * input - self.a1 * output + self.z2;
        self.z2 = self.b2 * input - self.a2 * output;
        output
    }
}

pub struct SignalAnalyzer {
    encoding: WavEncoding,
    channels: usize,
    sample_rate_hz: u32,
    bytes_per_sample: usize,
    block_align: usize,
    frames_seen: u64,
    first_frame: Option<Vec<u8>>,
    all_frames_identical: bool,
    sum: f64,
    sum_sq: f64,
    peak: f64,
    clipped_samples: u64,
    clipped_runs: u64,
    current_clip_run: Vec<u64>,
    prev_mono: Option<f64>,
    zero_crossings: u64,
    window_frames: u64,
    win_count: u64,
    win_sum_sq: f64,
    level_hist: [u64; HIST_BINS],
    total_windows: u64,
    dc_r: f64,
    dc_prev_x: f64,
    dc_prev_y: f64,
    lp_100: Option<Biquad>,
    hp_8000: Option<Biquad>,
    total_ac_energy: f64,
    low_energy: f64,
    high_energy: f64,
}

impl SignalAnalyzer {
    pub fn new(
        encoding: WavEncoding,
        channels: u16,
        sample_rate_hz: u32,
        bit_depth: u16,
        block_align: u16,
    ) -> Self {
        let ch = usize::from(channels);
        let sr = f64::from(sample_rate_hz);
        let lp_100 = if sample_rate_hz > 200 {
            Some(Biquad::lowpass(100.0, sr, FRAC_1_SQRT_2))
        } else {
            None
        };
        let hp_8000 = if sample_rate_hz > 16_000 {
            Some(Biquad::highpass(8_000.0, sr, FRAC_1_SQRT_2))
        } else {
            None
        };
        let dc_r = (-2.0 * PI * 5.0 / sr).exp().clamp(0.9, 0.9999);
        Self {
            encoding,
            channels: ch,
            sample_rate_hz,
            bytes_per_sample: usize::from(bit_depth / 8),
            block_align: usize::from(block_align),
            frames_seen: 0,
            first_frame: None,
            all_frames_identical: true,
            sum: 0.0,
            sum_sq: 0.0,
            peak: 0.0,
            clipped_samples: 0,
            clipped_runs: 0,
            current_clip_run: vec![0_u64; ch],
            prev_mono: None,
            zero_crossings: 0,
            window_frames: u64::from((sample_rate_hz / 50).max(1)),
            win_count: 0,
            win_sum_sq: 0.0,
            level_hist: [0_u64; HIST_BINS],
            total_windows: 0,
            dc_r,
            dc_prev_x: 0.0,
            dc_prev_y: 0.0,
            lp_100,
            hp_8000,
            total_ac_energy: 0.0,
            low_energy: 0.0,
            high_energy: 0.0,
        }
    }

    pub fn push_chunk(&mut self, bytes: &[u8]) {
        for frame in bytes.chunks_exact(self.block_align) {
            self.push_frame(frame);
        }
    }

    fn push_frame(&mut self, frame: &[u8]) {
        match &self.first_frame {
            None => self.first_frame = Some(frame.to_vec()),
            Some(first) if self.all_frames_identical && frame != first.as_slice() => {
                self.all_frames_identical = false;
            }
            _ => {}
        }

        let mut mono_sum = 0.0;
        for ch in 0..self.channels {
            let start = ch * self.bytes_per_sample;
            let sample_bytes = &frame[start..start + self.bytes_per_sample];
            let (sample, is_clipped) = decode_sample(self.encoding, sample_bytes);

            self.sum += sample;
            self.sum_sq += sample * sample;
            let abs = sample.abs();
            if abs > self.peak {
                self.peak = abs;
            }
            if is_clipped {
                self.clipped_samples += 1;
                self.current_clip_run[ch] += 1;
                if self.current_clip_run[ch] == MIN_CLIPPED_RUN {
                    self.clipped_runs += 1;
                }
            } else {
                self.current_clip_run[ch] = 0;
            }
            mono_sum += sample;
        }

        let mono = mono_sum / self.channels as f64;
        if let Some(prev) = self.prev_mono {
            if (prev < 0.0 && mono >= 0.0) || (prev >= 0.0 && mono < 0.0) {
                self.zero_crossings += 1;
            }
        }
        self.prev_mono = Some(mono);

        self.win_sum_sq += mono * mono;
        self.win_count += 1;
        if self.win_count == self.window_frames {
            self.flush_window();
        }

        let ac = mono - self.dc_prev_x + self.dc_r * self.dc_prev_y;
        self.dc_prev_x = mono;
        self.dc_prev_y = ac;
        self.total_ac_energy += ac * ac;
        if let Some(lp) = &mut self.lp_100 {
            let low = lp.process(ac);
            self.low_energy += low * low;
        } else {
            self.low_energy += ac * ac;
        }
        if let Some(hp) = &mut self.hp_8000 {
            let high = hp.process(ac);
            self.high_energy += high * high;
        }

        self.frames_seen += 1;
    }

    fn flush_window(&mut self) {
        if self.win_count == 0 {
            return;
        }
        let rms = (self.win_sum_sq / self.win_count as f64).sqrt();
        let db = amplitude_to_dbfs(rms);
        let bin = (db - FLOOR_DBFS).round().clamp(0.0, (HIST_BINS - 1) as f64) as usize;
        self.level_hist[bin] += 1;
        self.total_windows += 1;
        self.win_sum_sq = 0.0;
        self.win_count = 0;
    }

    pub fn finish(mut self) -> SignalMetrics {
        if self.frames_seen == 0 {
            return SignalMetrics::default();
        }
        if self.total_windows == 0 && self.win_count > 0 {
            self.flush_window();
        }

        let total_samples = self.frames_seen * self.channels as u64;
        let total_samples_f = total_samples as f64;
        let duration_seconds = self.frames_seen as f64 / f64::from(self.sample_rate_hz);

        let constant_pcm = self.frames_seen >= 2 && self.all_frames_identical;
        let dc_offset = sanitize_finite(self.sum / total_samples_f);
        let peak_amplitude = sanitize_finite(self.peak);
        let peak_dbfs = amplitude_to_dbfs(peak_amplitude);
        let rms_amplitude = sanitize_finite((self.sum_sq / total_samples_f).sqrt());
        let rms_dbfs = amplitude_to_dbfs(rms_amplitude);
        let crest_factor_db = if rms_amplitude <= MIN_AMPLITUDE || peak_amplitude <= MIN_AMPLITUDE {
            0.0
        } else {
            sanitize_finite((peak_dbfs - rms_dbfs).max(0.0))
        };
        let clipping_ratio = sanitize_finite(self.clipped_samples as f64 / total_samples_f);
        let zero_crossing_rate_hz = if duration_seconds > 0.0 {
            sanitize_finite(self.zero_crossings as f64 / duration_seconds)
        } else {
            0.0
        };

        let (noise_floor_dbfs, active_level_dbfs, estimated_snr_db, activity_ratio) =
            if self.total_windows == 0 {
                (FLOOR_DBFS, FLOOR_DBFS, 0.0, 0.0)
            } else {
                let p20 = percentile_dbfs(&self.level_hist, self.total_windows, 0.20);
                let p95 = percentile_dbfs(&self.level_hist, self.total_windows, 0.95);
                let snr = (p95 - p20).max(0.0);
                let threshold_db = p20 + ACTIVITY_MARGIN_DB;
                let mut active_windows = 0_u64;
                for (bin, &count) in self.level_hist.iter().enumerate() {
                    let bin_db = bin as f64 + FLOOR_DBFS;
                    if bin_db >= threshold_db {
                        active_windows += count;
                    }
                }
                let activity = active_windows as f64 / self.total_windows as f64;
                (p20, p95, snr, sanitize_finite(activity))
            };

        let (low_freq_energy_ratio, insect_band_energy_ratio, high_freq_energy_ratio) =
            if self.total_ac_energy <= 1e-18 || constant_pcm {
                (0.0, 0.0, 0.0)
            } else {
                let mut low = (self.low_energy / self.total_ac_energy).clamp(0.0, 1.0);
                let mut high = (self.high_energy / self.total_ac_energy).clamp(0.0, 1.0);
                let sum = low + high;
                if sum > 1.0 {
                    low /= sum;
                    high /= sum;
                }
                let mid = (1.0 - low - high).max(0.0);
                (
                    sanitize_finite(low),
                    sanitize_finite(mid),
                    sanitize_finite(high),
                )
            };

        SignalMetrics {
            constant_pcm,
            dc_offset,
            peak_amplitude,
            peak_dbfs,
            rms_amplitude,
            rms_dbfs,
            crest_factor_db,
            clipped_samples: self.clipped_samples,
            clipped_runs: self.clipped_runs,
            clipping_ratio,
            zero_crossing_rate_hz,
            noise_floor_dbfs,
            active_level_dbfs,
            estimated_snr_db,
            activity_ratio,
            low_freq_energy_ratio,
            insect_band_energy_ratio,
            high_freq_energy_ratio,
        }
    }
}

#[inline]
fn decode_sample(encoding: WavEncoding, bytes: &[u8]) -> (f64, bool) {
    match (encoding, bytes.len()) {
        (WavEncoding::PcmInt, 1) => {
            let v = bytes[0];
            let s = (f64::from(v) - 128.0) / 128.0;
            let clipped = v == 0 || v == u8::MAX || s.abs() >= CLIP_THRESHOLD;
            (s, clipped)
        }
        (WavEncoding::PcmInt, 2) => {
            let v = i16::from_le_bytes([bytes[0], bytes[1]]);
            let s = (f64::from(v) / 32_768.0).clamp(-1.0, 1.0);
            let clipped = v == i16::MIN || v == i16::MAX || s.abs() >= CLIP_THRESHOLD;
            (s, clipped)
        }
        (WavEncoding::PcmInt, 3) => {
            let raw = i32::from_le_bytes([bytes[0], bytes[1], bytes[2], 0]);
            let v = (raw << 8) >> 8;
            let s = (f64::from(v) / 8_388_608.0).clamp(-1.0, 1.0);
            let clipped = v <= -8_388_608 || v >= 8_388_607 || s.abs() >= CLIP_THRESHOLD;
            (s, clipped)
        }
        (WavEncoding::PcmInt, 4) => {
            let v = i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
            let s = (f64::from(v) / 2_147_483_648.0).clamp(-1.0, 1.0);
            let clipped = v == i32::MIN || v == i32::MAX || s.abs() >= CLIP_THRESHOLD;
            (s, clipped)
        }
        (WavEncoding::IeeeFloat, 4) => {
            let raw = f64::from(f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]));
            if !raw.is_finite() {
                (0.0, true)
            } else {
                let clipped = raw.abs() >= CLIP_THRESHOLD;
                (raw.clamp(-1.0, 1.0), clipped)
            }
        }
        (WavEncoding::IeeeFloat, 8) => {
            let raw = f64::from_le_bytes([
                bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
            ]);
            if !raw.is_finite() {
                (0.0, true)
            } else {
                let clipped = raw.abs() >= CLIP_THRESHOLD;
                (raw.clamp(-1.0, 1.0), clipped)
            }
        }
        _ => (0.0, false),
    }
}

#[inline]
fn amplitude_to_dbfs(amp: f64) -> f64 {
    if !amp.is_finite() || amp <= MIN_AMPLITUDE {
        FLOOR_DBFS
    } else {
        (20.0 * amp.log10()).clamp(FLOOR_DBFS, 0.0)
    }
}

#[inline]
fn sanitize_finite(value: f64) -> f64 {
    if value.is_finite() {
        value
    } else {
        0.0
    }
}

fn percentile_dbfs(hist: &[u64; HIST_BINS], total: u64, p: f64) -> f64 {
    let target = ((total as f64) * p).ceil().max(1.0) as u64;
    let mut cumulative = 0_u64;
    for (bin, &count) in hist.iter().enumerate() {
        cumulative += count;
        if cumulative >= target {
            return bin as f64 + FLOOR_DBFS;
        }
    }
    0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn analyze_i16_mono(sample_rate_hz: u32, samples: &[i16]) -> SignalMetrics {
        let mut analyzer = SignalAnalyzer::new(WavEncoding::PcmInt, 1, sample_rate_hz, 16, 2);
        let mut bytes = Vec::with_capacity(samples.len() * 2);
        for &s in samples {
            bytes.extend_from_slice(&s.to_le_bytes());
        }
        analyzer.push_chunk(&bytes);
        analyzer.finish()
    }

    #[test]
    fn detects_constant_pcm_and_zero_energy_ratios() {
        let samples = vec![0_i16; 1600];
        let metrics = analyze_i16_mono(16_000, &samples);
        assert!(metrics.constant_pcm);
        assert_eq!(metrics.rms_dbfs, FLOOR_DBFS);
        assert_eq!(metrics.crest_factor_db, 0.0);
        assert_eq!(metrics.low_freq_energy_ratio, 0.0);
        assert_eq!(metrics.insect_band_energy_ratio, 0.0);
        assert_eq!(metrics.high_freq_energy_ratio, 0.0);
    }

    #[test]
    fn detects_clipping_runs_and_dc_offset() {
        let mut samples = vec![12_000_i16; 8000];
        for sample in samples.iter_mut().skip(100).take(10) {
            *sample = i16::MAX;
        }
        for sample in samples.iter_mut().skip(500).take(5) {
            *sample = i16::MAX;
        }
        for sample in samples.iter_mut().skip(900).take(4) {
            *sample = i16::MIN;
        }
        let metrics = analyze_i16_mono(16_000, &samples);
        assert!(!metrics.constant_pcm);
        assert!(metrics.dc_offset > 0.35);
        assert_eq!(metrics.clipped_runs, 3);
        assert_eq!(metrics.clipped_samples, 19);
    }

    #[test]
    fn detects_low_frequency_dominated_wind_rumble() {
        let sr = 16_000;
        let len = sr as usize; // 1 second
        let samples: Vec<i16> = (0..len)
            .map(|i| {
                let t = i as f64 / f64::from(sr);
                let s = (2.0 * PI * 40.0 * t).sin() * 0.5;
                (s * 32_767.0) as i16
            })
            .collect();
        let metrics = analyze_i16_mono(sr, &samples);
        assert!(
            metrics.low_freq_energy_ratio > 0.9,
            "expected > 0.9 low freq ratio, got {}",
            metrics.low_freq_energy_ratio
        );
        assert!(metrics.insect_band_energy_ratio < 0.1);
    }

    #[test]
    fn characterizes_insect_like_impulse_train() {
        let sr = 24_000;
        let len = sr as usize; // 1 second
        let mut samples = Vec::with_capacity(len);
        for i in 0..len {
            let t = i as f64 / f64::from(sr);
            // Low deterministic background hiss (~ -60 dBFS)
            let noise = ((i.wrapping_mul(1_103_515_245).wrapping_add(12_345)) & 0xFFFF) as f64
                / 65_535.0
                * 2.0
                - 1.0;
            let mut s = noise * 0.001;
            // Short 12 ms bursts at 1200 Hz every 200 ms
            let phase_in_cycle = i % (sr as usize / 5);
            if phase_in_cycle < (sr as usize * 12) / 1000 {
                let env = (PI * phase_in_cycle as f64 / ((sr as f64 * 12.0) / 1000.0)).sin();
                s += env * (2.0 * PI * 1_200.0 * t).sin() * 0.5;
            }
            samples.push((s.clamp(-1.0, 1.0) * 32_767.0) as i16);
        }
        let metrics = analyze_i16_mono(sr, &samples);
        assert!(
            metrics.crest_factor_db > 12.0,
            "expected crest > 12 dB, got {}",
            metrics.crest_factor_db
        );
        assert!(
            metrics.estimated_snr_db > 15.0,
            "expected SNR > 15 dB, got {}",
            metrics.estimated_snr_db
        );
        assert!(
            metrics.insect_band_energy_ratio > 0.85,
            "expected insect band > 0.85, got {}",
            metrics.insect_band_energy_ratio
        );
        assert!(metrics.low_freq_energy_ratio < 0.05);
        assert!(metrics.high_freq_energy_ratio < 0.1);
        assert!(metrics.activity_ratio > 0.0 && metrics.activity_ratio < 0.35);
    }

    #[test]
    fn sanitizes_non_finite_float_samples() {
        let mut analyzer = SignalAnalyzer::new(WavEncoding::IeeeFloat, 1, 8_000, 32, 4);
        let mut bytes = Vec::new();
        for v in [0.0_f32, f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 0.25] {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        analyzer.push_chunk(&bytes);
        let metrics = analyzer.finish();
        assert!(metrics.dc_offset.is_finite());
        assert!(metrics.rms_dbfs.is_finite());
        assert!(metrics.peak_dbfs.is_finite());
        assert_eq!(metrics.clipped_samples, 3);
        assert_eq!(metrics.clipped_runs, 1);
    }
}
