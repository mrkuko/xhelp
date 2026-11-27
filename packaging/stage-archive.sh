#!/bin/sh
# Lays out the files of a release archive (tar.gz / zip) in a directory.
#   sh packaging/stage-archive.sh DIR BINARY
# Copies the binary and LICENSE, puts the images the README shows into DIR/Images/ and writes a
# README.md whose image links point there (docs/X -> ./Images/X).
# Fails if a relative link in the staged README points to a missing file.
set -eu
dest=${1:?dir}; bin=${2:?binary}
case $bin in /*) ;; *) bin=$PWD/$bin ;; esac
cd "$(dirname "$0")/.."

mkdir -p "$dest/Images"
cp "$bin" LICENSE "$dest/"

# only the images the README actually uses
for f in $(grep -oE '(src="|\]\()docs/[A-Za-z0-9._-]+' README.md | sed -E 's/^(src="|\]\()//' | sort -u); do
  cp "$f" "$dest/Images/"
done
sed -E -e 's#src="docs/#src="./Images/#g' -e 's#\]\(docs/#](./Images/#g' README.md > "$dest/README.md"

missing=0
for p in $(grep -oE '(\]\(|src=")[^)" ]+' "$dest/README.md" | sed -E 's/^(\]\(|src=")//' | grep -v '^https\?:' | grep -v '^#'); do
  [ -e "$dest/$p" ] || { echo "stage-archive: broken link in README: $p" >&2; missing=1; }
done
[ "$missing" = 0 ] || exit 1
