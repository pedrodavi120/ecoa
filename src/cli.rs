use std::path::PathBuf;

use ecoa::{AuditConfig, AuditProfile};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Text,
    Jsonl,
}

impl OutputFormat {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "text" => Some(Self::Text),
            "jsonl" => Some(Self::Jsonl),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuditInput {
    Path(PathBuf),
    FileList(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Audit {
        input: AuditInput,
        format: OutputFormat,
        config: AuditConfig,
        fail_on_warning: bool,
    },
    Inspect {
        path: PathBuf,
        format: OutputFormat,
    },
    Help,
    Version,
}

pub fn parse_args(args: &[String]) -> Result<Command, String> {
    let Some(first) = args.first().map(String::as_str) else {
        return Ok(Command::Help);
    };
    match first {
        "-h" | "--help" | "help" => Ok(Command::Help),
        "-V" | "--version" | "version" => Ok(Command::Version),
        "inspect" => parse_inspect(&args[1..]),
        "audit" => parse_audit(&args[1..], OutputFormat::Text),
        "scan" => parse_audit(&args[1..], OutputFormat::Jsonl),
        other => Err(format!("unknown command: {other}")),
    }
}

fn parse_inspect(args: &[String]) -> Result<Command, String> {
    let mut path: Option<PathBuf> = None;
    let mut format = OutputFormat::Jsonl;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--format" => {
                let value = next_value(args, &mut i, "--format")?;
                format = OutputFormat::parse(value)
                    .ok_or_else(|| format!("format must be text or jsonl, got '{value}'"))?;
            }
            "-h" | "--help" => return Ok(Command::Help),
            flag if flag.starts_with('-') => {
                return Err(format!("unknown option for inspect: {flag}"));
            }
            positional => {
                if path.is_some() {
                    return Err("inspect accepts exactly one file path".to_string());
                }
                path = Some(PathBuf::from(positional));
            }
        }
        i += 1;
    }
    let path = path.ok_or_else(|| "inspect requires a WAV file path".to_string())?;
    Ok(Command::Inspect { path, format })
}

fn parse_audit(args: &[String], default_format: OutputFormat) -> Result<Command, String> {
    let mut path: Option<PathBuf> = None;
    let mut file_list: Option<String> = None;
    let mut format = default_format;
    let mut profile = AuditProfile::Ecoacoustic;
    let mut fail_on_warning = false;
    let mut check_privacy = false;
    let mut min_duration: Option<f64> = None;
    let mut min_sample_rate: Option<u32> = None;
    let mut max_clipping_ratio: Option<f64> = None;
    let mut max_dc_offset: Option<f64> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--format" => {
                let value = next_value(args, &mut i, "--format")?;
                format = OutputFormat::parse(value)
                    .ok_or_else(|| format!("format must be text or jsonl, got '{value}'"))?;
            }
            "--profile" => {
                let value = next_value(args, &mut i, "--profile")?;
                profile = AuditProfile::parse(value).ok_or_else(|| {
                    format!(
                        "profile must be ecoacoustic, trap-acoustic, or trap-vibration, got '{value}'"
                    )
                })?;
            }
            "--file-list" => {
                let value = next_value(args, &mut i, "--file-list")?;
                if file_list.is_some() {
                    return Err("--file-list may only be specified once".to_string());
                }
                file_list = Some(value.to_string());
            }
            "--fail-on-warning" => {
                fail_on_warning = true;
            }
            "--check-privacy" => {
                check_privacy = true;
            }
            "--min-duration" => {
                let value = next_value(args, &mut i, "--min-duration")?;
                let parsed: f64 = value
                    .parse()
                    .map_err(|_| format!("invalid --min-duration value: '{value}'"))?;
                if !parsed.is_finite() || parsed < 0.0 {
                    return Err("--min-duration must be a non-negative finite number".to_string());
                }
                min_duration = Some(parsed);
            }
            "--min-sample-rate" => {
                let value = next_value(args, &mut i, "--min-sample-rate")?;
                let parsed: u32 = value
                    .parse()
                    .map_err(|_| format!("invalid --min-sample-rate value: '{value}'"))?;
                if parsed == 0 {
                    return Err("--min-sample-rate must be greater than zero".to_string());
                }
                min_sample_rate = Some(parsed);
            }
            "--max-clipping-ratio" => {
                let value = next_value(args, &mut i, "--max-clipping-ratio")?;
                let parsed: f64 = value
                    .parse()
                    .map_err(|_| format!("invalid --max-clipping-ratio value: '{value}'"))?;
                if !parsed.is_finite() || !(0.0..=1.0).contains(&parsed) {
                    return Err("--max-clipping-ratio must be between 0.0 and 1.0".to_string());
                }
                max_clipping_ratio = Some(parsed);
            }
            "--max-dc-offset" => {
                let value = next_value(args, &mut i, "--max-dc-offset")?;
                let parsed: f64 = value
                    .parse()
                    .map_err(|_| format!("invalid --max-dc-offset value: '{value}'"))?;
                if !parsed.is_finite() || !(0.0..=1.0).contains(&parsed) {
                    return Err("--max-dc-offset must be between 0.0 and 1.0".to_string());
                }
                max_dc_offset = Some(parsed);
            }
            "-h" | "--help" => return Ok(Command::Help),
            flag if flag.starts_with('-') && flag != "-" => {
                return Err(format!("unknown option for audit: {flag}"));
            }
            positional => {
                if path.is_some() {
                    return Err("audit accepts at most one input path".to_string());
                }
                path = Some(PathBuf::from(positional));
            }
        }
        i += 1;
    }

    let input = match (path, file_list) {
        (Some(_), Some(_)) => {
            return Err("cannot combine a positional path with --file-list".to_string());
        }
        (Some(p), None) => AuditInput::Path(p),
        (None, Some(list)) => AuditInput::FileList(list),
        (None, None) => {
            return Err("audit requires a file/directory path or --file-list <path|->".to_string());
        }
    };

    let mut config = AuditConfig::for_profile(profile);
    config.check_privacy = check_privacy;
    if let Some(v) = min_duration {
        config.min_duration_seconds = Some(v);
    }
    if let Some(v) = min_sample_rate {
        config.min_sample_rate_hz = Some(v);
    }
    if let Some(v) = max_clipping_ratio {
        config.max_clipping_ratio = v;
    }
    if let Some(v) = max_dc_offset {
        config.max_dc_offset = v;
    }

    Ok(Command::Audit {
        input,
        format,
        config,
        fail_on_warning,
    })
}

