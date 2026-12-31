//! The gate stops at once and names each missing tool (`tools/gate_tools.sh`).
use std::process::Command;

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
    let (code, err) = run("/bin:/usr/bin", "ls");
    assert_eq!(code, Some(0), "{err}");
}

#[test]
fn gate_has_no_skipped_line_for_a_missing_tool() {
    let gate = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tools/gate.sh"))
        .expect("gate.sh");
    assert!(!gate.contains("SKIPPED"));
}
