using System;
using System.Collections.Generic;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;

namespace CodeBrix.GraphicsCore.Shader.Internal;

/// <summary>
/// The C interface of the native library (shader-native-tools/crates/codebrix-graphicscore-shader/include/).
/// </summary>
internal static unsafe class ShaderNative
{
    internal const string LibraryName = "codebrix_graphicscore_shader";

    /// <summary>The major version of the C interface this code is written for.</summary>
    private const uint AbiMajor = 1;

    /// <summary>The platform packages, by the runtime identifier each is for.</summary>
    internal static readonly IReadOnlyDictionary<string, string> PlatformPackages =
        new Dictionary<string, string>(StringComparer.Ordinal)
        {
            ["linux-x64"] = "CodeBrix.GraphicsCore.Shader.LinuxX64.ApacheLicenseForever",
            ["linux-arm64"] = "CodeBrix.GraphicsCore.Shader.LinuxArm64.ApacheLicenseForever",
            ["linux-riscv64"] = "CodeBrix.GraphicsCore.Shader.LinuxRiscv64.ApacheLicenseForever",
            ["osx-arm64"] = "CodeBrix.GraphicsCore.Shader.MacOSArm64.ApacheLicenseForever",
            ["osx-x64"] = "CodeBrix.GraphicsCore.Shader.MacOSX64.ApacheLicenseForever",
            ["win-x64"] = "CodeBrix.GraphicsCore.Shader.WindowsX64.ApacheLicenseForever",
            ["win-arm64"] = "CodeBrix.GraphicsCore.Shader.WindowsArm64.ApacheLicenseForever",
        };

    private static readonly Lazy<string> Loaded = new(Load);

    /// <summary><c>cbshader_options</c>.</summary>
    [StructLayout(LayoutKind.Sequential)]
    internal struct Options
    {
        public uint StructSize;
        public uint Flags;
        public uint Features;
        public uint MaxInputWords;
        public ulong MaxOutputBytes;
    }

    /// <summary>naga's version.</summary>
    internal static string NagaVersion => Loaded.Value;

    /// <summary>Loads the library if that has not happened yet.</summary>
    /// <exception cref="DllNotFoundException">The library is missing.</exception>
    internal static void EnsureLoaded() => _ = Loaded.Value;

    /// <summary>
    /// The runtime identifier of the running process as packages use it; the one .NET reports can name a distribution.
    /// </summary>
    internal static string PortableRuntimeIdentifier =>
        (OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux")
        + "-" + RuntimeInformation.ProcessArchitecture.ToString().ToLowerInvariant();

    private static string Load()
    {
        NativeLibrary.SetDllImportResolver(typeof(ShaderNative).Assembly, Resolve);
        var version = cbshader_abi_version();
        if (version >> 16 != AbiMajor)
        {
            throw new DllNotFoundException(
                $"The native library {LibraryName} has interface version {version >> 16}.{version & 0xffff}, this "
                + $"assembly needs version {AbiMajor}. Use the platform package of the same version as "
                + "CodeBrix.GraphicsCore.Shader.");
        }
        return Marshal.PtrToStringUTF8((IntPtr)cbshader_naga_version());
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (name != LibraryName)
        {
            return IntPtr.Zero;
        }
        return Find(assembly, searchPath, AppContext.BaseDirectory, PortableRuntimeIdentifier);
    }

    /// <summary>
    /// Finds the library where .NET looks for it, else under <c>runtimes/</c> beside the application, where a project
    /// reference to the platform package's project puts it.
    /// </summary>
    internal static IntPtr Find(
        Assembly assembly, DllImportSearchPath? searchPath, string baseDirectory, string runtimeIdentifier)
    {
        if (assembly != null && NativeLibrary.TryLoad(LibraryName, assembly, searchPath, out var library))
        {
            return library;
        }
        if (NativeLibrary.TryLoad(PathOfLibrary(baseDirectory, runtimeIdentifier), out library))
        {
            return library;
        }
        throw new DllNotFoundException(MissingMessage(runtimeIdentifier));
    }

    /// <summary>The file name of the library on the platform of a runtime identifier.</summary>
    internal static string FileNameOfLibrary(string runtimeIdentifier) =>
        runtimeIdentifier.StartsWith("win-", StringComparison.Ordinal) ? $"{LibraryName}.dll"
        : runtimeIdentifier.StartsWith("osx-", StringComparison.Ordinal) ? $"lib{LibraryName}.dylib"
        : $"lib{LibraryName}.so";

    /// <summary>Where the library is under a folder that holds the platform package's files.</summary>
    internal static string PathOfLibrary(string baseDirectory, string runtimeIdentifier) =>
        Path.Combine(baseDirectory, "runtimes", runtimeIdentifier, "native", FileNameOfLibrary(runtimeIdentifier));

    internal static string MissingMessage(string runtimeIdentifier) =>
        $"The native library {FileNameOfLibrary(runtimeIdentifier)} of CodeBrix.GraphicsCore.Shader could not be loaded. "
        + (PlatformPackages.TryGetValue(runtimeIdentifier, out var package)
            ? $"Add the package {package} to the application."
            : $"CodeBrix.GraphicsCore.Shader has no platform package for {runtimeIdentifier}.");

    [DllImport(LibraryName)]
    internal static extern uint cbshader_abi_version();

    [DllImport(LibraryName)]
    internal static extern byte* cbshader_naga_version();

    [DllImport(LibraryName)]
    internal static extern IntPtr cbshader_translate(uint* words, nuint wordCount, Options* options);

    [DllImport(LibraryName)]
    internal static extern uint cbshader_result_status(IntPtr result);

    [DllImport(LibraryName)]
    internal static extern byte* cbshader_result_wgsl(IntPtr result, nuint* length);

    [DllImport(LibraryName)]
    internal static extern byte* cbshader_result_message(IntPtr result, nuint* length);

    [DllImport(LibraryName)]
    internal static extern byte* cbshader_result_warnings(IntPtr result, nuint* length);

    [DllImport(LibraryName)]
    internal static extern void cbshader_result_free(IntPtr result);
}
