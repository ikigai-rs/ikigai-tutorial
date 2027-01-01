#!/usr/bin/env bash
# Regenerate the images of Building ikigai UIs' "One model, many faces", "Security defaults" and "Themes and the contrast floor"
# (ledger #4994), and run axe-core on the pages they show. The one command:
#
#   ./scripts/capture-ui.sh [--out <dir>] [--chrome <path>]
#
# It writes the contact desk's pages as a static site (`crates/ui-faces`, example `site`: the
# kernel's own answers under a visitor's and a staff member's grant), serves that directory on a
# loopback port of its own, and captures it in light, dark and high contrast at 1280 px. The browser is the
# machine's Google Chrome, or the one `--chrome` names. It exits non-zero when a page does not say
# what its chapter says, or when axe finds a violation. Commit what it writes: the images are a
# record of one run. books/ui/src/images/README.md says the same for a reader of the folder.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

source scripts/require-node.sh
require_node

out="$PWD/books/ui/src/images"
chrome=()
while [ $# -gt 0 ]; do
    case "$1" in
        --out) out="$(mkdir -p "$2" && cd "$2" && pwd)"; shift 2 ;;
        --chrome) chrome=(--chrome "$2"); shift 2 ;;
        *) echo "usage: $0 [--out <dir>] [--chrome <path>]" >&2; exit 2 ;;
    esac
done

site="$(mktemp -d)"
trap 'rm -rf "$site"' EXIT
cargo run --locked --quiet -p ui-faces --example site -- "$site"

cd a11y
[ -d node_modules ] || npm ci
node capture-ui.mjs --site "$site" --out "$out" "${chrome[@]}"
