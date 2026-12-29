//! Generates `c/src/encode.rs`: static-dispatch SCALE encoders for every input-reachable `TypeId`.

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
use crate::header::naming::Role;
use crate::model::{Model, Type};
use crate::names::{self, FieldName};

/// Renders `c/src/encode.rs` for all `TypeId`s in `ids`.
pub(crate) fn render(
    model: &Model<'_>,
    target: &Target<'_>,
    _carriers: &RenderedCarriers,
    ids: &BTreeSet<TypeId>,
) -> Result<String, EmitError> {
    let mut output = String::new();
    writeln!(output, "//! Static-dispatch SCALE encoders for input-reachable scale-info types.\n")?;
    writeln!(output, "use bittensor_metadata::depth::Depth;")?;
    writeln!(output, "use crate::support::{{self, EncodeError, Sink}};\n")?;
    for &id in ids {
        emit_one(model, target, id, &mut output)?;
    }
    Ok(output)
}

/// Emits `pub unsafe fn encode_type_<id>(...)` for one `TypeId`.
fn emit_one(
    model: &Model<'_>,
    target: &Target<'_>,
    id: TypeId,
    output: &mut String,
) -> Result<(), EmitError> {
    let ty = model.type_by_id(id).ok_or(EmitError::Malformed)?;
    let rust_ty = codecs::codec_rust_type(model, target, id, Role::Input)?;
    let raw_id = id.get();
    writeln!(output, "pub unsafe fn encode_type_{raw_id}(")?;
    writeln!(output, "    ptr: *const {rust_ty},")?;
    writeln!(output, "    depth: Depth,")?;
    writeln!(output, "    sink: &mut Sink<'_>,")?;
    writeln!(output, ") -> Result<(), EncodeError> {{")?;
    emit_body(model, target, id, ty, output)?;
    writeln!(output, "}}\n")?;
    Ok(())
}

/// Emits the body of `encode_type_<id>`.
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
                "    let _ = depth.require({edges}).map_err(|_| EncodeError::NestingTooDeep)?;"
            )?;
        } else {
            writeln!(output, "    let _ = depth;")?;
        }
        writeln!(output, "    let _ = (ptr, sink);")?;
        writeln!(output, "    Ok(())")?;
        return Ok(());
    }
    if let TypeDef::Compact(inner) = ty.source.type_def {
        return emit_compact(model, inner, output);
    }
    if let Some(inner) = builtins::transparent_container_inner(model, id) {
        writeln!(
            output,
            "    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;"
        )?;
        writeln!(output, "    unsafe {{ encode_type_{}(ptr, child, sink) }}", inner.get())?;
        return Ok(());
    }
    if builtins::is_raw_byte_sequence(model, id).map_err(|_err| EmitError::Malformed)? {
        writeln!(output, "    let slice = unsafe {{ ptr.read_unaligned() }};")?;
        writeln!(
            output,
            "    if slice.len > 0 {{ let _ = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?; }}"
        )?;
        writeln!(output, "    unsafe {{ sink.write_byte_slice(slice) }}")?;
        return Ok(());
    }
    if builtins::is_string_type(model, id).map_err(|_err| EmitError::Malformed)? {
        writeln!(output, "    let _ = depth;")?;
        writeln!(output, "    let slice = unsafe {{ ptr.read_unaligned() }};")?;
        writeln!(output, "    unsafe {{ sink.write_str_slice(slice) }}")?;
        return Ok(());
    }
    let canonical = model.canonical_id(id);
    if canonical != id {
        writeln!(output, "    unsafe {{ encode_type_{}(ptr, depth, sink) }}", canonical.get())?;
        return Ok(());
    }
    if let Some(builtin) = builtins::match_builtin(model, canonical) {
        return emit_builtin(builtin, output);
    }
    if let Some(opt) = builtins::match_option(model, canonical) {
        return emit_option(model, target, opt, output);
    }
    if builtins::is_fieldless_variant(model, canonical).map_err(|_err| EmitError::Malformed)? {
        return emit_unit_enum(model, ty, output);
    }
    emit_compound(model, target, ty, output)
}

