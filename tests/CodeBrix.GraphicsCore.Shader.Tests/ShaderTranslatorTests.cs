using System;
using System.Diagnostics;
using System.Linq;
using System.Threading.Tasks;
using SilverAssertions;
using Xunit;

namespace CodeBrix.GraphicsCore.Shader.Tests;

public class ShaderTranslatorTests
{
    private static ShaderTranslationResult Translated(uint[] spirv, ShaderTranslationOptions options)
    {
        var result = ShaderTranslator.Translate(spirv, options);
        result.Message.Should().Be("");
        result.Status.Should().Be(ShaderTranslationStatus.Ok);
        result.Success.Should().BeTrue();
        return result;
    }

    private static ShaderTranslationResult Refused(
        uint[] spirv, ShaderTranslationStatus status, ShaderTranslationOptions options = null)
    {
        var result = ShaderTranslator.Translate(spirv, options ?? new ShaderTranslationOptions());
        result.Status.Should().Be(status, result.Message);
        result.Success.Should().BeFalse();
        result.Wgsl.Should().Be("");
        result.Message.Should().NotBeEmpty();
        return result;
    }

    [Fact]
    public void Translate_turns_a_fragment_shader_into_wgsl()
    {
        //Act
        var result = ShaderTranslator.Translate(SpirvModule.WriteWhite());

        //Assert
        result.Success.Should().BeTrue();
        result.Wgsl.Should().Contain("@fragment");
        result.Wgsl.Should().Contain("fn main(");
        result.Wgsl.Should().Contain("@location(0)");
        result.Wgsl.Should().NotContain("diagnostic");
        result.Warnings.Should().BeEmpty();
    }

    [Fact]
    public void Translate_handles_textures_uniforms_and_loops()
    {
        //Act
        var wgsl = Translated(SpirvModule.Varied(), new ShaderTranslationOptions()).Wgsl;

        //Assert
        wgsl.Should().Contain("textureSample(");
        wgsl.Should().Contain("var<uniform>");
        wgsl.Should().Contain("@binding(2)");
        wgsl.Should().Contain("loop {");
    }

    [Fact]
    public void NagaVersion_names_a_version() => ShaderTranslator.NagaVersion.Should().MatchRegex(@"^\d+\.\d+\.\d+$");

    [Fact]
    public void Translate_refuses_null_options()
    {
        //Act
        var act = () => ShaderTranslator.Translate(SpirvModule.WriteWhite(), null);

        //Assert
        act.Should().Throw<ArgumentNullException>();
    }

    [Fact]
    public void AdjustCoordinateSpace_is_off_unless_asked_for()
    {
        //Arrange
        var spirv = SpirvModule.WriteWhite(vertex: true);

        //Act
        var plain = Translated(spirv, new ShaderTranslationOptions()).Wgsl;
        var adjusted = Translated(spirv, new ShaderTranslationOptions { AdjustCoordinateSpace = true }).Wgsl;

        //Assert
        plain.Should().Contain("@builtin(position)");
        plain.Should().NotContain("= -(");
        adjusted.Should().Contain("= -(");
    }

    [Fact]
    public void DisableDerivativeUniformity_puts_the_directive_first()
    {
        //Arrange
        var options = new ShaderTranslationOptions { DisableDerivativeUniformity = true };

        //Act
        var wgsl = Translated(SpirvModule.WriteWhite(), options).Wgsl;

        //Assert
        wgsl.Should().StartWith("diagnostic(off, derivative_uniformity);\n");
        wgsl.Should().EndWith(Translated(SpirvModule.WriteWhite(), new ShaderTranslationOptions()).Wgsl);
    }

    [Fact]
    public void Features_decide_whether_16_bit_floats_are_accepted()
    {
        //Arrange
        var module = new SpirvModule();
        module.Capability(9); // Float16
        uint half = module.NewId(), pointer = module.NewId(), variable = module.NewId();
        module.Declare(22, half, 16);
        module.Declare(32, pointer, 6, half);
        module.Declare(59, pointer, variable, 6);
        module.Store(SpirvModule.White);
        var spirv = module.Finish();
        var options = new ShaderTranslationOptions { Features = ShaderFeatures.ShaderF16 };

        //Assert
        Refused(spirv, ShaderTranslationStatus.ValidationFailed);
        Translated(spirv, options).Wgsl.Should().StartWith("enable f16;");
    }

    [Fact]
    public void Validate_refuses_push_constants_which_webgpu_does_not_have()
    {
        //Arrange
        var module = new SpirvModule();
        uint block = module.NewId(), pointer = module.NewId(), variable = module.NewId();
        module.Decorate(block, 2); // Block
        module.DecorateMember(block, 0, 35, 0); // Offset
        module.Declare(30, block, SpirvModule.Vec4);
        module.Declare(32, pointer, 9, block);
        module.Declare(59, pointer, variable, 9);
        module.Store(SpirvModule.White);
        var spirv = module.Finish();

        //Assert
        Refused(spirv, ShaderTranslationStatus.ValidationFailed).Message.Should().Contain("IMMEDIATES");
        Translated(spirv, new ShaderTranslationOptions { Validate = false }).Wgsl.Should().Contain("var<immediate>");
    }

