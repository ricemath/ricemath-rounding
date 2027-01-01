//! Given earlier snippets, the gate still compiles the complete C example and pairs its output.
#![cfg(test)]

use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn complete_example_is_selected_after_earlier_snippets() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let joined = Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", "tools/gate.sh"])
        .current_dir(&root)
        .output()
        .expect("join gate script");
    assert!(joined.status.success(), "gate parts must join");
    let gate = String::from_utf8(joined.stdout).expect("gate script text");
    let script = gate
        .split_once("<<'PYDOC'\n")
        .expect("documentation extraction step")
        .1
        .split_once("\nPYDOC\n")
        .expect("end of extraction step")
        .0;
    let page = fs::read_to_string(root.join("docs/c-api.md")).expect("C page");
    let folder = std::env::temp_dir().join(format!("capi-doc-example-{}", std::process::id()));
    fs::create_dir_all(folder.join("docs")).expect("page folder");
    fs::create_dir_all(folder.join("target/release")).expect("output folder");
    fs::write(
        folder.join("docs/c-api.md"),
        format!("```c\nthis is an earlier snippet\n```\n```text\nearlier output\n```\n{page}"),
    )
    .expect("page with earlier snippets");
    let extracted = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(&folder)
        .output()
        .expect("extract complete example");
    assert!(
        extracted.status.success(),
        "{}",
        String::from_utf8_lossy(&extracted.stderr)
    );
    let source = folder.join("target/release/capi-example.c");
    let compiled = Command::new("gcc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Wpedantic", "-Werror"])
        .arg("-I")
        .arg(root.join("capi/include"))
        .arg("-fsyntax-only")
        .arg(source)
        .output()
        .expect("compile complete example");
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let complete = page
        .split_once("## Complete example\n")
        .expect("complete example section")
        .1;
    let expected = complete
        .split_once("```text\n")
        .expect("expected output fence")
        .1
        .split_once("```")
        .expect("end of output fence")
        .0;
    assert_eq!(
        fs::read_to_string(folder.join("target/release/capi-example.expected"))
            .expect("extracted output"),
        expected
    );
}

#[test]
fn java_coverage_accepts_documented_number_forms() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let folder = std::env::temp_dir().join(format!("capi-java-coverage-{}", std::process::id()));
    fs::create_dir_all(&folder).expect("Java class folder");
    let mut compile = Command::new("javac");
    compile
        .args(["--release", "22", "-Xlint:all", "-Werror", "-d"])
        .arg(&folder);
    for entry in
        fs::read_dir(root.join("java/src/main/java/com/ricemath/rounding")).expect("Java sources")
    {
        let path = entry.expect("Java source").path();
        if path
            .extension()
            .is_some_and(|extension| extension == "java")
        {
            compile.arg(path);
        }
    }
    let compiled = compile
        .arg(root.join("java/src/test/java/com/ricemath/rounding/ReplayTest.java"))
        .output()
        .expect("compile Java coverage test");
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let checked = Command::new("java")
        .args(["--enable-native-access=ALL-UNNAMED", "-cp"])
        .arg(&folder)
        .args(["com.ricemath.rounding.ReplayTest", "--coverage-only"])
        .current_dir(&root)
        .output()
        .expect("run Java coverage test");
    assert!(
        checked.status.success(),
        "{}",
        String::from_utf8_lossy(&checked.stderr)
    );

    fs::create_dir_all(folder.join("capi/include")).expect("temporary header folder");
    fs::create_dir_all(folder.join("java")).expect("temporary page folder");
    let header =
        fs::read_to_string(root.join("capi/include/ricemath_rounding.h")).expect("C header");
    let page = fs::read_to_string(root.join("java/README.md")).expect("Java page");
    fs::write(folder.join("capi/include/ricemath_rounding.h"), &header)
        .expect("temporary C header");
    for name in [
        "rm_rounding_round_to_multiple_ratio",
        "rm_rounding_round_to_multiple_i64",
        "roundToMultiple(",
    ] {
        fs::write(folder.join("java/README.md"), page.replace(name, "missing"))
            .expect("page without one coverage entry");
        let rejected = Command::new("java")
            .args(["--enable-native-access=ALL-UNNAMED", "-cp"])
            .arg(&folder)
            .args(["com.ricemath.rounding.ReplayTest", "--coverage-only"])
            .current_dir(&folder)
            .output()
            .expect("check incomplete Java page");
        assert!(!rejected.status.success(), "missing {name} must fail");
        assert!(String::from_utf8_lossy(&rejected.stderr).contains("AssertionError"));
    }
}

#[test]
fn csharp_coverage_accepts_only_documented_omissions() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let built = Command::new("dotnet")
        .args([
            "build",
            "csharp/tests/RiceMath.Rounding.Tests.csproj",
            "--nologo",
            "-v",
            "q",
            "-warnaserror",
        ])
        .current_dir(&root)
        .output()
        .expect("build C# coverage test");
    assert!(
        built.status.success(),
        "{}{}",
        String::from_utf8_lossy(&built.stdout),
        String::from_utf8_lossy(&built.stderr)
    );
    let checked = Command::new("dotnet")
        .args([
            "target/csharp/bin/RiceMath.Rounding.Tests/Debug/net10.0/RiceMath.Rounding.Tests.dll",
            "--coverage-only",
        ])
        .current_dir(&root)
        .output()
        .expect("run C# coverage regression tests");
    assert!(
        checked.status.success(),
        "{}{}",
        String::from_utf8_lossy(&checked.stdout),
        String::from_utf8_lossy(&checked.stderr)
    );
}

#[test]
fn matlab_generator_omits_only_forms_with_a_plain_export() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let checked = Command::new("python3")
        .args([
            "-I",
            "-c",
            r"
import runpy
from types import SimpleNamespace
module = runpy.run_path('tools/matlab/gen_mex.py')
parse = module['parse']
header = module['HEADER'].read_text(encoding='utf-8')
assert len(parse()) == 6
assert all(not f['name'].endswith(('_ratio', '_i64')) for f in parse())
for ending in ('_ratio', '_i64'):
    unknown = 'unknown' + ending
    text = header + '\nint32_t rm_rounding_' + unknown + '(double x, double step);\n'
    parse.__globals__['HEADER'] = SimpleNamespace(read_text=lambda **kwargs: text)
    assert unknown in {f['name'] for f in parse()}, unknown
",
        ])
        .current_dir(&root)
        .output()
        .expect("check MATLAB number form coverage");
    assert!(
        checked.status.success(),
        "{}",
        String::from_utf8_lossy(&checked.stderr)
    );
}
