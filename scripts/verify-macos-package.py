"""Verify the ZIP restored by macOS and print its byte size and SHA-256."""

import hashlib
from pathlib import Path
import re
import stat
import subprocess
import sys
import tempfile

APP_ID = "org.rustyjenkinstray.app"
APP_NAME = "Rusty Jenkins Tray.app"
APP_EXECUTABLE = "rusty-jenkins-tray"


def fingerprint(archive):
    digest = hashlib.sha256()
    size = 0
    with archive.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            size += len(chunk)
            digest.update(chunk)
    return size, f"sha256:{digest.hexdigest()}"


def verify(archive, version):
    version = re.split(r"[-+]", version, maxsplit=1)[0]
    if not re.fullmatch(r"[0-9]+(?:\.[0-9]+){2}", version):
        sys.exit("release-macos: invalid numeric Cargo version for the app bundle")

    fields = {
        "CFBundleIdentifier": APP_ID,
        "CFBundleExecutable": APP_EXECUTABLE,
        "CFBundlePackageType": "APPL",
        "CFBundleShortVersionString": version,
        "CFBundleVersion": version,
    }
    # A leading "=" gives codesign an inline requirement expression.
    requirement = f'=identifier = "{APP_ID}"' + "".join(
        f' and info[{key}] = "{value}"' for key, value in fields.items()
    )
    packaged = fingerprint(archive)
    with tempfile.TemporaryDirectory(prefix="rusty-jenkins-release-") as directory:
        if subprocess.run(["/usr/bin/ditto", "-x", "-k", archive, directory],
                          stdout=subprocess.DEVNULL).returncode:
            sys.exit("release-macos: could not extract macOS ZIP")
        app = Path(directory) / APP_NAME
        if app not in app.parent.iterdir() or app.is_symlink() or not app.is_dir():
            sys.exit("release-macos: expected app bundle is missing from the macOS ZIP")
        if subprocess.run(["/usr/bin/codesign", "--verify", "--deep", "--strict", "-R",
                           requirement, app], stdout=subprocess.DEVNULL).returncode:
            sys.exit("release-macos: extracted macOS app failed signature or identity verification")
        executable = app / "Contents" / "MacOS" / APP_EXECUTABLE
        mode = executable.lstat().st_mode
        if not stat.S_ISREG(mode) or not mode & stat.S_IXUSR:
            sys.exit("release-macos: extracted macOS app has no usable main executable")
    if fingerprint(archive) != packaged:
        sys.exit("release-macos: macOS ZIP changed during verification")
    return packaged


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit("Usage: verify-macos-package.py ZIP CARGO_VERSION")
    try:
        print(*verify(Path(sys.argv[1]).absolute(), sys.argv[2]))
    except OSError as error:
        sys.exit(f"release-macos: could not verify macOS ZIP: {error}")
