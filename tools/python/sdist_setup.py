"""Build backend glue of the source package (copied to its root as setup.py).

It builds the C library with cargo, offline, and makes a platform wheel. Standard library and setuptools only.
"""

from __future__ import annotations

import re
import shutil
import subprocess
import sys
import sysconfig
from pathlib import Path

from setuptools import setup
from setuptools.command.build_py import build_py

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools older than 70.1
    from wheel.bdist_wheel import bdist_wheel  # type: ignore[no-redef]

ROOT = Path(__file__).resolve().parent
PACKAGE = "pyrmathrounding"
STEM = "ricemath_rounding_capi"
LIBRARY = {"win32": f"{STEM}.dll", "darwin": f"lib{STEM}.dylib"}.get(sys.platform, f"lib{STEM}.so")


def _version(text: str) -> tuple[int, ...]:
    found = re.search(r"(\d+)\.(\d+)(?:\.(\d+))?", text)
    return tuple(int(p) for p in found.groups("0")) if found else ()


def check_rust() -> None:
    """Stop with one clear text when cargo is missing or too old."""
    manifest = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    need = re.search(r'^rust-version\s*=\s*"([^"]+)"', manifest, re.M)
    need_text = need.group(1) if need else "1.85"
    cargo = shutil.which("cargo")
    if cargo is None:
        sys.exit(f"error: {PACKAGE} needs cargo (Rust {need_text} or newer) to build; install Rust and try again.")
    out = subprocess.run([cargo, "--version"], capture_output=True, text=True, check=False).stdout  # noqa: S603
    if _version(out) < _version(need_text):
        sys.exit(f"error: {PACKAGE} needs Rust {need_text} or newer; found: {out.strip()}.")


class BuildPy(build_py):
    """Build the C library, then put it in the package folder _lib of the build."""

    def run(self) -> None:
        check_rust()
        subprocess.run(  # noqa: S603
            ["cargo", "build", "--release", "--locked", "--offline", "--jobs", "2",
             "--manifest-path", str(ROOT / "capi" / "Cargo.toml"), "--target-dir", str(ROOT / "target")],
            check=True, cwd=ROOT,
        )
        super().run()
        lib_dir = Path(self.build_lib) / PACKAGE / "_lib"
        lib_dir.mkdir(parents=True, exist_ok=True)
        shutil.copy2(ROOT / "target" / "release" / LIBRARY, lib_dir / LIBRARY)


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform of this machine>."""

    def finalize_options(self) -> None:
        super().finalize_options()
        self.root_is_pure = False

    def get_tag(self) -> tuple[str, str, str]:
        plat = sysconfig.get_platform().replace("-", "_").replace(".", "_")
        return "py3", "none", plat


setup(cmdclass={"build_py": BuildPy, "bdist_wheel": PlatformWheel})
