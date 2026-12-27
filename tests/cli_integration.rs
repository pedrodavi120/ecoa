use std::f64::consts::PI;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

fn ecoa_bin() -> &'static str {
    env!("CARGO_BIN_EXE_ecoa")
}

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(prefix: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("{prefix}_{}_{nanos}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn write_wav(path: &Path, sample_rate: u32, extra: &[(&[u8; 4], &[u8])], samples: &[i16]) {
    let mut data = Vec::with_capacity(samples.len() * 2);
    for &s in samples {
        data.extend_from_slice(&s.to_le_bytes());
    }
    let mut body = Vec::new();
    body.extend_from_slice(b"WAVE");
    body.extend_from_slice(b"fmt ");
    body.extend_from_slice(&16_u32.to_le_bytes());
    body.extend_from_slice(&1_u16.to_le_bytes()); // PCM
    body.extend_from_slice(&1_u16.to_le_bytes()); // mono
    body.extend_from_slice(&sample_rate.to_le_bytes());
    body.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    body.extend_from_slice(&2_u16.to_le_bytes());
    body.extend_from_slice(&16_u16.to_le_bytes());
    for (id, payload) in extra {
        body.extend_from_slice(*id);
        body.extend_from_slice(&u32::try_from(payload.len()).unwrap().to_le_bytes());
        body.extend_from_slice(payload);
        if payload.len() % 2 == 1 {
            body.push(0);
        }
    }
    body.extend_from_slice(b"data");
    body.extend_from_slice(&u32::try_from(data.len()).unwrap().to_le_bytes());
    body.extend_from_slice(&data);

    let mut bytes = Vec::with_capacity(8 + body.len());
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&u32::try_from(body.len()).unwrap().to_le_bytes());
    bytes.extend_from_slice(&body);
    fs::write(path, bytes).unwrap();
}

fn insect_pulse_samples(sample_rate: u32, seconds: usize) -> Vec<i16> {
    let len = sample_rate as usize * seconds;
    let mut samples = Vec::with_capacity(len);
    for i in 0..len {
        let t = i as f64 / f64::from(sample_rate);
        let noise =
            ((i.wrapping_mul(1_103_515_245).wrapping_add(12_345)) & 0xFFFF) as f64 / 65_535.0 * 2.0
                - 1.0;
        let mut s = noise * 0.001;
        let phase = i % (sample_rate as usize / 5);
        let pulse_len = (sample_rate as usize * 12) / 1000;
        if phase < pulse_len {
            let env = (PI * phase as f64 / pulse_len as f64).sin();
            s += env * (2.0 * PI * 1_500.0 * t).sin() * 0.5;
        }
        samples.push((s.clamp(-1.0, 1.0) * 32_767.0) as i16);
    }
    samples
}

#[test]
fn audit_clean_trap_signal_passes_both_trap_profiles() {
    let dir = TempDir::new("ecoa_clean_trap");
    let wav = dir.path().join("trap_ok.wav");
    write_wav(&wav, 24_000, &[], &insect_pulse_samples(24_000, 1));

    for profile in ["trap-acoustic", "trap-vibration"] {
        let output = Command::new(ecoa_bin())
            .args([
                "audit",
                wav.to_str().unwrap(),
                "--profile",
                profile,
                "--format",
                "jsonl",
                "--fail-on-warning",
            ])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0));
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(stdout.contains("\"schema_version\":\"0.2\""));
        assert!(stdout.contains("\"status\":\"ok\""));
        assert!(stdout.contains(&format!("\"profile\":\"{profile}\"")));
        assert!(stdout.contains("\"findings\":[]"));
    }
}

#[test]
fn audit_directory_and_fail_on_warning_behavior() {
    let dir = TempDir::new("ecoa_dir");
    let constant = dir.path().join("a_const.wav");
    write_wav(&constant, 16_000, &[], &vec![0_i16; 1600]);
    let clean = dir.path().join("b_ok.wav");
    write_wav(&clean, 16_000, &[], &insect_pulse_samples(16_000, 1));

    let warn_ok = Command::new(ecoa_bin())
        .args(["audit", dir.path().to_str().unwrap(), "--format", "text"])
        .output()
        .unwrap();
    assert_eq!(warn_ok.status.code(), Some(0));
    let out_text = String::from_utf8(warn_ok.stdout).unwrap();
    assert!(out_text.contains("PCM_CONSTANT"));
    assert!(out_text.contains("Summary: 2 files, 0 errors, 1 warnings"));

    let warn_fail = Command::new(ecoa_bin())
        .args([
            "audit",
            dir.path().to_str().unwrap(),
            "--format",
            "jsonl",
            "--fail-on-warning",
        ])
        .output()
        .unwrap();
    assert_eq!(warn_fail.status.code(), Some(1));
}

#[test]
fn audit_stdin_file_list_with_privacy_check_does_not_leak_coordinates() {
    let dir = TempDir::new("ecoa_privacy");
    let wav = dir.path().join("field.wav");
    let guano = b"GUANO|Version: 1.0\nLoc Position: -5.7945 -35.2110\n";
    write_wav(
        &wav,
        16_000,
        &[(b"guan", guano)],
        &insect_pulse_samples(16_000, 1),
    );

    let mut child = Command::new(ecoa_bin())
        .args([
            "audit",
            "--file-list",
            "-",
            "--check-privacy",
            "--format",
            "jsonl",
            "--fail-on-warning",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();

    writeln!(child.stdin.as_mut().unwrap(), "# synthetic manifest").unwrap();
    writeln!(child.stdin.as_mut().unwrap(), "{}", wav.display()).unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("\"has_guano\":true"));
    assert!(stdout.contains("\"location_metadata_detected\":true"));
    assert!(stdout.contains("LOCATION_METADATA_PRESENT"));
    assert!(!stdout.contains("-5.7945"));
    assert!(!stdout.contains("-35.2110"));
}

#[test]
fn audit_threshold_overrides_and_empty_file_exit_codes() {
    let dir = TempDir::new("ecoa_overrides");
    let wav = dir.path().join("short.wav");
    write_wav(&wav, 8_000, &[], &insect_pulse_samples(8_000, 1));
    let empty = dir.path().join("empty.wav");
    fs::write(&empty, b"").unwrap();

    let short_out = Command::new(ecoa_bin())
        .args([
            "audit",
            wav.to_str().unwrap(),
            "--min-duration",
            "2.0",
            "--min-sample-rate",
            "16000",
            "--format",
            "jsonl",
        ])
        .output()
        .unwrap();
    assert_eq!(short_out.status.code(), Some(0));
    let stdout = String::from_utf8(short_out.stdout).unwrap();
    assert!(stdout.contains("SHORT_DURATION"));
    assert!(stdout.contains("LOW_SAMPLE_RATE"));

    let empty_out = Command::new(ecoa_bin())
        .args(["audit", empty.to_str().unwrap(), "--format", "jsonl"])
        .output()
        .unwrap();
    assert_eq!(empty_out.status.code(), Some(1));
    let empty_stdout = String::from_utf8(empty_out.stdout).unwrap();
    assert!(empty_stdout.contains("FILE_EMPTY"));

    let bad_args = Command::new(ecoa_bin())
        .args(["audit", "--profile", "nope", wav.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(bad_args.status.code(), Some(2));
}
