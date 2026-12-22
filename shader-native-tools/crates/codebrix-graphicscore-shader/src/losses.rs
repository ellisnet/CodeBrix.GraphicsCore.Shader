// Copyright (c) 2026 Jeremy Ellis and contributors

//! What naga would translate wrong without saying so.
//!
//! naga's WGSL writer passes over some properties of a module, and the WGSL it writes then means
//! something else than the SPIR-V did. The ones found here:
//!
//! * the layout of blocks: member offsets and array strides are in naga's module but not in the
//!   text, so WGSL's own layout rules apply (WGSL specification, section "Memory Layout");
//! * arrays of blocks, which need one binding for each element and become one variable;
//! * image operands and barrier scopes its SPIR-V front end does not know, which it only logs;
//! * early fragment tests, which it does not write;
//! * the signed remainder OpSMod, which it computes with floating-point numbers.

use naga::{AddressSpace, ArraySize, Handle, Module, Type, TypeInner};

const HEADER_WORDS: usize = 5;
const OP_SMOD: u32 = 139;

/// The beginnings of the messages naga's SPIR-V front end logs when it drops an operand.
const DROPPED_OPERANDS: [&str; 4] = [
    "Unknown image write ops",
    "Unknown image load op",
    "Unknown image sample operand",
    "Unsupported barrier execution scope",
];

/// Lists what the WGSL of a module would get wrong. `words` has passed the scan, `module` has been
/// validated, `messages` is what was logged while it was read.
pub fn find(words: &[u32], module: &Module, messages: &[String]) -> Vec<String> {
    let mut losses: Vec<String> = messages
        .iter()
        .filter(|message| {
            DROPPED_OPERANDS
                .iter()
                .any(|start| message.starts_with(start))
        })
        .cloned()
        .collect();
    if has_signed_modulo(words) {
        losses.push("OpSMod is computed with floating-point numbers".to_owned());
    }
    for entry_point in &module.entry_points {
        if entry_point.early_depth_test.is_some() {
            losses.push(format!(
                "early fragment tests of entry point '{}' are not written",
                entry_point.name
            ));
        }
    }
    block_layouts(module, &mut losses);
    losses
}

fn has_signed_modulo(words: &[u32]) -> bool {
    let mut at = HEADER_WORDS;
    while let Some(&word) = words.get(at) {
        if word & 0xffff == OP_SMOD {
            return true;
        }
        at += (word >> 16).max(1) as usize;
    }
    false
}

/// The size and alignment WGSL gives a type.
#[derive(Clone, Copy)]
struct Layout {
    size: u32,
    alignment: u32,
}

fn round_up(value: u32, alignment: u32) -> u32 {
    value.div_ceil(alignment).saturating_mul(alignment)
}

fn block_layouts(module: &Module, losses: &mut Vec<String>) {
    let mut in_block = vec![false; module.types.len()];
    for (_, variable) in module.global_variables.iter() {
        if matches!(
            variable.space,
            AddressSpace::Uniform | AddressSpace::Storage { .. } | AddressSpace::Immediate
        ) {
            in_block[variable.ty.index()] = true;
            if matches!(module.types[variable.ty].inner, TypeInner::Array { .. }) {
                losses.push(format!(
                    "the array of blocks '{}' becomes one variable",
                    variable.name.as_deref().unwrap_or("(no name)")
                ));
            }
        }
    }
    // A type always comes after the types it is made of.
    let types: Vec<(Handle<Type>, &Type)> = module.types.iter().collect();
    for (handle, ty) in types.iter().rev() {
        if in_block[handle.index()] {
            match ty.inner {
                TypeInner::Array { base, .. } => in_block[base.index()] = true,
                TypeInner::Struct { ref members, .. } => {
                    for member in members {
                        in_block[member.ty.index()] = true;
                    }
                }
                _ => {}
            }
        }
    }

    let mut layouts: Vec<Layout> = Vec::with_capacity(types.len());
    for (handle, ty) in types {
        let checked = in_block[handle.index()];
        let layout = match ty.inner {
            TypeInner::Scalar(scalar) | TypeInner::Atomic(scalar) => Layout {
                size: scalar.width.into(),
                alignment: scalar.width.into(),
            },
            TypeInner::Vector { size, scalar } => vector(size as u32, scalar.width),
            TypeInner::Matrix {
                columns,
                rows,
                scalar,
            } => {
                let column = vector(rows as u32, scalar.width);
                Layout {
                    size: round_up(column.size, column.alignment) * columns as u32,
                    alignment: column.alignment,
                }
            }
            TypeInner::Array { base, size, stride } => {
                let element = layouts[base.index()];
                let natural = round_up(element.size, element.alignment);
                if checked && stride != natural {
                    losses.push(format!(
                        "an array in a block has a stride of {stride} bytes, WGSL gives it {natural}"
                    ));
                }
                let count = match size {
                    ArraySize::Constant(count) => count.get(),
                    _ => 1,
                };
                Layout {
                    size: natural.saturating_mul(count),
                    alignment: element.alignment,
                }
            }
            TypeInner::Struct { ref members, .. } => {
                let mut end = 0u32;
                let mut alignment = 1;
                let mut differs = false;
                for (index, member) in members.iter().enumerate() {
                    let inner = layouts[member.ty.index()];
                    let natural = round_up(end, inner.alignment);
                    // Only the first one: those after it are moved by it.
                    if checked && !differs && member.offset != natural {
                        differs = true;
                        losses.push(format!(
                            "member {index} '{}' of block '{}' is at offset {}, WGSL puts it at \
                             {natural}",
                            member.name.as_deref().unwrap_or("(no name)"),
                            ty.name.as_deref().unwrap_or("(no name)"),
                            member.offset
                        ));
                    }
                    end = natural.saturating_add(inner.size);
                    alignment = alignment.max(inner.alignment);
                }
                Layout {
                    size: round_up(end, alignment),
                    alignment,
                }
            }
            // Not in blocks.
            _ => Layout {
                size: 0,
                alignment: 1,
            },
        };
        layouts.push(Layout {
            size: layout.size,
            alignment: layout.alignment.max(1),
        });
    }
}

fn vector(size: u32, width: u8) -> Layout {
    let width = u32::from(width);
    Layout {
        size: size * width,
        alignment: if size == 2 { 2 * width } else { 4 * width },
    }
}
