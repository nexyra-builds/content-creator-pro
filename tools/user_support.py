"""Update the desktop's embedded GitHub reporting credential from yoken."""

from pathlib import Path
import re


root = Path(__file__).resolve().parents[1]
try:
    with (root / "yoken").open("rb") as source:
        token = source.read(513).strip()
except OSError:
    raise SystemExit("Cannot read yoken from the repository root.") from None
if not 1 <= len(token) <= 512 or not all(
    byte in b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_-"
    for byte in token
):
    raise SystemExit("yoken must contain one GitHub credential.")

# CC-55. Zero padding makes every block five letters. The public shifts
# distribute both base-26 digits across A–Z. This format is reversible.
letters = []
for i, byte in enumerate(token.ljust((len(token) + 4) // 5 * 5, b"\0")):
    high, low = divmod(byte, 26)
    letters.append(chr(ord("A") + (high + 7 * i + 9) % 26))
    letters.append(chr(ord("A") + (low + 11 * i + 3) % 26))
grouped = "-".join("".join(letters[i:i + 5]) for i in range(0, len(letters), 5))

source = root / "prod/apps/creator-desktop/src/main.rs"
code, count = re.subn(
    rb'^const GITHUB_REPORT_GROUPS: &str = "[A-Z-]*";$',
    f'const GITHUB_REPORT_GROUPS: &str = "{grouped}";'.encode("ascii"),
    source.read_bytes(),
    flags=re.MULTILINE,
)
if count != 1:
    raise SystemExit("Could not locate the embedded reporting credential.")
source.write_bytes(code)
print("Updated the grouped credential in prod/apps/creator-desktop/src/main.rs.")