fn next_value<'a>(args: &'a [String], index: &mut usize, flag: &str) -> Result<&'a str, String> {
    *index += 1;
    args.get(*index)
        .map(String::as_str)
        .ok_or_else(|| format!("missing value for {flag}"))
}

pub fn help_text() -> &'static str {
    "Ecoa — preflight for ecoacoustic and smart pest-trap WAV recordings

Usage:
  ecoa audit <file.wav|directory> [options]
  ecoa audit --file-list <path|-> [options]
  ecoa inspect <file.wav> [--format text|jsonl]
  ecoa scan <file.wav|directory> [options]   (legacy JSONL alias)

Options:
  --format <text|jsonl>       Output format (default: text for audit, jsonl for inspect/scan)
  --profile <name>            ecoacoustic (default) | trap-acoustic | trap-vibration
  --fail-on-warning           Exit 1 when any warning is emitted
  --check-privacy             Warn when embedded location markers are present (no values leaked)
  --min-duration <sec>        Minimum expected duration in seconds
  --min-sample-rate <hz>      Minimum expected sample rate in Hz
  --max-clipping-ratio <f>    Maximum clipping sample ratio in [0.0, 1.0]
  --max-dc-offset <f>         Maximum absolute DC offset in [0.0, 1.0]
  -V, --version               Show version
  -h, --help                  Show this help

Read-only. Supports RIFF/WAVE integer PCM (8/16/24/32-bit), IEEE float (32/64-bit),
and WAVE_FORMAT_EXTENSIBLE (PCM/float). No audio leaves the machine."
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vec_args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn parses_audit_flags_in_any_order() {
        let cmd = parse_args(&vec_args(&[
            "audit",
            "--fail-on-warning",
            "--min-duration",
            "1.5",
            "--profile",
            "trap-acoustic",
            "--check-privacy",
            "--format",
            "jsonl",
            "recordings/",
        ]))
        .unwrap();
        match cmd {
            Command::Audit {
                input,
                format,
                config,
                fail_on_warning,
            } => {
                assert_eq!(input, AuditInput::Path(PathBuf::from("recordings/")));
                assert_eq!(format, OutputFormat::Jsonl);
                assert!(fail_on_warning);
                assert_eq!(config.profile, AuditProfile::TrapAcoustic);
                assert!(config.check_privacy);
                assert_eq!(config.min_duration_seconds, Some(1.5));
                assert_eq!(config.min_sample_rate_hz, Some(8_000));
            }
            _ => panic!("expected Audit command"),
        }
    }

    #[test]
    fn parses_file_list_stdin_with_fail_on_warning() {
        let cmd = parse_args(&vec_args(&[
            "audit",
            "--file-list",
            "-",
            "--profile",
            "trap-vibration",
            "--fail-on-warning",
        ]))
        .unwrap();
        assert!(matches!(
            cmd,
            Command::Audit {
                input: AuditInput::FileList(_),
                fail_on_warning: true,
                ..
            }
        ));
    }

    #[test]
    fn rejects_invalid_combinations() {
        assert!(parse_args(&vec_args(&["audit", "a.wav", "--file-list", "list.txt"])).is_err());
        assert!(parse_args(&vec_args(&["audit", "--profile", "unknown", "a.wav"])).is_err());
        assert!(parse_args(&vec_args(&[
            "audit",
            "--max-clipping-ratio",
            "1.5",
            "a.wav"
        ]))
        .is_err());
        assert!(parse_args(&vec_args(&["audit", "--min-sample-rate", "0", "a.wav"])).is_err());
    }
}
