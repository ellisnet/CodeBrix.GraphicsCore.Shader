================================================================================
MAINTAINER-README: CodeBrix.GraphicsCore.Shader
Notes for people and agents MAINTAINING this repository - not for package
consumers
================================================================================

If you are CONSUMING a NuGet package, stop reading and open AGENT-README.txt
instead. Everything below is about the repository itself: how it is laid out,
how it builds, how it is tested, how it is packaged, and the conventions the
source follows.


PURPOSE AND SCOPE
=================
This repository produces the managed library and one platform package for each
runtime identifier:

    PackageId:  CodeBrix.GraphicsCore.Shader.ApacheLicenseForever
    Assembly:   CodeBrix.GraphicsCore.Shader
    Project:    src/CodeBrix.GraphicsCore.Shader/CodeBrix.GraphicsCore.Shader.csproj

    PackageId:  CodeBrix.GraphicsCore.Shader.<Platform>.ApacheLicenseForever
    Assembly:   CodeBrix.GraphicsCore.Shader.<Platform>
    Project:    src/CodeBrix.GraphicsCore.Shader.<Platform>/CodeBrix.GraphicsCore.Shader.<Platform>.csproj

        <Platform>      RID             native library
        LinuxX64        linux-x64       libcodebrix_graphicscore_shader.so
        LinuxArm64      linux-arm64     libcodebrix_graphicscore_shader.so
        LinuxRiscv64    linux-riscv64   libcodebrix_graphicscore_shader.so
        MacOSArm64      osx-arm64       libcodebrix_graphicscore_shader.dylib
        MacOSX64        osx-x64         libcodebrix_graphicscore_shader.dylib
        WindowsX64      win-x64         codebrix_graphicscore_shader.dll
        WindowsArm64    win-arm64       codebrix_graphicscore_shader.dll

    License:    Apache-2.0 (LICENSE), the expression of every package. The
                licences of the third-party code in the native libraries are in
                the text shipped beside each library and in
                THIRD-PARTY-NOTICES.txt, not in the expression.
    Consumer documentation of all of them: AGENT-README.txt (repo root)

The main package does NOT depend on the platform packages: consumers add the
platform package for each platform they run on. Each platform package depends on
the main package.

The library is general: SPIR-V in, WGSL out. What one application needs done to
its own shaders before or after belongs in that application.


REPOSITORY LAYOUT
=================
    src/CodeBrix.GraphicsCore.Shader/   the managed library; Internal/ holds the
                                        binding to the native library
    src/CodeBrix.GraphicsCore.Shader.<Platform>/
                                        the platform packages: the adopted
                                        native library, its licence text and
                                        .provenance.txt under
                                        runtimes/<rid>/native/ (with a
                                        README.txt), and the <Platform>Runtime
                                        constants
    tests/CodeBrix.GraphicsCore.Shader.Tests/
                                        the tests of all of them
    shader-native-tools/                everything that builds the native
                                        library (NATIVE LIBRARY below)

    Root files:
      CodeBrix.GraphicsCore.Shader.slnx
                                   the solution. Its Solution Items folder lists
                                   .gitattributes, .gitignore,
                                   AGENT-README.txt, EXTRAS-README.txt,
                                   global.json, icon-codebrix-128.png, LICENSE,
                                   MAINTAINER-README.txt, nuget.config,
                                   README-INDEX.txt, README.md and
                                   THIRD-PARTY-NOTICES.txt; its Tests folder
                                   holds the test project.
      global.json                  selects the Microsoft.Testing.Platform test
                                   runner; pins the .NET SDK to 10.0.405,
                                   rolling forward within 10.0.x.
      nuget.config                 nuget.org only.
      .gitattributes               LF everywhere; the vendored crates, the
                                   licence texts and the shipped native files
                                   are never converted.
      .gitignore                   the Visual Studio template, with rules of
                                   this repository at its end.
      icon-codebrix-128.png, LICENSE, README.md, AGENT-README.txt,
      MAINTAINER-README.txt, EXTRAS-README.txt, README-INDEX.txt,
      THIRD-PARTY-NOTICES.txt, and the eight AI-agent pointer files (AGENTS.md,
      CLAUDE.md, .clinerules, .cursorrules, .cursor/rules/agent-readme.mdc,
      .windsurfrules, .github/copilot-instructions.md, .junie/guidelines.md).


BUILDING
========
    dotnet build --configuration Release CodeBrix.GraphicsCore.Shader.slnx

The build must report 0 warnings and 0 errors, in Debug and Release.
GenerateDocumentationFile is on for every packable project, so CS1591 is fixed
by writing the doc comment - never with NoWarn.

