using System.Collections.Generic;

namespace CodeBrix.GraphicsCore.Shader;

/// <summary>
/// The outcome of a translation.
/// </summary>
public sealed class ShaderTranslationResult
{
    internal ShaderTranslationResult(
        ShaderTranslationStatus status, string wgsl, string message, IReadOnlyList<string> warnings)
    {
        Status = status;
        Wgsl = wgsl;
        Message = message;
        Warnings = warnings;
    }

    /// <summary>True when <see cref="Wgsl"/> holds the translated shader.</summary>
    public bool Success => Status == ShaderTranslationStatus.Ok;

    /// <summary>How the translation ended.</summary>
    public ShaderTranslationStatus Status { get; }

    /// <summary>The WGSL; empty unless <see cref="Success"/> is true.</summary>
    public string Wgsl { get; }

    /// <summary>Why the translation failed, in one line of English; empty when it succeeded.</summary>
    public string Message { get; }

    /// <summary>
    /// What the translator warned about, whether or not it succeeded. After a success these name parts of the module
    /// it passed over, such as a decoration it does not know, and the losses that
    /// <see cref="ShaderTranslationOptions.AllowLosses"/> let through. Never null.
    /// </summary>
    public IReadOnlyList<string> Warnings { get; }
}
