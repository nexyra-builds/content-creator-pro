#!/usr/bin/env python3
"""CC-11 / CC-12 / CC-13: build an unsigned amd64 DEB from a verified CI payload.

No installed-system changes, signing, or clean-machine qualification occur here.

Run on an amd64 Ubuntu or Debian host with python3, dpkg-dev, binutils,
and desktop-file-utils. Each native tree supplies a runtime-manifest.json and
its regular files. Private libraries, when present, need valid $ORIGIN paths.

References:
https://manpages.debian.org/bookworm/dpkg-dev/dpkg-shlibdeps.1.en.html
https://manpages.debian.org/bookworm/dpkg/dpkg-deb.1.en.html
https://www.debian.org/doc/debian-policy/ch-controlfields.html
https://www.debian.org/doc/debian-policy/ch-sharedlibs.html
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import platform
import re
import shutil
import stat
import struct
import subprocess
import sys
import tarfile
import tempfile


PACKAGE = "content-creator-pro"
PREFIX = Path("usr/lib") / PACKAGE
EXECUTABLES = (
    "creator-desktop", "creator-render", "creator-analysis",
    "creator-capture", "creator-animation", "ffmpeg", "ffprobe",
)
BASELINE = (2, 36, 0)
MAINTAINER = "Nexyra contributors <noreply@nexyra.invalid>"
# These services/tools are discovered at runtime, so ELF symbol inspection alone
# cannot infer them. Linked ALSA/Pulse/PipeWire and C/C++ libraries are measured.
RUNTIME_DEPENDENCIES = (
    "ca-certificates", "curl", "fontconfig", "fonts-dejavu-core", "xdg-utils",
    "xdg-desktop-portal",
    "xdg-desktop-portal-gtk | xdg-desktop-portal-kde | xdg-desktop-portal-gnome",
    "shared-mime-info", "desktop-file-utils", "hicolor-icon-theme", "libgtk-3-bin",
)
HOST_LIBRARIES = re.compile(
    r"^(?:ld-linux|lib(?:c\.so|m\.so|dl\.so|rt\.so|pthread\.so|resolv\.so|nss_"
    r"|GL|EGL|GLES|drm|vulkan|cuda|nvidia|amdhip|hsa-runtime|amdocl"
    r"|pipewire|pulse|asound|wayland)).*"
)


def run(arguments: list[str], *, cwd: Path | None = None, timeout: int = 300) -> str:
    """Run native inspection tools without a shell or inherited loader overrides."""
    environment = os.environ.copy()
    environment.update(LC_ALL="C", LANG="C")
    environment.pop("LD_LIBRARY_PATH", None)
    environment.pop("LD_PRELOAD", None)
    result = subprocess.run(
        arguments, cwd=cwd, env=environment, text=True, encoding="utf-8",
        errors="replace", stdout=subprocess.PIPE, stderr=subprocess.PIPE,
        timeout=timeout, check=False,
    )
    if result.returncode:
        raise ValueError(
            f"{arguments[0]} exited {result.returncode}: "
            f"{result.stderr.strip() or result.stdout.strip()}"
        )
    if result.stderr.strip():
        print(result.stderr.strip(), file=sys.stderr)
    return result.stdout


def digest(path: Path, algorithm: str = "sha256") -> str:
    hasher = hashlib.new(algorithm)
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            hasher.update(block)
    return hasher.hexdigest()


def put(path: Path, data: str | bytes, mode: int = 0o644) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("xb") as stream:
        stream.write(data.encode("utf-8") if isinstance(data, str) else data)
    path.chmod(mode)


def relative_name(value: object) -> str:
    if not isinstance(value, str) or not value or any(ord(c) < 32 or ord(c) == 127 for c in value):
        raise ValueError("Payload paths must be nonempty printable relative POSIX paths")
    path = PurePosixPath(value)
    if not path.parts or path.is_absolute() or ".." in path.parts or str(path) != value or "\\" in value:
        raise ValueError(f"Unsafe payload path: {value!r}")
    return value


def payload_manifest(payload: Path, version: str, source_sha: str) -> dict:
    manifest_path = payload / "runtime-manifest.json"
    if manifest_path.is_symlink() or not manifest_path.is_file() or manifest_path.stat().st_size > 8 * 1024 * 1024:
        raise ValueError("Missing, unsafe, or oversized runtime-manifest.json")
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    if not isinstance(manifest, dict) or (
        manifest.get("schema") != 1 or manifest.get("version") != version
        or manifest.get("source_sha") != source_sha
        or manifest.get("target") != "x86_64-unknown-linux-gnu"
        or not isinstance(manifest.get("toolchain"), str) or not manifest["toolchain"]
        or not isinstance(manifest.get("media"), dict)
    ):
        raise ValueError("Payload manifest does not match schema/version/source SHA/Linux target")
    entries = manifest.get("files")
    if not isinstance(entries, list) or not entries or len(entries) > 100_000:
        raise ValueError("Payload manifest has no bounded file inventory")
    names: set[str] = set()
    for entry in entries:
        if not isinstance(entry, dict):
            raise ValueError("Invalid payload file record")
        name = relative_name(entry.get("path"))
        if name in names or name == "runtime-manifest.json":
            raise ValueError(f"Duplicate/self-referential manifest member: {name}")
        names.add(name)
        if not isinstance(entry.get("size"), int) or isinstance(entry["size"], bool) or entry["size"] < 0:
            raise ValueError(f"Invalid payload size: {name}")
        if not isinstance(entry.get("sha256"), str) or not re.fullmatch(r"[0-9a-f]{64}", entry["sha256"]):
            raise ValueError(f"Invalid payload SHA-256: {name}")
    actual = set()
    for path in payload.rglob("*"):
        mode = path.lstat().st_mode
        if stat.S_ISDIR(mode):
            continue
        if not stat.S_ISREG(mode):
            raise ValueError(f"Payload must contain regular files, not links/devices: {path}")
        actual.add(path.relative_to(payload).as_posix())
    if actual != names | {"runtime-manifest.json"}:
        raise ValueError("Payload inventory does not cover exactly the staged regular files")
    required = set(EXECUTABLES) | {"LICENSE", "resources/icon.png", "resources/cc-pro-v7.svg"}
    if not required <= names:
        raise ValueError(f"Missing required payload members: {', '.join(sorted(required - names))}")
    return manifest


def elf_info(path: Path, ceiling=BASELINE, private_resolver=False) -> dict | None:
    with path.open("rb") as stream:
        header = stream.read(20)
    if not header.startswith(b"\x7fELF"):
        return None
    if len(header) != 20 or header[4:7] != b"\x02\x01\x01" or struct.unpack_from("<HH", header, 16) not in ((2, 62), (3, 62)):
        raise ValueError(f"Not an ELF64 little-endian amd64 executable/shared library: {path}")
    versions = run(["readelf", "--wide", "--version-info", str(path)])
    requirements = set(re.findall(r"\bGLIBC_[A-Za-z0-9_.]+", versions))
    numeric = []
    for symbol in requirements:
        if symbol == "GLIBC_ABI_DT_RELR":  # Supported by glibc 2.36.
            numeric.append(BASELINE)
            continue
        if symbol == "GLIBC_PRIVATE" and private_resolver:
            continue  # Pinned FFmpeg resolver imports checked by the native stager.
        match = re.fullmatch(r"GLIBC_(\d+)\.(\d+)(?:\.(\d+))?", symbol)
        if not match:
            raise ValueError(f"Unsupported/private glibc requirement {symbol} in {path.name}")
        numeric.append(tuple(int(value or 0) for value in match.groups()))
    highest = max(numeric, default=(0, 0, 0))
    if highest > ceiling:
        raise ValueError(f"{path.name} needs GLIBC_{'.'.join(map(str, highest))}; exceeds {ceiling}")
    dynamic = run(["readelf", "--wide", "--dynamic", str(path)])
    return {
        "needed": re.findall(r"\(NEEDED\).*\[([^\]]+)\]", dynamic),
        "soname": next(iter(re.findall(r"\(SONAME\).*\[([^\]]+)\]", dynamic)), None),
        "rpath": [part for value in re.findall(r"\((?:RUNPATH|RPATH)\).*\[([^\]]*)\]", dynamic) for part in value.split(":")],
        "glibc": highest,
    }


def shared_dependencies(work: Path, package_root: Path, app: Path, elfs: dict[Path, dict]) -> str:
    private: dict[str, Path] = {}
    shlibs = []
    for path, info in elfs.items():
        soname = info["soname"]
        if not soname:
            continue
        if HOST_LIBRARIES.match(soname):
            raise ValueError(f"Host graphics/audio/session/C runtime must not be bundled: {soname}")
        if soname in private and private[soname] != path:
            raise ValueError(f"Ambiguous private library SONAME: {soname}")
        private[soname] = path
        match = re.fullmatch(r"([^\s/]+)\.so\.([^\s/]+)", soname)
        if match:
            shlibs.append(f"{match[1]} {match[2]} {PACKAGE}")
    for path, info in elfs.items():
        search = []
        for value in info["rpath"]:
            value = value.replace("${ORIGIN}", "$ORIGIN")
            if not value or not (value == "$ORIGIN" or value.startswith("$ORIGIN/")) or "$" in value[7:]:
                raise ValueError(f"Nonrelocatable loader search path in {path.name}: {value!r}")
            directory = (path.parent / value[7:].lstrip("/")).resolve()
            if not directory.is_relative_to(app):
                raise ValueError(f"Loader search path escapes the private payload: {path.name}")
            search.append(directory)
        for needed in info["needed"]:
            if needed in private and not any((directory / needed).is_file() for directory in search):
                raise ValueError(f"{path.name} cannot find bundled {needed} using its $ORIGIN search path")
    put(work / "debian/control", f"Source: {PACKAGE}\nSection: video\nPriority: optional\nMaintainer: {MAINTAINER}\n\nPackage: {PACKAGE}\nArchitecture: amd64\nDescription: Content Creator Pro by Nexyra\n")
    put(work / "debian/shlibs.local", "\n".join(sorted(set(shlibs))) + "\n")
    command = ["dpkg-shlibdeps", "-O", f"-x{PACKAGE}", f"-S{package_root}", f"-L{work / 'debian/shlibs.local'}"]
    command += [f"-l{directory}" for directory in sorted({path.parent for path in private.values()})]
    dynamic = [path for path, info in elfs.items() if info["needed"]]
    output = run(command + [f"-e{path}" for path in dynamic], cwd=work) if dynamic else "shlibs:Depends=\n"
    measured = next((line.removeprefix("shlibs:Depends=") for line in output.splitlines() if line.startswith("shlibs:Depends=")), None)
    if measured is None:
        raise ValueError("dpkg-shlibdeps did not return its dependency inventory")
    # No --ignore-missing-info: a missing library or package mapping fails CI.
    dependencies = set(filter(None, (part.strip() for part in measured.split(","))))
    dependencies.update(RUNTIME_DEPENDENCIES)
    return ", ".join(sorted(dependencies))


def inspect_archive(archive: Path, expected: dict[str, tuple[int, int, str]], link: str) -> None:
    seen = set()
    with tempfile.TemporaryFile() as errors:
        process = subprocess.Popen(["dpkg-deb", "--fsys-tarfile", str(archive)], stdout=subprocess.PIPE, stderr=errors)
        try:
            with tarfile.open(fileobj=process.stdout, mode="r|") as contents:
                for member in contents:
                    name = member.name.removeprefix("./").rstrip("/")
                    if name in ("", "."):
                        continue
                    relative_name(name)
                    if name in seen or member.uid != 0 or member.gid != 0:
                        raise ValueError(f"Invalid ownership or duplicate package member: {name}")
                    seen.add(name)
                    if member.isdir():
                        if member.mode != 0o755:
                            raise ValueError(f"Unexpected directory permissions: {name}")
                        continue
                    if member.issym():
                        if name != f"usr/bin/{PACKAGE}" or member.linkname != link:
                            raise ValueError(f"Unexpected package link: {name}")
                        continue
                    if member.islnk():
                        other = member.linkname.removeprefix("./")
                        if (other == name or other not in seen or other not in expected
                                or expected.get(name) != expected[other] or member.mode != expected[other][1]):
                            raise ValueError(f"Unexpected archive hard link: {name}")
                        continue
                    if not member.isfile() or name not in expected:
                        raise ValueError(f"Unexpected package member: {name}")
                    size, mode, sha256 = expected[name]
                    if member.size != size or member.mode != mode:
                        raise ValueError(f"Size/mode changed in the finished DEB: {name}")
                    stream = contents.extractfile(member)
                    if stream is None:
                        raise ValueError(f"Unreadable DEB member: {name}")
                    hasher = hashlib.sha256()
                    for block in iter(lambda: stream.read(1024 * 1024), b""):
                        hasher.update(block)
                    if hasher.hexdigest() != sha256:
                        raise ValueError(f"Content changed in the finished DEB: {name}")
            if process.wait(timeout=120) != 0:
                errors.seek(0)
                raise ValueError(errors.read().decode("utf-8", errors="replace"))
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
            if process.stdout is not None:
                process.stdout.close()
    if not set(expected) <= seen or f"usr/bin/{PACKAGE}" not in seen:
        raise ValueError("Finished DEB is missing declared files or its launcher link")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--payload", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path, help="Artifact output directory")
    parser.add_argument("--version", required=True, help="Numeric release/build version, e.g. 0.3.0.123")
    parser.add_argument("--source-sha", required=True, help="Full 40-character Git commit SHA")
    args = parser.parse_args()
    if sys.platform != "linux" or platform.machine().lower() not in ("x86_64", "amd64"):
        raise ValueError("DEB packaging requires a native amd64 Linux build host")
    if not re.fullmatch(r"[0-9]+(?:\.[0-9]+){2,3}", args.version) or not re.fullmatch(r"[0-9a-f]{40}", args.source_sha):
        raise ValueError("Version must be numeric dotted semver/build; source SHA must be 40 lowercase hex characters")
    for tool in ("dpkg-deb", "dpkg-shlibdeps", "readelf", "desktop-file-validate"):
        if shutil.which(tool) is None:
            raise ValueError(f"Required native build tool is unavailable: {tool}")
    payload = args.payload.resolve(strict=True)
    if not payload.is_dir():
        raise ValueError("--payload must name the staged payload directory")
    output = args.output.resolve()
    if output == payload or output.is_relative_to(payload):
        raise ValueError("Artifact output must be outside the input payload")
    combined = (payload / "ubuntu-22.04").is_dir()
    variants = ("ubuntu-22.04", "ubuntu-26.04") if combined else ("",)
    if combined and ({p.name for p in payload.iterdir()} != {*variants, "creator-desktop"}
                     or any(p.is_symlink() for p in payload.iterdir())):
        raise ValueError("Expected two native Ubuntu trees and their selector")
    manifests = {name: payload_manifest(payload / name, args.version, args.source_sha) for name in variants}
    manifest = manifests[variants[0]]
    for name, inventory in manifests.items():
        media = inventory["media"]
        if combined and name != "ubuntu-" + media.get("ubuntu", ""):
            raise ValueError(f"Wrong native runtime in {name}")
        if "ubuntu" in media and media.get("glibc_ceiling") != {"22.04": "2.35", "26.04": "2.43"}.get(media["ubuntu"]):
            raise ValueError("Unexpected Ubuntu runtime ABI")
    output.mkdir(parents=True, exist_ok=True)
    names = json.loads(Path(__file__).with_name("installer_names.json").read_text())
    filename = names["deb"].format(version=args.version)
    if not combined:
        baseline = manifest["media"].get("ubuntu", "native")
        filename = f"Ubuntu-{baseline}_64-bit-amd64_Nexyra-{args.version}.deb"
    destination = output / filename
    published_names = (filename, f"{filename}.sha256", f"{filename}.manifest.json", f"{filename}.inspection.txt")
    for name in published_names:
        if (output / name).exists() or (output / name).is_symlink():
            raise ValueError(f"Refusing to overwrite an existing artifact: {output / name}")
    with tempfile.TemporaryDirectory(prefix=".ccpro-debian-", dir=output) as temporary:
        work = Path(temporary)
        package_root = work / "debian" / PACKAGE
        app = package_root / PREFIX
        app.mkdir(parents=True)
        included = []
        elfs = {}
        linked = {}
        for name, inventory in manifests.items():
            media = inventory["media"]
            ceiling = (2, int(media["glibc_ceiling"].split(".")[1]), 0) if "ubuntu" in media else BASELINE
            tree = app / name
            if combined:
                # The launcher pins the exact manifest bytes for each ABI.
                selector = payload / "creator-desktop"
                original = payload / name / "runtime-manifest.json"
                pins = (f'dir="$root/{name}"', f"expected={digest(original)}",
                        f'desktop={digest(payload / name / "creator-desktop")}')
                lines = [line.strip() for line in selector.read_text().splitlines()]
                if not any(tuple(lines[i:i + 3]) == pins for i in range(len(lines))):
                    raise ValueError(f"Selector does not match {name}")
                put(tree / original.name, original.read_bytes())
            for entry in inventory["files"]:
                relative = entry["path"]
                source = payload / name / relative
                file = source.stat()
                if file.st_size != entry["size"] or digest(source) != entry["sha256"]:
                    raise ValueError(f"Staged payload digest/size mismatch: {relative}")
                if relative == "creator-mlx" and not combined:
                    continue
                target = tree / relative
                target.parent.mkdir(parents=True, exist_ok=True)
                inode = (file.st_dev, file.st_ino)
                if inode in linked:
                    os.link(linked[inode], target)
                else:
                    shutil.copyfile(source, target, follow_symlinks=False)
                    if digest(target) != entry["sha256"]:
                        raise ValueError(f"Payload changed while staging: {relative}")
                    target.chmod(0o755 if relative in EXECUTABLES or file.st_mode & 0o111 else 0o644)
                    if file.st_nlink > 1:
                        linked[inode] = target
                info = elf_info(target, ceiling, relative in ("ffmpeg", "ffprobe")
                                and relative in media.get("private_glibc_imports", []))
                if info is not None:
                    elfs[target] = info
                elif relative in EXECUTABLES:
                    raise ValueError(f"Expected an amd64 executable: {relative}")
                included.append(entry)
        if combined:
            put(app / "creator-desktop", selector.read_bytes(), 0o755)
        else:
            manifest["files"] = included
            put(app / "runtime-manifest.json", json.dumps(manifest, indent=2, sort_keys=True) + "\n")
        if "ubuntu" in manifest["media"]:
            # The 26.04 tree is unreachable on older hosts. Scanning both with
            # Jammy's dpkg-shlibdeps would impose the wrong ABI on the selector.
            minimum = manifest["media"]["glibc_ceiling"]
            dependencies = ", ".join((*RUNTIME_DEPENDENCIES, f"libc6 (>= {minimum})",
                "libpipewire-0.3-0 | libpipewire-0.3-0t64", "libsystemd0", "libdbus-1-3",
                "libegl1", "libgl1", "libgl1-mesa-dri"))
        else:
            minimum = "2.36"
            dependencies = shared_dependencies(work, package_root, app, elfs)
        resources = app / variants[0]
        desktop = package_root / f"usr/share/applications/{PACKAGE}.desktop"
        # The existing positional CLI works both with and without a document.
        put(desktop, f"[Desktop Entry]\nType=Application\nName=Content Creator Pro by Nexyra\nComment=Record and edit video projects\nExec=/usr/bin/{PACKAGE} %f\nIcon={PACKAGE}\nTerminal=false\nCategories=AudioVideo;Video;AudioVideoEditing;\nMimeType=application/x-nexyra-ccpro;\nStartupNotify=true\n")
        run(["desktop-file-validate", str(desktop)])
        put(package_root / f"usr/share/mime/packages/{PACKAGE}.xml", '<?xml version="1.0" encoding="UTF-8"?>\n<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">\n  <mime-type type="application/x-nexyra-ccpro"><comment>Content Creator Pro project</comment><glob pattern="*.ccpro"/><icon name="application-x-nexyra-ccpro"/></mime-type>\n</mime-info>\n')
        for context, icon in (("apps", PACKAGE), ("mimetypes", "application-x-nexyra-ccpro")):
            put(package_root / f"usr/share/icons/hicolor/scalable/{context}/{icon}.svg", (resources / "resources/cc-pro-v7.svg").read_bytes())
            png = (resources / "resources/icon.png").read_bytes()
            if png[:16] != b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR" or len(png) < 24:
                raise ValueError("resources/icon.png is not a PNG with a valid IHDR")
            width, height = struct.unpack_from(">II", png, 16)
            if width != height or width not in (16, 24, 32, 48, 64, 128, 256, 512, 1024):
                raise ValueError("resources/icon.png must use a standard square icon size")
            put(package_root / f"usr/share/icons/hicolor/{width}x{height}/{context}/{icon}.png", png)
        put(package_root / f"usr/share/doc/{PACKAGE}/copyright", (resources / "LICENSE").read_bytes())
        put(package_root / f"usr/share/doc/{PACKAGE}/CI-BUILD.json", json.dumps({
            "schema": 1, "version": args.version, "source_sha": args.source_sha,
            "target": manifest["target"], "toolchain": manifest["toolchain"],
            "minimum_glibc_ceiling": minimum, "signing": "unsigned-preview",
            "clean_machine_qualification": "not performed by this helper",
        }, indent=2, sort_keys=True) + "\n")
        launcher = package_root / f"usr/bin/{PACKAGE}"
        launcher.parent.mkdir(parents=True, exist_ok=True)
        link = f"/{PREFIX}/creator-desktop"
        launcher.symlink_to(link)
        control = package_root / "DEBIAN"
        control.mkdir()
        cache_script = """#!/bin/sh
