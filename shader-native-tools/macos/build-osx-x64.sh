#!/usr/bin/env bash
# ==============================================================================================
# build-osx-x64.sh - builds libcodebrix_graphicscore_shader.dylib for osx-x64, checks it and puts
#                    it into src/CodeBrix.GraphicsCore.Shader.MacOSX64/
# ==============================================================================================
#
#     ./build-osx-x64.sh                build, check and adopt
#     ADOPT=0 ./build-osx-x64.sh        build and check only; the result stays in ../output/osx-x64/
#
# On an Intel Mac everything runs natively. An Apple Silicon Mac cross-compiles and needs Rosetta 2
# to run the tests; without it they cannot run, which counts as a failure, and nothing is adopted:
#     softwareupdate --install-rosetta
#
# The two macOS libraries are two thin files in two packages, not a universal one.
#
# NEEDS (build-common.sh has the details; nothing is installed or downloaded by this script):
#     xcode-select --install
#     rustup update stable
#     rustup target add aarch64-apple-darwin x86_64-apple-darwin --toolchain stable
# ==============================================================================================
# shellcheck source=build-common.sh
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/build-common.sh"

can_run=no
if [ "$(uname -m)" = x86_64 ]; then
    can_run=yes
elif /usr/bin/pgrep -q oahd 2>/dev/null || [ -f /Library/Apple/usr/libexec/oah/libRosettaRuntime ]; then
    can_run=yes
fi
run_macos_build osx-x64 x86_64 x86_64-apple-darwin MacOSX64 "$can_run" build-osx-x64.sh
