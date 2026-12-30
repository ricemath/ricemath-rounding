//! Given release-ci.yml, wheels.yml and .gitattributes, when they are read, then the jobs call
//! the workflows of this repository and the text files get LF line ends. Every `uses:` line names
//! a local file or an action at a full commit id.

#[cfg(test)]
fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

#[test]
fn release_ci_calls_shared_test_workflow() {
    let text = read(".github/workflows/release-ci.yml");
    assert!(text.contains("uses: ./.github/workflows/platform-tests.yml"));
    assert!(text.contains("tags: ['v*']"));
    assert!(text.contains("workflow_dispatch:"));
    assert!(text.contains("c-library-package: ricemath-rounding-capi"));
    assert!(text.contains("wasm-package: ricemath-rounding-wasm"));
}

#[test]
fn wheels_calls_shared_wheel_workflow_and_publishes_only_on_py_tag() {
    let text = read(".github/workflows/wheels.yml");
    assert!(text.contains("uses: ./.github/workflows/platform-wheels.yml"));
    assert!(text.contains("package-kind: ctypes"));
    assert!(text.contains("python-package: pyrmathrounding"));
    assert!(text.contains("library-stem: ricemath_rounding_capi"));
    assert!(text.contains("tags: ['py-v*']"));
    assert!(!text.contains("tags: ['v*']"));
<<<<<<< HEAD
    assert!(text.contains("needs: [platform-wheels, sdist, sdist-install]"));
=======
    assert!(text.contains("needs: [platform-wheels, sdist, pyodide]"));
>>>>>>> a8dd7f1d0737fd2a3fab12f75c143d667b93ba1c
    assert!(text.contains("name: wheels-sdist"));
    assert!(text.contains("  sdist:\n"));
    assert!(text.contains("os: [ubuntu-24.04, ubuntu-24.04-arm, macos-15, windows-2022]"));
    assert!(text.contains("bash tools/python/sdist_install_check.sh"));
    assert!(text.contains("if: startsWith(github.ref, 'refs/tags/py-v')"));
    assert!(text.contains("environment: pypi"));
    assert!(text.contains("id-token: write"));
}

#[test]
fn no_retired_macos_runner() {
    for file in ["release-ci.yml", "wheels.yml"] {
        let text = read(&format!(".github/workflows/{file}"));
        assert!(!text.contains("macos-13") && !text.contains("macos-14"));
    }
}

#[test]
fn no_file_keeps_version_zero_and_root_crate_is_publishable() {
    let cargo = read("Cargo.toml");
    assert!(!cargo.contains("publish = false"));
    assert!(cargo.contains("version = \"0.1.0\""));
    assert!(cargo.contains("include = ["));
    for file in [
        "capi/Cargo.toml",
        "wasm/Cargo.toml",
        "python/pyproject.toml",
        "CITATION.cff",
    ] {
        assert!(!read(file).contains("0.0.0"), "{file}");
    }
}

#[test]
fn gitattributes_forces_lf() {
    assert!(read(".gitattributes").contains("* text=auto eol=lf"));
}

#[test]
fn maven_workflow_publishes_only_on_v_tag_with_pinned_actions() {
    let text = read(".github/workflows/maven.yml");
    assert!(text.contains("tags: ['v*']"));
    assert!(text.contains("environment: maven-central"));
    assert!(text.contains("startsWith(github.ref, 'refs/tags/v')"));
    assert_eq!(text.matches("environment:").count(), 1);
    for line in text.lines().filter(|l| l.contains("uses:")) {
        let target = line.split("uses:").nth(1).unwrap_or("").trim();
        assert!(!target.starts_with("ricemath/"), "{line}");
        let id = target.split('@').nth(1).unwrap_or("");
        assert!(
            id.len() >= 40 && id[..40].chars().all(|c| c.is_ascii_hexdigit()),
            "{line}"
        );
    }
}

#[test]
fn java_pom_has_central_fields_and_cargo_version() {
    let pom = read("java/pom.xml");
    let cargo = read("Cargo.toml");
    let version = cargo
        .lines()
        .find_map(|l| l.strip_prefix("version = \"")?.strip_suffix('"'))
        .unwrap_or("");
    assert!(pom.contains(&format!("<version>{version}</version>")));
    for tag in [
        "<groupId>com.ricemath",
        "<artifactId>ricemath-rounding<",
        "<scm>",
        "<developer>",
        "<url>https://ricemath.com</url>",
    ] {
        assert!(pom.contains(tag), "{tag}");
    }
    assert!(pom.contains("MIT") && pom.contains("Apache"));
    assert!(!pom.contains("<dependencies>"));
}

#[test]
fn every_uses_line_is_local_or_pinned_and_names_no_ricemath_repository() {
    let dir = std::fs::read_dir(".github/workflows").unwrap_or_else(|e| panic!("{e}"));
    let mut seen = 0;
    for entry in dir.flatten() {
        let path = entry.path().to_string_lossy().into_owned();
        if !std::path::Path::new(&path)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("yml"))
        {
            continue;
        }
        for line in read(&path)
            .lines()
            .filter(|l| l.trim_start().trim_start_matches("- ").starts_with("uses:"))
        {
            seen += 1;
            let target = line
                .split("uses:")
                .nth(1)
                .unwrap_or("")
                .split('#')
                .next()
                .unwrap_or("")
                .trim();
            assert!(!target.starts_with("ricemath/"), "{path}: {line}");
            if target.starts_with("./") {
                continue;
            }
            let id = target.split('@').nth(1).unwrap_or("");
            assert!(
                id.len() == 40 && id.chars().all(|c| c.is_ascii_hexdigit()),
                "{path}: {line}"
            );
        }
    }
    assert!(seen > 10);
}

#[test]
fn local_workflow_files_exist_and_no_ci_source_folder_remains() {
    for file in ["platform-wheels.yml", "platform-tests.yml"] {
        assert!(
            !read(&format!(".github/workflows/{file}")).is_empty(),
            "{file}"
        );
    }
    assert!(!std::path::Path::new("docs/sources/ci").exists());
}

#[test]
fn platform_tests_test_the_unpacked_package_in_each_job() {
    let text = read(".github/workflows/platform-tests.yml");
    assert_eq!(text.matches("tar -xzf").count(), 3);
    assert_eq!(text.matches("expected exactly one .crate file").count(), 3);
    assert!(text.contains("cygpath -u"));
    assert!(text.contains("CROSS_CONFIG"));
}
