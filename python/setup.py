"""Build the C library of `capi/` with cargo and put it into the platform wheel `pyrmcgt`."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.build_py import build_py

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools before 70.1
    from wheel.bdist_wheel import bdist_wheel

ROOT = Path(__file__).resolve().parent.parent
TARGET_ENV = "CARGO_BUILD_TARGET"


def library_name() -> str:
    """Return the file name of the C library on this platform."""
    if sys.platform == "win32":
        return "ricemath_cgt_capi.dll"
    suffix = ".dylib" if sys.platform == "darwin" else ".so"
    return f"libricemath_cgt_capi{suffix}"


class BuildWithLibrary(build_py):
    """Run `cargo build --release` and copy the C library into `pyrmcgt/_lib/`."""

    def run(self) -> None:
        """Build the Python files, then the C library, and copy the library."""
        super().run()
        manifest = str(ROOT / "Cargo.toml")
        command = ["cargo", "build", "--release", "--locked", "--manifest-path", manifest]
        self.spawn([*command, "-p", "ricemath-cgt-capi"])
        release = ROOT / "target"
        triple = os.environ.get(TARGET_ENV)
        if triple:
            release = release / triple
        library = release / "release" / library_name()
        if not library.is_file():
            message = f"cargo did not make {library}"
            raise FileNotFoundError(message)
        destination = Path(self.build_lib) / "pyrmcgt" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(library, destination / library_name())


class PlatformWheel(bdist_wheel):
    """Tag the wheel `py3-none-<platform>`: one platform, any Python 3, no CPython ABI."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and use `py3` and `none` for the Python and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """A distribution with native code, so the wheel is never `-any`."""

    def has_ext_modules(self) -> bool:
        """Report native code: the C library in `pyrmcgt/_lib/`."""
        return True


setup(
    distclass=BinaryDistribution,
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
)
