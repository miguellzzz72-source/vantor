from importlib.metadata import version, PackageNotFoundError


try:
    __version__ = version("vantor")
except PackageNotFoundError:
    __version__ = "unknown"
