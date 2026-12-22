================================================================================
shader-native-tools/unstripped - the debug symbols of the shipped libraries
================================================================================

UNLIKE output/, THIS FOLDER IS COMMITTED. It keeps the debug symbols of every
native library in ../../src/CodeBrix.GraphicsCore.Shader.<Platform>/runtimes/, so
that a crash dump can be read long after the build. Nothing here is packed, and
no build reads it.

One folder per runtime identifier:

  linux-*/libcodebrix_graphicscore_shader.so       the library before stripping
  osx-*/libcodebrix_graphicscore_shader.dylib      the library before stripping
  osx-*/libcodebrix_graphicscore_shader.dylib.dSYM/
                                                   its debug information
  win-*/codebrix_graphicscore_shader.pdb           the .pdb of the DLL
  */SHA256SUMS                                     the hashes of these files

The build scripts fill <rid>/ when they adopt a library, replacing what was
there. Symbols fit only the build they come from: commit them together with the
library.

ARE THE FILES INTACT?  In <rid>/:

    sha256sum -c SHA256SUMS               (macOS: shasum -a 256 -c SHA256SUMS)

DO THEY BELONG TO THE SHIPPED LIBRARY?

  Windows   The DLL names the GUID of its .pdb. From a developer prompt:
                dumpbin /headers <the shipped DLL> | findstr RSDS
            Debuggers (WinDbg, Visual Studio) with <rid>/ as a symbol path match
            the two by that GUID.
  macOS     The LC_UUID is the same, and is in .provenance.txt too:
                dwarfdump --uuid <file>
  Linux     A stripped copy is the shipped library, byte for byte, with the
            binutils of the build:
                <gnu triple>-strip --strip-unneeded -o /tmp/stripped.so <file>
                sha256sum /tmp/stripped.so <the shipped library>
