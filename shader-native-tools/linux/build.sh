#!/usr/bin/env bash
# Builds the native library for Linux, checks it, and puts it with its licence text into the
# platform package's project (../../src/CodeBrix.GraphicsCore.Shader.<Platform>/runtimes/...).
#
#   ./build.sh x64 | arm64 | riscv64 | all      build, check and adopt
#   ADOPT=0 ./build.sh ...                      build and check only; the result stays in
#                                               ../output/<rid>/
#
# arm64 and riscv64 are cross-compiled; their tests run under qemu's user-mode emulation. Every
# crate comes from ../vendor/ and nothing is downloaded. The library is linked against the C
# library of a pinned manylinux image (pins.env, export-sysroot.sh), not this machine's: that
# decides the oldest glibc it runs on.
#
# NEEDS (checked, named, never installed), on an x86-64 Debian:
#   rustup with the toolchain of pins.env, rustfmt and the target:
#       rustup toolchain install stable
#       rustup target add x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu \
#           riscv64gc-unknown-linux-gnu --toolchain stable
#   gcc and binutils:  sudo apt install gcc gcc-aarch64-linux-gnu gcc-riscv64-linux-gnu
#   qemu:              sudo apt install qemu-user
#   podman and the pinned images, until their C libraries are in ../output/sysroot/<arch>/
#       (export-sysroot.sh prints the command that fetches a missing image)
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd -P)
tools=$(cd "$here/.." && pwd -P)
repository=$(cd "$tools/.." && pwd -P)
# shellcheck source=pins.env
. "$here/pins.env"
library=lib$LIBRARY_BASE_NAME.so
fail() { echo "build.sh: $*" >&2; exit 1; }

case "${1:-}" in
    x64 | arm64 | riscv64) architectures=$1 ;;
    all) architectures="x64 arm64 riscv64" ;;
    *) echo "usage: ./build.sh x64 | arm64 | riscv64 | all" >&2; exit 2 ;;
esac

cd "$tools"
export CARGO_TARGET_DIR="$tools/target" CARGO_TERM_COLOR=never

need() { command -v "$1" > /dev/null || fail "$1 is not installed ($2)"; }

check_prerequisites() {
    need rustup "https://rustup.rs"
    rustup run "$RUST_TOOLCHAIN" rustc --version > /dev/null 2>&1 \
        || fail "the Rust toolchain is missing: rustup toolchain install $RUST_TOOLCHAIN"
    grep -qx "$target" <<< "$(rustup target list --installed --toolchain "$RUST_TOOLCHAIN")" \
        || fail "the Rust target is missing: rustup target add $target --toolchain $RUST_TOOLCHAIN"
    need "$gnu-gcc" "Debian: sudo apt install gcc-${gnu//_/-}"
    [[ -z $emulator ]] || need "$emulator" "Debian: sudo apt install qemu-user"
    [[ -f $sysroot/image.txt && $(< "$sysroot/image.txt") == "$image" ]] || "$here/export-sysroot.sh" "$arch"
}

tree_hash() { (find "$@" -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum | sha256sum | cut -d' ' -f1); }

