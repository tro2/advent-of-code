#!/usr/bin/env bash
set -euo pipefail

day=${1:?usage: new-day <day-number>}
dd=$(printf '%02d' "$((10#$day))")
root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
template="$root/template"
dest="$root/day$dd"

if [[ -e $dest ]]; then
  echo "error: $dest already exists" >&2
  exit 1
fi

cp -R "$template" "$dest"
mv "$dest/Cargo.toml.template" "$dest/Cargo.toml"

find "$dest" -type f -print0 | while IFS= read -r -d '' f; do
  perl -pi -e "s/\{\{DAY\}\}/day$dd/g" -- "$f"
done

echo "created $dest"
