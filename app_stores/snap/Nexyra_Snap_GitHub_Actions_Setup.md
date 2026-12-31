> **Original setup reference.** The workflow is now installed. Follow the [repository instructions](README.md) for the main-only environment secret and retries. Do not install a second workflow.

# Automatically publish Nexyra release assets to the Snap Store

Prepared December 30, 2026.

## Result

The accompanying `publish-snap.yml` downloads the AMD64 `.snap` asset from a specified GitHub release and runs the same Snapcraft upload command used locally. It publishes to `latest/beta`, subject to Snap Store review. It preserves the package's embedded metadata, including `name: nexyra` and its version.

The workflow has three entry points:

1. Automatically when a GitHub release or prerelease is published.
2. Manually from the Actions tab, with an existing release tag.
3. As a reusable workflow called after an existing build/release job finishes.

It follows the release that triggered the run. It does not scan Git tags for the highest semantic version or continually poll GitHub's moving "latest" release. An intentional manual run or retry for an older tag can publish that older package to beta.

## 1. Create a Snap Store publishing credential

On the Ubuntu machine already authenticated as the publisher of `nexyra`, run this outside your Git repository:

```bash
snapcraft export-login \
  --snaps=nexyra \
  --channels=latest/beta \
  --acls=package_access,package_push,package_update,package_release \
  nexyra-store-credentials.txt
```

This scopes the exported credential to Nexyra and the beta channel. You can add `--expires=<ISO-8601-date-time>` to set a particular expiry; refresh the GitHub secret when the credential expires.

In the GitHub repository, open **Settings → Secrets and variables → Actions → New repository secret**:

- **Name:** `SNAPCRAFT_STORE_CREDENTIALS`
- **Value:** the complete contents of `nexyra-store-credentials.txt`, unchanged.

No additional base64 encoding is needed. Keep the exported credential out of source control and workflow files.

If GitHub CLI is installed and authenticated, the equivalent secret setup is:

```bash
gh secret set SNAPCRAFT_STORE_CREDENTIALS \
  --repo OWNER/REPOSITORY \
  < nexyra-store-credentials.txt
```

Replace `OWNER/REPOSITORY` with the actual Nexyra repository.

## 2. Add the workflow

Copy `publish-snap.yml` into your repository's `.github/workflows/` directory and commit it. Commit it to your default branch before creating future release tags so it is also present in the release commits. The default-branch copy enables manual runs for an already existing release.

The workflow uses an Ubuntu 24.04 GitHub-hosted runner, GitHub CLI, and Snapcraft. It downloads a prebuilt package and therefore does not need a source checkout, a Snapcraft build recipe, or LXD.

GitHub access is read-only (`contents: read`). Snap Store credentials are exposed only to the publishing step.

## 3. Publish a release with the Snap attached

Attach the AMD64 `.snap` to a draft release before publishing that release. The workflow matches `*amd64*.snap`, covering the filenames already used for Nexyra, including:

```text
ubuntu-22.04-and-newer_64-bit-amd64_nexyra-0.0.2.snap
Ubuntu-22.04-and-newer_64-bit-amd64_Snap_Nexyra-0.0.2.snap
```

Each release should have exactly one matching asset. `gh release download --output` writes a single matching asset to the runner's `nexyra.snap`. This local filename does not change the embedded snap name or version.

Publishing the GitHub release runs the workflow when the release event is eligible to trigger Actions. Both regular releases and prereleases are handled by `release: types: [published]`.

The Snap must already contain the new version. Renaming a file or creating a new GitHub tag does not update the version inside the package. Continue generating the Snap in your normal build process.

## 4. If an existing GitHub Actions workflow creates releases

GitHub normally does not trigger another workflow in response to a release created using that workflow's `GITHUB_TOKEN`. In that case, call this reusable workflow directly after the existing release job has finished publishing the release and uploading its assets.

For an existing workflow triggered by a version tag, where the release-producing job is named `release`, add this job under `jobs:`:

```yaml
  publish-snap:
    needs: release
    permissions:
      contents: read
    uses: ./.github/workflows/publish-snap.yml
    with:
      release_tag: ${{ github.ref_name }}
    secrets:
      SNAPCRAFT_STORE_CREDENTIALS: ${{ secrets.SNAPCRAFT_STORE_CREDENTIALS }}
```

Replace `release` with your actual release-producing job ID. If the workflow is not triggered by a version tag, pass the actual created release tag, such as a release-job output, instead of `github.ref_name`.

If your existing release workflow uses a GitHub App token or personal token that already triggers `release: published`, choose one publishing route so the same release is not uploaded twice. Remove the automatic `release:` trigger when you choose to invoke the reusable workflow explicitly for all releases.

## 5. Publish the current release manually

After the workflow is on the default branch, open **Actions → Publish Nexyra Snap → Run workflow**. Select the default branch and enter the actual GitHub release tag, such as `v0.0.2` if that is its name. This also works when the workflow was added after the release was created.

The tag input is the GitHub release's tag, not the `.snap` filename.

## 6. Verify the Store release

After a successful workflow run, check from your Ubuntu machine:

```bash
snapcraft status nexyra
```

Look for the uploaded revision in `latest/beta`. For a fresh installation of a strictly confined build:

```bash
sudo snap install nexyra --channel=latest/beta
```

Snap Store name approval and package review still apply. A Store-side review delay or failure is not resolved by changing the GitHub trigger. If the credential expires, export a replacement and update the repository secret.

This setup targets beta. To change to stable later, update both the upload channel and the credential's allowed channels.

## Validation and limits

The workflow's YAML and embedded shell syntax were checked locally. No repository was modified, no secret was created, and no upload was performed against the user's GitHub or Snap Store accounts. The actual release tag and upstream release-job name must match the repository when installing the workflow.

## Official references

- Snapcraft authentication and exported credentials: https://ubuntu.com/docs/snapcraft/latest/how-to/publishing/authenticate/
- Snapcraft export-login options: https://ubuntu.com/docs/snapcraft/latest/reference/commands/export-login/
- Snapcraft upload: https://ubuntu.com/docs/snapcraft/latest/reference/commands/upload/
- GitHub release events: https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#release
- GitHub CLI release downloads: https://cli.github.com/manual/gh_release_download
- GitHub token workflow-trigger behavior: https://docs.github.com/en/actions/concepts/security/github_token
- Reusable workflows: https://docs.github.com/en/actions/how-tos/reuse-automations/reuse-workflows
- Canonical's documented publishing credential scopes: https://github.com/canonical/action-publish