build() {
    arch=$1
    rid=linux-$arch
    case "$arch" in
        x64)
            platform=LinuxX64 target=x86_64-unknown-linux-gnu gnu=x86_64-linux-gnu
            machine="Advanced Micro Devices X86-64" emulator="" glibc_max=$GLIBC_MAX_X64
            image=$IMAGE_X64@$IMAGE_X64_DIGEST
            loader=lib64/ld-linux-x86-64.so.2
            ;;
        arm64)
            platform=LinuxArm64 target=aarch64-unknown-linux-gnu gnu=aarch64-linux-gnu
            machine="AArch64" emulator=qemu-aarch64 glibc_max=$GLIBC_MAX_ARM64
            image=$IMAGE_ARM64@$IMAGE_ARM64_DIGEST
            loader=lib/ld-linux-aarch64.so.1
            ;;
        riscv64)
            platform=LinuxRiscv64 target=riscv64gc-unknown-linux-gnu gnu=riscv64-linux-gnu
            machine="RISC-V" emulator=qemu-riscv64 glibc_max=$GLIBC_MAX_RISCV64
            image=$IMAGE_RISCV64@$IMAGE_RISCV64_DIGEST
            loader=lib/ld-linux-riscv64-lp64d.so.1
            ;;
    esac
    local output="$tools/output/$rid" sysroot="$tools/output/sysroot/$arch" sep=$'\x1f'
    echo "=== $rid ($target)"
    check_prerequisites

    # Programs of the target run on the C library they were linked against: through that library's
    # own loader, under qemu when the processor is another one.
    local run="${emulator:+$emulator }$sysroot/$loader --library-path $sysroot/usr/lib64"
    local rust_sysroot cargo_name
    rust_sysroot=$(rustup run "$RUST_TOOLCHAIN" rustc --print sysroot)
    cargo_name=$(tr 'a-z-' 'A-Z_' <<< "$target")
    export "CARGO_TARGET_${cargo_name}_LINKER=$gnu-gcc" "CARGO_TARGET_${cargo_name}_RUNNER=$run"
    # No path of the build machine goes into the library: panic messages name the source file.
    CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$tools=shader-native-tools"
    CARGO_ENCODED_RUSTFLAGS+="${sep}--remap-path-prefix=$rust_sysroot/lib/rustlib/src/rust=rust"
    CARGO_ENCODED_RUSTFLAGS+="${sep}-Clink-arg=--sysroot=$sysroot${sep}-Clink-arg=-B$sysroot/usr/lib64"
    export CARGO_ENCODED_RUSTFLAGS

    rm -rf "$output"
    mkdir -p "$output/unstripped"
    echo "--- the Rust tests"
    cargo "+$RUST_TOOLCHAIN" test --release --locked --offline --target "$target" --package "$PACKAGE"
    echo "--- the library"
    cargo "+$RUST_TOOLCHAIN" rustc --release --locked --offline --target "$target" --package "$PACKAGE" \
        --lib -- -C link-arg="-Wl,-soname,$library" 2>&1 | tee "$output/cargo.log"
    if grep -q '^warning' "$output/cargo.log"; then fail "the build has warnings"; fi

    # The unstripped twin, for reading crash addresses; it goes to unstripped/ on adoption and is
    # never packed.
    cp "$CARGO_TARGET_DIR/$target/release/$library" "$output/unstripped/$library"
    cp "$output/unstripped/$library" "$output/$library"
    "$gnu-strip" --strip-unneeded "$output/$library"
    chmod 0755 "$output/$library"
    cp "licenses/$LICENSE_NAME" "$output/"

    echo "--- the checks"
    local declared exported needed dependency glibc built_for path
    built_for=$("$gnu-readelf" -hW "$output/$library" | sed -n 's/^ *Machine: *//p')
    [[ $built_for == "$machine" ]] || fail "the library is for '$built_for', not '$machine'"
    [[ $("$gnu-readelf" -dW "$output/$library") == *"soname: [$library]"* ]] || fail "the soname is not $library"
    if "$gnu-readelf" -dW "$output/$library" | grep -qE '\((RPATH|RUNPATH|TEXTREL)\)'; then
        fail "the library has an RPATH or a TEXTREL"
    fi
    if "$gnu-readelf" -SW "$output/$library" | grep -qE '\.(symtab|debug_info)'; then fail "the library is not stripped"; fi
    declared=$(grep -oE '\bcbshader_[a-z_]+\(' "$HEADER" | tr -d '(' | sort -u)
    exported=$("$gnu-nm" -D --defined-only "$output/$library" | awk '{print $3}' | sort -u)
    [[ $declared == "$exported" ]] || fail "the exports differ from the header:
