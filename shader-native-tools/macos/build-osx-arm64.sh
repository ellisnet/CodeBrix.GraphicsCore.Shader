#!/usr/bin/env bash
# ==============================================================================================
# build-osx-arm64.sh - builds libcodebrix_graphicscore_shader.dylib for osx-arm64, checks it and
#                      puts it into src/CodeBrix.GraphicsCore.Shader.MacOSArm64/
# ==============================================================================================
#
#     ./build-osx-arm64.sh              build, check and adopt
#     ADOPT=0 ./build-osx-arm64.sh      build and check only; the result stays in ../output/osx-arm64/
#
# On an Apple Silicon Mac everything runs. An Intel Mac can build the library but not run it, so
# the tests cannot run there; that counts as a failure and nothing is adopted.
#
# NEEDS (build-common.sh has the details; nothing is installed or downloaded by this script):
#     xcode-select --install
#     rustup update stable
#     rustup target add aarch64-apple-darwin x86_64-apple-darwin --toolchain stable
# ==============================================================================================
# shellcheck source=build-common.sh
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/build-common.sh"

can_run=no
if [ "$(uname -m)" = arm64 ]; then can_run=yes; fi
run_macos_build osx-arm64 arm64 aarch64-apple-darwin MacOSArm64 "$can_run" build-osx-arm64.sh
