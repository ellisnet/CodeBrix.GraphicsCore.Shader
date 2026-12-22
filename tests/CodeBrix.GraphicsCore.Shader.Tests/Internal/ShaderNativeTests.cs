using System;
using System.IO;
using System.Linq;
using CodeBrix.GraphicsCore.Shader.Internal;
using SilverAssertions;
using Xunit;

namespace CodeBrix.GraphicsCore.Shader.Tests.Internal;

public class ShaderNativeTests
{
    private const string LicenseFileName = "LICENSE-CodeBrixGraphicsCoreShader.txt";

    public static TheoryData<string> RuntimeIdentifiers => [.. ShaderNative.PlatformPackages.Keys];

    [Theory]
    [MemberData(nameof(RuntimeIdentifiers))]
    public void Find_names_the_package_when_the_library_is_missing(string runtimeIdentifier)
    {
        //Arrange
        var nowhere = Path.Combine(AppContext.BaseDirectory, "nothing");

        //Act
        var act = () => ShaderNative.Find(null, null, nowhere, runtimeIdentifier);

        //Assert
        var message = act.Should().Throw<DllNotFoundException>().Which.Message;
        message.Should().Contain(ShaderNative.PlatformPackages[runtimeIdentifier]);
        message.Should().Contain(ShaderNative.FileNameOfLibrary(runtimeIdentifier));
    }

    [Fact]
    public void Find_says_so_when_there_is_no_package_for_the_platform()
    {
        //Act
        var act = () => ShaderNative.Find(null, null, AppContext.BaseDirectory, "linux-loongarch64");

        //Assert
        act.Should().Throw<DllNotFoundException>()
            .Which.Message.Should().Contain("no platform package for linux-loongarch64");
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
    public void PathOfLibrary_is_the_folder_and_name_the_platform_package_has(string runtimeIdentifier, string file)
        => ShaderNative.PathOfLibrary("app", runtimeIdentifier)
            .Should().Be(Path.Combine("app", "runtimes", runtimeIdentifier, "native", file));

    [Fact]
    public void PortableRuntimeIdentifier_has_a_platform_package()
        => ShaderNative.PlatformPackages.Keys.Should().Contain(ShaderNative.PortableRuntimeIdentifier);

    [Fact]
    public void every_native_library_has_its_licence_beside_it()
    {
        //Arrange
        var folders = ShaderNative.PlatformPackages.Keys
            .Where(rid => File.Exists(ShaderNative.PathOfLibrary(AppContext.BaseDirectory, rid)))
            .Select(rid => Path.GetDirectoryName(ShaderNative.PathOfLibrary(AppContext.BaseDirectory, rid)))
            .ToList();

        //Assert
        folders.Should().NotBeEmpty();
        foreach (var folder in folders)
        {
            File.ReadAllText(Path.Combine(folder, LicenseFileName))
                .Should().Contain("naga " + ShaderTranslator.NagaVersion);
        }
    }
}
