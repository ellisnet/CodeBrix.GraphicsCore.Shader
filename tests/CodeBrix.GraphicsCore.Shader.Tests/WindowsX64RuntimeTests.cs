using CodeBrix.GraphicsCore.Shader.Internal;
using CodeBrix.GraphicsCore.Shader.WindowsX64;
using SilverAssertions;
using Xunit;

namespace CodeBrix.GraphicsCore.Shader.Tests;

public class WindowsX64RuntimeTests
{
    [Fact]
    public void RuntimeIdentifier_is_win_x64()
        => WindowsX64Runtime.RuntimeIdentifier.Should().Be("win-x64");

    [Fact]
    public void ShaderLibraryFileName_is_the_file_the_library_loads()
    {
        //Assert
        WindowsX64Runtime.ShaderLibraryFileName.Should().Be("codebrix_graphicscore_shader.dll");
        WindowsX64Runtime.ShaderLibraryFileName.Should().Be(ShaderNative.FileNameOfLibrary(WindowsX64Runtime.RuntimeIdentifier));
    }

    [Fact]
    public void ShaderLibraryLicenseFileName_names_the_library()
        => WindowsX64Runtime.ShaderLibraryLicenseFileName.Should().Be("LICENSE-CodeBrixGraphicsCoreShader.txt");

    [Fact]
    public void platform_package_is_the_one_the_library_names()
        => ShaderNative.PlatformPackages[WindowsX64Runtime.RuntimeIdentifier].Should().Be(typeof(WindowsX64Runtime).Assembly.GetName().Name + ".ApacheLicenseForever");
}
