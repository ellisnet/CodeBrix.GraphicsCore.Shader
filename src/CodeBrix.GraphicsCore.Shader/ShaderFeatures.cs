using System;

namespace CodeBrix.GraphicsCore.Shader;

/// <summary>
/// Optional WebGPU features a shader may use. Declare the ones the WebGPU device was created with: a shader that needs
/// a feature that is not declared fails with <see cref="ShaderTranslationStatus.ValidationFailed"/>.
/// </summary>
[Flags]
public enum ShaderFeatures
{
    /// <summary>Only what every WebGPU device can do.</summary>
    None = 0,

    /// <summary>16-bit floating-point types (WebGPU feature <c>shader-f16</c>).</summary>
    ShaderF16 = 0x01,

    /// <summary>Clip distances written by a vertex shader (<c>clip-distances</c>).</summary>
    ClipDistances = 0x02,

    /// <summary>Two colour sources for blending (<c>dual-source-blending</c>).</summary>
    DualSourceBlending = 0x04,

    /// <summary>The index of the primitive in a fragment shader (<c>primitive-index</c>).</summary>
    PrimitiveIndex = 0x08,

    /// <summary>Subgroup operations in fragment and compute shaders (<c>subgroups</c>).</summary>
    Subgroups = 0x10,

    /// <summary>Storage textures with 16-bit normalized formats (<c>texture-formats-tier1</c>).</summary>
    Norm16StorageTextures = 0x20,
}
