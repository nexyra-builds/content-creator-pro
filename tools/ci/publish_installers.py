#!/usr/bin/env python3
"""CC-09/10/234: publish one complete preview set to a separate GitHub repository."""
import argparse
import base64
import hashlib
import http.client
import json
import os
from pathlib import Path
import re
import urllib.error
import urllib.parse
import urllib.request


def sha256(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def api(method, path, token, data=None, missing=False):
    request = urllib.request.Request("https://api.github.com" + path, method=method,
        headers={"Authorization": "Bearer " + token, "Accept": "application/vnd.github+json",
                 "X-GitHub-Api-Version": "2022-11-28", "User-Agent": "Content-Creator-Pro-CI"},
        data=json.dumps(data).encode() if data is not None else None)
    try:
        with urllib.request.urlopen(request, timeout=60) as response:
            body = response.read()
            return json.loads(body) if body else None
    except urllib.error.HTTPError as error:
        if missing and error.code == 404:
            return None
        raise RuntimeError(f"GitHub {method} failed with HTTP {error.code}") from None


def publish(args):
    if not re.fullmatch(r"\d+\.\d+\.\d+\.\d+", args.version) or not re.fullmatch(r"[0-9a-f]{40}", args.source_sha):
        raise ValueError("Invalid candidate version/revision")
    if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", args.source_repository):
        raise ValueError("Invalid source repository")
    paths = sorted(args.directory.iterdir())
    if not paths or any(p.is_symlink() or not p.is_file() for p in paths):
        raise ValueError("Release staging must contain regular files only")
    expected = {"linux": ".deb", "windows": ".exe", "macos": ".dmg"}
    for platform, extension in expected.items():
        installers = [p for p in paths if p.suffix == extension]
        if len(installers) != 1 or args.version not in installers[0].name:
            raise ValueError(f"Expected one version-matched {platform} installer")
        manifest = json.loads((args.directory / f"runtime-{platform}.json").read_text())
        if manifest.get("source_sha") != args.source_sha or manifest.get("version") != args.version:
            raise ValueError(f"Mismatched {platform} build provenance")
    if not (args.directory / f"content-creator-pro-{args.version}-source.tar.gz").is_file():
        raise ValueError("Corresponding application source is missing")
    paths = [p for p in paths if p.name not in ("release-manifest.json", "SHA256SUMS")]
    inventory = [{"name": p.name, "size": p.stat().st_size, "sha256": sha256(p)} for p in paths]
    windows_metadata = list(args.directory.glob("*.exe.inventory.json"))
    macos_metadata = list(args.directory.glob("*.packaging.json"))
    if len(windows_metadata) != 1 or len(macos_metadata) != 1:
        raise ValueError("Installer signing/provenance reports are required")
    windows = json.loads(windows_metadata[0].read_text())
    macos = json.loads(macos_metadata[0].read_text())
    windows_signed = windows.get("publisher_signature_verified") is True
    macos_signing = macos.get("signing", "unknown")
    (args.directory / "release-manifest.json").write_text(json.dumps({
        "schema": 1, "version": args.version, "source_sha": args.source_sha,
        "source_repository": args.source_repository, "channel": "preview",
        "windows_publisher_signature_verified": windows_signed,
        "macos_signing": macos_signing,
        "assets": inventory}, indent=2) + "\n")
    paths.append(args.directory / "release-manifest.json")
    (args.directory / "SHA256SUMS").write_text("".join(f"{sha256(p)}  {p.name}\n" for p in paths))
    paths.append(args.directory / "SHA256SUMS")
    if args.prepare_only:
        print(f"Validated complete installer set: {len(paths)} release assets")
        return
    destination = os.environ.get("INSTALLER_REPOSITORY", "")
    token = os.environ.get("INSTALLER_PUBLISH_TOKEN", "")
    if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", destination) or destination.lower() == args.source_repository.lower():
        raise ValueError("Set INSTALLER_REPOSITORY to a separate owner/repository")
    if not token:
        raise ValueError("Missing INSTALLER_PUBLISH_TOKEN secret with destination Contents: write")
    if os.environ.get("INSTALLER_CHANNEL") != "preview":
        raise ValueError("This workflow publishes preview candidates; production promotion is separate")
    base = f"/repos/{destination}"
    repo = api("GET", base, token)
    if repo.get("archived"):
        raise ValueError("Installer repository is archived")
    # Destination must have an initialized branch. Never attach a source-repo SHA
    # as target_commitish in an unrelated repository where it does not exist.
    branch_path = base + "/branches/" + urllib.parse.quote(repo["default_branch"], safe="")
    branch = api("GET", branch_path, token, missing=True)
    if branch is None and repo.get("size") == 0:
        readme = ("# Content Creator Pro installers\n\n"
                  "Download the current desktop installers from this repository's Releases page. "
                  "Every preview includes matching source, runtime manifests and SHA-256 checksums. "
                  "Signing status is recorded for each build in its release notes and manifests.\n")
        api("PUT", base + "/contents/README.md", token, {"message": "Initialize desktop installer repository",
            "content": base64.b64encode(readme.encode()).decode(), "branch": repo["default_branch"]})
        branch = api("GET", branch_path, token)
    if branch is None:
        raise ValueError("Destination default branch is missing; initialize the repository first")
    tag = f"preview-{args.version}-{args.source_sha[:12]}"
    release = api("GET", base + "/releases/tags/" + tag, token, missing=True)
    source_url = f"https://github.com/{args.source_repository}/commit/{args.source_sha}"
    body = (f"Automatic preview from {source_url}.\n\n"
            "Includes Windows x64 EXE, Debian 12+/Ubuntu 24.04+ amd64 DEB, and macOS 15+ Apple silicon DMG. "
            "GPU/MLX hardware remains optional; these packages do not install drivers. "
            f"Windows publisher signature: {'verified' if windows_signed else 'unsigned'}. "
            f"macOS signing: {macos_signing}. "
            "See SHA256SUMS, runtime manifests and corresponding application source. "
            "This is not a production qualification or a completed human UAT sign-off.\n")
    if release is None:
        release = api("POST", base + "/releases", token, {
            "tag_name": tag, "target_commitish": branch["commit"]["sha"],
            "name": f"Content Creator Pro {args.version} (preview)", "body": body,
            "draft": True, "prerelease": True, "make_latest": "false"})
    release_path = base + f"/releases/{release['id']}"
    assets = api("GET", release_path + "/assets?per_page=100", token)
    by_name = {asset["name"]: asset for asset in assets}
    if not release["draft"]:
        if len(assets) != len(paths) or any(
            p.name not in by_name or by_name[p.name].get("digest") != "sha256:" + sha256(p)
            for p in paths):
            raise RuntimeError("Published release differs from this candidate; refusing to overwrite it")
        print("The exact candidate is already published: " + release["html_url"])
        return
    # Retrying a failed draft is safe; an incomplete set never becomes public.
    if release.get("body") != body:
        raise RuntimeError("Existing draft does not match this candidate")
    upload = urllib.parse.urlsplit(release["upload_url"].split("{", 1)[0])
    if upload.scheme != "https" or upload.netloc != "uploads.github.com":
        raise RuntimeError("Unexpected release upload host")
    for path in paths:
        expected_digest = "sha256:" + sha256(path)
        old = by_name.pop(path.name, None)
        if old and old.get("digest") == expected_digest:
            continue
        if old:
            api("DELETE", base + f"/releases/assets/{old['id']}", token)
        connection = http.client.HTTPSConnection(upload.netloc, timeout=300)
        try:
            connection.putrequest("POST", upload.path + "?" + urllib.parse.urlencode({"name": path.name}))
            for key, value in {"Authorization": "Bearer " + token, "User-Agent": "Content-Creator-Pro-CI",
                               "Content-Type": "application/octet-stream", "Content-Length": str(path.stat().st_size),
                               "X-GitHub-Api-Version": "2022-11-28"}.items():
                connection.putheader(key, value)
            connection.endheaders()
            with path.open("rb") as stream:
                while chunk := stream.read(1024 * 1024):
                    connection.send(chunk)
            response = connection.getresponse()
            if response.status != 201:
                raise RuntimeError(f"Asset upload failed: HTTP {response.status}; release remains a draft")
            uploaded = json.loads(response.read())
            if uploaded.get("digest") != expected_digest or uploaded.get("size") != path.stat().st_size:
                raise RuntimeError("Uploaded asset digest/size differs; release remains a draft")
        finally:
            connection.close()
    for extra in by_name.values():
        api("DELETE", base + f"/releases/assets/{extra['id']}", token)
    published = api("PATCH", release_path, token, {"draft": False, "prerelease": True, "make_latest": "false"})
    print("Published complete installer set: " + published["html_url"])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--directory", type=Path, required=True)
    parser.add_argument("--version", required=True)
    parser.add_argument("--source-sha", required=True)
    parser.add_argument("--source-repository", required=True)
    parser.add_argument("--prepare-only", action="store_true")
    publish(parser.parse_args())
