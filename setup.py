from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.bdist_wheel import bdist_wheel


class VeloxDistribution(Distribution):
    def has_ext_modules(self):
        # Use the platform build directory when packaging a staged shared library.
        native = Path(__file__).parent / "bindings/python/src/veloxpdf/_lib"
        return any(path.suffix in {".dll", ".so", ".dylib"} for path in native.glob("*"))


class NativeWheel(bdist_wheel):
    def get_tag(self):
        _, _, platform = super().get_tag()
        # ctypes uses the C ABI and has no dependency on a particular Python ABI.
        return "py3", "none", platform


setup(distclass=VeloxDistribution, cmdclass={"bdist_wheel": NativeWheel})
