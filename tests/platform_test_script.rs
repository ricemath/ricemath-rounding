//! Given platform-tests.yml, when the Alpine script finds the .crate file in a folder with one,
//! none or two such files, then the script exits 0, 1 and 1. Also, the emulator step of the
//! emulated job runs before the cross test step.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[cfg(test)]
fn workflow() -> String {
    fs::read_to_string(".github/workflows/platform-tests.yml").unwrap_or_default()
}

// The script block is taken from the workflow text, so the test runs the same lines that CI runs.
// Justification: the test must not copy the script, or a change in CI would not be tested.
#[cfg(test)]
fn finder_block() -> String {
    let text = workflow();
    let lines: Vec<&str> = text.lines().collect();
    let start = lines
        .iter()
        .position(|line| line.trim_start().starts_with("package_root="))
        .unwrap_or(0);
    let end = lines
        .iter()
        .position(|line| line.trim_start().starts_with("mkdir -p /tmp/unpacked"))
        .unwrap_or(lines.len());
    lines[start..end].join("\n")
}

#[cfg(test)]
fn run_finder(case: &str, crate_files: usize) -> i32 {
    let dir: PathBuf =
        std::env::temp_dir().join(format!("platform-test-{}-{}", std::process::id(), case));
    let package = dir.join("target").join("package");
    fs::create_dir_all(&package).unwrap_or_default();
    for n in 0..crate_files {
        fs::write(
            package.join(format!("ricemath-rounding-0.{n}.0.crate")),
            b"x",
        )
        .unwrap_or_default();
    }
    let status = Command::new("sh")
        .arg("-eu")
        .arg("-c")
        .arg(finder_block())
        .current_dir(&dir)
        .env("CRATE_NAME", "ricemath-rounding")
        .env_remove("CARGO_TARGET_DIR")
        .status()
        .unwrap_or_else(|_| std::process::exit(2));
    let _ = fs::remove_dir_all(&dir);
    status.code().unwrap_or(-1)
}

#[test]
fn alpine_finder_exits_zero_with_one_crate_file() {
    assert_eq!(run_finder("one", 1), 0);
}

#[test]
fn alpine_finder_exits_one_with_no_crate_file() {
    assert_eq!(run_finder("none", 0), 1);
}

#[test]
fn alpine_finder_exits_one_with_two_crate_files() {
    assert_eq!(run_finder("two", 2), 1);
}

#[test]
fn emulator_step_runs_before_cross_test_step() {
    let text = workflow();
    let (_, emulated) = text.split_once("\n  emulated:\n").unwrap_or(("", ""));
    let register = emulated
        .find("tonistiigi/binfmt --install all")
        .unwrap_or(usize::MAX);
    let version = emulated
        .find("tonistiigi/binfmt --version")
        .unwrap_or(usize::MAX);
    let cross = emulated.find("cross test --release").unwrap_or(0);
    assert!(register < version);
    assert!(version < cross);
    assert!(emulated.contains("matrix.target == 's390x-unknown-linux-gnu'"));
    assert!(emulated.contains("matrix.target == 'powerpc64le-unknown-linux-gnu'"));
}

// The emulator-version step text is taken from the workflow, so the test runs the lines that CI runs.
// Justification: a copy of the step could pass while the workflow stays broken.
#[cfg(unix)]
#[cfg(test)]
fn emulator_step_block() -> String {
    let text = workflow();
    let lines: Vec<&str> = text.lines().collect();
    let start = lines
        .iter()
        .position(|line| line.contains("name: Check emulator version"))
        .unwrap_or(0);
    let end = lines
        .iter()
        .skip(start)
        .position(|line| line.contains("- name: Test root package"))
        .map_or(lines.len(), |offset| start + offset);
    let body_start = lines[start..end]
        .iter()
        .position(|line| line.trim_end().ends_with("run: |"))
        .map_or(start, |offset| start + offset + 1);
    lines[body_start..end].join("\n")
}

// Runs the step with a docker stand-in on PATH. The stand-in writes `stderr_text` to standard
// error and nothing to standard output, as the real binfmt image does.
// Justification: the bug was a step that read only standard output, so the stand-in must use stderr.
#[cfg(unix)]
#[cfg(test)]
fn run_emulator_step(case: &str, stderr_text: &str) -> i32 {
    use std::os::unix::fs::PermissionsExt;
    let dir: PathBuf =
        std::env::temp_dir().join(format!("platform-emulator-{}-{}", std::process::id(), case));
    let bin = dir.join("bin");
    fs::create_dir_all(&bin).unwrap_or_default();
    let docker = bin.join("docker");
    let script = format!("#!/bin/sh\nprintf '%s\\n' '{stderr_text}' >&2\n");
    fs::write(&docker, script).unwrap_or_default();
    fs::set_permissions(&docker, fs::Permissions::from_mode(0o755)).unwrap_or_default();
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let status = Command::new("bash")
        .arg("-e")
        .arg("-c")
        .arg(emulator_step_block())
        .current_dir(&dir)
        .env("PATH", path)
        .status()
        .unwrap_or_else(|_| std::process::exit(2));
    let _ = fs::remove_dir_all(&dir);
    status.code().unwrap_or(-1)
}

#[test]
#[cfg(unix)]
fn emulator_version_is_read_from_standard_error() {
    assert_eq!(run_emulator_step("stderr", "binfmt version 9.0.1"), 0);
}

#[test]
#[cfg(unix)]
fn emulator_step_fails_when_no_version_is_printed() {
    assert_eq!(run_emulator_step("silent", ""), 1);
}

#[test]
#[cfg(unix)]
fn emulator_step_fails_below_major_version_eight() {
    assert_eq!(run_emulator_step("old", "binfmt version 7.0.0"), 1);
}
