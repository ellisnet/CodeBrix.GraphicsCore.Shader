================================================================================
native_libraries - the shipped native libraries
================================================================================

One folder per runtime identifier, each with the two files the
CodeBrix.GraphicsCore.Shader package ships in its runtimes/<rid>/native/ folder:

  libcodebrix_graphicscore_shader.so / .dylib, codebrix_graphicscore_shader.dll
      The SPIR-V to WGSL translator. The managed code calls it; applications
      never call it directly.

  LICENSE-CodeBrixGraphicsCoreShader.txt
      The composed licence text for that library: its own licence and the
      licence of every third-party component linked into it.

.provenance.txt beside them is the record of the build.

The files are built by the scripts in shader-native-tools/ (linux/, macos/,
windows/), which copy them here when every check has passed; see
MAINTAINER-README.txt (NATIVE LIBRARY). This README.txt and the .provenance.txt
files are never packed.
