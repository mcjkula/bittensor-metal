//! Generates `c/src/skip.rs`: static-dispatch SCALE validators/skippers replacing the old 262 KB
//! static `wire_registry` blob.

extern crate alloc;

use alloc::collections::BTreeSet;
use core::fmt::Write as _;

use bittensor_metadata::query;
use bittensor_metadata::registry::bits::{BitOrder, BitStore};
use bittensor_metadata::registry::{Primitive, TypeDef, TypeId};

use crate::c_emit::EmitError;
use crate::c_emit::codecs::{self, CompactTarget};
use crate::header::Target;
use crate::header::builtins::{self, Builtin};
use crate::model::{Model, Type};

/// Renders `c/src/skip.rs` for all `TypeId`s in `ids`.
pub(crate) fn render(
    model: &Model<'_>,
    _target: &Target<'_>,
    ids: &BTreeSet<TypeId>,
) -> Result<String, EmitError> {
    let mut output = String::new();
    writeln!(output, "//! Static-dispatch SCALE wire validators and skippers.\n")?;
    writeln!(output, "use bittensor_metadata::depth::Depth;")?;
    writeln!(output, "use crate::support::{{self, DecodeError}};\n")?;
    for &id in ids {
        emit_one(model, id, &mut output)?;
    }
    Ok(output)
}

/// Emits `pub fn skip_type_<id>(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError>`.
fn emit_one(model: &Model<'_>, id: TypeId, output: &mut String) -> Result<(), EmitError> {
    let ty = model.type_by_id(id).ok_or(EmitError::Malformed)?;
    writeln!(
        output,
        "pub fn skip_type_{}(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {{",
        id.get()
    )?;
    emit_body(model, id, ty, output)?;
    writeln!(output, "}}\n")?;
    Ok(())
}

/// Emits the body of `skip_type_<id>`.
fn emit_body(
    model: &Model<'_>,
    id: TypeId,
    ty: &Type<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    if ty.fixed_size == Some(0) {
        let edges = model.zero_depth(id).map_err(|_err| EmitError::Malformed)?;
        if edges > 0 {
            writeln!(
                output,
                "    let _ = depth.require({edges}).map_err(|_| DecodeError::NestingTooDeep)?;"
            )?;
        } else {
            writeln!(output, "    let _ = depth;")?;
        }
        writeln!(output, "    Ok(input)")?;
        return Ok(());
    }
    if let TypeDef::Compact(inner) = ty.source.type_def {
        return emit_compact(model, inner, output);
    }
    if let Some(inner) = builtins::transparent_container_inner(model, id) {
        writeln!(
            output,
            "    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;"
        )?;
        writeln!(output, "    skip_type_{}(input, child)", inner.get())?;
        return Ok(());
    }
    if builtins::is_raw_byte_sequence(model, id).map_err(|_err| EmitError::Malformed)? {
        writeln!(output, "    let (_, rest) = support::decode_bytes(input, depth)?;")?;
        writeln!(output, "    Ok(rest)")?;
        return Ok(());
    }
    if builtins::is_string_type(model, id).map_err(|_err| EmitError::Malformed)? {
        writeln!(output, "    let _ = depth;")?;
        writeln!(output, "    let (_, rest) = support::decode_str(input)?;")?;
        writeln!(output, "    Ok(rest)")?;
        return Ok(());
    }
    let canonical = model.canonical_id(id);
    if canonical != id {
        writeln!(output, "    skip_type_{}(input, depth)", canonical.get())?;
        return Ok(());
    }
    if let Some(builtin) = builtins::match_builtin(model, canonical) {
        return emit_builtin(builtin, output);
    }
    emit_compound(model, ty, output)
}

/// Emits compact skipping.
fn emit_compact(model: &Model<'_>, inner: TypeId, output: &mut String) -> Result<(), EmitError> {
    let CompactTarget { edges, field_chain: _, primitive } =
        codecs::trace_compact_leaf(model, inner)?;
    writeln!(
        output,
        "    let _ = depth.require({edges}).map_err(|_| DecodeError::NestingTooDeep)?;"
    )?;
    let Some(primitive) = primitive else {
        writeln!(output, "    Ok(input)")?;
        return Ok(());
    };
    let target_ty = match primitive {
        Primitive::U8 => "u8",
        Primitive::U16 => "u16",
        Primitive::U32 => "u32",
        Primitive::U64 => "u64",
        Primitive::U128 => "u128",
        Primitive::Bool
        | Primitive::Char
        | Primitive::Str
        | Primitive::U256
        | Primitive::I8
        | Primitive::I16
        | Primitive::I32
        | Primitive::I64
        | Primitive::I128
        | Primitive::I256 => return Err(EmitError::Malformed),
    };
    writeln!(
        output,
        "    let (_, rest): ({target_ty}, &[u8]) = bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;"
    )?;
    writeln!(output, "    Ok(rest)")?;
    Ok(())
}

