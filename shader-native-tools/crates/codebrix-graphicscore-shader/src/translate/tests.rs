// Copyright (c) 2026 Jeremy Ellis and contributors

//! Tests on modules assembled word by word from the SPIR-V specification.

use super::*;

/// A module under construction: the instructions of its sections, in the order SPIR-V wants.
struct Assembler {
    head: Vec<u32>,
    decorations: Vec<u32>,
    declarations: Vec<u32>,
    code: Vec<u32>,
    next_id: u32,
}

const VOID: u32 = 1;
const VOID_FUNCTION: u32 = 2;
const FLOAT: u32 = 3;
const VEC4: u32 = 4;
const BOOL: u32 = 5;
const UINT: u32 = 6;
const OUT_VEC4: u32 = 7;
const OUTPUT: u32 = 8;
const MAIN: u32 = 9;
const ONE: u32 = 10;
const WHITE: u32 = 11;
const TRUE: u32 = 12;
const FIRST_FREE_ID: u32 = 20;

fn push(section: &mut Vec<u32>, opcode: u16, operands: &[u32]) {
    let count = u32::try_from(operands.len() + 1).unwrap();
    assert!(count < 0x1_0000);
    section.push(count << 16 | u32::from(opcode));
    section.extend_from_slice(operands);
}

impl Assembler {
    /// A fragment shader (or a vertex shader writing the position) with one vec4 output.
    fn new(vertex: bool) -> Self {
        let mut module = Assembler {
            head: vec![],
            decorations: vec![],
            declarations: vec![],
            code: vec![],
            next_id: FIRST_FREE_ID,
        };
        let head = &mut module.head;
        push(head, 17, &[1]); // OpCapability Shader
        push(head, 14, &[0, 1]); // OpMemoryModel Logical GLSL450
        let main = [u32::from_le_bytes(*b"main"), 0];
        let model = if vertex { 0 } else { 4 };
        push(head, 15, &[model, MAIN, main[0], main[1], OUTPUT]);
        if vertex {
            push(&mut module.decorations, 71, &[OUTPUT, 11, 0]); // BuiltIn Position
        } else {
            push(&mut module.head, 16, &[MAIN, 7]); // OriginUpperLeft
            push(&mut module.decorations, 71, &[OUTPUT, 30, 0]); // Location 0
        }
        let declarations = &mut module.declarations;
        push(declarations, 19, &[VOID]);
        push(declarations, 33, &[VOID_FUNCTION, VOID]);
        push(declarations, 22, &[FLOAT, 32]);
        push(declarations, 23, &[VEC4, FLOAT, 4]);
        push(declarations, 20, &[BOOL]);
        push(declarations, 21, &[UINT, 32, 0]);
        push(declarations, 32, &[OUT_VEC4, 3, VEC4]);
        push(declarations, 59, &[OUT_VEC4, OUTPUT, 3]);
        push(declarations, 43, &[FLOAT, ONE, 1.0f32.to_bits()]);
        push(declarations, 44, &[VEC4, WHITE, ONE, ONE, ONE, ONE]);
        push(declarations, 41, &[BOOL, TRUE]);
        push(&mut module.code, 54, &[VOID, MAIN, 0, VOID_FUNCTION]);
        let label = module.id();
        push(&mut module.code, 248, &[label]);
        module
    }

    fn id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id - 1
    }

    fn code(&mut self, opcode: u16, operands: &[u32]) {
        push(&mut self.code, opcode, operands);
    }

    fn declare(&mut self, opcode: u16, operands: &[u32]) {
        push(&mut self.declarations, opcode, operands);
    }

    fn load(&mut self, ty: u32, pointer: u32) -> u32 {
        let id = self.id();
        self.code(61, &[ty, id, pointer]);
        id
    }

    fn store(&mut self, value: u32) {
        self.code(62, &[OUTPUT, value]);
    }

    fn finish(mut self) -> Vec<u32> {
        self.code(253, &[]); // OpReturn
        self.code(56, &[]); // OpFunctionEnd
        self.into_words()
    }

    fn into_words(self) -> Vec<u32> {
        let mut words = vec![0x0723_0203, 0x0001_0000, 0, self.next_id, 0];
        words.extend(self.head);
        words.extend(self.decorations);
        words.extend(self.declarations);
        words.extend(self.code);
        words
    }
}

fn white(vertex: bool) -> Vec<u32> {
    let mut module = Assembler::new(vertex);
    module.store(WHITE);
    module.finish()
}

