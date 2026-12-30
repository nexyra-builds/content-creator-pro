#!/usr/bin/env python3
"""CC-19/20/21: stage and package a native Apple silicon DMG and PKG.

CC-24 notarization uses a protected keychain profile. This entry point defaults to an explicitly ad-hoc preview.
"""

from __future__ import annotations

import argparse
from collections import deque
import hashlib
import json
import os
from pathlib import Path
import platform
import plistlib
import re
import shutil
import stat
import subprocess
import sys
import tempfile
import uuid


BUNDLE_ID = "com.nexyra.contentcreatorpro"
APP_NAME = "Content Creator Pro.app"
PROGRAMS = (
    "creator-desktop", "creator-analysis", "creator-render", "creator-animation",
    "creator-capture", "ffmpeg", "ffprobe",
)
MAGICS = {
    b"\xfe\xed\xfa\xce", b"\xce\xfa\xed\xfe", b"\xfe\xed\xfa\xcf",
    b"\xcf\xfa\xed\xfe", b"\xca\xfe\xba\xbe", b"\xbe\xba\xfe\xca",
    b"\xca\xfe\xba\xbf", b"\xbf\xba\xfe\xca",
}
LOAD_COMMANDS = {
    "LC_LOAD_DYLIB", "LC_LOAD_WEAK_DYLIB", "LC_REEXPORT_DYLIB",
    "LC_LOAD_UPWARD_DYLIB", "LC_LAZY_LOAD_DYLIB",
}


def require(condition: bool, message: str) -> None:
    if not condition:
        raise RuntimeError(message)


def digest(path: Path) -> str:
    result = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            result.update(block)
    return result.hexdigest()


def regular(path: Path) -> None:
    require(stat.S_ISREG(path.lstat().st_mode), f"Expected a real regular file: {path}")


def macho(path: Path) -> bool:
    if not path.is_file():
        return False
    with path.open("rb") as stream:
        return stream.read(4) in MAGICS


def system_library(name: str) -> bool:
    # No /Library, Homebrew, SDK, developer directory or DYLD_* exemptions.
    return name.startswith(("/usr/lib/", "/System/Library/")) and ".." not in Path(name).parts


