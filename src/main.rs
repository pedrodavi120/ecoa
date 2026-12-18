use ecoa::{inspect_wav, WavMetadata};
use std::env;
use std::fs::{self, File};
use std::io::{self, BufRead};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.as_slice() {
        [command, path] if command == "inspect" => inspect(Path::new(path)),
        [command, path] if command == "scan" => audit(Path::new(path), "jsonl", false),
        [command, path] if command == "audit" => audit(Path::new(path), "text", false),
        [command, path, flag, format] if command == "audit" && flag == "--format" => {
            audit(Path::new(path), format, false)
        }
        [command, flag, list] if command == "audit" && flag == "--file-list" => {
            audit_list(list, "text", false)
        }
        [command, flag, list, fmt_flag, format]
            if command == "audit" && flag == "--file-list" && fmt_flag == "--format" =>
        {
            audit_list(list, format, false)
        }
        [command, path, fmt_flag, format, warning]
            if command == "audit"
                && fmt_flag == "--format"
                && format == "jsonl"
                && warning == "--fail-on-warning" =>
        {
            audit(Path::new(path), format, true)
        }
        [command, ..] if command == "--help" || command == "-h" => {
            print_help();
            ExitCode::SUCCESS
        }
        _ => {
            print_help();
            ExitCode::from(2)
        }
    }
}

fn print_help() {
    println!("Ecoa — preflight for ecoacoustic WAV recordings\n\nUsage:\n  ecoa audit <file.wav|directory> [--format text|jsonl]\n  ecoa audit --file-list <path|-> [--format text|jsonl]\n  ecoa inspect <file.wav>\n\nOptions:\n  --fail-on-warning  Exit 1 when a warning is found (JSONL directory form)\n  -h, --help         Show this help\n\nRead-only. Supports RIFF/WAVE integer PCM (8/16/24/32-bit).");
}

fn inspect(path: &Path) -> ExitCode {
    match inspect_wav(path) {
        Ok(metadata) => {
            println!("{}", row(&display_path(path, None), &metadata, "ok"));
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{}: {error}", path.display());
            ExitCode::FAILURE
        }
    }
}

fn audit(root: &Path, format: &str, fail_warning: bool) -> ExitCode {
    if format != "text" && format != "jsonl" {
        eprintln!("format must be text or jsonl");
        return ExitCode::from(2);
    }
    let mut paths = Vec::new();
    if root.is_dir() {
        if let Err(error) = collect_wavs(root, &mut paths) {
            eprintln!("could not read input directory: {error}");
            return ExitCode::from(2);
        }
    } else {
        paths.push(root.to_path_buf());
    }
    paths.sort();
    run_audit(paths, Some(root), format, fail_warning)
}

fn audit_list(list: &str, format: &str, fail_warning: bool) -> ExitCode {
    if format != "text" && format != "jsonl" {
        eprintln!("format must be text or jsonl");
        return ExitCode::from(2);
    }
    let lines: Box<dyn BufRead> = if list == "-" {
        Box::new(io::BufReader::new(io::stdin()))
    } else {
        match File::open(list) {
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
    run_audit(paths, None, format, fail_warning)
}

fn run_audit(
    paths: Vec<PathBuf>,
    root: Option<&Path>,
    format: &str,
    fail_warning: bool,
) -> ExitCode {
    let mut errors = 0usize;
    let mut warnings = 0usize;
    for path in &paths {
        let label = display_path(path, root);
        match inspect_wav(path) {
            Ok(metadata) if metadata.frames == 0 => {
                errors += 1;
                emit_finding(
                    format,
                    &label,
                    Some(&metadata),
                    "error",
                    "NO_AUDIO_FRAMES",
                    "WAV contains no audio frames",
                );
            }
            Ok(metadata) if metadata.constant_pcm => {
                warnings += 1;
                emit_finding(
                    format,
                    &label,
                    Some(&metadata),
                    "warning",
                    "PCM_CONSTANT",
                    "all PCM frames are byte-identical; review recording",
                );
            }
            Ok(metadata) => emit_finding(format, &label, Some(&metadata), "ok", "", ""),
            Err(error) => {
                errors += 1;
                let (code, message) =
                    if fs::metadata(path).is_ok_and(|metadata| metadata.len() == 0) {
                        ("FILE_EMPTY", "file is empty".to_string())
                    } else {
                        ("WAV_INVALID", error.to_string())
                    };
                emit_finding(format, &label, None, "error", code, &message);
            }
        }
    }
    if format == "text" {
        println!(
            "Summary: {} files, {} errors, {} warnings",
            paths.len(),
            errors,
            warnings
        );
    }
    if errors > 0 || (fail_warning && warnings > 0) {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn emit_finding(
    format: &str,
    path: &str,
    metadata: Option<&WavMetadata>,
    status: &str,
    code: &str,
    message: &str,
) {
    if format == "jsonl" {
        if status == "error" && metadata.is_none() {
            println!("{}", error_row(path, code, message));
        } else if status == "ok" {
            println!(
                "{}",
                row(path, metadata.expect("metadata for successful WAV"), status)
            );
        } else {
            let mut value = row(path, metadata.expect("metadata for WAV finding"), status);
            value.pop();
            println!(
                "{},\"code\":\"{}\",\"message\":\"{}\"}}",
                value,
                json_escape(code),
                json_escape(message)
            );
        }
    } else {
        match status {
            "ok" => {
                let m = metadata.expect("metadata for successful WAV");
                println!(
                    "OK {path}: {} ch, {} Hz, {}-bit PCM, {:.3}s",
                    m.channels, m.sample_rate_hz, m.bit_depth, m.duration_seconds
                );
            }
            "warning" => println!("WARN {code} {path}: {message}"),
            _ => println!("ERROR {code} {path}: {message}"),
        }
    }
}
fn row(path: &str, metadata: &WavMetadata, status: &str) -> String {
    format!("{{\"file\":\"{}\",\"status\":\"{}\",\"channels\":{},\"sample_rate_hz\":{},\"bit_depth\":{},\"frames\":{},\"duration_seconds\":{:.9}}}", json_escape(path), status, metadata.channels, metadata.sample_rate_hz, metadata.bit_depth, metadata.frames, metadata.duration_seconds)
}
fn error_row(path: &str, code: &str, message: &str) -> String {
    format!(
        "{{\"file\":\"{}\",\"status\":\"error\",\"code\":\"{}\",\"message\":\"{}\"}}",
        json_escape(path),
        json_escape(code),
        json_escape(message)
    )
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
    let mut escaped = String::new();
    for c in value.chars() {
        match c {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            c if c.is_control() => escaped.push('?'),
            c => escaped.push(c),
        }
    }
    escaped
}
