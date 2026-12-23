#!/bin/bash

set -euo pipefail

#
# Print the version of the repository's latest GitHub release, taken from its 'v1.2.3' tag.
#
# Anyone who can create a release chooses its tag, so anything that is not 'v' followed by
# a semver version fails here, instead of reaching the tasks that interpolate the result.
#

cd "${REPO_ROOT:?}"

tag="$(gh api 'repos/{owner}/{repo}/releases/latest' --jq '.tag_name')"

if [[ ! "${tag}" =~ ^v[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?(\+[0-9A-Za-z.-]+)?$ ]]; then
  echo >&2 "Expected the latest release tag to be 'v' followed by a semver version, but found: '${tag}'"
  exit 1
fi

echo "${tag#v}"
