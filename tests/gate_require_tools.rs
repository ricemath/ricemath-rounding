//! The gate stops at once and names each missing tool (`tools/gate_tools.sh`).
use std::process::Command;

#[cfg(test)]
fn repository_checks_available() -> bool {
    let available = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tools/gate_tools.sh")
        .is_file();
    assert!(
        available || std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
        "repository gate checks are required"
    );
    available
}

#[cfg(test)]
fn run(path: &str, tools: &str) -> (Option<i32>, String) {
    let script = format!(". tools/gate_tools.sh; require_tools {tools}");
    let out = Command::new("/bin/bash")
        .args(["-c", &script])
        .env("PATH", path)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("bash runs");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn missing_tool_fails_and_is_named() {
    if !repository_checks_available() {
        return;
    }
    let (code, err) = run(
        "/bin",
        "ls definitely-missing-tool-a definitely-missing-tool-b",
    );
    assert_eq!(code, Some(1));
    assert!(err.contains("MISSING TOOL: definitely-missing-tool-a"));
    assert!(err.contains("MISSING TOOL: definitely-missing-tool-b"));
    assert!(!err.contains("MISSING TOOL: ls"));
}

#[test]
fn present_tools_pass() {
    if !repository_checks_available() {
        return;
    }
    let (code, err) = run("/bin:/usr/bin", "ls");
    assert_eq!(code, Some(0), "{err}");
}

#[test]
fn gate_has_no_skipped_line_for_a_missing_tool() {
    if !repository_checks_available() {
        return;
    }
    for path in [
        "tools/gate.sh",
        "tools/gate_tools.sh",
        "tools/lint.sh",
        "kotlin/gate.sh",
        "php/gate.sh",
        "swift/gate.sh",
        "vb/gate.sh",
    ] {
        let gate =
            std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
                .expect("gate script");
        assert!(!gate.contains("SKIPPED"), "{path}");
    }
}

#[test]
fn missing_modules_and_targets_are_named_together() {
    if !repository_checks_available() {
        return;
    }
    let (code, err) = run(
        "/bin:/usr/bin",
        "perl:Definitely::Missing::GateTool python:definitely_missing_gate_tool rust-target:definitely-missing-target",
    );
    assert_eq!(code, Some(1));
    for name in [
        "perl:Definitely::Missing::GateTool",
        "python:definitely_missing_gate_tool",
        "rust-target:definitely-missing-target",
    ] {
        assert!(err.contains(&format!("MISSING TOOL: {name}")), "{err}");
    }
}

#[test]
fn gate_startup_reports_missing_tools_before_any_step() {
    if !repository_checks_available() {
        return;
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let gate = std::fs::read_to_string(root.join("tools/gate.sh")).expect("gate.sh");
    // Run only the startup code. The complete gate belongs to the merge checks.
    let (startup, _) = gate.split_once("\nstep() {").expect("step function");
    let out = Command::new("/bin/bash")
        .args(["-c", startup, "tools/gate.sh"])
        .current_dir(root)
        .env("PATH", "/bin:/usr/bin")
        .env("HOME", root.join("target/absent-gate-home"))
        .env("RICEMATH_JS_TOOLS", root.join("target/absent-js-tools"))
        .env_remove("SKYBUILD_REVIEW_BASE")
        .output()
        .expect("bash runs startup");
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("MISSING TOOL: tsc"), "{err}");
    assert!(
        err.contains("MISSING TOOL: node-module:typescript-eslint"),
        "{err}"
    );
    assert!(!String::from_utf8_lossy(&out.stdout).contains("== "));
}

#[test]
fn present_modules_pass() {
    if !repository_checks_available() {
        return;
    }
    let (code, err) = run("/bin:/usr/bin", "perl:strict python:sys");
    assert_eq!(code, Some(0), "{err}");
}

#[test]
fn standalone_package_checks_pass_and_repository_checks_are_required() {
    if !repository_checks_available() {
        return;
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = std::env::temp_dir().join(format!("gate-package-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temporary package directory");
    let binary = dir.join("gate-tests");
    let compile = Command::new("rustc")
        .args(["--edition=2024", "--test"])
        .arg(root.join("tests/gate_require_tools.rs"))
        .arg("-o")
        .arg(&binary)
        .env("CARGO_MANIFEST_DIR", &dir)
        .output()
        .expect("compile standalone tests");
    assert!(compile.status.success(), "{compile:?}");
    let standalone = Command::new(&binary)
        .env_remove("RICEMATH_REPO_TESTS")
        .output()
        .expect("standalone checks run");
    assert!(standalone.status.success(), "{standalone:?}");
    let required = Command::new(&binary)
        .args(["--exact", "present_tools_pass"])
        .env("RICEMATH_REPO_TESTS", "1")
        .output()
        .expect("repository checks run");
    assert!(
        !required.status.success(),
        "missing scripts must fail in the gate"
    );
    assert!(
        String::from_utf8_lossy(&required.stdout).contains("repository gate checks are required")
    );
    std::fs::remove_dir_all(dir).expect("remove temporary package directory");
}