/// Emits builtin skipping.
fn emit_builtin(builtin: Builtin, output: &mut String) -> Result<(), EmitError> {
    match builtin {
        Builtin::AccountId32 | Builtin::H256 | Builtin::U256 => {
            writeln!(
                output,
                "    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;"
            )?;
            writeln!(output, "    let (_, rest) = support::take_chunk::<32>(input)?;")?;
            writeln!(output, "    Ok(rest)")?;
        }
        Builtin::H160 => {
            writeln!(
                output,
                "    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;"
            )?;
            writeln!(output, "    let (_, rest) = support::take_chunk::<20>(input)?;")?;
            writeln!(output, "    Ok(rest)")?;
        }
        Builtin::NetUid | Builtin::NetUidStorageIndex => {
            writeln!(
                output,
                "    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;"
            )?;
            writeln!(output, "    let (_, rest) = support::take_chunk::<2>(input)?;")?;
            writeln!(output, "    Ok(rest)")?;
        }
        Builtin::Era => {
            writeln!(output, "    support::skip_era(input, depth)")?;
        }
    }
    Ok(())
}

/// Emits skipping for primitives, sequences, arrays, tuples, bit sequences, composites, and
/// variants.
fn emit_compound(model: &Model<'_>, ty: &Type<'_>, output: &mut String) -> Result<(), EmitError> {
    match ty.source.type_def {
        TypeDef::Primitive(primitive) => emit_primitive(primitive, output),
        TypeDef::Sequence(elem) => {
            writeln!(
                output,
                "    let (len, mut rest) = bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;"
            )?;
            writeln!(output, "    if len > 0 {{")?;
            writeln!(
                output,
                "        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;"
            )?;
            writeln!(output, "        for _ in 0..len {{")?;
            writeln!(output, "            rest = skip_type_{}(rest, child)?;", elem.get())?;
            writeln!(output, "        }}")?;
            writeln!(output, "    }}")?;
            writeln!(output, "    Ok(rest)")?;
            Ok(())
        }
        TypeDef::Array { len, ty: elem } => emit_array(model, len, elem, output),
        TypeDef::Tuple(items) => {
            writeln!(
                output,
                "    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;"
            )?;
            writeln!(output, "    let mut rest = input;")?;
            for item in &items {
                let item_id = item.map_err(|_err| EmitError::Malformed)?;
                writeln!(output, "    rest = skip_type_{}(rest, child)?;", item_id.get())?;
            }
            writeln!(output, "    let _ = child;")?;
            writeln!(output, "    Ok(rest)")?;
            Ok(())
        }
        TypeDef::BitSequence(bits) => emit_bit_sequence(model, bits, output),
        TypeDef::Composite(fields) => {
            writeln!(
                output,
                "    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;"
            )?;
            writeln!(output, "    let mut rest = input;")?;
            for field in &fields {
                let field = field.map_err(|_err| EmitError::Malformed)?;
                writeln!(output, "    rest = skip_type_{}(rest, child)?;", field.ty.get())?;
            }
            writeln!(output, "    let _ = child;")?;
            writeln!(output, "    Ok(rest)")?;
            Ok(())
        }
        TypeDef::Variant(variants) => emit_variant(&variants, output),
        TypeDef::Compact(_) => Err(EmitError::Malformed),
    }
}

