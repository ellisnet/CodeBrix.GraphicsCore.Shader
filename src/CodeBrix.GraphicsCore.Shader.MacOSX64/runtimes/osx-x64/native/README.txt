runtimes/osx-x64/native/ - the shipped native library for macOS x64 (Intel)
===========================================================================

This folder holds the two files the CodeBrix.GraphicsCore.Shader.MacOSX64
package ships, packed into the standard NuGet runtimes/osx-x64/native/ folder:

  libcodebrix_graphicscore_shader.dylib
      The SPIR-V to WGSL translator. The managed code in
      CodeBrix.GraphicsCore.Shader calls it; applications never call it
      directly.

  LICENSE-CodeBrixGraphicsCoreShader.txt
      The composed licence text for that library: its own licence and the
      licence of every third-party component linked into it.

They are built by shader-native-tools/macos/build-osx-x64.sh (run on a Mac) and
adopted into this folder, with .provenance.txt, the record of that build; see
MAINTAINER-README.txt (NATIVE LIBRARY). This README.txt and .provenance.txt are
never packed.
