//! Generates `c/src/decode.rs`: static-dispatch SCALE decoders writing in place into zeroed
//! `#[repr(C)]` C views and deduplicated sequence cursors.

extern crate alloc;

use alloc::collections::BTreeSet;
use core::fmt::Write as _;

use bittensor_metadata::query;
use bittensor_metadata::registry::bits::{BitOrder, BitStore};
use bittensor_metadata::registry::variant::Variant;
use bittensor_metadata::registry::{Primitive, TypeDef, TypeId};

use crate::c_emit::carriers::RenderedCarriers;
use crate::c_emit::codecs::{self, CompactTarget};
use crate::c_emit::{self, EmitError};
use crate::header::Target;
use crate::header::builtins::{self, Builtin};
use crate::header::lowering::Carrier;
use crate::header::naming::Role;
use crate::model::{Model, Type};
use crate::names::{self, FieldName};

/// Renders `c/src/decode.rs` for all `TypeId`s in `ids`.
pub(crate) fn render(
    model: &Model<'_>,
    target: &Target<'_>,
    _carriers: &RenderedCarriers,
    ids: &BTreeSet<TypeId>,
) -> Result<String, EmitError> {
    let mut output = String::new();
    writeln!(
        output,
        "//! Static-dispatch SCALE decoders for output-reachable scale-info types.\n"
    )?;
    writeln!(output, "use bittensor_metadata::depth::Depth;")?;
    writeln!(output, "use crate::support::{{self, DecodeError}};\n")?;
    for &id in ids {
        emit_one(model, target, id, &mut output)?;
    }
    Ok(output)
}

/// Emits `pub unsafe fn decode_type_<id>(...)` for one `TypeId`.
fn emit_one(
    model: &Model<'_>,
    target: &Target<'_>,
    id: TypeId,
    output: &mut String,
) -> Result<(), EmitError> {
    let ty = model.type_by_id(id).ok_or(EmitError::Malformed)?;
    let rust_ty = codecs::codec_rust_type(model, target, id, Role::View)?;
    let raw_id = id.get();
    writeln!(output, "pub unsafe fn decode_type_{raw_id}<'a>(")?;
    writeln!(output, "    input: &'a [u8],")?;
    writeln!(output, "    depth: Depth,")?;
    writeln!(output, "    out: *mut {rust_ty},")?;
    writeln!(output, ") -> Result<&'a [u8], DecodeError> {{")?;
    emit_body(model, target, id, ty, output)?;
    writeln!(output, "}}\n")?;
    Ok(())
}

/// Emits the body of `decode_type_<id>`.
fn emit_body(
    model: &Model<'_>,
    target: &Target<'_>,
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
        writeln!(output, "    let _ = out;")?;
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
        writeln!(output, "    unsafe {{ decode_type_{}(input, child, out) }}", inner.get())?;
        return Ok(());
    }
    if builtins::is_raw_byte_sequence(model, id).map_err(|_err| EmitError::Malformed)? {
        writeln!(output, "    let (bytes, rest) = support::decode_bytes(input, depth)?;")?;
        writeln!(
            output,
            "    unsafe {{ out.write_unaligned(support::slice_from_bytes(bytes)) }};"
        )?;
        writeln!(output, "    Ok(rest)")?;
        return Ok(());
    }
    if builtins::is_string_type(model, id).map_err(|_err| EmitError::Malformed)? {
        writeln!(output, "    let _ = depth;")?;
        writeln!(output, "    let (bytes, rest) = support::decode_str(input)?;")?;
        writeln!(
            output,
            "    unsafe {{ out.write_unaligned(support::slice_from_bytes(bytes)) }};"
        )?;
        writeln!(output, "    Ok(rest)")?;
        return Ok(());
    }
    let canonical = model.canonical_id(id);
    if canonical != id {
        writeln!(output, "    unsafe {{ decode_type_{}(input, depth, out) }}", canonical.get())?;
        return Ok(());
    }
    if let Some(builtin) = builtins::match_builtin(model, canonical) {
        return emit_builtin(builtin, output);
    }
    if ty.recursive {
        writeln!(output, "    let rest = crate::skip::skip_type_{}(input, depth)?;", id.get())?;
        writeln!(output, "    let consumed = input.len().saturating_sub(rest.len());")?;
        writeln!(output, "    let slice = input.get(..consumed).ok_or(DecodeError::Malformed)?;")?;
        writeln!(
            output,
            "    unsafe {{ (&raw mut (*out).encoded).write_unaligned(support::slice_from_bytes(slice)) }};"
        )?;
        writeln!(output, "    Ok(rest)")?;
        return Ok(());
    }
    if let Some(opt) = builtins::match_option(model, canonical) {
        return emit_option(model, opt, output);
    }
    if builtins::is_fieldless_variant(model, canonical).map_err(|_err| EmitError::Malformed)? {
        return emit_unit_enum(model, ty, output);
    }
    emit_compound(model, target, canonical, ty, output)
}

