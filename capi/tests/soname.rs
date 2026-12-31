//! Linux check: the shared library has the SONAME lib<name>.so, and a program linked
//! with its full path records only the short name as NEEDED.
#![cfg(target_os = "linux")]

use std::path::PathBuf;
use std::process::Command;

#[cfg(test)]
fn built_library() -> Option<PathBuf> {
    let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let target_dir = std::env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| workspace.join("target"), PathBuf::from);
    let mut roots = vec![target_dir];
    if let Some(configured) = std::env::var_os("CARGO_TARGET_DIR") {
        let configured = PathBuf::from(configured);
        if configured != workspace.join("target") {
            roots.push(workspace.join("target"));
        }
    }
    for root in roots {
        for profile in ["release", "debug"] {
            let direct = root.join(profile).join("libricemath_rounding_capi.so");
            if direct.is_file() {
                return Some(direct);
            }
            if let Ok(entries) = std::fs::read_dir(&root) {
                for entry in entries.flatten() {
                    let nested = entry
                        .path()
                        .join(profile)
                        .join("libricemath_rounding_capi.so");
                    if nested.is_file() {
                        return Some(nested);
                    }
                }
            }
        }
    }
    let fallback = workspace
        .join("release")
        .join("libricemath_rounding_capi.so");
    fallback.is_file().then_some(fallback)
}

#[cfg(test)]
fn library_or_skip() -> Option<PathBuf> {
    let library = built_library();
    if library.is_none()
        && (cfg!(target_env = "musl") || env!("RM_BUILD_HOST") != env!("RM_BUILD_TARGET"))
    {
        println!("shared C library absent; SONAME check skipped on musl or cross target");
        return None;
    }
    assert!(
        library.is_some(),
        "build the cdylib first: cargo build --release -p ricemath-rounding-capi"
    );
    library
}

#[cfg(test)]
fn run(program: &str, args: &[&str]) -> String {
    let out = Command::new(program).args(args).output().expect("run tool");
    assert!(
        out.status.success(),
        "{program} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// Lists the value of each `(TAG)` line of `readelf -d` that has the given tag.
#[cfg(test)]
fn dynamic_values(lib: &str, tag: &str) -> Vec<String> {
    let text = run("readelf", &["-d", lib]);
    text.lines()
        .filter(|line| line.contains(tag))
        .filter_map(|line| line.split('[').nth(1)?.split(']').next().map(str::to_owned))
        .collect()
}

#[test]
fn soname_is_short_name() {
    let Some(lib) = library_or_skip() else {
        return;
    };
    let soname = dynamic_values(lib.to_str().expect("utf-8 path"), "(SONAME)");
    assert_eq!(soname, vec!["libricemath_rounding_capi.so".to_owned()]);
}

#[test]
fn program_needs_only_short_name() {
    let Some(lib) = library_or_skip() else {
        return;
    };
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("soname-check");
    std::fs::create_dir_all(&dir).expect("create folder");
    let source = dir.join("prog.c");
    let program = dir.join("prog");
    // The address of a symbol keeps the library in NEEDED under --as-needed.
    std::fs::write(
        &source,
        "extern void rm_rounding_round_decimals(void);\n\
         void *keep = (void *)rm_rounding_round_decimals;\n\
         int main(void) { return keep == 0; }\n",
    )
    .expect("write source");
    let lib_str = lib.to_str().expect("utf-8 path");
    run(
        "cc",
        &[
            "-std=c99",
            "-pedantic",
            source.to_str().expect("utf-8 path"),
            lib_str,
            "-lm",
            "-o",
            program.to_str().expect("utf-8 path"),
        ],
    );
    let needed = dynamic_values(program.to_str().expect("utf-8 path"), "(NEEDED)");
    assert!(
        needed.iter().any(|n| n == "libricemath_rounding_capi.so"),
        "NEEDED is {needed:?}"
    );
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED has a path: {needed:?}"
    );
}
