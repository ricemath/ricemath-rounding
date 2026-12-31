//! Task guides contain complete Rust and Python examples with checked results.

#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};

#[cfg(test)]
fn guide_root() -> Option<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs").is_dir() {
        eprintln!("guide checks skipped: docs is absent from this package");
        return None;
    }
    Some(root.join("docs/guide"))
}

#[test]
fn index_links_to_complete_task_guides() {
    let Some(folder) = guide_root() else {
        return;
    };
    let index = fs::read_to_string(folder.join("index.md")).expect("guide index");
    let pages: Vec<_> = fs::read_dir(&folder)
        .expect("guide folder")
        .map(|entry| entry.expect("guide entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
        .filter(|path| path.file_name().is_some_and(|name| name != "index.md"))
        .collect();
    assert!((4..=8).contains(&pages.len()), "need four to eight guides");
    assert!(index.contains("## Which function do I need?"));
    for path in pages {
        let name = path.file_name().expect("file name").to_string_lossy();
        assert!(index.contains(&format!("]({name})")), "index omits {name}");
        let page = fs::read_to_string(&path).expect("guide page");
        for part in ["# ", "```rust\n", "```python\n", "## Inputs", "## Errors", "## Pitfalls", "## Related"] {
            assert!(page.contains(part), "{name} lacks {part}");
        }
        assert!(page.lines().count() <= 70, "{name} exceeds 70 lines");
    }
}