/// Emits compact decoding into the unwrapped integer or newtype carrier.
fn emit_compact(model: &Model<'_>, inner: TypeId, output: &mut String) -> Result<(), EmitError> {
    let CompactTarget { edges, field_chain, primitive } = codecs::trace_compact_leaf(model, inner)?;
    writeln!(
        output,
        "    let _ = depth.require({edges}).map_err(|_| DecodeError::NestingTooDeep)?;"
    )?;
    let Some(primitive) = primitive else {
        writeln!(output, "    let _ = out;")?;
        writeln!(output, "    Ok(input)")?;
        return Ok(());
    };
    let suffix = codecs::field_chain_suffix(&field_chain)?;
    let target_ty = compact_target_rust_type(primitive)?;
    writeln!(
        output,
        "    let (value, rest): ({target_ty}, &'a [u8]) = bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;"
    )?;
    if primitive == Primitive::U128 {
        writeln!(
            output,
            "    unsafe {{ (&raw mut (*out){suffix}).write_unaligned(bittensor_c::scale::U128 {{ bytes: value.to_le_bytes() }}) }};"
        )?;
    } else {
        writeln!(output, "    unsafe {{ (&raw mut (*out){suffix}).write_unaligned(value) }};")?;
    }
    writeln!(output, "    Ok(rest)")?;
    Ok(())
}

/// Returns the compact-decodable Rust unsigned integer type name for `primitive`.
const fn compact_target_rust_type(primitive: Primitive) -> Result<&'static str, EmitError> {
    match primitive {
        Primitive::U8 => Ok("u8"),
        Primitive::U16 => Ok("u16"),
        Primitive::U32 => Ok("u32"),
        Primitive::U64 => Ok("u64"),
        Primitive::U128 => Ok("u128"),
        Primitive::Bool
        | Primitive::Char
        | Primitive::Str
        | Primitive::U256
        | Primitive::I8
        | Primitive::I16
        | Primitive::I32
        | Primitive::I64
        | Primitive::I128
        | Primitive::I256 => Err(EmitError::Malformed),
    }
}

