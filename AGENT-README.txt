================================================================================
AGENT-README: CodeBrix.GraphicsCore.Shader
A Guide for AI Coding Agents - CONSUMING the
CodeBrix.GraphicsCore.Shader.ApacheLicenseForever NuGet package
================================================================================

OVERVIEW
========
CodeBrix.GraphicsCore.Shader translates SPIR-V shader modules to WGSL, the
shading language of WebGPU, for .NET 10 or later. SPIR-V words go in, WGSL text
comes out, in one static call: ShaderTranslator.Translate.

  * A module never makes the call throw. Damaged input, a feature the
    translator does not know and a fault inside the translator all come back as
    a ShaderTranslationResult with a status and a message.
  * A module whose WGSL would not mean the same is refused, not translated
    wrongly, for the cases the translator can recognise (LOSSES below). The
    cases it cannot recognise are listed too.
  * The library needs no GPU and no WebGPU implementation: it handles text and
    words only.

The managed code and the native library it calls, for every supported platform,
are in this one package.

Provenance: the translation is done by naga, the shader translator of the wgpu
project, which is compiled into the native library. Details are in
THIRD-PARTY-NOTICES.txt.


INSTALLATION
============
    dotnet add package CodeBrix.GraphicsCore.Shader.ApacheLicenseForever

The native library of every supported platform is in the package; there is
nothing else to add. .NET takes the one of the platform the application runs on.
A build or publish for one runtime identifier (dotnet publish -r linux-x64)
takes only that platform's library along.

  Package id:        CodeBrix.GraphicsCore.Shader.ApacheLicenseForever
  Assembly:          CodeBrix.GraphicsCore.Shader.dll
  Target framework:  net10.0
  License:           Apache-2.0
  Dependencies:      none

  Native libraries:  runtimes/<rid>/native/ in the package:
                       linux-x64, linux-arm64, linux-riscv64:
                         libcodebrix_graphicscore_shader.so
                       osx-arm64, osx-x64:
                         libcodebrix_graphicscore_shader.dylib
                       win-x64, win-arm64:
                         codebrix_graphicscore_shader.dll
                     each with LICENSE-CodeBrixGraphicsCoreShader.txt beside it

Requirements at run time:
  Linux    a glibc-based distribution with glibc 2.28 or later (x64, arm64) or
           2.34 or later (riscv64)
  macOS    macOS 11 or later
  Windows  Windows 10 or later; no Visual C++ redistributable is needed


KEY NAMESPACES / USINGS
=======================
    using CodeBrix.GraphicsCore.Shader;   // everything you call

Calling code needs no AllowUnsafeBlocks.


CORE API REFERENCE
==================

ShaderTranslator (static class)
-------------------------------
  static ShaderTranslationResult Translate(ReadOnlySpan<uint> spirv)
      Translates a module with the default options.

  static ShaderTranslationResult Translate(ReadOnlySpan<uint> spirv,
                                           ShaderTranslationOptions options)
      Translates a module. spirv is the whole module, header included, as
      32-bit words in the byte order of this machine. Never returns null.
      Throws ArgumentNullException when options is null and
      DllNotFoundException when the native library is missing (ERROR MODEL).

  static string NagaVersion { get; }
      The version of the translator inside the native library, as text such as
      "1.2.3". Loads the native library, so reading it at start-up is also a
      check that the library is there.

ShaderTranslationOptions (sealed class; init-only properties)
-------------------------------------------------------------
  new ShaderTranslationOptions() is the default. One instance can be used for
  any number of calls and from any thread.

  bool Validate                      default true
      Checks the module before the WGSL is written. With false, a wrong module
      can become wrong WGSL, and features WebGPU does not have (push constants,
      for example) are written in the translator's own dialect, which WebGPU
      implementations refuse. Leave it on.

  bool AdjustCoordinateSpace         default false
      Negates the Y of every position a vertex shader writes, which turns
      Vulkan's clip space into WebGPU's. Set it for modules written for Vulkan
      unless the module, or your code (a flipped viewport, a flipped projection
      matrix), already does that. It flips the winding order of triangles too.

  bool DisableDerivativeUniformity   default false
      Starts the WGSL with "diagnostic(off, derivative_uniformity);", so that
      WebGPU accepts textures sampled inside a branch, as Vulkan does.

  bool AllowLosses                   default false
      Translates a module even when its WGSL would not mean the same; the losses
      are in Warnings then. See LOSSES.

  bool UniformBufferStandardLayout   default false
      Says that the WGSL is for a WebGPU implementation with the WGSL language
      feature uniform_buffer_standard_layout. Uniform buffers may then be laid
      out like storage buffers. Without it a module with arrays or structures in
      a uniform buffer that do not lie at multiples of 16 bytes fails with
      ValidationFailed. Ask the implementation (navigator.gpu
      .wgslLanguageFeatures, or its native counterpart) before setting it.

  ShaderFeatures Features            default ShaderFeatures.None
      The optional features of the WebGPU device the WGSL is for. Throws
      ArgumentOutOfRangeException for a bit that is not a feature.

  int MaxInputWords                  default DefaultMaxInputWords
      The longest module that is translated, in 32-bit words; a longer one comes
      back as TooLarge. 1 to HighestMaxInputWords, else
      ArgumentOutOfRangeException.

  int MaxOutputBytes                 default DefaultMaxOutputBytes
      The longest WGSL that is returned, in bytes of UTF-8; longer WGSL comes
      back as TooLarge. 1 to HighestMaxOutputBytes, else
      ArgumentOutOfRangeException.

  const int DefaultMaxInputWords     524,288 words (2 MiB)
  const int HighestMaxInputWords     4,194,304 words (16 MiB)
  const int DefaultMaxOutputBytes    64 MiB
  const int HighestMaxOutputBytes    512 MiB

