//! Given python-pure/, its workflow and the gate, when they are read, then the package has no compiled
//! file, the workflow tests Python 3.10 to 3.14 on three systems and publishes through a trusted publisher,
//! and the gate runs the package tests.

#[cfg(test)]
fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

#[test]
fn workflow_tests_three_systems_and_five_pythons() {
    let text = read(".github/workflows/python-pure.yml");
    for word in [
        "ubuntu-24.04",
        "macos-15",
        "windows-2022",
        "'3.10'",
        "'3.11'",
        "'3.12'",
        "'3.13'",
        "'3.14'",
    ] {
        assert!(text.contains(word), "missing {word}");
    }
}

#[test]
fn workflow_publishes_with_a_trusted_publisher_for_its_tag() {
    let text = read(".github/workflows/python-pure.yml");
    assert!(text.contains("environment: pypi"));
    assert!(text.contains("id-token: write"));
    assert!(text.contains("tags: ['pure-v*']"));
    assert!(!text.contains("secrets."));
    assert!(!text.contains("password:"));
}

#[test]
fn gate_runs_the_package_tests_ruff_and_mypy() {
    let text = read("tools/gate.sh");
    assert!(text.contains("python3 -I python-pure/tests/test_replay.py"));
    assert!(text.contains("python3 -I python-pure/tests/test_pure.py"));
    assert!(text.contains("ruff check --config python-pure/ruff.toml"));
    assert!(text.contains("mypy --strict python-pure/pyrmathrounding_pure"));
}

#[test]
fn package_declares_pure_python_only() {
    let text = read("python-pure/pyproject.toml");
    assert!(text.contains("name = \"pyrmathrounding-pure\""));
    assert!(text.contains("build-backend = \"setuptools.build_meta\""));
    assert!(text.contains("dependencies = []"));
    assert!(!text.contains(".so") && !text.contains(".dll") && !text.contains(".dylib"));
    for name in ["LICENSE-MIT", "LICENSE-APACHE"] {
        assert_eq!(
            read(&format!("python-pure/{name}")),
            read(&format!("python/{name}")),
            "{name}"
        );
    }
}
