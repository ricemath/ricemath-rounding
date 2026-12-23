"""Check the NuGet package that the gate builds and the workflow nuget.yml (standard library only)."""

import re
import sys
import zipfile
from pathlib import Path


def main() -> None:
    version, rid, lib = sys.argv[1:4]
    pkg = Path(f"target/nuget-pkg/RiceMath.Rounding.{version}.nupkg")
    assert pkg.is_file(), f"missing package {pkg}"
    with zipfile.ZipFile(pkg) as z:
        names = z.namelist()
        spec = z.read("RiceMath.Rounding.nuspec").decode("utf-8")

    def field(tag: str) -> str | None:
        m = re.search(rf"<{tag}(?: [^>]*)?>([^<]*)</{tag}>", spec)
        return m.group(1) if m else None

    assert field("id") == "RiceMath.Rounding", "package id"
    assert field("version") == version, f"package version {field('version')} differs from Cargo.toml {version}"
    assert field("license") == "MIT OR Apache-2.0", "licence expression"
    assert field("readme") == "README.md" and "README.md" in names, "readme"
    assert (field("projectUrl") or "").rstrip("/") == "https://ricemath.com", "project url"
    assert re.search(r'<repository [^>]*url="https://github.com/ricemath/ricemath-rounding"', spec), "repository url"
    assert "<dependency " not in spec, "package dependency"
    assert f"runtimes/{rid}/native/{lib}" in names, f"native library for {rid}"
    assert "lib/net10.0/RiceMath.Rounding.xml" in names, "XML documentation"

    text = Path(".github/workflows/nuget.yml").read_text(encoding="utf-8")
    assert "tags: ['v*']" in text and "startsWith(github.ref, 'refs/tags/v')" in text, "tag rule"
    assert "environment: nuget" in text, "environment nuget"
    for line in text.splitlines():
        m = re.match(r"\s*-?\s*uses:\s*(\S+)", line)
        if m:
            assert re.fullmatch(r"[\w.-]+/[\w./-]+@[0-9a-f]{40}", m.group(1)), f"uses not pinned: {line}"
            assert not m.group(1).startswith("ricemath/"), f"uses a workflow of another repository: {line}"
    print("NuGet package checks passed")


main()