/// Emits decoding for a base `include/bittensor.h` builtin type.
fn emit_builtin(builtin: Builtin, output: &mut String) -> Result<(), EmitError> {
    match builtin {
        Builtin::AccountId32 | Builtin::H256 | Builtin::U256 => {
            writeln!(
                output,
                "    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;"
            )?;
            writeln!(output, "    let (bytes, rest) = support::take_chunk::<32>(input)?;")?;
            writeln!(output, "    unsafe {{ (&raw mut (*out).bytes).write_unaligned(bytes) }};")?;
            writeln!(output, "    Ok(rest)")?;
        }
        Builtin::H160 => {
            writeln!(
                output,
                "    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;"
            )?;
            writeln!(output, "    let (bytes, rest) = support::take_chunk::<20>(input)?;")?;
            writeln!(output, "    unsafe {{ (&raw mut (*out).bytes).write_unaligned(bytes) }};")?;
            writeln!(output, "    Ok(rest)")?;
        }
        Builtin::NetUid | Builtin::NetUidStorageIndex => {
            writeln!(
                output,
                "    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;"
            )?;
            writeln!(output, "    let (bytes, rest) = support::take_chunk::<2>(input)?;")?;
            writeln!(
                output,
                "    unsafe {{ (&raw mut (*out).value).write_unaligned(u16::from_le_bytes(bytes)) }};"
            )?;
            writeln!(output, "    Ok(rest)")?;
        }
        Builtin::Era => {
            writeln!(output, "    let (era, rest) = support::decode_era(input, depth)?;")?;
            writeln!(output, "    unsafe {{ out.write_unaligned(era) }};")?;
            writeln!(output, "    Ok(rest)")?;
        }
    }
    Ok(())
}

/// Emits decoding for `Option<T>`.
fn emit_option(
    model: &Model<'_>,
    opt: builtins::OptionParts,
    output: &mut String,
) -> Result<(), EmitError> {
    let carries = model.type_carries_data(opt.some_ty).map_err(|_err| EmitError::Malformed)?;
    writeln!(output, "    let ([tag], rest) = support::take_chunk::<1>(input)?;")?;
    writeln!(output, "    match tag {{")?;
    writeln!(
        output,
        "        {} => {{ let _ = depth; unsafe {{ (&raw mut (*out).present).write_unaligned(0) }}; Ok(rest) }}",
        opt.none_index
    )?;
    writeln!(output, "        {} => {{", opt.some_index)?;
    writeln!(output, "            unsafe {{ (&raw mut (*out).present).write_unaligned(1) }};")?;
    if carries {
        writeln!(
            output,
            "            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;"
        )?;
        writeln!(
            output,
            "            unsafe {{ decode_type_{}(rest, child, &raw mut (*out).value) }}",
            opt.some_ty.get()
        )?;
    } else {
        let required =
            model.zero_depth(opt.some_ty).map_err(|_err| EmitError::Malformed)?.saturating_add(1);
        writeln!(
            output,
            "            let _ = depth.require({required}).map_err(|_| DecodeError::NestingTooDeep)?;"
        )?;
        writeln!(output, "            Ok(rest)")?;
    }
    writeln!(output, "        }}")?;
    writeln!(output, "        _ => Err(DecodeError::Malformed),")?;
    writeln!(output, "    }}")?;
    Ok(())
}

/// Emits decoding for a fieldless or empty variant enum (`typedef uint8_t`).
fn emit_unit_enum(model: &Model<'_>, ty: &Type<'_>, output: &mut String) -> Result<(), EmitError> {
    let TypeDef::Variant(variants) = ty.source.type_def else { return Err(EmitError::Malformed) };
    if variants.is_empty() {
        writeln!(output, "    let _ = (input, depth, out);")?;
        writeln!(output, "    Err(DecodeError::Malformed)")?;
        return Ok(());
    }
    let mut arms = Vec::new();
    let mut any_omitted = false;
    for variant in &variants {
        let variant = variant.map_err(|_err| EmitError::Malformed)?;
        let omitted =
            model.omitted_fields_depth(&variant.fields).map_err(|_err| EmitError::Malformed)?;
        if omitted.is_some() {
            any_omitted = true;
        }
        arms.push((variant.index, omitted));
    }
    writeln!(output, "    let ([tag], rest) = support::take_chunk::<1>(input)?;")?;
    if !any_omitted {
        writeln!(output, "    let _ = depth;")?;
        writeln!(output, "    match tag {{")?;
        write!(output, "        ")?;
        for (index, (tag, _)) in arms.iter().enumerate() {
            if index != 0 {
                write!(output, " | ")?;
            }
            write!(output, "{tag}")?;
        }
        writeln!(output, " => {{ unsafe {{ out.write_unaligned(tag) }}; Ok(rest) }}")?;
        writeln!(output, "        _ => Err(DecodeError::Malformed),")?;
        writeln!(output, "    }}")?;
        return Ok(());
    }
    writeln!(output, "    match tag {{")?;
    for (tag, omitted) in arms {
        match omitted {
            Some(edges) => {
                let required = edges.saturating_add(1);
                writeln!(
                    output,
                    "        {tag} => {{ let _ = depth.require({required}).map_err(|_| DecodeError::NestingTooDeep)?; unsafe {{ out.write_unaligned({tag}) }}; Ok(rest) }}"
                )?;
            }
            None => {
                writeln!(
                    output,
                    "        {tag} => {{ let _ = depth; unsafe {{ out.write_unaligned({tag}) }}; Ok(rest) }}"
                )?;
            }
        }
    }
    writeln!(output, "        _ => Err(DecodeError::Malformed),")?;
    writeln!(output, "    }}")?;
    Ok(())
}

