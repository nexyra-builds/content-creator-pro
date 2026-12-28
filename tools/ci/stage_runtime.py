#!/usr/bin/env python3
"""CC-09/10/11: prepare a fresh native installer payload and its provenance."""
import argparse
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import platform
import re
import shutil
import subprocess
import tarfile
import time
import urllib.request
import zipfile

ROOT = Path(__file__).resolve().parents[2]
WORKSPACE = ROOT / "prod"
WORKERS = ("creator-desktop", "creator-analysis", "creator-render", "creator-animation", "creator-capture")


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def run(*args, cwd=None):
    return subprocess.check_output(args, cwd=cwd, text=True, stderr=subprocess.STDOUT)


def fetch(url, destination, expected):
    if destination.is_file() and digest(destination) == expected:
        return
    temporary = destination.with_suffix(destination.suffix + ".part")
    for attempt in range(3):
        try:
            request = urllib.request.Request(url, headers={"User-Agent": "Content-Creator-Pro-CI"})
            with urllib.request.urlopen(request, timeout=90) as response, temporary.open("wb") as out:
                shutil.copyfileobj(response, out, 1024 * 1024)
            if digest(temporary) != expected:
                raise RuntimeError("Media download SHA-256 differs from media-lock.json")
            temporary.replace(destination)
            return
        except Exception:
            temporary.unlink(missing_ok=True)
            if attempt == 2:
                raise
            time.sleep(2 ** attempt)


def extract_media(archive, destination):
    # Never use archive extraction APIs that can follow links or write outside staging.
    def copy_member(name, size, stream):
        relative = PurePosixPath(name)
        if relative.is_absolute() or ".." in relative.parts or "\\" in name or ":" in name:
            raise RuntimeError("Unsafe media archive member")
        if size > 1024 * 1024 * 1024:
            raise RuntimeError("Oversized media archive member")
        target = destination.joinpath(*relative.parts)
        target.parent.mkdir(parents=True, exist_ok=True)
        with stream, target.open("xb") as out:
            shutil.copyfileobj(stream, out)
    if archive.suffix == ".zip":
        with zipfile.ZipFile(archive) as bundle:
            for member in bundle.infolist():
                if not member.is_dir():
                    if (member.external_attr >> 16) & 0o170000 == 0o120000:
                        raise RuntimeError("Media archive contains a symlink")
                    copy_member(member.filename, member.file_size, bundle.open(member))
    else:
        with tarfile.open(archive) as bundle:
            for member in bundle:
                if member.isfile():
                    copy_member(member.name, member.size, bundle.extractfile(member))
                elif not member.isdir():
                    raise RuntimeError("Media archive contains a special file")


