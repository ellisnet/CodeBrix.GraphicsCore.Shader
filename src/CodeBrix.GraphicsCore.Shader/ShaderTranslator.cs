using System;
using System.Text;
using CodeBrix.GraphicsCore.Shader.Internal;

namespace CodeBrix.GraphicsCore.Shader;

/// <summary>
/// Translates SPIR-V shader modules to WGSL.
/// </summary>
/// <remarks>
/// Any number of threads may translate at once. A bad module never throws and never ends the process: the result says
/// what is wrong with it.
/// </remarks>
public static unsafe class ShaderTranslator
{
    private const uint FlagSkipValidation = 0x1;
    private const uint FlagAdjustCoordinateSpace = 0x2;
    private const uint FlagDerivativeUniformityOff = 0x4;
    private const uint FlagAllowLosses = 0x8;
    private const uint FlagUniformStandardLayout = 0x10;
    private const uint StatusInvalidArgument = 6;

    private static readonly ShaderTranslationOptions DefaultOptions = new();

    /// <summary>
    /// The version of naga, the translator inside the native library: <c>29.0.3</c>, for example.
    /// </summary>
    /// <exception cref="DllNotFoundException">The platform package with the native library is missing.</exception>
    public static string NagaVersion => ShaderNative.NagaVersion;

    /// <summary>Translates a module with the default options.</summary>
    /// <param name="spirv">The words of the module, in the byte order of this machine.</param>
    /// <returns>The WGSL, or the reason why there is none; never null.</returns>
    /// <exception cref="DllNotFoundException">The platform package with the native library is missing.</exception>
    public static ShaderTranslationResult Translate(ReadOnlySpan<uint> spirv) => Translate(spirv, DefaultOptions);

    /// <summary>Translates a module.</summary>
    /// <param name="spirv">The words of the module, in the byte order of this machine.</param>
    /// <param name="options">How to translate it.</param>
    /// <returns>The WGSL, or the reason why there is none; never null.</returns>
    /// <exception cref="ArgumentNullException"><paramref name="options"/> is null.</exception>
    /// <exception cref="DllNotFoundException">The platform package with the native library is missing.</exception>
    public static ShaderTranslationResult Translate(ReadOnlySpan<uint> spirv, ShaderTranslationOptions options)
    {
        ArgumentNullException.ThrowIfNull(options);
        ShaderNative.EnsureLoaded();

        var nativeOptions = new ShaderNative.Options
        {
            StructSize = (uint)sizeof(ShaderNative.Options),
            Flags = (options.Validate ? 0 : FlagSkipValidation)
                | (options.AdjustCoordinateSpace ? FlagAdjustCoordinateSpace : 0)
                | (options.DisableDerivativeUniformity ? FlagDerivativeUniformityOff : 0)
                | (options.AllowLosses ? FlagAllowLosses : 0)
                | (options.UniformBufferStandardLayout ? FlagUniformStandardLayout : 0),
            Features = (uint)options.Features,
            MaxInputWords = (uint)options.MaxInputWords,
            MaxOutputBytes = (ulong)options.MaxOutputBytes,
        };

        IntPtr result;
        fixed (uint* words = spirv)
        {
            result = ShaderNative.cbshader_translate(words, (nuint)spirv.Length, &nativeOptions);
        }
        try
        {
            var status = ShaderNative.cbshader_result_status(result);
            nuint length;
            var wgsl = Text(ShaderNative.cbshader_result_wgsl(result, &length), length);
            var message = Text(ShaderNative.cbshader_result_message(result, &length), length);
            var warnings = Text(ShaderNative.cbshader_result_warnings(result, &length), length);
            if (status >= StatusInvalidArgument)
            {
                throw new InvalidOperationException(
                    $"The shader library did not accept the call (status {status}): {message}");
            }
            return new ShaderTranslationResult(
                (ShaderTranslationStatus)status, wgsl, message,
                warnings.Split('\n', StringSplitOptions.RemoveEmptyEntries));
        }
        finally
        {
            ShaderNative.cbshader_result_free(result);
        }
    }

    private static string Text(byte* text, nuint length) =>
        length == 0 ? "" : Encoding.UTF8.GetString(text, checked((int)length));
}
