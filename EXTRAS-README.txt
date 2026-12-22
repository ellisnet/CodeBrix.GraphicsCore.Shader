================================================================================
EXTRAS-README: CodeBrix.GraphicsCore.Shader
Samples, tools and other content in this repository that is not part of a NuGet
package
================================================================================

This repository ships no sample applications, demos or command-line tools. The
projects under src/ are packable; everything listed below exists only to build,
test or document them. None of it is included in the
CodeBrix.GraphicsCore.Shader.ApacheLicenseForever package or in the platform
packages (CodeBrix.GraphicsCore.Shader.<Platform>.ApacheLicenseForever, which
ship the native libraries that shader-native-tools/ builds, not the tools
themselves).

For runnable, compilable usage of the library, read the test project: the
"WORKING EXAMPLES ON GITHUB" section of AGENT-README.txt maps each feature area
to the test file that exercises it.


NATIVE TOOLS
============
    shader-native-tools/
        crates/            the native library's own source, in Rust, with its
                           C header
        vendor/            every third-party crate it is built from
        linux/             the Linux builds (x64, arm64, riscv64) and the pins
                           every platform's build reads
        macos/             the macOS builds (arm64, x64), run on a Mac
        windows/           the Windows builds (x64, arm64), run on Windows
        licenses/          the licence text shipped beside each library, and
                           the script that composes it
        unstripped/        the debug symbols of the shipped libraries, for
                           reading crash dumps
        smoke-test.c       loads a finished library and calls every function
        revendor.sh        regenerates vendor/

MAINTAINER-README.txt (NATIVE LIBRARY) says how to use them. target/ and
output/ are git-ignored working folders.


TEST PROJECT
============
    tests/CodeBrix.GraphicsCore.Shader.Tests/

The only non-package project in the solution. xUnit v3; it references the seven
platform projects, so their native libraries are in its output and the one for
the machine it runs on is used. Run it as described in MAINTAINER-README.txt
(TESTING). Its shader modules are assembled word by word in SpirvModule.cs;
there are no test assets from elsewhere.
