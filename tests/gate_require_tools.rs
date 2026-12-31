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
        "tools/gate.sh", "tools/gate_tools.sh", "tools/lint.sh",
        "kotlin/gate.sh", "php/gate.sh", "swift/gate.sh", "vb/gate.sh",
    ] {
        let gate = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path),
        ).expect("gate script");
        assert!(!gate.contains("SKIPPED"), "{path}");
    }
}
