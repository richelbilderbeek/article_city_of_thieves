#!/bin/bash
#
# Get the changes of a version from docs/changes.md
#
# Usage:
#
#   ./scripts/get_changes.sh v1.1

version="$1"

if [[ ! "$version" =~ ^v[0-9]+(\.[0-9]+)+$ ]]; then
  echo "ERROR: give a version, such as 'v1.1'" >&2
  exit 1
fi

cd "$(dirname "$0")/.." || exit 42

changes=$(awk -v heading="## $version" '
  /^## / { is_version = ($0 == heading); next }
  is_version
' docs/changes.md)

if [[ -z "$changes" ]]; then
  echo "ERROR: docs/changes.md does not describe version '$version'" >&2
  exit 1
fi

echo "$changes" | sed '/./,$!d'
