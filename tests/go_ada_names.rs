//! Given the Go module and the Ada package file, when the check runs, then the names and fields
//! of the release are there. The folders go/ and ada/ are read at run time. When a folder is not
//! in the unpacked crate, the test prints a message and passes.

#![cfg(test)]

use std::fs;
use std::path::PathBuf;

/// The text of a file under the repository root, or `None` when its folder is not there.
#[cfg(test)]
fn read_or_skip(folder: &str, name: &str) -> Option<String> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if !root.join(folder).is_dir() {
        eprintln!("skipped: folder {folder}/ is not in this package");
        return None;
    }
    let path = root.join(folder).join(name);
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    Some(text)
}

/// The value of `key = "..."` at the start of a line, or `None`.
#[cfg(test)]
fn toml_value(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let rest = line.strip_prefix(key)?.trim_start();
        let rest = rest.strip_prefix('=')?.trim();
        rest.strip_prefix('"')?.strip_suffix('"').map(str::to_owned)
    })
}

#[test]
fn go_module_path_and_package_comment() {
    let Some(mod_text) = read_or_skip("go", "go.mod") else {
        return;
    };
    assert!(
        mod_text.starts_with("module ricemath.com/rounding\n"),
        "go/go.mod module line is not ricemath.com/rounding"
    );
    assert!(
        mod_text.contains("\ngo 1.24\n"),
        "go/go.mod must say go 1.24"
    );
    assert!(
        !mod_text.contains("require"),
        "go/go.mod must have no require line"
    );

    let doc = read_or_skip("go", "doc.go").expect("go/doc.go is in go/");
    assert!(
        doc.starts_with("// Package rounding "),
        "go/doc.go has no package comment for rounding"
    );
    assert!(
        doc.contains("\npackage rounding\n"),
        "go/doc.go must be package rounding"
    );
    assert!(
        doc.contains("//\tgot, err := rounding.RoundDecimals("),
        "go/doc.go needs one example"
    );
    assert!(
        doc.contains("docs/go.md"),
        "go/doc.go must name where the functions are listed"
    );
    assert!(
        doc.contains("ricemath.com/rounding"),
        "go/doc.go must name the module path"
    );

    let rounding = read_or_skip("go", "rounding.go").expect("go/rounding.go is in go/");
    assert!(
        !rounding.contains("// Package rounding"),
        "the package comment must be only in go/doc.go"
    );
}

#[test]
fn ada_package_fields() {
    let Some(alire) = read_or_skip("ada", "alire.toml") else {
        return;
    };
    assert_eq!(
        toml_value(&alire, "name").as_deref(),
        Some("ricemath_rounding")
    );
    assert_eq!(
        toml_value(&alire, "licenses").as_deref(),
        Some("MIT OR Apache-2.0")
    );
    assert_eq!(
        toml_value(&alire, "website").as_deref(),
        Some("https://ricemath.com")
    );
    assert!(
        alire.contains("authors = [\"Kevin J. Rice\"]"),
        "ada/alire.toml authors differ"
    );
    let spec = read_or_skip("ada", "src/ricemath_rounding.ads").expect("ada spec is in ada/");
    assert!(
        spec.lines()
            .any(|l| l.trim_start().starts_with("package Ricemath_Rounding is")),
        "ada/src/ricemath_rounding.ads must declare package Ricemath_Rounding"
    );
    let cargo = fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
        .expect("Cargo.toml");
    assert_eq!(
        toml_value(&alire, "version"),
        toml_value(&cargo, "version"),
        "ada/alire.toml version differs from Cargo.toml"
    );
}