    [Fact]
    public void Translate_names_a_capability_it_cannot_translate()
    {
        //Arrange
        var module = new SpirvModule();
        module.Capability(40); // InputAttachment
        module.Store(SpirvModule.White);

        //Assert
        Refused(module.Finish(), ShaderTranslationStatus.Unsupported).Message.Should().Contain("InputAttachment");
    }

    [Fact]
    public void AllowLosses_decides_about_a_block_layout_wgsl_does_not_have()
    {
        //Arrange
        var module = new SpirvModule();
        uint block = module.NewId(), pointer = module.NewId(), variable = module.NewId();
        module.Decorate(block, 2); // Block
        module.DecorateMember(block, 0, 35, 80); // Offset
        module.Decorate(variable, 34, 0);
        module.Decorate(variable, 33, 0);
        module.Declare(30, block, SpirvModule.Vec4);
        module.Declare(32, pointer, 2, block);
        module.Declare(59, pointer, variable, 2);
        module.Store(SpirvModule.White);
        var spirv = module.Finish();

        //Assert
        Refused(spirv, ShaderTranslationStatus.Unsupported).Message.Should().Contain("offset 80");
        Translated(spirv, new ShaderTranslationOptions { AllowLosses = true })
            .Warnings.Should().ContainSingle().Which.Should().Contain("offset 80");
    }

    [Fact]
    public void UniformBufferStandardLayout_accepts_a_tightly_packed_uniform_array()
    {
        //Arrange
        var module = new SpirvModule();
        uint length = module.NewId(), array = module.NewId(), block = module.NewId();
        uint pointer = module.NewId(), variable = module.NewId();
        module.Decorate(array, 6, 4); // ArrayStride
        module.Decorate(block, 2); // Block
        module.DecorateMember(block, 0, 35, 0); // Offset
        module.Decorate(variable, 34, 0); // DescriptorSet
        module.Decorate(variable, 33, 0); // Binding
        module.Declare(43, SpirvModule.Uint, length, 8);
        module.Declare(28, array, SpirvModule.Float, length);
        module.Declare(30, block, array);
        module.Declare(32, pointer, 2, block);
        module.Declare(59, pointer, variable, 2);
        module.Store(SpirvModule.White);
        var spirv = module.Finish();
        var options = new ShaderTranslationOptions { UniformBufferStandardLayout = true };

        //Assert
        Refused(spirv, ShaderTranslationStatus.ValidationFailed);
        Translated(spirv, options).Wgsl.Should().Contain("array<f32, 8>");
    }

    [Fact]
    public void Warnings_name_what_was_passed_over()
    {
        //Arrange
        var module = new SpirvModule();
        module.Decorate(SpirvModule.Output, 0); // RelaxedPrecision
        module.Store(SpirvModule.White);

        //Act
        var result = Translated(module.Finish(), new ShaderTranslationOptions());

        //Assert
        result.Warnings.Should().ContainSingle().Which.Should().Contain("RelaxedPrecision");
    }

    [Fact]
    public void Translate_returns_a_fault_inside_the_translator_as_an_error()
    {
        //Arrange
        // A switch on a float: the translator panics on it.
        var module = new SpirvModule();
        var target = module.NewId();
        module.Code(251, SpirvModule.One, target);
        module.Code(248, target);
        var spirv = module.Finish();

        //Act
        var message = Refused(spirv, ShaderTranslationStatus.InternalError).Message;

        //Assert
        message.Should().Contain("Unexpected selector");
        message.Should().NotContain("/home/");
        Translated(SpirvModule.WriteWhite(), new ShaderTranslationOptions());
    }

    [Fact]
    public void limits_on_input_and_output_are_kept()
    {
        //Arrange
        var spirv = SpirvModule.WriteWhite();

        //Assert
        Refused(spirv, ShaderTranslationStatus.TooLarge,
            new ShaderTranslationOptions { MaxInputWords = spirv.Length - 1 });
        Refused(spirv, ShaderTranslationStatus.TooLarge, new ShaderTranslationOptions { MaxOutputBytes = 10 });
        Translated(spirv, new ShaderTranslationOptions { MaxInputWords = spirv.Length });
    }