def stage(args):
    if not re.fullmatch(r"\d+\.\d+\.\d+\.\d+", args.version) or not re.fullmatch(r"[0-9a-f]{40}", args.source_sha):
        raise ValueError("Expected numeric four-part version and full source commit")
    systems = {"Linux": ("linux", "x86_64-unknown-linux-gnu", "x86_64"),
               "Windows": ("windows", "x86_64-pc-windows-msvc", "amd64"),
               "Darwin": ("macos", "aarch64-apple-darwin", "arm64")}
    system, target, machine = systems[platform.system()]
    if args.target != target or platform.machine().lower() != machine:
        raise RuntimeError("The installer must be built on its declared native architecture")
    if system == "macos":
        translated = subprocess.run(["sysctl", "-in", "sysctl.proc_translated"], text=True,
                                    stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False)
        if translated.stdout.strip() == "1":
            raise RuntimeError("Rosetta cannot build the native Apple silicon installer")
        if translated.returncode and "unknown oid" not in translated.stderr.lower():
            raise RuntimeError("Cannot establish native Apple execution")
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    notices = output / "notices"
    resources = output / "resources"
    notices.mkdir()
    resources.mkdir()
    suffix = ".exe" if system == "windows" else ""
    for name in WORKERS + (("creator-mlx",) if system == "macos" else ()):
        source = args.binaries / (name + suffix)
        if not source.is_file() or source.is_symlink():
            raise RuntimeError(f"Missing regular native binary: {source.name}")
        shutil.copy2(source, output / source.name)
    shutil.copy2(WORKSPACE / "LICENSE", output / "LICENSE")
    for name in ("OFL.txt", "FONT_NOTICES.txt", "MONTSERRAT_LICENSE.txt"):
        shutil.copy2(WORKSPACE / "assets/brand/concept-04/type" / name, notices / name)
    for name in ("cc-pro-v7.svg", "cc-pro-v7.png"):
        shutil.copy2(WORKSPACE / "assets/brand" / name, resources / ("icon.png" if name.endswith("png") else name))
    # Convert the existing approved icon only; no generated/replacement branding.
    from PIL import Image
    with Image.open(resources / "icon.png") as icon:
        if system == "windows":
            icon.save(resources / "icon.ico", sizes=[(n, n) for n in (16, 24, 32, 48, 64, 128, 256)])
        elif system == "macos":
            icon.save(resources / "icon.icns")
    lock = json.loads((ROOT / "tools/ci/media-lock.json").read_text())
    media = {"lock": lock}
    if system == "macos":
        prefix = Path(run("brew", "--prefix", lock[system]["formula"]).strip())
        origins = {}
        for name in ("ffmpeg", "ffprobe"):
            original = (prefix / "bin" / name).resolve(strict=True)
            shutil.copy2(original, output / name)
            origins[name] = str(original)
        (output / "macho-origins.json").write_text(json.dumps(origins, indent=2) + "\n")
        dependencies = run("brew", "deps", "--installed", "--recursive", lock[system]["formula"]).splitlines()
        formulas = [lock[system]["formula"], *dependencies]
        media["homebrew"] = json.loads(run("brew", "info", "--json=v2", *formulas))
        for formula in formulas:
            cellar = Path(run("brew", "--prefix", formula).strip()).resolve()
            folder = notices / "homebrew" / formula.replace("/", "_")
            folder.mkdir(parents=True)
            for path in cellar.rglob("*"):
                if path.is_file() and not path.is_symlink() and (path.name.upper().startswith(("LICENSE", "COPYING", "NOTICE", "AUTHORS")) or path.suffix == ".rb"):
                    dest = folder / path.relative_to(cellar)
                    dest.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copy2(path, dest)
    else:
        args.cache.mkdir(parents=True, exist_ok=True)
        archive = args.cache / Path(lock[system]["url"]).name
        fetch(lock[system]["url"], archive, lock[system]["sha256"])
        extracted = output / ".media-extracted"
        extracted.mkdir()
        extract_media(archive, extracted)
        for name in ("ffmpeg", "ffprobe"):
            candidates = list(extracted.rglob(name + suffix))
            if len(candidates) != 1:
                raise RuntimeError("Expected exactly one copy of each media executable")
            shutil.copy2(candidates[0], output / candidates[0].name)
        media_notices = notices / "ffmpeg"
        media_notices.mkdir()
        for path in extracted.rglob("*"):
            if path.is_file() and "bin" not in path.relative_to(extracted).parts:
                dest = media_notices / path.relative_to(extracted)
                dest.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(path, dest)
        shutil.rmtree(extracted)
    media_versions = []
    for name in ("ffmpeg", "ffprobe"):
        binary = output / (name + suffix)
        if system != "windows":
            binary.chmod(0o755)
        version = run(str(binary), "-version")
        protocols = run(str(binary), "-hide_banner", "-protocols")
        match = re.search(r"version\s+n?(\d+)", version)
        if not match or int(match[1]) < 7 or "--enable-nonfree" in version or not re.search(r"(?m)^\s*fd\s*$", protocols):
            raise RuntimeError("Media runtime must be redistributable FFmpeg 7+ with fd protocol")
        if system == "macos":
            full_version = re.search(r"version\s+n?(\d+)\.(\d+)(?:\.(\d+))?", version)
            if not full_version:
                raise RuntimeError("Cannot determine Homebrew FFmpeg version")
            actual = tuple(int(part or 0) for part in full_version.groups())
            minimum = tuple(map(int, lock[system]["minimum_version"].split('.')))
            if actual < minimum:
                raise RuntimeError("Homebrew FFmpeg is older than the recorded minimum")
            media_versions.append(actual)
        media[name] = {"version": version, "protocols": protocols}
    if len(set(media_versions)) > 1:
        raise RuntimeError("FFmpeg and FFprobe must be the same version")
    encoders = run(str(output / ("ffmpeg" + suffix)), "-hide_banner", "-encoders")
    for encoder in ("libx264", "libx265", "libvpx-vp9", "aac", "libopus"):
        if not re.search(r"\s" + re.escape(encoder) + r"\s", encoders):
            raise RuntimeError(f"Media runtime lacks the existing export encoder {encoder}")
    filters = run(str(output / ("ffmpeg" + suffix)), "-hide_banner", "-filters")
    required = ("afftdn", "agate", "alimiter", "highpass", "lowpass", "equalizer",
                "aresample", "apad", "atrim", "asetpts", "fps", "colorspace")
    for name in required:
        if not re.search(r"\s" + re.escape(name) + r"\s", filters):
            raise RuntimeError(f"Bundled media runtime lacks the required filter {name}")
    media["verified_filters"] = list(required)
    media["optional_encoders"] = [name for name in (
        "h264_nvenc", "h264_amf", "h264_vaapi", "h264_videotoolbox"
    ) if re.search(r"\s" + re.escape(name) + r"\s", encoders)]
    (notices / "media-provenance.json").write_text(json.dumps(media, indent=2) + "\n")
    metadata = json.loads(run("cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", target, cwd=WORKSPACE))
    # CC-43 / CC-84. Preserve notices for statically linked native codecs.
    vision = (Path(os.environ["RUNNER_TEMP"]) / "ccpro-vision" if "RUNNER_TEMP" in os.environ
              else ROOT / ".ci-cache/vision")
    for name in ("LICENSE.md", "README.ijg"):
        shutil.copy2(vision / "opencv-4.12.0/3rdparty/libjpeg-turbo" / name, notices / ("libjpeg-turbo-" + name))
    (notices / "JPEG.txt").write_text("This software is based in part on the work of the Independent JPEG Group.\n")
    for package in metadata["packages"]:
        if package["name"] == "libwebp-sys2":
            for name in ("COPYING", "PATENTS"):
                shutil.copy2(Path(package["manifest_path"]).parent / "c_src" / name,
                             notices / f"libwebp-{package['version']}-{name}.txt")
    # Component inventory records actual resolved versions/licenses, not certification.
    inventory = [{key: p.get(key) for key in ("name", "version", "license", "source", "repository")}
                 for p in metadata["packages"]]
    (notices / "rust-components.json").write_text(json.dumps(inventory, indent=2) + "\n")
    manifest = {"schema": 1, "version": args.version, "source_sha": args.source_sha,
                "target": target, "toolchain": run("rustc", "--version", cwd=WORKSPACE).strip(),
                "media": media, "files": []}
    for path in sorted(output.rglob("*")):
        if path.is_file():
            manifest["files"].append({"path": path.relative_to(output).as_posix(), "sha256": digest(path), "size": path.stat().st_size})
    (output / "runtime-manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print(f"Staged {len(manifest['files'])} files for {target} at {args.source_sha}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binaries", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--cache", type=Path, default=ROOT / ".ci-cache/media")
    parser.add_argument("--version", required=True)
    parser.add_argument("--source-sha", required=True)
    parser.add_argument("--target", required=True)
    stage(parser.parse_args())