$(diff <(echo "$declared") <(echo "$exported"))"
    for path in "$repository" "$HOME"; do
        if LC_ALL=C grep -aqF -- "$path" "$output/$library"; then fail "the library contains the path $path"; fi
    done
    needed=$("$gnu-readelf" -dW "$output/$library" | sed -n 's/.*(NEEDED).*\[\(.*\)\]/\1/p' | sort | tr '\n' ' ')
    needed=${needed% }
    for dependency in $needed; do
        case "$dependency" in
            libc.so.6 | libm.so.6 | libdl.so.2 | libpthread.so.0 | libgcc_s.so.1 | "${loader##*/}") ;;
            *) fail "the library depends on $dependency" ;;
        esac
    done
    glibc=$("$gnu-objdump" -T "$output/$library" | grep -oE 'GLIBC_[0-9.]+' | sort -uV | tail -n 1)
    glibc=${glibc#GLIBC_}
    [[ $(printf '%s\n' "$glibc" "$glibc_max" | sort -V | tail -n 1) == "$glibc_max" ]] \
        || fail "the library needs glibc $glibc; the limit is $glibc_max"

    # The very file that is shipped, loaded and called on that C library.
    "$gnu-gcc" --sysroot="$sysroot" -B"$sysroot/usr/lib64" -std=gnu11 -O1 -Wall -Wextra -Werror \
        -o "$output/smoke-test" smoke-test.c -ldl
    # $run is several words.
    # shellcheck disable=SC2086
    $run "$output/smoke-test" "$output/$library" > "$output/smoke-test.log" 2>&1 \
        || { cat "$output/smoke-test.log" >&2; fail "the smoke test failed"; }

    cat > "$output/.provenance.txt" <<PROVENANCE
PROVENANCE of $library ($rid), written by shader-native-tools/linux/build.sh
built           $(date -u '+%Y-%m-%d %H:%M:%S UTC')
compiler        $(rustup run "$RUST_TOOLCHAIN" rustc --version)
linker          $("$gnu-gcc" --version | head -n 1)
C library       $(cat "$sysroot/image.txt")
naga            $(sed -n '/^name = "naga"$/{n;s/version = "\(.*\)"/\1/p}' Cargo.lock)
sources         sha256 $(tree_hash Cargo.toml Cargo.lock .cargo crates)
vendored crates sha256 $(tree_hash vendor)
library         sha256 $(sha256sum "$output/$library" | cut -d' ' -f1), $(stat -c %s "$output/$library") bytes
machine         $built_for
exports         the $(wc -l <<< "$exported") functions of the header
needs           $needed
oldest glibc    $glibc
tests           Rust tests and smoke test passed${emulator:+ under $emulator}
PROVENANCE
    cat "$output/.provenance.txt"

    if [[ ${ADOPT:-1} == 0 ]]; then
        echo "ADOPT=0: the result stays in shader-native-tools/output/$rid/"
        return
    fi
    local package="src/CodeBrix.GraphicsCore.Shader.$platform/runtimes/$rid/native"
    mkdir -p "$repository/$package"
    cp "$output/$library" "$output/$LICENSE_NAME" "$output/.provenance.txt" "$repository/$package/"
    # The unstripped twin of the very library that was adopted (../unstripped/README.txt).
    rm -rf "$tools/unstripped/$rid"
    mkdir -p "$tools/unstripped/$rid"
    cp "$output/unstripped/$library" "$tools/unstripped/$rid/"
    (cd "$tools/unstripped/$rid" && sha256sum "$library" > SHA256SUMS)
    echo "debug symbols in shader-native-tools/unstripped/$rid/"
    echo "adopted into $package/"
}

cargo "+$RUST_TOOLCHAIN" fmt --check || fail "the Rust code is not formatted (cargo fmt)"
licenses/compose-license.sh --check
for architecture in $architectures; do build "$architecture"; done