/// Emits encoding for `Compact<inner>`.
fn emit_compact(model: &Model<'_>, inner: TypeId, output: &mut String) -> Result<(), EmitError> {
    let CompactTarget { edges, field_chain, primitive } = codecs::trace_compact_leaf(model, inner)?;
    writeln!(
        output,
        "    let _ = depth.require({edges}).map_err(|_| EncodeError::NestingTooDeep)?;"
    )?;
    let Some(primitive) = primitive else {
        writeln!(output, "    let _ = (ptr, sink);")?;
        writeln!(output, "    Ok(())")?;
        return Ok(());
    };
    let suffix = codecs::field_chain_suffix(&field_chain)?;
    if primitive == Primitive::U128 {
        writeln!(
            output,
            "    let raw = u128::from_le_bytes(unsafe {{ (&raw const (*ptr){suffix}).read_unaligned().bytes }});"
        )?;
        writeln!(output, "    sink.write_compact(raw)")?;
    } else {
        writeln!(
            output,
            "    let raw = unsafe {{ (&raw const (*ptr){suffix}).read_unaligned() }};"
        )?;
        writeln!(output, "    sink.write_compact(u128::from(raw))")?;
    }
    Ok(())
}

/// Emits encoding for a base `include/bittensor.h` builtin type.
fn emit_builtin(builtin: Builtin, output: &mut String) -> Result<(), EmitError> {
    match builtin {
        Builtin::AccountId32 | Builtin::H160 | Builtin::H256 | Builtin::U256 => {
            writeln!(
                output,
                "    let _ = depth.require(2).map_err(|_| EncodeError::NestingTooDeep)?;"
            )?;
            writeln!(
                output,
                "    let bytes = unsafe {{ (&raw const (*ptr).bytes).read_unaligned() }};"
            )?;
            writeln!(output, "    sink.write_bytes(&bytes)")?;
        }
        Builtin::NetUid | Builtin::NetUidStorageIndex => {
            writeln!(
                output,
                "    let _ = depth.require(1).map_err(|_| EncodeError::NestingTooDeep)?;"
            )?;
            writeln!(
                output,
                "    let value = unsafe {{ (&raw const (*ptr).value).read_unaligned() }};"
            )?;
            writeln!(output, "    sink.write_bytes(&value.to_le_bytes())")?;
        }
        Builtin::Era => {
            writeln!(
                output,
                "    let present = unsafe {{ (&raw const (*ptr).present).read_unaligned() }};"
            )?;
            writeln!(output, "    let (period, phase) = if present == 1 {{")?;
            writeln!(
                output,
                "        unsafe {{ ((&raw const (*ptr).value.period).read_unaligned(), (&raw const (*ptr).value.phase).read_unaligned()) }}"
            )?;
            writeln!(output, "    }} else {{")?;
            writeln!(output, "        (0, 0)")?;
            writeln!(output, "    }};")?;
            writeln!(output, "    support::encode_era(present, period, phase, depth, sink)")?;
        }
    }
    Ok(())
}

/// Emits encoding for `Option<T>`.
fn emit_option(
    model: &Model<'_>,
    target: &Target<'_>,
    opt: builtins::OptionParts,
    output: &mut String,
) -> Result<(), EmitError> {
    let carries = model.type_carries_data(opt.some_ty).map_err(|_err| EmitError::Malformed)?;
    writeln!(
        output,
        "    let present = unsafe {{ (&raw const (*ptr).present).read_unaligned() }};"
    )?;
    writeln!(output, "    match present {{")?;
    writeln!(output, "        0 => {{ let _ = depth; sink.write_byte({}) }}", opt.none_index)?;
    writeln!(output, "        1 => {{")?;
    writeln!(output, "            sink.write_byte({})?;", opt.some_index)?;
    if carries {
        writeln!(
            output,
            "            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;"
        )?;
        emit_child_call(model, target, opt.some_ty, "&raw const (*ptr).value", "child", output)?;
    } else {
        let required =
            model.zero_depth(opt.some_ty).map_err(|_err| EmitError::Malformed)?.saturating_add(1);
        writeln!(
            output,
            "            let _ = depth.require({required}).map_err(|_| EncodeError::NestingTooDeep)?;"
        )?;
    }
    writeln!(output, "            Ok(())")?;
    writeln!(output, "        }}")?;
    writeln!(output, "        _ => Err(EncodeError::InvalidValue),")?;
    writeln!(output, "    }}")?;
    Ok(())
}