/// Emits decoding for primitives, sequences, arrays, tuples, bit sequences, composites, and
/// data-carrying variants.
fn emit_compound(
    model: &Model<'_>,
    target: &Target<'_>,
    canonical: TypeId,
    ty: &Type<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    match ty.source.type_def {
        TypeDef::Primitive(primitive) => emit_primitive(primitive, output),
        TypeDef::Sequence(elem) => emit_cursor_init(target, canonical, elem, None, output),
        TypeDef::Array { len, ty: elem } => {
            if model.type_by_id(elem).is_some_and(|elem_ty| elem_ty.fixed_size.is_none()) {
                emit_cursor_init(target, canonical, elem, Some(len), output)
            } else {
                emit_fixed_array(model, target, len, elem, output)
            }
        }
        TypeDef::Tuple(items) => emit_tuple(model, &items, output),
        TypeDef::BitSequence(bits) => emit_bit_sequence(model, bits, output),
        TypeDef::Composite(fields) => emit_composite(model, &fields, output),
        TypeDef::Variant(variants) => emit_variant(model, &variants, output),
        TypeDef::Compact(_) => Err(EmitError::Malformed),
    }
}

/// Emits primitive scalar / wide-integer decoding.
fn emit_primitive(primitive: Primitive, output: &mut String) -> Result<(), EmitError> {
    writeln!(output, "    let _ = depth;")?;
    match primitive {
        Primitive::Bool => {
            writeln!(output, "    let (value, rest) = support::decode_bool(input)?;")?;
            writeln!(output, "    unsafe {{ out.write_unaligned(value) }};")?;
        }
        Primitive::Char => {
            writeln!(output, "    let (value, rest) = support::decode_char(input)?;")?;
            writeln!(output, "    unsafe {{ out.write_unaligned(value) }};")?;
        }
        Primitive::U8 => {
            writeln!(output, "    let ([value], rest) = support::take_chunk::<1>(input)?;")?;
            writeln!(output, "    unsafe {{ out.write_unaligned(value) }};")?;
        }
        Primitive::I8 => {
            writeln!(output, "    let ([value], rest) = support::take_chunk::<1>(input)?;")?;
            writeln!(output, "    unsafe {{ out.write_unaligned(i8::from_le_bytes([value])) }};")?;
        }
        Primitive::U16 | Primitive::I16 => {
            let rust = if primitive == Primitive::U16 { "u16" } else { "i16" };
            writeln!(output, "    let (bytes, rest) = support::take_chunk::<2>(input)?;")?;
            writeln!(
                output,
                "    unsafe {{ out.write_unaligned({rust}::from_le_bytes(bytes)) }};"
            )?;
        }
        Primitive::U32 | Primitive::I32 => {
            let rust = if primitive == Primitive::U32 { "u32" } else { "i32" };
            writeln!(output, "    let (bytes, rest) = support::take_chunk::<4>(input)?;")?;
            writeln!(
                output,
                "    unsafe {{ out.write_unaligned({rust}::from_le_bytes(bytes)) }};"
            )?;
        }
        Primitive::U64 | Primitive::I64 => {
            let rust = if primitive == Primitive::U64 { "u64" } else { "i64" };
            writeln!(output, "    let (bytes, rest) = support::take_chunk::<8>(input)?;")?;
            writeln!(
                output,
                "    unsafe {{ out.write_unaligned({rust}::from_le_bytes(bytes)) }};"
            )?;
        }
        Primitive::U128 | Primitive::I128 => {
            writeln!(output, "    let (bytes, rest) = support::take_chunk::<16>(input)?;")?;
            writeln!(output, "    unsafe {{ (&raw mut (*out).bytes).write_unaligned(bytes) }};")?;
        }
        Primitive::U256 | Primitive::I256 => {
            writeln!(output, "    let (bytes, rest) = support::take_chunk::<32>(input)?;")?;
            writeln!(output, "    unsafe {{ (&raw mut (*out).bytes).write_unaligned(bytes) }};")?;
        }
        Primitive::Str => {
            writeln!(output, "    let (bytes, rest) = support::decode_str(input)?;")?;
            writeln!(
                output,
                "    unsafe {{ out.write_unaligned(support::slice_from_bytes(bytes)) }};"
            )?;
        }
    }
    writeln!(output, "    Ok(rest)")?;
    Ok(())
}