fn translated(words: &[u32], options: &Options) -> String {
    let translation = translate(words, options);
    assert_eq!(translation.status, Status::Ok, "{}", translation.message);
    assert_eq!(translation.message, "");
    translation.wgsl
}

/// A value read from the output variable and negated `count` times (4 words each).
fn negations(count: usize) -> Vec<u32> {
    let mut module = Assembler::new(false);
    module.store(WHITE);
    let mut value = module.load(VEC4, OUTPUT);
    for _ in 0..count {
        let id = module.id();
        module.code(127, &[VEC4, id, value]);
        value = id;
    }
    module.store(value);
    module.finish()
}

/// `count` selections, each inside the one before (9 words each).
fn nested_selections(count: usize) -> Vec<u32> {
    let mut module = Assembler::new(false);
    module.store(WHITE);
    let mut merges = vec![];
    for _ in 0..count {
        let (inner, merge) = (module.id(), module.id());
        module.code(247, &[merge, 0]);
        module.code(250, &[TRUE, inner, merge]);
        module.code(248, &[inner]);
        merges.push(merge);
    }
    while let Some(merge) = merges.pop() {
        module.code(249, &[merge]);
        module.code(248, &[merge]);
    }
    module.finish()
}

/// `count` loops, each inside the one before.
fn nested_loops(count: usize) -> Vec<u32> {
    let mut module = Assembler::new(false);
    module.store(WHITE);
    let mut open = vec![];
    for _ in 0..count {
        let ids: [u32; 4] = std::array::from_fn(|_| module.id());
        let [header, body, next, merge] = ids;
        module.code(249, &[header]);
        module.code(248, &[header]);
        module.code(246, &[merge, next, 0]);
        module.code(250, &[TRUE, body, merge]);
        module.code(248, &[body]);
        open.push((header, next, merge));
    }
    while let Some((header, next, merge)) = open.pop() {
        module.code(249, &[next]);
        module.code(248, &[next]);
        module.code(249, &[header]);
        module.code(248, &[merge]);
    }
    module.finish()
}

/// `count` switches, each in the default case of the one before.
fn nested_switches(count: usize) -> Vec<u32> {
    let mut module = Assembler::new(false);
    let selector = module.id();
    module.declare(43, &[UINT, selector, 1]);
    module.store(WHITE);
    let mut merges = vec![];
    for _ in 0..count {
        let (inner, merge) = (module.id(), module.id());
        module.code(247, &[merge, 0]);
        module.code(251, &[selector, inner]);
        module.code(248, &[inner]);
        merges.push(merge);
    }
    while let Some(merge) = merges.pop() {
        module.code(249, &[merge]);
        module.code(248, &[merge]);
    }
    module.finish()
}

/// A private variable of an array type nested `count` deep (4 words each).
fn nested_arrays(count: usize) -> Vec<u32> {
    let mut module = Assembler::new(false);
    let length = module.id();
    module.declare(43, &[UINT, length, 1]);
    let mut ty = FLOAT;
    for _ in 0..count {
        let id = module.id();
        module.declare(28, &[id, ty, length]);
        ty = id;
    }
    let (pointer, variable) = (module.id(), module.id());
    module.declare(32, &[pointer, 6, ty]);
    module.declare(59, &[pointer, variable, 6]);
    module.store(WHITE);
    module.finish()
}

/// A pointer into a private variable of an array type nested `count` deep (5 words each).
fn nested_pointers(count: usize) -> Vec<u32> {
    let mut module = Assembler::new(false);
    let (length, index) = (module.id(), module.id());
    module.declare(43, &[UINT, length, 1]);
    module.declare(43, &[UINT, index, 0]);
    let mut types = vec![FLOAT];
    for _ in 0..count {
        let id = module.id();
        module.declare(28, &[id, *types.last().unwrap(), length]);
        types.push(id);
    }
    let (pointer, variable) = (module.id(), module.id());
    module.declare(32, &[pointer, 6, *types.last().unwrap()]);
    module.declare(59, &[pointer, variable, 6]);
    let mut base = variable;
    let mut left = count;
    while left > 0 {
        let step = left.min(60_000);
        left -= step;
        let (pointer, chain) = (module.id(), module.id());
        module.declare(32, &[pointer, 6, types[left]]);
        let mut operands = vec![pointer, chain, base];
        operands.resize(3 + step, index);
        module.code(65, &operands);
        base = chain;
    }
    let value = module.load(FLOAT, base);
    let color = module.id();
    module.code(80, &[VEC4, color, value, value, value, value]);
    module.store(color);
    module.finish()
}

