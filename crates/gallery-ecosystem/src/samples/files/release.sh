#!/usr/bin/env bash
# Builds a release, tags it and prints the checksum.
set -euo pipefail

version="${1:?usage: release.sh <version>}"
target="${TARGET:-x86_64-unknown-linux-gnu}"
out="dist/calc-${version}-${target}.tar.gz"

if [[ -n "$(git status --porcelain)" ]]; then
    echo "the working tree is dirty" >&2
    exit 1
fi

cargo build --release --target "$target"
mkdir -p dist
tar -czf "$out" -C "target/${target}/release" calc

git tag -a "v${version}" -m "calc ${version}"
for file in dist/*.tar.gz; do
    sha256sum "$file"
done
echo "built $out"
