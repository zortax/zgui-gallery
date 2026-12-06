#!/usr/bin/env bash
# Builds or serves the gallery for a browser with Trunk.
#   scripts/web.sh serve      build the `web` profile and serve it on http://127.0.0.1:8140
#   scripts/web.sh build      build into dist/
# Any other arguments go to trunk.
#
# The tree-sitter grammars are C. `wasm32-unknown-unknown` has no C library, and the
# `tree-sitter-language` crate ships the headers the grammars include. Some grammar crates do not
# add them to their own include path, so this script adds them for every C file of the build.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v trunk >/dev/null || { echo "install trunk: cargo install trunk --locked" >&2; exit 1; }

headers=$(cargo metadata --format-version 1 --filter-platform wasm32-unknown-unknown \
  | python3 -c 'import json, os, sys
packages = json.load(sys.stdin)["packages"]
print(os.path.join(os.path.dirname(next(p["manifest_path"] for p in packages if p["name"] == "tree-sitter-language")), "wasm", "include"))')
[ -d "$headers" ] || { echo "no wasm headers at $headers" >&2; exit 1; }
export CFLAGS_wasm32_unknown_unknown="-I$headers ${CFLAGS_wasm32_unknown_unknown:-}"

exec trunk "${@:-serve}"
