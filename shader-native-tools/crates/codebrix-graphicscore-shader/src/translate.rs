// Copyright (c) 2026 Jeremy Ellis and contributors

//! SPIR-V to WGSL by naga, with every failure turned into a [`Translation`].

use std::error::Error;
use std::fmt;
use std::thread;

use naga::back::wgsl;
use naga::front::spv;
use naga::valid::{Capabilities, ValidationFlags, Validator};

use crate::{diagnostics, interpolation, losses, nesting, scan};

/// The input limit when the caller gives none: 2 MiB.
pub const DEFAULT_MAX_INPUT_WORDS: usize = 512 * 1024;
/// The input limit no caller can go beyond: 16 MiB.
pub const HARD_MAX_INPUT_WORDS: usize = 4 * 1024 * 1024;
/// The output limit when the caller gives none: 64 MiB.
pub const DEFAULT_MAX_OUTPUT_BYTES: usize = 64 * 1024 * 1024;
/// The output limit no caller can go beyond: 512 MiB.
pub const HARD_MAX_OUTPUT_BYTES: usize = 512 * 1024 * 1024;

/// The stack of a translation: a fixed part and a part for each word of the module. naga walks
/// nested expressions and control flow by recursion, so the depth a module can cause grows with
/// its size, and running out of stack ends the process. Only what is used is ever backed by
/// memory. The deepest nesting measured (the tests below make it) needs less than 128 bytes for a
/// word in a release build and less than 4096 in a debug build.
const STACK_BASE_BYTES: usize = 8 * 1024 * 1024;
const STACK_BYTES_PER_WORD: usize = if cfg!(debug_assertions) { 8192 } else { 512 };

/// The most bytes of an error message.
const MAX_ERROR_BYTES: usize = 64 * 1024;

const DERIVATIVE_UNIFORMITY_OFF: &str = "diagnostic(off, derivative_uniformity);\n";
const ENABLE_SUBGROUPS: &str = "enable subgroups;\n";

/// How a translation ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Ok,
    InvalidInput,
    Unsupported,
    InternalError,
    TooLarge,
    ValidationFailed,
    InvalidArgument,
}

/// What the caller can choose.
#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub validate: bool,
    pub adjust_coordinate_space: bool,
    pub derivative_uniformity_off: bool,
    /// Translate a module although `losses` finds something in it; the findings are warnings then.
    pub allow_losses: bool,
    /// The WGSL implementation lays uniform buffers out like storage buffers.
    pub uniform_standard_layout: bool,
    /// Capabilities beyond [`BASE_CAPABILITIES`].
    pub extra_capabilities: Capabilities,
    pub max_input_words: usize,
    pub max_output_bytes: usize,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            validate: true,
            adjust_coordinate_space: false,
            derivative_uniformity_off: false,
            allow_losses: false,
            uniform_standard_layout: false,
            extra_capabilities: Capabilities::empty(),
            max_input_words: DEFAULT_MAX_INPUT_WORDS,
            max_output_bytes: DEFAULT_MAX_OUTPUT_BYTES,
        }
    }
}

/// What every WebGPU device has: sample shading, cube array textures, and the built-in functions
/// that pack 16-bit floats into 32-bit values.
pub const BASE_CAPABILITIES: Capabilities = Capabilities::MULTISAMPLED_SHADING
    .union(Capabilities::CUBE_ARRAY_TEXTURES)
    .union(Capabilities::SHADER_FLOAT16_IN_FLOAT32);

/// The outcome: `wgsl` is empty unless `status` is [`Status::Ok`], `message` is empty if it is.
#[derive(Debug)]
pub struct Translation {
    pub status: Status,
    pub wgsl: String,
    pub message: String,
    /// The translator's warnings, one to a line; on success they name what it passed over.
    pub warnings: String,
}

impl Translation {
    pub fn failed(status: Status, message: impl Into<String>) -> Self {
        let mut message = message.into();
        diagnostics::truncate(&mut message, MAX_ERROR_BYTES);
        Translation {
            status,
            wgsl: String::new(),
            message,
            warnings: String::new(),
        }
    }
}

type Failure = (Status, String);

/// Translates one module. Never panics; a fault inside naga becomes [`Status::InternalError`].
pub fn translate(words: &[u32], options: &Options) -> Translation {
    if words.len() > options.max_input_words {
        return Translation::failed(
            Status::TooLarge,
            format!(
                "the module has {} words, the limit is {}",
                words.len(),
                options.max_input_words
            ),
        );
    }
    match scan::scan(words) {
        Ok(()) => {}
        Err(scan::ScanError::Malformed(text)) => {
            return Translation::failed(Status::InvalidInput, text);
        }
        Err(scan::ScanError::TooLarge(text)) => {
            return Translation::failed(Status::TooLarge, text);
        }
    }
    on_own_stack(words.len(), || run(words, options))
}

/// Runs `action` on a thread whose stack fits a module of `word_count` words.
fn on_own_stack(
    word_count: usize,
    action: impl FnOnce() -> Result<String, Failure> + Send,
) -> Translation {
    let stack_size = STACK_BASE_BYTES + word_count * STACK_BYTES_PER_WORD;
    thread::scope(|scope| {
        let worker = thread::Builder::new()
            .name("shader-translate".to_owned())
            .stack_size(stack_size)
            .spawn_scoped(scope, || finish(diagnostics::collect(action)));
        match worker {
            Ok(worker) => worker.join().unwrap_or_else(|_| {
                Translation::failed(Status::InternalError, "the translation thread panicked")
            }),
            Err(error) => Translation::failed(
                Status::InternalError,
                format!("the translation thread could not be started: {error}"),
            ),
        }
    })
}

