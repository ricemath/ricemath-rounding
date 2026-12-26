//! Given the repository, when `tools/check_pages.py` runs, then it exits 0. Given a page without
//! the footer, when the check runs, then it fails and names the page.

#![cfg(test)]

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

#[cfg(test)]
fn run_check(root: &str) -> Output {
    Command::new("python3")
        .arg("-I")
        .arg(format!("{root}/tools/check_pages.py"))
        .output()
        .expect("python3 must run")
}

#[test]
fn repository_pages_pass() {
    let out = run_check(env!("CARGO_MANIFEST_DIR"));
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn page_without_footer_fails_and_is_named() {
    let dir: PathBuf = std::env::temp_dir().join(format!("user-pages-{}", std::process::id()));
    fs::create_dir_all(dir.join("tools")).expect("temp folder");
    let script =
        fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tools/check_pages.py")).expect("script");
    fs::write(dir.join("tools/check_pages.py"), script).expect("copy script");
    fs::write(dir.join("README.md"), "# x\n\n## Release notes\n").expect("page");
    let out = run_check(dir.to_str().expect("path"));
    let err = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(!out.status.success());
    assert!(err.contains("README.md: missing: justanyone.com"), "{err}");
}
