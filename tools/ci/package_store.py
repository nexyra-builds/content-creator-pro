"""Package the verified native archive for the configured store, without submission."""
import base64
import json
import os
from pathlib import Path
import plistlib
import re
import secrets
import subprocess
import sys
import tempfile
from xml.sax.saxutils import quoteattr, escape

from configure_macos_signing import command
from package_macos import APP_NAME, digest, macho, require

env = os.environ
version = env["VERSION"]
patch = int(version.split(".")[2])
require(version == f"0.0.{patch}" and 0 < patch <= 65535, "Unexpected store version")
root = Path("preview").resolve()
windows = sys.platform == "win32"
require(windows or sys.platform == "darwin", "Native store runner required")
app = root / APP_NAME
contents = app / "Contents"
resources = root if windows else contents / "Resources"
inventory = resources / "runtime-manifest.json"
manifest = json.loads(inventory.read_bytes())
target = "x86_64-pc-windows-msvc" if windows else "aarch64-apple-darwin"
require(manifest["target"] == target and manifest["source_sha"] == env["GITHUB_SHA"]
        and manifest["version"] == version, "Wrong native store input")
out = Path("store").resolve()
out.mkdir()
if windows:
    from PIL import Image

    # Partner Center reserves the first and fourth version fields.
    identity = quoteattr(env["MS_STORE_IDENTITY"])
    publisher = quoteattr(env["MS_STORE_PUBLISHER"])
    display = escape(env["MS_STORE_PUBLISHER_DISPLAY"])
    logo = root / "Assets"
    logo.mkdir()
    with Image.open(root / "resources/icon.png") as image:
        for width in (44, 50, 150):
            image.resize((width, width), Image.Resampling.LANCZOS).save(logo / f"Logo{width}.png")
    (root / "AppxManifest.xml").write_text(fr'''<?xml version="1.0" encoding="utf-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10"
 xmlns:uap="http://schemas.microsoft.com/appx/manifest/uap/windows10"
 xmlns:rescap="http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities"
 IgnorableNamespaces="uap rescap">
  <Identity Name={identity} Publisher={publisher} Version="1.0.{patch}.0" ProcessorArchitecture="x64"/>
  <Properties>
    <DisplayName>Content Creator Pro</DisplayName>
    <PublisherDisplayName>{display}</PublisherDisplayName>
    <Logo>Assets\Logo50.png</Logo>
  </Properties>
  <Resources><Resource Language="en-US"/></Resources>
  <Dependencies>
    <TargetDeviceFamily Name="Windows.Desktop" MinVersion="10.0.17763.0" MaxVersionTested="10.0.26100.0"/>
  </Dependencies>
  <Applications>
    <Application Id="Creator" Executable="creator-desktop.exe" EntryPoint="Windows.FullTrustApplication">
      <uap:VisualElements DisplayName="Content Creator Pro" Description="Nexyra video editor"
        BackgroundColor="transparent" Square44x44Logo="Assets\Logo44.png" Square150x150Logo="Assets\Logo150.png"/>
    </Application>
  </Applications>
  <Capabilities><rescap:Capability Name="runFullTrust"/></Capabilities>
</Package>''', encoding="utf-8")
    sdk = Path(env["ProgramFiles(x86)"]) / "Windows Kits/10/bin" / env["MS_STORE_SDK"] / "x64"
    result = out / f"Nexyra-{version}-windows-x64-store.msix"
    subprocess.run([sdk / "makeappx.exe", "pack", "/d", root, "/p", result], check=True)
    subprocess.run([sdk / "makeappx.exe", "unpack", "/p", result, "/d", out / "unpacked"], check=True)
    for entry in manifest["files"]:
        path = out / "unpacked" / entry["path"]
        require(path.is_relative_to(out / "unpacked") and ".." not in path.parts
                and digest(path) == entry["sha256"], "MSIX payload mismatch")
