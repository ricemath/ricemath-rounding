//! Given the release workflows, go/ and docs/release-first.md, when they are read, then the workflows
//! publish only for their own tag and hold no stored token, go/ has its licence files and the document names each registry.

#[cfg(test)]
fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

#[cfg(test)]
const FILES: [&str; 4] = [
    ".github/workflows/release.yml",
    ".github/workflows/npm.yml",
    ".github/workflows/cpan.yml",
    ".github/workflows/python-pure.yml",
];

#[test]
fn workflows_have_no_registry_secret_and_pin_actions() {
    for file in FILES {
        let text = read(file);
        assert!(text.contains("\njobs:\n"), "{file}: no jobs");
        assert!(text.contains("workflow_dispatch:"), "{file}");
        assert!(!text.contains("secrets."), "{file}: secret");
        for line in text.lines().filter(|l| l.contains("uses:")) {
            let (_, id) = line.split_once('@').expect("pinned");
            let id = id.split_whitespace().next().unwrap_or("");
            assert!(
                id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()),
                "{file}: {line}"
            );
        }
    }
}

#[test]
fn each_workflow_publishes_for_its_own_tag() {
    assert!(read(FILES[0]).contains("tags: [\"v*\"]"));
    assert!(read(FILES[1]).contains("tags: ['npm-v*']"));
    assert!(read(FILES[1]).contains("startsWith(github.ref_name, 'npm-v')"));
    let cpan = read(FILES[2]);
    assert!(cpan.contains("tags: [\"perl-v*\"]"));
    assert!(!cpan.contains("refs/tags/v'"));
    assert!(std::path::Path::new("perl/Makefile.PL").exists());
    let pure = read(FILES[3]);
    assert!(pure.contains("tags: ['pure-v*']"));
    assert!(pure.contains("startsWith(github.ref, 'refs/tags/pure-v')"));
}

#[test]
fn go_has_licence_files_and_module_path() {
    for name in ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"] {
        let own = read(&format!("go/{name}"));
        assert!(!own.is_empty() && own == read(name), "go/{name}");
    }
    assert!(read("go/go.mod").starts_with("module ricemath.com/rounding\n"));
}

#[test]
fn release_document_names_registries_tags_and_checks() {
    let text = read("docs/release-first.md");
    for word in [
        "crates.io",
        "npm",
        "CPAN",
        "Go",
        "`v<version>`",
        "`npm-v<version>`",
        "`perl-v<version>`",
        "`go/v<version>`",
        "Check:",
    ] {
        assert!(text.contains(word), "missing {word}");
    }
}
