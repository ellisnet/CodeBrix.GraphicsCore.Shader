// Copyright (c) 2026 Jeremy Ellis and contributors

//! SPIR-V shader modules to WGSL text, by naga, behind a small C interface.
//!
//! The interface is declared in `include/codebrix_graphicscore_shader.h`, which is also its
//! documentation. It only grows: a function, a status or an option bit that has been published
//! keeps its name, number and meaning. This file is the C boundary and holds all of the crate's
//! unsafe code; the work is in [`translate`].

#![deny(unsafe_op_in_unsafe_fn)]

use std::ffi::c_char;
use std::panic::{self, AssertUnwindSafe};
use std::{ptr, slice};

use naga::valid::Capabilities;

#[deny(unsafe_code)]
mod diagnostics;
#[deny(unsafe_code)]
mod interpolation;
#[deny(unsafe_code)]
mod losses;
#[deny(unsafe_code)]
mod nesting;
#[deny(unsafe_code)]
mod scan;
#[deny(unsafe_code)]
mod translate;

use translate::{Options, Status, Translation};

/// Major version in the upper 16 bits, minor version in the lower 16.
const ABI_VERSION: u32 = 1 << 16 | 1;
/// The version `Cargo.toml` pins naga to; a test compares the two.
const NAGA_VERSION: &str = "29.0.3\0";

const FLAG_SKIP_VALIDATION: u32 = 1 << 0;
const FLAG_ADJUST_COORDINATE_SPACE: u32 = 1 << 1;
const FLAG_DERIVATIVE_UNIFORMITY_OFF: u32 = 1 << 2;
const FLAG_ALLOW_LOSSES: u32 = 1 << 3;
const FLAG_UNIFORM_STANDARD_LAYOUT: u32 = 1 << 4;

const FEATURES: [Capabilities; 6] = [
    Capabilities::SHADER_FLOAT16,
    Capabilities::CLIP_DISTANCE,
    Capabilities::DUAL_SOURCE_BLENDING,
    Capabilities::PRIMITIVE_INDEX,
    Capabilities::SUBGROUP,
    Capabilities::STORAGE_TEXTURE_16BIT_NORM_FORMATS,
];

/// `cbshader_options` of the header. All zero (but for the size) means the defaults.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct RawOptions {
    struct_size: u32,
    flags: u32,
    features: u32,
    max_input_words: u32,
    max_output_bytes: u64,
}

/// `cbshader_result` of the header: a finished translation.
pub struct ShaderResult(Translation);

impl RawOptions {
    /// Copies the caller's struct, however long it is.
    ///
    /// # Safety
    ///
    /// `options` is null or points to a struct as long as its first member says.
    unsafe fn read(options: *const u8) -> Result<RawOptions, String> {
        const KNOWN: usize = size_of::<RawOptions>();
        if options.is_null() {
            return Ok(RawOptions::default());
        }
        // SAFETY: the caller's promise; no alignment is assumed.
        let size = unsafe { ptr::read_unaligned(options.cast::<u32>()) } as usize;
        if !(4..=4096).contains(&size) {
            return Err(format!("the options' struct_size is {size}"));
        }
        // SAFETY: as above, for the whole length.
        let bytes = unsafe { slice::from_raw_parts(options, size) };
        if bytes.iter().skip(KNOWN).any(|&byte| byte != 0) {
            return Err("the options use a member this version of the library lacks".to_owned());
        }
        let mut known = [0u8; KNOWN];
        let length = size.min(KNOWN);
        known[..length].copy_from_slice(&bytes[..length]);
        let word = |at: usize| u32::from_ne_bytes(std::array::from_fn(|i| known[at + i]));
        Ok(RawOptions {
            struct_size: word(0),
            flags: word(4),
            features: word(8),
            max_input_words: word(12),
            max_output_bytes: u64::from_ne_bytes(std::array::from_fn(|i| known[16 + i])),
        })
    }

