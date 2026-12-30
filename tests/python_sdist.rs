//! Given the files of the Python source package, when they are read, then the build uses cargo offline
//! and locked with at most 2 jobs, the wheel gets the platform tag, a missing cargo gives one clear text,
//! the gate runs the install check and the sdist job feeds the publish job.

#[cfg(test)]
fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

// The crate package has no tools/ or python/ folder, so these tests return early there.
#[cfg(test)]
fn packaged() -> bool {
    !std::path::Path::new("tools/python/build_sdist.sh").is_file()
}

#[test]
fn backend_builds_offline_locked_with_two_jobs_and_tags_the_platform() {
    if packaged() {
        return;
    }
    let text = read("tools/python/sdist_setup.py");
    for part in [
        "\"--locked\"",
        "\"--offline\"",
        "\"--jobs\", \"2\"",
        "\"--release\"",
    ] {
        assert!(text.contains(part), "{part}");
    }
    assert!(text.contains("return \"py3\", \"none\", plat"));
    assert!(text.contains("root_is_pure = False"));
    assert!(text.contains("needs cargo (Rust"));
    assert!(text.contains("or newer; found:"));
}

#[test]
fn archive_is_the_same_each_run_and_holds_no_library() {
    if packaged() {
        return;
    }
    let text = read("tools/python/build_sdist.sh");
    for part in [
        "--numeric-owner",
        "gzip -n",
        "LC_ALL=C sort",
        "touch -h -d @0",
        "-name '*.so'",
        "-name '*.dll'",
    ] {
        assert!(text.contains(part), "{part}");
    }
    for part in [
        "Cargo.lock",
        ".cargo/config.toml",
        "tests/fixtures",
        "capi/Cargo.toml",
        "LICENSE-MIT",
        "vendor",
    ] {
        assert!(text.contains(part), "{part}");
    }
}

#[test]
fn check_uses_empty_cargo_home_and_no_index_and_gate_runs_it() {
    if packaged() {
        return;
    }
    let text = read("tools/python/sdist_install_check.sh");
    assert!(text.contains("CARGO_HOME=\"$work/cargo-home\""));
    assert!(text.contains("-m pip install --no-index --no-build-isolation"));
    assert!(text.contains("test_replay.py"));
    assert!(read("tools/gate.sh").contains("tools/python/sdist_install_check.sh"));
}

#[test]
fn publish_needs_sdist_and_readme_explains_the_build() {
    if packaged() {
        return;
    }
    let wheels = read(".github/workflows/wheels.yml");
    assert!(wheels.contains("needs: [platform-wheels, sdist, pyodide]"));
    assert!(wheels.contains("name: wheels-sdist"));
    let readme = read("python/README.md");
    assert!(readme.contains("## Build it yourself"));
    assert!(readme.contains("--no-build-isolation"));
    assert!(read("docs/python-notes.md").contains("pilot"));
}

#[test]
fn pyodide_job_pins_tools_and_publish_takes_its_wheel() {
    if packaged() {
        return;
    }
    let wheels = read(".github/workflows/wheels.yml");
    assert!(wheels.contains("  pyodide:\n"));
    assert!(wheels.contains("cibuildwheel==4.4.0"));
    assert!(wheels.contains("CIBW_BUILD: cp314-pyodide_wasm32"));
    assert!(wheels.contains("--platform pyodide"));
    assert!(wheels.contains("name: wheels-pyodide"));
    assert!(wheels.contains("wasm32-unknown-emscripten"));
    assert!(wheels.contains("needs: [platform-wheels, sdist, pyodide]"));
    assert!(wheels.contains("  platform-wheels:\n") && wheels.contains("name: wheels-sdist"));
    let project = read("python/pyproject.toml");
    assert!(project.contains("[tool.cibuildwheel.pyodide]"));
    assert!(project.contains("test_replay.py"));
    assert!(
        read("python/pyrmathrounding/_lib.py")
            .contains("\"emscripten\": \"libricemath_rounding_capi.so\"")
    );
    assert!(read("python/tests/test_replay.py").contains("sys.platform == \"emscripten\""));
}