/// Emits encoding for a fieldless or empty variant enum (`typedef uint8_t`).
fn emit_unit_enum(model: &Model<'_>, ty: &Type<'_>, output: &mut String) -> Result<(), EmitError> {
    let TypeDef::Variant(variants) = ty.source.type_def else { return Err(EmitError::Malformed) };
    if variants.is_empty() {
        writeln!(output, "    let _ = (ptr, depth, sink);")?;
        writeln!(output, "    Err(EncodeError::InvalidValue)")?;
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
    writeln!(output, "    let tag = unsafe {{ ptr.read_unaligned() }};")?;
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
        writeln!(output, " => sink.write_byte(tag),")?;
        writeln!(output, "        _ => Err(EncodeError::InvalidValue),")?;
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
                    "        {tag} => {{ let _ = depth.require({required}).map_err(|_| EncodeError::NestingTooDeep)?; sink.write_byte({tag}) }}"
                )?;
            }
            None => {
                writeln!(output, "        {tag} => {{ let _ = depth; sink.write_byte({tag}) }}")?;
            }
        }
    }
    writeln!(output, "        _ => Err(EncodeError::InvalidValue),")?;
    writeln!(output, "    }}")?;
    Ok(())
}

/// Emits encoding for primitives, sequences, arrays, tuples, bit sequences, composites, and
/// data-carrying variants.
fn emit_compound(
    model: &Model<'_>,
    target: &Target<'_>,
    ty: &Type<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    match ty.source.type_def {
        TypeDef::Primitive(primitive) => emit_primitive(primitive, output),
        TypeDef::Sequence(elem) => emit_sequence(model, target, elem, output),
        TypeDef::Array { len, ty: elem } => emit_array(model, target, len, elem, output),
        TypeDef::Tuple(items) => emit_tuple(model, target, &items, output),
        TypeDef::BitSequence(bits) => emit_bit_sequence(model, bits, output),
        TypeDef::Composite(fields) => emit_composite(model, target, &fields, output),
        TypeDef::Variant(variants) => emit_variant(model, target, &variants, output),
        TypeDef::Compact(_) => Err(EmitError::Malformed),
    }
}

/// Emits primitive scalar / wide-integer encoding.
fn emit_primitive(primitive: Primitive, output: &mut String) -> Result<(), EmitError> {
    writeln!(output, "    let _ = depth;")?;
    match primitive {
        Primitive::Bool => {
            writeln!(output, "    sink.write_bool(unsafe {{ ptr.read_unaligned() }})")?;
        }
        Primitive::Char => {
            writeln!(output, "    sink.write_char(unsafe {{ ptr.read_unaligned() }})")?;
        }
        Primitive::U8 => {
            writeln!(output, "    sink.write_byte(unsafe {{ ptr.read_unaligned() }})")?;
        }
        Primitive::U16
        | Primitive::U32
        | Primitive::U64
        | Primitive::I8
        | Primitive::I16
        | Primitive::I32
        | Primitive::I64 => {
            writeln!(
                output,
                "    sink.write_bytes(&unsafe {{ ptr.read_unaligned() }}.to_le_bytes())"
            )?;
        }
        Primitive::U128 | Primitive::I128 | Primitive::U256 | Primitive::I256 => {
            writeln!(
                output,
                "    let bytes = unsafe {{ (&raw const (*ptr).bytes).read_unaligned() }};"
            )?;
            writeln!(output, "    sink.write_bytes(&bytes)")?;
        }
        Primitive::Str => {
            writeln!(output, "    unsafe {{ sink.write_str_slice(ptr.read_unaligned()) }}")?;
        }
    }
    Ok(())
}

