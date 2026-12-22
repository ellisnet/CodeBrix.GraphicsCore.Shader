#!/usr/bin/env bash
# ==============================================================================================
# build-common.sh - shared machinery of the macOS builds. Sourced by build-osx-arm64.sh and
# build-osx-x64.sh; not run directly.
# ==============================================================================================
#
# Builds libcodebrix_graphicscore_shader.dylib from this repository alone: our crate in ../crates/,
# every third-party crate in ../vendor/ (cargo runs offline), the pins in ../linux/pins.env. Then
# it checks the library, writes .provenance.txt and - only when every check ran and passed - puts
# the library, its licence text and .provenance.txt into the platform package's project.
#
# NEEDS (checked, named, never installed):
#   * the Xcode Command Line Tools:   xcode-select --install
#     (cc, otool, nm, lipo, dsymutil, dwarfdump, strip, codesign, shasum, xcrun)
#   * rustup (https://rustup.rs) with the toolchain of ../linux/pins.env, at least as new as
#     ../Cargo.toml's rust-version, and both targets:
#         rustup update stable
#         rustup target add aarch64-apple-darwin x86_64-apple-darwin --toolchain stable
#
# macOS's own /bin/bash 3.2 runs these scripts: no newer bash feature is used.
# ==============================================================================================
set -euo pipefail
trap 'rc=$?; echo "ERROR: the macOS build failed (exit $rc) at line $LINENO: $BASH_COMMAND" >&2' ERR

[ "$(uname -s)" = "Darwin" ] || { echo "ERROR: run this on macOS." >&2; exit 1; }

# pwd -P: cargo hands rustc the physical path, and --remap-path-prefix has to match it.
TOOLS_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
REPO_DIR="$(cd "$TOOLS_DIR/.." && pwd -P)"
# shellcheck source=../linux/pins.env
. "$TOOLS_DIR/linux/pins.env"

LIBRARY="lib$LIBRARY_BASE_NAME.dylib"
INSTALL_NAME="@rpath/$LIBRARY"

GATE_FAILED=0
gate_pass() { echo "  [ok] $1"; }
gate_fail() { echo "  [FAIL] $1"; GATE_FAILED=1; }
stop() { echo "ERROR: $1" >&2; exit 1; }
first_line() { sed -n '1p'; }

check_prerequisites() {
    local triple="$1" tool have want
    for tool in cc otool nm lipo dsymutil dwarfdump strip codesign shasum xcrun; do
        command -v "$tool" > /dev/null 2>&1 \
            || stop "$tool is missing. Install the Xcode Command Line Tools:   xcode-select --install"
    done
    command -v rustup > /dev/null 2>&1 || stop "rustup is missing. Install it from https://rustup.rs and open a new terminal."
    rustup run "$RUST_TOOLCHAIN" rustc --version > /dev/null 2>&1 \
        || stop "the Rust toolchain is missing:   rustup toolchain install $RUST_TOOLCHAIN"
    have="$(rustup run "$RUST_TOOLCHAIN" rustc --version | awk '{print $2}')"
    want="$(sed -n 's/^rust-version = "\(.*\)"$/\1/p' "$TOOLS_DIR/Cargo.toml")"
    awk -v have="$have" -v want="$want" 'BEGIN {
            split(have, h, "."); split(want, w, ".")
            exit !(h[1] + 0 > w[1] + 0 || (h[1] == w[1] && h[2] + 0 >= w[2] + 0)) }' \
        || stop "rustc $have is older than $want, which ../Cargo.toml asks for:   rustup update $RUST_TOOLCHAIN"
    rustup target list --installed --toolchain "$RUST_TOOLCHAIN" | grep -x "$triple" > /dev/null \
        || stop "the Rust target is missing:   rustup target add $triple --toolchain $RUST_TOOLCHAIN"
}

tree_hash() {
    ( cd "$TOOLS_DIR" && find "$@" -type f ! -name .DS_Store -print0 | LC_ALL=C sort -z \
        | xargs -0 shasum -a 256 | shasum -a 256 | cut -d' ' -f1 )
}

