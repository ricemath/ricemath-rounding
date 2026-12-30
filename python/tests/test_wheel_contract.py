"""Check the shared workflow wheel contract without network access."""

from __future__ import annotations

import ast
import importlib.util
import os
import runpy
import shutil
import subprocess
import sys
import tempfile
import unittest
import zipfile
from functools import partial
from pathlib import Path
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = "pyrmathrounding"
NAMES = {
    "win32": "ricemath_rounding_capi.dll",
    "darwin": "libricemath_rounding_capi.dylib",
    "linux": "libricemath_rounding_capi.so",
    "emscripten": "libricemath_rounding_capi.so",
}
SUFFIXES = {".so", ".dylib", ".dll"}
# Commands use resolved executables and local paths, without a shell.
RUN = partial(subprocess.run, capture_output=True, text=True, check=False, timeout=30)


class WheelContract(unittest.TestCase):
    def test_package_data(self) -> None:
        text = (ROOT / "python/pyproject.toml").read_text(encoding="utf-8")
        patterns = ast.literal_eval(next(
            line.split("=", 1)[1].strip()
            for line in text.splitlines() if line.startswith(f"{PACKAGE} =")
        ))
        for name in NAMES.values():
            with self.subTest(name=name):
                self.assertIn(f"_lib/*{Path(name).suffix}", patterns)
        self.assertIn("py.typed", patterns)

    def test_loader_order_and_fallbacks(self) -> None:
        loader = ROOT / "python" / PACKAGE / "_lib.py"
        for platform, name in NAMES.items():
            with (
                self.subTest(platform=platform),
                patch.object(sys, "platform", platform),
                patch.dict(os.environ, {"RICEMATH_ROUNDING_LIB": "/override/library"}),
                patch("pathlib.Path.is_file", return_value=True),
                patch("ctypes.CDLL") as cdll,
            ):
                namespace = runpy.run_path(str(loader))
                here = loader.parent
                expected = [
                    here / "_lib" / name,
                    Path("/override/library"),
                    here / name,
                    ROOT / "target/release" / name,
                ]
                self.assertEqual(namespace["_candidates"](), expected)
                cdll.assert_called_once_with(str(expected[0]))
                for index in range(1, len(expected)):
                    cdll.reset_mock()
                    with patch("pathlib.Path.is_file", new=lambda p, wanted=expected[index]: p == wanted):
                        namespace["load"]()
                    cdll.assert_called_once_with(str(expected[index]))
                with patch("pathlib.Path.is_file", return_value=False), self.assertRaises(OSError):
                    namespace["load"]()

    def test_no_tracked_build_output(self) -> None:
        result = RUN(
            [shutil.which("git") or "/usr/bin/git", "ls-files", "-z"], cwd=ROOT, capture_output=True, check=True, timeout=10,
        )
        outputs = []
        for name in result.stdout.split("\0"):
            path = Path(name)
            if path.suffix in SUFFIXES | {".a", ".lib", ".o", ".obj", ".whl", ".pyc"} or any(
                part in {"target", "build", "dist", "__pycache__"} or part.endswith(".egg-info")
                for part in path.parts
            ):
                outputs.append(name)
        self.assertEqual(outputs, [])

    def _check_wheel(self, *, frontend: bool) -> None:
        name = NAMES.get(sys.platform, NAMES["linux"])
        library = ROOT / "target/release" / name
        self.assertTrue(library.is_file(), "build the C library before this test")
        with tempfile.TemporaryDirectory() as temporary:
            work = Path(temporary)
            source = work / "python"
            shutil.copytree(ROOT / "python", source, ignore=shutil.ignore_patterns(
                "_lib", "__pycache__", "build", "dist", "*.egg-info", "*.so", "*.dylib", "*.dll",
            ))
            for licence in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
                shutil.copy2(ROOT / licence, source / licence)
            staged = source / PACKAGE / "_lib"
            staged.mkdir()
            shutil.copy2(library, staged / name)
            output = work / "wheels"
            output.mkdir()
            environment = os.environ.copy()
            for key in ("RICEMATH_ROUNDING_LIB", "PYTHONPATH", "PYTHONHOME"):
                environment.pop(key, None)
            environment["PIP_NO_INDEX"] = "1"
            command = (
                [sys.executable, "-I", "-m", "build", "--wheel", "--no-isolation", "--outdir", str(output)]
                if frontend else [sys.executable, "-I", "-c",
                    ("from setuptools.build_meta import build_wheel; "
                    f"build_wheel({str(output)!r})")]
            )
            result = RUN(
                command, cwd=source, env=environment, capture_output=True, text=True,
                check=False, timeout=30,
            )
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            wheels = list(output.glob("*.whl"))
            self.assertEqual(len(wheels), 1)
            unpacked = work / "unpacked"
            unpacked.mkdir()
            with zipfile.ZipFile(wheels[0]) as wheel:
                libraries = [p for p in wheel.namelist() if Path(p).suffix in SUFFIXES]
                self.assertEqual(libraries, [f"{PACKAGE}/_lib/{name}"])
                for licence in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
                    with self.subTest(licence=licence):
                        member = next(
                            item for item in wheel.namelist()
                            if item.endswith(f"/{licence}") and ".dist-info/" in item
                        )
                        self.assertEqual(
                            wheel.read(member),
                            (ROOT / licence).read_bytes(),
                        )
                wheel.extractall(unpacked)
            script = (
                "import ctypes, pathlib, sys; "
                f"sys.path.insert(0, {str(unpacked)!r}); "
                "load = ctypes.CDLL; "
                f"expected = pathlib.Path({str(unpacked / PACKAGE / '_lib' / name)!r}); "
                "exec('def guarded(path):\\n    assert pathlib.Path(path) == expected\\n    return load(path)'); "
                "ctypes.CDLL = guarded; "
                "import pyrmathrounding as r; "
                "assert pathlib.Path(r.__file__).parent == expected.parent.parent; "
                "assert r.divide_rounded(7, 2) == 4; print('WHEEL CALL PASS'); "
                "import os, runpy; os.environ['RICEMATH_ROUNDING_TEST_INSTALLED'] = '1'; "
                "sys.argv = ['test_replay.py']; "
                f"runpy.run_path({str(ROOT / 'python/tests/test_replay.py')!r}, run_name='__main__')"
            )
            result = RUN(
                [sys.executable, "-I", "-c", script], cwd=unpacked, env=environment,
                capture_output=True, text=True, check=False, timeout=10,
            )
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertEqual(result.stdout.strip(), "WHEEL CALL PASS")

    @unittest.skipUnless(
        importlib.util.find_spec("setuptools") and importlib.util.find_spec("wheel"),
        "setuptools or wheel is not installed; offline wheel build skipped",
    )
    def test_backend_wheel(self) -> None:
        self._check_wheel(frontend=False)

    @unittest.skipUnless(importlib.util.find_spec("build"), "build is not installed; frontend build skipped")
    def test_build_frontend_wheel(self) -> None:
        self._check_wheel(frontend=True)


if __name__ == "__main__":
    unittest.main(defaultTest=WheelContract.__name__)
