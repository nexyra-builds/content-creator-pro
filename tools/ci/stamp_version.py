"""Apply the release number only to first-party packages in the runner checkout."""
import json
from pathlib import Path
import re
import subprocess
import sys
import tomllib

root = Path(__file__).resolve().parents[2] / "prod"
version = sys.argv[1]
if not re.fullmatch(r"0\.0\.[1-9][0-9]*", version) or int(version.split(".")[2]) > 65535:
    raise ValueError("Invalid installer version")
workspace = root / "Cargo.toml"
spec = tomllib.loads(workspace.read_text())["workspace"]
original = spec["package"]["version"]
names = set()
manifests = [workspace]
for member in spec["members"]:
    for manifest in root.glob(member + "/Cargo.toml"):
        package = tomllib.loads(manifest.read_text())["package"]
        if package["version"] == original:
            manifests.append(manifest)
        elif package["version"] != {"workspace": True}:
            continue  # Independently versioned internal libraries.
        names.add(package["name"])

lock = root / "Cargo.lock"
blocks = lock.read_text().split("[[package]]")
pending = names.copy()
for index, block in enumerate(blocks[1:], 1):
    package = tomllib.loads(block)
    if "source" in package or package["name"] not in names:
        continue
    if package["version"] != original:
        raise ValueError("Workspace lock version mismatch")
    pending.remove(package["name"])
    blocks[index] = block.replace(f'version = "{original}"', f'version = "{version}"', 1)
if pending or not names:
    raise ValueError(f"Missing workspace packages in Cargo.lock: {pending}")
for manifest in manifests:
    text, count = re.subn(rf'(?m)^version = "{re.escape(original)}"$',
                          f'version = "{version}"', manifest.read_text())
    if count != 1:
        raise ValueError(f"Cannot stamp {manifest}")
    manifest.write_text(text, newline="\n")
lock.write_text("[[package]]".join(blocks), newline="\n")
metadata = json.loads(subprocess.check_output(
    ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"], cwd=root))
if {p["name"]: p["version"] for p in metadata["packages"] if p["name"] in names} != dict.fromkeys(names, version):
    raise ValueError("Cargo package versions do not match the candidate")
print(f"Stamped {len(names)} local packages with {version}")