else:
    command("codesign", "--verify", "--strict", "--deep", str(app))
    team = env["STORE_TEAM_ID"]
    identifier = env["STORE_BUNDLE_ID"]
    require(re.fullmatch(r"[A-Z0-9]{10}", team) and re.fullmatch(r"[A-Za-z0-9.-]+", identifier),
            "Invalid App Store team or bundle identifier")
    with tempfile.TemporaryDirectory(dir=env["RUNNER_TEMP"]) as tmp:
        work = Path(tmp)
        keychain = str(work / "store.keychain-db")
        password = secrets.token_hex(32)
        archive = work / "store.p12"
        archive.write_bytes(base64.b64decode(env["STORE_P12"], validate=True))
        archive.chmod(0o600)
        command("security", "create-keychain", "-p", password, keychain)
        try:
            command("security", "unlock-keychain", "-p", password, keychain)
            command("security", "import", str(archive), "-k", keychain, "-P", env["STORE_PASSWORD"],
                    "-T", "/usr/bin/codesign", "-T", "/usr/bin/productbuild")
            command("security", "set-key-partition-list", "-S", "apple-tool:,apple:", "-s", "-k", password, keychain)
            identities = [item for item in re.findall(r'"([^"]+)"', command("security", "find-identity", "-v", keychain))
                          if item.endswith(f"({team})")]
            signer, = [item for item in identities if item.startswith(("Apple Distribution:", "3rd Party Mac Developer Application:"))]
            installer, = [item for item in identities if item.startswith(("3rd Party Mac Developer Installer:", "Mac Installer Distribution:"))]
            profile = contents / "embedded.provisionprofile"
            profile.write_bytes(base64.b64decode(env["STORE_PROFILE"], validate=True))
            rights = plistlib.loads(command("security", "cms", "-D", "-i", str(profile)).encode())["Entitlements"]
            app_id = f"{team}.{identifier}"
            require(rights.get("com.apple.application-identifier") == app_id and not rights.get("com.apple.security.get-task-allow"),
                    "Expected a distribution profile matching this app")
            info = contents / "Info.plist"
            properties = plistlib.loads(info.read_bytes())
            properties.update(CFBundleIdentifier=identifier, LSApplicationCategoryType="public.app-category.video")
            info.write_bytes(plistlib.dumps(properties))
            parent = work / "app.plist"
            child = work / "inherit.plist"
            parent.write_bytes(plistlib.dumps({
                "com.apple.application-identifier": app_id, "com.apple.developer.team-identifier": team,
                "com.apple.security.app-sandbox": True, "com.apple.security.network.client": True,
                "com.apple.security.files.user-selected.read-write": True,
                "com.apple.security.files.bookmarks.app-scope": True,
                "com.apple.security.device.audio-input": True, "com.apple.security.device.camera": True,
            }))
            child.write_bytes(plistlib.dumps({"com.apple.security.app-sandbox": True, "com.apple.security.inherit": True}))
            # CC-151. The service must start with an independent sandbox.
            # Only the transport client inherits the editor's sandbox.
            renderer = work / "renderer.plist"
            renderer.write_bytes(plistlib.dumps({"com.apple.security.app-sandbox": True}))
            host = contents / "Helpers/SceneHost.app"
            service = host / "Contents/XPCServices/com.nexyra.contentcreatorpro.scene.renderer.xpc"
            sign = ["codesign", "--force", "--sign", signer, "--keychain", keychain]
            for path in sorted(contents.rglob("*"), key=lambda p: -len(p.parts)):
                if path.is_symlink() or path == contents / "MacOS/creator-desktop" or path.is_relative_to(host):
                    continue
                if path.suffix == ".framework" and path.is_dir():
                    command(*sign, str(path))
                elif macho(path):
                    executable = "EXECUTE" in command("otool", "-hv", str(path))
                    options = ["--entitlements", str(child)] if executable else []
                    command(*sign, *options, str(path))
            command(*sign, "--entitlements", str(renderer), str(service))
            command(*sign, "--entitlements", str(child), str(host))
            # Signing changes nested bytes. Seal the final interpreter and worker hashes.
            for engine in ("manimgl-1.7.2", "manim-0.22.1"):
                pack = resources / "runtimes/macos-aarch64" / engine
                listing = pack / "SHA256SUMS"
                listing.write_text("".join(f"{digest(path)}  {path.relative_to(pack).as_posix()}\n"
                                           for path in sorted(pack.rglob("*")) if path.is_file() and path != listing))
                (pack.parent / (pack.name + ".sha256")).write_text(digest(listing) + "\n")
            for entry in manifest["files"]:
                rel = Path(entry["path"])
                base = contents if rel.parts[0] in ("Frameworks", "Helpers") else resources
                if not (base / rel).is_file():
                    base = contents / "MacOS"
                path = base / rel
                require(not rel.is_absolute() and ".." not in rel.parts and path.is_file(), "Missing store runtime file")
                entry.update(sha256=digest(path), size=path.stat().st_size)
            inventory.write_text(json.dumps(manifest, indent=2) + "\n")
            command(*sign, "--entitlements", str(parent), str(app))
            command("codesign", "--verify", "--deep", "--strict", str(app))
            signed = plistlib.loads(subprocess.check_output(["codesign", "-d", "--entitlements", "-", app]))
            require(signed.get("com.apple.security.app-sandbox") is True, "Missing App Sandbox")
            require(signed.get("com.apple.security.files.user-selected.read-write") is True
                    and signed.get("com.apple.security.files.bookmarks.app-scope") is True,
                    "Missing user-selected file access or application bookmarks")
            for helper in ("creator-render", "creator-analysis", "ffmpeg", "ffprobe"):
                executable = contents / "MacOS" / helper
                scope = plistlib.loads(subprocess.check_output(["codesign", "-d", "--entitlements", "-", executable]))
                require(scope == plistlib.loads(child.read_bytes()), f"Unexpected file access entitlements for {helper}")
            result = out / f"Nexyra-{version}-macos-arm64-store.pkg"
            command("productbuild", "--component", str(app), "/Applications", "--sign", installer,
                    "--keychain", keychain, str(result))
            require(installer in command("pkgutil", "--check-signature", str(result)), "Unexpected Store PKG signer")
        finally:
            command("security", "delete-keychain", keychain)
print(f"Internal candidate {result.name} SHA-256 {digest(result)}")