/// Emits initialization of a deduplicated `SeqCursor` for a `Sequence(elem)` or dynamic `Array`.
fn emit_cursor_init(
    target: &Target<'_>,
    canonical: TypeId,
    elem: TypeId,
    fixed_len: Option<u32>,
    output: &mut String,
) -> Result<(), EmitError> {
    let Carrier::Struct(cursor_name) =
        target.catalog.carriers().get(&(canonical, Role::View)).ok_or(EmitError::Malformed)?
    else {
        return Err(EmitError::Malformed);
    };
    let tag = target
        .catalog
        .cursor_tags()
        .get(&(elem, cursor_name.clone()))
        .copied()
        .ok_or(EmitError::Malformed)?;
    if let Some(count) = fixed_len {
        writeln!(output, "    let count: u32 = {count};")?;
        writeln!(output, "    let items_start = input;")?;
    } else {
        writeln!(
            output,
            "    let (len, items_start) = bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;"
        )?;
        writeln!(
            output,
            "    let count = u32::try_from(len).map_err(|_| DecodeError::Malformed)?;"
        )?;
    }
    writeln!(output, "    let mut rest = items_start;")?;
    writeln!(output, "    if count > 0 {{")?;
    writeln!(
        output,
        "        let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;"
    )?;
    writeln!(output, "        for _ in 0..count {{")?;
    writeln!(output, "            rest = crate::skip::skip_type_{}(rest, child)?;", elem.get())?;
    writeln!(output, "        }}")?;
    writeln!(output, "    }}")?;
    writeln!(output, "    let consumed = items_start.len().saturating_sub(rest.len());")?;
    writeln!(
        output,
        "    let slice = items_start.get(..consumed).ok_or(DecodeError::Malformed)?;"
    )?;
    writeln!(
        output,
        "    unsafe {{ out.write_unaligned(support::SeqCursor::new(0x{tag:08X}u32, count, slice)) }};"
    )?;
    writeln!(output, "    Ok(rest)")?;
    Ok(())
}

