namespace CodeBrix.GraphicsCore.Shader.LinuxRiscv64;

/// <summary>
/// Names of the Linux riscv64 runtime this package targets and of the native library it carries.
/// </summary>
/// <remarks>
/// The package places the native library in the standard NuGet <c>runtimes/linux-riscv64/native/</c> folder with its
/// licence text beside it, so NuGet copies both into the output of an application that runs on Linux riscv64: under
/// <c>runtimes/linux-riscv64/native/</c> in a build for any runtime, directly into the output folder in a build or
/// publish for <c>linux-riscv64</c>.
/// </remarks>
public static class LinuxRiscv64Runtime
{
    /// <summary>
    /// The .NET runtime identifier of the platform this package supports: <c>linux-riscv64</c>.
    /// </summary>
    public const string RuntimeIdentifier = "linux-riscv64";

    /// <summary>
    /// The file name of the native library: <c>libcodebrix_graphicscore_shader.so</c>.
    /// </summary>
    public const string ShaderLibraryFileName = "libcodebrix_graphicscore_shader.so";

    /// <summary>
    /// The file name of the licence text beside the native library:
    /// <c>LICENSE-CodeBrixGraphicsCoreShader.txt</c>. It covers the library and the third-party code linked into it.
    /// </summary>
    public const string ShaderLibraryLicenseFileName = "LICENSE-CodeBrixGraphicsCoreShader.txt";
}
