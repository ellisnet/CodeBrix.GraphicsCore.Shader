using CodeBrix.GraphicsCore.Shader.Internal;
using CodeBrix.GraphicsCore.Shader.MacOSArm64;
using SilverAssertions;
using Xunit;

namespace CodeBrix.GraphicsCore.Shader.Tests;

public class MacOSArm64RuntimeTests
{
    [Fact]
    public void RuntimeIdentifier_is_osx_arm64()
        => MacOSArm64Runtime.RuntimeIdentifier.Should().Be("osx-arm64");

    [Fact]
    public void ShaderLibraryFileName_is_the_file_the_library_loads()
    {
        //Assert
        MacOSArm64Runtime.ShaderLibraryFileName.Should().Be("libcodebrix_graphicscore_shader.dylib");
        MacOSArm64Runtime.ShaderLibraryFileName.Should().Be(ShaderNative.FileNameOfLibrary(MacOSArm64Runtime.RuntimeIdentifier));
    }

    [Fact]
    public void ShaderLibraryLicenseFileName_names_the_library()
        => MacOSArm64Runtime.ShaderLibraryLicenseFileName.Should().Be("LICENSE-CodeBrixGraphicsCoreShader.txt");

    [Fact]
    public void platform_package_is_the_one_the_library_names()
        => ShaderNative.PlatformPackages[MacOSArm64Runtime.RuntimeIdentifier].Should().Be(typeof(MacOSArm64Runtime).Assembly.GetName().Name + ".ApacheLicenseForever");
}