/// Emits decoding for a fixed-size element array `[elem; len]`.
fn emit_fixed_array(
    model: &Model<'_>,
    target: &Target<'_>,
    len: u32,
    elem: TypeId,
    output: &mut String,
) -> Result<(), EmitError> {
    let elem_ty = model.type_by_id(elem).ok_or(EmitError::Malformed)?;
    writeln!(output, "    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;")?;
    if !elem_ty.has_path() && elem_ty.source.type_def == TypeDef::Primitive(Primitive::U8) {
        writeln!(output, "    let _ = child;")?;
        writeln!(output, "    let (bytes, rest) = support::take_chunk::<{len}>(input)?;")?;
        writeln!(output, "    unsafe {{ out.write_unaligned(bytes) }};")?;
        writeln!(output, "    Ok(rest)")?;
        return Ok(());
    }
    writeln!(output, "    let mut rest = input;")?;
    if let Some(arr_field) = codecs::standalone_array_field(model, target, elem, Role::View) {
        let (unwrapped, _) =
            builtins::unwrap_transparent(model, elem).map_err(|_err| EmitError::Malformed)?;
        let canonical = model.canonical_id(unwrapped);
        let exact = target
            .dynamic_types
            .iter()
            .find(|decl| decl.type_id == Some(canonical) && !decl.is_input);
        let found = match exact {
            Some(decl) => decl,
            None => target
                .dynamic_types
                .iter()
                .find(|decl| decl.type_id == Some(canonical))
                .ok_or(EmitError::Malformed)?,
        };
        writeln!(output, "    let base = out.cast::<crate::types::{}>();", found.name)?;
        writeln!(output, "    for index in 0..{len}usize {{")?;
        writeln!(
            output,
            "        rest = unsafe {{ decode_type_{}(rest, child, &raw mut (*base.add(index)).{arr_field}) }}?;",
            elem.get()
        )?;
    } else {
        let elem_rust = codecs::codec_rust_type(model, target, elem, Role::View)?;
        writeln!(output, "    let base = out.cast::<{elem_rust}>();")?;
        writeln!(output, "    for index in 0..{len}usize {{")?;
        writeln!(
            output,
            "        rest = unsafe {{ decode_type_{}(rest, child, base.add(index)) }}?;",
            elem.get()
        )?;
    }
    writeln!(output, "    }}")?;
    writeln!(output, "    Ok(rest)")?;
    Ok(())
}

/// Emits decoding for a tuple struct.
fn emit_tuple(
    model: &Model<'_>,
    items: &bittensor_metadata::registry::TypeIds<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let mut all_items = Vec::new();
    let mut carried = Vec::new();
    for item in items {
        let item_id = item.map_err(|_err| EmitError::Malformed)?;
        all_items.push(item_id);
        if model.type_carries_data(item_id).map_err(|_err| EmitError::Malformed)? {
            carried.push(item_id);
        }
    }
    writeln!(output, "    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;")?;
    if let Some(omitted) = model.omitted_items_depth(items).map_err(|_err| EmitError::Malformed)?
        && omitted > 0
    {
        writeln!(
            output,
            "    let _ = child.require({omitted}).map_err(|_| DecodeError::NestingTooDeep)?;"
        )?;
    }
    writeln!(output, "    let mut rest = input;")?;
    let count = carried.len();
    let mut position: usize = 0;
    for item_id in all_items {
        if !model.type_carries_data(item_id).map_err(|_err| EmitError::Malformed)? {
            continue;
        }
        let field = c_emit::rust_field_ident(&format!("{}", FieldName::new(None, count, position)));
        position = position.saturating_add(1);
        writeln!(
            output,
            "    rest = unsafe {{ decode_type_{}(rest, child, &raw mut (*out).{field}) }}?;",
            item_id.get()
        )?;
    }
    writeln!(output, "    let _ = (child, out);")?;
    writeln!(output, "    Ok(rest)")?;
    Ok(())
}

/// Emits decoding for a `BitSequence`.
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
        "    let (bit_len, storage, rest) = support::decode_bit_sequence(input, {store}, {order})?;"
    )?;
    writeln!(output, "    unsafe {{ (&raw mut (*out).bit_length).write_unaligned(bit_len) }};")?;
    writeln!(output, "    unsafe {{ (&raw mut (*out).storage).write_unaligned(storage) }};")?;
    writeln!(output, "    Ok(rest)")?;
    Ok(())
}

