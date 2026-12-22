# =============================================================================================
# build-win-arm64.ps1 - builds codebrix_graphicscore_shader.dll for win-arm64, checks it and puts
#                       it into src\CodeBrix.GraphicsCore.Shader.WindowsArm64\
# =============================================================================================
#
# From any PowerShell prompt (the script sets up the compiler itself):
#
#     cd shader-native-tools\windows
#
#   on an x64 Windows machine, which can build the library but not run it:
#     powershell -NoProfile -ExecutionPolicy Bypass -File .\build-win-arm64.ps1 -AdoptCrossBuild
#
#   on an ARM64 Windows machine, where the tests run too:
#     powershell -NoProfile -ExecutionPolicy Bypass -File .\build-win-arm64.ps1
#
#     -AdoptCrossBuild   adopt although the tests could not run; every other check must pass.
#                        Without it an x64 machine builds and checks, exits with 1 and adopts nothing.
#     -NoAdopt           build and check only; the result stays in ..\output\win-arm64\
#
# To run the tests of a cross-built library afterwards, copy the DLL and smoke-test.exe from
# ..\output\win-arm64\ to an ARM64 Windows machine and run
#     smoke-test.exe <full path of the DLL>
# It ends with "SMOKE TEST PASSED" and exit code 0.
#
# NEEDS (build-common.ps1 has the details; nothing is installed or downloaded by this script):
#     Visual Studio or its Build Tools with "Desktop development with C++" and the component
#         "MSVC Build Tools for ARM64/ARM64EC"
#     rustup update stable
#     rustup target add x86_64-pc-windows-msvc aarch64-pc-windows-msvc --toolchain stable
# =============================================================================================
[CmdletBinding()]
param(
    [switch] $AdoptCrossBuild,
    [switch] $NoAdopt
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\build-common.ps1"

$native = $env:PROCESSOR_ARCHITECTURE -eq 'ARM64'
if (-not $native -and $env:PROCESSOR_ARCHITECTURE -ne 'AMD64') {
    throw "Run this in a 64-bit prompt; this one is $env:PROCESSOR_ARCHITECTURE."
}
$vcVarsArchitecture = if ($native) { 'arm64' } else { 'x64_arm64' }
Invoke-WindowsBuild -Rid 'win-arm64' -Triple 'aarch64-pc-windows-msvc' -Platform 'WindowsArm64' -ExpectedMachine 0xAA64 `
                    -VcVarsArchitecture $vcVarsArchitecture -CanRun $native -ScriptName 'build-win-arm64.ps1' `
                    -NoAdopt:$NoAdopt -AdoptCrossBuild:$AdoptCrossBuild