/// Emits primitive skipping.
fn emit_primitive(primitive: Primitive, output: &mut String) -> Result<(), EmitError> {
    writeln!(output, "    let _ = depth;")?;
    match primitive {
        Primitive::Bool => writeln!(output, "    Ok(support::decode_bool(input)?.1)")?,
        Primitive::Char => writeln!(output, "    Ok(support::decode_char(input)?.1)")?,
        Primitive::Str => writeln!(output, "    Ok(support::decode_str(input)?.1)")?,
        Primitive::U8 | Primitive::I8 => {
            writeln!(output, "    Ok(support::take_chunk::<1>(input)?.1)")?
        }
        Primitive::U16 | Primitive::I16 => {
            writeln!(output, "    Ok(support::take_chunk::<2>(input)?.1)")?
        }
        Primitive::U32 | Primitive::I32 => {
            writeln!(output, "    Ok(support::take_chunk::<4>(input)?.1)")?
        }
        Primitive::U64 | Primitive::I64 => {
            writeln!(output, "    Ok(support::take_chunk::<8>(input)?.1)")?
        }
        Primitive::U128 | Primitive::I128 => {
            writeln!(output, "    Ok(support::take_chunk::<16>(input)?.1)")?
        }
        Primitive::U256 | Primitive::I256 => {
            writeln!(output, "    Ok(support::take_chunk::<32>(input)?.1)")?
        }
    }
    Ok(())
}

/// Emits array skipping (fast byte-split for `[u8; N]`, per-element skip otherwise).
fn emit_array(
    model: &Model<'_>,
    len: u32,
    elem: TypeId,
    output: &mut String,
) -> Result<(), EmitError> {
    let elem_ty = model.type_by_id(elem).ok_or(EmitError::Malformed)?;
    writeln!(output, "    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;")?;
    if !elem_ty.has_path() && elem_ty.source.type_def == TypeDef::Primitive(Primitive::U8) {
        writeln!(output, "    let _ = child;")?;
        writeln!(output, "    Ok(support::take_chunk::<{len}>(input)?.1)")?;
        return Ok(());
    }
    writeln!(output, "    let mut rest = input;")?;
    writeln!(output, "    for _ in 0..{len}usize {{")?;
    writeln!(output, "        rest = skip_type_{}(rest, child)?;", elem.get())?;
    writeln!(output, "    }}")?;
    writeln!(output, "    Ok(rest)")?;
    Ok(())
}

/// Emits bit-sequence skipping.
fn emit_bit_sequence(
    model: &Model<'_>,
    bits: bittensor_metadata::registry::bits::BitSequenceDef,
    output: &mut String,
) -> Result<(), EmitError> {
    let format =
        query::bit_sequence_format(&model.table(), bits).map_err(|_err| EmitError::Malformed)?;
    let store = match format.store {
        BitStore::U8 => "bittensor_metadata::registry::bits::BitStore::U8",
        BitStore::U16 => "bittensor_metadata::registry::bits::BitStore::U16",
        BitStore::U32 => "bittensor_metadata::registry::bits::BitStore::U32",
        BitStore::U64 => "bittensor_metadata::registry::bits::BitStore::U64",
    };
    let order = match format.order {
        BitOrder::Lsb0 => "bittensor_metadata::registry::bits::BitOrder::Lsb0",
        BitOrder::Msb0 => "bittensor_metadata::registry::bits::BitOrder::Msb0",
    };
    writeln!(output, "    let _ = depth;")?;
    writeln!(
        output,
        "    let (_, _, rest) = support::decode_bit_sequence(input, {store}, {order})?;"
    )?;
    writeln!(output, "    Ok(rest)")?;
    Ok(())
}

/// Emits variant skipping.
fn emit_variant(
    variants: &bittensor_metadata::registry::variant::Variants<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    if variants.is_empty() {
        writeln!(output, "    let _ = (input, depth);")?;
        writeln!(output, "    Err(DecodeError::Malformed)")?;
        return Ok(());
    }
    writeln!(output, "    let ([tag], rest) = support::take_chunk::<1>(input)?;")?;
    writeln!(output, "    match tag {{")?;
    for variant in variants {
        let variant = variant.map_err(|_err| EmitError::Malformed)?;
        writeln!(output, "        {} => {{", variant.index)?;
        if variant.fields.is_empty() {
            writeln!(output, "            let _ = depth;")?;
            writeln!(output, "            Ok(rest)")?;
        } else {
            writeln!(
                output,
                "            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;"
            )?;
            writeln!(output, "            let mut cur = rest;")?;
            for field in &variant.fields {
                let field = field.map_err(|_err| EmitError::Malformed)?;
                writeln!(output, "            cur = skip_type_{}(cur, child)?;", field.ty.get())?;
            }
            writeln!(output, "            Ok(cur)")?;
        }
        writeln!(output, "        }}")?;
    }
    writeln!(output, "        _ => Err(DecodeError::Malformed),")?;
    writeln!(output, "    }}")?;
    Ok(())
}
