# Content Creator Pro on the Snap Store

Each successful [main installer run](../../.github/workflows/installers.yml) calls
[Publish Nexyra Snap](../../.github/workflows/publish-snap.yml) after the GitHub
release is public. It sends the same strictly confined AMD64 package to
`nexyra` on `latest/beta`. Stable and candidate stay unchanged.

## Set up or rotate credentials

From the repository root on Ubuntu, run this command in a private terminal
with Snapcraft installed.

```bash
bash app_stores/snap/setup-credentials.sh
```

Sign in with a GitHub administrator account for `nexyra-builds/content-creator-pro`
and the Ubuntu One account that can publish `nexyra`. On Ubuntu x64 the helper
can download a checksum-verified temporary GitHub CLI if needed.

The helper restricts the GitHub environment `snap-store-beta` to the `main` branch.
It exports a Snapcraft login limited to `nexyra` and `latest/beta`, sends it to
the environment secret `SNAPCRAFT_STORE_CREDENTIALS` through standard input and
removes the private temporary directory on exit. Only the upload step uses the
secret. Keep credentials out of Git, logs and chat. Repeat setup before expiry
or after revocation.

## Recover a failed upload

Open [Publish Nexyra Snap](https://github.com/nexyra-builds/content-creator-pro/actions/workflows/publish-snap.yml),
choose **Run workflow** on **main**, and enter the published tag, for example
`v0.0.3`. You can also rerun just the failed job in the installer workflow.
Check pending Store reviews before retrying an interrupted upload.

The workflow checks the tag, release manifest, asset digest and embedded metadata.
It skips an identical live beta and blocks rollbacks or different bytes under the
same version. A Store failure leaves the GitHub release available.

Check the version and revision with `snapcraft status nexyra`. After Store approval,
install with `sudo snap install nexyra --channel=latest/beta`.

[Snapcraft authentication](https://ubuntu.com/docs/snapcraft/latest/how-to/publishing/authenticate/) ·
[GitHub environment secrets](https://docs.github.com/en/actions/how-tos/write-workflows/choose-what-workflows-do/use-secrets) ·
[GitHub workflow triggers](https://docs.github.com/en/actions/concepts/security/github_token)
