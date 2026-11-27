#!/bin/sh
# Builds the .deb, .rpm and Arch packages from the static Linux binary.
#   sh packaging/build-packages.sh VERSION ARCH BINARY [OUTDIR]
# VERSION e.g. 0.2.0, ARCH amd64 or arm64, BINARY the static xhelp built for that ARCH, OUTDIR default dist.
# Uses `nfpm` if it is installed, otherwise its official Docker image.
set -eu
VERSION=${1:?version}; ARCH=${2:?arch amd64|arm64}; BINARY=${3:?binary}; OUT=${4:-dist}
case $ARCH in amd64|arm64) ;; *) echo "unsupported arch: $ARCH (amd64 or arm64)" >&2; exit 1 ;; esac
[ -f "$BINARY" ] || { echo "no binary at $BINARY" >&2; exit 1; }
BINARY=$(cd "$(dirname "$BINARY")" && pwd)/$(basename "$BINARY")
cd "$(dirname "$0")/.."

root=build/pkgroot
rm -rf "$root"; mkdir -p "$root" "$OUT"
cp "$BINARY" "$root/xhelp"; chmod 0755 "$root/xhelp"
cp README.md LICENSE "$root/"

export VERSION ARCH
for fmt in deb rpm archlinux; do
  if command -v nfpm >/dev/null 2>&1; then
    nfpm package -p "$fmt" -f packaging/nfpm.yaml -t "$OUT/"
  elif command -v docker >/dev/null 2>&1; then
    docker run --rm -u "$(id -u):$(id -g)" -e VERSION -e ARCH -v "$PWD":/work -w /work \
      goreleaser/nfpm:v2.48.0 package -p "$fmt" -f packaging/nfpm.yaml -t "$OUT/"
  else
    echo "need nfpm or docker (https://nfpm.goreleaser.com)" >&2
    exit 1
  fi
done
ls -l "$OUT"
