#!/bin/sh
# Prints the version from Cargo.toml. On a tag build (GITHUB_REF_TYPE=tag) it fails
# unless the tag is exactly v<version>, so a release never ships a binary with another number.
#   v=$(sh .github/scripts/version.sh)
set -eu
cd "$(dirname "$0")/../.."
version=$(sed -n 's/^version *= *"\(.*\)"/\1/p' Cargo.toml | head -1)
[ -n "$version" ] || { echo "no version in Cargo.toml" >&2; exit 1; }
if [ "${GITHUB_REF_TYPE:-}" = tag ] && [ "v$version" != "${GITHUB_REF_NAME:-}" ]; then
  echo "Tag ${GITHUB_REF_NAME:-} does not match version = \"$version\" in Cargo.toml" >&2
  exit 1
fi
echo "$version"
