# CodeBrix.GraphicsCore.Shader

A cross-platform .NET library that translates SPIR-V shader modules to WGSL, the shading language of WebGPU, and says clearly why when a module cannot be translated.
CodeBrix.GraphicsCore.Shader is provided as a .NET 10 library and associated `CodeBrix.GraphicsCore.Shader.ApacheLicenseForever` NuGet package.

CodeBrix.GraphicsCore.Shader supports applications and assemblies that target Microsoft .NET version 10.0 and later.
Microsoft .NET version 10.0 is a Long-Term Supported (LTS) version of .NET, and was released on Nov 11, 2025; and will be actively supported by Microsoft until Nov 14, 2028.
Please update your C#/.NET code and projects to the latest LTS version of Microsoft .NET.

## Installation

```
dotnet add package CodeBrix.GraphicsCore.Shader.ApacheLicenseForever
```

Note that the NuGet package ID and the namespace are different - there is no package named plain `CodeBrix.GraphicsCore.Shader`:

* NuGet package ID: `CodeBrix.GraphicsCore.Shader.ApacheLicenseForever`
* Assembly and primary namespace: `CodeBrix.GraphicsCore.Shader` - i.e. `using CodeBrix.GraphicsCore.Shader;`

XML documentation (IntelliSense) ships alongside the assembly.

CodeBrix.GraphicsCore.Shader has no dependencies other than .NET and its own native library. The native library is not in this package. An application adds the platform package for each platform it runs on itself:

| Platform | Package |
|---|---|
| Linux x64 | `CodeBrix.GraphicsCore.Shader.LinuxX64.ApacheLicenseForever` |
| Linux arm64 | `CodeBrix.GraphicsCore.Shader.LinuxArm64.ApacheLicenseForever` |
| Linux riscv64 | `CodeBrix.GraphicsCore.Shader.LinuxRiscv64.ApacheLicenseForever` |
| macOS arm64 (Apple Silicon) | `CodeBrix.GraphicsCore.Shader.MacOSArm64.ApacheLicenseForever` |
| macOS x64 (Intel) | `CodeBrix.GraphicsCore.Shader.MacOSX64.ApacheLicenseForever` |
| Windows x64 | `CodeBrix.GraphicsCore.Shader.WindowsX64.ApacheLicenseForever` |
| Windows arm64 | `CodeBrix.GraphicsCore.Shader.WindowsArm64.ApacheLicenseForever` |

For example, for Linux x64:

```
dotnet add package CodeBrix.GraphicsCore.Shader.LinuxX64.ApacheLicenseForever
```

Without the matching package the project still compiles, and the first translation fails with a `DllNotFoundException` that names the package to add.

## CodeBrix.GraphicsCore.Shader supports:

* Translating SPIR-V modules to WGSL text, with one call
* Vertex, fragment and compute shaders
* Results instead of exceptions - a damaged or untranslatable module comes back with a status and a message
* Refusing a module whose WGSL would mean something else, unless the caller allows it
* Validation against what WebGPU can do, with the optional features the caller declares
* Vulkan's or WebGPU's clip space, on request
* Limits on the size of the input and of the output
* Translating on any number of threads at once

## Sample Code

### Translate a SPIR-V file to WGSL

```csharp
using System;
using System.IO;
using System.Runtime.InteropServices;
using CodeBrix.GraphicsCore.Shader;

var words = MemoryMarshal.Cast<byte, uint>(File.ReadAllBytes("shader.spv"));
var result = ShaderTranslator.Translate(words);
if (result.Success)
{
    Console.WriteLine(result.Wgsl);
}
else
{
    Console.WriteLine($"{result.Status}: {result.Message}");
}
```

### Choose how a module is translated

```csharp
var options = new ShaderTranslationOptions
{
    AdjustCoordinateSpace = true,         // the module was written for Vulkan's clip space
    Features = ShaderFeatures.ShaderF16,  // what the WebGPU device was created with
};
var result = ShaderTranslator.Translate(words, options);
```

## Documentation

The NuGet package includes `AGENT-README.txt`, a complete API reference and usage guide written for AI coding agents - point your agent at that file when it is writing code against this library.

Additional sample code and usage examples are available in the `CodeBrix.GraphicsCore.Shader.Tests` project:
https://github.com/ellisnet/CodeBrix.GraphicsCore.Shader/tree/main/tests/CodeBrix.GraphicsCore.Shader.Tests

## License

CodeBrix.GraphicsCore.Shader is licensed under the Apache License 2.0 - see the
[LICENSE](https://github.com/ellisnet/CodeBrix.GraphicsCore.Shader/blob/main/LICENSE) file.

For licensing and provenance information about the open source code included in
this package, see [THIRD-PARTY-NOTICES.txt](https://github.com/ellisnet/CodeBrix.GraphicsCore.Shader/blob/main/THIRD-PARTY-NOTICES.txt).