    [Fact]
    public void options_refuse_values_out_of_range()
    {
        //Act
        var tooLittle = () => new ShaderTranslationOptions { MaxInputWords = 0 };
        var tooMuch = () => new ShaderTranslationOptions { MaxOutputBytes = int.MaxValue };
        var unknown = () => new ShaderTranslationOptions { Features = (ShaderFeatures)0x4000 };

        //Assert
        tooLittle.Should().Throw<ArgumentOutOfRangeException>();
        tooMuch.Should().Throw<ArgumentOutOfRangeException>();
        unknown.Should().Throw<ArgumentOutOfRangeException>();
    }

    [Fact]
    public void words_that_are_not_a_module_are_invalid_input()
    {
        //Assert
        Refused([], ShaderTranslationStatus.InvalidInput);
        Refused([0x07230203], ShaderTranslationStatus.InvalidInput);
        Refused([1, 2, 3, 4, 5, 6, 7], ShaderTranslationStatus.InvalidInput);
        Refused(new uint[1000], ShaderTranslationStatus.InvalidInput);
        Refused([.. Enumerable.Repeat(uint.MaxValue, 1000)], ShaderTranslationStatus.InvalidInput);
    }

    [Fact]
    public void every_truncated_module_comes_back()
    {
        //Arrange
        var spirv = SpirvModule.Varied();

        //Assert
        for (var length = 0; length < spirv.Length; length++)
        {
            var result = ShaderTranslator.Translate(spirv.AsSpan(0, length));
            (result.Success || result.Message.Length > 0).Should().BeTrue();
        }
    }

    [Fact]
    public void every_flipped_bit_comes_back()
    {
        //Arrange
        var spirv = SpirvModule.Varied();

        //Assert
        Parallel.For(0, spirv.Length * 32, bit =>
        {
            var damaged = (uint[])spirv.Clone();
            damaged[bit / 32] ^= 1u << (bit % 32);
            var result = ShaderTranslator.Translate(damaged);
            Assert.True(result.Success || result.Message.Length > 0);
        });
    }

    [Fact]
    public void absurd_values_in_every_word_come_back()
    {
        //Arrange
        var spirv = SpirvModule.Varied();
        uint[] values = [0, 1, 0x7fffffff, 0x80000000, 0xffffffff, 0xffff0000, 0x0000ffff];

        //Assert
        Parallel.For(0, spirv.Length * values.Length, at =>
        {
            var damaged = (uint[])spirv.Clone();
            damaged[at / values.Length] = values[at % values.Length];
            var result = ShaderTranslator.Translate(damaged, new ShaderTranslationOptions { Validate = at % 2 == 0 });
            Assert.True(result.Success || result.Message.Length > 0);
        });
    }

    [Fact]
    public void a_very_long_expression_is_translated_without_deep_nesting()
    {
        //Arrange
        var module = new SpirvModule();
        module.Store(SpirvModule.White);
        var value = module.NewId();
        module.Code(61, SpirvModule.Vec4, value, SpirvModule.Output);
        for (var i = 0; i < 100_000; i++)
        {
            var next = module.NewId();
            module.Code(127, SpirvModule.Vec4, next, value); // OpFNegate
            value = next;
        }
        module.Store(value);

        //Act
        var wgsl = Translated(module.Finish(), new ShaderTranslationOptions()).Wgsl;

        //Assert
        wgsl.Split('\n').Max(line => line.Count(c => c == '(')).Should().BeLessThan(64);
    }

    [Fact]
    public void many_threads_translate_at_once()
    {
        //Arrange
        var spirv = SpirvModule.Varied();
        var expected = Translated(spirv, new ShaderTranslationOptions()).Wgsl;
        uint[] broken = [.. spirv.Take(spirv.Length - 1)];

        //Assert
        Parallel.For(0, 4000, new ParallelOptions { MaxDegreeOfParallelism = 16 }, i =>
        {
            if (i % 4 == 0)
            {
                Assert.Equal(ShaderTranslationStatus.InvalidInput, ShaderTranslator.Translate(broken).Status);
            }
            else
            {
                Assert.Equal(expected, ShaderTranslator.Translate(spirv).Wgsl);
            }
        });
    }

    [Fact]
    public void results_are_released()
    {
        //Arrange
        var spirv = SpirvModule.Varied();
        Run(5_000);
        var before = MemoryInUse();

        //Act
        Run(100_000);

        //Assert
        (MemoryInUse() - before).Should().BeLessThan(64L * 1024 * 1024);

        void Run(int count) => Parallel.For(0, count, i =>
        {
            // One in ten ends in an error, whose texts are released too.
            var result = ShaderTranslator.Translate(i % 10 == 0 ? spirv.AsSpan(0, spirv.Length - 1) : spirv);
            Assert.Equal(i % 10 != 0, result.Success);
        });

        static long MemoryInUse()
        {
            GC.Collect();
            GC.WaitForPendingFinalizers();
            GC.Collect();
            using var process = Process.GetCurrentProcess();
            return process.WorkingSet64;
        }
    }
}
