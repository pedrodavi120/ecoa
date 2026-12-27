use crate::wav::WavMetadata;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditProfile {
    Ecoacoustic,
    TrapAcoustic,
    TrapVibration,
}

impl AuditProfile {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ecoacoustic => "ecoacoustic",
            Self::TrapAcoustic => "trap-acoustic",
            Self::TrapVibration => "trap-vibration",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "ecoacoustic" => Some(Self::Ecoacoustic),
            "trap-acoustic" => Some(Self::TrapAcoustic),
            "trap-vibration" => Some(Self::TrapVibration),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AuditConfig {
    pub profile: AuditProfile,
    pub max_clipping_ratio: f64,
    pub min_clipped_runs: u64,
    pub max_dc_offset: f64,
    pub min_sample_rate_hz: Option<u32>,
    pub min_duration_seconds: Option<f64>,
    pub max_low_freq_ratio: Option<f64>,
    pub check_transient_activity: bool,
    pub check_privacy: bool,
}

impl AuditConfig {
    pub fn for_profile(profile: AuditProfile) -> Self {
        match profile {
            AuditProfile::Ecoacoustic => Self {
                profile,
                max_clipping_ratio: 0.01,
                min_clipped_runs: 5,
                max_dc_offset: 0.05,
                min_sample_rate_hz: None,
                min_duration_seconds: None,
                max_low_freq_ratio: None,
                check_transient_activity: false,
                check_privacy: false,
            },
            AuditProfile::TrapAcoustic => Self {
                profile,
                max_clipping_ratio: 0.005,
                min_clipped_runs: 3,
                max_dc_offset: 0.03,
                min_sample_rate_hz: Some(8_000),
                min_duration_seconds: None,
                max_low_freq_ratio: Some(0.85),
                check_transient_activity: true,
                check_privacy: false,
            },
            AuditProfile::TrapVibration => Self {
                profile,
                max_clipping_ratio: 0.005,
                min_clipped_runs: 3,
                max_dc_offset: 0.02,
                min_sample_rate_hz: Some(4_000),
                min_duration_seconds: None,
                max_low_freq_ratio: Some(0.85),
                check_transient_activity: true,
                check_privacy: false,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Warning,
    Error,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub severity: Severity,
    pub code: &'static str,
    pub message: String,
}

pub fn evaluate_findings(metadata: &WavMetadata, cfg: &AuditConfig) -> Vec<Finding> {
    let mut findings = Vec::new();
    let signal = &metadata.signal;

    if metadata.frames == 0 {
        findings.push(Finding {
            severity: Severity::Error,
            code: "NO_AUDIO_FRAMES",
            message: "WAV contains no audio frames".to_string(),
        });
    } else {
        if signal.constant_pcm {
            findings.push(Finding {
                severity: Severity::Warning,
                code: "PCM_CONSTANT",
                message: "all PCM frames are byte-identical; review recording".to_string(),
            });
        }
        if signal.clipping_ratio > cfg.max_clipping_ratio
            || signal.clipped_runs >= cfg.min_clipped_runs
        {
            findings.push(Finding {
                severity: Severity::Warning,
                code: "SIGNAL_CLIPPING",
                message: format!(
                    "clipping detected (ratio {:.4} > {:.4} or {} runs >= {})",
                    signal.clipping_ratio,
                    cfg.max_clipping_ratio,
                    signal.clipped_runs,
                    cfg.min_clipped_runs
                ),
            });
        }
        if signal.dc_offset.abs() > cfg.max_dc_offset {
            findings.push(Finding {
                severity: Severity::Warning,
                code: "DC_OFFSET_HIGH",
                message: format!(
                    "high DC offset {:.4} exceeds limit {:.4}",
                    signal.dc_offset, cfg.max_dc_offset
                ),
            });
        }
        if let Some(max_low_freq) = cfg.max_low_freq_ratio {
            if !signal.constant_pcm
                && signal.rms_dbfs > -90.0
                && signal.low_freq_energy_ratio > max_low_freq
            {
                findings.push(Finding {
                    severity: Severity::Warning,
                    code: "LOW_FREQUENCY_DOMINATED",
                    message: format!(
                        "energy below 100 Hz is {:.1}% (limit {:.1}%)",
                        signal.low_freq_energy_ratio * 100.0,
                        max_low_freq * 100.0
                    ),
                });
            }
        }
        if cfg.check_transient_activity
            && !signal.constant_pcm
            && metadata.duration_seconds >= 0.5
            && signal.estimated_snr_db < 6.0
            && signal.crest_factor_db < 9.0
        {
            findings.push(Finding {
                severity: Severity::Warning,
                code: "NO_TRANSIENT_ACTIVITY",
                message: format!(
                    "low dynamic activity (SNR {:.1} dB, crest {:.1} dB)",
                    signal.estimated_snr_db, signal.crest_factor_db
                ),
            });
        }
    }

    if let Some(min_sr) = cfg.min_sample_rate_hz {
        if metadata.sample_rate_hz < min_sr {
            findings.push(Finding {
                severity: Severity::Warning,
                code: "LOW_SAMPLE_RATE",
                message: format!(
                    "sample rate {} Hz is below profile minimum {} Hz",
                    metadata.sample_rate_hz, min_sr
                ),
            });
        }
    }
    if let Some(min_dur) = cfg.min_duration_seconds {
        if metadata.duration_seconds < min_dur {
            findings.push(Finding {
                severity: Severity::Warning,
                code: "SHORT_DURATION",
                message: format!(
                    "duration {:.3}s is below minimum {:.3}s",
                    metadata.duration_seconds, min_dur
                ),
            });
        }
    }
    if cfg.check_privacy && metadata.metadata.location_metadata_detected {
        findings.push(Finding {
            severity: Severity::Warning,
            code: "LOCATION_METADATA_PRESENT",
            message: "embedded location metadata markers detected; review before sharing"
                .to_string(),
        });
    }

    findings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signal::SignalMetrics;
    use crate::wav::{MetadataPresence, WavEncoding};

    fn base_metadata() -> WavMetadata {
        WavMetadata {
            encoding: WavEncoding::PcmInt,
            channels: 1,
            sample_rate_hz: 16_000,
            bit_depth: 16,
            valid_bits_per_sample: 16,
            frames: 16_000,
            duration_seconds: 1.0,
            constant_pcm: false,
            signal: SignalMetrics {
                constant_pcm: false,
                rms_dbfs: -24.0,
                peak_dbfs: -6.0,
                crest_factor_db: 18.0,
                estimated_snr_db: 22.0,
                insect_band_energy_ratio: 0.9,
                low_freq_energy_ratio: 0.05,
                high_freq_energy_ratio: 0.05,
                ..SignalMetrics::default()
            },
            metadata: MetadataPresence::default(),
        }
    }

    #[test]
    fn trap_profiles_accept_clean_insect_signal() {
        let m = base_metadata();
        for profile in [AuditProfile::TrapAcoustic, AuditProfile::TrapVibration] {
            let findings = evaluate_findings(&m, &AuditConfig::for_profile(profile));
            assert!(
                findings.is_empty(),
                "expected no findings for {}, got {:?}",
                profile.as_str(),
                findings
            );
        }
    }

    #[test]
    fn flags_clipping_dc_low_freq_sample_rate_and_privacy() {
        let mut m = base_metadata();
        m.sample_rate_hz = 2_000;
        m.signal.clipping_ratio = 0.02;
        m.signal.dc_offset = 0.08;
        m.signal.low_freq_energy_ratio = 0.92;
        m.signal.crest_factor_db = 4.0;
        m.signal.estimated_snr_db = 2.0;
        m.metadata.location_metadata_detected = true;

        let mut cfg = AuditConfig::for_profile(AuditProfile::TrapAcoustic);
        cfg.check_privacy = true;
        cfg.min_duration_seconds = Some(2.0);
        let codes: Vec<&str> = evaluate_findings(&m, &cfg)
            .into_iter()
            .map(|f| f.code)
            .collect();
        for expected in [
            "SIGNAL_CLIPPING",
            "DC_OFFSET_HIGH",
            "LOW_FREQUENCY_DOMINATED",
            "NO_TRANSIENT_ACTIVITY",
            "LOW_SAMPLE_RATE",
            "SHORT_DURATION",
            "LOCATION_METADATA_PRESENT",
        ] {
            assert!(codes.contains(&expected), "missing {expected} in {codes:?}");
        }
    }
}
