#!/usr/bin/env python3
"""CC-09/10/234: publish one complete preview set at the exact source commit."""
import argparse
import hashlib
import http.client
import json
import os
from pathlib import Path
import re
import sys
import urllib.error
import urllib.parse
import urllib.request


def sha256(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def api(method, path, token, data=None, missing=False):
    request = urllib.request.Request("https://api.github.com" + path, method=method,
        headers={**({"Authorization": "Bearer " + token} if token else {}),
                 "Accept": "application/vnd.github+json",
                 "X-GitHub-Api-Version": "2026-03-10", "User-Agent": "Content-Creator-Pro-CI"},
        data=json.dumps(data).encode() if data is not None else None)
    try:
        with urllib.request.urlopen(request, timeout=60) as response:
            body = response.read()
            return json.loads(body) if body else None
    except urllib.error.HTTPError as error:
        if missing and error.code == 404:
            return None
        request_id = error.headers.get("X-GitHub-Request-Id", "unavailable")
        try:
            payload = json.loads(error.read(8192))
        except (ValueError, OSError):
            payload = {}
        message = payload.get("message", "") if isinstance(payload, dict) else ""
        message = " ".join(str(message).split())[:500]
        if token:
            message = message.replace(token, "[redacted]")
        detail = f"GitHub {method} {path} failed with HTTP {error.code} (request {request_id}): {message}"
        retry_after = error.headers.get("Retry-After")
        limited = (error.code == 429 or retry_after or error.headers.get("X-RateLimit-Remaining") == "0"
                   or "rate limit" in message.lower())
        if limited:
            if retry_after:
                detail += f" (retry after {retry_after} seconds)"
        elif error.code in (401, 403) or (error.code == 404 and method in ("POST", "PATCH")):
            if os.environ.get("RELEASE_WORKFLOWS_CHANGED") == "true" and "/releases" in path:
                detail += (" Check RELEASE_WORKFLOW_TOKEN in the github-releases environment. "
                           "Releasing this older workflow revision may require a repository-scoped "
                           "token with Contents and Workflows write permissions.")
            else:
                detail += " Check repository Actions permissions, Contents write access and tag rules."
            print(detail, file=sys.stderr)
            raise SystemExit(77) from None
        raise RuntimeError(detail) from None


def publish(args):
    if not re.fullmatch(r"\d+\.\d+\.\d+(?:\.\d+)?", args.version) or not re.fullmatch(r"[0-9a-f]{40}", args.source_sha):
        raise ValueError("Invalid candidate version/revision")
    if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", args.source_repository):
        raise ValueError("Invalid source repository")
    paths = sorted(args.directory.iterdir())
    if not paths or any(p.is_symlink() or not p.is_file() for p in paths):
        raise ValueError("Release staging must contain regular files only")
    names = {key: template.format(version=args.version) for key, template in
             json.loads(Path(__file__).with_name("installer_names.json").read_text()).items()}
    targets = {"linux": "x86_64-unknown-linux-gnu", "linux-26.04": "x86_64-unknown-linux-gnu",
               "windows": "x86_64-pc-windows-msvc", "macos": "aarch64-apple-darwin"}
    reports = {"deb": names["deb"] + ".manifest.json", "snap": names["snap"] + ".manifest.json",
               "exe": names["exe"] + ".inventory.json",
               "dmg": names["dmg"].removesuffix(".dmg") + ".packaging.json"}
    expected = set(names.values()) | set(reports.values()) | {
        "source.spdx.json", f"content-creator-pro-{args.version}-source.tar.gz",
        *(f"runtime-{system}.json" for system in targets),
        *(names[key] + ".sha256" for key in ("exe", "msi", "deb", "snap"))}
    actual = {p.name for p in paths} - {"release-manifest.json", "SHA256SUMS"}
    if actual != expected:
        raise ValueError(f"Missing assets {expected - actual}, unexpected assets {actual - expected}")
    paths = sorted(args.directory / filename for filename in expected)
    if any(not 0 < p.stat().st_size < 2**31 for p in paths):
        raise ValueError("Release assets must be nonempty and smaller than 2 GiB")
    if not json.loads((args.directory / "source.spdx.json").read_text()).get("packages"):
        raise ValueError("Empty source SBOM")
    inventory = [{"name": p.name, "size": p.stat().st_size, "sha256": sha256(p)} for p in paths]
    hashes = {item["name"]: item["sha256"] for item in inventory}
    for platform, target in targets.items():
        manifest = json.loads((args.directory / f"runtime-{platform}.json").read_text())
        ubuntu = {"linux": "22.04", "linux-26.04": "26.04"}.get(platform)
        if (manifest.get("source_sha") != args.source_sha or manifest.get("version") != args.version
                or manifest.get("target") != target or not manifest.get("files")
                or (ubuntu and manifest["media"].get("ubuntu") != ubuntu)):
            raise ValueError(f"Mismatched {platform} build provenance")
    metadata = {kind: json.loads((args.directory / path).read_text(encoding="utf-8-sig"))
                for kind, path in reports.items()}
    windows, macos = metadata["exe"], metadata["dmg"]
    for kind, platform in (("deb", "linux"), ("snap", "linux"), ("exe", "windows"),
                           ("msi", "windows"), ("dmg", "macos"), ("pkg", "macos")):
        report = {"msi": windows, "pkg": macos}.get(kind, metadata.get(kind))
        asset = report[{"exe": "installer", "dmg": "artifact"}.get(kind, kind)] if kind not in ("deb", "snap") else report
        name = names[kind]
        if (report.get("source_sha") != args.source_sha or report.get("target") != targets[platform]
                or report.get("version", report.get("candidate_version")) != args.version
                or (asset.get("filename") or asset.get("name") or asset.get("artifact")) != name
                or asset.get("sha256") != hashes[name]):
            raise ValueError(f"Installer verification failed for {name}")
        if name + ".sha256" in expected and (args.directory / (name + ".sha256")).read_text().split() != [hashes[name], name]:
            raise ValueError(f"Invalid checksum for {name}")
        print(f"Verified {name} ({hashes[name]})")
    if (metadata["deb"].get("root_ownership_and_member_digests_verified") is not True
            or metadata["snap"].get("installed_self_check") is not True
            or metadata["snap"].get("runtime_manifest_sha256") != hashes["runtime-linux.json"]
            or windows.get("runtime_manifest_sha256") != hashes["runtime-windows.json"]
            or macos.get("runtime_manifest_sha256") != hashes["runtime-macos.json"]):
        raise ValueError("Package validation or runtime manifest binding failed")
    windows_signed = windows.get("publisher_signature_verified") is True
    if any(windows[k]["publisher_signature_verified"] != windows_signed for k in ("installer", "msi")):
        raise ValueError("Inconsistent Windows signature evidence")
    macos_signing = macos["signing"]
    if macos_signing == "developer-id-notarized" and (
            not macos["pkg"]["signature_verified"] or not macos["notarized"]
            or any(macos["notary"][k]["status"] != "Accepted" for k in ("app", "pkg", "dmg"))):
        raise ValueError("Incomplete Apple notarization evidence")
    (args.directory / "release-manifest.json").write_text(json.dumps({
        "schema": 1, "version": args.version, "source_sha": args.source_sha,
        "source_repository": args.source_repository, "channel": "preview",
        "windows_publisher_signature_verified": windows_signed,
        "macos_signing": macos_signing,
        "assets": inventory}, indent=2) + "\n")
    paths.append(args.directory / "release-manifest.json")
    hashes[paths[-1].name] = sha256(paths[-1])
    (args.directory / "SHA256SUMS").write_text("".join(f"{hashes[p.name]}  {p.name}\n" for p in paths))
    paths.append(args.directory / "SHA256SUMS")
    hashes[paths[-1].name] = sha256(paths[-1])
    print(f"Validated complete installer set: {len(paths)} release assets")
    if args.prepare_only:
        return
    destination = os.environ.get("INSTALLER_REPOSITORY", "")
    token = os.environ.get("INSTALLER_PUBLISH_TOKEN", "")
    if destination != args.source_repository or os.environ.get("GITHUB_REPOSITORY") != destination:
        raise ValueError("Publish only to the repository that built this commit")
    if not token or os.environ.get("GITHUB_SHA") != args.source_sha or os.environ.get("GITHUB_REF") != "refs/heads/main":
        raise ValueError("Publication requires the main workflow token and matching source revision")
    if os.environ.get("INSTALLER_CHANNEL") != "preview":
        raise ValueError("Production qualification is separate")
    base = f"/repos/{destination}"
    # Only draft creation and final publication resolve target_commitish.
    # Keep reads and uploads on the job's short-lived GITHUB_TOKEN.
    release_token = token
    if os.environ.get("RELEASE_WORKFLOWS_CHANGED") == "true":
        release_token = os.environ.get("RELEASE_WORKFLOW_TOKEN") or token
    tag = f"v{args.version}"
    release = api("GET", base + "/releases/tags/" + tag, token, missing=True)
    # Unpublished drafts are absent from the by-tag endpoint. A failed
    # upload must not block the next build or consume its public version.
    draft_tag = f"{tag}-run-{os.environ['GITHUB_RUN_ID']}"
    if release is None:
        drafts = api("GET", base + "/releases?per_page=100", token)
        release = next((item for item in drafts if item["draft"] and item["tag_name"] == draft_tag), None)
    source_url = f"https://github.com/{args.source_repository}/commit/{args.source_sha}"
    body = (f"Content Creator Pro {args.version} · [source commit]({source_url})\n\n"
            "### Choose one installer for your computer\n\n"
            "- **Windows 10 or 11, 64-bit** — use the EXE for standard setup or MSI for managed installation.\n"
            "- **Ubuntu 22.04 or newer, 64-bit** — the DEB selects the runtime automatically. "
            "The alternative Snap is a local build without a Snap Store assertion.\n"
            "- **Mac with Apple silicon (M1 or later), macOS 14 or newer** — open the DMG and drag "
            "the app into Applications, or use the PKG installation wizard.\n\n"
            f"Windows publisher signature: {'verified' if windows_signed else 'unsigned'}. "
            f"Mac signing: {macos_signing}. "
            "Preview build. See SHA256SUMS and release-manifest.json for verification.\n\n"
            f"<!-- actions-run:{os.environ['GITHUB_RUN_ID']} -->")
    if release is None:
        release = api("POST", base + "/releases", release_token, {
            "tag_name": draft_tag, "target_commitish": args.source_sha,
            "name": f"Content Creator Pro {args.version} (preview)", "body": body,
            "draft": True, "prerelease": True, "make_latest": "false"})
    release_path = base + f"/releases/{release['id']}"
    assets = api("GET", release_path + "/assets?per_page=100", token)
    by_name = {asset["name"]: asset for asset in assets}
    if not release["draft"]:
        ref = api("GET", base + "/git/ref/tags/" + tag, token)
        if ref["object"]["sha"] != args.source_sha:
            raise RuntimeError("Existing tag points at a different commit")
        if len(assets) != len(paths) or any(
            p.name not in by_name or by_name[p.name].get("digest") != "sha256:" + hashes[p.name]
            for p in paths):
            raise RuntimeError("Published release differs from this candidate; refusing to overwrite it")
        print("The exact candidate is already published: " + release["html_url"])
        return
    # Retrying a failed draft is safe; an incomplete set never becomes public.
    if (release.get("body") or "").replace("\r\n", "\n").strip() != body.strip() or release.get("target_commitish") != args.source_sha:
        raise RuntimeError("Existing draft does not match this candidate")
    upload = urllib.parse.urlsplit(release["upload_url"].split("{", 1)[0])
    if upload.scheme != "https" or upload.netloc != "uploads.github.com":
        raise RuntimeError("Unexpected release upload host")
    for path in paths:
        expected_digest = "sha256:" + hashes[path.name]
        old = by_name.pop(path.name, None)
        if old and old.get("digest") == expected_digest:
            continue
        if old:
            api("DELETE", base + f"/releases/assets/{old['id']}", token)
        print(f"Uploading {path.name} ({path.stat().st_size:,} bytes)")
        connection = http.client.HTTPSConnection(upload.netloc, timeout=900)
        try:
            connection.putrequest("POST", upload.path + "?" + urllib.parse.urlencode({"name": path.name}))
            for key, value in {"Authorization": "Bearer " + token, "User-Agent": "Content-Creator-Pro-CI",
                               "Content-Type": "application/octet-stream", "Content-Length": str(path.stat().st_size),
                               "X-GitHub-Api-Version": "2026-03-10"}.items():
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
    # Read back the complete remote set just before the single public transition.
    remote = api("GET", release_path + "/assets?per_page=100", token)
    wanted = {p.name: (p.stat().st_size, "sha256:" + hashes[p.name], "uploaded") for p in paths}
    if len(remote) != len(paths) or wanted != {
            a["name"]: (a["size"], a.get("digest"), a["state"]) for a in remote}:
        raise RuntimeError("Remote draft verification failed. Nothing was published.")
    ref = api("GET", base + "/git/ref/tags/" + tag, token, missing=True)
    if ref and ref["object"]["sha"] != args.source_sha:
        raise RuntimeError("Tag is already attached to a different commit")
    published = api("PATCH", release_path, release_token, {
        "tag_name": tag, "target_commitish": args.source_sha,
        "draft": False, "prerelease": True, "make_latest": "false"})
    print("Published complete installer set: " + published["html_url"])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--directory", type=Path, required=True)
    parser.add_argument("--version", required=True)
    parser.add_argument("--source-sha", required=True)
    parser.add_argument("--source-repository", required=True)
    parser.add_argument("--prepare-only", action="store_true")
    publish(parser.parse_args())
