# =============================================================================================
# build-common.ps1 - shared machinery of the Windows builds. Dot-sourced by build-win-x64.ps1 and
# build-win-arm64.ps1; not run directly.
# =============================================================================================
#
# Builds codebrix_graphicscore_shader.dll from this repository alone: our crate in ..\crates\,
# every third-party crate in ..\vendor\ (cargo runs offline), the pins in ..\linux\pins.env. Then
# it checks the library, writes .provenance.txt and - when the checks passed - puts the library,
# its licence text and .provenance.txt into the platform package's project.
#
# The C runtime is linked in (+crt-static), so the DLL needs no Visual C++ redistributable, and
# /Brepro keeps time stamps out of it. The debug symbols (.pdb) are not shipped: they go to
# ..\unstripped\<rid>\ when the library is adopted.
#
# NEEDS (checked, named, never installed):
#   * Visual Studio 2022 or newer, or its Build Tools, with the workload "Desktop development
#     with C++"; for win-arm64 also the component "MSVC Build Tools for ARM64/ARM64EC"
#   * rustup (winget install Rustlang.Rustup) with the toolchain of ..\linux\pins.env, at least as
#     new as ..\Cargo.toml's rust-version, and both targets:
#         rustup update stable
#         rustup target add x86_64-pc-windows-msvc aarch64-pc-windows-msvc --toolchain stable
#
# Windows PowerShell 5.1 and PowerShell 7 both run these scripts.
# =============================================================================================

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

# The DLLs of Windows the library may import. A C runtime DLL (vcruntime, msvcp, ucrtbase,
# api-ms-win-crt-*) means that +crt-static did not take. Any other DLL is a failure too: look at
# it and, if it is part of Windows, add it here.
$script:AllowedDependents = @('kernel32.dll', 'ntdll.dll', 'advapi32.dll', 'bcrypt.dll', 'bcryptprimitives.dll',
                              'userenv.dll', 'ws2_32.dll', 'dbghelp.dll', 'synchronization.dll')

$script:GateFailures = New-Object System.Collections.Generic.List[string]
function Add-GatePass { param([string] $Message) Write-Host "  [ok] $Message" }
function Add-GateFail { param([string] $Message) Write-Host "  [FAIL] $Message"; $script:GateFailures.Add($Message) }

# ..\linux\pins.env: NAME=value lines.
function Read-Pins {
    param([Parameter(Mandatory)][string] $Path)
    $pins = @{}
    foreach ($line in Get-Content -LiteralPath $Path) {
        if ($line -match '^([A-Z0-9_]+)=(.*)$') { $pins[$Matches[1]] = $Matches[2].Trim() }
    }
    return $pins
}

# Windows PowerShell turns each STDERR line of a native command into an error record when it is
# redirected, and 'Stop' would end the script at the first one. Every native tool runs through
# here; its exit code is in $LASTEXITCODE afterwards.
function Invoke-Native {
    param(
        [Parameter(Mandatory)][string] $Command,
        [string[]] $Arguments = @()
    )
    $saved = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try { & $Command @Arguments 2>&1 | ForEach-Object { "$_" } }
    finally { $ErrorActionPreference = $saved }
}

