mod cli;

use std::env;
use std::fmt::Write as _;
use std::fs::{self, File};
use std::io::{self, BufRead};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use cli::{help_text, parse_args, AuditInput, Command, OutputFormat};
use ecoa::{evaluate_findings, inspect_wav, AuditConfig, Finding, Severity, WavMetadata};

const SCHEMA_VERSION: &str = "0.2";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match parse_args(&args) {
        Ok(Command::Help) => {
            println!("{}", help_text());
            ExitCode::SUCCESS
        }
        Ok(Command::Version) => {
            println!("ecoa {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Ok(Command::Inspect { path, format }) => inspect(&path, format),
        Ok(Command::Audit {
            input,
            format,
            config,
            fail_on_warning,
        }) => audit_command(input, format, &config, fail_on_warning),
        Err(message) => {
            eprintln!("error: {message}\n");
            eprintln!("{}", help_text());
            ExitCode::from(2)
        }
    }
}

fn inspect(path: &Path, format: OutputFormat) -> ExitCode {
    match inspect_wav(path) {
        Ok(metadata) => {
            let label = display_path(path, None);
            match format {
                OutputFormat::Jsonl => {
                    println!("{}", format_inspect_json(&label, &metadata));
                }
                OutputFormat::Text => {
                    println!("{}", format_ok_text(&label, &metadata));
                }
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{}: {error}", path.display());
            ExitCode::FAILURE
        }
    }
}

fn audit_command(
    input: AuditInput,
    format: OutputFormat,
    config: &AuditConfig,
    fail_on_warning: bool,
) -> ExitCode {
    match input {
        AuditInput::Path(root) => {
            let mut paths = Vec::new();
            if root.is_dir() {
                if let Err(error) = collect_wavs(&root, &mut paths) {
                    eprintln!("could not read input directory: {error}");
                    return ExitCode::from(2);
                }
            } else {
                paths.push(root.clone());
            }
            paths.sort();
            run_audit(paths, Some(&root), format, config, fail_on_warning)
        }
        AuditInput::FileList(list) => {
            let lines: Box<dyn BufRead> = if list == "-" {
                Box::new(io::BufReader::new(io::stdin()))
            } else {
                match File::open(&list) {
                    Ok(file) => Box::new(io::BufReader::new(file)),
                    Err(error) => {
                        eprintln!("could not read file list: {error}");
                        return ExitCode::from(2);
                    }
                }
            };
            let mut paths = Vec::new();
            for line in lines.lines() {
                match line {
                    Ok(value) => {
                        let value = value.trim();
                        if !value.is_empty() && !value.starts_with('#') {
                            paths.push(PathBuf::from(value));
                        }
                    }
                    Err(error) => {
                        eprintln!("could not read file list: {error}");
                        return ExitCode::from(2);
                    }
                }
            }
            run_audit(paths, None, format, config, fail_on_warning)
        }
    }
}

fn run_audit(
    paths: Vec<PathBuf>,
    root: Option<&Path>,
    format: OutputFormat,
    config: &AuditConfig,
    fail_on_warning: bool,
) -> ExitCode {
    let mut error_files = 0_usize;
    let mut warning_files = 0_usize;
    for path in &paths {
        let label = display_path(path, root);
        match inspect_wav(path) {
            Ok(metadata) => {
                let findings = evaluate_findings(&metadata, config);
                let status = overall_status(&findings);
                match status {
                    "error" => error_files += 1,
                    "warning" => warning_files += 1,
                    _ => {}
                }
                emit_audit_result(format, &label, &metadata, config, status, &findings);
            }
            Err(error) => {
                error_files += 1;
                let (code, message) =
                    if fs::metadata(path).is_ok_and(|metadata| metadata.len() == 0) {
                        ("FILE_EMPTY", "file is empty".to_string())
                    } else {
                        ("WAV_INVALID", error.to_string())
                    };
                let finding = Finding {
                    severity: Severity::Error,
                    code,
                    message,
                };
                match format {
                    OutputFormat::Jsonl => {
                        println!(
                            "{}",
                            format_error_json(&label, config.profile.as_str(), &finding)
                        );
                    }
                    OutputFormat::Text => {
                        println!("ERROR {} {}: {}", finding.code, label, finding.message);
                    }
                }
            }
        }
    }
    if format == OutputFormat::Text {
        println!(
            "Summary: {} files, {} errors, {} warnings",
            paths.len(),
            error_files,
            warning_files
        );
    }
    if error_files > 0 || (fail_on_warning && warning_files > 0) {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn overall_status(findings: &[Finding]) -> &'static str {
    if findings.iter().any(|f| f.severity == Severity::Error) {
        "error"
    } else if !findings.is_empty() {
        "warning"
    } else {
        "ok"
    }
}

fn primary_finding(findings: &[Finding]) -> Option<&Finding> {
    findings
        .iter()
        .find(|f| f.severity == Severity::Error)
        .or_else(|| findings.first())
}

fn emit_audit_result(
    format: OutputFormat,
    label: &str,
    metadata: &WavMetadata,
    config: &AuditConfig,
    status: &str,
    findings: &[Finding],
) {
    match format {
        OutputFormat::Jsonl => {
            println!(
                "{}",
                format_audit_json(label, metadata, config.profile.as_str(), status, findings)
            );
        }
        OutputFormat::Text => {
            if findings.is_empty() {
                println!("{}", format_ok_text(label, metadata));
            } else {
                for finding in findings {
                    let level = match finding.severity {
                        Severity::Error => "ERROR",
                        Severity::Warning => "WARN",
                    };
                    println!("{level} {} {}: {}", finding.code, label, finding.message);
                }
            }
        }
    }
}

fn format_ok_text(label: &str, m: &WavMetadata) -> String {
    format!(
        "OK {label}: {} ch, {} Hz, {}-bit {}, {:.3}s, RMS {:.1} dBFS, crest {:.1} dB, SNR {:.1} dB",
        m.channels,
        m.sample_rate_hz,
        m.bit_depth,
        m.encoding.as_str(),
        m.duration_seconds,
        m.signal.rms_dbfs,
        m.signal.crest_factor_db,
        m.signal.estimated_snr_db
    )
}

fn format_inspect_json(label: &str, m: &WavMetadata) -> String {
    format!(
        "{{\"schema_version\":\"{SCHEMA_VERSION}\",\"file\":\"{}\",\"status\":\"ok\",\"encoding\":\"{}\",\"channels\":{},\"sample_rate_hz\":{},\"bit_depth\":{},\"valid_bits_per_sample\":{},\"frames\":{},\"duration_seconds\":{:.9},\"signal\":{},\"metadata\":{}}}",
        json_escape(label),
        m.encoding.as_str(),
        m.channels,
        m.sample_rate_hz,
        m.bit_depth,
        m.valid_bits_per_sample,
        m.frames,
        finite_or_zero(m.duration_seconds),
        format_signal_json(m),
        format_metadata_json(m),
    )
}

fn format_audit_json(
    label: &str,
    m: &WavMetadata,
    profile: &str,
    status: &str,
    findings: &[Finding],
) -> String {
    let mut out = format!(
        "{{\"schema_version\":\"{SCHEMA_VERSION}\",\"file\":\"{}\",\"status\":\"{status}\",\"profile\":\"{}\",\"encoding\":\"{}\",\"channels\":{},\"sample_rate_hz\":{},\"bit_depth\":{},\"valid_bits_per_sample\":{},\"frames\":{},\"duration_seconds\":{:.9}",
        json_escape(label),
        json_escape(profile),
        m.encoding.as_str(),
        m.channels,
        m.sample_rate_hz,
        m.bit_depth,
        m.valid_bits_per_sample,
        m.frames,
        finite_or_zero(m.duration_seconds),
    );
    if let Some(primary) = primary_finding(findings) {
        let _ = write!(
            out,
            ",\"code\":\"{}\",\"message\":\"{}\"",
            json_escape(primary.code),
            json_escape(&primary.message)
        );
    }
    let _ = write!(
        out,
        ",\"signal\":{},\"metadata\":{},\"findings\":{}}}",
        format_signal_json(m),
        format_metadata_json(m),
        format_findings_json(findings)
    );
    out
}

fn format_error_json(label: &str, profile: &str, finding: &Finding) -> String {
    format!(
        "{{\"schema_version\":\"{SCHEMA_VERSION}\",\"file\":\"{}\",\"status\":\"error\",\"profile\":\"{}\",\"code\":\"{}\",\"message\":\"{}\",\"findings\":{}}}",
        json_escape(label),
        json_escape(profile),
        json_escape(finding.code),
        json_escape(&finding.message),
        format_findings_json(std::slice::from_ref(finding)),
    )
}

fn format_signal_json(m: &WavMetadata) -> String {
    let s = &m.signal;
    format!(
        "{{\"constant_pcm\":{},\"dc_offset\":{:.6},\"peak_amplitude\":{:.6},\"peak_dbfs\":{:.2},\"rms_amplitude\":{:.6},\"rms_dbfs\":{:.2},\"crest_factor_db\":{:.2},\"clipped_samples\":{},\"clipped_runs\":{},\"clipping_ratio\":{:.6},\"zero_crossing_rate_hz\":{:.2},\"noise_floor_dbfs\":{:.2},\"active_level_dbfs\":{:.2},\"estimated_snr_db\":{:.2},\"activity_ratio\":{:.4},\"low_freq_energy_ratio\":{:.4},\"insect_band_energy_ratio\":{:.4},\"high_freq_energy_ratio\":{:.4}}}",
        s.constant_pcm,
        finite_or_zero(s.dc_offset),
        finite_or_zero(s.peak_amplitude),
        finite_or_zero(s.peak_dbfs),
        finite_or_zero(s.rms_amplitude),
        finite_or_zero(s.rms_dbfs),
        finite_or_zero(s.crest_factor_db),
        s.clipped_samples,
        s.clipped_runs,
        finite_or_zero(s.clipping_ratio),
        finite_or_zero(s.zero_crossing_rate_hz),
        finite_or_zero(s.noise_floor_dbfs),
        finite_or_zero(s.active_level_dbfs),
        finite_or_zero(s.estimated_snr_db),
        finite_or_zero(s.activity_ratio),
        finite_or_zero(s.low_freq_energy_ratio),
        finite_or_zero(s.insect_band_energy_ratio),
        finite_or_zero(s.high_freq_energy_ratio),
    )
}

fn format_metadata_json(m: &WavMetadata) -> String {
    let meta = &m.metadata;
    format!(
        "{{\"has_guano\":{},\"has_bext\":{},\"has_list_info\":{},\"location_metadata_detected\":{}}}",
        meta.has_guano, meta.has_bext, meta.has_list_info, meta.location_metadata_detected
    )
}

fn format_findings_json(findings: &[Finding]) -> String {
    let mut out = String::from("[");
    for (idx, finding) in findings.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        let _ = write!(
            out,
            "{{\"severity\":\"{}\",\"code\":\"{}\",\"message\":\"{}\"}}",
            finding.severity.as_str(),
            json_escape(finding.code),
            json_escape(&finding.message)
        );
    }
    out.push(']');
    out
}

fn finite_or_zero(value: f64) -> f64 {
    if value.is_finite() {
        value
    } else {
        0.0
    }
}

fn display_path(path: &Path, root: Option<&Path>) -> String {
    root.and_then(|r| path.strip_prefix(r).ok())
        .unwrap_or(path)
        .to_string_lossy()
        .into_owned()
}

fn collect_wavs(root: &Path, paths: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_dir() {
            collect_wavs(&path, paths)?;
        } else if kind.is_file()
            && path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("wav"))
        {
            paths.push(path);
        }
    }
    Ok(())
}

fn json_escape(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            c if c.is_control() => {
                let _ = write!(escaped, "\\u{:04x}", c as u32);
            }
            c => escaped.push(c),
        }
    }
    escaped
}
