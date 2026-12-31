//! Given the guide index, when checked, then it links to at least four complete guides.
//! Given each guide, when its Rust and Python programs run, then all results match.
//! Given a wrong result in either language, when run, then an assertion fails.

#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::OnceLock;

#[cfg(test)]
fn guide_root() -> Option<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs").is_dir() {
        eprintln!("guide checks skipped: docs is absent from this package");
        return None;
    }
    let readme = fs::read_to_string(root.join("README.md")).expect("README");
    let link = readme
        .find("](docs/guide/index.md)")
        .expect("README guide link");
    assert!(link > readme.find("## Install").expect("installation heading"));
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
        for part in [
            "# ",
            "```rust\n",
            "```python\n",
            "## Inputs",
            "## Errors",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(page.contains(part), "{name} lacks {part}");
        }
        assert!(page.lines().count() <= 70, "{name} exceeds 70 lines");
        check_links(&folder, &page);
    }
    check_links(&folder, &index);
}

/// Resolve local page links relative to their page folder.
#[cfg(test)]
fn check_links(folder: &Path, page: &str) {
    for tail in page.split("](").skip(1) {
        let link = tail.split(')').next().expect("link target");
        let file = link.split('#').next().expect("file target");
        assert!(folder.join(file).is_file(), "missing link target: {link}");
    }
}

/// Extract every fenced program. Reject incomplete fences and unchecked languages.
#[cfg(test)]
fn programs(page: &str) -> Vec<(&str, &str)> {
    let mut rest = page;
    let mut out = Vec::new();
    while let Some((_, tail)) = rest.split_once("```") {
        let (language, tail) = tail.split_once('\n').expect("fence language");
        assert!(
            matches!(language, "rust" | "python"),
            "unchecked {language} block"
        );
        let (code, tail) = tail.split_once("```").expect("closing fence");
        out.push((language, code));
        rest = tail;
    }
    out
}

/// Build the library and its dependencies once, without a network connection.
#[cfg(test)]
fn library() -> &'static Path {
    static LIBRARY: OnceLock<PathBuf> = OnceLock::new();
    LIBRARY.get_or_init(|| {
        let folder = std::env::temp_dir().join(format!("guide-library-{}", std::process::id()));
        fs::create_dir_all(&folder).expect("library folder");
        let output = folder.join("debug/libricemath_rounding.rlib");
        let built = Command::new("cargo")
            .args([
                "build",
                "--offline",
                "--locked",
                "--package=ricemath-rounding",
                "--lib",
                "--manifest-path",
            ])
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
            .arg("--target-dir")
            .arg(&folder)
            .output()
            .expect("Cargo library build runs");
        assert!(
            built.status.success(),
            "{}",
            String::from_utf8_lossy(&built.stderr)
        );
        output
    })
}

/// Find dependency libraries in both flat and per-crate Cargo build folders.
#[cfg(test)]
fn compiler() -> Command {
    let mut command = Command::new("rustc");
    let mut folders = vec![library().parent().expect("library folder").to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder).expect("build folder") {
            let path = entry.expect("build entry").path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|ext| ext == "rlib") {
                command
                    .arg("-L")
                    .arg(format!("dependency={}", folder.display()));
            }
        }
    }
    command
}

/// Build the C boundary for Python checks in a fresh checkout too.
#[cfg(test)]
fn c_library() -> &'static Path {
    static LIBRARY: OnceLock<PathBuf> = OnceLock::new();
    LIBRARY.get_or_init(|| {
        let folder = library().parent().expect("library folder");
        let output = folder.join(format!(
            "{}ricemath_rounding_capi{}",
            std::env::consts::DLL_PREFIX,
            std::env::consts::DLL_SUFFIX
        ));
        let built = compiler()
            .args([
                "--edition=2024",
                "--crate-type=cdylib",
                "--crate-name=ricemath_rounding_capi",
                "--extern",
            ])
            .arg(format!("ricemath_rounding={}", library().display()))
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("capi/src/lib.rs"))
            .arg("-o")
            .arg(&output)
            .output()
            .expect("C library build runs");
        assert!(
            built.status.success(),
            "{}",
            String::from_utf8_lossy(&built.stderr)
        );
        output
    })
}

/// Run the exact page text. Assertions on the page check its stated results.
#[cfg(test)]
fn run_program(language: &str, code: &str, label: &str) -> Output {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if language == "python" {
        return Command::new("python3")
            .args(["-B", "-c", code])
            .env("PYTHONPATH", root.join("python"))
            .env("RICEMATH_ROUNDING_LIB", c_library())
            .current_dir(root)
            .output()
            .expect("Python runs");
    }
    let folder = std::env::temp_dir().join(format!("guide-{label}-{}", std::process::id()));
    fs::create_dir_all(&folder).expect("example folder");
    let source = folder.join("example.rs");
    let binary = folder.join(format!("example{}", std::env::consts::EXE_SUFFIX));
    fs::write(&source, code).expect("example source");
    let built = compiler()
        .args(["--edition=2024", "--extern"])
        .arg(format!("ricemath_rounding={}", library().display()))
        .arg(&source)
        .arg("-o")
        .arg(&binary)
        .output()
        .expect("rustc runs");
    assert!(
        built.status.success(),
        "{label}: {}",
        String::from_utf8_lossy(&built.stderr)
    );
    Command::new(binary).output().expect("example runs")
}

#[test]
fn every_guide_program_runs() {
    let Some(folder) = guide_root() else {
        return;
    };
    for entry in fs::read_dir(folder).expect("guide folder") {
        let path = entry.expect("guide entry").path();
        if path.extension().is_none_or(|ext| ext != "md") {
            continue;
        }
        let name = path.file_stem().expect("page name").to_string_lossy();
        let page = fs::read_to_string(&path).expect("guide page");
        let blocks = programs(&page);
        if name == "index" {
            assert!(blocks.is_empty(), "index must link to the checked examples");
            continue;
        }
        assert_eq!(blocks.len(), 2, "{name}: need Rust and Python programs");
        for (language, code) in blocks {
            let run = run_program(language, code, &name);
            assert!(
                run.status.success(),
                "{name} ({language}): {}",
                String::from_utf8_lossy(&run.stderr)
            );
        }
    }
}

/// Mutate an actual guide result. Require a runtime assertion failure, not a build failure.
#[cfg(test)]
fn wrong_result_fails(language: &str, before: &str, after: &str, diagnostic: &str) {
    let Some(folder) = guide_root() else {
        return;
    };
    let page = fs::read_to_string(folder.join("round-decimal-places.md")).expect("decimal guide");
    let (_, code) = programs(&page)
        .into_iter()
        .find(|(kind, _)| *kind == language)
        .expect("language example");
    assert!(code.contains(before), "mutation target missing");
    let bad = code.replacen(before, after, 1);
    let run = run_program(language, &bad, &format!("wrong-{language}"));
    assert!(!run.status.success(), "wrong result passed");
    assert!(
        String::from_utf8_lossy(&run.stderr).contains(diagnostic),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
fn wrong_rust_guide_result_fails() {
    wrong_result_fails("rust", "length_m, 2.68", "length_m, 2.69", "assertion");
}

#[test]
fn wrong_python_guide_result_fails() {
    wrong_result_fails("python", "== 2.68", "== 2.69", "AssertionError");
}
