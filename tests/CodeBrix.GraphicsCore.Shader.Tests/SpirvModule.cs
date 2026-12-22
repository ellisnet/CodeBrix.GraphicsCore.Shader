using System.Collections.Generic;
using System.Linq;
using System.Text;

namespace CodeBrix.GraphicsCore.Shader.Tests;

/// <summary>
/// A small SPIR-V module, assembled word by word from the SPIR-V specification: one entry point "main" with one vec4
/// output, which the test's own instructions write.
/// </summary>
internal sealed class SpirvModule
{
    public const uint Void = 1;
    public const uint VoidFunction = 2;
    public const uint Float = 3;
    public const uint Vec4 = 4;
    public const uint Uint = 5;
    public const uint OutputPointer = 6;
    public const uint Output = 7;
    public const uint Main = 8;
    public const uint One = 9;
    public const uint White = 10;

    private readonly List<uint> _capabilities = [];
    private readonly List<uint> _entry = [];
    private readonly List<uint> _decorations = [];
    private readonly List<uint> _declarations = [];
    private readonly List<uint> _code = [];
    private uint _nextId = 20;

    public SpirvModule(bool vertex = false)
    {
        Add(_capabilities, 17, 1); // OpCapability Shader
        Add(_entry, 14, 0, 1); // OpMemoryModel Logical GLSL450
        Add(_entry, 15, [vertex ? 0u : 4u, Main, .. Text("main"), Output]);
        if (vertex)
        {
            Decorate(Output, 11, 0); // BuiltIn Position
        }
        else
        {
            Add(_entry, 16, Main, 7); // OriginUpperLeft
            Decorate(Output, 30, 0); // Location 0
        }
        Declare(19, Void);
        Declare(33, VoidFunction, Void);
        Declare(22, Float, 32);
        Declare(23, Vec4, Float, 4);
        Declare(21, Uint, 32, 0);
        Declare(32, OutputPointer, 3, Vec4);
        Declare(59, OutputPointer, Output, 3);
        Declare(43, Float, One, 0x3f800000);
        Declare(44, Vec4, White, One, One, One, One);
        Code(54, Void, Main, 0, VoidFunction);
        Code(248, NewId());
    }

    public uint NewId() => _nextId++;

    public void Capability(uint capability) => Add(_capabilities, 17, capability);

    public void Decorate(uint target, params uint[] decoration) => Add(_decorations, 71, [target, .. decoration]);

    public void DecorateMember(uint target, uint member, params uint[] decoration) =>
        Add(_decorations, 72, [target, member, .. decoration]);

    public void Declare(ushort opcode, params uint[] operands) => Add(_declarations, opcode, operands);

    public void Code(ushort opcode, params uint[] operands) => Add(_code, opcode, operands);

    public void Store(uint value) => Code(62, Output, value);

    /// <summary>Ends the function and puts the sections together.</summary>
    public uint[] Finish()
    {
        Code(253); // OpReturn
        Code(56); // OpFunctionEnd
        return [0x07230203, 0x00010000, 0, _nextId, 0, .. _capabilities, .. _entry, .. _decorations, .. _declarations, .. _code];
    }

    /// <summary>A shader that writes (1, 1, 1, 1).</summary>
    public static uint[] WriteWhite(bool vertex = false)
    {
        var module = new SpirvModule(vertex);
        module.Store(White);
        return module.Finish();
    }

    /// <summary>
    /// A fragment shader with something of most kinds in it - a uniform block, a sampled texture, arithmetic, a branch
    /// and a loop - as the starting point of the damaged modules.
    /// </summary>
    public static uint[] Varied()
    {
        var module = new SpirvModule();
        uint boolean = module.NewId(), vec2 = module.NewId(), image = module.NewId(), sampler = module.NewId();
        uint sampled = module.NewId(), zero = module.NewId(), four = module.NewId(), length = module.NewId();
        module.Declare(20, boolean);
        module.Declare(23, vec2, Float, 2);
        module.Declare(25, image, Float, 1, 0, 0, 0, 1, 0); // a sampled 2D image
        module.Declare(26, sampler);
        module.Declare(27, sampled, image);
        module.Declare(43, Uint, zero, 0);
        module.Declare(43, Uint, four, 4);
        module.Declare(43, Uint, length, 8);

        uint array = module.NewId(), block = module.NewId(), blockPointer = module.NewId();
        uint uniforms = module.NewId(), elementPointer = module.NewId();
        module.Decorate(array, 6, 16); // ArrayStride
        module.Decorate(block, 2); // Block
        module.DecorateMember(block, 0, 35, 0); // Offset
        module.Decorate(uniforms, 34, 0); // DescriptorSet
        module.Decorate(uniforms, 33, 0); // Binding
        module.Declare(28, array, Vec4, length);
        module.Declare(30, block, array);
        module.Declare(32, blockPointer, 2, block);
        module.Declare(59, blockPointer, uniforms, 2);
        module.Declare(32, elementPointer, 2, Vec4);

        uint imagePointer = module.NewId(), texture = module.NewId();
        uint samplerPointer = module.NewId(), filter = module.NewId();
        module.Decorate(texture, 34, 0);
        module.Decorate(texture, 33, 1);
        module.Decorate(filter, 34, 0);
        module.Decorate(filter, 33, 2);
        module.Declare(32, imagePointer, 0, image);
        module.Declare(59, imagePointer, texture, 0);
        module.Declare(32, samplerPointer, 0, sampler);
        module.Declare(59, samplerPointer, filter, 0);
        uint half = module.NewId(), middle = module.NewId();
        module.Declare(43, Float, half, 0x3f000000);
        module.Declare(44, vec2, middle, half, half);
        uint entry = module.NewId();
        module.Code(249, entry);
        module.Code(248, entry);

        uint loadedImage = module.NewId(), loadedSampler = module.NewId(), pair = module.NewId();
        uint color = module.NewId();
        module.Code(61, image, loadedImage, texture);
        module.Code(61, sampler, loadedSampler, filter);
        module.Code(86, sampled, pair, loadedImage, loadedSampler);
        module.Code(87, Vec4, color, pair, middle);
        module.Store(color);

        uint header = module.NewId(), body = module.NewId(), next = module.NewId(), merge = module.NewId();
        uint index = module.NewId(), following = module.NewId(), again = module.NewId();
        module.Code(249, header);
        module.Code(248, header);
        module.Code(245, Uint, index, zero, entry, following, next); // OpPhi
        module.Code(176, boolean, again, index, four);
        module.Code(246, merge, next, 0);
        module.Code(250, again, body, merge);
        module.Code(248, body);
        uint pointer = module.NewId(), element = module.NewId(), soFar = module.NewId(), sum = module.NewId();
        module.Code(65, elementPointer, pointer, uniforms, zero, index);
        module.Code(61, Vec4, element, pointer);
        module.Code(61, Vec4, soFar, Output);
        module.Code(129, Vec4, sum, soFar, element);
        module.Store(sum);
        module.Code(249, next);
        module.Code(248, next);
        module.Code(128, Uint, following, index, four);
        module.Code(249, header);
        module.Code(248, merge);
        return module.Finish();
    }

    private static void Add(List<uint> section, ushort opcode, params uint[] operands)
    {
        section.Add(((uint)operands.Length + 1) << 16 | opcode);
        section.AddRange(operands);
    }

    private static IEnumerable<uint> Text(string text) =>
        Encoding.UTF8.GetBytes(text + "\0").Chunk(4)
            .Select(part => part.Select((value, at) => (uint)value << (8 * at)).Aggregate((a, b) => a | b));
}
