#!/usr/bin/env bash
# Writes the C library a Linux build links against - headers, start files and shared libraries of
# the pinned manylinux image of an architecture (pins.env) - to ../output/sysroot/<arch>/.
#
#   ./export-sysroot.sh <x64|arm64|riscv64>
#
# build.sh calls it when the folder is missing or of another image. The image is only read: nothing
# in it is run, so no emulator is needed, and it is never pulled from here.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
# shellcheck source=pins.env
. "$here/pins.env"
engine=${CONTAINER_ENGINE:-podman}
arch=${1:-}
case "$arch" in
    x64) image=$IMAGE_X64@$IMAGE_X64_DIGEST platform=linux/amd64 ;;
    arm64) image=$IMAGE_ARM64@$IMAGE_ARM64_DIGEST platform=linux/arm64 ;;
    riscv64) image=$IMAGE_RISCV64@$IMAGE_RISCV64_DIGEST platform=linux/riscv64 ;;
    *) echo "usage: ./export-sysroot.sh <x64|arm64|riscv64>" >&2; exit 2 ;;
esac
command -v "$engine" > /dev/null || {
    echo "export-sysroot.sh: $engine is not installed (Debian: sudo apt install podman)" >&2; exit 1; }
"$engine" image inspect "$image" > /dev/null 2>&1 || {
    echo "export-sysroot.sh: the pinned image is not on this machine. Fetch it once with" >&2
    echo "    $engine pull --platform $platform $image" >&2
    exit 1; }

sysroot="$here/../output/sysroot/$arch"
rm -rf "$sysroot.new"
mkdir -p "$sysroot.new"
container=$("$engine" create --pull=never --network none --platform "$platform" "$image" true)
trap '"$engine" rm --force "$container" > /dev/null' EXIT
"$engine" export "$container" \
    | tar -x -C "$sysroot.new" --no-same-owner --wildcards --no-wildcards-match-slash \
        usr/include 'usr/lib64/*.o' 'usr/lib*/ld*.so*' 'usr/lib64/lib[cdmpru]*' 'usr/lib64/libgcc_s*'
mkdir -p "$sysroot.new/usr/lib"
ln -s usr/lib "$sysroot.new/lib"
ln -s usr/lib64 "$sysroot.new/lib64"
# On riscv64 the C library's linker script names its files through this link.
[[ $arch != riscv64 || -e $sysroot.new/usr/lib64/lp64d ]] || ln -s . "$sysroot.new/usr/lib64/lp64d"
rm -rf "$sysroot"
mv "$sysroot.new" "$sysroot"
echo "$image" > "$sysroot/image.txt"
echo "the C library of $image is in output/sysroot/$arch/"
