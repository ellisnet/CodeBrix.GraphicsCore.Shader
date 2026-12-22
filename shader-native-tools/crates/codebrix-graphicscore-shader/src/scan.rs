// Copyright (c) 2026 Jeremy Ellis and contributors

//! A first pass over a SPIR-V module, before the translator sees it.
//!
//! Written from the SPIR-V specification (section 2.3, "Physical Layout of a SPIR-V Module and
//! Instruction"). It checks that the instructions fill the module exactly, and it estimates the
//! memory of the two places where the translator's memory grows with the product of two counts
//! instead of with the size of the module:
//!
//! * every function's body starts with one expression for each constant and global variable of
//!   the module;
//! * every interface variable of an entry point is copied member by member.
//!
//! A module made to exploit that could use many gigabytes from less than a megabyte of input, and
//! a failed allocation ends the process; it cannot be turned into an error afterwards.

use std::collections::HashMap;

/// The words before the first instruction.
const HEADER_WORDS: usize = 5;
const MAGIC_NUMBER: u32 = 0x0723_0203;

const OP_MEMBER_NAME: u16 = 6;
const OP_ENTRY_POINT: u16 = 15;
const OP_TYPE_STRUCT: u16 = 30;
/// OpConstantTrue to OpSpecConstantOp, with OpUndef apart.
const OP_CONSTANTS: std::ops::RangeInclusive<u16> = 41..=52;
const OP_UNDEF: u16 = 1;
const OP_FUNCTION: u16 = 54;
const OP_VARIABLE: u16 = 59;
const OP_DECORATE: u16 = 71;
const OP_MEMBER_DECORATE: u16 = 72;
const DECORATION_LOCATION: u32 = 30;

/// The highest location let through. The validator keeps one bit for each location up to the
/// highest one used, which is half a gigabyte for the highest a module can write; WebGPU devices
/// have a few dozen locations.
const MAX_LOCATION: u32 = 0xffff;

/// Bytes one constant or global costs in one function (expression, its span, its analysis).
const BYTES_PER_FUNCTION_VALUE: u64 = 256;
/// Bytes one copied structure member costs, without its name.
const BYTES_PER_INTERFACE_MEMBER: u64 = 512;

/// The most memory the products above may be estimated to use.
pub const MAX_ESTIMATED_BYTES: u64 = 1 << 30;

/// Why a module is not given to the translator.
#[derive(Debug, PartialEq, Eq)]
pub enum ScanError {
    /// The words are not a complete SPIR-V module.
    Malformed(String),
    /// Translating the module could use too much memory.
    TooLarge(String),
}

/// Checks the module's layout and its memory estimate.
pub fn scan(words: &[u32]) -> Result<(), ScanError> {
    if words.len() < HEADER_WORDS {
        return Err(ScanError::Malformed(format!(
            "a SPIR-V module has at least {HEADER_WORDS} words, this one has {}",
            words.len()
        )));
    }
    if words[0] != MAGIC_NUMBER {
        return Err(ScanError::Malformed(format!(
            "not a SPIR-V module: it starts with 0x{:08x}, not with 0x{MAGIC_NUMBER:08x}",
            words[0]
        )));
    }

    let mut values = 0u64;
    let mut functions = 0u64;
    let mut entry_points = 0u64;
    let mut interface_ids = 0u64;
    let mut max_members = 1u64;
    let mut member_name_words: HashMap<u32, u64> = HashMap::new();

    let mut at = HEADER_WORDS;
    while at < words.len() {
        let count = (words[at] >> 16) as usize;
        let opcode = (words[at] & 0xffff) as u16;
        let Some(instruction) = words.get(at..at + count).filter(|w| !w.is_empty()) else {
            return Err(ScanError::Malformed(format!(
                "the instruction at word {at} (opcode {opcode}) claims {count} words, {} are left",
                words.len() - at
            )));
        };
        match opcode {
            OP_MEMBER_NAME if count > 2 => {
                *member_name_words.entry(instruction[1]).or_default() += count as u64;
            }
            OP_ENTRY_POINT => {
                entry_points += 1;
                interface_ids += count as u64;
            }
            OP_TYPE_STRUCT => max_members = max_members.max(count as u64),
            OP_FUNCTION => functions += 1,
            OP_VARIABLE | OP_UNDEF => values += 1,
            OP_DECORATE | OP_MEMBER_DECORATE => {
                let decoration = &instruction[usize::from(opcode == OP_MEMBER_DECORATE)..];
                if let [_, _, DECORATION_LOCATION, location] = *decoration
                    && location > MAX_LOCATION
                {
                    return Err(ScanError::Malformed(format!(
                        "the instruction at word {at} gives a location of {location}; the limit \
                         is {MAX_LOCATION}"
                    )));
                }
            }
            _ if OP_CONSTANTS.contains(&opcode) => values += 1,
            _ => {}
        }
        at += count;
    }

    if entry_points == 0 {
        return Err(ScanError::Malformed(
            "the module has no entry point".to_owned(),
        ));
    }

    let name_bytes = member_name_words.values().copied().max().unwrap_or(0) * 4;
    let interface_bytes =
        interface_ids.saturating_mul(max_members * BYTES_PER_INTERFACE_MEMBER + name_bytes);
    let function_bytes = (functions + entry_points)
        .saturating_mul(values)
        .saturating_mul(BYTES_PER_FUNCTION_VALUE);
    let estimate = interface_bytes.saturating_add(function_bytes);
    if estimate > MAX_ESTIMATED_BYTES {
        return Err(ScanError::TooLarge(format!(
            "translating the module could use about {} MiB ({functions} functions, {values} \
             constants and variables, {interface_ids} entry point interface words, structures of \
             up to {max_members} members); the limit is {} MiB",
            estimate >> 20,
            MAX_ESTIMATED_BYTES >> 20
        )));
    }
    Ok(())
}
