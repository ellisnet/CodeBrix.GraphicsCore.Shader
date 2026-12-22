using CodeBrix.GraphicsCore.Shader.Internal;
using CodeBrix.GraphicsCore.Shader.LinuxX64;
using SilverAssertions;
using Xunit;

namespace CodeBrix.GraphicsCore.Shader.Tests;

public class LinuxX64RuntimeTests
{
    [Fact]
    public void RuntimeIdentifier_is_linux_x64()
        => LinuxX64Runtime.RuntimeIdentifier.Should().Be("linux-x64");

    [Fact]
    public void ShaderLibraryFileName_is_the_file_the_library_loads()
    {
        //Assert
        LinuxX64Runtime.ShaderLibraryFileName.Should().Be("libcodebrix_graphicscore_shader.so");
        LinuxX64Runtime.ShaderLibraryFileName.Should().Be(ShaderNative.FileNameOfLibrary(LinuxX64Runtime.RuntimeIdentifier));
    }

    [Fact]
    public void ShaderLibraryLicenseFileName_names_the_library()
        => LinuxX64Runtime.ShaderLibraryLicenseFileName.Should().Be("LICENSE-CodeBrixGraphicsCoreShader.txt");

    [Fact]
    public void platform_package_is_the_one_the_library_names()
        => ShaderNative.PlatformPackages[LinuxX64Runtime.RuntimeIdentifier].Should().Be(typeof(LinuxX64Runtime).Assembly.GetName().Name + ".ApacheLicenseForever");
}
