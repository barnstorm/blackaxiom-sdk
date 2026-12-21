#!/bin/sh
# Clones the BlackAxiom repositories beside this SDK, at the commits in RELEASE-MANIFEST.json.
# A folder that is already there is never changed.
set -eu
godot=no
sigil=no
for option in "$@"; do
  case "$option" in
    --godot) godot=yes ;;
    --sigil) sigil=yes ;;
    *) echo "unknown option: $option" >&2; exit 2 ;;
  esac
done
sdk=$(cd "$(dirname "$0")/.." && pwd)
workspace=$(dirname "$sdk")
# The manifest is generated with one key to a line, the keys of each repository in order: commit, ..., remote.
sed -n '/"repositories"/,$p' "$sdk/RELEASE-MANIFEST.json" | awk -F'"' '
  /"blackaxiom-[a-z]*": \{/ { name = $2 }
  /"commit":/ { commit = $4 }
  /"remote":/ { print name, commit, $4 }' |
while read -r name want remote; do
  if [ "$name" = blackaxiom-godot ] && [ "$godot" != yes ]; then continue; fi
  if [ "$name" = blackaxiom-sigil ] && [ "$sigil" != yes ]; then continue; fi
  folder="$workspace/$name"
  if [ -e "$folder" ]; then
    have=$(git -C "$folder" rev-parse HEAD)
    if [ "$have" = "$want" ]; then echo "$name is there, at the manifest's commit"
    else echo "$name is there, at $have. The manifest names $want. Left as it is."; fi
    continue
  fi
  git clone --quiet "$remote" "$folder" </dev/null
  git -C "$folder" -c advice.detachedHead=false checkout --quiet "$want"
  echo "$name cloned at $want"
done
