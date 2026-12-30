"""Build backend glue of the source package (copied to its root as setup.py).

It builds the C library with cargo, offline, and makes a platform wheel.
Standard library and setuptools only.
"""

from __future__ import annotations

import os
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
EMSCRIPTEN = "wasm32-unknown-emscripten"
CROSS_PYODIDE = sys.platform == "emscripten" or os.environ.get("PYODIDE") == "1"
TARGET_ARGS = ["--target", EMSCRIPTEN] if CROSS_PYODIDE else []
LIBRARY = {"win32": f"{STEM}.dll", "darwin": f"lib{STEM}.dylib"}.get(sys.platform, f"lib{STEM}.so")


def _version(text: str) -> tuple[int, ...]:
    found = re.search(r"(\d+)\.(\d+)(?:\.(\d+))?", text)
    return tuple(int(p) for p in found.groups("0")) if found else ()


def check_rust() -> str:
    """Stop with one clear text when cargo is missing or too old; return the cargo path."""
    manifest = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    need = re.search(r'^rust-version\s*=\s*"([^"]+)"', manifest, re.MULTILINE)
    need_text = need.group(1) if need else "1.85"
    cargo = shutil.which("cargo")
    if cargo is None:
        sys.exit(f"error: {PACKAGE} needs cargo (Rust {need_text} or newer); install Rust first.")
    out = subprocess.run([cargo, "--version"], capture_output=True, text=True, check=False).stdout
    if _version(out) < _version(need_text):
        sys.exit(f"error: {PACKAGE} needs Rust {need_text} or newer; found: {out.strip()}.")
    return cargo


class BuildPy(build_py):  # type: ignore[misc]
    """Build the C library, then put it in the package folder _lib of the build."""

    def run(self) -> None:
        """Check Rust, run cargo, then the normal build."""
        cargo = check_rust()
        subprocess.run(
            [cargo, "build", "--release", "--locked", "--offline", "--jobs", "2",
             "--manifest-path", str(ROOT / "capi" / "Cargo.toml"),
             "--target-dir", str(ROOT / "target"), *TARGET_ARGS],
            check=True,
            cwd=ROOT,
        )
        super().run()
        lib_dir = Path(self.build_lib) / PACKAGE / "_lib"
        lib_dir.mkdir(parents=True, exist_ok=True)
        if CROSS_PYODIDE:
            # Pyodide: a side module. Rust may name the cdylib .wasm; ctypes loads the .so name.
            out = ROOT / "target" / EMSCRIPTEN / "release"
            names = (f"lib{STEM}.so", f"{STEM}.wasm", f"lib{STEM}.wasm")
            built = next(out / n for n in names if (out / n).is_file())
            shutil.copy2(built, lib_dir / f"lib{STEM}.so")
            return
        shutil.copy2(ROOT / "target" / "release" / LIBRARY, lib_dir / LIBRARY)


def _platform_tag(_self: object) -> tuple[str, str, str]:
    """Return python tag, abi tag and platform tag."""
    plat = sysconfig.get_platform().replace("-", "_").replace(".", "_")
    return "py3", "none", plat


class PlatformWheel(bdist_wheel):  # type: ignore[misc]
    """Tag the wheel py3-none-<platform of this machine>."""

    def finalize_options(self) -> None:
        """Mark the wheel as not pure."""
        super().finalize_options()
        self.root_is_pure = False

    get_tag = _platform_tag  # called by bdist_wheel


setup(cmdclass={"build_py": BuildPy, "bdist_wheel": PlatformWheel})