/// Emits decoding for a composite struct.
fn emit_composite(
    model: &Model<'_>,
    fields: &bittensor_metadata::registry::field::Fields<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let carried = codecs::carried_field_names(model, fields)?;
    writeln!(output, "    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;")?;
    if let Some(omitted) =
        model.omitted_fields_depth(fields).map_err(|_err| EmitError::Malformed)?
        && omitted > 0
    {
        writeln!(
            output,
            "    let _ = child.require({omitted}).map_err(|_| DecodeError::NestingTooDeep)?;"
        )?;
    }
    writeln!(output, "    let mut rest = input;")?;
    for (field_name, field_ty) in carried {
        writeln!(
            output,
            "    rest = unsafe {{ decode_type_{}(rest, child, &raw mut (*out).{field_name}) }}?;",
            field_ty.get()
        )?;
    }
    writeln!(output, "    let _ = (child, out);")?;
    writeln!(output, "    Ok(rest)")?;
    Ok(())
}

/// Emits decoding for a data-carrying variant enum (including `Result<T, E>`).
fn emit_variant(
    model: &Model<'_>,
    variants: &bittensor_metadata::registry::variant::Variants<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    writeln!(output, "    let ([tag], rest) = support::take_chunk::<1>(input)?;")?;
    writeln!(output, "    unsafe {{ (&raw mut (*out).kind).write_unaligned(tag) }};")?;
    writeln!(output, "    match tag {{")?;
    for variant in variants {
        let variant = variant.map_err(|_err| EmitError::Malformed)?;
        emit_variant_arm(model, &variant, output)?;
    }
    writeln!(output, "        _ => Err(DecodeError::Malformed),")?;
    writeln!(output, "    }}")?;
    Ok(())
}

/// Emits one `match tag` arm for `variant`.
fn emit_variant_arm(
    model: &Model<'_>,
    variant: &Variant<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let carried = codecs::carried_field_names(model, &variant.fields)?;
    let omitted =
        model.omitted_fields_depth(&variant.fields).map_err(|_err| EmitError::Malformed)?;
    writeln!(output, "        {} => {{", variant.index)?;
    if carried.is_empty() {
        match omitted {
            Some(edges) => {
                let required = edges.saturating_add(1);
                writeln!(
                    output,
                    "            let _ = depth.require({required}).map_err(|_| DecodeError::NestingTooDeep)?;"
                )?;
            }
            None => {
                writeln!(output, "            let _ = depth;")?;
            }
        }
        writeln!(output, "            Ok(rest)")?;
        writeln!(output, "        }}")?;
        return Ok(());
    }
    let arm_c = names::c_field_identifier(variant.name).map_err(|_err| EmitError::Malformed)?;
    let arm = c_emit::rust_field_ident(&arm_c);
    writeln!(
        output,
        "            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;"
    )?;
    if let Some(edges) = omitted
        && edges > 0
    {
        writeln!(
            output,
            "            let _ = child.require({edges}).map_err(|_| DecodeError::NestingTooDeep)?;"
        )?;
    }
    if carried.len() == 1
        && let Some((_, sole_ty)) = carried.first()
    {
        writeln!(
            output,
            "            unsafe {{ decode_type_{}(rest, child, &raw mut (*out).value.{arm}) }}",
            sole_ty.get()
        )?;
    } else {
        writeln!(output, "            let mut cur = rest;")?;
        for (field_name, field_ty) in carried {
            writeln!(
                output,
                "            cur = unsafe {{ decode_type_{}(cur, child, &raw mut (*out).value.{arm}.{field_name}) }}?;",
                field_ty.get()
            )?;
        }
        writeln!(output, "            Ok(cur)")?;
    }
    writeln!(output, "        }}")?;
    Ok(())
}
