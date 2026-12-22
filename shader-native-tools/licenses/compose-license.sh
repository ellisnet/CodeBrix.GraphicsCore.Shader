#!/usr/bin/env bash
# Composes LICENSE-CodeBrixGraphicsCoreShader.txt, the licence text shipped beside the native
# library on every platform.
#
#   ./compose-license.sh           writes it (after a change of crates or Rust toolchain)
#   ./compose-license.sh --check   fails if the committed file is not what would be written
#
# The crates are the ones cargo says are linked into the library on the shipped platforms (normal
# dependencies without procedural macros); each licence text is the one the crate publishes, from
# vendor/. A crate under a licence this script does not know stops it: decide, then add it here
# and to THIRD-PARTY-NOTICES.txt.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
license="$here/LICENSE-CodeBrixGraphicsCoreShader.txt"
targets="x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu riscv64gc-unknown-linux-gnu
    aarch64-apple-darwin x86_64-apple-darwin x86_64-pc-windows-msvc aarch64-pc-windows-msvc"
case "${1:-}" in
    "") ;;
    --check)
        composed=$(mktemp)
        trap 'rm -f "$composed"' EXIT
        ;;
    *) echo "usage: ./compose-license.sh [--check]" >&2; exit 2 ;;
esac
line=$(printf '=%.0s' {1..80})

heading() { printf '\n%s\n%s\n%s\n\n' "$line" "$1" "$line"; }

compose() {
cat <<EOF
$line
LICENSE-CodeBrixGraphicsCoreShader.txt - the licences of everything in the native
library codebrix_graphicscore_shader
$line

The library is built from three kinds of source, whose licences follow:

  PART 1  CodeBrix.GraphicsCore.Shader's own code - Apache-2.0
  PART 2  the third-party Rust crates linked into it, each with the licence it is
          used under
  PART 3  the Rust standard library
EOF

heading "PART 1 - CodeBrix.GraphicsCore.Shader (Apache-2.0; the repository's LICENSE)"
printf 'Copyright (c) 2026 Jeremy Ellis and contributors\n\n'
cat "$root/../LICENSE"

heading "PART 2 - third-party crates"
cd "$root"
for target in $targets; do
    cargo tree --offline --locked --package codebrix-graphicscore-shader --target "$target" \
        -e normal,no-proc-macro --prefix none -f '{p}'
done | sed -e 's/ (.*//' -e 's/ v/ /' | LC_ALL=C sort -u | while read -r name version; do
    [[ $name == codebrix-graphicscore-shader ]] && continue
    crate="vendor/$name-$version"
    declared=$(sed -n '/^\[package\]/,/^\[/s/^license = "\(.*\)"$/\1/p' "$crate/Cargo.toml")
    file=""
    case "$declared" in
        "MIT") used="MIT"; file=$(ls "$crate"/LICENSE* | head -n 1) ;;
        "Zlib") used="Zlib"; file="$crate/LICENSE" ;;
        "Apache-2.0") used="Apache-2.0" ;;
        *MIT*) used="MIT"; file=$(ls "$crate"/LICENSE[-.]MIT) ;;
        *) echo "compose-license.sh: $name $version: unknown licence '$declared'" >&2; exit 1 ;;
    esac
    printf -- '--------------------------------------------------------------------------------\n'
    printf '%s %s\n' "$name" "$version"
    if [[ $used == "$declared" ]]; then
        printf 'Licence: %s\n' "$used"
    else
        printf 'Licence: %s, used under %s\n' "$declared" "$used"
    fi
    if [[ -n $file ]]; then
        printf '\n'
        cat "$file"
        printf '\n'
    else
        printf 'The text of the Apache License 2.0 is in PART 1.\n\n'
    fi
done

heading "PART 3 - the Rust standard library"
cat <<EOF
Copyright The Rust Project Developers (see https://thanks.rust-lang.org)
Licence: Apache-2.0 OR MIT, used under Apache-2.0, whose text is in PART 1.

It includes the crates addr2line, adler2, cfg-if, gimli, hashbrown, libc, miniz_oxide,
object and rustc-demangle and the compiler's built-in functions (compiler-builtins, with
parts of LLVM under Apache-2.0 WITH LLVM-exception), all used under Apache-2.0; memchr,
used under MIT; on Windows also windows-link, used under Apache-2.0; and tables made
from the Unicode Character Database, under Unicode-3.0.

--------------------------------------------------------------------------------
memchr

EOF
cat "$here/texts/memchr-MIT.txt"
printf '\n--------------------------------------------------------------------------------\n'
printf 'Unicode data tables\n\n'
cat "$here/texts/Unicode-3.0.txt"
}

if [[ ${1:-} == --check ]]; then
    compose > "$composed"
    cmp -s "$composed" "$license" || {
        echo "compose-license.sh: licenses/${license##*/} is out of date: run ./compose-license.sh" >&2
        exit 1
    }
else
    compose > "$license.new"
    mv "$license.new" "$license"
    echo "wrote licenses/${license##*/}"
fi
