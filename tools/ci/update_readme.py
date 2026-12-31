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
    parser.add_argument("version", help="Numeric preview version or 'latest' to reconcile main")
    output = parser.add_mutually_exclusive_group()
    output.add_argument("--write", action="store_true", help="Commit the update to main in Actions")
    output.add_argument("--snap-tag", action="store_true", help="Print the verified preview tag for Snap setup")
    args = parser.parse_args()
    reconcile = args.version == "latest"
    if not reconcile and not re.fullmatch(r"0\.0\.[0-9]+", args.version):
        raise SystemExit("Expected a numeric preview version")
    repo = os.environ.get("GITHUB_REPOSITORY", "nexyra-builds/content-creator-pro")
    token = os.environ.get("GH_TOKEN", "")
    if args.write and (not token or os.environ.get("GITHUB_REF") != "refs/heads/main"
                       or os.environ.get("GITHUB_EVENT_NAME") not in {"push", "workflow_dispatch"}):
        raise SystemExit("README writes require a main release workflow")

    base = f"/repos/{repo}"
    if reconcile:
        # GitHub's /releases/latest excludes prereleases. Ignore drafts, unbuilt
        # tags and releases outside the numbered preview publisher.
        page = 1
        release = None
        latest_patch = -1
        while True:
            batch = api("GET", f"{base}/releases?per_page=100&page={page}", token)
            for item in batch:
                version = re.fullmatch(r"v0\.0\.([0-9]+)", item["tag_name"])
                if (not version or item["draft"] or not item["published_at"]
                        or not re.search(r"<!-- actions-run:[0-9]+ -->", item.get("body") or "")):
                    continue
                patch = int(version[1])
                if patch > latest_patch:
                    latest_patch = patch
                    release = item
            if len(batch) < 100:
                break
            page += 1
        if release is None:
            if not args.snap_tag:
                print("No published installer preview yet.")
            raise SystemExit(0)
        args.version = release["tag_name"][1:]
    else:
        release = api("GET", f"{base}/releases/tags/v{args.version}", token)
    tag = "v" + args.version
    if release["draft"] or release["tag_name"] != tag or not release["published_at"]:
        raise SystemExit(f"{tag} has not been published")
    if args.write or reconcile or args.snap_tag:
        if args.write and not reconcile and f'<!-- actions-run:{os.environ["GITHUB_RUN_ID"]} -->' not in (release.get("body") or ""):
            raise SystemExit("Release belongs to a different workflow run")
        ref = api("GET", f"{base}/git/ref/tags/{tag}", token)
        source = os.environ["GITHUB_SHA"] if args.write and not reconcile else release["target_commitish"]
        if ref["object"]["type"] != "commit" or ref["object"]["sha"] != source:
            raise SystemExit("Release tag differs from the published source")
    names = json.loads(Path(__file__).with_name("installer_names.json").read_text())
    assets = {a["name"]: a for a in release["assets"] if a["state"] == "uploaded" and a["size"] > 0}
    if args.snap_tag:
        if names["snap"].format(version=args.version) not in assets or "release-manifest.json" not in assets:
            raise SystemExit(f"Missing Snap or release manifest for {tag}")
        print(tag)
        raise SystemExit(0)
    if args.write:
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
        print("README already points to a newer release. Leaving it unchanged.")
        raise SystemExit(0)
    block = block.replace(f"Content Creator Pro v{previous} ", f"Content Creator Pro {tag} ", 1)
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
