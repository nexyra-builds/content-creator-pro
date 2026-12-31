#!/usr/bin/env bash
# One-time publisher setup or rotation on Ubuntu. Never run in Actions.
set +x
set -euo pipefail
umask 077
repo=nexyra-builds/content-creator-pro
environment=snap-store-beta
[[ -t 0 && -z ${GITHUB_ACTIONS:-} ]] || { echo "Run interactively in a local terminal." >&2; exit 1; }
command -v snapcraft >/dev/null || { echo "Install Snapcraft before continuing." >&2; exit 1; }
work=$(mktemp -d /tmp/nexyra-setup.XXXXXXXXXX)
trap 'rm -rf -- "$work"' EXIT
trap 'exit 1' HUP INT TERM

# Use the system CLI if available. The temporary Ubuntu x64 fallback needs no sudo.
if ! command -v gh >/dev/null; then
  [[ $(uname -sm) == 'Linux x86_64' ]] || { echo "Install GitHub CLI first." >&2; exit 1; }
  curl --retry 3 -fsSL https://github.com/cli/cli/releases/download/v2.108.0/gh_2.108.0_linux_amd64.tar.gz -o "$work/gh.tgz"
  (cd "$work" && echo '09e70fd99387e52be0194131aafbac111d3404970ccc0a936f77654bba5f691e  gh.tgz' | sha256sum -c - &&
    tar -xzf gh.tgz --strip-components=2 gh_2.108.0_linux_amd64/bin/gh)
  export PATH="$work:$PATH"
fi
export GH_HOST=github.com
if ! gh auth status --hostname github.com >/dev/null 2>&1; then
  gh auth login --hostname github.com --web --git-protocol ssh --skip-ssh-key
fi

# The first workflow run can create an empty environment before this setup runs.
# Never replace custom reviewer rules or broaden existing access during rotation.
api="repos/$repo/environments"
env_api="$api/$environment"
existing=$(gh api --paginate "$api" --jq '.environments[].name')
if grep -Fxq "$environment" <<< "$existing"; then
  policy=$(gh api "$env_api" --jq 'if .deployment_branch_policy.custom_branch_policies then "custom" elif .deployment_branch_policy == null and (.protection_rules | length) == 0 then "empty" else "protected" end')
  if [[ $policy == protected ]]; then
    echo "Keep existing protections and configure a custom main-only branch policy on $environment first." >&2
    exit 1
  fi
fi
if [[ ${policy:-empty} == empty ]]; then
  gh api --silent --method PUT "$env_api" --input - <<<'{"deployment_branch_policy":{"protected_branches":false,"custom_branch_policies":true}}'
fi
rules=$(gh api --paginate "$env_api/deployment-branch-policies" --jq '.branch_policies[] | .type + ":" + .name')
if [[ -z $rules ]]; then
  gh api --silent --method POST "$env_api/deployment-branch-policies" -f name=main -f type=branch
elif [[ $rules != branch:main ]]; then
  echo "Restrict $environment to the main branch before storing the credential." >&2
  exit 1
fi

unset SNAPCRAFT_STORE_CREDENTIALS
snapcraft export-login --snaps=nexyra --channels=latest/beta \
  --acls=package_access,package_push,package_update,package_release "$work/login"
[[ -s "$work/login" ]]
gh secret set SNAPCRAFT_STORE_CREDENTIALS --repo "$repo" --env "$environment" < "$work/login"
rm -- "$work/login"
echo "Configured nexyra latest/beta for $repo on main."

# Releases published before setup never fired a Store job. Use the same checked
# publisher for initial sync and rotations, including its duplicate/rollback guard.
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
tag=$(GITHUB_REPOSITORY="$repo" python3 -B "$root/tools/ci/update_readme.py" latest --snap-tag)
if [[ -z $tag ]]; then
  echo "No published preview yet. The first successful release will publish automatically."
else
  echo "Syncing latest/beta with $tag via GitHub Actions."
  gh workflow run publish-snap.yml --repo "$repo" --ref main -f release_tag="$tag"
fi
