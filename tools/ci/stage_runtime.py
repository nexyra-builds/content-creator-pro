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
import stat
import subprocess
import tarfile
import tempfile
import time
import urllib.request
import zipfile

ROOT = Path(__file__).resolve().parents[2]
WORKSPACE = ROOT / "prod"
WORKERS = ("creator-desktop", "creator-analysis", "creator-render", "creator-animation", "creator-capture")


def digest(path):
    with path.open("rb") as stream:
        # Ubuntu 22.04 ships Python 3.10, before hashlib.file_digest.
        checksum = hashlib.sha256()
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            checksum.update(block)
        return checksum.hexdigest()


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
    # CC-11.06. A CPU payload has no mandatory MLX dependency.
    mlx = args.binaries / "creator-mlx"
    for name in WORKERS + (("creator-mlx",) if system == "macos" and mlx.exists() else ()):
        source = args.binaries / (name + suffix)
        if not source.is_file() or source.is_symlink():
            raise RuntimeError(f"Missing regular native binary: {source.name}")
        shutil.copy2(source, output / source.name)
    # CC-11.02–03 / CC-148. Ship only the pinned native ManimGL pack.
    family = {"linux": "linux-x86_64", "windows": "windows-x86_64",
              "macos": "macos-aarch64"}[system]
    packs = args.binaries / "runtimes" / family
    expected = {}
    native = []
    for parent in (packs.parent, packs):
        if parent.is_symlink() or (parent.exists() and
                (not parent.is_dir() or getattr(parent.lstat(), "st_file_attributes", 0) & 0x400)):
            raise ValueError("Runtime roots must be real directories")
    # uv is a build dependency only. Never repair a damaged prebuilt pack.
    build_packs = not packs.exists()
    if build_packs:
        if not run("uv", "--version").startswith("uv 0.11.26 "):
            raise RuntimeError("Use the pinned uv 0.11.26 Python catalog for CPython 3.13.14")
        generated = tempfile.TemporaryDirectory(prefix="creator-python-")
        work = Path(generated.name)
        subprocess.run(["uv", "--no-config", "python", "install", "3.13.14", "--no-bin",
                        "--install-dir", str(work / "python")], check=True)
        roots = [p for p in (work / "python").glob("cpython-3.13.14-*")
                 if p.is_dir() and not p.is_symlink()]
        if len(roots) != 1:
            raise RuntimeError("Missing native CPython 3.13.14 distribution")
        base = roots[0]
        packs = work / family
        packs.mkdir()
    engine = "manimgl-1.7.2"
    folder = packs / engine
    pin = packs / (engine + ".sha256")
    sums = folder / "SHA256SUMS"
    lock_path = ROOT / "tools/ci" / f"{engine}.requirements.txt"
    if build_packs:
        for path in base.rglob("*"):
            if path.is_symlink() and (path.is_dir() or not path.resolve(strict=True).is_relative_to(base)):
                raise ValueError("Unsafe CPython distribution link")
        shutil.copytree(base, folder, ignore=shutil.ignore_patterns("__pycache__", "*.pyc"))
        python = folder / ("python.exe" if system == "windows" else "bin/python3.13")
        packages = folder / ("Lib/site-packages" if system == "windows" else "lib/python3.13/site-packages")
        subprocess.run(["uv", "--no-config", "pip", "install", "--python", str(python),
                        "--target", str(packages), "--require-hashes", "--no-deps", "--link-mode", "copy",
                        "-r", str(lock_path)], cwd=work, check=True)
        subprocess.run(["uv", "--no-config", "pip", "check", "--python", str(python)], cwd=work, check=True)
        with sums.open("x", encoding="utf-8", newline="\n") as listing:
            for path in sorted(folder.rglob("*")):
                if path.is_file() and path != sums:
                    listing.write(f"{digest(path)}  {path.relative_to(folder).as_posix()}\n")
        pin.write_text(digest(sums) + "\n", encoding="ascii")
    shutil.copy2(lock_path, notices / lock_path.name)
    if not folder.is_dir() or not pin.is_file() or not sums.is_file():
        raise RuntimeError(f"Missing offline {family} runtime or pin for {engine}")
    for source in (folder, pin, sums):
        info = source.lstat()
        if (getattr(info, "st_file_attributes", 0) & 0x400
                or not (stat.S_ISDIR(info.st_mode) if source == folder else stat.S_ISREG(info.st_mode))):
            raise ValueError("Unsafe runtime pack entry")
    if pin.stat().st_size > 128 or sums.stat().st_size > 32 << 20:
        raise ValueError("Oversize runtime manifest")
    pin_bytes = pin.read_bytes()
    approved = pin_bytes.decode("ascii").strip()
    catalog = sums.read_bytes()
    if hashlib.sha256(catalog).hexdigest() != approved:
        raise ValueError(f"Manifest digest mismatch for {engine}")
    files = {}
    for row in catalog.decode("utf-8").splitlines():
        sha, separator, name = row.partition("  ")
        if (not separator or not re.fullmatch("[a-f0-9]{64}", sha) or not name
                or name in files or name == "SHA256SUMS" or ":" in name or "\\" in name
                or re.search(r"(?i)/site-packages/manim(?:/|-[^/]+\.dist-info/)", name)
                or PurePosixPath(name).is_absolute() or ".." in PurePosixPath(name).parts
                or PurePosixPath(name).as_posix() != name):
            raise ValueError(f"Invalid runtime catalog entry in {engine}")
        files[name] = sha
    interpreter = "python.exe" if system == "windows" else "bin/python3.13"
    required = ("manimlib/__init__.py", f"{engine}.dist-info/METADATA",
                "numpy/__init__.py", "manimpango/__init__.py")
    if interpreter not in files or not all(
            any(path.endswith("/" + item) for path in files) for item in required):
        raise ValueError(f"Incomplete Python environment for {engine}")
    files["SHA256SUMS"] = approved
    destination = output / "runtimes" / family / engine
    destination.mkdir(parents=True)
    for source in folder.rglob("*"):
        info = source.lstat()
        if stat.S_ISLNK(info.st_mode) or getattr(info, "st_file_attributes", 0) & 0x400:
            raise ValueError("Runtime packs cannot contain links or reparse points")
        if stat.S_ISDIR(info.st_mode):
            continue
        name = source.relative_to(folder).as_posix()
        if not stat.S_ISREG(info.st_mode) or name not in files:
            raise ValueError(f"Unexpected file in {engine}")
        dest = destination / name
        dest.parent.mkdir(parents=True, exist_ok=True)
        with source.open("rb") as src, dest.open("xb") as dst:
            shutil.copyfileobj(src, dst, 1024 * 1024)
        if system != "windows":
            dest.chmod(0o755 if info.st_mode & 0o111 else 0o644)
        expected[dest] = files.pop(name)
        if name == interpreter or re.search(r"(?i)\.(?:pyd|dll|dylib|so(?:\.\d+)*)$", name):
            if digest(dest) != expected[dest]:
                raise ValueError(f"Invalid pinned native file: {name}")
            native.append(dest)
    if files:
        raise ValueError(f"Incomplete runtime pack for {engine}")
    (destination.parent / pin.name).write_bytes(pin_bytes)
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
    # CC-11. Reject foreign workers, media tools and native modules before
    # running the first media command. Universal Mach-O must contain arm64.
    native.extend(output / (name + suffix) for name in (*WORKERS, "ffmpeg", "ffprobe"))
    # CC-11.06 / CC-132. Only the matching redistributable pair may enter
    # this directory. The OS supplies the driver. No need for a CUDA SDK.
    cuda = args.cuda_runtime
    if cuda:
        if system not in ("linux", "windows") or cuda.is_symlink():
            raise ValueError("Invalid CUDA input for this target")
        folder = output / "cuda"
        folder.mkdir()
        for v in (13, 12):
            names = ((f"libcublas.so.{v}", f"libcublasLt.so.{v}") if system == "linux" else
                     (f"cublas64_{v}.dll", f"cublasLt64_{v}.dll"))
            if all((cuda / name).is_file() for name in names):
                for name in names:
                    source = cuda / name
                    if source.is_symlink():
                        raise ValueError("Expected a regular CUDA library")
                    shutil.copy2(source, folder / name)
                    native.append(folder / name)
                shutil.copy2(cuda / "LICENSE", notices / "CUDA-LICENSE")
                media["cuda_blas_major"] = v
                break
        else:
            raise ValueError("Missing a complete CUDA 12 or 13 cuBLAS pair")
    if system == "macos" and (output / "creator-mlx").is_file():
        native.append(output / "creator-mlx")
    for binary in native:
        with binary.open("rb") as stream:
            header = stream.read(64)
            if system == "windows":
                if len(header) != 64 or header[:2] != b"MZ":
                    raise ValueError(f"Missing PE header for {binary.name}")
                stream.seek(int.from_bytes(header[60:64], "little"))
                pe = stream.read(26)
                if pe[:6] != b"PE\0\0\x64\x86" or pe[24:26] != b"\x0b\x02":
                    raise ValueError(f"Expected x64 PE32+ for {binary.name}")
            elif system == "linux":
                if header[:7] != b"\x7fELF\x02\x01\x01" or header[18:20] != b"\x3e\0":
                    raise ValueError(f"Expected x86-64 ELF for {binary.name}")
            else:
                run("/usr/bin/lipo", str(binary), "-verify_arch", "arm64")
                loads = run("/usr/bin/otool", "-arch", "arm64", "-l", str(binary))
                versions = re.findall(r"(?m)^\s*minos (\d+)\.(\d+)", loads)
                if not versions or any((int(a), int(b)) > (14, 0) for a, b in versions):
                    raise ValueError(f"Cannot confirm macOS 14 compatibility for {binary.name}")
    # CC-11.04. Resolve native dependencies before running the payload. Never
    # collect GPU drivers or resolve a missing library from a developer PATH.
    host = set()
    if system == "linux":
        # CC-12.02/04. Keep glibc, device drivers and session services on
        # the host. Keep each wheel's private libraries inside its pinned pack.
        release = platform.freedesktop_os_release()
        ubuntu = release.get("VERSION_ID")
        if release.get("ID") != "ubuntu" or ubuntu not in ("22.04", "26.04"):
            raise ValueError("Build native Linux delivery on Ubuntu 22.04 or 26.04")
        minor = 43 if ubuntu == "26.04" else 35
        media["ubuntu"] = ubuntu
        private = output / "lib"
        private.mkdir()
        env = {"PATH": "/usr/bin:/bin", "LC_ALL": "C"}
        origins = {}
        for binary in native:
            if binary in expected:
                pack = output.joinpath(*binary.relative_to(output).parts[:3])
                env["LD_LIBRARY_PATH"] = str(pack / "lib")
            else:
                env.pop("LD_LIBRARY_PATH", None)
            links = subprocess.run(["/usr/bin/ldd", binary], env=env, text=True,
                                   stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=20)
            if links.returncode or "not found" in links.stdout:
                raise ValueError(f"Unresolved native imports for {binary.name}: {links.stdout[:500]}")
            for line in links.stdout.splitlines():
                match = re.fullmatch(r"\s*(\S+) => (/.+) \(0x[0-9a-fA-F]+\)", line)
                if not match:
                    continue
                soname, path = match.groups()
                source = Path(path).resolve(strict=True)
                if source.is_relative_to(output):
                    if (binary.parent == output / "cuda" and source.parent == binary.parent
                            and soname.startswith("libcublasLt.so.")):
                        continue
                    if binary not in expected or not source.is_relative_to(pack):
                        raise ValueError(f"Unexpected cross-runtime dependency: {soname}")
                    continue
                if (Path(soname).name != soname or not source.is_relative_to("/usr/lib")
                        or any(p.stat().st_uid or p.stat().st_mode & 0o022 for p in source.parents)
                        or source.stat().st_uid or source.stat().st_mode & 0o022):
                    raise ValueError(f"Untrusted dependency: {source}")
                if re.match(r"lib(?:c|dl|m|mvec|pthread|rt|util|resolv|anl)\.so\.", soname) or (
                        soname.startswith(("libpipewire", "libspa-", "libsystemd", "libdbus",
                                           "libGL", "libEGL", "libdrm", "libgbm", "libvulkan",
                                           "libcuda.", "libnvidia-", "libva.", "libvdpau"))):
                    host.add(soname)
                    continue
                if origins.setdefault(soname, source) != source:
                    raise ValueError(f"Conflicting dependencies: {soname}")
        # Keep redistribution notices with each system package selected on
        # the Debian build host, including transitive Cairo/Pango libraries.
        licenses = notices / "native"
        licenses.mkdir()
        packages = {}
        # Resolve usr-merged and traditional Jammy dpkg paths in one pass.
        paths = {str(p) for p in origins.values()}
        paths.update(p[4:] for p in list(paths) if p.startswith("/usr/lib/"))
        owners = subprocess.run(["dpkg-query", "-S", *sorted(paths)], text=True,
                                stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        for row in owners.stdout.splitlines():
            package, sep, path = row.partition(": ")
            if sep and path in paths:
                packages[Path(path).resolve()] = package.split(":", 1)[0]
        for name, source in sorted(origins.items()):
            package = packages.get(source, "")
            if not re.fullmatch(r"[a-z0-9.+-]+", package):
                raise ValueError(f"Unknown native library owner for {name}")
            shutil.copy2(Path("/usr/share/doc") / package / "copyright", licenses / package)
            shutil.copy2(source, private / name)
            if run("patchelf", "--print-rpath", private / name).strip():
                run("patchelf", "--force-rpath", "--set-rpath", "$ORIGIN", private / name)
        # CC-12.01. The editor alone is insufficient. Extension modules
        # and transitive libraries must also load on the selected baseline.
        for path in [*native, *private.iterdir()]:
            symbols = run("/usr/bin/readelf", "--version-info", path)
            if "GLIBC_ABI_DT_RELR" in symbols and minor < 36:
                raise ValueError(f"{path.name} requires glibc 2.36 for packed relocations")
            symbols = symbols.replace("GLIBC_ABI_DT_RELR", "GLIBC_2.36")
            for symbol in set(re.findall(r"Name: GLIBC_([\w.]+)", symbols)):
                # The SHA-pinned media archive statically links resolver code
                # using private libc symbols. Require eager resolution on each
                # actual native baseline and record this qualification limit.
                if symbol == "PRIVATE" and path in (output / "ffmpeg", output / "ffprobe"):
                    media.setdefault("private_glibc_imports", []).append(path.name)
                    continue
                if (not re.fullmatch(r"\d+\.\d+(?:\.\d+)?", symbol)
                        or tuple(map(int, symbol.split("."))) > (2, minor, 0)):
                    raise ValueError(f"{path.name} requires GLIBC_{symbol}, outside Ubuntu {ubuntu}")
        media["glibc_ceiling"] = f"2.{minor}"
        # RPATH applies through indirect dependencies, including libpulsecommon.
        # No launcher or environment mutation is needed on the user's machine.
        for binary in native:
            if binary not in expected and binary.parent == output:
                binary.chmod(0o755)
                run("patchelf", "--force-rpath", "--set-rpath", "$ORIGIN/lib", binary)
                if binary.name in media.get("private_glibc_imports", []):
                    subprocess.run([binary, "-version"], env=dict(env, LD_BIND_NOW="1"),
                                   stdout=subprocess.DEVNULL, timeout=20, check=True)
                resolved = subprocess.check_output(["/usr/bin/ldd", binary], env=env, text=True)
                if "not found" in resolved:
                    raise ValueError(f"Unresolved library after relocation: {binary.name}")
                for name, path in re.findall(r"(?m)^\s*(\S+) => (/.+) \(0x[0-9a-fA-F]+\)$", resolved):
                    if name not in host and Path(path).resolve() != private / name:
                        raise ValueError(f"Host library leaked into {binary.name}: {name}")
    elif system == "windows":
        # CC-11.02/04. The MSVC redist is an explicit build input. Never
        # vendor driver DLLs, the Windows UCRT or anything found via PATH.
        system32 = Path(os.environ["SystemRoot"]) / "System32"
        redist = os.environ.get("VCToolsRedistDir")
        pending = list(native)
        inspected = set()
        while pending:
            binary = pending.pop()
            if binary in inspected:
                continue
            inspected.add(binary)
            imports = run("dumpbin", "/NOLOGO", "/DEPENDENTS", str(binary))
            for dll in re.findall(r"(?im)^\s*([\w.+-]+\.dll)\s*$", imports):
                name = dll.lower()
                if name.startswith(("api-ms-win-", "ext-ms-win-")):
                    host.add(name)
                    continue
                if (binary.parent == output / "cuda" and name.startswith("cublaslt64_")
                        and (binary.parent / name).is_file()):
                    continue
                if name.startswith(("nvcuda", "nvencodeapi", "cublas", "cudart", "amfrt")):
                    raise ValueError(f"Mandatory driver or accelerator import: {name}")
                root = output
                if binary in expected:
                    root = output.joinpath(*binary.relative_to(output).parts[:3])
                    if (binary.parent / name).is_file() or (root / name).is_file():
                        continue
                if (output / name).is_file():
                    continue
                crt = re.fullmatch(r"(?:msvcp|vcruntime|concrt|vcomp)14[0-9][\w]*\.dll", name)
                if not crt and (system32 / name).is_file():
                    host.add(name)
                    continue
                if root != output:
                    raise ValueError(f"Pinned Python pack lacks {name} for {binary.name}")
                sources = ([p for p in (Path(redist) / "x64").glob("Microsoft.VC*/" + name)
                            if p.parent.suffix.lower() in (".crt", ".openmp")]
                           if crt and redist else [args.binaries / name])
                if len(sources) != 1 or not sources[0].is_file() or sources[0].is_symlink():
                    raise ValueError(f"Missing or ambiguous x64 dependency {name} for {binary.name}")
                with sources[0].open("rb") as stream:
                    header = stream.read(64)
                    stream.seek(int.from_bytes(header[60:64], "little"))
                    pe = stream.read(26)
                    if (header[:2] != b"MZ" or pe[:6] != b"PE\0\0\x64\x86"
                            or pe[24:26] != b"\x0b\x02" or not pe[23] & 0x20):
                        raise ValueError(f"Invalid x64 library: {name}")
                shutil.copy2(sources[0], output / name)
                pending.append(output / name)
    else:
        # Reuse the native Mach-O dependency walker without building any
        # installer. Relocate the flat desktop tree before hashing its files.
        from package_macos import Package, system_library
        with tempfile.TemporaryDirectory(dir=output) as scratch:
            work = Path(scratch)
            graph = Package(output, work / "runtime", "arm64", work / "loads.json", "14.0")
            roots = []
            for binary in native:
                if binary in expected:
                    # A pinned pack must already be relocatable. Do not
                    # rewrite or re-sign the publisher's pinned files.
                    pack = output.joinpath(*binary.relative_to(output).parts[:3])
                    python = pack / "bin/python3.13"
                    info = graph.inspect(binary)
                    paths = [graph.expand(rp, binary, python).resolve() for rp in info["rpaths"]]
                    if any(not rp.is_relative_to(pack) for rp in paths):
                        raise ValueError(f"External Python run path in {binary.name}")
                    for name in info["dependencies"]:
                        if system_library(name):
                            host.add(name)
                        elif not graph.resolve(name, binary, python, tuple(paths)).is_relative_to(pack):
                            raise ValueError(f"External Python dependency in {binary.name}: {name}")
                    continue
                source = Path(origins.get(binary.name, binary)).resolve(strict=True)
                graph.add_file(source, graph.binaries / binary.name)
                roots.append(source)
            graph.relocate(roots, [])
            for source, dest in graph.nodes.items():
                if source in roots:
                    # The flat preview puts Frameworks beside each worker.
                    info = graph.inspect(dest)
                    edits = []
                    for name in info["dependencies"]:
                        if name.startswith("@loader_path/../Frameworks/"):
                            edits.extend(["-change", name, name.replace("/../", "/", 1)])
                        elif system_library(name):
                            host.add(name)
                    run("/usr/bin/install_name_tool", *edits, "-rpath", "@loader_path/../Frameworks",
                        "@loader_path/Frameworks", str(dest))
                # arm64 requires a valid code signature after load-command edits.
                run("/usr/bin/codesign", "--force", "--sign", "-", str(dest))
                run("/usr/bin/codesign", "--verify", "--strict", str(dest))
                if source in roots:
                    dest.replace(output / dest.name)
            graph.frameworks.rename(output / "Frameworks")
    media["host_libraries"] = sorted(host)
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
            actual = digest(path)
            if path in expected and expected.pop(path) != actual:
                raise ValueError(f"Runtime file digest mismatch for {path.name}")
            manifest["files"].append({"path": path.relative_to(output).as_posix(), "sha256": actual, "size": path.stat().st_size})
    if expected:
        raise ValueError("A staged runtime file disappeared")
    (output / "runtime-manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    if args.ubuntu_26_runtime:
        # CC-12.02–03. A single relative launcher selects a whole compatible
        # tree. Never combine a worker from one ABI with the other ABI's libs.
        peer = args.ubuntu_26_runtime.resolve(strict=True)
        if system != "linux" or ubuntu != "22.04" or peer.is_relative_to(output):
            raise ValueError("Combine native Ubuntu runtimes from the 22.04 build")
        raw = (peer / "runtime-manifest.json").read_bytes()
        candidate = json.loads(raw)
        if (candidate.get("target") != target or candidate.get("schema") != 1
                or candidate.get("source_sha") != args.source_sha or candidate.get("version") != args.version
                or candidate["media"].get("ubuntu") != "26.04"
                or candidate["media"].get("glibc_ceiling") != "2.43"):
            raise ValueError("Ubuntu 26.04 runtime belongs to a different candidate")
        old = output / "ubuntu-22.04"
        old.mkdir()
        for child in list(output.iterdir()):
            if child != old:
                child.rename(old / child.name)
        new = output / "ubuntu-26.04"
        new.mkdir()
        known = {entry["path"]: entry["sha256"] for entry in manifest["files"]}
        remaining = {name for name in known if "/" not in name or name.endswith(".sha256")}
        for entry in candidate["files"]:
            rel = entry["path"]
            src = peer / rel
            if (rel.startswith("runtimes/") and not (
                    rel.startswith(f"runtimes/{family}/{engine}/") or
                    rel == f"runtimes/{family}/{engine}.sha256")):
                raise ValueError(f"Unexpected runtime in Ubuntu 26.04 payload: {rel}")
            if (not rel or Path(rel).is_absolute() or ".." in Path(rel).parts
                    or src.resolve(strict=True) != src or not src.is_file()
                    or src.stat().st_size != entry["size"] or digest(src) != entry["sha256"]):
                raise ValueError(f"Invalid second runtime file: {rel}")
            remaining.discard(rel)
            dest = new / rel
            dest.parent.mkdir(parents=True, exist_ok=True)
            if (known.get(rel) == entry["sha256"]
                    and (old / rel).stat().st_mode == src.stat().st_mode):
                os.link(old / rel, dest)
            else:
                with src.open("rb") as stream, dest.open("xb") as out:
                    shutil.copyfileobj(stream, out, 1024 * 1024)
                dest.chmod(0o755 if src.stat().st_mode & 0o111 else 0o644)
                if digest(dest) != entry["sha256"]:
                    raise ValueError(f"File changed during runtime assembly: {rel}")
        if remaining:
            raise ValueError(f"Missing second runtime components: {sorted(remaining)}")
        (new / "runtime-manifest.json").write_bytes(raw)
        launcher = output / "creator-desktop"
        launcher.write_text(f"""#!/bin/sh
set -eu
root=$(/usr/bin/dirname "$(/usr/bin/readlink -f -- "$0")")
ID= VERSION_ID=
. /etc/os-release
abi=$(/usr/bin/getconf GNU_LIBC_VERSION)
minor=${{abi#glibc 2.}}
case "$minor" in ''|*[!0-9]*) echo 'Unsupported glibc version' >&2; exit 1;; esac
if [ "$ID" != ubuntu ] || [ "$minor" -lt 35 ]; then
    echo 'Ubuntu 22.04 or newer is required.' >&2
    exit 1
fi
if [ "${{VERSION_ID%%.*}}" -ge 26 ] && [ "$minor" -ge 43 ]; then
    dir="$root/ubuntu-26.04"
    expected={digest(new / "runtime-manifest.json")}
    desktop={digest(new / "creator-desktop")}
else
    dir="$root/ubuntu-22.04"
    expected={digest(old / "runtime-manifest.json")}
    desktop={digest(old / "creator-desktop")}
fi
(cd "$dir" && printf '%s  %s\\n' "$expected" runtime-manifest.json "$desktop" creator-desktop | /usr/bin/sha256sum --check --status) || {{
    echo 'The selected desktop runtime is incomplete or damaged.' >&2
    exit 1
}}
exec "$dir/creator-desktop" "$@"
""")
        launcher.chmod(0o755)
    print(f"Staged {len(manifest['files'])} files for {target} at {args.source_sha}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binaries", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--cache", type=Path, default=ROOT / ".ci-cache/media")
    parser.add_argument("--version", required=True)
    parser.add_argument("--source-sha", required=True)
    parser.add_argument("--target", required=True)
    parser.add_argument("--cuda-runtime", type=Path, help="Reviewed native cuBLAS pair and LICENSE")
    parser.add_argument("--ubuntu-26-runtime", type=Path, help="Add the matching native 26.04 tree to an Ubuntu 22.04 delivery")
    stage(parser.parse_args())
