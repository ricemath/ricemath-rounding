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
<<<<<<< HEAD
    assert!(wheels.contains("needs: [platform-wheels, sdist, sdist-install]"));
=======
    assert!(wheels.contains("needs: [platform-wheels, sdist, pyodide]"));
>>>>>>> a8dd7f1d0737fd2a3fab12f75c143d667b93ba1c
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

// Build the source package into a new folder under the system temp folder. Returns the archive path.
#[cfg(test)]
fn build_into(tag: &str) -> std::path::PathBuf {
    let out = std::env::temp_dir().join(format!("pyrmath-sdist-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let run = std::process::Command::new("bash")
        .arg("tools/python/build_sdist.sh")
        .arg(&out)
        .output()
        .expect("bash runs build_sdist.sh");
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    std::fs::read_dir(&out)
        .expect("the out folder exists")
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .find(|p| p.to_string_lossy().ends_with(".tar.gz"))
        .expect("the archive exists")
}

#[cfg(test)]
fn archive_member(archive: &std::path::Path, member: &str) -> String {
    let run = std::process::Command::new("tar")
        .arg("-xzOf")
        .arg(archive)
        .arg("--wildcards")
        .arg(member)
        .output()
        .expect("tar runs");
    String::from_utf8_lossy(&run.stdout).into_owned()
}

// Given the build of the source package, when the archive is listed, then it holds PKG-INFO
// with the name, the version and the metadata version of the package, and no egg-info folder.
#[test]
fn archive_holds_pkg_info_with_name_and_version() {
    if packaged() {
        return;
    }
    let archive = build_into("pkginfo");
    let listing = std::process::Command::new("tar")
        .arg("-tzf")
        .arg(&archive)
        .output()
        .expect("tar runs");
    let names = String::from_utf8_lossy(&listing.stdout).into_owned();
    assert!(
        names.lines().any(|l| l.ends_with("/PKG-INFO")),
        "no PKG-INFO in the archive"
    );
    assert!(
        !names.contains(".egg-info"),
        "an egg-info folder is in the archive"
    );
    let pkg_info = archive_member(&archive, "*/PKG-INFO");
    assert!(pkg_info.contains("Name: pyrmathrounding\n"), "{pkg_info}");
    assert!(pkg_info.contains("Version: 0.1.0\n"), "{pkg_info}");
    assert!(pkg_info.contains("Metadata-Version: "), "{pkg_info}");
    assert!(pkg_info.contains("Requires-Python: >=3.10"), "{pkg_info}");
}

// Given the build script, when it runs twice, then both archives have the same bytes.
#[test]
fn two_runs_give_the_same_bytes() {
    if packaged() {
        return;
    }
    let first = std::fs::read(build_into("twice-a")).expect("first archive");
    let second = std::fs::read(build_into("twice-b")).expect("second archive");
    assert!(first == second, "the two archives differ");
}

// Given the build script and the install check, when they are read, then PKG-INFO is made by the
// build backend and the install check compares it with the METADATA of the installed wheel.
#[test]
fn pkg_info_comes_from_the_backend_and_install_check_compares_it() {
    if packaged() {
        return;
    }
    let build = read("tools/python/build_sdist.sh");
    assert!(build.contains("prepare_metadata_for_build_wheel"));
    assert!(build.contains("PKG-INFO"));
    let check = read("tools/python/sdist_install_check.sh");
    assert!(check.contains("PKG-INFO"));
    assert!(check.contains("importlib.metadata"));
    assert!(check.contains("Requires-Python"));
    assert!(check.contains("License-Expression"));
}

// Given the publish workflow, when it is read, then the sdist job checks the source package with a
// pinned twine before the upload.
#[test]
fn sdist_job_runs_twine_check_strict_with_pinned_twine() {
    if packaged() {
        return;
    }
    let wheels = read(".github/workflows/wheels.yml");
    assert!(wheels.contains("twine==6.1.0"), "twine is not pinned");
    let check = wheels
        .find("twine check --strict")
        .expect("twine check --strict is missing");
    let upload = wheels
        .find("name: wheels-sdist")
        .expect("the upload is missing");
    assert!(check < upload, "twine check must run before the upload");
}

// Given the sdist job, when it is read, then the step that installs setuptools comes before the step
// that runs build_sdist.sh.
#[test]
fn sdist_job_installs_setuptools_before_build_sdist() {
    if packaged() {
        return;
    }
    let wheels = read(".github/workflows/wheels.yml");
    let job = wheels.find("  sdist:\n").expect("the sdist job is missing");
    let job = &wheels[job..];
    let install = job
        .find("setuptools==")
        .expect("setuptools is not installed in the sdist job");
    let build = job
        .find("bash tools/python/build_sdist.sh")
        .expect("build_sdist.sh is not run in the sdist job");
    assert!(
        install < build,
        "setuptools must be installed before build_sdist.sh runs"
    );
}