fn finish(collected: diagnostics::Collected<Result<String, Failure>>) -> Translation {
    let mut translation = match collected.outcome {
        Ok(Ok(wgsl)) => Translation {
            status: Status::Ok,
            wgsl,
            message: String::new(),
            warnings: String::new(),
        },
        Ok(Err((status, message))) => Translation::failed(status, message),
        Err(panic) => Translation::failed(
            Status::InternalError,
            format!("the translator panicked: {panic}"),
        ),
    };
    translation.warnings = collected.messages.join("\n");
    translation
}

fn run(words: &[u32], options: &Options) -> Result<String, Failure> {
    let front_end = spv::Options {
        // naga's own default is true: it negates the Y of every position a vertex shader
        // writes. The caller decides that here, and the default is to leave the position alone.
        adjust_coordinate_space: options.adjust_coordinate_space,
        strict_capabilities: true,
        block_ctx_dump_prefix: None,
    };
    let mut module = spv::Frontend::new(words.iter().copied(), &front_end)
        .parse()
        .map_err(|error| (parse_status(&error), describe(&error)))?;
    interpolation::restore(words, &mut module).map_err(|text| (Status::Unsupported, text))?;

    // The validator always runs, because the writer needs what it finds out about the module;
    // without validation it checks only what it must.
    let (flags, capabilities) = if options.validate {
        (
            // The layout check is only about these multiples of 16 bytes and the like; that the
            // layout is the one WGSL gives a block is checked with the losses.
            if options.uniform_standard_layout {
                ValidationFlags::all() - ValidationFlags::STRUCT_LAYOUTS
            } else {
                ValidationFlags::all()
            },
            BASE_CAPABILITIES | options.extra_capabilities,
        )
    } else {
        (ValidationFlags::empty(), Capabilities::all())
    };
    let info = Validator::new(flags, capabilities)
        .validate(&module)
        .map_err(|error| (Status::ValidationFailed, describe(error.as_inner())))?;

    let losses = losses::find(words, &module, &diagnostics::messages());
    if options.allow_losses {
        losses.iter().for_each(|loss| log::warn!("{loss}"));
    } else if !losses.is_empty() {
        return Err((
            Status::Unsupported,
            format!("the WGSL would not mean the same: {}", losses.join("; ")),
        ));
    }

    for (handle, function) in module.functions.iter_mut() {
        nesting::limit(function, &info[handle], &module.types);
    }
    for (index, entry_point) in module.entry_points.iter_mut().enumerate() {
        nesting::limit(
            &mut entry_point.function,
            info.get_entry_point(index),
            &module.types,
        );
    }

    let mut writer = wgsl::Writer::new(
        LimitedText {
            text: String::new(),
            max: options.max_output_bytes,
            full: false,
        },
        wgsl::WriterFlags::empty(),
    );
    let written = writer.write(&module, &info);
    let output = writer.finish();
    if output.full {
        return Err((
            Status::TooLarge,
            format!(
                "the WGSL would be longer than the limit of {} bytes",
                options.max_output_bytes
            ),
        ));
    }
    written.map_err(|error| (Status::Unsupported, describe(&error)))?;

    let mut head = String::new();
    if options.derivative_uniformity_off {
        head.push_str(DERIVATIVE_UNIFORMITY_OFF);
    }
    // naga writes the other enable directives itself, but not this one.
    if options.extra_capabilities.contains(Capabilities::SUBGROUP)
        && output.text.contains("subgroup")
    {
        head.push_str(ENABLE_SUBGROUPS);
    }
    Ok(head + &output.text)
}

/// Text that refuses to grow beyond a limit.
struct LimitedText {
    text: String,
    max: usize,
    full: bool,
}

impl fmt::Write for LimitedText {
    fn write_str(&mut self, part: &str) -> fmt::Result {
        if self.max - self.text.len() < part.len() {
            self.full = true;
            return Err(fmt::Error);
        }
        self.text.push_str(part);
        Ok(())
    }
}

/// Whether naga refused the module because it is wrong or because naga cannot translate it.
fn parse_status(error: &spv::Error) -> Status {
    use spv::Error as E;
    match error {
        E::UnknownInstruction(_)
        | E::UnknownCapability(_)
        | E::UnsupportedInstruction(..)
        | E::UnsupportedCapability(_)
        | E::UnsupportedExtension(_)
        | E::UnsupportedExtSet(_)
        | E::UnsupportedExtInstSet(_)
        | E::UnsupportedExtInst(_)
        | E::UnsupportedType(_)
        | E::UnsupportedExecutionModel(_)
        | E::UnsupportedExecutionMode(_)
        | E::UnsupportedStorageClass(_)
        | E::UnsupportedImageDim(_)
        | E::UnsupportedImageFormat(_)
        | E::UnsupportedBuiltIn(_)
        | E::UnsupportedControlFlow(_)
        | E::UnsupportedBinaryOperator(_)
        | E::UnsupportedRuntimeArrayStorageClass
        | E::UnsupportedMatrixStride { .. }
        | E::UnknownBinaryOperator(_)
        | E::UnknownRelationalFunction(_)
        | E::UnsupportedGroupOperation(_)
        | E::InvalidStorageImageWithoutFormat
        | E::InconsistentComparisonSampling(_)
        | E::NonBindingArrayOfImageOrSamplers
        | E::SpecIdTooHigh(_)
        | E::AtomicUpgradeError(_) => Status::Unsupported,
        _ => Status::InvalidInput,
    }
}

/// An error and everything that caused it, on one line.
fn describe(error: &dyn Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}

#[cfg(test)]
mod tests;
