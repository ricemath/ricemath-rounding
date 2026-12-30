//! Given the page `docs/pages/examples.md`, when each program that it shows is run, then the
//! program text on the page is the file text and the output is the text on the page. Given the
//! page, then it shows at least three examples.

#![cfg(test)]

use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[cfg(test)]
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Return the text between the fence that starts with `open` and the next fence, after `from`.
#[cfg(test)]
fn block<'a>(page: &'a str, open: &str, from: usize) -> Option<(&'a str, usize)> {
    let start = page.get(from..)?.find(open)? + from + open.len();
    let end = page.get(start..)?.find("```")? + start;
    Some((page.get(start..end)?, end + 3))
}

#[test]
fn examples_page_programs_run_and_match() {
    let page = fs::read_to_string(root().join("docs/pages/examples.md")).expect("page");
    let mut at = 0;
    let mut count = 0;
    while let Some((code, next)) = block(&page, "```rust\n", at) {
        let (output, after) = block(&page, "```text\n", next).expect("output block");
        let name = page
            .get(
                ..at.max(0)
                    + page
                        .get(at..)
                        .expect("tail")
                        .find("```rust")
                        .expect("fence"),
            )
            .and_then(|head| head.rfind("Program: `examples/"))
            .map(|i| &page[i + "Program: `examples/".len()..])
            .and_then(|s| s.split('`').next())
            .expect("program name");
        let file = fs::read_to_string(root().join("examples").join(name)).expect("program file");
        assert_eq!(code.trim_end(), file.trim_end(), "{name}: text differs");
        let stem = name.trim_end_matches(".rs");
        let run = Command::new(env!("CARGO"))
            .args(["run", "-q", "--offline", "--example", stem])
            .current_dir(root())
            .output()
            .expect("cargo runs");
        assert!(
            run.status.success(),
            "{stem}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&run.stdout).trim_end(),
            output.trim_end(),
            "{stem}"
        );
        count += 1;
        at = after;
    }
    assert!(count >= 3, "only {count} examples");
}
