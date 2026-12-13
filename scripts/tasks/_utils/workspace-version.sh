#!/bin/bash

set -euo pipefail

#
# Print the version of the root Cargo workspace, which every crate and package in this repository is released under.
#

cd "${REPO_ROOT:?}"

python3 -c 'import tomllib; print(tomllib.load(open("Cargo.toml", "rb"))["workspace"]["package"]["version"])'