/// Emits encoding for a non-byte `Sequence(elem)` slice struct.
fn emit_sequence(
    model: &Model<'_>,
    target: &Target<'_>,
    elem: TypeId,
    output: &mut String,
) -> Result<(), EmitError> {
    let carries = model.type_carries_data(elem).map_err(|_err| EmitError::Malformed)?;
    writeln!(output, "    let len = unsafe {{ (&raw const (*ptr).len).read_unaligned() }};")?;
    if !carries {
        writeln!(
            output,
            "    let count = u32::try_from(len).map_err(|_| EncodeError::LengthOverflow)?;"
        )?;
        writeln!(
            output,
            "    if count > 0 {{ let _ = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?; }}"
        )?;
        writeln!(output, "    sink.write_compact(u128::from(count))")?;
        return Ok(());
    }
    writeln!(output, "    let data = unsafe {{ (&raw const (*ptr).ptr).read_unaligned() }};")?;
    writeln!(output, "    let (count, base) = support::admit_slice_ptr(data, len, sink)?;")?;
    writeln!(output, "    sink.write_compact(u128::from(count))?;")?;
    writeln!(output, "    if count > 0 {{")?;
    writeln!(
        output,
        "        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;"
    )?;
    writeln!(output, "        for index in 0..len {{")?;
    writeln!(output, "            let item_ptr = unsafe {{ base.add(index) }};")?;
    if let Some(arr_field) = codecs::standalone_array_field(model, target, elem, Role::Input) {
        writeln!(
            output,
            "            unsafe {{ encode_type_{}(&raw const (*item_ptr).{arr_field}, child, sink) }}?;",
            elem.get()
        )?;
    } else {
        writeln!(
            output,
            "            unsafe {{ encode_type_{}(item_ptr, child, sink) }}?;",
            elem.get()
        )?;
    }
    writeln!(output, "        }}")?;
    writeln!(output, "    }}")?;
    writeln!(output, "    Ok(())")?;
    Ok(())
}

/// Emits encoding for a fixed array `[elem; len]`.
fn emit_array(
    model: &Model<'_>,
    target: &Target<'_>,
    len: u32,
    elem: TypeId,
    output: &mut String,
) -> Result<(), EmitError> {
    let elem_ty = model.type_by_id(elem).ok_or(EmitError::Malformed)?;
    writeln!(output, "    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;")?;
    if !elem_ty.has_path() && elem_ty.source.type_def == TypeDef::Primitive(Primitive::U8) {
        writeln!(output, "    let _ = child;")?;
        writeln!(
            output,
            "    let bytes = unsafe {{ core::slice::from_raw_parts(ptr.cast::<u8>(), {len}) }};"
        )?;
        writeln!(output, "    sink.write_bytes(bytes)")?;
        return Ok(());
    }
    if let Some(arr_field) = codecs::standalone_array_field(model, target, elem, Role::Input) {
        let wrapper_ty = standalone_elem_rust_type(model, target, elem, Role::Input)?;
        writeln!(output, "    let base = ptr.cast::<{wrapper_ty}>();")?;
        writeln!(output, "    for index in 0..{len}usize {{")?;
        writeln!(output, "        let item = unsafe {{ base.add(index) }};")?;
        writeln!(
            output,
            "        unsafe {{ encode_type_{}(&raw const (*item).{arr_field}, child, sink) }}?;",
            elem.get()
        )?;
        writeln!(output, "    }}")?;
        writeln!(output, "    Ok(())")?;
        return Ok(());
    }
    let elem_ty_expr = if codecs::is_pointer_field(model, target, elem) {
        format!("*const {}", codecs::codec_rust_type(model, target, elem, Role::Input)?)
    } else {
        codecs::codec_rust_type(model, target, elem, Role::Input)?
    };
    writeln!(output, "    let base = ptr.cast::<{elem_ty_expr}>();")?;
    writeln!(output, "    for index in 0..{len}usize {{")?;
    emit_child_call(model, target, elem, "unsafe { base.add(index) }", "child", output)?;
    writeln!(output, "    }}")?;
    writeln!(output, "    Ok(())")?;
    Ok(())
}

