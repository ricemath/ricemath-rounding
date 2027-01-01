"""Ship the canonical buffer source when building the independent pure package."""

from pathlib import Path
from shutil import copyfile

from setuptools import setup
from setuptools.command.build_py import build_py
from setuptools.command.sdist import sdist

PACKAGE = "pyrmathrounding_pure"
SOURCE = Path(__file__).resolve().parent / PACKAGE / "_buffer_source.py"
if not SOURCE.is_file():
    SOURCE = Path(__file__).resolve().parents[1] / "python/pyrmathrounding/_buffers.py"


class BuildPy(build_py):
    """Add the shared source to the wheel without a second repository copy."""

    def run(self) -> None:
        """Build modules, then stage the validator as ordinary Python source."""
        super().run()
        copyfile(SOURCE, Path(self.build_lib) / PACKAGE / "_buffer_source.py")


class SourceDist(sdist):
    """Keep the source package independent of the source checkout."""

    def make_release_tree(self, base_dir: str, files: list[str]) -> None:
        """Add the canonical validator to the source archive."""
        super().make_release_tree(base_dir, files)
        copyfile(SOURCE, Path(base_dir) / PACKAGE / "_buffer_source.py")


setup(cmdclass={"build_py": BuildPy, "sdist": SourceDist})