# ----------------------------------------------------------------------------------------------
# The checks.   $1 the finished library   $2 architecture   $3 output folder   $4 can run (yes | no)
# ----------------------------------------------------------------------------------------------
verify_library() {
    local dylib="$1" arch="$2" output="$3" can_run="$4"
    local text declared exported dependency path

    text="$(lipo -info "$dylib" 2>&1)"
    case "$text" in
        *"Non-fat file"*"is architecture: $arch"*) gate_pass "one architecture: $arch" ;;
        *) gate_fail "lipo says: $text (expected a thin $arch file)" ;;
    esac

    declared="$(grep -oE 'cbshader_[a-z_]+\(' "$TOOLS_DIR/$HEADER" | tr -d '(' | LC_ALL=C sort -u)"
    exported="$(nm -gU "$dylib" | awk '{print $NF}' | sed 's/^_//' | LC_ALL=C sort -u)"
    if [ -n "$exported" ] && [ "$declared" = "$exported" ]; then gate_pass "the exports are the functions of the header"
    else gate_fail "the exports differ from the header:"; diff <(echo "$declared") <(echo "$exported") || true; fi

    text="$(otool -D "$dylib" | sed -n '2p')"
    if [ "$text" = "$INSTALL_NAME" ]; then gate_pass "install name: $text"
    else gate_fail "the install name is '$text', not $INSTALL_NAME"; fi

    DEPENDENCIES="$(otool -L "$dylib" | tail -n +2 | awk '{print $1}' | grep -v -x "$INSTALL_NAME" | tr '\n' ' ' || true)"
    DEPENDENCIES="${DEPENDENCIES% }"
    text=""
    for dependency in $DEPENDENCIES; do
        case "$dependency" in
            /usr/lib/* | /System/Library/Frameworks/*) ;;
            *) text="$text $dependency" ;;
        esac
    done
    if [ -z "$text" ]; then gate_pass "only system libraries: $DEPENDENCIES"
    else gate_fail "libraries that are not the system's:$text"; fi

    if otool -l "$dylib" | grep 'cmd LC_RPATH' > /dev/null; then gate_fail "the library has an LC_RPATH"
    else gate_pass "no LC_RPATH"; fi

    MINIMUM_MACOS="$(otool -l "$dylib" | awk '/LC_BUILD_VERSION/{f=1} f && /minos/{print $2; f=0}' | first_line)"
    [ -n "$MINIMUM_MACOS" ] || MINIMUM_MACOS="$(otool -l "$dylib" | awk '/LC_VERSION_MIN_MACOSX/{f=1} f && $1 == "version"{print $2; f=0}' | first_line)"
    if [ "$MINIMUM_MACOS" = "$MACOS_DEPLOYMENT_TARGET" ]; then gate_pass "minimum macOS: $MINIMUM_MACOS"
    else gate_fail "the minimum macOS is '$MINIMUM_MACOS', not $MACOS_DEPLOYMENT_TARGET"; fi

    if codesign -v "$dylib" > /dev/null 2>&1; then gate_pass "the ad-hoc signature is valid"
    else gate_fail "codesign -v refuses the library"; fi

    text=""
    for path in "$REPO_DIR" "$HOME"; do
        if LC_ALL=C grep -aF -- "$path" "$dylib" > /dev/null; then text="$text $path"; fi
    done
    if [ -z "$text" ]; then gate_pass "no path of this machine inside"
    else gate_fail "the library contains the path$text"; fi

    if [ "$can_run" != yes ]; then
        gate_fail "smoke test NOT RUN: this machine cannot run $arch code (a check that did not run did not pass)"
        return
    fi
    if "$output/smoke-test" "$dylib" > "$output/smoke-test.log" 2>&1; then gate_pass "smoke test ($output/smoke-test.log)"
    else cat "$output/smoke-test.log"; gate_fail "the smoke test failed"; fi
}

# ----------------------------------------------------------------------------------------------
# The whole build of one platform.
#   $1 RID   $2 architecture   $3 Rust target   $4 package project's platform name
#   $5 can this Mac run the architecture (yes | no)   $6 name of the calling script
# ADOPT=0 in the environment: build and check only.
# Exit code 0: every check ran and passed (and the library was adopted, unless ADOPT=0).
# ----------------------------------------------------------------------------------------------
run_macos_build() {
    local rid="$1" arch="$2" triple="$3" platform="$4" can_run="$5" script="$6"
    local output="$TOOLS_DIR/output/$rid" sep=$'\x1f' rust_sysroot tests uuid
    local package_dir="src/CodeBrix.GraphicsCore.Shader.$platform/runtimes/$rid/native"

    echo "=== $rid ($triple)"
    echo "--- prerequisites"
    check_prerequisites "$triple"
    echo "  macOS $(sw_vers -productVersion) on $(uname -m), SDK $(xcrun --show-sdk-version 2>/dev/null || echo unknown)"
    echo "  $(cc --version 2>/dev/null | first_line)"
    echo "  $(rustup run "$RUST_TOOLCHAIN" rustc --version)"

    export MACOSX_DEPLOYMENT_TARGET="$MACOS_DEPLOYMENT_TARGET"
    export CARGO_TARGET_DIR="$TOOLS_DIR/target" CARGO_TERM_COLOR=never
    # No path of the build machine goes into the library: panic messages name the source file.
    rust_sysroot="$(rustup run "$RUST_TOOLCHAIN" rustc --print sysroot)"
    export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$TOOLS_DIR=shader-native-tools${sep}--remap-path-prefix=$rust_sysroot/lib/rustlib/src/rust=rust"
    rm -rf "$output"
    mkdir -p "$output/unstripped"
    cd "$TOOLS_DIR"

    if [ "$can_run" = yes ]; then
        echo "--- the Rust tests"
        cargo "+$RUST_TOOLCHAIN" test --release --locked --offline --target "$triple" --package "$PACKAGE"
        tests="Rust tests and smoke test passed"
    else
        tests="NOT RUN: this machine cannot run $arch code"
    fi

    echo "--- the library"
    # rustc sets no install name for a cdylib; ld would take the path of the build folder.
    cargo "+$RUST_TOOLCHAIN" rustc --release --locked --offline --target "$triple" --package "$PACKAGE" \
        --lib -- -C link-arg="-Wl,-install_name,$INSTALL_NAME" 2>&1 | tee "$output/cargo.log"
    # Not a failure here: rustc passes the linker's own remarks on as warnings.
    if grep '^warning' "$output/cargo.log" > /dev/null; then echo "  [note] the build printed warnings (above)"; fi

    # The unstripped twin and its .dSYM, for reading crash addresses; they go to unstripped/ on
    # adoption and are never packed.
    cp "$CARGO_TARGET_DIR/$triple/release/$LIBRARY" "$output/unstripped/$LIBRARY"
    dsymutil "$output/unstripped/$LIBRARY" -o "$output/unstripped/$LIBRARY.dSYM" || echo "  [note] dsymutil failed"
    cp "$output/unstripped/$LIBRARY" "$output/$LIBRARY"
    chmod 0755 "$output/$LIBRARY"
    # Strip first, sign afterwards: stripping breaks a signature, and Apple Silicon loads no
    # library whose signature is broken.
    strip -S -x "$output/$LIBRARY"
    codesign --force --sign - "$output/$LIBRARY"
    cp "licenses/$LICENSE_NAME" "$output/"
    cc -arch "$arch" -mmacosx-version-min="$MACOS_DEPLOYMENT_TARGET" -std=c11 -O1 -Wall -Wextra \
        -o "$output/smoke-test" smoke-test.c

    echo "--- the checks"
    verify_library "$output/$LIBRARY" "$arch" "$output" "$can_run"

    if [ "$can_run" = yes ] && [ "$GATE_FAILED" -ne 0 ]; then tests="A CHECK FAILED"; fi
    uuid="$(dwarfdump --uuid "$output/$LIBRARY" 2>/dev/null | awk '{print $2}' | first_line)"
    cat > "$output/.provenance.txt" <<PROVENANCE
PROVENANCE of $LIBRARY ($rid), written by shader-native-tools/macos/$script
built           $(date -u '+%Y-%m-%d %H:%M:%S UTC')
compiler        $(rustup run "$RUST_TOOLCHAIN" rustc --version)
linker          $(cc --version 2>/dev/null | first_line), macOS SDK $(xcrun --show-sdk-version 2>/dev/null || echo unknown)
naga            $(awk '/^name = "naga"$/{getline; gsub(/version = |"/, ""); print}' Cargo.lock)
sources         sha256 $(tree_hash Cargo.toml Cargo.lock .cargo crates)
vendored crates sha256 $(tree_hash vendor)
library         sha256 $(shasum -a 256 "$output/$LIBRARY" | cut -d' ' -f1), $(stat -f %z "$output/$LIBRARY") bytes
machine         $arch, LC_UUID $uuid
exports         the $(grep -oE 'cbshader_[a-z_]+\(' "$HEADER" | sort -u | grep -c .) functions of the header
needs           $DEPENDENCIES
minimum macOS   $MINIMUM_MACOS
tests           $tests
PROVENANCE
    cat "$output/.provenance.txt"

    if [ "$GATE_FAILED" -ne 0 ]; then
        echo "NOT ADOPTED: a check failed or could not run (see [FAIL] above). The result stays in"
        echo "shader-native-tools/output/$rid/."
        exit 1
    fi
    if [ "${ADOPT:-1}" = 0 ]; then
        echo "ADOPT=0: the result stays in shader-native-tools/output/$rid/"
        return
    fi
    mkdir -p "$REPO_DIR/$package_dir"
    cp "$output/$LIBRARY" "$output/$LICENSE_NAME" "$output/.provenance.txt" "$REPO_DIR/$package_dir/"
    # The unstripped twin and .dSYM of the very library that was adopted (../unstripped/README.txt).
    rm -rf "$TOOLS_DIR/unstripped/$rid"
    mkdir -p "$TOOLS_DIR/unstripped/$rid"
    cp -R "$output/unstripped/." "$TOOLS_DIR/unstripped/$rid/"
    (cd "$TOOLS_DIR/unstripped/$rid" \
        && find lib* -type f -print0 | LC_ALL=C sort -z | xargs -0 shasum -a 256 > SHA256SUMS)
    echo "debug symbols in shader-native-tools/unstripped/$rid/"
    echo "adopted into $package_dir/"
}