ShaderFeatures ([Flags] enum)
-----------------------------
  Declare exactly the features the WebGPU device was created with. A module that
  uses one that is not declared fails with ValidationFailed.

  None                   0      only what every WebGPU device can do
  ShaderF16              0x01   shader-f16: 16-bit floating-point types
  ClipDistances          0x02   clip-distances
  DualSourceBlending     0x04   dual-source-blending
  PrimitiveIndex         0x08   primitive-index, in a fragment shader
  Subgroups              0x10   subgroups
  Norm16StorageTextures  0x20   texture-formats-tier1: storage textures with
                                16-bit normalized formats

ShaderTranslationResult (sealed class)
--------------------------------------
  bool Success                       Status == ShaderTranslationStatus.Ok
  ShaderTranslationStatus Status     how the translation ended
  string Wgsl                        the WGSL; "" unless Success
  string Message                     why it failed, in one line of English; ""
                                     when it succeeded
  IReadOnlyList<string> Warnings     what the translator warned about, whether
                                     or not it succeeded; never null. After a
                                     success these name parts of the module that
                                     were passed over, such as a decoration the
                                     translator does not know, and the losses
                                     AllowLosses let through.

  A result is plain managed data: there is nothing to dispose.

ShaderTranslationStatus (enum)
------------------------------
  Ok                0  the WGSL is there
  InvalidInput      1  the words could not be read as a well-formed module. A
                       valid module can end here too, when it refers to
                       something the translator passed over - a combined
                       image-sampler, for example
  Unsupported       2  the module uses something the translator cannot
                       translate, or would translate into WGSL that means
                       something else (LOSSES)
  InternalError     3  a fault inside the translator, caught before it could do
                       harm; the process is fine and the next call works
  TooLarge          4  the module, its WGSL or the memory a translation could
                       need is over a limit
  ValidationFailed  5  the module was read, but it is wrong, or it uses a
                       feature that Features does not declare or WebGPU does not
                       have

WHAT THE WGSL LOOKS LIKE
------------------------
  * A SPIR-V DescriptorSet becomes @group, a Binding becomes @binding, and a
    Location becomes @location, each with the same number.
  * An entry point keeps its execution model: @vertex, @fragment or @compute. An
    entry point named main stays main.
  * Other names come from the module's debug names when it has them and are made
    up when it has not; do not rely on them.
  * An "enable" directive for a feature the module uses is written at the top.

LOSSES
------
  Some modules can be translated only into WGSL that would do something else.
  The ones that are found come back as Unsupported, with a message that starts
  "the WGSL would not mean the same" and names what would be lost:

  * a uniform or storage block whose member offsets or array strides are not the
    ones WGSL gives it
  * an array of blocks
  * image operands and barrier scopes the translator does not know
  * early fragment tests
  * the signed remainder OpSMod

  With AllowLosses = true the module is translated all the same and each loss is
  an entry of Warnings. Use that only to look at the WGSL, or when you know that
  the difference does not matter for the shader.

  NOT FOUND, and translated wrongly without a word. If your modules can contain
  these, change them before the translation or do not use the result:

  * a store to a row-major matrix (it is not transposed), and reading a whole
    structure that contains one
  * NonWritable on the members of a storage block (it is ignored)
  * an integer whose type has another sign than the instruction means (OpSDiv,
    OpSRem, the right shifts, OpConvertSToF, the signed and unsigned minima and
    maxima go by the type)
  * a switch in which a case and the default share one block, a switch whose
    default is the continue block of a loop, and leaving a loop from inside a
    switch
  * a depth comparison with a projective coordinate (the reference value is not
    divided), one at a level of detail other than 0 (taken as 0), and reading a
    depth image without a comparison (the depth comes in every component)
  * the layer of an arrayed image (cut off, not rounded), a WorkgroupSize
    constant (only LocalSize counts), and Component decorations