set -e
case "$1" in
    configure|triggered|remove|purge|abort-install|disappear)
        if command -v update-desktop-database >/dev/null 2>&1; then update-desktop-database -q /usr/share/applications; fi
        if command -v update-mime-database >/dev/null 2>&1; then update-mime-database /usr/share/mime; fi
        if command -v gtk-update-icon-cache >/dev/null 2>&1; then gtk-update-icon-cache -q -f -t /usr/share/icons/hicolor; fi
        ;;
esac
exit 0
"""
        put(control / "postinst", cache_script, 0o755)
        put(control / "postrm", cache_script, 0o755)
        expected = {}
        for path in sorted(package_root.rglob("*")):
            if path.is_symlink():
                continue
            if path.is_dir():
                path.chmod(0o755)
            elif not path.is_relative_to(control):
                expected[path.relative_to(package_root).as_posix()] = (path.stat().st_size, stat.S_IMODE(path.stat().st_mode), digest(path))
        package_root.chmod(0o755)
        installed_size = (sum(item[0] for item in expected.values()) + 1023) // 1024
        put(control / "control", f"Package: {PACKAGE}\nVersion: {args.version}\nSection: video\nPriority: optional\nArchitecture: amd64\nMaintainer: {MAINTAINER}\nInstalled-Size: {installed_size}\nDepends: {dependencies}\nDescription: Content Creator Pro by Nexyra\n Native desktop recording and video-editing application with bundled media\n runtimes. This CI preview is unsigned; native release qualification is separate.\n")
        put(control / "md5sums", "".join(f"{digest(package_root / name, 'md5')}  {name}\n" for name in sorted(expected)))
        archive = work / filename
        run(["dpkg-deb", "--root-owner-group", "--uniform-compression", "-Zzstd", "-z8", "--build", str(package_root), str(archive)], timeout=1800)
        for field, value in (("Package", PACKAGE), ("Version", args.version), ("Architecture", "amd64"), ("Depends", dependencies)):
            if run(["dpkg-deb", "--field", str(archive), field]).strip() != value:
                raise ValueError(f"Finished DEB has unexpected {field}")
        inspect_archive(archive, expected, link)
        report = {
            "schema": 1, "artifact": filename, "version": args.version,
            "source_sha": args.source_sha, "target": manifest["target"],
            "sha256": digest(archive), "size": archive.stat().st_size,
            "depends": dependencies, "signing": "unsigned-preview",
            "root_ownership_and_member_digests_verified": True,
            "installation_performed": False,
            "payload_files": [{"path": name, "size": value[0], "mode": oct(value[1]), "sha256": value[2]} for name, value in sorted(expected.items())],
        }
        inspection = run(["dpkg-deb", "--info", str(archive)]) + run(["dpkg-deb", "--contents", str(archive)])
        put(work / f"{filename}.sha256", f"{report['sha256']}  {filename}\n")
        put(work / f"{filename}.manifest.json", json.dumps(report, indent=2, sort_keys=True) + "\n")
        put(work / f"{filename}.inspection.txt", inspection)
        # Hard-link publication refuses racing outputs instead of replacing
        # another candidate. Roll back only links created by this invocation.
        published = []
        try:
            for name in published_names:
                os.link(work / name, output / name)
                published.append(output / name)
        except OSError:
            for path in published:
                path.unlink()
            raise
    print(destination)
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, ValueError, subprocess.SubprocessError, tarfile.TarError) as error:
        print(f"Debian packaging failed: {error}", file=sys.stderr)
        raise SystemExit(1)
