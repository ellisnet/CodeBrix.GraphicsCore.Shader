runtimes/win-arm64/native/ - the shipped native library for Windows arm64
=========================================================================

This folder holds the two files the CodeBrix.GraphicsCore.Shader.WindowsArm64
package ships, packed into the standard NuGet runtimes/win-arm64/native/
folder:

  codebrix_graphicscore_shader.dll
      The SPIR-V to WGSL translator. The managed code in
      CodeBrix.GraphicsCore.Shader calls it; applications never call it
      directly.

  LICENSE-CodeBrixGraphicsCoreShader.txt
      The composed licence text for that library: its own licence and the
      licence of every third-party component linked into it.

They are built by shader-native-tools/windows/build-win-arm64.ps1 (run on
Windows) and adopted into this folder, with .provenance.txt, the record of that
build; see MAINTAINER-README.txt (NATIVE LIBRARY). This README.txt and
.provenance.txt are never packed.
