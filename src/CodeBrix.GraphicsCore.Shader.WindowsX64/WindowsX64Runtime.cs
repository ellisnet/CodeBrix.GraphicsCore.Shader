namespace CodeBrix.GraphicsCore.Shader.WindowsX64;

/// <summary>
/// Names of the Windows x64 runtime this package targets and of the native library it carries.
/// </summary>
/// <remarks>
/// The package places the native library in the standard NuGet <c>runtimes/win-x64/native/</c> folder with its
/// licence text beside it, so NuGet copies both into the output of an application that runs on Windows x64: under
/// <c>runtimes/win-x64/native/</c> in a build for any runtime, directly into the output folder in a build or publish
/// for <c>win-x64</c>.
/// </remarks>
public static class WindowsX64Runtime
{
    /// <summary>
    /// The .NET runtime identifier of the platform this package supports: <c>win-x64</c>.
    /// </summary>
    public const string RuntimeIdentifier = "win-x64";

    /// <summary>
    /// The file name of the native library: <c>codebrix_graphicscore_shader.dll</c>.
    /// </summary>
    public const string ShaderLibraryFileName = "codebrix_graphicscore_shader.dll";

    /// <summary>
    /// The file name of the licence text beside the native library:
    /// <c>LICENSE-CodeBrixGraphicsCoreShader.txt</c>. It covers the library and the third-party code linked into it.
    /// </summary>
    public const string ShaderLibraryLicenseFileName = "LICENSE-CodeBrixGraphicsCoreShader.txt";
}
