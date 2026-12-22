using CodeBrix.GraphicsCore.Shader.Internal;
using CodeBrix.GraphicsCore.Shader.LinuxArm64;
using SilverAssertions;
using Xunit;

namespace CodeBrix.GraphicsCore.Shader.Tests;

public class LinuxArm64RuntimeTests
{
    [Fact]
    public void RuntimeIdentifier_is_linux_arm64()
        => LinuxArm64Runtime.RuntimeIdentifier.Should().Be("linux-arm64");

    [Fact]
    public void ShaderLibraryFileName_is_the_file_the_library_loads()
    {
        //Assert
        LinuxArm64Runtime.ShaderLibraryFileName.Should().Be("libcodebrix_graphicscore_shader.so");
        LinuxArm64Runtime.ShaderLibraryFileName.Should().Be(ShaderNative.FileNameOfLibrary(LinuxArm64Runtime.RuntimeIdentifier));
    }

    [Fact]
    public void ShaderLibraryLicenseFileName_names_the_library()
        => LinuxArm64Runtime.ShaderLibraryLicenseFileName.Should().Be("LICENSE-CodeBrixGraphicsCoreShader.txt");

    [Fact]
    public void platform_package_is_the_one_the_library_names()
        => ShaderNative.PlatformPackages[LinuxArm64Runtime.RuntimeIdentifier].Should().Be(typeof(LinuxArm64Runtime).Assembly.GetName().Name + ".ApacheLicenseForever");
}
