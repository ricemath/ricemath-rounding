//! Linux check: the shared library has the SONAME lib<name>.so, and a program linked
//! with its full path records only the short name as NEEDED.
#![cfg(target_os = "linux")]

use std::path::PathBuf;
use std::process::Command;

#[cfg(test)]
fn built_library() -> PathBuf {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("target");
    for profile in ["release", "debug"] {
        let path = root.join(profile).join("libricemath_rounding_capi.so");
        if path.is_file() {
            return path;
        }
    }
    panic!("build the cdylib first: cargo build --release -p ricemath-rounding-capi");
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
    let lib = built_library();
    let soname = dynamic_values(lib.to_str().expect("utf-8 path"), "(SONAME)");
    assert_eq!(soname, vec!["libricemath_rounding_capi.so".to_owned()]);
}

#[test]
fn program_needs_only_short_name() {
    let lib = built_library();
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