ERROR MODEL
-----------
  What is wrong with a MODULE is in the result. Exceptions are for wrong calls
  and a wrong installation:

  ArgumentNullException        options is null
  ArgumentOutOfRangeException  an option is set to a value out of its range
  DllNotFoundException         the native library could not be loaded. The
                               message names the library and the folder it
                               belongs in:
                                 The native library
                                 libcodebrix_graphicscore_shader.so of
                                 CodeBrix.GraphicsCore.Shader could not be
                                 loaded. The package
                                 CodeBrix.GraphicsCore.Shader
                                 .ApacheLicenseForever has it in
                                 runtimes/linux-x64/native/: check that it was
                                 deployed with the application, ...
                               The other causes are a system older than the
                               requirements above, a platform the package has no
                               library for (the message says so), and a library
                               of another, incompatible version.
                               Once it has been thrown, every later call in the
                               process throws it again.

  The library is looked for where .NET looks for native libraries (NuGet's files
  for the running platform included), then under runtimes/<rid>/native/ beside
  the application.

THREADING
---------
  Every member may be used from any number of threads at once. A call blocks
  until its translation is done; there is no asynchronous version and no
  cancellation - wrap it in Task.Run to keep a user interface responsive.


COMPLETE EXAMPLES
=================

1. TRANSLATE A FILE
    using System;
    using System.IO;
    using System.Runtime.InteropServices;
    using CodeBrix.GraphicsCore.Shader;

    byte[] bytes = File.ReadAllBytes("shader.spv");
    if (bytes.Length % 4 != 0)
    {
        throw new InvalidDataException("A SPIR-V file consists of 4-byte words.");
    }

    ShaderTranslationResult result =
        ShaderTranslator.Translate(MemoryMarshal.Cast<byte, uint>(bytes));
    if (!result.Success)
    {
        throw new InvalidDataException($"{result.Status}: {result.Message}");
    }

    File.WriteAllText("shader.wgsl", result.Wgsl);

2. A VULKAN SHADER FOR A KNOWN DEVICE
    using System;
    using CodeBrix.GraphicsCore.Shader;

    static class VulkanShaders
    {
        private static readonly ShaderTranslationOptions Options = new()
        {
            AdjustCoordinateSpace = true,
            DisableDerivativeUniformity = true,
            Features = ShaderFeatures.ShaderF16 | ShaderFeatures.Subgroups,
        };

        public static string ToWgsl(ReadOnlySpan<uint> spirv)
        {
            ShaderTranslationResult result = ShaderTranslator.Translate(spirv, Options);
            foreach (string warning in result.Warnings)
            {
                Console.Error.WriteLine("shader warning: " + warning);
            }

            return result.Success
                ? result.Wgsl
                : throw new NotSupportedException($"{result.Status}: {result.Message}");
        }
    }

3. CHECK AT START-UP THAT THE NATIVE LIBRARY LOADS
    using System;
    using CodeBrix.GraphicsCore.Shader;

    try
    {
        Console.WriteLine("shader translator " + ShaderTranslator.NagaVersion);
    }
    catch (DllNotFoundException exception)
    {
        Console.Error.WriteLine(exception.Message);
        return 1;
    }

    return 0;


MINIMUM VIABLE PROJECT TEMPLATE
===============================
MyShaderTool.csproj (put the current versions in; "dotnet add package" does):

    <Project Sdk="Microsoft.NET.Sdk">
      <PropertyGroup>
        <OutputType>Exe</OutputType>
        <TargetFramework>net10.0</TargetFramework>
      </PropertyGroup>
      <ItemGroup>
        <PackageReference Include="CodeBrix.GraphicsCore.Shader.ApacheLicenseForever" Version="..." />
      </ItemGroup>
    </Project>

Program.cs:

    using System;
    using System.IO;
    using System.Runtime.InteropServices;
    using CodeBrix.GraphicsCore.Shader;

    var result = ShaderTranslator.Translate(
        MemoryMarshal.Cast<byte, uint>(File.ReadAllBytes(args[0])));
    Console.WriteLine(result.Success ? result.Wgsl : $"{result.Status}: {result.Message}");


