#!/bin/sh
# Clones the BlackAxiom repositories beside this SDK, at the commits in RELEASE-MANIFEST.json.
# A folder that is already there is never changed.
set -eu
sdk=$(cd "$(dirname "$0")/.." && pwd)
workspace=$(dirname "$sdk")
# The manifest is generated with one key to a line, the keys of each repository in order: commit, ..., remote.
sed -n '/"repositories"/,$p' "$sdk/RELEASE-MANIFEST.json" | awk -F'"' '
  /"blackaxiom-[a-z]*": \{/ { name = $2 }
  /"commit":/ { commit = $4 }
  /"remote":/ { print name, commit, $4 }' |
while read -r name want remote; do
  if [ "$name" = blackaxiom-godot ] && [ "${1:-}" != --godot ]; then continue; fi
  folder="$workspace/$name"
  if [ -e "$folder" ]; then
    prefix=$(git -C "$folder" rev-parse --show-prefix)
    if [ -n "$prefix" ]; then
      echo "$folder is not a Git checkout root. Left untouched. Use a fresh workspace." >&2
      exit 1
    fi
    have=$(git -C "$folder" rev-parse HEAD)
    if [ "$have" != "$want" ]; then
      echo "$name is at $have. Expected $want. Left untouched. Use a fresh workspace." >&2
      exit 1
    fi
    changes=$(git -C "$folder" status --porcelain)
    if [ -n "$changes" ]; then
      echo "$name has local changes. Left untouched. Use a fresh workspace." >&2
      exit 1
    fi
    echo "$name is there, at the manifest's commit"
    continue
  fi
  git clone --quiet "$remote" "$folder" </dev/null
  git -C "$folder" -c advice.detachedHead=false checkout --quiet "$want"
  echo "$name cloned at $want"
done