    fn to_options(self) -> Result<Options, String> {
        let known_flags = FLAG_SKIP_VALIDATION
            | FLAG_ADJUST_COORDINATE_SPACE
            | FLAG_DERIVATIVE_UNIFORMITY_OFF
            | FLAG_ALLOW_LOSSES
            | FLAG_UNIFORM_STANDARD_LAYOUT;
        if self.flags & !known_flags != 0 {
            return Err(format!("unknown option flags 0x{:x}", self.flags));
        }
        if self.features >> FEATURES.len() != 0 {
            return Err(format!("unknown feature bits 0x{:x}", self.features));
        }
        let limit = |value: u64, default: usize, hard: usize| match value {
            0 => default,
            _ => usize::try_from(value).map_or(hard, |value| value.min(hard)),
        };
        Ok(Options {
            validate: self.flags & FLAG_SKIP_VALIDATION == 0,
            adjust_coordinate_space: self.flags & FLAG_ADJUST_COORDINATE_SPACE != 0,
            derivative_uniformity_off: self.flags & FLAG_DERIVATIVE_UNIFORMITY_OFF != 0,
            allow_losses: self.flags & FLAG_ALLOW_LOSSES != 0,
            uniform_standard_layout: self.flags & FLAG_UNIFORM_STANDARD_LAYOUT != 0,
            extra_capabilities: FEATURES
                .iter()
                .enumerate()
                .filter(|(bit, _)| self.features & (1 << bit) != 0)
                .map(|(_, &capability)| capability)
                .collect(),
            max_input_words: limit(
                u64::from(self.max_input_words),
                translate::DEFAULT_MAX_INPUT_WORDS,
                translate::HARD_MAX_INPUT_WORDS,
            ),
            max_output_bytes: limit(
                self.max_output_bytes,
                translate::DEFAULT_MAX_OUTPUT_BYTES,
                translate::HARD_MAX_OUTPUT_BYTES,
            ),
        })
    }
}

/// The version of this interface.
#[unsafe(no_mangle)]
pub extern "C" fn cbshader_abi_version() -> u32 {
    ABI_VERSION
}

/// naga's version, a zero-terminated text that lives as long as the library.
#[unsafe(no_mangle)]
pub extern "C" fn cbshader_naga_version() -> *const c_char {
    NAGA_VERSION.as_ptr().cast()
}

/// Translates a module; the result is never null and is freed with [`cbshader_result_free`].
///
/// # Safety
///
/// `words` points to `word_count` words (it may be null if that is 0), `options` is null or
/// points to a struct as long as its `struct_size` says.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cbshader_translate(
    words: *const u32,
    word_count: usize,
    options: *const u8,
) -> *mut ShaderResult {
    // translate() catches the panics of naga itself; this catches the rest.
    let translation = panic::catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: the caller's promise about `options`.
        let options = match unsafe { RawOptions::read(options) }.and_then(RawOptions::to_options) {
            Ok(options) => options,
            Err(text) => return Translation::failed(Status::InvalidArgument, text),
        };
        if words.is_null() && word_count != 0 {
            return Translation::failed(Status::InvalidArgument, "the words pointer is null");
        }
        if !words.is_aligned() {
            return Translation::failed(Status::InvalidArgument, "the words are not aligned");
        }
        if word_count > isize::MAX as usize / size_of::<u32>() {
            return Translation::failed(Status::InvalidArgument, "the word count is impossible");
        }
        let words = if word_count == 0 {
            &[]
        } else {
            // SAFETY: not null, aligned, a possible length, and the caller's promise.
            unsafe { slice::from_raw_parts(words, word_count) }
        };
        translate::translate(words, &options)
    }))
    .unwrap_or_else(|_| Translation::failed(Status::InternalError, "the library panicked"));
    Box::into_raw(Box::new(ShaderResult(translation)))
}

/// How the translation ended (`CBSHADER_STATUS_...`).
///
/// # Safety
///
/// `result` is null or a result that has not been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cbshader_result_status(result: *const ShaderResult) -> u32 {
    // SAFETY: the caller's promise.
    let status = unsafe { result.as_ref() }.map_or(Status::InvalidArgument, |r| r.0.status);
    match status {
        Status::Ok => 0,
        Status::InvalidInput => 1,
        Status::Unsupported => 2,
        Status::InternalError => 3,
        Status::TooLarge => 4,
        Status::ValidationFailed => 5,
        Status::InvalidArgument => 6,
    }
}