/// Returns the standalone struct Rust type name for a nested array element.
fn standalone_elem_rust_type(
    model: &Model<'_>,
    target: &Target<'_>,
    elem: TypeId,
    role: Role,
) -> Result<String, EmitError> {
    let (unwrapped, _) =
        builtins::unwrap_transparent(model, elem).map_err(|_err| EmitError::Malformed)?;
    let canonical = model.canonical_id(unwrapped);
    let exact = target
        .dynamic_types
        .iter()
        .find(|decl| decl.type_id == Some(canonical) && decl.is_input == (role == Role::Input));
    let found = match exact {
        Some(decl) => decl,
        None => target
            .dynamic_types
            .iter()
            .find(|decl| decl.type_id == Some(canonical))
            .ok_or(EmitError::Malformed)?,
    };
    Ok(format!("crate::types::{}", found.name))
}

/// Emits encoding for a tuple struct.
fn emit_tuple(
    model: &Model<'_>,
    target: &Target<'_>,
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
    writeln!(output, "    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;")?;
    if let Some(omitted) = model.omitted_items_depth(items).map_err(|_err| EmitError::Malformed)?
        && omitted > 0
    {
        writeln!(
            output,
            "    let _ = child.require({omitted}).map_err(|_| EncodeError::NestingTooDeep)?;"
        )?;
    }
    let count = carried.len();
    let mut position: usize = 0;
    for item_id in all_items {
        if !model.type_carries_data(item_id).map_err(|_err| EmitError::Malformed)? {
            continue;
        }
        let field = c_emit::rust_field_ident(&format!("{}", FieldName::new(None, count, position)));
        position = position.saturating_add(1);
        emit_child_call(
            model,
            target,
            item_id,
            &format!("&raw const (*ptr).{field}"),
            "child",
            output,
        )?;
    }
    writeln!(output, "    let _ = (ptr, child, sink);")?;
    writeln!(output, "    Ok(())")?;
    Ok(())
}

/// Emits encoding for a `BitSequence`.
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
        "    let bit_len = unsafe {{ (&raw const (*ptr).bit_length).read_unaligned() }};"
    )?;
    writeln!(
        output,
        "    let storage = unsafe {{ (&raw const (*ptr).storage).read_unaligned() }};"
    )?;
    writeln!(
        output,
        "    unsafe {{ support::encode_bit_sequence(bit_len, storage, {store}, {order}, sink) }}"
    )?;
    Ok(())
}

/// Emits encoding for a composite struct.
fn emit_composite(
    model: &Model<'_>,
    target: &Target<'_>,
    fields: &bittensor_metadata::registry::field::Fields<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let carried = codecs::carried_field_names(model, fields)?;
    writeln!(output, "    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;")?;
    if let Some(omitted) =
        model.omitted_fields_depth(fields).map_err(|_err| EmitError::Malformed)?
        && omitted > 0
    {
        writeln!(
            output,
            "    let _ = child.require({omitted}).map_err(|_| EncodeError::NestingTooDeep)?;"
        )?;
    }
    for (field_name, field_ty) in carried {
        emit_child_call(
            model,
            target,
            field_ty,
            &format!("&raw const (*ptr).{field_name}"),
            "child",
            output,
        )?;
    }
    writeln!(output, "    let _ = (ptr, child, sink);")?;
    writeln!(output, "    Ok(())")?;
    Ok(())
}