dotnet does not build the native library and needs no Rust: the finished
libraries are committed under runtimes/<rid>/native/ in the platform projects.
Each platform project packs and copies its library and licence text only when
they are present, so the solution also builds without them (the project prints a
plain message, never a warning). The test project references every platform
project and so gets their libraries in its output under runtimes/<rid>/native/,
where ShaderNative looks after .NET's own search.


TESTING
=======
    dotnet test --solution CodeBrix.GraphicsCore.Shader.slnx

THE TEST RUNNER IS Microsoft.Testing.Platform, selected by global.json at the
repo root. Do not delete that file: without it `dotnet test` falls back to the
VSTest bridge, which fails on the .NET 10 SDK. A good run ends in "Test run
summary: Passed!". If `dotnet test` reports that no tests ran, run the test
assembly directly:

    dotnet build CodeBrix.GraphicsCore.Shader.slnx
    dotnet tests/CodeBrix.GraphicsCore.Shader.Tests/bin/Debug/net10.0/CodeBrix.GraphicsCore.Shader.Tests.dll

Test dependencies: xunit.v3, xunit.runner.visualstudio, Microsoft.NET.Test.Sdk
and SilverAssertions.ApacheLicenseForever. No coverage collector is referenced.

The tests need the native library of the machine they run on and fail without
it. The Rust code has tests of its own; the native builds run them, or, for this
machine alone:

    cd shader-native-tools
    cargo test --release


NATIVE LIBRARY
==============
shader-native-tools/ holds all of it:

    crates/codebrix-graphicscore-shader/   our Rust code. include/ has the C
                                           header, which documents the interface
    vendor/                                every third-party crate
    Cargo.toml, Cargo.lock, .cargo/        the workspace; .cargo/config.toml
                                           replaces crates.io with vendor/ and
                                           turns the network off
    linux/pins.env                         the pins all platforms' builds read
    linux/, macos/, windows/               the builds
    licenses/                              the licence text shipped beside the
                                           library, and compose-license.sh
    smoke-test.c                           loads a finished library by its path
                                           and calls every function
    revendor.sh                            regenerates vendor/
    unstripped/                            the debug symbols of the shipped
                                           libraries (committed, never packed)
    target/, output/                       working folders (git-ignored)

A library is built from this repository alone; nothing is downloaded. Tools of
the build machine are named, with the command that installs them, by the script
that misses one; no script installs anything.

