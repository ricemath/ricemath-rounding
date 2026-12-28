"""Check the gate's NuGet package and the workflow nuget.yml (standard library only)."""

import re
import sys
import zipfile
from pathlib import Path

REPO = "https://github.com/ricemath/ricemath-rounding"
PIN = re.compile(r"[\w.-]+/[\w./-]+@[0-9a-f]{40}")


def fail(why: str) -> None:
    """Stop with a message that names the failed check."""
    sys.exit(f"check_nupkg: {why}")


def check_workflow(text: str) -> None:
    """A v* tag builds the package. The workflow publishes nothing and stores no key."""
    if "tags: ['v*']" not in text:
        fail("tag rule")
    if "name: nuget-package" not in text:
        fail("artifact nuget-package")
    if "dotnet nuget push" in text or "NUGET_API_KEY" in text or "secrets." in text:
        fail("publish step or key")
    if re.search(r"(?m)^[ \t]*environment:", text):
        fail("publish environment")
    for line in text.splitlines():
        m = re.match(r"\s*-?\s*uses:\s*(\S+)", line)
        if m and not PIN.fullmatch(m.group(1)):
            fail(f"uses not pinned to a full commit id: {line}")
        if m and m.group(1).startswith("ricemath/"):
            fail(f"uses a workflow of another repository: {line}")


def main() -> None:
    """Read the package and the workflow; stop at the first failed check."""
    version, rid, lib = sys.argv[1:4]
    candidates = (
        Path(f"target/csharp/pkg/RiceMath.Rounding.{version}.nupkg"),
        Path(f"target/nuget-pkg/RiceMath.Rounding.{version}.nupkg"),
    )
    pkg = next((path for path in candidates if path.is_file()), candidates[0])
    if not pkg.is_file():
        fail(f"missing package {pkg}")
    with zipfile.ZipFile(pkg) as z:
        names = z.namelist()
        spec = z.read("RiceMath.Rounding.nuspec").decode("utf-8")

    def field(tag: str) -> str:
        m = re.search(rf"<{tag}(?: [^>]*)?>([^<]*)</{tag}>", spec)
        return m.group(1) if m else ""

    checks = [
        (field("id") == "RiceMath.Rounding", "package id"),
        (field("authors") == "Kevin J. Rice", "authors"),
        (field("version") == version, f"package version {field('version')} is not {version}"),
        (field("license") == "MIT OR Apache-2.0", "licence expression"),
        (field("readme") == "README.md" and "README.md" in names, "readme"),
        (field("projectUrl").rstrip("/") == "https://ricemath.com", "project url"),
        (re.search(rf'<repository [^>]*url="{REPO}"', spec) is not None, "repository url"),
        ("<dependency " not in spec, "package dependency"),
        (f"runtimes/{rid}/native/{lib}" in names, f"native library for {rid}"),
        ("lib/net10.0/RiceMath.Rounding.xml" in names, "XML documentation"),
    ]
    for ok, why in checks:
        if not ok:
            fail(why)
    check_workflow(Path(".github/workflows/nuget.yml").read_text(encoding="utf-8"))
    print("NuGet package checks passed")


main()