PERFORMANCE TIPS
================
  * Keep the WGSL. The same module and options always give the same text, so
    translate a module once and cache the result by its words.
  * Translate several modules in parallel (Parallel.ForEach): the calls do not
    wait for each other.
  * Each call runs on a short-lived thread of its own, with a stack sized by the
    module's length. That costs little beside a real shader, but it makes
    calling Translate for the same module every frame a waste.
  * Leave Validate on. An error found here comes with the module's own message
    instead of one about generated WGSL.


COMMON PITFALLS TO AVOID
========================
  * LEAVING THE NATIVE LIBRARY BEHIND. When the output of a build is copied by
    hand, its runtimes/ folder has to go along; without it the first call throws
    DllNotFoundException. Read ShaderTranslator.NagaVersion at start-up to find
    out early.
  * NOT LOOKING AT Success. Translate does not throw for a bad module; Wgsl is
    just "". Check Success (or Status) and report Message.
  * PASSING BYTES IN THE WRONG ORDER. The words are in this machine's byte
    order. A module that starts with the bytes 07 23 02 03 was written
    big-endian: swap each word on a little-endian machine. One that starts with
    03 02 23 07 is right there.
  * COMBINED IMAGE-SAMPLERS (GLSL's sampler2D). WebGPU has none, and the
    translator does not split them: the module ends as InvalidInput. Compile the
    shader with separate textures and samplers (texture2D and sampler in GLSL).
  * PUSH CONSTANTS. WebGPU has none: the module ends as ValidationFailed. Use a
    uniform buffer.
  * AN UPSIDE-DOWN PICTURE. The Y axis of clip space points the other way in
    Vulkan. Set AdjustCoordinateSpace, or flip it yourself - not both.
  * DECLARING FEATURES THE DEVICE DOES NOT HAVE. The translation succeeds and
    the WebGPU implementation refuses the WGSL. Declare what the device was
    created with.
  * TURNING AllowLosses ON TO MAKE A MODULE PASS. The WGSL then does something
    else than the module. Read the message and change the shader.
  * SEARCHING THE WGSL FOR NAMES. Variables and functions may be renamed. Bind
    by group, binding and location.
  * EXPECTING PROTECTION FROM EVERY HOSTILE MODULE. Panics, deep nesting and the
    known ways to multiply memory are caught, but nothing limits the memory or
    the time of a translation in general. Translate modules from strangers in a
    process you can afford to lose.


WHAT THIS PACKAGE DOES NOT DO
=============================
  * It does not translate WGSL to SPIR-V, and it reads and writes no other
    language (no GLSL, HLSL or MSL).
  * It does not compile, run or check the WGSL on a GPU.
  * It does not report a module's bindings, inputs or outputs (no reflection).
  * It does not change a module so that it can be translated: it does not split
    combined image-samplers or replace push constants.
  * It has native libraries for the seven platforms above only (no Android, no
    32-bit, no musl).


WORKING EXAMPLES ON GITHUB
==========================
  Translating, options, statuses, limits, damaged modules, many threads:
    https://github.com/ellisnet/CodeBrix.GraphicsCore.Shader/blob/main/tests/CodeBrix.GraphicsCore.Shader.Tests/ShaderTranslatorTests.cs
  SPIR-V modules assembled word by word:
    https://github.com/ellisnet/CodeBrix.GraphicsCore.Shader/blob/main/tests/CodeBrix.GraphicsCore.Shader.Tests/SpirvModule.cs
  Finding the native library, and the message when it is missing:
    https://github.com/ellisnet/CodeBrix.GraphicsCore.Shader/blob/main/tests/CodeBrix.GraphicsCore.Shader.Tests/Internal/ShaderNativeTests.cs


QUICK REFERENCE CARD
====================
  Translate       ShaderTranslator.Translate(words)
                  ShaderTranslator.Translate(words, options)
  Words           MemoryMarshal.Cast<byte, uint>(File.ReadAllBytes(path))
  Result          .Success  .Status  .Wgsl  .Message  .Warnings
  Statuses        Ok, InvalidInput, Unsupported, InternalError, TooLarge,
                  ValidationFailed
  Options         Validate (true), AdjustCoordinateSpace,
                  DisableDerivativeUniformity, AllowLosses,
                  UniformBufferStandardLayout, Features, MaxInputWords,
                  MaxOutputBytes
  Features        ShaderF16, ClipDistances, DualSourceBlending, PrimitiveIndex,
                  Subgroups, Norm16StorageTextures
  Native check    ShaderTranslator.NagaVersion (DllNotFoundException when the
                  native library is missing)
  Threads         any number at once; each call blocks
  Target          .NET 10 or later; natives for linux-x64/arm64/riscv64,
                  osx-arm64/x64, win-x64/arm64, all in the package
  License         Apache-2.0


================================================================================
END OF AGENT-README
================================================================================