/// A constant that holds the constant before it `width` times, `count` deep.
fn nested_constants(count: usize, width: usize) -> Vec<u32> {
    let mut module = Assembler::new(false);
    let length = module.id();
    module.declare(43, &[UINT, length, width as u32]);
    let (mut ty, mut value) = (FLOAT, ONE);
    for _ in 0..count {
        let (array, constant) = (module.id(), module.id());
        module.declare(28, &[array, ty, length]);
        let mut operands = vec![array, constant];
        operands.resize(2 + width, value);
        module.declare(44, &operands);
        (ty, value) = (array, constant);
    }
    let (pointer, variable) = (module.id(), module.id());
    module.declare(32, &[pointer, 6, ty]);
    module.declare(59, &[pointer, variable, 6]);
    module.store(WHITE);
    module.code(62, &[variable, value]);
    module.finish()
}

/// `count` element accesses, each using the one before twice.
fn doubling_accesses(count: usize) -> Vec<u32> {
    let mut module = Assembler::new(false);
    let length = module.id();
    module.declare(43, &[UINT, length, 4]);
    let ids: [u32; 4] = std::array::from_fn(|_| module.id());
    let [row, table, pointer, variable] = ids;
    module.declare(23, &[row, UINT, 4]);
    module.declare(28, &[table, row, length]);
    module.declare(32, &[pointer, 6, table]);
    module.declare(59, &[pointer, variable, 6]);
    module.store(WHITE);
    let table_value = module.load(table, variable);
    let first_row = module.id();
    module.code(81, &[row, first_row, table_value, 0]);
    let mut index = module.id();
    module.code(81, &[UINT, index, first_row, 0]);
    for _ in 0..count {
        // Two of these per step: each writes the index into the text again.
        let (shuffled, sum, next) = (module.id(), module.id(), module.id());
        module.code(77, &[UINT, shuffled, first_row, index]);
        module.code(80, &[row, sum, shuffled, index, index, shuffled]);
        module.code(77, &[UINT, next, sum, index]);
        index = next;
    }
    module.finish()
}

#[test]
fn a_fragment_shader_becomes_wgsl() {
    let wgsl = translated(&white(false), &Options::default());
    assert!(wgsl.contains("@fragment"), "{wgsl}");
    assert!(wgsl.contains("@location(0)"), "{wgsl}");
    assert!(!wgsl.contains("diagnostic"), "{wgsl}");
}

#[test]
fn the_position_is_negated_only_on_request() {
    let words = white(true);
    let plain = translated(&words, &Options::default());
    assert!(plain.contains("@builtin(position)"), "{plain}");
    assert!(!plain.contains('-') || !plain.contains("= -("), "{plain}");
    let options = Options {
        adjust_coordinate_space: true,
        ..Options::default()
    };
    let flipped = translated(&words, &options);
    assert!(flipped.contains("= -("), "{flipped}");
}

#[test]
fn deep_nesting_does_not_exhaust_the_stack() {
    // As deep as the default input limit allows; an unoptimised build, whose frames are many times
    // larger, gets a sixteenth of it.
    let words = DEFAULT_MAX_INPUT_WORDS / if cfg!(debug_assertions) { 16 } else { 1 };
    for (name, module) in [
        ("negations", negations(words / 4 - 40)),
        ("selections", nested_selections(words / 13 - 40)),
        ("loops", nested_loops(words / 24 - 40)),
        ("switches", nested_switches(words / 12 - 40)),
        ("arrays", nested_arrays(words / 4 - 40)),
        ("pointers", nested_pointers(words / 5 - 40)),
        ("constants", nested_constants(words / 8 - 40, 1)),
    ] {
        assert!(module.len() <= words, "{name}");
        let translation = translate(&module, &Options::default());
        // Those that nest control flow reach the output limit by their indentation alone.
        assert!(
            matches!(translation.status, Status::Ok | Status::TooLarge),
            "{name}: {translation:?}"
        );
    }
}

#[test]
fn a_long_chain_is_split_into_named_parts() {
    let wgsl = translated(&negations(1000), &Options::default());
    let deepest = wgsl
        .lines()
        .map(|line| line.matches('(').count())
        .max()
        .unwrap();
    assert!(deepest < 64, "{deepest}");
    assert_eq!(wgsl.matches("-(").count(), 1000);
}