class Package:
    def __init__(self, payload: Path, app: Path, arch: str, log: Path, minimum_os: str):
        self.payload, self.app, self.arch, self.log = payload, app, arch, log
        self.contents = app / "Contents"
        self.binaries = self.contents / "MacOS"
        self.frameworks = self.contents / "Frameworks"
        self.resources = self.contents / "Resources"
        self.nodes: dict[Path, Path] = {}
        self.inputs: dict[str, str] = {}
        self.metadata: dict[Path, dict] = {}
        self.minimum_os = tuple((list(map(int, minimum_os.split("."))) + [0, 0])[:3])
        self.bindings: dict[tuple[Path, str], Path] = {}
        self.commands: list[dict] = []
        self.env = {key: value for key, value in os.environ.items()
                    if not key.startswith(("DYLD_", "CCPRO_APPLE_"))}
        for directory in (self.binaries, self.frameworks, self.resources):
            directory.mkdir(parents=True, exist_ok=False)

    def run(self, *args: str | Path, timeout: int = 180, allow_failure: bool = False) -> bytes:
        command = [str(arg) for arg in args]
        result = subprocess.run(command, capture_output=True, env=self.env,
                                stdin=subprocess.DEVNULL, timeout=timeout, check=False)
        self.commands.append({"command": command, "returncode": result.returncode,
                              "stdout": result.stdout.decode("utf-8", "replace"),
                              "stderr": result.stderr.decode("utf-8", "replace")})
        self.log.write_text(json.dumps(self.commands, indent=2) + "\n", encoding="utf-8")
        require(allow_failure or result.returncode == 0,
                f"{Path(command[0]).name} failed ({result.returncode}): "
                + result.stderr.decode("utf-8", "replace")[-4000:])
        return result.stdout

    def inspect(self, path: Path) -> dict:
        if path in self.metadata:
            return self.metadata[path]
        require(macho(path), f"Expected Mach-O executable/library: {path}")
        arches = self.run("/usr/bin/lipo", "-archs", path).decode().split()
        require(self.arch in arches, f"Missing {self.arch} slice: {path}: {arches}")
        text = self.run("/usr/bin/otool", "-arch", self.arch, "-l", path).decode()
        info = {"dependencies": [], "rpaths": [], "id": None, "arches": arches}
        minimums = []
        for block in re.split(r"(?m)^Load command \d+\s*$", text)[1:]:
            command = re.search(r"(?m)^\s*cmd (\S+)\s*$", block)
            if not command:
                continue
            kind = command.group(1)
            if kind in LOAD_COMMANDS or kind == "LC_ID_DYLIB":
                name = re.search(r"(?m)^\s*name (.+) \(offset \d+\)\s*$", block)
                require(name is not None, f"Malformed {kind}: {path}")
                if kind == "LC_ID_DYLIB":
                    info["id"] = name.group(1)
                else:
                    info["dependencies"].append(name.group(1))
            elif kind == "LC_RPATH":
                value = re.search(r"(?m)^\s*path (.+) \(offset \d+\)\s*$", block)
                require(value is not None, f"Malformed LC_RPATH: {path}")
                info["rpaths"].append(value.group(1))
            elif kind in ("LC_BUILD_VERSION", "LC_VERSION_MIN_MACOSX"):
                if kind == "LC_BUILD_VERSION":
                    target = re.search(r"(?m)^\s*platform (\S+)\s*$", block)
                    require(target is not None and target.group(1).lower() in ("1", "macos"),
                            f"Not a macOS load command: {path}")
                key = "minos" if kind == "LC_BUILD_VERSION" else "version"
                value = re.search(rf"(?m)^\s*{key} ([0-9.]+)\s*$", block)
                require(value is not None, f"Missing deployment target: {path}")
                parts = tuple(int(part) for part in value.group(1).split("."))
                minimums.append((parts + (0, 0))[:3])
        require(minimums and max(minimums) <= self.minimum_os,
                f"{path} requires macOS {max(minimums) if minimums else 'unknown'}; "
                f"rebuild this dependency for {self.minimum_os} or earlier")
        if self.arch == "x86_64":
            require(not path.name.lower().startswith("libmlx")
                    and not any("libmlx" in name.lower() for name in info["dependencies"]),
                    f"Intel payload must not depend on MLX: {path}")
        info["minimum_os"] = list(max(minimums))
        self.metadata[path] = info
        return info

    def copy_tree(self, source: Path, destination: Path) -> None:
        # ditto preserves framework symlinks; permit only links contained in
        # this explicitly supplied tree, never links into the build host.
        require(source.is_dir() and not source.is_symlink(), f"Invalid tree: {source}")
        for path in source.rglob("*"):
            mode = path.lstat().st_mode
            require(stat.S_ISREG(mode) or stat.S_ISDIR(mode) or stat.S_ISLNK(mode),
                    f"Unsupported payload object: {path}")
            if path.is_symlink():
                require(not Path(os.readlink(path)).is_absolute()
                        and path.resolve(strict=True).is_relative_to(source.resolve()),
                        f"Escaping payload symlink: {path}")
        self.run("/usr/bin/ditto", source, destination)

    def add_file(self, source: Path, destination: Path) -> Path:
        source = source.resolve(strict=True)
        if source in self.nodes:
            return self.nodes[source]
        require(len(self.nodes) < 2048, "Excessive Mach-O dependency graph")
        info = self.inspect(source)
        require(not destination.exists(), f"Library filename collision: {destination}")
        destination.parent.mkdir(parents=True, exist_ok=True)
        if len(info["arches"]) > 1:
            self.run("/usr/bin/lipo", source, "-thin", self.arch, "-output", destination)
        else:
            shutil.copy2(source, destination)
        destination.chmod(0o755)
        self.nodes[source] = destination
        self.inputs[str(destination.relative_to(self.contents))] = digest(source)
        return destination

    def add_dependency(self, source: Path) -> Path:
        source = source.resolve(strict=True)
        if source in self.nodes:
            return self.nodes[source]
        framework = next((parent for parent in source.parents
                          if parent.suffix == ".framework"), None)
        if framework is None:
            return self.add_file(source, self.frameworks / source.name)
        destination = self.frameworks / framework.name
        require(not destination.exists(), f"Framework name collision: {framework.name}")
        self.copy_tree(framework, destination)
        for item in framework.rglob("*"):
            if item.is_symlink() or not macho(item):
                continue
            origin = item.resolve()
            target = destination / item.relative_to(framework)
            target.unlink()
            self.add_file(origin, target)
        require(source in self.nodes, f"Missing framework binary: {source}")
        return self.nodes[source]

    @staticmethod
    def expand(name: str, loader: Path, executable: Path) -> Path:
        for prefix, directory in (("@loader_path", loader.parent),
                                  ("@executable_path", executable.parent)):
            if name == prefix or name.startswith(prefix + "/"):
                return directory / name[len(prefix):].lstrip("/")
        require(name.startswith("/"), f"Unsupported relative Mach-O path: {name}")
        return Path(name)

    def resolve(self, name: str, loader: Path, executable: Path,
                rpaths: tuple[Path, ...]) -> Path:
        if name.startswith("@rpath/"):
            candidates = [base / name[len("@rpath/"):] for base in rpaths]
            # Optional runtimes are an explicit payload grant, unlike a host
            # search path. Their dlopen entry point may have no executable
            # LC_RPATH until this bundle is assembled.
            candidates.append(self.payload / "Frameworks" / name[len("@rpath/"):])
        else:
            candidates = [self.expand(name, loader, executable)]
        for candidate in candidates:
            if candidate.is_file():
                return candidate.resolve(strict=True)
        raise RuntimeError(f"Unresolved non-system dependency {name!r} from {loader}; "
                           "stage its original libraries/run paths or macho-origins.json")

    def relocate(self, executables: list[Path], optional: list[Path]) -> None:
        # Resolve original load graphs before changing any install names.
        # Walk each executable context: @executable_path and inherited rpaths
        # can differ even when two workers share the same dynamic library.
        queue = deque((source, source, ()) for source in executables)
        queue.extend((source, executables[0], ()) for source in optional)
        visited = set()
        while queue:
            source, executable, inherited = queue.popleft()
            info = self.inspect(source)
            own = tuple(self.expand(name, source, executable).resolve()
                        for name in info["rpaths"])
            rpaths = tuple(dict.fromkeys(own + inherited))
            key = (source, executable, rpaths)
            if key in visited:
                continue
            require(len(visited) < 8192, "Excessive dependency resolution contexts")
            visited.add(key)
            for name in info["dependencies"]:
                if system_library(name):
                    continue
                library = self.resolve(name, source, executable, rpaths)
                binding = (source, name)
                require(binding not in self.bindings or self.bindings[binding] == library,
                        f"Ambiguous inherited dependency {name} from {source}")
                self.bindings[binding] = library
                known = set(self.nodes)
                self.add_dependency(library)
                # A framework may contain additional Mach-O helpers. Their
                # load graphs need the same relocation as its main binary.
                queue.extend((node, executable, rpaths) for node in set(self.nodes) - known)
                queue.append((library, executable, rpaths))

        for source, target in self.nodes.items():
            info = self.inspect(source)
            # Re-sign below; install_name_tool invalidates previous signatures.
            command = ["/usr/bin/install_name_tool"]
            if info["id"]:
                command += ["-id", "@rpath/" + str(target.relative_to(self.frameworks))]
            for name in info["dependencies"]:
                if system_library(name):
                    continue
                dependency = self.nodes[self.bindings[(source, name)]]
                relative = os.path.relpath(dependency, target.parent)
                command += ["-change", name, "@loader_path/" + relative]
            for old in dict.fromkeys(info["rpaths"]):
                command += ["-delete_rpath", old]
            relative = os.path.relpath(self.frameworks, target.parent)
            command += ["-add_rpath", "@loader_path" + ("/" + relative if relative != "." else "")]
            self.run(*command, target)
        self.validate(self.app)

    def validate(self, app: Path) -> None:
        contents = app / "Contents"
        # The flat Mach-O relocation pass runs before MLX is built. Apply
        # the resource check to final app bundles, including copied apps.
        if app.suffix == ".app" and self.arch == "arm64":
            for file in ("MacOS/creator-mlx", "Frameworks/libmlxc.dylib", "Frameworks/libmlx.dylib"):
                regular(contents / file)
            shader = contents / "Resources/mlx.metallib"
            regular(shader)
            with shader.open("rb") as stream:
                require(stream.read(4) == b"MTLB", "Invalid bundled MLX Metal library")
            require(not (contents / "Frameworks/mlx.metallib").exists(),
                    "MLX Metal data must be in Contents/Resources before signing")
        for directory in (contents / "MacOS", contents / "Frameworks"):
            for path in directory.rglob("*"):
                if path.is_symlink() or not macho(path):
                    continue
                self.metadata.pop(path, None)
                info = self.inspect(path)
                for name in info["dependencies"]:
                    if system_library(name):
                        continue
                    require(name.startswith("@loader_path/"),
                            f"Non-relocated dependency in packaged code: {path}: {name}")
                    resolved = self.expand(name, path, contents / "MacOS/creator-desktop").resolve(strict=True)
                    require(resolved.is_relative_to(contents / "Frameworks") and macho(resolved),
                            f"Dependency escapes packaged Frameworks: {path}: {name}")
                for name in info["rpaths"]:
                    require(name.startswith("@loader_path"), f"Host run path remains: {path}: {name}")
                    require(self.expand(name, path, contents / "MacOS/creator-desktop")
                            .resolve(strict=True).is_relative_to(contents),
                            f"Run path escapes app: {path}: {name}")

    def sign(self, identity: str, keychain: str) -> None:
        # CC-19.05: sign individual nested code first, never codesign --deep
        # for signing. Ad-hoc preview intentionally does not enable hardened
        # runtime's same-team library validation without a Developer ID team.
        options = ["--force", "--sign", identity]
        if keychain:
            options += ["--keychain", keychain]
        if identity != "-":
            options += ["--timestamp"]
        else:
            options += ["--timestamp=none"]
        entitlements = self.app.parent / "capture.entitlements"
        with entitlements.open("wb") as stream:
            plistlib.dump({"com.apple.security.device.audio-input": True,
                          "com.apple.security.device.camera": True}, stream)
        for path in sorted(set(self.nodes.values())):
            # Harden executable entry points, without applying executable
            # entitlements to libraries. TCC permission prompts still apply.
            extra = []
            if identity != "-" and not self.inspect(path)["id"]:
                extra += ["--options", "runtime"]
                if path.parent == self.binaries and path.name in ("creator-desktop", "creator-capture"):
                    extra += ["--entitlements", str(entitlements)]
            code_id = hashlib.sha256(str(path.relative_to(self.contents)).encode()).hexdigest()[:16]
            self.run("/usr/bin/codesign", *options, *extra,
                     "--identifier", f"{BUNDLE_ID}.code.{code_id}", path)
        frameworks = sorted(self.frameworks.rglob("*.framework"),
                            key=lambda path: len(path.parts), reverse=True)
        for framework in frameworks:
            self.run("/usr/bin/codesign", *options, framework)
        app_options = [] if identity == "-" else ["--options", "runtime", "--entitlements", str(entitlements)]
        self.run("/usr/bin/codesign", *options, *app_options, self.app)
        self.run("/usr/bin/codesign", "--verify", "--deep", "--strict", "--verbose=2", self.app)

    def notarize(self, artifact: Path, label: str, profile: str, keychain: str) -> dict:
        # CC-24.01–05: passwords/Apple IDs never enter subprocess arguments,
        # command diagnostics or this script. CI provisions a protected profile.
        authentication = ["--keychain-profile", profile, "--keychain", keychain]
        raw = self.run("/usr/bin/xcrun", "notarytool", "submit", artifact,
                       *authentication, "--wait", "--output-format", "json", timeout=2400,
                       allow_failure=True)
        submitted = self.commands[-1]["returncode"] == 0
        result = json.loads(raw)
        require(isinstance(result, dict) and isinstance(result.get("id"), str),
                f"Notary service returned no {label} submission identity")
        submission = str(uuid.UUID(result["id"]))
        prefix = self.log.name.removesuffix(".commands.json")
        summary = self.log.parent / f"{prefix}.notary-{label}.json"
        details = self.log.parent / f"{prefix}.notary-{label}-log.json"
        require(not summary.exists() and not details.exists(), "Notary diagnostics already exist")
        summary.write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
        # Preserve Apple's warnings/diagnostics even for Accepted submissions.
        self.run("/usr/bin/xcrun", "notarytool", "log", submission,
                 *authentication, details, timeout=180)
        require(submitted and result.get("status") == "Accepted",
                f"Apple did not accept {label}: {result.get('status')}; see {details.name}")
        return {"id": submission, "status": "Accepted", "summary": summary.name, "log": details.name}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--payload", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--version", required=True)
    parser.add_argument("--source-sha", required=True)
    parser.add_argument("--minimum-os", default=os.environ.get("MACOSX_DEPLOYMENT_TARGET", "15.0"))
    args = parser.parse_args()
    require(re.fullmatch(r"(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)(?:\.(?:0|[1-9][0-9]*))?", args.version) is not None,
            "Version must be canonical numeric major.minor.patch[.build]")
    require(re.fullmatch(r"[0-9a-f]{40}", args.source_sha) is not None, "Expected lowercase 40-hex source SHA")
    require(re.fullmatch(r"[1-9][0-9]*\.(?:0|[1-9][0-9]*)(?:\.(?:0|[1-9][0-9]*))?", args.minimum_os) is not None,
            "Minimum OS must be numeric major.minor[.patch]")
    require(int(args.minimum_os.split(".")[0]) >= 14, "ScreenCaptureKit requires macOS 14 or later")
    require(platform.system() == "Darwin", "macOS packaging requires a native macOS runner")
    arch = platform.machine()
    require(arch == "arm64", f"Unsupported native Mac architecture: {arch}")
    translated = subprocess.run(["/usr/sbin/sysctl", "-in", "sysctl.proc_translated"],
                                capture_output=True, check=False)
    require(translated.stdout.strip() != b"1", "Rosetta packaging is not a native target build")
    label = "arm64"
    target = "aarch64-apple-darwin"
    payload = args.payload.resolve(strict=True)
    require(payload.is_dir(), "Payload must be a directory")
    output = args.output.resolve()
    require(not output.is_relative_to(payload), "Output must not be inside the input payload")
    output.mkdir(parents=True, exist_ok=True)
    names = json.loads(Path(__file__).with_name("installer_names.json").read_text())
    name = names["dmg"].format(version=args.version).removesuffix(".dmg")
    final = output / f"{name}.dmg"
    installer = output / names["pkg"].format(version=args.version)
    require(not installer.exists(), "Refusing to overwrite a previous PKG")
    report = output / f"{name}.packaging.json"
    require(not final.exists() and not report.exists(), "Refusing to overwrite an existing candidate")
    identity = os.environ.get("CCPRO_MACOS_SIGN_IDENTITY", "-").strip()
    require(identity == "-" or identity.startswith("Developer ID Application:"),
            "CCPRO_MACOS_SIGN_IDENTITY must name a Developer ID Application certificate or '-'")
    profile = os.environ.get("CCPRO_NOTARY_PROFILE", "").strip()
    keychain = os.environ.get("CCPRO_SIGNING_KEYCHAIN", "").strip()
    if keychain:
        regular(Path(keychain))
        require(Path(keychain).is_absolute(), "Signing keychain path must be absolute")
    if profile:
        require(identity != "-" and bool(keychain),
                "Notarization requires a Developer ID Application identity and signing keychain")
        require(not any(ord(char) < 32 for char in profile), "Invalid notarization profile name")
    diagnostics = output / f"{name}.commands.json"
    require(not diagnostics.exists(), "Use fresh output: previous packaging diagnostics exist")
    with tempfile.TemporaryDirectory(prefix=f".{name}-", dir=output) as temporary:
        stage = Path(temporary)
        package = Package(payload, stage / APP_NAME, arch, diagnostics, args.minimum_os)
        prepared = payload / APP_NAME
        if prepared.is_dir():
            # The stager already relocated and sealed the workers, Python and MLX.
            # Re-signing here would invalidate their embedded inventory.
            package.run("/usr/bin/ditto", prepared, package.app, timeout=600)
            package.run("/usr/bin/codesign", "--verify", "--deep", "--strict", package.app)
            package.validate(package.app)
            with (package.contents / "Info.plist").open("rb") as stream:
                info = plistlib.load(stream)
            require(info["CFBundleShortVersionString"] == ".".join(args.version.split(".")[:3])
                    and info["LSMinimumSystemVersion"] == args.minimum_os,
                    "Staged application version or macOS deployment target differs")
            inventory_path = package.resources / "runtime-manifest.json"
        else:
            inventory_path = payload / "runtime-manifest.json"
        regular(inventory_path)
        inventory = json.loads(inventory_path.read_text(encoding="utf-8"))
        require(isinstance(inventory, dict) and inventory.get("schema") == 1
                and inventory.get("version") == args.version
                and inventory.get("source_sha") == args.source_sha
                and inventory.get("target") == target
                and bool(inventory.get("toolchain")),
                "Runtime manifest does not match candidate version/revision/target/toolchain")
        records = inventory.get("files")
        require(isinstance(records, list) and records, "Runtime manifest has no files")
        if not prepared.is_dir():
            recorded = set()
            for record in records:
                require(isinstance(record, dict) and isinstance(record.get("path"), str),
                        "Invalid runtime file record")
                relative = Path(record["path"])
                require(not relative.is_absolute() and ".." not in relative.parts
                        and str(relative) == record["path"] and record["path"] not in recorded,
                        "Unsafe or duplicate runtime file name")
                path = payload / relative
                regular(path)
                require(path.resolve().is_relative_to(payload)
                        and path.stat().st_size == record.get("size")
                        and digest(path) == record.get("sha256"),
                        f"Runtime payload digest/size mismatch: {relative}")
                recorded.add(record["path"])
            actual = {str(path.relative_to(payload)) for path in payload.rglob("*")
                      if path.is_file() and not path.is_symlink() and path != inventory_path}
            require(actual == recorded, "Runtime manifest does not cover the exact payload file set")
            programs = list(PROGRAMS) + (["creator-mlx"] if arch == "arm64" else [])
            origins = {}
            origin_file = payload / "macho-origins.json"
            if origin_file.exists():
                regular(origin_file)
                origins = json.loads(origin_file.read_text(encoding="utf-8"))
                require(isinstance(origins, dict) and all(isinstance(k, str) and isinstance(v, str)
                        for k, v in origins.items()), "Invalid macho-origins.json mapping")
            roots = []
            for name_in_payload in programs:
                staged = payload / name_in_payload
                regular(staged)
                origin = Path(origins.get(name_in_payload, str(staged)))
                require(origin.is_absolute(), f"Original Mach-O path must be absolute: {origin}")
                origin = origin.resolve(strict=True)
                require(digest(origin) == digest(staged), f"Origin/payload mismatch: {name_in_payload}")
                package.add_file(origin, package.binaries / name_in_payload)
                roots.append(origin)
            regular(payload / "LICENSE")
            shutil.copy2(payload / "LICENSE", package.resources / "LICENSE")
            shutil.copy2(inventory_path, package.resources / "runtime-manifest.json")
            require((payload / "notices").is_dir() and any((payload / "notices").iterdir()),
                    "Payload must include nonempty notices/")
            package.copy_tree(payload / "notices", package.resources / "notices")
            for name_in_payload in ("icon.icns", "icon.png"):
                regular(payload / "resources" / name_in_payload)
            package.copy_tree(payload / "resources", package.resources)
            if arch == "arm64":
                regular(payload / "mlx.metallib")
                shutil.copy2(payload / "mlx.metallib", package.resources)
            require(not any(macho(path) for path in package.resources.rglob("*") if path.is_file()),
                    "Executable code belongs in MacOS/Frameworks, not Resources")
            optional = []
            runtime = payload / "Frameworks"
            if runtime.exists():
                require(not runtime.is_symlink(), "Frameworks must be a real directory")
                for entry in runtime.iterdir():
                    if arch == "x86_64" and ("mlx" in entry.name.lower() or entry.suffix == ".metallib"):
                        continue
                    destination = package.frameworks / entry.name
                    if entry.is_dir():
                        package.copy_tree(entry, destination)
                        for item in entry.rglob("*"):
                            if item.is_symlink() or not macho(item):
                                continue
                            origin = item.resolve()
                            target_file = destination / item.relative_to(entry)
                            target_file.unlink()
                            package.add_file(origin, target_file)
                            optional.append(origin)
                    else:
                        regular(entry)
                        if macho(entry):
                            origin = entry.resolve()
                            package.add_file(origin, destination)
                            optional.append(origin)
                        else:
                            shutil.copy2(entry, destination)
            package.relocate(roots, optional)
            components = args.version.split(".")
            short_version = ".".join(components[:3])
            build_version = components[3] if len(components) == 4 else short_version
            info = {
                "CFBundleIdentifier": BUNDLE_ID,
                "CFBundleName": "Content Creator Pro",
                "CFBundleDisplayName": "Content Creator Pro by Nexyra",
                "CFBundleExecutable": "creator-desktop", "CFBundlePackageType": "APPL",
                "CFBundleInfoDictionaryVersion": "6.0", "CFBundleIconFile": "icon.icns",
                "CFBundleShortVersionString": short_version, "CFBundleVersion": build_version,
                "CCProCandidateVersion": args.version, "CCProSourceRevision": args.source_sha,
                "LSMinimumSystemVersion": args.minimum_os, "LSApplicationCategoryType": "public.app-category.video",
                "NSPrincipalClass": "NSApplication", "NSHighResolutionCapable": True,
                "NSCameraUsageDescription": "Add your camera to a recording when you choose to enable it.",
                "NSMicrophoneUsageDescription": "Record microphone audio when you choose to enable it.",
                "CFBundleDocumentTypes": [{"CFBundleTypeName": "Content Creator Pro project",
                    "CFBundleTypeRole": "Editor", "LSHandlerRank": "Owner",
                    "CFBundleTypeIconFile": "icon.icns",
                    "LSItemContentTypes": ["com.nexyra.ccpro-project"]}],
                "UTExportedTypeDeclarations": [{"UTTypeIdentifier": "com.nexyra.ccpro-project",
                    "UTTypeDescription": "Content Creator Pro project", "UTTypeIconFile": "icon.icns",
                    "UTTypeConformsTo": ["public.data"], "UTTypeTagSpecification": {
                        "public.filename-extension": ["ccpro"],
                        "public.mime-type": "application/x-nexyra-ccpro"}}],
            }
            with (package.contents / "Info.plist").open("wb") as stream:
                plistlib.dump(info, stream)
        manifest = {"schema": 1, "candidate_version": args.version,
                    "source_sha": args.source_sha, "target": target, "minimum_macos": args.minimum_os,
                    "signing": "ad-hoc-preview" if identity == "-" else "developer-id",
                    "notarization_requested": bool(profile), "input_sha256": package.inputs,
                    "runtime_manifest_sha256": digest(inventory_path), "toolchain": inventory["toolchain"]}
        if not prepared.is_dir():
            shutil.copy2(inventory_path, package.resources / "runtime-manifest.json")
            (package.resources / "build.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
            package.run("/usr/bin/plutil", "-lint", package.contents / "Info.plist")
            package.sign(identity, keychain)
        notary = {}
        if profile:
            archive = stage / "notary-app.zip"
            package.run("/usr/bin/ditto", "-c", "-k", "--keepParent", package.app, archive, timeout=600)
            notary["app"] = package.notarize(archive, "app", profile, keychain)
            package.run("/usr/bin/xcrun", "stapler", "staple", package.app)
            package.run("/usr/bin/xcrun", "stapler", "validate", package.app)
            package.run("/usr/bin/codesign", "--verify", "--deep", "--strict", package.app)
        disk = stage / "disk"
        disk.mkdir()
        package.run("/usr/bin/ditto", package.app, disk / APP_NAME)
        (disk / "Applications").symlink_to("/Applications", target_is_directory=True)
        image = stage / final.name
        package.run("/usr/bin/hdiutil", "create", "-srcfolder", disk, "-volname",
                    "Content Creator Pro", "-format", "UDZO", "-fs", "HFS+", image, timeout=900)
        sign_options = ["--force", "--sign", identity, "--identifier", f"{BUNDLE_ID}.disk.{label}"]
        if keychain:
            sign_options += ["--keychain", keychain]
        sign_options += ["--timestamp=none"] if identity == "-" else ["--timestamp"]
        package.run("/usr/bin/codesign", *sign_options, image)
        package.run("/usr/bin/codesign", "--verify", "--strict", image)
        package.run("/usr/bin/hdiutil", "verify", image, timeout=300)
        if profile:
            notary["dmg"] = package.notarize(image, "dmg", profile, keychain)
            package.run("/usr/bin/xcrun", "stapler", "staple", image)
            package.run("/usr/bin/xcrun", "stapler", "validate", image)
            package.run("/usr/bin/codesign", "--verify", "--strict", image)
            package.run("/usr/sbin/spctl", "--assess", "--type", "open", "--context", "context:primary-signature", image)
            package.run("/usr/bin/hdiutil", "verify", image, timeout=300)
        mounted = plistlib.loads(package.run("/usr/bin/hdiutil", "attach", "-readonly", "-nobrowse", "-plist", image))
        volumes = [Path(entity["mount-point"]) for entity in mounted.get("system-entities", [])
                   if "mount-point" in entity]
        devices = [entity["dev-entry"] for entity in mounted.get("system-entities", [])
                   if re.fullmatch(r"/dev/disk[0-9]+", entity.get("dev-entry", ""))]
        copied = stage / "relocated" / APP_NAME
        try:
            require(len(volumes) == 1, "Expected one mounted DMG filesystem")
            require((volumes[0] / "Applications").is_symlink()
                    and os.readlink(volumes[0] / "Applications") == "/Applications",
                    "DMG Applications link is invalid")
            package.run("/usr/bin/ditto", volumes[0] / APP_NAME, copied)
        finally:
            for attached in devices[:1] or list(reversed(volumes)):
                package.run("/usr/bin/hdiutil", "detach", attached, timeout=120)
        shutil.rmtree(disk)
        # Existing CLI paths validate copied-and-ejected resolution. They do
        # not qualify GUI activation, camera/microphone grants or human UAT.
        package.validate(copied)
        package.run("/usr/bin/codesign", "--verify", "--deep", "--strict", copied)
        if profile:
            package.run("/usr/bin/xcrun", "stapler", "validate", copied)
            package.run("/usr/sbin/spctl", "--assess", "--type", "execute", copied)
        with (copied / "Contents/Info.plist").open("rb") as stream:
            require(plistlib.load(stream) == info, "Copied bundle metadata changed")
        for executable, flag in (("creator-desktop", "--help"), ("ffmpeg", "-version"), ("ffprobe", "-version")):
            package.run(copied / "Contents/MacOS" / executable, flag)
        package.run(copied / "Contents/MacOS/creator-desktop", "--self-check")
        shutil.rmtree(copied)
        # The direct Installer package contains the very same sealed .app.
        pkg = stage / installer.name
        pkg_identity = os.environ.get("CCPRO_MACOS_INSTALLER_IDENTITY", "")
        require((identity == "-" and not pkg_identity) or pkg_identity.startswith("Developer ID Installer:"),
                "Direct PKG signing requires Developer ID Installer in the signing keychain")
        options = ["--sign", pkg_identity, "--timestamp"] if pkg_identity else []
        if keychain:
            options += ["--keychain", keychain]
        package.run("/usr/bin/productbuild", "--component", package.app, "/Applications",
                    *options, pkg, timeout=1200)
        if pkg_identity:
            signature = package.run("/usr/sbin/pkgutil", "--check-signature", pkg)
            require(pkg_identity.encode() in signature, "Unexpected PKG signer")
        if profile:
            notary["pkg"] = package.notarize(pkg, "pkg", profile, keychain)
            package.run("/usr/bin/xcrun", "stapler", "staple", pkg)
            package.run("/usr/bin/xcrun", "stapler", "validate", pkg)
            package.run("/usr/sbin/spctl", "--assess", "--type", "install", pkg)
        expanded = stage / "expanded"
        package.run("/usr/sbin/pkgutil", "--expand-full", pkg, expanded, timeout=600)
        apps = list(expanded.rglob(APP_NAME))
        require(len(apps) == 1 and apps[0].parent.name == "Payload", "Unexpected installer layout")
        package.run("/usr/bin/codesign", "--verify", "--deep", "--strict", apps[0])
        require(digest(apps[0] / "Contents/Resources/runtime-manifest.json") == digest(inventory_path),
                "PKG runtime differs from DMG")
        package.run(apps[0] / "Contents/MacOS/creator-desktop", "--self-check")
        manifest["runtime_manifest_sha256"] = digest(inventory_path)
        manifest["pkg"] = {"name": installer.name, "sha256": digest(pkg), "bytes": pkg.stat().st_size,
                           "signature_verified": bool(pkg_identity)}
        manifest["artifact"] = {"name": final.name, "sha256": digest(image), "bytes": image.stat().st_size}
        manifest["notarized"] = bool(profile)
        manifest["notary"] = notary
        manifest["signing"] = ("developer-id-notarized" if profile else
                               "ad-hoc-preview" if identity == "-" else "developer-id-unnotarized")
        manifest["packaged_code_sha256"] = {
            str(path.relative_to(package.contents)): digest(path)
            for path in sorted(package.contents.rglob("*")) if not path.is_symlink() and macho(path)
        }
        manifest["verification"] = ["native-architecture", "deployment-targets", "relocated-load-graph",
                                    "strict-code-signatures", "dmg-integrity", "copied-and-ejected-cli"]
        if profile:
            manifest["verification"] += ["app-and-dmg-accepted", "app-and-dmg-stapled", "gatekeeper-assessment"]
        manifest["qualification_pending"] = (["Gatekeeper trust/notarization"] if not profile else []) + ["physical-target GUI/media UAT"]
        staged_report = stage / report.name
        staged_report.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
        # Same-volume hard links publish only complete bytes, without silently
        # overwriting a previous candidate. The private stage is then removed.
        os.link(pkg, installer)
        os.link(image, final)
        os.link(staged_report, report)
    print(f"Created {final.name} ({manifest['signing']}); SHA-256 {manifest['artifact']['sha256']}")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, RuntimeError, subprocess.SubprocessError) as error:
        print(f"macOS packaging failed: {error}", file=sys.stderr)
        raise SystemExit(1)
