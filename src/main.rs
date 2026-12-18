use ecoa::{inspect_wav, WavMetadata};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.as_slice() {
        [command, path] if command == "inspect" => print_one(Path::new(path)),
        [command, path] if command == "scan" => scan(Path::new(path)),
        _ => {
            eprintln!("Usage: ecoa inspect <file.wav> | ecoa scan <directory>");
            ExitCode::from(2)
        }
    }
}

fn print_one(path: &Path) -> ExitCode {
    match inspect_wav(path) {
        Ok(metadata) => {
            println!(
                "{}",
                as_json(
                    path.file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .as_ref(),
                    &metadata
                )
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!(
                "{}: {error}",
                path.file_name().unwrap_or_default().to_string_lossy()
            );
            ExitCode::FAILURE
        }
    }
}

fn scan(root: &Path) -> ExitCode {
    if !root.is_dir() {
        eprintln!("input: not a directory");
        return ExitCode::from(2);
    }
    let mut paths = Vec::new();
    if let Err(error) = collect_wavs(root, &mut paths) {
        eprintln!("scan failed: {error}");
        return ExitCode::FAILURE;
    }
    paths.sort();
    let mut failures = 0;
    for path in paths {
        match inspect_wav(&path) {
            Ok(metadata) => {
                let label = path.strip_prefix(root).unwrap_or(&path).to_string_lossy();
                println!("{}", as_json(&label, &metadata));
            }
            Err(error) => {
                failures += 1;
                eprintln!(
                    "{}: {error}",
                    path.file_name().unwrap_or_default().to_string_lossy()
                );
            }
        }
    }
    if failures == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn collect_wavs(root: &Path, paths: &mut Vec<PathBuf>) -> std::io::Result<()> {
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

fn as_json(path: &str, metadata: &WavMetadata) -> String {
    format!(
        "{{\"file\":\"{}\",\"channels\":{},\"sample_rate_hz\":{},\"bit_depth\":{},\"frames\":{},\"duration_seconds\":{:.9}}}",
        json_escape(path), metadata.channels, metadata.sample_rate_hz,
        metadata.bit_depth, metadata.frames, metadata.duration_seconds
    )
}

fn json_escape(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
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
