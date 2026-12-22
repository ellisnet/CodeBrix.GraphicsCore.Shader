# =============================================================================================
# build-win-x64.ps1 - builds codebrix_graphicscore_shader.dll for win-x64, checks it and puts it
#                     into src\CodeBrix.GraphicsCore.Shader.WindowsX64\
# =============================================================================================
#
# From any PowerShell prompt on an x64 Windows machine (the script sets up the compiler itself):
#
#     cd shader-native-tools\windows
#     powershell -NoProfile -ExecutionPolicy Bypass -File .\build-win-x64.ps1
#
#     -NoAdopt     build and check only; the result stays in ..\output\win-x64\
#
# NEEDS (build-common.ps1 has the details; nothing is installed or downloaded by this script):
#     Visual Studio or its Build Tools with "Desktop development with C++"
#     rustup update stable
#     rustup target add x86_64-pc-windows-msvc aarch64-pc-windows-msvc --toolchain stable
# =============================================================================================
[CmdletBinding()]
param([switch] $NoAdopt)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\build-common.ps1"

if ($env:PROCESSOR_ARCHITECTURE -ne 'AMD64') {
    throw "Run this on an x64 Windows machine, in a 64-bit prompt; this one is $env:PROCESSOR_ARCHITECTURE."
}
Invoke-WindowsBuild -Rid 'win-x64' -Triple 'x86_64-pc-windows-msvc' -Platform 'WindowsX64' -ExpectedMachine 0x8664 `
                    -VcVarsArchitecture 'x64' -CanRun $true -ScriptName 'build-win-x64.ps1' -NoAdopt:$NoAdopt
