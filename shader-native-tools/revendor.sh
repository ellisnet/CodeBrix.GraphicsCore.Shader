#!/usr/bin/env bash
# Regenerates vendor/ from Cargo.lock (../MAINTAINER-README.txt, VENDORED CRATES).
#
#   ./revendor.sh             crates come from crates.io (network)
#   ./revendor.sh --offline   crates come only from this user's cargo cache
#
# cargo checks every crate against the checksum in Cargo.lock. The work is done in a scratch copy
# outside this tree, because cargo reads .cargo/config.toml from every parent folder and the one
# here replaces crates.io with vendor/ itself. The old folder is kept as vendor.old/: remove it,
# and the scratch folder whose path is printed, once the build and the tests pass.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
cd "$here"
offline=()
case "${1:-}" in
    "") ;;
    --offline) offline=(--offline) ;;
    *) echo "usage: ./revendor.sh [--offline]" >&2; exit 2 ;;
esac
[[ ! -e vendor.old ]] || { echo "vendor.old/ exists: remove it first" >&2; exit 1; }

scratch=$(mktemp -d -t shader-revendor.XXXXXX)
cp -r Cargo.toml Cargo.lock crates "$scratch/"
(cd "$scratch" && cargo vendor "${offline[@]}" --locked --versioned-dirs vendor > /dev/null)
[[ ! -e vendor ]] || mv vendor vendor.old
mv "$scratch/vendor" vendor
if [[ -e vendor.old ]]; then
    echo "changed crates (< old, > new):"
    diff <(ls vendor.old) <(ls vendor) || true
fi
echo "scratch folder: $scratch"
echo "next: licenses/compose-license.sh, THIRD-PARTY-NOTICES.txt, the builds and the tests, and"
echo "git status --porcelain --ignored shader-native-tools/vendor (nothing may be ignored)"
