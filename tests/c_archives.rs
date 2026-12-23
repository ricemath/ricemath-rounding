//! Given .github/workflows/c-release.yml and docs/c-api.md, when they are read, then the workflow
//! pins actions, publishes only on tags, builds six targets and names SHA256SUMS, and the page
//! names the download, the checksum check and the six platforms.

#[cfg(test)]
fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

#[cfg(test)]
const TARGETS: [&str; 6] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
    "aarch64-pc-windows-msvc",
];

#[test]
fn workflow_pins_every_action_to_a_full_commit_id() {
    let text = read(".github/workflows/c-release.yml");
    let mut count = 0;
    for line in text
        .lines()
        .filter(|l| l.trim_start().starts_with("- uses:"))
    {
        let at = line.split('@').nth(1).unwrap_or_default();
        let id: String = at.chars().take_while(char::is_ascii_hexdigit).collect();
        assert_eq!(id.len(), 40, "unpinned action: {line}");
        assert!(!line.contains("ricemath/"));
        count += 1;
    }
    assert!(count >= 4);
}

#[test]
fn workflow_has_no_retired_runner_and_uses_library_names() {
    let text = read(".github/workflows/c-release.yml");
    assert!(!text.contains("macos-13") && !text.contains("macos-14"));
    assert!(text.contains("LIB_CAPI_PACKAGE: ricemath-rounding-capi"));
    assert!(text.contains("LIB_CAPI_FILE: ricemath_rounding_capi"));
    assert!(text.contains("LIB_HEADER: ricemath_rounding.h"));
    assert!(!text.contains("roots"));
}

#[test]
fn workflow_publishes_only_on_version_tags() {
    let text = read(".github/workflows/c-release.yml");
    assert!(text.contains("tags: ['v*', 'c-v*']"));
    assert!(text.contains("workflow_dispatch:"));
    assert!(text.contains("github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v')"));
}

#[test]
fn build_and_publish_lists_have_six_targets() {
    let text = read(".github/workflows/c-release.yml");
    let (build, publish) = text.split_once("  release:").unwrap_or_default();
    for t in TARGETS {
        assert!(build.contains(&format!("- target: {t}")), "build lacks {t}");
        assert!(publish.contains(t), "publish lacks {t}");
    }
    assert!(build.contains("os: windows-11-arm"));
    assert!(build.contains("arm64"));
    assert!(publish.contains("-eq 6"));
}

#[test]
fn release_checksum_file_is_sha256sums() {
    let text = read(".github/workflows/c-release.yml");
    assert!(text.contains("sha256sum *.tar.gz *.zip > SHA256SUMS\n"));
    assert!(!text.contains("SHA256SUMS.txt"));
}

#[test]
fn c_api_page_names_download_checksum_and_platforms() {
    let text = read("docs/c-api.md");
    assert!(text.contains("## Prebuilt archives"));
    assert!(text.contains("sha256sum -c SHA256SUMS"));
    assert!(text.contains("-L"));
    for t in TARGETS {
        assert!(text.contains(t), "page lacks {t}");
    }
}