#[test]
fn multiplying_text_is_stopped_at_the_output_limit() {
    let options = Options {
        max_output_bytes: 1024 * 1024,
        ..Options::default()
    };
    let translation = translate(&nested_constants(25, 2), &options);
    assert_eq!(translation.status, Status::TooLarge, "{translation:?}");
    assert!(translation.wgsl.is_empty());
    // The accesses are named before they multiply.
    translated(&doubling_accesses(200), &options);
}

#[test]
fn a_module_that_multiplies_memory_is_refused_before_translation() {
    let mut module = Assembler::new(false);
    for _ in 0..20_000 {
        let id = module.id();
        module.declare(43, &[UINT, id, 7]);
    }
    module.store(WHITE);
    module.code(253, &[]);
    module.code(56, &[]);
    for _ in 0..20_000 {
        let (function, label) = (module.id(), module.id());
        module.code(54, &[VOID, function, 0, VOID_FUNCTION]);
        module.code(248, &[label]);
        module.code(253, &[]);
        module.code(56, &[]);
    }
    let translation = translate(&module.into_words(), &Options::default());
    assert_eq!(translation.status, Status::TooLarge, "{translation:?}");
}

#[test]
fn a_panic_inside_naga_is_an_internal_error() {
    // naga: unimplemented!("Unexpected selector ...") for a selector that is not an integer.
    let mut module = Assembler::new(false);
    let target = module.id();
    module.code(251, &[ONE, target]);
    module.code(248, &[target]);
    let translation = translate(&module.finish(), &Options::default());
    assert_eq!(translation.status, Status::InternalError);
    assert!(
        translation.message.contains("Unexpected selector"),
        "{}",
        translation.message
    );
    assert!(translation.message.contains("next_block.rs:"));
    // And the next translation is not affected.
    translated(&white(false), &Options::default());
}

#[test]
fn malformed_modules_are_invalid_input() {
    let words = white(false);
    let status = |words: &[u32]| translate(words, &Options::default()).status;
    assert_eq!(status(&[]), Status::InvalidInput);
    assert_eq!(status(&words[..5]), Status::InvalidInput);
    assert_eq!(status(&words[..words.len() - 3]), Status::InvalidInput);
    let swapped: Vec<u32> = words.iter().map(|word| word.swap_bytes()).collect();
    assert_eq!(status(&swapped), Status::InvalidInput);
    let mut endless = words;
    endless[5] = 0;
    assert_eq!(status(&endless), Status::InvalidInput);
}

#[test]
fn an_absurd_location_is_refused() {
    let mut module = Assembler::new(false);
    push(&mut module.decorations, 71, &[OUTPUT, 30, u32::MAX]);
    module.store(WHITE);
    let translation = translate(&module.finish(), &Options::default());
    assert_eq!(translation.status, Status::InvalidInput);
    assert!(translation.message.contains("location"), "{translation:?}");
}

/// A uniform block { float; vec4 at `offset`; vec4[2] with `stride` } that nothing reads.
fn uniform_block(offset: u32, stride: u32) -> Vec<u32> {
    let mut module = Assembler::new(false);
    let ids: [u32; 5] = std::array::from_fn(|_| module.id());
    let [length, array, block, pointer, variable] = ids;
    let decorations = &mut module.decorations;
    push(decorations, 71, &[array, 6, stride]);
    push(decorations, 71, &[block, 2]);
    push(decorations, 72, &[block, 0, 35, 0]);
    push(decorations, 72, &[block, 1, 35, offset]);
    push(decorations, 72, &[block, 2, 35, offset + 16]);
    push(decorations, 71, &[variable, 34, 0]);
    push(decorations, 71, &[variable, 33, 0]);
    module.declare(43, &[UINT, length, 2]);
    module.declare(28, &[array, VEC4, length]);
    module.declare(30, &[block, FLOAT, VEC4, array]);
    module.declare(32, &[pointer, 2, block]);
    module.declare(59, &[pointer, variable, 2]);
    module.store(WHITE);
    module.finish()
}

