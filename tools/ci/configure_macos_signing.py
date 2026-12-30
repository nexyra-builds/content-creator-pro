#!/usr/bin/env python3
"""CC-19/24: temporary runner keychain; signing passwords never enter logs."""
import argparse
import base64
import os
from pathlib import Path
import re
import secrets
import subprocess


def command(*args):
    result = subprocess.run(args, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    if result.returncode:
        # Do not format CompletedProcess/CalledProcessError: their command lines
        # contain certificate or app-specific passwords in the provisioning step.
        raise RuntimeError(f"{Path(args[0]).name} signing setup failed (exit {result.returncode})")
    return result.stdout


def configure(cleanup, preview=False):
    temporary = Path(os.environ["RUNNER_TEMP"])
    keychain = temporary / "ccpro-signing.keychain-db"
    if cleanup:
        if keychain.exists():
            command("security", "delete-keychain", str(keychain))
        return
    names = ("MACOS_SIGNING_P12_BASE64", "MACOS_SIGNING_PASSWORD", "APPLE_TEAM_ID")
    if not preview:
        names += ("APPLE_ID", "APPLE_APP_PASSWORD")
    values = {name: os.environ.get(name, "") for name in names}
    if not any(values.values()):
        print("No Apple signing credentials configured; building an ad-hoc preview.")
        return
    if not all(values.values()):
        raise RuntimeError("Missing Apple signing secrets: " + ", ".join(k for k, v in values.items() if not v))
    password = secrets.token_hex(32)
    p12 = temporary / "ccpro-signing.p12"
    p12.write_bytes(base64.b64decode(values["MACOS_SIGNING_P12_BASE64"], validate=True))
    p12.chmod(0o600)
    try:
        command("security", "create-keychain", "-p", password, str(keychain))
        command("security", "set-keychain-settings", "-lut", "7200", str(keychain))
        command("security", "unlock-keychain", "-p", password, str(keychain))
        command("security", "import", str(p12), "-k", str(keychain), "-P", values["MACOS_SIGNING_PASSWORD"],
                "-T", "/usr/bin/codesign", "-T", "/usr/bin/productbuild", "-T", "/usr/bin/security")
        command("security", "set-key-partition-list", "-S", "apple-tool:,apple:", "-s", "-k", password, str(keychain))
        prior = re.findall(r'"([^"]+)"', command("security", "list-keychains", "-d", "user"))
        command("security", "list-keychains", "-d", "user", "-s", str(keychain), *prior)
        identities = re.findall(r'"(Developer ID Application:[^"]+)"', command("security", "find-identity", "-v", "-p", "codesigning", str(keychain)))
        identities = [value for value in identities if value.endswith("(" + values["APPLE_TEAM_ID"] + ")")]
        if len(identities) != 1:
            raise RuntimeError("Expected one valid Developer ID Application identity for APPLE_TEAM_ID")
        if os.environ.get("VERSION"):
            installers = re.findall(r'"(Developer ID Installer:[^"]+)"',
                                    command("security", "find-identity", "-v", str(keychain)))
            installers = [item for item in installers if item.endswith("(" + values["APPLE_TEAM_ID"] + ")")]
            if len(installers) != 1:
                raise RuntimeError("Include exactly one matching Developer ID Installer in MACOS_SIGNING_P12_BASE64")
            with open(os.environ["GITHUB_ENV"], "a") as env:
                env.write(f"CCPRO_MACOS_INSTALLER_IDENTITY={installers[0]}\n")
        if preview:
            with open(os.environ["GITHUB_ENV"], "a") as env:
                env.write(f"CCPRO_MACOS_SIGN_IDENTITY={identities[0]}\n")
            return
        command("xcrun", "notarytool", "store-credentials", "ccpro-notary", "--keychain", str(keychain),
                "--apple-id", values["APPLE_ID"], "--team-id", values["APPLE_TEAM_ID"],
                "--password", values["APPLE_APP_PASSWORD"])
        with open(os.environ["GITHUB_ENV"], "a") as env:
            env.write(f"CCPRO_MACOS_SIGN_IDENTITY={identities[0]}\nCCPRO_NOTARY_PROFILE=ccpro-notary\nCCPRO_SIGNING_KEYCHAIN={keychain}\n")
        print("Developer ID signing and notarization configured in a temporary runner keychain.")
    finally:
        p12.unlink(missing_ok=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cleanup", action="store_true")
    parser.add_argument("--preview", action="store_true")
    args = parser.parse_args()
    configure(args.cleanup, args.preview)
