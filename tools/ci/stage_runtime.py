#!/usr/bin/env python3
"""CC-09/10/11: prepare a relocatable native desktop tree and its provenance."""
import argparse
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import platform
import plistlib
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
    try:
        return subprocess.check_output(args, cwd=cwd, text=True, stderr=subprocess.STDOUT)
    except subprocess.CalledProcessError as error:
        print(error.output, flush=True)
        raise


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
                raise RuntimeError(f"Download SHA-256 differs from lock for {destination.name}")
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
    if not re.fullmatch(r"\d+\.\d+\.\d+(?:\.\d+)?", args.version) or not re.fullmatch(r"[0-9a-f]{40}", args.source_sha):
        raise ValueError("Expected numeric major.minor.patch[.build] and full source commit")
    systems = {"Linux": ("linux", "x86_64-unknown-linux-gnu", "x86_64"),
               "Windows": ("windows", "x86_64-pc-windows-msvc", "amd64"),
               "Darwin": ("macos", "aarch64-apple-darwin", "arm64")}
    system, target, machine = systems[platform.system()]
    if args.apple_preview and system != "macos":
        raise ValueError("The Apple preview requires a native Mac runner")
    if args.target != target or platform.machine().lower() != machine:
        raise RuntimeError("The installer must be built on its declared native architecture")
    if system == "macos":
        translated = subprocess.run(["sysctl", "-in", "sysctl.proc_translated"], text=True,
                                    stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=False)
        if translated.stdout.strip() == "1":
            raise RuntimeError("Rosetta cannot build the native Mac installer")
        if translated.returncode and "unknown oid" not in translated.stderr.lower():
            raise RuntimeError("Cannot establish native Apple execution")
    final = args.output.absolute()
    if final.exists() or final.is_symlink():
        raise FileExistsError(f"Choose a fresh runtime location: {final}")
    final.parent.mkdir(parents=True, exist_ok=True)
    # A failed download, native dependency check or interrupted build must
    # never expose a half-written preview. Rename on the same volume.
    scratch_tree = tempfile.TemporaryDirectory(prefix=".ccpro-", dir=final.parent)
    output = Path(scratch_tree.name).resolve() / "preview"
    output.mkdir()
    notices = output / "notices"
    resources = output / "resources"
    notices.mkdir()
    resources.mkdir()
    suffix = ".exe" if system == "windows" else ""
    lock = json.loads((ROOT / "tools/ci/media-lock.json").read_text())
    # CC-11.06. A CPU payload has no mandatory MLX dependency.
    mlx = args.binaries / "creator-mlx"
    for name in WORKERS + (("creator-mlx",) if machine == "arm64" and mlx.exists() else ()):
        source = args.binaries / (name + suffix)
        if not source.is_file() or source.is_symlink():
            raise RuntimeError(f"Missing regular native binary: {source.name}")
        shutil.copy2(source, output / source.name)
    # CC-11.02–03 / CC-148. Keep GL and Community in separate, independently pinned interpreters.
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
        # macOS can expose TMPDIR under /var while resolved links use
        # /private/var. Compare targets and their root in the same namespace.
        work = Path(generated.name).resolve(strict=True)
        subprocess.run(["uv", "--no-config", "python", "install", "3.13.14", "--no-bin",
                        "--install-dir", str(work / "python")], check=True)
        roots = [p for p in (work / "python").glob("cpython-3.13.14-*")
                 if p.is_dir() and not p.is_symlink()]
        if len(roots) != 1:
            raise RuntimeError("Missing native CPython 3.13.14 distribution")
        base = roots[0].resolve(strict=True)
        # copytree materializes file aliases in each pack. Validate them
        # before copying either interpreter, including the final link target.
        for path in base.rglob("*"):
            if path.is_symlink():
                target_file = path.resolve(strict=True)
                if not target_file.is_relative_to(base) or not target_file.is_file():
                    raise ValueError(f"Unsafe CPython distribution link: {path.relative_to(base)} -> {target_file}")
        packs = work / family
        packs.mkdir()
    tex_manifest = ROOT / "tools/ci/texlive-lock.json"
    tex_lock = json.loads(tex_manifest.read_text())
    shutil.copy2(tex_manifest, notices)
    engines = ("manimgl-1.7.2", "manim-0.22.1")
    for engine in engines:
        community = engine == "manim-0.22.1"
        folder = packs / engine
        pin = packs / (engine + ".sha256")
        sums = folder / "SHA256SUMS"
        lock_path = ROOT / "tools/ci" / f"{engine}.requirements.txt"
        # CC-11. Select wheels for the minimum supported OS, not the runner.
        # uv uses MACOSX_DEPLOYMENT_TARGET with an explicit Darwin platform.
        wheel_platform = ["--python-platform", "aarch64-apple-darwin"] if system == "macos" else []
        build_env = dict(os.environ, MACOSX_DEPLOYMENT_TARGET="14.0") if system == "macos" else None
        if build_packs:
            shutil.copytree(base, folder, ignore=shutil.ignore_patterns("__pycache__", "*.pyc"))
            python = folder / ("python.exe" if system == "windows" else "bin/python3.13")
            packages = folder / ("Lib/site-packages" if system == "windows" else "lib/python3.13/site-packages")
            if system == "macos" and community and args.native_media:
                # Keep the Cairo extension independent of the runner's Homebrew
                # dylibs. vcpkg expands private dependencies for static triplets.
                prefix = args.native_media.resolve(strict=True)
                if not (prefix / "lib/libcairo.a").is_file() or not (prefix / "lib/pkgconfig/cairo.pc").is_file():
                    raise ValueError(f"Missing static Cairo for the Community runtime in {prefix}")
                search = os.pathsep.join(str(prefix / d) for d in ("lib/pkgconfig", "share/pkgconfig"))
                build_env = dict(os.environ, PKG_CONFIG_PATH=search, PKG_CONFIG_LIBDIR=search,
                                 MACOSX_DEPLOYMENT_TARGET="14.0", UV_NO_CACHE="1")
            subprocess.run(["uv", "--no-config", "pip", "install", "--python", str(python),
                            "--target", str(packages), "--require-hashes", "--no-deps", "--link-mode", "copy",
                            "-r", str(lock_path), *wheel_platform], cwd=work, env=build_env, check=True)
            subprocess.run(["uv", "--no-config", "pip", "check", "--python", str(python)], cwd=work, check=True)
            if system == "windows":
                # The isolated interpreter has its own DLL search root. Supply
                # its x64 CRT before pinning, independently of the editor CRT.
                redist = os.environ.get("VCToolsRedistDir")
                # Keep the CRT family together, including the concurrency and
                # atomic-wait companions used by native Python extensions.
                roots = list((Path(redist) / "x64").glob("Microsoft.VC*.CRT")) if redist else []
                if len(roots) != 1 or roots[0].is_symlink():
                    raise ValueError("Missing or ambiguous x64 Visual C++ redistributable")
                for source in roots[0].glob("*.dll"):
                    if source.is_symlink() or not source.is_file():
                        raise ValueError("Invalid x64 Visual C++ redistributable")
                    shutil.copy2(source, folder / source.name)
                for dll in ("msvcp140.dll", "vcruntime140.dll", "vcruntime140_1.dll"):
                    if not (roots[0] / dll).is_file():
                        raise ValueError(f"Missing x64 Visual C++ redistributable {dll}")
                if not community:
                    # CC-152. Keep Mesa outside the normal DLL search path. The
                    # AppContainer adapter selects it only in a private CPU job.
                    gl = lock["windows"]["software_gl"]
                    args.cache.mkdir(parents=True, exist_ok=True)
                    archive = args.cache / Path(gl["url"]).name
                    fetch(gl["url"], archive, gl["sha256"])
                    software = folder / "software-gl"
                    software.mkdir()
                    for dll in ("opengl32.dll", "libgallium_wgl.dll"):
                        with (software / dll).open("xb") as stream:
                            subprocess.run(["7z", "e", "-so", archive, "x64/" + dll],
                                           stdout=stream, timeout=120, check=True)
            elif system == "macos":
                # Pillow and SciPy wheels can retain the build host's search
                # directories even when their actual imports are loader-relative.
                # Strip those paths only on newly built packs, before pinning.
                from package_macos import macho
                signer = os.environ.get("CCPRO_MACOS_SIGN_IDENTITY", "-")
                if signer != "-" and not signer.startswith("Developer ID Application:"):
                    raise ValueError("Expected a Developer ID Application signing identity")
                for binary in folder.rglob("*"):
                    if macho(binary):
                        loads = run("/usr/bin/otool", "-arch", machine, "-l", binary)
                        edits = []
                        for path in set(re.findall(r"(?m)^\s*path (/.*) \(offset \d+\)$", loads)):
                            edits.extend(["-delete_rpath", path])
                        if edits:
                            run("/usr/bin/install_name_tool", *edits, binary)
                        # Notarization covers embedded interpreter code as well as
                        # the editor. Sign before writing the immutable pack pin.
                        if signer != "-":
                            run("/usr/bin/codesign", "--force", "--timestamp", "--options",
                                "runtime", "--sign", signer, binary)
                        elif edits:
                            run("/usr/bin/codesign", "--force", "--sign", "-", binary)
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
                    or re.search(r"(?i)/site-packages/manim(?:lib/|gl-[^/]+\.dist-info/)" if community
                                 else r"(?i)/site-packages/manim(?:/|-[^/]+\.dist-info/)", name)
                    or PurePosixPath(name).is_absolute() or ".." in PurePosixPath(name).parts
                    or PurePosixPath(name).as_posix() != name):
                raise ValueError(f"Invalid runtime catalog entry in {engine}")
            files[name] = sha
        interpreter = "python.exe" if system == "windows" else "bin/python3.13"
        required = ("manim/__init__.py" if community else "manimlib/__init__.py", f"{engine}.dist-info/METADATA",
                    "numpy/__init__.py", "manimpango/__init__.py")
        has_tex = any(name.startswith("tex/") for name in files)
        if has_tex and not {"tex/bin/latex" + suffix, "tex/bin/dvisvgm" + suffix,
                            "tex/texmf-dist/web2c/latex.fmt", "tex/texmf-dist/web2c/texmf.cnf"} <= files.keys():
            raise ValueError(f"Incomplete TeX distribution in {engine}")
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
            if name == interpreter or name.startswith("tex/bin/") or re.search(r"(?i)\.(?:pyd|dll|dylib|so(?:\.\d+)*)$", name):
                if digest(dest) != expected[dest]:
                    raise ValueError(f"Invalid pinned native file: {name}")
                native.append(dest)
        if files:
            raise ValueError(f"Incomplete runtime pack for {engine}")
        # Extend only the staged copy of an intact, pre-TeX pack. Preserve
        # all original digests and never bless modified interpreter files.
        if not has_tex:
            # CC-152/153. Install only the TeX Live files used by the built-in
            # latex -> DVI -> SVG templates. No system TeX, tlmgr or shell escape.
            tex = destination / "tex"
            dist = tex / "texmf-dist"
            tools = tex / "bin"
            tools.mkdir(parents=True)
            arch = {"linux": "x86_64-linux", "macos": "universal-darwin", "windows": "windows"}[system]
            binaries = ({"latex.exe", "pdftex.dll", "kpathsealibw64.dll", "msvcr100.dll", "dvisvgm.exe"}
                        if system == "windows" else {"pdftex", "dvisvgm"})
            args.cache.mkdir(parents=True, exist_ok=True)
            for package, entry in tex_lock["packages"].items():
                if "." in package and not package.endswith("." + arch):
                    continue
                if community and package in {"cm-super", "ec", "tipa", "calligra", "wasy", "wasysym",
                                              "physics", "rsfs", "doublestroke", "microtype"}:
                    continue
                archive = args.cache / (package + ".tar.xz")
                fetch(tex_lock["archive"] + archive.name, archive, entry["sha256"])
                with tarfile.open(archive, "r:xz") as source:
                    for member in source:
                        if not member.isfile():
                            continue
                        path = PurePosixPath(member.name.removeprefix("texmf-dist/"))
                        if path.is_absolute() or ".." in path.parts or "\\" in member.name or ":" in member.name:
                            raise ValueError(f"Unsafe TeX path: {member.name}")
                        executable = path.parent == PurePosixPath("bin", arch) and path.name in binaries
                        if executable:
                            dest = tools / ("latex" if path.name == "pdftex" else path.name)
                        elif path.parts[0] in ("web2c", "tex", "fonts") and not path.as_posix().startswith(
                                ("fonts/afm/", "fonts/source/", "fonts/opentype/", "fonts/truetype/",
                                 "tex/context/", "tex/luatex/")):
                            dest = dist / path
                        else:
                            continue
                        dest.parent.mkdir(parents=True, exist_ok=True)
                        with source.extractfile(member) as src, dest.open("xb") as dst:
                            shutil.copyfileobj(src, dst)
                        if executable:
                            if system == "macos":
                                if "x86_64" in run("/usr/bin/lipo", "-archs", dest).split():
                                    run("/usr/bin/lipo", dest, "-thin", "arm64", "-output", dest)
                                signer = os.environ.get("CCPRO_MACOS_SIGN_IDENTITY", "-")
                                if signer != "-" and not signer.startswith("Developer ID Application:"):
                                    raise ValueError("Expected a Developer ID Application signing identity")
                                options = [] if signer == "-" else ["--timestamp", "--options", "runtime"]
                                run("/usr/bin/codesign", "--force", *options, "--sign", signer, dest)
                            native.append(dest)
                            dest.chmod(0o755)
            maps = dist / "fonts/map/dvips"
            combined = b"\n".join(p.read_bytes() for p in sorted(maps.rglob("*.map"))
                                  if not p.name.startswith(("cmtext-bsr-interpolated", "lm-rep-")))
            # The default pifont package uses Adobe metric names. Use the
            # shipped URW outlines rather than a system PostScript font.
            combined = re.sub(rb"(?m)^psyr +Symbol *$", b"psyr StandardSymL <usyr.pfb", combined)
            combined = re.sub(rb"(?m)^pzdr +ZapfDingbats *$", b"pzdr Dingbats <uzdr.pfb", combined)
            for name in ("psfonts.map", "pdftex.map"):
                (maps / name).write_bytes(combined)
            # The stock pattern list refers to optional languages absent from
            # this subset. Both built-in templates use English hyphenation.
            (dist / "tex/generic/config/language.dat").write_text(
                "english hyphen.tex\n=usenglish\n=USenglish\n=american\nnohyphenation zerohyph.tex\n",
                encoding="ascii")
            # SELFAUTODIR follows the executable after installation or relocation.
            config = dist / "web2c/texmf.cnf"
            config.write_bytes(b"TEXMFROOT = $SELFAUTODIR\nTEXMF = $TEXMFROOT/texmf-dist\n"
                               b"TEXMFDBS = $TEXMF\nTEXFORMATS = $TEXMF/web2c\nshell_escape = f\n"
                               b"MKTEXPK = 0\nMKTEXTFM = 0\nMKTEXFMT = 0\n" + config.read_bytes())
            with (dist / "ls-R").open("x", encoding="utf-8", newline="\n") as listing:
                listing.write("% ls-R -- filename database for kpathsea; do not change this line.\n")
                for directory, dirs, names in os.walk(dist):
                    dirs.sort()
                    relative = Path(directory).relative_to(dist).as_posix()
                    listing.write("\n" + ("." if relative == "." else "./" + relative) + ":\n")
                    for item in sorted(dirs + names):
                        listing.write(item + "\n")
                    if relative == "web2c":
                        listing.write("latex.fmt\n")
            with tempfile.TemporaryDirectory(prefix="creator-format-") as tmp:
                env = {"TEXMFCNF": config.parent.as_posix(), "HOME": tmp, "PATH": str(tools)}
                if system == "windows":
                    env.update(SystemRoot=os.environ["SystemRoot"], TEMP=tmp, TMP=tmp, USERPROFILE=tmp)
                subprocess.run([tools / ("latex" + suffix), "-ini", "-interaction=nonstopmode",
                                "-halt-on-error", "-no-shell-escape", "-jobname=latex", "-progname=latex",
                                "-etex", "latex.ini"], cwd=tmp, env=env, stdin=subprocess.DEVNULL,
                               timeout=90, check=True)
                shutil.move(Path(tmp) / "latex.fmt", config.parent / "latex.fmt")
            listing = destination / "SHA256SUMS"
            if digest(listing) != approved:
                raise ValueError(f"Runtime catalog changed during staging: {engine}")
            with listing.open("a", encoding="utf-8", newline="\n") as entries:
                if not catalog.endswith(b"\n"):
                    entries.write("\n")
                for path in sorted(tex.rglob("*")):
                    if path.is_file():
                        expected[path] = digest(path)
                        entries.write(f"{expected[path]}  {path.relative_to(destination).as_posix()}\n")
            expected[listing] = digest(listing)
            pin_bytes = (expected[listing] + "\n").encode("ascii")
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
    media = {"lock": lock}
    if system == "windows":
        if any(not (output / "runtimes" / family / engines[0] / "software-gl" / dll).is_file()
               for dll in ("opengl32.dll", "libgallium_wgl.dll")):
            raise ValueError("Missing pinned Windows software OpenGL runtime")
        gl = lock["windows"]["software_gl"]
        args.cache.mkdir(parents=True, exist_ok=True)
        source = args.cache / Path(gl["source"]).name
        fetch(gl["source"], source, gl["source_sha256"])
        with tarfile.open(source, "r|xz") as archive:
            for member in archive:
                path = PurePosixPath(member.name)
                if member.isfile() and (path.parts[1:2] == ("licenses",)
                                        or path.parts[1:] == ("docs", "license.rst")):
                    with archive.extractfile(member) as src, (notices / ("Mesa-" + path.name)).open("xb") as dst:
                        shutil.copyfileobj(src, dst)
    if system == "linux":
        # Device discovery uses the user's PipeWire session. Ship its client
        # utility so a minimal desktop does not need the pipewire-bin tools.
        shutil.copy2("/usr/bin/pw-dump", output / "pw-dump")
        shutil.copy2("/usr/share/doc/pipewire-bin/copyright", notices / "pipewire-bin")
        native.append(output / "pw-dump")
    if args.native_media:
        prefix = args.native_media.resolve(strict=True)
        media["native_media"] = {"triplet": prefix.name, "vcpkg": run(
            "git", "rev-parse", "HEAD", cwd=prefix.parent.parent).strip()}
        image_tool = prefix / "tools/openimageio" / ("oiiotool" + suffix)
        if not image_tool.is_file() or image_tool.is_symlink():
            raise ValueError("Missing native OpenImageIO tool")
        shutil.copy2(image_tool, output / image_tool.name)
        native.append(output / image_tool.name)
        for path in (prefix / "share").glob("*/copyright"):
            dest = notices / "vcpkg" / path.parent.name
            dest.mkdir(parents=True)
            shutil.copy2(path, dest / "copyright")
        if not (notices / "vcpkg/openimageio/copyright").is_file():
            raise ValueError("Missing image reader notices")
    if system == "macos" and args.native_media:
        for name in ("ffmpeg", "ffprobe"):
            binary = prefix / "tools/ffmpeg" / name
            if binary.is_symlink() or not binary.is_file():
                raise ValueError(f"Missing Apple Silicon media tool {name}")
            shutil.copy2(binary, output / name)
        if not (notices / "vcpkg/ffmpeg/copyright").is_file():
            raise ValueError("Missing FFmpeg build notices")
        origins = {}
    elif system == "macos":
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
    # running the first media command. Universal Mach-O must contain the native slice.
    native.extend(output / (name + suffix) for name in (*WORKERS, "ffmpeg", "ffprobe"))
    # CC-11.06 / CC-132. Only the matching redistributable pair may enter
    # this directory. The OS supplies the driver. No need for a CUDA SDK.
    cuda = args.cuda_runtime
    if args.bundled_cuda:
        # Keep CUDA outside the ManimGL pack. Extract only the redistributable
        # BLAS pair and its notice from the hash-locked NVIDIA distribution.
        if system not in ("linux", "windows"):
            raise ValueError("CUDA preview libraries require Windows or Linux x64")
        platform_tag, prefix, sha = {
            "linux": ("manylinux_2_27_x86_64", "77/3c/aa88abe01f3be3d1f8f787d1d33dc83e76fec05945f9a28fbb41cfb99cd5",
                      "453611eb21a7c1f2c2156ed9f3a45b691deda0440ec550860290dc901af5b4c2"),
            "windows": ("win_amd64", "45/a1/a17fade6567c57452cfc8f967a40d1035bb9301db52f27808167fbb2be2f",
                        "1e5fee10662e6e52bd71dec533fbbd4971bb70a5f24f3bc3793e5c2e9dc640bf"),
        }[system]
        filename = f"nvidia_cublas_cu12-12.9.1.4-py3-none-{platform_tag}.whl"
        wheel = args.cache / filename
        fetch(f"https://files.pythonhosted.org/packages/{prefix}/{filename}", wheel, sha)
        cuda = output.parent / "blas"
        cuda.mkdir()
        with zipfile.ZipFile(wheel) as archive:
            required = (("libcublas.so.12", "libcublasLt.so.12") if system == "linux"
                        else ("cublas64_12.dll", "cublasLt64_12.dll"))
            for name in (*required, "LICENSE"):
                member = "License.txt" if name == "LICENSE" else name
                entries = [f for f in archive.infolist() if PurePosixPath(f.filename).name == member]
                if len(entries) != 1 or not 0 < entries[0].file_size <= (1 << 30):
                    raise ValueError(f"Invalid CUDA runtime member {name}")
                with archive.open(entries[0]) as src, (cuda / name).open("xb") as dst:
                    shutil.copyfileobj(src, dst, 1 << 20)
        media["cuda_source"] = {"file": filename, "sha256": sha}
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
    if args.apple_preview or (system == "windows" and args.native_media):
        # Build only the host runtime for the selected architecture. The
        # analysis worker still requires a trusted signature and has Rayon
        # available when a preview is unsigned or OpenMP cannot load.
        args.cache.mkdir(parents=True, exist_ok=True)
        for component, sha in (
            ("cmake", "3319203cfd1172bbac50f06fa68e318af84dcb5d65353310c0586354069d6634"),
            ("openmp", "b21c04ee9cbe56e200c5d83823765a443ee6389bbc3f64154c96e94016e6cee9"),
        ):
            stem = component + "-20.1.8.src"
            archive = args.cache / (stem + ".tar.xz")
            fetch("https://github.com/llvm/llvm-project/releases/download/llvmorg-20.1.8/"
                  + archive.name, archive, sha)
            with tarfile.open(archive) as sources:
                sources.extractall(output.parent, filter="data")
            (output.parent / stem).rename(output.parent / component)
        omp = output.parent / "openmp"
        build = output.parent / "omp-build"
        if system == "windows":
            options = ["-A", "x64", "-DOPENMP_MSVC_NAME_SCHEME=OFF", "-DLIBOMP_LIB_NAME=libomp"]
            library = output / "libomp.dll"
            native.append(library)
        else:
            options = [f"-DCMAKE_OSX_ARCHITECTURES={machine}", "-DCMAKE_OSX_DEPLOYMENT_TARGET=14.0",
                       "-DCMAKE_SHARED_LINKER_FLAGS=-Wl,-headerpad_max_install_names"]
            library = output.parent / "libomp.dylib"
        run("cmake", "-S", omp, "-B", build, "-DCMAKE_BUILD_TYPE=Release", *options,
            "-DOPENMP_ENABLE_LIBOMPTARGET=OFF", "-DOPENMP_ENABLE_OMPT_TOOLS=OFF",
            "-DLIBOMP_ENABLE_SHARED=ON")
        run("cmake", "--build", build, "--config", "Release", "--target", "omp", "--parallel", "2")
        (compiled,) = build.rglob(library.name)
        shutil.copy2(compiled, library)
        shutil.copy2(omp / "LICENSE.TXT", notices / "LLVM-OpenMP-LICENSE")
        media["llvm_openmp"] = "20.1.8"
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
                run("/usr/bin/lipo", str(binary), "-verify_arch", machine)
                # Package.inspect below checks modern and legacy deployment targets.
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
        if args.jammy_sandbox:
            sandbox = args.jammy_sandbox / "build/bwrap"
            if ubuntu != "22.04" or not sandbox.is_file() or sandbox.is_symlink():
                raise ValueError("Expected a native Ubuntu 22.04 Bubblewrap build")
            local = output / "bwrap"
            shutil.copyfile(sandbox, local)
            local.chmod(0o755)
            for name in ("LICENSE", "COPYING", "COPYING.LIB"):
                shutil.copyfile(args.jammy_sandbox / name, notices / ("bubblewrap-" + name))
            native.append(local)
            media["bubblewrap"] = run(local, "--version").strip()
            if media["bubblewrap"] != "bubblewrap 0.13.1" or "--disable-userns" not in run(local, "--help"):
                raise ValueError("The Jammy sandbox lacks required user namespace restrictions")
        elif ubuntu == "26.04":
            local = output / "bwrap"
            shutil.copyfile("/usr/bin/bwrap", local)
            local.chmod(0o755)
            shutil.copyfile("/usr/share/doc/bubblewrap/copyright", notices / "bubblewrap")
            native.append(local)
            media["bubblewrap"] = run(local, "--version").strip()
            if "--disable-userns" not in run(local, "--help"):
                raise ValueError("The desktop sandbox lacks required user namespace restrictions")
        minor = 43 if ubuntu == "26.04" else 35
        media["ubuntu"] = ubuntu
        private = output / "lib"
        private.mkdir()
        env = {"PATH": "/usr/bin:/bin", "LC_ALL": "C"}
        # Analysis and the window backend load these after startup. Walk
        # their dependencies too, even on a headless staging machine.
        origins = {}
        directory = Path("/usr/lib/x86_64-linux-gnu")
        dynamic = ("libgomp.so.1", "libwayland-client.so.0", "libxkbcommon.so.0",
                   "libxkbcommon-x11.so.0", "libXcursor.so.1", "libXi.so.6")
        for name in dynamic:
            source = (directory / name).resolve(strict=True)
            if (source.parent != directory or not source.is_file()
                    or any(p.stat().st_uid or p.stat().st_mode & 0o022 for p in (source, *source.parents))):
                raise ValueError(f"Untrusted runtime library: {name}")
            origins[name] = source
        for binary in [*native, *origins.values()]:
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
                    # Repaired wheels preload DLLs from their own sibling
                    # .libs directory. Do not search other packages or PATH.
                    site = root / "Lib/site-packages"
                    if binary.is_relative_to(site):
                        package = binary.relative_to(site).parts[0]
                        if (site / (package + ".libs") / name).is_file():
                            continue
                elif (output / name).is_file():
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
            graph = Package(output, work / "runtime", machine, work / "loads.json", "14.0")
            roots = []
            for binary in native:
                if binary in expected:
                    # A pinned pack must already be relocatable. Do not
                    # rewrite or re-sign the publisher's pinned files.
                    pack = output.joinpath(*binary.relative_to(output).parts[:3])
                    python = pack / "bin/python3.13"
                    info = graph.inspect(binary)
                    # Only the current check is needed in this scratch log.
                    graph.commands.clear()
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
            if args.apple_preview:
                library.replace(output / "Frameworks/libomp.dylib")
    if args.native_media:
        help_text = subprocess.check_output([output / ("oiiotool" + suffix), "--help"],
            env={k: v for k, v in os.environ.items() if k in ("SystemRoot", "SYSTEMROOT", "WINDIR")} |
                {"PATH": str(output)}, text=True, timeout=30)
        match = re.search(r"(?ms)^Input formats supported:(.*?)^Output formats supported:", help_text)
        readers = {name.strip() for name in match[1].split(",")} if match else set()
        if not {"raw", "heif", "fits", "targa"} <= readers:
            raise ValueError("Native OpenImageIO lacks RAW, HEIF, FITS or Targa support")
        media["image_readers"] = sorted(readers)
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
                raise RuntimeError("Cannot determine Apple FFmpeg version")
            actual = tuple(int(part or 0) for part in full_version.groups())
            minimum = tuple(map(int, lock[system]["minimum_version"].split('.')))
            if actual < minimum:
                raise RuntimeError("Apple FFmpeg is older than the recorded minimum")
            media_versions.append(actual)
        media[name] = {"version": version, "protocols": protocols}
    if len(set(media_versions)) > 1:
        raise RuntimeError("FFmpeg and FFprobe must be the same version")
    encoders = run(str(output / ("ffmpeg" + suffix)), "-hide_banner", "-encoders")
    # Gate the actual capture, proxy, voice, animation and export routes.
    # Hardware encoders are optional. Every software route must be present.
    required_encoders = ("libx264", "libx265", "libvpx-vp9", "aac", "libopus", "libvorbis",
                         "pcm_s16le", "pcm_s24le", "pcm_f32le", "alac", "qtrle", "mjpeg", "rawvideo")
    for encoder in required_encoders:
        if not re.search(r"\s" + re.escape(encoder) + r"\s", encoders):
            raise RuntimeError(f"Media runtime lacks the existing export encoder {encoder}")
    filters = run(str(output / ("ffmpeg" + suffix)), "-hide_banner", "-filters")
    required = ("color", "anullsrc", "afftdn", "agate", "alimiter", "highpass", "lowpass", "equalizer",
                "aresample", "apad", "atrim", "asetpts", "arnndn", "amix", "asplit",
                "sidechaincompress", "join", "freezedetect", "silencedetect", "metadata", "ametadata",
                "volume", "pan", "atempo", "fps", "colorspace", "scale", "format", "pad",
                "setpts", "settb", "trim", "tpad", "select", "overlay", "setparams", "showinfo",
                # CC-82/92/95-99/101-102/213. Check the shared timeline graph, including
                # the software route when no hardware encoder can be opened.
                "concat", "aformat", "aeval", "anull", "asoftclip", "setsar", "zoompan", "crop", "rotate",
                "geq", "loop", "gblur", "lutyuv", "lut", "blend", "split", "fade", "xfade",
                "extractplanes", "alphamerge", "maskedmerge")
    for name in required:
        if not re.search(r"(?m)^[ \t]*[A-Z.]{2,4}[ \t]+" + re.escape(name) + r"[ \t]", filters):
            raise RuntimeError(f"Bundled media runtime lacks the required filter {name}")
    media["verified_filters"] = list(required)
    media["optional_filters"] = [name for name in ("hwupload_cuda", "scale_cuda", "hwupload")
                                 if re.search(r"(?m)^[ \t]*[A-Z.]{2,4}[ \t]+" + name + r"[ \t]", filters)]
    media["verified_encoders"] = list(required_encoders)
    captures = {"windows": ("gdigrab", "dshow"), "macos": ("avfoundation",), "linux": ()}
    for option, required in (
        ("decoders", ("h264", "hevc", "vp8", "vp9", "qtrle", "prores", "rawvideo", "aac", "opus",
                      "png", "webp", "gif", "apng", "tiff", "bmp",
                      "vorbis", "mjpeg", "rawvideo", "pcm_s16le", "pcm_s24le", "alac", "mpeg1video", "mpeg2video",
                      "mpeg4", "theora", "dnxhd", "dvvideo", "ffv1", "huffyuv", "cfhd", "cinepak",
                      "vc1", "wmv1", "wmv2", "wmv3", "msmpeg4", "msvideo1", "flv", "rv40",
                      "h263", "jpeg2000", "v210", "ac3", "eac3", "mp2", "wmav1", "wmav2")),
        ("demuxers", ("ffmetadata","lavfi", "mov", "matroska", "avi", "mpeg", "mpegts", "asf", "wtv", "mxf", "gxf",
                      "flv", "ogg", "dv", "nut", "rm", "ivf", "yuv4mpegpipe", "m4v", "mpegvideo",
                      "gif", "apng", "png_pipe", "jpeg_pipe", "webp_pipe", "tiff_pipe", "bmp_pipe",
                      "mjpeg", "h264", "hevc", "av1", "dnxhd", "wav", "concat", "f32le", "rawvideo")
                     + captures[system]),
        ("muxers", ("null", "mp4", "mov", "webm", "wav", "f32le", "rawvideo")),
    ):
        available = run(str(output / ("ffmpeg" + suffix)), "-hide_banner", "-" + option)
        names = {name for row in re.findall(r"(?m)^[ \t]*[A-Z.]+[ \t]+(?:d[ \t]+)?(\S+)[ \t]", available)
                 for name in row.split(",")}
        missing = sorted(set(required) - names)
        if missing:
            raise RuntimeError(f"Bundled media runtime lacks {option} for {system}: {missing}")
        media["verified_" + option] = list(required)
        media["available_" + option] = sorted(names - {"="})
    media["optional_encoders"] = [name for name in (
        "h264_nvenc", "h264_amf", "h264_vaapi", "h264_videotoolbox",
        "hevc_nvenc", "hevc_amf", "hevc_vaapi", "hevc_videotoolbox"
    ) if re.search(r"\s" + re.escape(name) + r"\s", encoders)]
    # CC-11 / CC-152. Run the existing CLI capability probe after relocation,
    # without developer Python, Homebrew, user packages or global FFmpeg.
    for engine in engines:
        destination = output / "runtimes" / family / engine
        community = engine == "manim-0.22.1"
        lock_path = ROOT / "tools/ci" / f"{engine}.requirements.txt"
        with tempfile.TemporaryDirectory(prefix="creator-probe-") as home:
            clean = {"HOME": home, "TMPDIR": home, "LANG": "C.UTF-8", "PATH": str(output),
                     "OPENBLAS_NUM_THREADS": "1", "OMP_NUM_THREADS": "1"}
            if system == "windows":
                clean.update(SystemRoot=os.environ["SystemRoot"], TEMP=home, TMP=home, USERPROFILE=home)
            elif system == "linux":
                clean["LD_LIBRARY_PATH"] = os.pathsep.join(map(str, (destination / "lib", private)))
            clean["TEXMFCNF"] = (destination / "tex/texmf-dist/web2c").as_posix()
            for tool in ("latex", "dvisvgm"):
                subprocess.run([destination / "tex/bin" / (tool + suffix), "--version"],
                               cwd=home, env=clean, check=True, timeout=30)
            cli = ["manim", "render"] if community else ["manimlib"]
            help_text = subprocess.check_output(
                [destination / interpreter, "-IB", "-m", *cli, "--help"],
                cwd=home, env=clean, text=True, timeout=90)
            flags = (("--renderer", "cairo", "--format", "mov") if community else
                     ("--write_file", "--file_name", "--video_dir", "--vcodec", "--pix_fmt"))
            if not all(flag in help_text for flag in (*flags, "--resolution", "--fps", "--transparent")):
                raise RuntimeError(f"The staged {engine} CLI lacks required render options")
            media["manim" if community else "manimgl"] = {
                "pin": digest(destination / "SHA256SUMS"), "lock_sha256": digest(lock_path)}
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
    (output / "runtime-manifest.json").write_text(json.dumps(manifest, separators=(",", ":")) + "\n")
    if args.apple_preview:
        # CC-11/143. Keep the existing runtime checks on the flat payload,
        # then bind the executable hashes to their final, signed locations.
        identity = os.environ.get("CCPRO_MACOS_SIGN_IDENTITY", "-").strip()
        if identity != "-" and not identity.startswith("Developer ID Application:"):
            raise ValueError("Expected a Developer ID Application signing identity")
        preview = output.parent / "mac-preview"
        preview.mkdir()
        bundle = Package(output, preview / "Content Creator Pro.app", machine,
                         output.parent / "preview-loads.json", "14.0")
        optional = [output / "Frameworks/libomp.dylib"]
        names = [*WORKERS, "ffmpeg", "ffprobe"]
        if args.native_media:
            names.append("oiiotool")
        # Always prepare the arm64 libraries and Metal kernels. Runtime
        # activation still requires a verified Developer ID signature.
        if (output / "creator-mlx").is_file():
            names.append("creator-mlx")
            subprocess.run(["/bin/bash", ROOT / "tools/ci/stage-mlx.sh", output],
                           cwd=ROOT, env=dict(os.environ, MACOSX_DEPLOYMENT_TARGET="14.0"), check=True)
            for name in ("libmlxc.dylib", "libmlx.dylib"):
                source = output / "Frameworks" / name
                bundle.add_file(source, bundle.frameworks / name)
                optional.append(source)
            # CC-143.03. Seal the Metal library as an application resource.
            # Frameworks is reserved for independently signed nested code.
            shutil.copy2(output / "mlx.metallib", bundle.resources)
        elif machine == "arm64":
            raise ValueError("The Apple Silicon preview requires the isolated MLX worker")
        bundle.add_file(optional[0], bundle.frameworks / optional[0].name)
        roots = [output / name for name in names]
        for source in roots:
            bundle.add_file(source, bundle.binaries / source.name)
        bundle.relocate(roots, optional)
        with (bundle.contents / "Info.plist").open("wb") as stream:
            plistlib.dump({
                "CFBundleExecutable": "creator-desktop",
                "CFBundleIdentifier": "com.nexyra.contentcreatorpro.preview",
                "CFBundleName": "Content Creator Pro",
                "CFBundlePackageType": "APPL",
                "CFBundleShortVersionString": ".".join(args.version.split(".")[:3]),
                "CFBundleVersion": os.environ.get("GITHUB_RUN_NUMBER", args.version.split(".")[-1]),
                "CCProCandidateVersion": args.version, "CCProSourceRevision": args.source_sha,
                "LSMinimumSystemVersion": "14.0",
                "CFBundleIconFile": "icon.icns",
                "NSCameraUsageDescription": "Record your camera when you select it for a recording.",
                "NSMicrophoneUsageDescription": "Record narration from your selected microphone.",
                "NSAudioCaptureUsageDescription": "Include system audio in your screen recording.",
            }, stream)
        shutil.copy2(resources / "icon.icns", bundle.resources)
        shutil.copy2(output / "LICENSE", bundle.resources)
        for folder in (notices, resources, output / "runtimes"):
            folder.rename(bundle.resources / folder.name)
        # Sign inside out. Hash workers only after their signatures are final.
        # The desktop itself is covered by the outer seal to avoid a self-hash.
        permissions = output.parent / "capture.entitlements"
        with permissions.open("wb") as stream:
            plistlib.dump({"com.apple.security.device.audio-input": True,
                           "com.apple.security.device.camera": True}, stream)
        capture = [] if identity == "-" else ["--entitlements", str(permissions)]
        signing = ["--force", "--sign", identity]
        if identity == "-":
            signing.append("--timestamp=none")
        else:
            signing.extend(["--timestamp", "--options", "runtime"])
        for binary in sorted(bundle.nodes.values()):
            if binary != bundle.binaries / "creator-desktop":
                extra = capture if binary == bundle.binaries / "creator-capture" else []
                bundle.run("/usr/bin/codesign", *signing, *extra, binary)
        for framework in sorted(bundle.frameworks.rglob("*.framework"), key=lambda p: -len(p.parts)):
            bundle.run("/usr/bin/codesign", *signing, framework)
        # CC-151. The host handles only descriptor transfer. The independent
        # XPC service gets App Sandbox alone, with no editor or network grants.
        helpers = bundle.contents / "Helpers"
        scene_host = helpers / "SceneHost.app"
        scene_id = "com.nexyra.contentcreatorpro.scene"
        service_id = scene_id + ".renderer"
        service = scene_host / "Contents/XPCServices" / (service_id + ".xpc")
        sandbox = output.parent / "renderer.entitlements"
        sandbox.write_bytes(plistlib.dumps({"com.apple.security.app-sandbox": True}))
        for unit, name, identifier in ((service, "Renderer", service_id), (scene_host, "SceneHost", scene_id)):
            binary = unit / "Contents/MacOS" / name
            binary.parent.mkdir(parents=True, exist_ok=True)
            info = dict(CFBundleIdentifier=identifier, CFBundleExecutable=name, CFBundleName=name,
                        CFBundlePackageType="XPC!" if unit == service else "APPL",
                        CFBundleVersion="1", LSMinimumSystemVersion="14.0")
            if unit == service:
                info["XPCService"] = {"ServiceType": "Application"}
            else:
                info["LSBackgroundOnly"] = True
            (unit / "Contents/Info.plist").write_bytes(plistlib.dumps(info))
            bundle.run("/usr/bin/xcrun", "clang", "-target", "arm64-apple-macos14.0", "-O2",
                       "-fobjc-arc", "-fblocks", "-framework", "Foundation", "-framework", "Security",
                       f"-DSCENE_SERVICE={int(unit == service)}",
                       WORKSPACE / "workers/creator-animation/src/scene_macos.m", "-o", binary)
            bundle.inspect(binary)
            extra = ["--entitlements", str(sandbox)] if unit == service else []
            bundle.run("/usr/bin/codesign", *signing, *extra, unit)
        bundle.run("/usr/bin/codesign", "--verify", "--deep", "--strict", scene_host)
        manifest["files"] = []
        for base in (bundle.binaries, bundle.resources, bundle.frameworks, helpers):
            for path in sorted(base.rglob("*")):
                if not path.is_file() or path == bundle.binaries / "creator-desktop":
                    continue
                relative = path.relative_to(bundle.contents if base in (bundle.frameworks, helpers) else base)
                manifest["files"].append({"path": relative.as_posix(), "sha256": digest(path),
                                          "size": path.stat().st_size})
        (bundle.resources / "runtime-manifest.json").write_text(json.dumps(manifest, separators=(",", ":")) + "\n")
        bundle.run("/usr/bin/codesign", *signing, *capture, bundle.app)
        bundle.run("/usr/bin/codesign", "--verify", "--strict", "--deep", bundle.app)
        launcher = preview / "creator-desktop"
        launcher.write_text("""#!/bin/sh
set -eu
root=$(CDPATH= cd -P "${0%/*}" && pwd)
exec "$root/Content Creator Pro.app/Contents/MacOS/creator-desktop" "$@"
""")
        launcher.chmod(0o755)
        output = preview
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
        remaining.update(name for name in known if name.startswith("cuda/"))
        remaining.add("bwrap")
        remaining.update("lib/" + name for name in dynamic)
        for entry in candidate["files"]:
            rel = entry["path"]
            src = peer / rel
            if (rel.startswith("runtimes/") and not any(
                    rel.startswith(f"runtimes/{family}/{engine}/") or
                    rel == f"runtimes/{family}/{engine}.sha256" for engine in engines)):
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
    output.rename(final)
    scratch_tree.cleanup()
    print(f"Staged {len(manifest['files'])} files for {target} at {args.source_sha}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binaries", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--cache", type=Path, default=ROOT / ".ci-cache/media")
    parser.add_argument("--version", required=True)
    parser.add_argument("--source-sha", required=True)
    parser.add_argument("--target", required=True)
    parser.add_argument("--native-media", type=Path, help="Native vcpkg image and media triplet")
    parser.add_argument("--apple-preview", action="store_true", help="Assemble a local macOS development app")
    parser.add_argument("--jammy-sandbox", type=Path, help="Native Bubblewrap source and build on Ubuntu 22.04")
    cuda = parser.add_mutually_exclusive_group()
    cuda.add_argument("--cuda-runtime", type=Path, help="Reviewed native cuBLAS pair and LICENSE")
    cuda.add_argument("--bundled-cuda", action="store_true", help="Stage the pinned optional NVIDIA cuBLAS libraries")
    parser.add_argument("--ubuntu-26-runtime", type=Path, help="Add the matching native 26.04 tree to an Ubuntu 22.04 delivery")
    stage(parser.parse_args())