EVERY BUILD, on every platform:
  1. runs the Rust tests for the target;
  2. builds the library in release mode from vendor/, with no path of the build
     machine in it;
  3. strips it, keeping the debug symbols apart (Windows: the .pdb);
  4. checks it: architecture, exports (exactly the functions the C header
     declares), dependencies (the system's own only), no path of the build
     machine, what the platform needs besides (below), and the smoke test on the
     very file that is shipped, which also shows that a panic is caught in it;
  5. writes .provenance.txt: compiler, linker, hashes of the sources, of the
     vendored crates and of the library, what it needs;
  6. ADOPTS it: copies the library, its licence text and .provenance.txt into
     src/CodeBrix.GraphicsCore.Shader.<Platform>/runtimes/<rid>/native/, and its
     debug symbols into unstripped/<rid>/ (unstripped/README.txt). This
     happens only when every check ran and passed. ADOPT=0 in the environment
     (-NoAdopt on Windows) leaves the result in output/<rid>/.

The "sources" and "vendored crates" hashes are computed the same way on every
platform: before publishing, they must be the same in all seven .provenance.txt
files.

LINUX (on an x86-64 Debian; all three)
    shader-native-tools/linux/build.sh all          (or x64, arm64, riscv64)

  Needs rustup with the three Linux targets, gcc and the two cross compilers,
  qemu-user and, the first time, podman with the pinned images; the script's
  header has the commands. arm64 and riscv64 are cross-compiled and tested under
  qemu's user-mode emulation (the riscv64 tests take some minutes).

  THE GLIBC FLOOR. A library runs only on a glibc at least as new as the symbols
  it was linked against. The builds therefore link against the C library of the
  pinned manylinux images (linux/pins.env), not the build machine's:
  linux/export-sysroot.sh copies it out of an image into output/sysroot/<arch>/,
  without running anything in the image. GLIBC_MAX_* in pins.env is the newest
  version a library may need - what AGENT-README.txt promises - and a build that
  needs a newer one fails. The tests and the smoke test run on that same old C
  library. Further Linux checks: soname, no RPATH, no text relocations.

MACOS (on an Apple Silicon Mac; both)
    cd shader-native-tools/macos
    ./build-osx-arm64.sh && ./build-osx-x64.sh

  Needs the Xcode Command Line Tools, a current stable Rust toolchain with both
  Apple targets, and Rosetta 2 to run the x64 tests:
    xcode-select --install
    rustup update stable
    rustup target add aarch64-apple-darwin x86_64-apple-darwin --toolchain stable
    softwareupdate --install-rosetta
  Further checks: a thin file, the install name @rpath/<file>, no LC_RPATH, the
  minimum macOS of pins.env (MACOS_DEPLOYMENT_TARGET), a valid signature. The
  library is stripped and then signed ad hoc; Apple Silicon loads no library
  without a valid signature.

WINDOWS (on an x64 machine; both)
    cd shader-native-tools\windows
    powershell -NoProfile -ExecutionPolicy Bypass -File .\build-win-x64.ps1
    powershell -NoProfile -ExecutionPolicy Bypass -File .\build-win-arm64.ps1 -AdoptCrossBuild

  Needs Visual Studio (or its Build Tools) with "Desktop development with C++"
  and "MSVC Build Tools for ARM64/ARM64EC", and a current stable Rust toolchain
  with both targets:
    winget install Rustlang.Rustup
    rustup update stable
    rustup target add x86_64-pc-windows-msvc aarch64-pc-windows-msvc --toolchain stable
  The C runtime is linked in, so the DLL needs no redistributable. An x64
  machine cannot run the arm64 library: -AdoptCrossBuild adopts it when every
  other check passed. On an ARM64 Windows machine build-win-arm64.ps1 runs
  everything and needs no switch.

A GOOD RUN prints one "[ok]" line for each check (Linux prints the checks only
when one fails), then the text of .provenance.txt, and ends with
"adopted into src/...". A failed one prints "[FAIL]" or an error, ends with exit
code 1 and changes nothing under src/ or unstripped/.

AFTER A LIBRARY IS ADOPTED, on that same machine: build the solution in Release,
run the tests (they use the library just adopted), and commit the three files
together with unstripped/<rid>/: symbols fit only the build they come from.
The packages themselves are packed once, on one machine, when all seven
libraries are committed (PACKAGING AND PUBLISHING).

THE C INTERFACE (crates/codebrix-graphicscore-shader/include/)
  Additive only: never change or remove a function, a status, a flag or a struct
  member. A new one raises CBSHADER_ABI_MINOR in the header and ABI_VERSION in
  lib.rs; new option members go to the end of cbshader_options and mean "as
  before" when they are zero. The managed code accepts any library with the
  major version it was written for (ShaderNative.AbiMajor).

HOW A TRANSLATION IS KEPT FROM ENDING THE PROCESS
  naga, the translator, panics on some damaged modules, and its recursion is as
  deep as a module makes it.
  * Panics are caught and returned as "internal error". This needs
    panic = "unwind" in Cargo.toml. overflow-checks = true there turns silent
    arithmetic wraps into panics.
  * Every translation runs on a thread of its own with a stack sized by the
    module's length (translate.rs; the test
    deep_nesting_does_not_exhaust_the_stack has the shapes that nest deepest).
    An overflowing stack cannot be caught.
  * scan.rs refuses, before naga sees them, modules whose translation could need
    far more memory than their size suggests. A failed allocation cannot be
    caught either. Other ways to use a lot of memory may exist: nothing limits
    what naga allocates.
  * The WGSL is written into a text with a length limit.
  * nesting.rs gives long expressions names, so that the WGSL stays within the
    nesting WGSL compilers accept.

WHAT NAGA GETS WRONG WITHOUT SAYING SO
  losses.rs lists what is known and can be found cheaply, and the translation is
  refused unless the caller allows losses. interpolation.rs puts right one more:
  naga forgets the "centroid" and "sample" of values handed from stage to stage.
  What is NOT found is listed for consumers in AGENT-README.txt (LOSSES); keep
  that list true when naga is bumped or losses.rs learns something. In detail:
  * in a switch with "case 1: default:" in one, 1 runs the next case;
  * the integer minima and maxima meant are the S and U forms of the extended
    instruction set; the right shifts are OpShiftRightLogical and ...Arithmetic.

VENDORED CRATES
  vendor/ holds every crate Cargo.lock names, as `cargo vendor --versioned-dirs`
  writes it, and cargo checks each file against the checksums there. To prove
  that a build needs nothing else, point CARGO_HOME at an empty folder and run
  it.

  The versions are the ones in CodeBrix.WebGpu's
  wgpu-native-tools/wgpu-native/Cargo.lock, all of them, so that desktop WebGPU
  and this library translate shaders with the same code.

  .gitignore is the Visual Studio template, whose patterns also match folders of
  crates; rules at its end re-include vendor/ and linux/pins.env. After any
  change of vendor/,
    git status --porcelain --ignored shader-native-tools/vendor
  must show no line that starts with "!!".

