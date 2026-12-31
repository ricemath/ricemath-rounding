//! Given the `NuGet` workflow, the pack script and the gate, when they are read, then the workflow
//! uploads the artifact `nuget-package` and publishes nothing, the pack script builds `RiceMath.Rounding`
//! and replays the fixtures, and the gate runs the pack script and `csharp/check_nupkg.py`.

#[cfg(test)]
fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

#[test]
fn nuget_workflow_uploads_package_and_publishes_nothing() {
    let text = read(".github/workflows/nuget.yml");
    assert!(text.contains("name: nuget-package"), "artifact name");
    assert!(text.contains("target/csharp/pkg/*.nupkg"), "artifact path");
    assert!(text.contains("tags: ['v*']"), "tag rule");
    assert!(!text.contains("dotnet nuget push"), "publish step");
    assert!(!text.contains("NUGET_API_KEY"), "key");
    assert!(!text.contains("secrets."), "secret");
    assert!(!text.contains("environment:"), "publish environment");
}

#[test]
fn gate_runs_pack_script_and_package_check() {
    let text = read("tools/gate.sh");
    assert!(text.contains("bash csharp/pack.sh"), "pack script");
    assert!(
        text.contains("python3 -I csharp/check_nupkg.py"),
        "package check"
    );
}

#[test]
fn pack_script_builds_named_package_and_replays_fixtures() {
    let text = read("csharp/pack.sh");
    assert!(
        text.contains("RiceMath.Rounding.$version.nupkg"),
        "package name"
    );
    assert!(text.contains("csharp/tests/Program.cs"), "fixture program");
    assert!(
        text.contains("dotnet \"$out/pkgtest/out/PackageReplay.dll\""),
        "replay"
    );
}

#[test]
fn csproj_names_the_package_and_native_layout() {
    let text = read("csharp/src/RiceMath.Rounding.csproj");
    assert!(text.contains("<PackageId>RiceMath.Rounding</PackageId>"));
    assert!(text.contains("<Authors>Kevin J. Rice</Authors>"));
    assert!(text.contains("<PackageProjectUrl>https://ricemath.com</PackageProjectUrl>"));
    assert!(
        text.contains("<PackageLicenseExpression>MIT OR Apache-2.0</PackageLicenseExpression>")
    );
    assert!(
        text.contains(
            "<RepositoryUrl>https://github.com/ricemath/ricemath-rounding</RepositoryUrl>"
        )
    );
    assert!(text.contains("<PackageReadmeFile>README.md</PackageReadmeFile>"));
    assert!(text.contains("<GenerateDocumentationFile>true</GenerateDocumentationFile>"));
    assert!(text.contains("NativeDir"));
    assert!(text.contains("runtimes/%(RecursiveDir)%(Filename)%(Extension)"));
    assert!(!text.contains("PackageReference"), "no package dependency");
}

#[test]
fn readme_tells_how_to_install_and_names_the_platforms() {
    let text = read("csharp/README.md");
    let install = text
        .find("dotnet add package RiceMath.Rounding")
        .expect("package install command");
    for rid in [
        "linux-x64",
        "linux-arm64",
        "osx-x64",
        "osx-arm64",
        "win-x64",
    ] {
        assert!(text.contains(rid), "{rid}");
    }
    assert!(
        !text.contains("win-arm64"),
        "workflow does not carry win-arm64"
    );
    let source = text
        .find("If the registry does not have this version")
        .expect("source build steps");
    assert!(
        install < source,
        "install command comes before source steps"
    );
    assert!(text.contains("Rounding.RoundDecimals(2.5, 0, RoundingMode.HalfEven, Reading.Exact)"));
}
