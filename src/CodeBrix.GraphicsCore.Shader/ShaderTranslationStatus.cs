namespace CodeBrix.GraphicsCore.Shader;

/// <summary>
/// How a translation ended.
/// </summary>
public enum ShaderTranslationStatus
{
    /// <summary>The WGSL is there.</summary>
    Ok = 0,

    /// <summary>
    /// The translator could not read the words as a well-formed SPIR-V module. A valid module can end here too, when
    /// it refers to something the translator passed over: a combined image-sampler, for example.
    /// </summary>
    InvalidInput = 1,

    /// <summary>
    /// The module uses something the translator cannot translate, or would translate into WGSL that means something else.
    /// </summary>
    Unsupported = 2,

    /// <summary>A fault inside the translator, caught before it could do harm.</summary>
    InternalError = 3,

    /// <summary>The module, its WGSL or the memory a translation could need is over a limit.</summary>
    TooLarge = 4,

    /// <summary>
    /// The module was read, but the validator refused it: it is wrong, or it uses a feature that
    /// <see cref="ShaderTranslationOptions.Features"/> does not declare or WebGPU does not have.
    /// </summary>
    ValidationFailed = 5,
}
