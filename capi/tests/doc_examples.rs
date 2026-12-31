//! Given earlier snippets, the gate still compiles the complete C example and pairs its output.
#![cfg(test)]

use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn complete_example_is_selected_after_earlier_snippets() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let gate = fs::read_to_string(root.join("tools/gate.sh")).expect("gate script");
    let script = gate
        .split_once("<<'PYDOC'\n")
        .expect("documentation extraction step")
        .1
        .split_once("\nPYDOC\n")
        .expect("end of extraction step")
        .0;
    let page = fs::read_to_string(root.join("docs/c-api.md")).expect("C page");
    let folder = std::env::temp_dir().join(format!("capi-doc-example-{}", std::process::id()));
    fs::create_dir_all(folder.join("docs")).expect("page folder");
    fs::create_dir_all(folder.join("target/release")).expect("output folder");
    fs::write(
        folder.join("docs/c-api.md"),
        format!("```c\nthis is an earlier snippet\n```\n```text\nearlier output\n```\n{page}"),
    )
    .expect("page with earlier snippets");
    let extracted = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(&folder)
        .output()
        .expect("extract complete example");
    assert!(
        extracted.status.success(),
        "{}",
        String::from_utf8_lossy(&extracted.stderr)
    );
    let source = folder.join("target/release/capi-example.c");
    let compiled = Command::new("gcc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Wpedantic", "-Werror"])
        .arg("-I")
        .arg(root.join("capi/include"))
        .arg("-fsyntax-only")
        .arg(source)
        .output()
        .expect("compile complete example");
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let complete = page
        .split_once("## Complete example\n")
        .expect("complete example section")
        .1;
    let expected = complete
        .split_once("```text\n")
        .expect("expected output fence")
        .1
        .split_once("```")
        .expect("end of output fence")
        .0;
    assert_eq!(
        fs::read_to_string(folder.join("target/release/capi-example.expected"))
            .expect("extracted output"),
        expected
    );
}