/// Hands out one of a result's texts.
///
/// # Safety
///
/// `result` is null or a result that has not been freed, `length` is null or can be written.
unsafe fn text_of(
    result: *const ShaderResult,
    length: *mut usize,
    select: impl FnOnce(&Translation) -> &str,
) -> *const u8 {
    // SAFETY: the caller's promise.
    let text = unsafe { result.as_ref() }.map_or("", |r| select(&r.0));
    if !length.is_null() {
        // SAFETY: not null, and the caller's promise.
        unsafe { length.write(text.len()) };
    }
    text.as_ptr()
}

/// The WGSL, UTF-8 without a terminating zero; empty unless the status is OK.
///
/// # Safety
///
/// As for [`cbshader_result_status`]; `length` is null or can be written.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cbshader_result_wgsl(
    result: *const ShaderResult,
    length: *mut usize,
) -> *const u8 {
    // SAFETY: the caller's promise.
    unsafe { text_of(result, length, |translation| &translation.wgsl) }
}

/// Why the translation failed, UTF-8 without a terminating zero; empty if the status is OK.
///
/// # Safety
///
/// As for [`cbshader_result_wgsl`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cbshader_result_message(
    result: *const ShaderResult,
    length: *mut usize,
) -> *const u8 {
    // SAFETY: the caller's promise.
    unsafe { text_of(result, length, |translation| &translation.message) }
}

/// The translator's warnings, UTF-8 without a terminating zero, one to a line.
///
/// # Safety
///
/// As for [`cbshader_result_wgsl`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cbshader_result_warnings(
    result: *const ShaderResult,
    length: *mut usize,
) -> *const u8 {
    // SAFETY: the caller's promise.
    unsafe { text_of(result, length, |translation| &translation.warnings) }
}

/// Frees a result and its texts; null is ignored.
///
/// # Safety
///
/// `result` is null or a result that has not been freed; it is not used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cbshader_result_free(result: *mut ShaderResult) {
    if !result.is_null() {
        // SAFETY: made by Box::into_raw in cbshader_translate, and freed once.
        drop(unsafe { Box::from_raw(result) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn naga_version_is_the_one_in_the_lock_file() {
        let lock = include_str!("../../../Cargo.lock");
        let version = NAGA_VERSION.trim_end_matches('\0');
        assert!(lock.contains(&format!("name = \"naga\"\nversion = \"{version}\"")));
    }

    #[test]
    fn options_of_any_size_are_read() {
        let read = |bytes: &[u8]| unsafe { RawOptions::read(bytes.as_ptr()) };
        let mut bytes = vec![0u8; 64];
        bytes[0] = 8;
        bytes[4] = 4;
        bytes[8] = 0xff; // beyond the size: not looked at
        let short = read(&bytes).unwrap();
        assert_eq!((short.flags, short.features), (4, 0));

        bytes[0] = 64;
        bytes[8] = 1;
        assert_eq!(read(&bytes).unwrap().features, 1);
        bytes[40] = 1;
        assert!(read(&bytes).is_err());
        bytes[0] = 3;
        assert!(read(&bytes).is_err());
        assert!(unsafe { RawOptions::read(ptr::null()) }.is_ok());
    }

    #[test]
    fn misuse_is_reported_and_null_is_harmless() {
        unsafe {
            let result = cbshader_translate(ptr::null(), 4, ptr::null());
            assert_eq!(cbshader_result_status(result), 6);
            cbshader_result_free(result);
            let result = cbshader_translate(ptr::null(), 0, ptr::null());
            assert_eq!(cbshader_result_status(result), 1);
            cbshader_result_free(result);
            let mut length = 1usize;
            cbshader_result_wgsl(ptr::null(), &mut length);
            assert_eq!(length, 0);
            assert_eq!(cbshader_result_status(ptr::null()), 6);
            cbshader_result_free(ptr::null_mut());
        }
    }
}
