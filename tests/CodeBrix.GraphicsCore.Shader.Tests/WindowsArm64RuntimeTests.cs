using CodeBrix.GraphicsCore.Shader.Internal;
using CodeBrix.GraphicsCore.Shader.WindowsArm64;
using SilverAssertions;
using Xunit;

namespace CodeBrix.GraphicsCore.Shader.Tests;

public class WindowsArm64RuntimeTests
{
    [Fact]
    public void RuntimeIdentifier_is_win_arm64()
        => WindowsArm64Runtime.RuntimeIdentifier.Should().Be("win-arm64");

    [Fact]
    public void ShaderLibraryFileName_is_the_file_the_library_loads()
    {
        //Assert
        WindowsArm64Runtime.ShaderLibraryFileName.Should().Be("codebrix_graphicscore_shader.dll");
        WindowsArm64Runtime.ShaderLibraryFileName.Should().Be(ShaderNative.FileNameOfLibrary(WindowsArm64Runtime.RuntimeIdentifier));
    }

    [Fact]
    public void ShaderLibraryLicenseFileName_names_the_library()
        => WindowsArm64Runtime.ShaderLibraryLicenseFileName.Should().Be("LICENSE-CodeBrixGraphicsCoreShader.txt");

    [Fact]
    public void platform_package_is_the_one_the_library_names()
        => ShaderNative.PlatformPackages[WindowsArm64Runtime.RuntimeIdentifier].Should().Be(typeof(WindowsArm64Runtime).Assembly.GetName().Name + ".ApacheLicenseForever");
}
