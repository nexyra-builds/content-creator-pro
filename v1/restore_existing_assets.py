"""Restore the two original, unchanged UI fonts from the user's CC-56 archive.

Usage (from the extracted Content-Creator-Pro-Rust directory):
    python3 restore_existing_assets.py /path/to/"Nexyra-CC56-Font-Steps-Source(2).zip"

This utility contains no font data and changes no Rust logic.
"""
from __future__ import annotations
import hashlib
import os
from pathlib import Path
import sys
import tempfile
import zipfile

PROJECT = "Content-Creator-Pro-Rust"
ASSETS = {
    "assets/brand/concept-04/type/Montserrat-Medium.otf": "956632cfc12cba5ab0c1f12b7a21cad4bf2c9aed759f4207ea252d0066cea5d6",
    "assets/brand/concept-04/type/nexyra-sans-medium.woff2": "f82a3e6f91bf1d02e43ced60d82edaea474d9449cf41470398344335c7ea50b5",
}


def main() -> None:
    if len(sys.argv) != 2:
        raise SystemExit("Usage: python3 restore_existing_assets.py <original CC-56 source ZIP>")
    root = Path(__file__).resolve().parent
    if not (root / "Cargo.toml").is_file():
        raise SystemExit("Run this utility from the extracted Rust project root.")
    source = Path(sys.argv[1]).expanduser().resolve()
    if not source.is_file():
        raise SystemExit(f"Original user-owned source ZIP does not exist: {source}")
    with zipfile.ZipFile(source) as archive:
        for rel, digest in ASSETS.items():
            item = f"{PROJECT}/{rel}"
            try:
                data = archive.read(item)
            except KeyError:
                raise SystemExit(f"Missing original asset: {item}")
            checksum = hashlib.sha256(data).hexdigest()
            if digest and checksum != digest:
                raise SystemExit(f"Original asset checksum mismatch: {item}")
            dest = root / rel
            if dest.is_symlink() or (dest.exists() and not dest.is_file()):
                raise SystemExit(f"Unsafe destination: {dest}")
            if dest.exists():
                if hashlib.sha256(dest.read_bytes()).hexdigest() != checksum:
                    raise SystemExit(f"Existing asset differs; refusing overwrite: {dest}")
                print(f"Verified existing: {rel}")
                continue
            dest.parent.mkdir(parents=True, exist_ok=True)
            with tempfile.NamedTemporaryFile(dir=dest.parent, prefix=".nexyra-asset-", delete=False) as f:
                temp_path = Path(f.name)
                try:
                    f.write(data)
                    f.flush()
                    os.fsync(f.fileno())
                except Exception:
                    temp_path.unlink(missing_ok=True)
                    raise
            try:
                os.replace(temp_path, dest)
            finally:
                temp_path.unlink(missing_ok=True)
            print(f"Restored original user-owned asset: {rel}")
    print("All two pre-existing assets verified. No new font files were generated.")


if __name__ == "__main__":
    main()
