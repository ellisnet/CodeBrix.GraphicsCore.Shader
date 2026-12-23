using System;
using System.IO;
using CodeBrix.GraphicsCore.Shader.Internal;
using SilverAssertions;
using Xunit;

namespace CodeBrix.GraphicsCore.Shader.Tests.Internal;

public class ShaderNativeTests
{
    private const string LicenseFileName = "LICENSE-CodeBrixGraphicsCoreShader.txt";

    public static TheoryData<string> RuntimeIdentifiers => [.. ShaderNative.SupportedRuntimeIdentifiers];

    [Theory]
    [MemberData(nameof(RuntimeIdentifiers))]
    public void Find_names_the_library_and_its_folder_when_it_is_missing(string runtimeIdentifier)
    {
        //Arrange
        var nowhere = Path.Combine(AppContext.BaseDirectory, "nothing");

        //Act
        var act = () => ShaderNative.Find(null, null, nowhere, runtimeIdentifier);

        //Assert
        var message = act.Should().Throw<DllNotFoundException>().Which.Message;
        message.Should().Contain($"runtimes/{runtimeIdentifier}/native/");
        message.Should().Contain(ShaderNative.FileNameOfLibrary(runtimeIdentifier));
    }

    [Fact]
    public void Find_says_so_when_there_is_no_library_for_the_platform()
    {
        //Act
        var act = () => ShaderNative.Find(null, null, AppContext.BaseDirectory, "linux-loongarch64");

        //Assert
        act.Should().Throw<DllNotFoundException>()
            .Which.Message.Should().Contain("no native library for linux-loongarch64");
    }

    [Fact]
    public void Find_loads_the_library_under_runtimes()
        => ShaderNative.Find(null, null, AppContext.BaseDirectory, ShaderNative.PortableRuntimeIdentifier)
            .Should().NotBe(IntPtr.Zero);

    [Theory]
    [InlineData("linux-x64", "libcodebrix_graphicscore_shader.so")]
    [InlineData("linux-arm64", "libcodebrix_graphicscore_shader.so")]
    [InlineData("linux-riscv64", "libcodebrix_graphicscore_shader.so")]
    [InlineData("osx-arm64", "libcodebrix_graphicscore_shader.dylib")]
    [InlineData("osx-x64", "libcodebrix_graphicscore_shader.dylib")]
    [InlineData("win-x64", "codebrix_graphicscore_shader.dll")]
    [InlineData("win-arm64", "codebrix_graphicscore_shader.dll")]
    public void PathOfLibrary_is_the_folder_and_name_the_package_has(string runtimeIdentifier, string file)
        => ShaderNative.PathOfLibrary("app", runtimeIdentifier)
            .Should().Be(Path.Combine("app", "runtimes", runtimeIdentifier, "native", file));

    [Fact]
    public void PortableRuntimeIdentifier_is_a_supported_one()
        => ShaderNative.SupportedRuntimeIdentifiers.Should().Contain(ShaderNative.PortableRuntimeIdentifier);

    [Theory]
    [MemberData(nameof(RuntimeIdentifiers))]
    public void every_platform_has_its_native_library_and_licence(string runtimeIdentifier)
    {
        //Arrange
        var library = ShaderNative.PathOfLibrary(AppContext.BaseDirectory, runtimeIdentifier);

        //Assert
        File.Exists(library).Should().BeTrue();
        File.ReadAllText(Path.Combine(Path.GetDirectoryName(library), LicenseFileName))
            .Should().Contain("naga " + ShaderTranslator.NagaVersion);
    }
}
