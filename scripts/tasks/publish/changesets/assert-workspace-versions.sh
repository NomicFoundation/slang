#!/bin/bash

set -euo pipefail

#
# Fail unless the Cargo workspace is at the given version: its '[workspace.package]' version,
# and the version of each internal crate in its '[workspace.dependencies]'.
#
# Usage:
#   assert-workspace-versions.sh <version>
#

if [[ $# -ne 1 ]]; then
  echo >&2 "Usage: $(basename "${BASH_SOURCE[0]}") <version>"
  exit 1
fi

cd "${REPO_ROOT:?}"

python3 - "$1" << 'EOF'
import sys, tomllib

expected = sys.argv[1]

def assert_version(name, version):
    if version != expected:
        sys.exit(f"Expected {name} to be '{expected}', but found '{version}'.")

workspace = tomllib.load(open("Cargo.toml", "rb"))["workspace"]
assert_version("the '[workspace.package]' version", workspace["package"]["version"])

for name, dependency in workspace["dependencies"].items():
    if "path" in dependency:
        assert_version(f"the '[workspace.dependencies]' version of '{name}'", dependency.get("version"))

print(f"All internal versions are '{expected}'.")
EOF
