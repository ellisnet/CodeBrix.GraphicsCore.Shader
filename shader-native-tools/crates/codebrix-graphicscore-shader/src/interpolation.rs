// Copyright (c) 2026 Jeremy Ellis and contributors

//! Brings back the "centroid" and "sample" of values handed from one stage to the next.
//!
//! naga's SPIR-V front end reads the two decorations but then gives every value that says nothing
//! about its perspective the default interpolation, and with it the default place, the centre of
//! the pixel. SPIR-V has no decoration for "with perspective", so such a value always loses its
//! place. What the module said is put back here.

use std::collections::{HashMap, HashSet};

use naga::{Binding, Interpolation, Module, Sampling, ShaderStage, TypeInner};

const HEADER_WORDS: usize = 5;

const OP_ENTRY_POINT: u32 = 15;
const OP_TYPE_POINTER: u32 = 32;
const OP_VARIABLE: u32 = 59;
const OP_DECORATE: u32 = 71;
const OP_MEMBER_DECORATE: u32 = 72;

const CENTROID: u32 = 16;
const SAMPLE: u32 = 17;
const LOCATION: u32 = 30;

const STORAGE_INPUT: u32 = 1;
const STORAGE_OUTPUT: u32 = 3;

/// What is decorated: an id, or a member of a type.
type Target = (u32, Option<u32>);

/// Where values of one stage are taken somewhere else than at the centre: the stage (SPIR-V's
/// number), whether it is an output, the location.
type Places = HashMap<(u32, bool, u32), Sampling>;

/// Writes the places the module's words ask for into naga's module. Gives the reason if that is
/// not possible.
pub fn restore(words: &[u32], module: &mut Module) -> Result<(), String> {
    let places = find(words);
    if places.is_empty() {
        return Ok(());
    }
    for index in 0..module.entry_points.len() {
        let entry_point = &mut module.entry_points[index];
        let stage = match entry_point.stage {
            ShaderStage::Vertex => 0,
            ShaderStage::Fragment => 4,
            _ => continue,
        };
        if stage == 4 {
            for argument in &mut entry_point.function.arguments {
                if let Some(binding) = &mut argument.binding {
                    apply(binding, stage, false, &places);
                }
            }
            continue;
        }
        let Some(result) = &mut entry_point.function.result else {
            continue;
        };
        if let Some(binding) = &mut result.binding {
            apply(binding, stage, true, &places);
            continue;
        }
        let handle = result.ty;
        let mut ty = module.types[handle].clone();
        let mut changed = false;
        if let TypeInner::Struct { members, .. } = &mut ty.inner {
            for binding in members.iter_mut().filter_map(|m| m.binding.as_mut()) {
                changed |= apply(binding, stage, true, &places);
            }
        }
        if changed {
            if module.types.get(&ty).is_some() {
                return Err("two entry points hand on the same values at different places".into());
            }
            module.types.replace(handle, ty);
        }
    }
    Ok(())
}

fn apply(binding: &mut Binding, stage: u32, output: bool, places: &Places) -> bool {
    if let Binding::Location {
        location,
        interpolation: Some(Interpolation::Perspective),
        sampling,
        ..
    } = binding
        && let Some(&place) = places.get(&(stage, output, *location))
        && *sampling != Some(place)
    {
        *sampling = Some(place);
        return true;
    }
    false
}

/// Reads the decorations. `words` has passed the scan, so every instruction is complete.
fn find(words: &[u32]) -> Places {
    let mut sampling: HashMap<Target, Sampling> = HashMap::new();
    let mut locations: HashMap<Target, u32> = HashMap::new();
    let mut pointees: HashMap<u32, u32> = HashMap::new();
    let mut variables: Vec<(u32, u32, bool)> = Vec::new();
    let mut entry_points: Vec<&[u32]> = Vec::new();
    let mut at = HEADER_WORDS;
    while let Some(&word) = words.get(at) {
        let count = (word >> 16).max(1) as usize;
        let operands = &words[at + 1..words.len().min(at + count)];
        let decoration = match (word & 0xffff, operands) {
            (OP_DECORATE, [id, rest @ ..]) => Some(((*id, None), rest)),
            (OP_MEMBER_DECORATE, [id, member, rest @ ..]) => Some(((*id, Some(*member)), rest)),
            (OP_ENTRY_POINT, _) => {
                entry_points.push(operands);
                None
            }
            (OP_TYPE_POINTER, [id, _, pointee]) => {
                pointees.insert(*id, *pointee);
                None
            }
            (OP_VARIABLE, [ty, id, class @ (STORAGE_INPUT | STORAGE_OUTPUT), ..]) => {
                variables.push((*id, *ty, *class == STORAGE_OUTPUT));
                None
            }
            _ => None,
        };
        match decoration {
            Some((target, [CENTROID])) => {
                sampling.insert(target, Sampling::Centroid);
            }
            Some((target, [SAMPLE])) => {
                sampling.insert(target, Sampling::Sample);
            }
            Some((target, &[LOCATION, location])) => {
                locations.insert(target, location);
            }
            _ => {}
        }
        at += count;
    }
    let mut places = Places::new();
    if sampling.is_empty() {
        return places;
    }

    let mut by_id: HashMap<u32, Vec<(Option<u32>, Sampling)>> = HashMap::new();
    for ((id, member), place) in sampling {
        by_id.entry(id).or_default().push((member, place));
    }
    for entry_point in entry_points {
        let interface: HashSet<u32> = entry_point.iter().skip(2).copied().collect();
        for &(id, ty, output) in variables.iter().filter(|v| interface.contains(&v.0)) {
            // On the variable itself, or on the members of the block it is.
            let block = pointees.get(&ty).copied().unwrap_or(0);
            for (target, whole) in [(id, true), (block, false)] {
                for &(member, place) in by_id.get(&target).into_iter().flatten() {
                    if member.is_none() == whole
                        && let Some(&location) = locations.get(&(target, member))
                    {
                        places.insert((entry_point[0], output, location), place);
                    }
                }
            }
        }
    }
    places
}