BUMPING NAGA
  Only together with CodeBrix.WebGpu, after its Cargo.lock has moved:
  1. Copy shader-native-tools/ without vendor/ and .cargo/ to a folder outside
     this repository. There, set naga's version in Cargo.toml, replace
     Cargo.lock with CodeBrix.WebGpu's and run `cargo metadata`: cargo drops the
     entries that are not needed and keeps the versions of the rest. Copy
     Cargo.toml and Cargo.lock back.
  2. ./revendor.sh (or ./revendor.sh --offline when the cargo cache has the
     crates).
  3. NAGA_VERSION in lib.rs (a test compares it with Cargo.lock).
  4. Read naga's changes to its SPIR-V front end, validator and WGSL writer: new
     error values belong in parse_status (translate.rs), new capabilities
     perhaps in FEATURES (lib.rs), new expressions in for_each_operand
     (nesting.rs). losses.rs recognises dropped operands by the text naga logs.
     The WGSL smoke-test.c expects may change.
  5. licenses/compose-license.sh, which stops at a licence it does not know, and
     THIRD-PARTY-NOTICES.txt.
  6. The builds of all seven platforms and the .NET tests in Debug and Release.

  A newer Rust toolchain alone needs 5 (the standard library's part of the
  licence text) and 6.

ADDING A PLATFORM
  A native build for it (for another Linux architecture: a case in
  linux/build.sh and export-sysroot.sh, and its pins), a target in
  licenses/compose-license.sh, a project like
  CodeBrix.GraphicsCore.Shader.LinuxX64 in the solution and in the test project
  with its <Platform>RuntimeTests, an entry in ShaderNative.PlatformPackages,
  and the platform tables of the documents.


PACKAGING AND PUBLISHING
========================
Every packable csproj carries the family's date-stamped version block
(1.<years since 2026>.<UTC day of year>.<UTC minute of day>) and
GeneratePackageOnBuild, so every build produces fresh packages under
src/<project>/bin/<Configuration>/.

The packages are published in LOCKSTEP: one build, one version, all pushed
together - never a subset. The platform projects reference the main project by
ProjectReference, and that stays so: at pack time it becomes a dependency on the
main package at the version of that same build.

  1. Commit the native libraries of all seven platforms, each built from the
     same sources (compare the hashes in the .provenance.txt files).
  2. Delete the old packages in src/*/bin/Release/.
  3. dotnet build --configuration Release CodeBrix.GraphicsCore.Shader.slnx
  4. See that all packages have one version: a build that crosses a minute makes
     two. Build again if so.
  5. Push the packages of that build, the main package first.

Each package contains its assembly and XML docs, icon-codebrix-128.png,
README.md, AGENT-README.txt and THIRD-PARTY-NOTICES.txt. Each platform package
also contains runtimes/<rid>/native/ with the native library and
LICENSE-CodeBrixGraphicsCoreShader.txt; README.txt and .provenance.txt stay
behind. Unzip a package after any change to its pack lines. A platform package
packed before its library was adopted has no runtimes/ folder: never publish
one. Jeremy publishes.


CODING CONVENTIONS
==================
- File layout: no leading blank line; usings (System.* first, alphabetical, one
  block, none below the namespace); file-scoped namespace; the code.
- No nullable annotations on reference types ("?" is for value types only) and
  no "!"; no global usings, no ImplicitUsings, no LangVersion, no NoWarn.
- XML doc comments on every public member.
- The public types are in the root namespace; what is internal and has a file of
  its own is in Internal/.
- Unsafe code is enabled for the binding to the native library; no pointer
  appears in the public API.
- Tests: <ClassUnderTest>Tests.cs, method names Member_snake_case or snake_case,
  //Arrange //Act //Assert, expression-bodied single statements,
  SilverAssertions fluent style, TestContext.Current.CancellationToken where a
  call takes a token. The loops that run many translations in parallel use
  Assert.
- Rust: rustfmt (the Linux build checks it), no warnings; unsafe code only in
  lib.rs, the C boundary.
- Scripts: macos/ runs on the bash 3.2 of macOS, windows/ on Windows PowerShell
  5.1 and PowerShell 7.


PROVENANCE AND VENDORED SOURCES
===============================
The managed code and our Rust crate are our own. The third-party code is
shader-native-tools/vendor/ and what is compiled from it and from the Rust
standard library into the native libraries: THIRD-PARTY-NOTICES.txt lists every
crate with its licence, and LICENSE-CodeBrixGraphicsCoreShader.txt beside each
library is that library's complete notice.


NOTES
=====
- The native library exports its own cbshader_ names only and hides everything
  else, so it can be loaded beside other libraries that contain naga.
- The modules in the tests and in smoke-test.c are written for them; no shader
  from elsewhere is in the repository.


================================================================================
END OF MAINTAINER-README
================================================================================
