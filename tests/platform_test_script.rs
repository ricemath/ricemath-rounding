//! Given platform-tests.yml, when the Alpine script finds the .crate file in a folder with one,
//! none or two such files, then the script exits 0, 1 and 1. Also, the emulator step of the
//! emulated job runs before the cross test step.

#![cfg(test)]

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