/// Emits encoding for a data-carrying variant enum (including `Result<T, E>`).
fn emit_variant(
    model: &Model<'_>,
    target: &Target<'_>,
    variants: &bittensor_metadata::registry::variant::Variants<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    writeln!(output, "    let kind = unsafe {{ (&raw const (*ptr).kind).read_unaligned() }};")?;
    writeln!(output, "    match kind {{")?;
    for variant in variants {
        let variant = variant.map_err(|_err| EmitError::Malformed)?;
        emit_variant_arm(model, target, &variant, output)?;
    }
    writeln!(output, "        _ => Err(EncodeError::InvalidValue),")?;
    writeln!(output, "    }}")?;
    Ok(())
}

/// Emits one `match kind` arm for `variant`.
fn emit_variant_arm(
    model: &Model<'_>,
    target: &Target<'_>,
    variant: &Variant<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let carried = codecs::carried_field_names(model, &variant.fields)?;
    let omitted =
        model.omitted_fields_depth(&variant.fields).map_err(|_err| EmitError::Malformed)?;
    writeln!(output, "        {} => {{", variant.index)?;
    writeln!(output, "            sink.write_byte({})?;", variant.index)?;
    if carried.is_empty() {
        match omitted {
            Some(edges) => {
                let required = edges.saturating_add(1);
                writeln!(
                    output,
                    "            let _ = depth.require({required}).map_err(|_| EncodeError::NestingTooDeep)?;"
                )?;
            }
            None => {
                writeln!(output, "            let _ = depth;")?;
            }
        }
        writeln!(output, "            Ok(())")?;
        writeln!(output, "        }}")?;
        return Ok(());
    }
    let arm_c = names::c_field_identifier(variant.name).map_err(|_err| EmitError::Malformed)?;
    let arm = c_emit::rust_field_ident(&arm_c);
    writeln!(
        output,
        "            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;"
    )?;
    if let Some(edges) = omitted
        && edges > 0
    {
        writeln!(
            output,
            "            let _ = child.require({edges}).map_err(|_| EncodeError::NestingTooDeep)?;"
        )?;
    }
    if carried.len() == 1
        && let Some((_, sole_ty)) = carried.first()
    {
        emit_child_call(
            model,
            target,
            *sole_ty,
            &format!("&raw const (*ptr).value.{arm}"),
            "child",
            output,
        )?;
    } else {
        for (field_name, field_ty) in carried {
            emit_child_call(
                model,
                target,
                field_ty,
                &format!("&raw const (*ptr).value.{arm}.{field_name}"),
                "child",
                output,
            )?;
        }
    }
    writeln!(output, "            Ok(())")?;
    writeln!(output, "        }}")?;
    Ok(())
}

/// Emits a call to `encode_type_<child_ty>`, dereferencing and admitting pointer fields when
/// `child_ty` is a cycle-breaking pointer target.
fn emit_child_call(
    model: &Model<'_>,
    target: &Target<'_>,
    child_ty: TypeId,
    field_ptr_expr: &str,
    depth_var: &str,
    output: &mut String,
) -> Result<(), EmitError> {
    if codecs::is_pointer_field(model, target, child_ty) {
        writeln!(
            output,
            "            let sub = unsafe {{ ({field_ptr_expr}).read_unaligned() }};"
        )?;
        writeln!(output, "            let sub_nn = support::admit_child_ptr(sub, sink)?;")?;
        writeln!(
            output,
            "            unsafe {{ encode_type_{}(sub_nn.as_ptr().cast_const(), {depth_var}, sink) }}?;",
            child_ty.get()
        )?;
    } else {
        writeln!(
            output,
            "            unsafe {{ encode_type_{}({field_ptr_expr}, {depth_var}, sink) }}?;",
            child_ty.get()
        )?;
    }
    Ok(())
}
