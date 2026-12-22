// Copyright (c) 2026 Jeremy Ellis and contributors

//! Keeps the written expressions shallow and short.
//!
//! naga writes an expression that is used once inside the expression that uses it, so a long
//! chain - a sum of two hundred terms, say - becomes two hundred nested parentheses. WGSL
//! compilers refuse such text (Dawn's parser stops at a nesting depth of 128) and the recursion
//! that writes it needs as much stack as the chain is long. An element access is written out again
//! for every use, which can even multiply the length of the text. Naming an expression in the
//! chain makes naga write it as a `let` of its own at the place where it is evaluated.

use naga::{Arena, Expression, Handle, SampleLevel, UniqueArena, valid};

/// The deepest nesting written into one expression.
const MAX_DEPTH: u32 = 24;
/// The most operations written into one expression.
const MAX_OPERATIONS: u32 = 256;

#[derive(Clone, Copy, Default)]
struct Size {
    depth: u32,
    operations: u32,
}

/// Names the expressions of `function` that would otherwise be nested too deeply.
pub fn limit(
    function: &mut naga::Function,
    info: &valid::FunctionInfo,
    types: &UniqueArena<naga::Type>,
) {
    let mut sizes = vec![Size::default(); function.expressions.len()];
    let mut named = Vec::new();
    for (handle, expression) in function.expressions.iter() {
        let mut size = Size::default();
        for_each_operand(expression, |operand| {
            // An operand always comes before its user in a validated module.
            let inner = sizes.get(operand.index()).copied().unwrap_or_default();
            size.depth = size.depth.max(inner.depth);
            size.operations = size.operations.saturating_add(inner.operations);
        });
        size.depth += 1;
        size.operations = size.operations.saturating_add(1);

        if size.depth >= MAX_DEPTH || size.operations >= MAX_OPERATIONS {
            if can_be_named(&function.expressions, handle, info, types) {
                named.push(handle);
                size = Size::default();
            }
        } else if info[handle].ref_count >= bake_count(expression) {
            // naga gives this one a name by itself.
            size = Size::default();
        }
        sizes[handle.index()] = size;
    }
    for handle in named {
        function
            .named_expressions
            .insert(handle, format!("part{}", handle.index()));
    }
}

/// How many uses make naga's WGSL writer name an expression without being asked.
fn bake_count(expression: &Expression) -> usize {
    match expression {
        Expression::Access { .. } | Expression::AccessIndex { .. } => usize::MAX,
        Expression::ImageSample { .. }
        | Expression::ImageLoad { .. }
        | Expression::Derivative { .. }
        | Expression::Load { .. } => 1,
        _ => 2,
    }
}

/// True for the expressions that are evaluated at one place and have a plain value: a pointer, an
/// image or a sampler cannot be the value of a WGSL `let`, or not everywhere.
fn can_be_named(
    expressions: &Arena<Expression>,
    handle: Handle<Expression>,
    info: &valid::FunctionInfo,
    types: &UniqueArena<naga::Type>,
) -> bool {
    use naga::TypeInner as T;
    !expressions[handle].needs_pre_emit()
        && matches!(
            info[handle].ty.inner_with(types),
            T::Scalar(_) | T::Vector { .. } | T::Matrix { .. } | T::Array { .. } | T::Struct { .. }
        )
}

fn for_each_operand(expression: &Expression, mut visit: impl FnMut(Handle<Expression>)) {
    let mut visit_all = |operands: &[Option<Handle<Expression>>]| {
        operands
            .iter()
            .flatten()
            .for_each(|&operand| visit(operand));
    };
    match *expression {
        Expression::Compose { ref components, .. } => {
            components
                .iter()
                .for_each(|&component| visit_all(&[Some(component)]));
        }
        Expression::Access { base, index } => visit_all(&[Some(base), Some(index)]),
        Expression::AccessIndex { base, .. } => visit_all(&[Some(base)]),
        Expression::Splat { value, .. } => visit_all(&[Some(value)]),
        Expression::Swizzle { vector, .. } => visit_all(&[Some(vector)]),
        Expression::Load { pointer } => visit_all(&[Some(pointer)]),
        Expression::ImageSample {
            coordinate,
            array_index,
            offset,
            ref level,
            depth_ref,
            ..
        } => {
            visit_all(&[Some(coordinate), array_index, offset, depth_ref]);
            match *level {
                SampleLevel::Auto | SampleLevel::Zero => {}
                SampleLevel::Exact(value) | SampleLevel::Bias(value) => visit_all(&[Some(value)]),
                SampleLevel::Gradient { x, y } => visit_all(&[Some(x), Some(y)]),
            }
        }
        Expression::ImageLoad {
            coordinate,
            array_index,
            sample,
            level,
            ..
        } => visit_all(&[Some(coordinate), array_index, sample, level]),
        Expression::ImageQuery {
            query: naga::ImageQuery::Size { level },
            ..
        } => visit_all(&[level]),
        Expression::Unary { expr, .. }
        | Expression::Derivative { expr, .. }
        | Expression::As { expr, .. } => visit_all(&[Some(expr)]),
        Expression::Binary { left, right, .. } => visit_all(&[Some(left), Some(right)]),
        Expression::Select {
            condition,
            accept,
            reject,
        } => visit_all(&[Some(condition), Some(accept), Some(reject)]),
        Expression::Relational { argument, .. } => visit_all(&[Some(argument)]),
        Expression::Math {
            arg,
            arg1,
            arg2,
            arg3,
            ..
        } => visit_all(&[Some(arg), arg1, arg2, arg3]),
        // The rest have no operands, or are results that naga always names.
        _ => {}
    }
}
