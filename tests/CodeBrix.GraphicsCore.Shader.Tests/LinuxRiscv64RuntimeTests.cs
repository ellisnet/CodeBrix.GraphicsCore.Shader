using CodeBrix.GraphicsCore.Shader.Internal;
using CodeBrix.GraphicsCore.Shader.LinuxRiscv64;
using SilverAssertions;
using Xunit;

namespace CodeBrix.GraphicsCore.Shader.Tests;

public class LinuxRiscv64RuntimeTests
{
    [Fact]
    public void RuntimeIdentifier_is_linux_riscv64()
        => LinuxRiscv64Runtime.RuntimeIdentifier.Should().Be("linux-riscv64");

    [Fact]
    public void ShaderLibraryFileName_is_the_file_the_library_loads()
    {
        //Assert
        LinuxRiscv64Runtime.ShaderLibraryFileName.Should().Be("libcodebrix_graphicscore_shader.so");
        LinuxRiscv64Runtime.ShaderLibraryFileName.Should().Be(ShaderNative.FileNameOfLibrary(LinuxRiscv64Runtime.RuntimeIdentifier));
    }

    [Fact]
    public void ShaderLibraryLicenseFileName_names_the_library()
        => LinuxRiscv64Runtime.ShaderLibraryLicenseFileName.Should().Be("LICENSE-CodeBrixGraphicsCoreShader.txt");

    [Fact]
    public void platform_package_is_the_one_the_library_names()
        => ShaderNative.PlatformPackages[LinuxRiscv64Runtime.RuntimeIdentifier].Should().Be(typeof(LinuxRiscv64Runtime).Assembly.GetName().Name + ".ApacheLicenseForever");
}
