//! Given `tools/gate_scope.py`, when its self-test runs with python3, then it ends with exit code 0.
//! Without python3 or without the file (the crate package has no tools/), the test prints a
//! message and passes.

#![cfg(test)]

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_ends_with_zero() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.is_file() {
        println!("skipped: tools/gate_scope.py is not in this package");
        return;
    }
    let run = Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg("--self-test")
        .current_dir(root)
        .output();
    match run {
        Ok(out) => {
            let text = String::from_utf8_lossy(&out.stdout);
            assert!(out.status.success(), "gate_scope self-test failed: {text}");
        }
        Err(err) => println!("skipped: python3 is not available ({err})"),
    }
}
