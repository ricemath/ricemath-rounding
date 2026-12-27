//! Given python/README.md, when it is read, then it has the line `pip install pyrmathrounding`
//! and it does not say that the package is not published. Given a page without the install
//! line, when the check runs, then it fails.

#![cfg(test)]

use std::fs;
use std::path::Path;

// The crate package has no python/ folder, so the page tests return early there.
#[cfg(test)]
fn page() -> Option<String> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/python/README.md");
    if !Path::new(path).is_file() {
        return None;
    }
    Some(fs::read_to_string(path).expect("python/README.md must be readable"))
}

#[cfg(test)]
fn has_install_line(text: &str) -> bool {
    text.lines()
        .any(|line| line.trim() == "pip install pyrmathrounding")
}

#[cfg(test)]
fn says_not_published(text: &str) -> bool {
    let lower = text.to_lowercase();
    lower.contains("not published") || lower.contains("not yet published")
}

#[test]
fn page_has_pip_install_line() {
    let Some(text) = page() else { return };
    assert!(has_install_line(&text));
}

#[test]
fn page_does_not_say_unpublished() {
    let Some(text) = page() else { return };
    assert!(!says_not_published(&text));
}

#[test]
fn install_line_is_before_source_build() {
    let Some(text) = page() else { return };
    let install = text
        .find("pip install pyrmathrounding")
        .expect("install line present");
    let build = text
        .find("### Build from the source")
        .expect("source build section present");
    assert!(install < build);
}

#[test]
fn missing_install_line_fails_the_check() {
    let text = "## Install\n\nBuild the wheel from source.\n";
    assert!(!has_install_line(text));
}