#[test]
fn a_block_layout_that_wgsl_does_not_have_is_refused() {
    translated(&uniform_block(16, 16), &Options::default());
    let offset = translate(&uniform_block(80, 16), &Options::default());
    assert_eq!(offset.status, Status::Unsupported, "{offset:?}");
    assert!(offset.message.contains("member 1"), "{offset:?}");
    assert!(offset.message.contains("offset 80, WGSL puts it at 16"));
    let stride = translate(&uniform_block(16, 32), &Options::default());
    assert_eq!(stride.status, Status::Unsupported, "{stride:?}");
    assert!(stride.message.contains("stride of 32"), "{stride:?}");
    let allow = Options {
        allow_losses: true,
        ..Options::default()
    };
    let allowed = translate(&uniform_block(80, 16), &allow);
    assert_eq!(allowed.status, Status::Ok, "{allowed:?}");
    assert!(allowed.warnings.contains("offset 80"), "{allowed:?}");
}

#[test]
fn a_tight_uniform_array_needs_the_language_feature() {
    // The block of `uniform_block` with an array of floats, four bytes apart.
    let mut module = Assembler::new(false);
    let ids: [u32; 6] = std::array::from_fn(|_| module.id());
    let [length, array, block, pointer, variable, loaded] = ids;
    push(&mut module.decorations, 71, &[array, 6, 4]);
    push(&mut module.decorations, 71, &[block, 2]);
    push(&mut module.decorations, 72, &[block, 0, 35, 0]);
    push(&mut module.decorations, 71, &[variable, 34, 0]);
    push(&mut module.decorations, 71, &[variable, 33, 0]);
    module.declare(43, &[UINT, length, 8]);
    module.declare(28, &[array, FLOAT, length]);
    module.declare(30, &[block, array]);
    module.declare(32, &[pointer, 2, block]);
    module.declare(59, &[pointer, variable, 2]);
    module.code(61, &[block, loaded, variable]);
    module.store(WHITE);
    let words = module.finish();
    let without = translate(&words, &Options::default());
    assert_eq!(without.status, Status::ValidationFailed, "{without:?}");
    let with = Options {
        uniform_standard_layout: true,
        ..Options::default()
    };
    assert!(translated(&words, &with).contains("array<f32, 8>"));
}

#[test]
fn a_signed_remainder_and_early_tests_are_refused() {
    let mut module = Assembler::new(false);
    let ids: [u32; 3] = std::array::from_fn(|_| module.id());
    let [int, seven, remainder] = ids;
    module.declare(21, &[int, 32, 1]);
    module.declare(43, &[int, seven, 7]);
    module.store(WHITE);
    module.code(139, &[int, remainder, seven, seven]);
    let translation = translate(&module.finish(), &Options::default());
    assert_eq!(translation.status, Status::Unsupported, "{translation:?}");
    assert!(translation.message.contains("OpSMod"), "{translation:?}");

    let mut module = Assembler::new(false);
    push(&mut module.head, 16, &[MAIN, 9]); // EarlyFragmentTests
    module.store(WHITE);
    let translation = translate(&module.finish(), &Options::default());
    // The validator is the first to refuse these.
    assert_eq!(translation.status, Status::ValidationFailed);
    assert!(translation.message.contains("EARLY_DEPTH_TEST"));
}

#[test]
fn the_place_of_an_interpolation_survives() {
    for (decoration, text) in [(16, "centroid"), (17, "sample")] {
        for vertex in [false, true] {
            let mut module = Assembler::new(vertex);
            let ids: [u32; 2] = std::array::from_fn(|_| module.id());
            let [pointer, varying] = ids;
            let class = if vertex { 3 } else { 1 };
            push(&mut module.decorations, 71, &[varying, 30, 5]);
            push(&mut module.decorations, 71, &[varying, decoration]);
            module.declare(32, &[pointer, class, VEC4]);
            module.declare(59, &[pointer, varying, class]);
            if vertex {
                module.code(62, &[varying, WHITE]);
            }
            module.store(WHITE);
            let mut words = module.finish();
            // The entry point lists the variable too; its instruction is the third one.
            let entry = 5 + 2 + 3;
            assert_eq!(words[entry] & 0xffff, 15);
            words.insert(entry + (words[entry] >> 16) as usize, varying);
            words[entry] += 1 << 16;
            let wgsl = translated(&words, &Options::default());
            assert!(
                wgsl.contains(&format!("@location(5) @interpolate(perspective, {text})")),
                "{wgsl}"
            );
        }
    }
}

#[test]
fn limits_are_kept() {
    let words = white(false);
    let input = Options {
        max_input_words: words.len() - 1,
        ..Options::default()
    };
    assert_eq!(translate(&words, &input).status, Status::TooLarge);
    let output = Options {
        max_output_bytes: 20,
        ..Options::default()
    };
    assert_eq!(translate(&words, &output).status, Status::TooLarge);
}
