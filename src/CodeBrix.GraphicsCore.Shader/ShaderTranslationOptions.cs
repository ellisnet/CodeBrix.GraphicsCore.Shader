using System;

namespace CodeBrix.GraphicsCore.Shader;

/// <summary>
/// How a module is translated. The defaults suit a module whose WGSL goes to a WebGPU implementation as it is.
/// </summary>
public sealed class ShaderTranslationOptions
{
    /// <summary>The value of <see cref="MaxInputWords"/> unless it is set: 2 MiB of SPIR-V.</summary>
    public const int DefaultMaxInputWords = 512 * 1024;

    /// <summary>The highest value of <see cref="MaxInputWords"/>: 16 MiB of SPIR-V.</summary>
    public const int HighestMaxInputWords = 4 * 1024 * 1024;

    /// <summary>The value of <see cref="MaxOutputBytes"/> unless it is set: 64 MiB.</summary>
    public const int DefaultMaxOutputBytes = 64 * 1024 * 1024;

    /// <summary>The highest value of <see cref="MaxOutputBytes"/>: 512 MiB.</summary>
    public const int HighestMaxOutputBytes = 512 * 1024 * 1024;

    private const ShaderFeatures AllFeatures = (ShaderFeatures)0x3f;

    /// <summary>
    /// Validate the module before its WGSL is written. On by default; without it a wrong module can become wrong WGSL,
    /// and features WebGPU does not have are written in the translator's own dialect.
    /// </summary>
    public bool Validate { get; init; } = true;

    /// <summary>
    /// Negate the Y of every position a vertex shader writes, which turns Vulkan's clip space into WebGPU's. Off by
    /// default: leave it off when the module or the caller does this itself.
    /// </summary>
    public bool AdjustCoordinateSpace { get; init; }

    /// <summary>
    /// Start the WGSL with <c>diagnostic(off, derivative_uniformity);</c>, so that WebGPU accepts textures sampled
    /// inside a branch, as Vulkan does. Off by default.
    /// </summary>
    public bool DisableDerivativeUniformity { get; init; }

    /// <summary>
    /// Translate a module even when its WGSL would not mean the same. Off by default: such a module comes back as
    /// <see cref="ShaderTranslationStatus.Unsupported"/> with a message that names what would be lost. When on, the
    /// losses are in <see cref="ShaderTranslationResult.Warnings"/>.
    /// </summary>
    /// <remarks>
    /// The losses that are found: a block whose member offsets or array strides are not the ones WGSL gives it, an
    /// array of blocks, image operands and barrier scopes the translator does not know, early fragment tests, and the
    /// signed remainder <c>OpSMod</c>.
    /// </remarks>
    public bool AllowLosses { get; init; }

    /// <summary>
    /// Whether the WGSL is for an implementation with the language feature <c>uniform_buffer_standard_layout</c>. Uniform
    /// buffers may then be laid out like storage buffers; without it a module with arrays or structures in a uniform buffer
    /// that do not lie at multiples of 16 bytes is refused.
    /// </summary>
    public bool UniformBufferStandardLayout { get; init; }

    /// <summary>The optional features of the WebGPU device the WGSL is for.</summary>
    /// <exception cref="ArgumentOutOfRangeException">The value has a bit that is not a feature.</exception>
    public ShaderFeatures Features
    {
        get;
        init
        {
            if ((value & ~AllFeatures) != 0)
            {
                throw new ArgumentOutOfRangeException(nameof(value), value, "Unknown shader feature.");
            }
            field = value;
        }
    }

    /// <summary>The longest module that is translated, in words of four bytes.</summary>
    /// <exception cref="ArgumentOutOfRangeException">
    /// The value is not between 1 and <see cref="HighestMaxInputWords"/>.
    /// </exception>
    public int MaxInputWords
    {
        get;
        init => field = InRange(value, HighestMaxInputWords);
    } = DefaultMaxInputWords;

    /// <summary>The longest WGSL that is returned, in bytes of UTF-8.</summary>
    /// <exception cref="ArgumentOutOfRangeException">
    /// The value is not between 1 and <see cref="HighestMaxOutputBytes"/>.
    /// </exception>
    public int MaxOutputBytes
    {
        get;
        init => field = InRange(value, HighestMaxOutputBytes);
    } = DefaultMaxOutputBytes;

    private static int InRange(int value, int highest)
    {
        ArgumentOutOfRangeException.ThrowIfLessThan(value, 1);
        ArgumentOutOfRangeException.ThrowIfGreaterThan(value, highest);
        return value;
    }
}
