#!/usr/bin/env python3
"""Refresh the four README downloads for a published preview. Default to a local preview."""
import argparse
import base64
import json
import os
from pathlib import Path
import re

from publish_installers import api


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("version")
    parser.add_argument("--write", action="store_true", help="Commit the update to main in Actions")
    args = parser.parse_args()
    if not re.fullmatch(r"0\.0\.[0-9]+", args.version):
        raise SystemExit("Expected a numeric preview version")
    tag = "v" + args.version
    repo = os.environ.get("GITHUB_REPOSITORY", "nexyra-builds/content-creator-pro")
    token = os.environ.get("GH_TOKEN", "")
    if args.write and (not token or os.environ.get("GITHUB_REF") != "refs/heads/main"
                       or os.environ.get("GITHUB_EVENT_NAME") not in {"push", "workflow_dispatch"}):
        raise SystemExit("README writes require a main release workflow")

    base = f"/repos/{repo}"
    release = api("GET", f"{base}/releases/tags/{tag}", token)
    if release["draft"] or release["tag_name"] != tag or not release["published_at"]:
        raise SystemExit(f"{tag} has not been published")
    if args.write:
        if f'<!-- actions-run:{os.environ["GITHUB_RUN_ID"]} -->' not in (release.get("body") or ""):
            raise SystemExit("Release belongs to a different workflow run")
        ref = api("GET", f"{base}/git/ref/tags/{tag}", token)
        if ref["object"]["sha"] != os.environ["GITHUB_SHA"]:
            raise SystemExit("Release tag differs from the workflow source")
        # Read main at update time. The file SHA prevents overwriting a concurrent edit.
        current = api("GET", f"{base}/contents/README.md?ref=main", token)
        original = base64.b64decode(current["content"]).decode("utf-8")
    else:
        original = Path("README.md").read_text(encoding="utf-8")

    start, end = "<!-- installer-downloads:start -->", "<!-- installer-downloads:end -->"
    if original.count(start) != 1 or original.count(end) != 1:
        raise SystemExit("Expected one marked README download section")
    before, rest = original.split(start)
    block, after = rest.split(end)
    title = r"^### Download Content Creator Pro v(\d+\.\d+\.\d+) installer for your computer$"
    previous, = re.findall(title, block, re.MULTILINE)
    if tuple(map(int, previous.split("."))) > tuple(map(int, args.version.split("."))):
        raise SystemExit("README already points to a newer release")
    block = block.replace(f"Content Creator Pro v{previous} ", f"Content Creator Pro {tag} ", 1)
    names = json.loads(Path(__file__).with_name("installer_names.json").read_text())
    assets = {a["name"]: a for a in release["assets"] if a["state"] == "uploaded" and a["size"] > 0}
    for label, kind in (("windows-exe", "exe"), ("windows-msi", "msi"),
                        ("ubuntu-deb", "deb"), ("mac-dmg", "dmg")):
        name = names[kind].format(version=args.version)
        url = f"https://github.com/{repo}/releases/download/{tag}/{name}"
        if assets.get(name, {}).get("browser_download_url") != url:
            raise SystemExit(f"Missing or unexpected published asset: {name}")
        block, count = re.subn(rf"^\[{label}\]: .+$", f"[{label}]: {url}", block, flags=re.MULTILINE)
        if count != 1 or f"][{label}]" not in block:
            raise SystemExit(f"Missing or ambiguous README link: {label}")
    updated = before + start + block + end + after
    if not args.write:
        print(block)
    elif updated == original:
        print(f"README already links to {tag}")
    else:
        result = api("PUT", f"{base}/contents/README.md", token, {
            "message": f"Refresh Content Creator Pro downloads for {tag}",
            "branch": "main", "sha": current["sha"],
            "content": base64.b64encode(updated.encode("utf-8")).decode("ascii"),
        })
        print(f"Updated README for {tag}: {result['commit']['html_url']}")