function Get-Sha256 {
    param([Parameter(Mandatory)][string] $Path)
    return (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}

# One hash for files and folders: the same number linux\build.sh and macos\build-common.sh give.
function Get-TreeHash {
    param(
        [Parameter(Mandatory)][string]   $Root,
        [Parameter(Mandatory)][string[]] $Names
    )
    $prefix = $Root.TrimEnd('\', '/').Length + 1
    $files = [string[]]@(foreach ($name in $Names) {
        $item = Get-Item -LiteralPath (Join-Path $Root $name) -Force
        $(if ($item.PSIsContainer) { Get-ChildItem -LiteralPath $item.FullName -Recurse -File -Force } else { $item }) |
            ForEach-Object { $_.FullName.Substring($prefix).Replace('\', '/') }
    })
    [Array]::Sort($files, [System.StringComparer]::Ordinal)
    $text = New-Object System.Text.StringBuilder
    foreach ($file in $files) { $null = $text.Append((Get-Sha256 (Join-Path $Root $file))).Append('  ').Append($file).Append("`n") }
    $sha = [System.Security.Cryptography.SHA256]::Create()
    try { $hash = $sha.ComputeHash([System.Text.Encoding]::UTF8.GetBytes($text.ToString())) }
    finally { $sha.Dispose() }
    return [System.BitConverter]::ToString($hash).Replace('-', '').ToLowerInvariant()
}

# ---------------------------------------------------------------------------------------------
# Visual Studio: found with vswhere; its developer environment is imported into this process, so
# that cargo finds link.exe and the Windows SDK, and the checks find cl and dumpbin.
# ---------------------------------------------------------------------------------------------
function Find-VisualStudio {
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    $path = $null
    if (Test-Path -LiteralPath $vswhere) {
        $path = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath | Select-Object -First 1
    }
    if (-not $path) {
        throw 'No Visual Studio with the C++ toolset was found. Install Visual Studio 2022 or newer, or its Build Tools, with the workload "Desktop development with C++".'
    }
    return $path
}

function Test-Arm64ToolsPresent {
    param([Parameter(Mandatory)][string] $VisualStudio)
    $msvc = Join-Path $VisualStudio 'VC\Tools\MSVC'
    if (-not (Test-Path -LiteralPath $msvc)) { return $false }
    foreach ($toolset in Get-ChildItem -LiteralPath $msvc -Directory) {
        foreach ($hostFolder in @('Hostx64', 'Hostarm64')) {
            if (Test-Path -LiteralPath (Join-Path $toolset.FullName "bin\$hostFolder\arm64\cl.exe")) { return $true }
        }
    }
    return $false
}

function Import-DeveloperEnvironment {
    param(
        [Parameter(Mandatory)][string] $VisualStudio,
        [Parameter(Mandatory)][string] $Architecture        # vcvarsall's argument: x64, arm64 or x64_arm64
    )
    $vcvarsall = Join-Path $VisualStudio 'VC\Auxiliary\Build\vcvarsall.bat'
    if (-not (Test-Path -LiteralPath $vcvarsall)) { throw "vcvarsall.bat was not found in $VisualStudio." }
    $output = & "$env:COMSPEC" /s /c "`"$vcvarsall`" $Architecture >nul 2>&1 && set"
    if ($LASTEXITCODE -ne 0) { throw "vcvarsall.bat $Architecture failed (exit $LASTEXITCODE): is the toolset for that architecture installed?" }
    foreach ($line in $output) {
        $equals = $line.IndexOf('=')
        if ($equals -ge 1) { Set-Item -Path "Env:$($line.Substring(0, $equals))" -Value $line.Substring($equals + 1) }
    }
    foreach ($tool in @('cl', 'link', 'dumpbin')) {
        if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) { throw "$tool is not on PATH after vcvarsall.bat $Architecture." }
    }
}

# rustup, the toolchain, its age and the target. Returns the compiler's version line.
function Assert-Rust {
    param(
        [Parameter(Mandatory)][string] $Toolchain,
        [Parameter(Mandatory)][string] $Triple,
        [Parameter(Mandatory)][string] $CargoToml
    )
    if (-not (Get-Command rustup -ErrorAction SilentlyContinue)) {
        throw 'rustup is not on PATH. Install it (winget install Rustlang.Rustup) and open a new prompt.'
    }
    $version = "$(Invoke-Native 'rustup' @('run', $Toolchain, 'rustc', '--version') | Where-Object { $_ -match '^rustc ' })"
    if ($LASTEXITCODE -ne 0 -or $version -notmatch '^rustc (\d+)\.(\d+)') {
        throw "The Rust toolchain is missing:   rustup toolchain install $Toolchain"
    }
    $have = New-Object System.Version([int]$Matches[1], [int]$Matches[2])
    $line = Get-Content -LiteralPath $CargoToml | Where-Object { $_ -match '^rust-version = "' } | Select-Object -First 1
    $want = [System.Version]($line -replace '^rust-version = "([0-9.]+)".*$', '$1')
    if ($have -lt $want) { throw "$version is older than $want, which ..\Cargo.toml asks for:   rustup update $Toolchain" }
    $targets = Invoke-Native 'rustup' @('target', 'list', '--installed', '--toolchain', $Toolchain)
    if (@($targets | Where-Object { $_.Trim() -eq $Triple }).Count -eq 0) {
        throw "The Rust target is missing:   rustup target add $Triple --toolchain $Toolchain"
    }
    return $version
}

function Invoke-Cargo {
    param(
        [Parameter(Mandatory)][string[]] $Arguments,
        [Parameter(Mandatory)][string]   $LogPath
    )
    Write-Host "  cargo $($Arguments -join ' ')"
    Invoke-Native 'cargo' $Arguments | Tee-Object -FilePath $LogPath | ForEach-Object { Write-Host "    $_" }
    if ($LASTEXITCODE -ne 0) { throw "cargo failed (exit $LASTEXITCODE); its output is in $LogPath" }
}

# ---------------------------------------------------------------------------------------------
# What a DLL is and what it needs, from its header and from dumpbin.
# ---------------------------------------------------------------------------------------------
# 0x8664 is x64, 0xAA64 is ARM64.
function Get-PeMachine {
    param([Parameter(Mandatory)][string] $Path)
    $bytes = [System.IO.File]::ReadAllBytes($Path)
    $header = [System.BitConverter]::ToInt32($bytes, 0x3C)
    if ([System.BitConverter]::ToUInt32($bytes, $header) -ne 0x00004550) { throw "$Path is not a PE image." }
    return [int][System.BitConverter]::ToUInt16($bytes, $header + 4)
}

function Invoke-Dumpbin {
    param([Parameter(Mandatory)][string[]] $Arguments)
    $output = @(Invoke-Native 'dumpbin' $Arguments)
    if ($LASTEXITCODE -ne 0) { throw "dumpbin $($Arguments -join ' ') failed (exit $LASTEXITCODE)." }
    return $output
}

# dumpbin prints "ordinal hint RVA name".
function Read-Exports {
    param([Parameter(Mandatory)][AllowEmptyString()][string[]] $Lines)
    foreach ($line in $Lines) {
        if ($line -match '^\s*\d+\s+[0-9A-Fa-f]+\s+[0-9A-Fa-f]{8,}\s+(\S+)') { $Matches[1] }
    }
}

function Read-Dependents {
    param([Parameter(Mandatory)][AllowEmptyString()][string[]] $Lines)
    $inList = $false
    foreach ($line in $Lines) {
        $text = $line.Trim()
        if ($text -like 'Image has the following*dependencies*') { $inList = $true; continue }
        if ($text -like 'Summary*') { return }
        if ($inList -and $text -ne '') { $text }
    }
}

function Test-ShaderLibrary {
    param(
        [Parameter(Mandatory)][string] $DllPath,
        [Parameter(Mandatory)][int]    $ExpectedMachine,
        [Parameter(Mandatory)][string] $HeaderPath,
        [Parameter(Mandatory)][string] $ToolsDir,
        [Parameter(Mandatory)][string] $SmokeTest,
        [Parameter(Mandatory)][bool]   $CanRun
    )
    $machine = Get-PeMachine $DllPath
    if ($machine -eq $ExpectedMachine) { Add-GatePass ('machine type 0x{0:X4}' -f $machine) }
    else { Add-GateFail ('the machine type is 0x{0:X4}, not 0x{1:X4}' -f $machine, $ExpectedMachine) }

    $header = Get-Content -LiteralPath $HeaderPath -Raw
    $declared = @([regex]::Matches($header, 'cbshader_[a-z_]+(?=\()') | ForEach-Object { $_.Value } | Sort-Object -Unique)
    $exported = @(Read-Exports (Invoke-Dumpbin @('/nologo', '/exports', $DllPath)) | Sort-Object -Unique)
    if (($declared -join ' ') -ceq ($exported -join ' ')) { Add-GatePass "the exports are the functions of the header" }
    else { Add-GateFail "the exports differ from the header: exported '$($exported -join ' ')', declared '$($declared -join ' ')'" }
    $script:ExportCount = $exported.Count

    $dependents = @(Read-Dependents (Invoke-Dumpbin @('/nologo', '/dependents', $DllPath)))
    $unexpected = @($dependents | Where-Object { $script:AllowedDependents -notcontains $_ -and $_ -notmatch '^api-ms-win-core-' })
    if ($dependents.Count -eq 0) { Add-GateFail 'no dependencies could be read from dumpbin /dependents' }
    elseif ($unexpected.Count -gt 0) { Add-GateFail "unexpected dependencies: $($unexpected -join ' ')" }
    else { Add-GatePass "only DLLs of Windows, the C runtime is linked in: $($dependents -join ' ')" }
    $script:Dependents = $dependents -join ' '

    $text = [System.Text.Encoding]::GetEncoding(28591).GetString([System.IO.File]::ReadAllBytes($DllPath))
    $found = @(@((Split-Path -Parent $ToolsDir), $env:USERPROFILE) | Where-Object {
        $_ -and $text.IndexOf($_, [System.StringComparison]::OrdinalIgnoreCase) -ge 0 })
    if ($found.Count -eq 0) { Add-GatePass 'no path of this machine inside' }
    else { Add-GateFail "the library contains the path $($found -join ' ')" }

    if (-not $CanRun) {
        Add-GateFail 'smoke test NOT RUN: this machine cannot run the library (a check that did not run did not pass)'
        return
    }
    $log = @(Invoke-Native $SmokeTest @($DllPath))
    $exit = $LASTEXITCODE
    $log | Set-Content -LiteralPath "$SmokeTest.log" -Encoding UTF8
    if ($exit -eq 0) { Add-GatePass "smoke test ($SmokeTest.log)" }
    else {
        $log | ForEach-Object { Write-Host "    $_" }
        Add-GateFail "the smoke test failed (exit $exit)"
    }
}

# ---------------------------------------------------------------------------------------------
# The whole build of one platform. Ends the script: exit code 0 when every check ran and passed
# (or, with -AdoptCrossBuild, when only running the library was not possible), else 1.
# ---------------------------------------------------------------------------------------------
function Invoke-WindowsBuild {
    param(
        [Parameter(Mandatory)][string] $Rid,
        [Parameter(Mandatory)][string] $Triple,
        [Parameter(Mandatory)][string] $Platform,           # the package project's: WindowsX64, WindowsArm64
        [Parameter(Mandatory)][int]    $ExpectedMachine,
        [Parameter(Mandatory)][string] $VcVarsArchitecture,
        [Parameter(Mandatory)][bool]   $CanRun,
        [Parameter(Mandatory)][string] $ScriptName,
        [switch] $NoAdopt,
        [switch] $AdoptCrossBuild
    )
    $toolsDir = (Get-Item -LiteralPath (Split-Path -Parent $PSScriptRoot)).FullName
    $repoDir  = Split-Path -Parent $toolsDir
    $pins     = Read-Pins (Join-Path $toolsDir 'linux\pins.env')
    $library  = "$($pins['LIBRARY_BASE_NAME']).dll"
    $license  = $pins['LICENSE_NAME']
    $outDir   = Join-Path $toolsDir "output\$Rid"
    $target   = Join-Path $toolsDir 'target'

    Write-Host "=== $Rid ($Triple)"
    Write-Host '--- prerequisites'
    $visualStudio = Find-VisualStudio
    if ($Triple -like 'aarch64-*' -and -not (Test-Arm64ToolsPresent $visualStudio)) {
        throw "The ARM64 C++ tools are not installed in $visualStudio. Add the component `"MSVC Build Tools for ARM64/ARM64EC`" with the Visual Studio Installer."
    }
    Import-DeveloperEnvironment -VisualStudio $visualStudio -Architecture $VcVarsArchitecture
    $rustc = Assert-Rust -Toolchain $pins['RUST_TOOLCHAIN'] -Triple $Triple -CargoToml (Join-Path $toolsDir 'Cargo.toml')
    $cl = "$(Invoke-Native 'cl' | Where-Object { $_ -match '\d+\.\d+\.\d+' } | Select-Object -First 1)".Trim()
    Write-Host "  $visualStudio"
    Write-Host "  $cl"
    Write-Host "  $rustc"

    if (Test-Path -LiteralPath $outDir) { Remove-Item -LiteralPath $outDir -Recurse -Force }
    $null = New-Item -ItemType Directory -Path $outDir -Force
    $rustSysroot = "$(Invoke-Native 'rustup' @('run', $pins['RUST_TOOLCHAIN'], 'rustc', '--print', 'sysroot') | Where-Object { $_ -notmatch '^(info|warning):' })".Trim()
    # No path of the build machine goes into the library: panic messages name the source file.
    # The separator is 0x1F, so that a path with spaces stays one argument.
    $env:CARGO_ENCODED_RUSTFLAGS = @(
        '-Ctarget-feature=+crt-static', '-Clink-arg=/Brepro',
        "--remap-path-prefix=$toolsDir=shader-native-tools",
        "--remap-path-prefix=$rustSysroot\lib\rustlib\src\rust=rust") -join [string][char]0x1F
    $env:CARGO_TARGET_DIR = $target
    $env:CARGO_TERM_COLOR = 'never'
    $common = @('--release', '--locked', '--offline', '--target', $Triple, '--package', $pins['PACKAGE'])

    $dll = Join-Path $outDir $library
    $smokeTest = Join-Path $outDir 'smoke-test.exe'
    Push-Location -LiteralPath $toolsDir
    try {
        if ($CanRun) {
            Write-Host '--- the Rust tests'
            Invoke-Cargo -Arguments (@("+$($pins['RUST_TOOLCHAIN'])", 'test') + $common) -LogPath (Join-Path $outDir 'cargo-test.log')
        }
        Write-Host '--- the library'
        Invoke-Cargo -Arguments (@("+$($pins['RUST_TOOLCHAIN'])", 'rustc') + $common + @('--lib')) -LogPath (Join-Path $outDir 'cargo.log')
        $built = Join-Path $target "$Triple\release\$library"
        Copy-Item -LiteralPath $built -Destination $dll
        $pdb = [System.IO.Path]::ChangeExtension($built, '.pdb')
        if (Test-Path -LiteralPath $pdb) { Copy-Item -LiteralPath $pdb -Destination $outDir }
        else { throw "cargo made no $pdb; ..\Cargo.toml's release profile has to have debug = true." }
        Copy-Item -LiteralPath (Join-Path $toolsDir "licenses\$license") -Destination $outDir

        # The smoke test, for the same architecture, with the C runtime linked in.
        $compile = Invoke-Native 'cl' @('/nologo', '/std:c11', '/O1', '/MT', '/W3', (Join-Path $toolsDir 'smoke-test.c'),
                                        "/Fe:$smokeTest", "/Fo:$(Join-Path $outDir 'smoke-test.obj')")
        if ($LASTEXITCODE -ne 0) {
            $compile | ForEach-Object { Write-Host "    $_" }
            throw "cl could not build the smoke test (exit $LASTEXITCODE)."
        }
    }
    finally { Pop-Location }

    Write-Host '--- the checks'
    Test-ShaderLibrary -DllPath $dll -ExpectedMachine $ExpectedMachine -HeaderPath (Join-Path $toolsDir $pins['HEADER']) `
                       -ToolsDir $toolsDir -SmokeTest $smokeTest -CanRun $CanRun
    $complete = $script:GateFailures.Count -eq 0
    $onlyUnrun = @($script:GateFailures | Where-Object { $_ -notlike 'smoke test NOT RUN*' }).Count -eq 0

    $lock = Get-Content -LiteralPath (Join-Path $toolsDir 'Cargo.lock') -Raw
    $naga = [regex]::Match($lock, 'name = "naga"\r?\nversion = "([^"]+)"').Groups[1].Value
    $sdk = if ($env:WindowsSDKVersion) { $env:WindowsSDKVersion.TrimEnd('\') } else { 'unknown' }
    # A cross build has no "tests" line, unless one of its checks failed.
    $tests = if ($complete) { 'Rust tests and smoke test passed' }
             elseif (-not $onlyUnrun) { 'A CHECK FAILED' }
             else { $null }
    $provenance = @(
        "PROVENANCE of $library ($Rid), written by shader-native-tools/windows/$ScriptName"
        "built           $((Get-Date).ToUniversalTime().ToString('yyyy-MM-dd HH:mm:ss')) UTC"
        "compiler        $rustc"
        "linker          $cl, Windows SDK $sdk"
        "naga            $naga"
        "sources         sha256 $(Get-TreeHash $toolsDir @('Cargo.toml', 'Cargo.lock', '.cargo', 'crates'))"
        "vendored crates sha256 $(Get-TreeHash $toolsDir @('vendor'))"
        "library         sha256 $(Get-Sha256 $dll), $((Get-Item -LiteralPath $dll).Length) bytes"
        "machine         $('0x{0:X4}' -f $ExpectedMachine)"
        "exports         the $($script:ExportCount) functions of the header"
        "needs           $($script:Dependents)"
        if ($tests) { "tests           $tests" }
    ) -join "`n"
    # LF line ends and no byte order mark, as on the other platforms.
    [System.IO.File]::WriteAllText((Join-Path $outDir '.provenance.txt'), "$provenance`n")
    Write-Host $provenance

    if (-not $complete -and -not ($onlyUnrun -and $AdoptCrossBuild)) {
        Write-Host 'NOT ADOPTED: a check failed or could not run (see [FAIL] above). The result stays in'
        Write-Host "shader-native-tools\output\$Rid\."
        if ($onlyUnrun) { Write-Host 'Only running the library was not possible: -AdoptCrossBuild adopts it all the same.' }
        exit 1
    }
    if ($NoAdopt) {
        Write-Host "-NoAdopt: the result stays in shader-native-tools\output\$Rid\"
        exit 0
    }
    $package = "src\CodeBrix.GraphicsCore.Shader.$Platform\runtimes\$Rid\native"
    $null = New-Item -ItemType Directory -Path (Join-Path $repoDir $package) -Force
    foreach ($name in @($library, $license, '.provenance.txt')) {
        Copy-Item -LiteralPath (Join-Path $outDir $name) -Destination (Join-Path $repoDir $package) -Force
    }
    # The debug symbols of the very library that was adopted (..\unstripped\README.txt).
    $symbols = Join-Path $toolsDir "unstripped\$Rid"
    $pdbName = "$($pins['LIBRARY_BASE_NAME']).pdb"
    if (Test-Path -LiteralPath $symbols) { Remove-Item -LiteralPath $symbols -Recurse -Force }
    $null = New-Item -ItemType Directory -Path $symbols -Force
    Copy-Item -LiteralPath (Join-Path $outDir $pdbName) -Destination $symbols
    [System.IO.File]::WriteAllText((Join-Path $symbols 'SHA256SUMS'), "$(Get-Sha256 (Join-Path $symbols $pdbName))  $pdbName`n")
    Write-Host "debug symbols in shader-native-tools\unstripped\$Rid\"
    Write-Host "adopted into $package\"
    exit 0
}
