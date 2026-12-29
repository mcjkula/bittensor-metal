//! Generates `interface/src/codec/decode.rs`: static-dispatch zero-copy SCALE decoders for every
//! output-reachable `TypeId` and one-layer recursive `.decode()` helpers.

extern crate alloc;

use alloc::collections::BTreeSet;
use core::fmt::Write as _;

use bittensor_metadata::query;
use bittensor_metadata::registry::bits::{BitOrder, BitStore};
use bittensor_metadata::registry::field::Fields;
use bittensor_metadata::registry::variant::{Variant, Variants};
use bittensor_metadata::registry::{Primitive, TypeDef, TypeId};

use crate::model::{Model, Type};
use crate::names::{self, Case};
use crate::rust_emit::plan::{self, CallSpec, FieldPosition, LifetimeRef, PalletCallModule, Plan};
use crate::rust_emit::schema::{self, Builtin, CompactStep, CompactTarget, Role};
use crate::rust_emit::{self, EmitError, types_emit};

/// Whether a `Result` arm carries non-unit wire data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PayloadKind {
    /// Carries wire data decoded via `decode_type_<id>`.
    CarriesData,
    /// Zero-sized unit payload (`()`).
    Unit,
}

/// Renders `interface/src/codec/decode.rs` for every `TypeId` in `ids`.
pub(crate) fn render(
    model: &Model<'_>,
    plan: &Plan,
    ids: &BTreeSet<TypeId>,
) -> Result<String, EmitError> {
    let mut output = String::new();
    writeln!(output, "//! Static-dispatch zero-copy SCALE decoders for output-reachable types.\n")?;
    writeln!(output, "use bittensor_metadata::depth::Depth;")?;
    writeln!(output, "use crate::error::DecodeError;\n")?;
    for &id in ids {
        emit_one(model, plan, id, &mut output)?;
        let ty = model.type_by_id(id).ok_or(EmitError::Malformed)?;
        if model.canonical_id(id) == id && plan.is_view_wrapper(model, id) {
            emit_recursive_decoder(model, plan, id, ty, &mut output)?;
        }
    }
    Ok(output)
}

/// Emits `pub(crate) fn decode_type_<id><'a>(input: &'a [u8], depth: Depth) -> Result<(T, &'a [u8]), DecodeError>`.
fn emit_one(
    model: &Model<'_>,
    plan: &Plan,
    id: TypeId,
    output: &mut String,
) -> Result<(), EmitError> {
    let ty = model.type_by_id(id).ok_or(EmitError::Malformed)?;
    let rust_ty =
        plan.type_expr(model, id, Role::View, LifetimeRef::Named, FieldPosition::TopLevel)?;
    writeln!(
        output,
        "pub(crate) fn decode_type_{}<'a>(input: &'a [u8], depth: Depth) -> Result<({rust_ty}, &'a [u8]), DecodeError> {{",
        id.get()
    )?;
    emit_body(model, plan, id, ty, output)?;
    writeln!(output, "}}\n")?;
    Ok(())
}

/// Emits the body of `decode_type_<id>`.
fn emit_body(
    model: &Model<'_>,
    plan: &Plan,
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
        writeln!(output, "    Ok(((), input))")?;
        return Ok(());
    }
    if let TypeDef::Compact(inner) = ty.source.type_def {
        return emit_compact(model, plan, inner, output);
    }
    if let Some(inner) = schema::transparent_container_inner(model, id) {
        writeln!(
            output,
            "    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;"
        )?;
        writeln!(output, "    decode_type_{}(input, child)", inner.get())?;
        return Ok(());
    }
    if schema::is_raw_byte_sequence(model, id)? {
        writeln!(output, "    crate::codec::decode_bytes(input, depth)")?;
        return Ok(());
    }
    if schema::is_string_type(model, id)? {
        writeln!(output, "    let _ = depth;")?;
        writeln!(output, "    crate::codec::decode_str(input)")?;
        return Ok(());
    }
    let canonical = model.canonical_id(id);
    if canonical != id {
        writeln!(output, "    decode_type_{}(input, depth)", canonical.get())?;
        return Ok(());
    }
    if let Some(builtin) = schema::match_builtin(model, canonical) {
        return emit_builtin(builtin, output);
    }
    if let Some(opt) = schema::match_option(model, canonical) {
        return emit_option(model, opt, output);
    }
    if let Some(result_parts) = schema::match_result(model, canonical) {
        return emit_result(model, result_parts, output);
    }
    if plan.is_view_wrapper(model, canonical) {
        let view_path = plan.nominal_path(model, canonical, Role::View)?;
        writeln!(
            output,
            "    let rest = crate::codec::skip::skip_type_{}(input, depth)?;",
            canonical.get()
        )?;
        writeln!(output, "    let consumed = input.len().saturating_sub(rest.len());")?;
        writeln!(output, "    let slice = input.get(..consumed).ok_or(DecodeError::Malformed)?;")?;
        writeln!(output, "    Ok(({view_path}::new(slice, depth), rest))")?;
        return Ok(());
    }
    if let Some(pallet) = plan.pallet_for_call_enum(model, canonical)
        && plan.view_name(model, canonical).is_none()
    {
        return emit_reused_pallet_call(pallet, output);
    }
    if schema::is_fieldless_variant(model, canonical)? {
        return emit_fieldless_variant(model, plan, canonical, ty, output);
    }
    emit_compound(model, plan, canonical, ty, None, output)
}

/// Emits one-layer `decode_recursive_<id>` called by `<Name>View::decode(&self)`.
fn emit_recursive_decoder(
    model: &Model<'_>,
    plan: &Plan,
    id: TypeId,
    ty: &Type<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    match ty.source.type_def {
        TypeDef::Sequence(elem) => {
            let item =
                plan.type_expr(model, elem, Role::View, LifetimeRef::Named, FieldPosition::Field)?;
            writeln!(
                output,
                "pub(crate) fn decode_recursive_{}<'a>(input: &'a [u8], depth: Depth) -> Result<crate::cursor::Cursor<'a, {item}>, DecodeError> {{",
                id.get()
            )?;
            emit_sequence_body(model, elem, output)?;
            writeln!(output, "}}\n")?;
            return Ok(());
        }
        TypeDef::Composite(_) | TypeDef::Variant(_) => {}
        TypeDef::Array { len: _, ty: _ }
        | TypeDef::Tuple(_)
        | TypeDef::Primitive(_)
        | TypeDef::Compact(_)
        | TypeDef::BitSequence(_) => return Ok(()),
    }
    let decoded_name = plan.decoded_name(model, id).ok_or(EmitError::Malformed)?;
    let decoded_lt = types_emit::recursive_decoded_needs_lt(model, plan, ty)?;
    let ret_ty = if decoded_lt {
        format!("crate::types::{decoded_name}<'a>")
    } else {
        format!("crate::types::{decoded_name}")
    };
    let target_path = format!("crate::types::{decoded_name}");
    writeln!(
        output,
        "pub(crate) fn decode_recursive_{}<'a>(input: &'a [u8], depth: Depth) -> Result<{ret_ty}, DecodeError> {{",
        id.get()
    )?;
    writeln!(
        output,
        "    let (value, rest) = (|| -> Result<({ret_ty}, &'a [u8]), DecodeError> {{"
    )?;
    emit_compound(model, plan, id, ty, Some(&target_path), output)?;
    writeln!(output, "    }})()?;")?;
    writeln!(output, "    if !rest.is_empty() {{")?;
    writeln!(output, "        return Err(DecodeError::TrailingBytes);")?;
    writeln!(output, "    }}")?;
    writeln!(output, "    Ok(value)")?;
    writeln!(output, "}}\n")?;
    Ok(())
}

/// Emits `Compact<inner>` decoding.
fn emit_compact(
    model: &Model<'_>,
    plan: &Plan,
    inner: TypeId,
    output: &mut String,
) -> Result<(), EmitError> {
    let CompactTarget { edges, steps, primitive } =
        schema::trace_compact_leaf(model, inner, |ty_id| {
            plan.nominal_path(model, ty_id, Role::View)
        })?;
    writeln!(
        output,
        "    let _ = depth.require({edges}).map_err(|_| DecodeError::NestingTooDeep)?;"
    )?;
    let Some(primitive) = primitive else {
        writeln!(output, "    Ok(((), input))")?;
        return Ok(());
    };
    let int_ty = match primitive {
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
        "    let (raw, rest): ({int_ty}, &'a [u8]) = bittensor_scale::compact::decode(input).map_err(|_| DecodeError::Malformed)?;"
    )?;
    let mut expr = String::from("raw");
    for step in steps.iter().rev() {
        expr = match step {
            CompactStep::TupleStruct { type_path } => format!("{type_path}({expr})"),
            CompactStep::NamedStruct { type_path, field } => {
                format!("{type_path} {{ {field}: {expr} }}")
            }
            CompactStep::UnitTuple => format!("({expr},)"),
            CompactStep::NetUid => format!("crate::types::NetUid::new({expr})"),
            CompactStep::NetUidStorageIndex => {
                format!("crate::types::NetUidStorageIndex::new({expr})")
            }
        };
    }
    writeln!(output, "    Ok(({expr}, rest))")?;
    Ok(())
}

/// Emits builtin decoding.
fn emit_builtin(builtin: Builtin, output: &mut String) -> Result<(), EmitError> {
    match builtin {
        Builtin::AccountId32 => {
            writeln!(
                output,
                "    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;"
            )?;
            writeln!(output, "    let (bytes, rest) = crate::codec::take_chunk::<32>(input)?;")?;
            writeln!(output, "    Ok((crate::types::AccountId32(bytes), rest))")?;
        }
        Builtin::H160 => {
            writeln!(
                output,
                "    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;"
            )?;
            writeln!(output, "    let (bytes, rest) = crate::codec::take_chunk::<20>(input)?;")?;
            writeln!(output, "    Ok((crate::types::H160(bytes), rest))")?;
        }
        Builtin::H256 => {
            writeln!(
                output,
                "    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;"
            )?;
            writeln!(output, "    let (bytes, rest) = crate::codec::take_chunk::<32>(input)?;")?;
            writeln!(output, "    Ok((crate::types::H256(bytes), rest))")?;
        }
        Builtin::U256 => {
            writeln!(
                output,
                "    let _ = depth.require(2).map_err(|_| DecodeError::NestingTooDeep)?;"
            )?;
            writeln!(output, "    let (bytes, rest) = crate::codec::take_chunk::<32>(input)?;")?;
            writeln!(output, "    Ok((crate::types::U256(bytes), rest))")?;
        }
        Builtin::NetUid => {
            writeln!(
                output,
                "    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;"
            )?;
            writeln!(output, "    let (bytes, rest) = crate::codec::take_chunk::<2>(input)?;")?;
            writeln!(
                output,
                "    Ok((crate::types::NetUid::new(u16::from_le_bytes(bytes)), rest))"
            )?;
        }
        Builtin::NetUidStorageIndex => {
            writeln!(
                output,
                "    let _ = depth.require(1).map_err(|_| DecodeError::NestingTooDeep)?;"
            )?;
            writeln!(output, "    let (bytes, rest) = crate::codec::take_chunk::<2>(input)?;")?;
            writeln!(
                output,
                "    Ok((crate::types::NetUidStorageIndex::new(u16::from_le_bytes(bytes)), rest))"
            )?;
        }
        Builtin::Era => {
            writeln!(output, "    crate::codec::decode_era(input, depth)")?;
        }
    }
    Ok(())
}

/// Emits `Option<T>` decoding.
fn emit_option(
    model: &Model<'_>,
    opt: schema::OptionParts,
    output: &mut String,
) -> Result<(), EmitError> {
    let carries = model.type_carries_data(opt.some_ty).map_err(|_err| EmitError::Malformed)?;
    writeln!(output, "    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;")?;
    writeln!(output, "    match tag {{")?;
    writeln!(output, "        {} => {{ let _ = depth; Ok((None, rest)) }}", opt.none_index)?;
    if carries {
        writeln!(output, "        {} => {{", opt.some_index)?;
        writeln!(
            output,
            "            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;"
        )?;
        writeln!(
            output,
            "            let (inner, tail) = decode_type_{}(rest, child)?;",
            opt.some_ty.get()
        )?;
        writeln!(output, "            Ok((Some(inner), tail))")?;
        writeln!(output, "        }}")?;
    } else {
        let required =
            model.zero_depth(opt.some_ty).map_err(|_err| EmitError::Malformed)?.saturating_add(1);
        writeln!(
            output,
            "        {} => {{ let _ = depth.require({required}).map_err(|_| DecodeError::NestingTooDeep)?; Ok((Some(()), rest)) }}",
            opt.some_index
        )?;
    }
    writeln!(output, "        _ => Err(DecodeError::Malformed),")?;
    writeln!(output, "    }}")?;
    Ok(())
}

/// Emits `Result<T, E>` decoding.
fn emit_result(
    model: &Model<'_>,
    result_parts: schema::ResultParts,
    output: &mut String,
) -> Result<(), EmitError> {
    let ok_kind = payload_kind(model, result_parts.ok_ty)?;
    let err_kind = payload_kind(model, result_parts.err_ty)?;
    writeln!(output, "    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;")?;
    writeln!(output, "    match tag {{")?;
    emit_result_decode_arm(
        model,
        "Ok",
        result_parts.ok_index,
        result_parts.ok_ty,
        ok_kind,
        output,
    )?;
    emit_result_decode_arm(
        model,
        "Err",
        result_parts.err_index,
        result_parts.err_ty,
        err_kind,
        output,
    )?;
    writeln!(output, "        _ => Err(DecodeError::Malformed),")?;
    writeln!(output, "    }}")?;
    Ok(())
}

/// Maps `model.type_carries_data(ty)` to [`PayloadKind`].
fn payload_kind(model: &Model<'_>, ty: TypeId) -> Result<PayloadKind, EmitError> {
    if model.type_carries_data(ty).map_err(|_err| EmitError::Malformed)? {
        Ok(PayloadKind::CarriesData)
    } else {
        Ok(PayloadKind::Unit)
    }
}

/// Emits one `Ok`/`Err` arm for `Result<T, E>` decoding.
fn emit_result_decode_arm(
    model: &Model<'_>,
    arm: &str,
    tag: u8,
    ty: TypeId,
    payload: PayloadKind,
    output: &mut String,
) -> Result<(), EmitError> {
    match payload {
        PayloadKind::CarriesData => {
            writeln!(output, "        {tag} => {{")?;
            writeln!(
                output,
                "            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;"
            )?;
            writeln!(
                output,
                "            let (inner, tail) = decode_type_{}(rest, child)?;",
                ty.get()
            )?;
            writeln!(output, "            Ok(({arm}(inner), tail))")?;
            writeln!(output, "        }}")?;
        }
        PayloadKind::Unit => {
            let required =
                model.zero_depth(ty).map_err(|_err| EmitError::Malformed)?.saturating_add(1);
            writeln!(
                output,
                "        {tag} => {{ let _ = depth.require({required}).map_err(|_| DecodeError::NestingTooDeep)?; Ok(({arm}(()), rest)) }}"
            )?;
        }
    }
    Ok(())
}

/// Emits decoding for a fieldless `#[repr(u8)]` enum.
fn emit_fieldless_variant(
    model: &Model<'_>,
    plan: &Plan,
    canonical: TypeId,
    ty: &Type<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let TypeDef::Variant(variants) = ty.source.type_def else { return Err(EmitError::Malformed) };
    let enum_path = plan.nominal_path(model, canonical, Role::View)?;
    let mut arms = Vec::new();
    let mut any_omitted = false;
    let mut used = BTreeSet::new();
    for variant in &variants {
        let variant = variant.map_err(|_err| EmitError::Malformed)?;
        let raw =
            names::identifier(variant.name, Case::Pascal).map_err(|_err| EmitError::Malformed)?;
        let var_name = plan::unique_pascal_ident(&rust_emit::rust_pascal_ident(&raw), &mut used);
        let omitted =
            model.omitted_fields_depth(&variant.fields).map_err(|_err| EmitError::Malformed)?;
        if omitted.is_some() {
            any_omitted = true;
        }
        arms.push((var_name, variant.index, omitted));
    }
    if !any_omitted {
        writeln!(output, "    let _ = depth;")?;
    }
    writeln!(output, "    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;")?;
    writeln!(output, "    match tag {{")?;
    for (var_name, tag, omitted) in arms {
        match omitted {
            Some(edges) => {
                let required = edges.saturating_add(1);
                writeln!(
                    output,
                    "        {tag} => {{ let _ = depth.require({required}).map_err(|_| DecodeError::NestingTooDeep)?; Ok(({enum_path}::{var_name}, rest)) }}"
                )?;
            }
            None if any_omitted => {
                writeln!(
                    output,
                    "        {tag} => {{ let _ = depth; Ok(({enum_path}::{var_name}, rest)) }}"
                )?;
            }
            None => {
                writeln!(output, "        {tag} => Ok(({enum_path}::{var_name}, rest)),")?;
            }
        }
    }
    writeln!(output, "        _ => Err(DecodeError::Malformed),")?;
    writeln!(output, "    }}")?;
    Ok(())
}

/// Emits decoding directly into a non-distinct `calls::<pallet>::Call` enum.
fn emit_reused_pallet_call(
    pallet: &PalletCallModule,
    output: &mut String,
) -> Result<(), EmitError> {
    if pallet.calls.is_empty() {
        writeln!(output, "    let _ = (input, depth);")?;
        writeln!(output, "    Err(DecodeError::Malformed)")?;
        return Ok(());
    }
    let mod_path = format!("crate::calls::{}", pallet.module_name);
    writeln!(output, "    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;")?;
    writeln!(output, "    match tag {{")?;
    for call in &pallet.calls {
        emit_reused_pallet_call_arm(&mod_path, &pallet.enum_name, call, output)?;
    }
    writeln!(output, "        _ => Err(DecodeError::Malformed),")?;
    writeln!(output, "    }}")?;
    Ok(())
}

/// Emits one call-index match arm inside [`emit_reused_pallet_call`].
fn emit_reused_pallet_call_arm(
    mod_path: &str,
    enum_name: &str,
    call: &CallSpec,
    output: &mut String,
) -> Result<(), EmitError> {
    let name = &call.struct_name;
    writeln!(output, "        {} => {{", call.call_index)?;
    if call.fields.is_empty() {
        writeln!(output, "            let _ = depth;")?;
        writeln!(
            output,
            "            Ok(({mod_path}::{enum_name}::{name}({mod_path}::{name}), rest))"
        )?;
        writeln!(output, "        }}")?;
        return Ok(());
    }
    writeln!(
        output,
        "            let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;"
    )?;
    writeln!(output, "            let cur = rest;")?;
    for (position, field) in call.fields.iter().enumerate() {
        writeln!(
            output,
            "            let (f{position}, cur) = decode_type_{}(cur, child)?;",
            field.ty.get()
        )?;
    }
    write!(output, "            Ok(({mod_path}::{enum_name}::{name}({mod_path}::{name} {{ ")?;
    for (position, field) in call.fields.iter().enumerate() {
        if position != 0 {
            write!(output, ", ")?;
        }
        write!(output, "{}: f{position}", field.name)?;
    }
    writeln!(output, " }}), cur))")?;
    writeln!(output, "        }}")?;
    Ok(())
}

/// Emits compound decoding for primitives, sequences, arrays, tuples, bit sequences, composites,
/// and data-carrying variants.
fn emit_compound(
    model: &Model<'_>,
    plan: &Plan,
    canonical: TypeId,
    ty: &Type<'_>,
    override_path: Option<&str>,
    output: &mut String,
) -> Result<(), EmitError> {
    match ty.source.type_def {
        TypeDef::Primitive(primitive) => emit_primitive(primitive, output),
        TypeDef::Sequence(elem) => emit_sequence_cursor(model, elem, output),
        TypeDef::Array { len, ty: elem } => emit_array(model, len, elem, output),
        TypeDef::Tuple(items) => {
            let target = if items.len() > schema::MAX_NATIVE_TUPLE_LEN {
                Some(resolve_target_path(model, plan, canonical, override_path)?)
            } else {
                None
            };
            emit_tuple(&items, target.as_deref(), output)
        }
        TypeDef::BitSequence(bits) => emit_bit_sequence(model, bits, output),
        TypeDef::Composite(fields) => {
            let target = resolve_target_path(model, plan, canonical, override_path)?;
            emit_composite(model, &fields, &target, output)
        }
        TypeDef::Variant(variants) => {
            let target = resolve_target_path(model, plan, canonical, override_path)?;
            emit_variant(model, &variants, &target, output)
        }
        TypeDef::Compact(_) => Err(EmitError::Malformed),
    }
}

/// Resolves the nominal Rust type path for decoding `canonical`, using `override_path` for
/// one-layer recursive decoded types.
fn resolve_target_path(
    model: &Model<'_>,
    plan: &Plan,
    canonical: TypeId,
    override_path: Option<&str>,
) -> Result<String, EmitError> {
    match override_path {
        Some(path) => Ok(String::from(path)),
        None => plan.nominal_path(model, canonical, Role::View),
    }
}

/// Emits primitive decoding.
fn emit_primitive(primitive: Primitive, output: &mut String) -> Result<(), EmitError> {
    writeln!(output, "    let _ = depth;")?;
    match primitive {
        Primitive::Bool => writeln!(output, "    crate::codec::decode_bool(input)")?,
        Primitive::Char => writeln!(output, "    crate::codec::decode_char(input)")?,
        Primitive::Str => writeln!(output, "    crate::codec::decode_str(input)")?,
        Primitive::U8 => {
            writeln!(output, "    let ([byte], rest) = crate::codec::take_chunk::<1>(input)?;")?;
            writeln!(output, "    Ok((byte, rest))")?;
        }
        Primitive::I8 => {
            writeln!(output, "    let ([byte], rest) = crate::codec::take_chunk::<1>(input)?;")?;
            writeln!(output, "    Ok((i8::from_le_bytes([byte]), rest))")?;
        }
        Primitive::U16 | Primitive::I16 => emit_le_int(primitive, 2, output)?,
        Primitive::U32 | Primitive::I32 => emit_le_int(primitive, 4, output)?,
        Primitive::U64 | Primitive::I64 => emit_le_int(primitive, 8, output)?,
        Primitive::U128 | Primitive::I128 => emit_le_int(primitive, 16, output)?,
        Primitive::U256 | Primitive::I256 => {
            writeln!(output, "    crate::codec::take_chunk::<32>(input)")?;
        }
    }
    Ok(())
}

/// Emits little-endian integer decoding of `width` bytes.
fn emit_le_int(primitive: Primitive, width: usize, output: &mut String) -> Result<(), EmitError> {
    let ty_name = schema::primitive_rust_type(primitive, "'a");
    writeln!(output, "    let (bytes, rest) = crate::codec::take_chunk::<{width}>(input)?;")?;
    writeln!(output, "    Ok(({ty_name}::from_le_bytes(bytes), rest))")?;
    Ok(())
}

/// Emits `Cursor<'a, Elem>` decoding for a non-byte `Sequence(elem)` returning `(Cursor, rest)`.
fn emit_sequence_cursor(
    model: &Model<'_>,
    elem: TypeId,
    output: &mut String,
) -> Result<(), EmitError> {
    let carries = model.type_carries_data(elem).map_err(|_err| EmitError::Malformed)?;
    writeln!(
        output,
        "    let (count, rest) = bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;"
    )?;
    writeln!(output, "    if count == 0 {{")?;
    writeln!(
        output,
        "        return Ok((crate::cursor::Cursor::new(&[], 0, depth, decode_type_{}), rest));",
        elem.get()
    )?;
    writeln!(output, "    }}")?;
    writeln!(output, "    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;")?;
    if !carries {
        writeln!(
            output,
            "    Ok((crate::cursor::Cursor::new(&[], count, child, decode_type_{}), rest))",
            elem.get()
        )?;
        return Ok(());
    }
    writeln!(output, "    let mut tail = rest;")?;
    writeln!(output, "    for _ in 0..count {{")?;
    writeln!(output, "        tail = crate::codec::skip::skip_type_{}(tail, child)?;", elem.get())?;
    writeln!(output, "    }}")?;
    writeln!(output, "    let span = rest.len().saturating_sub(tail.len());")?;
    writeln!(output, "    let slice = rest.get(..span).ok_or(DecodeError::Malformed)?;")?;
    writeln!(
        output,
        "    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_{}), tail))",
        elem.get()
    )?;
    Ok(())
}

/// Emits one-layer `Cursor<'a, Elem>` decoding for a directly recursive `Sequence(elem)`.
fn emit_sequence_body(
    model: &Model<'_>,
    elem: TypeId,
    output: &mut String,
) -> Result<(), EmitError> {
    let carries = model.type_carries_data(elem).map_err(|_err| EmitError::Malformed)?;
    writeln!(
        output,
        "    let (count, rest) = bittensor_scale::sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;"
    )?;
    writeln!(output, "    if count == 0 {{")?;
    writeln!(output, "        if !rest.is_empty() {{ return Err(DecodeError::TrailingBytes); }}")?;
    writeln!(
        output,
        "        return Ok(crate::cursor::Cursor::new(&[], 0, depth, decode_type_{}));",
        elem.get()
    )?;
    writeln!(output, "    }}")?;
    writeln!(output, "    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;")?;
    if !carries {
        writeln!(output, "    if !rest.is_empty() {{ return Err(DecodeError::TrailingBytes); }}")?;
        writeln!(
            output,
            "    return Ok(crate::cursor::Cursor::new(&[], count, child, decode_type_{}));",
            elem.get()
        )?;
        return Ok(());
    }
    writeln!(output, "    let mut tail = rest;")?;
    writeln!(output, "    for _ in 0..count {{")?;
    writeln!(output, "        tail = crate::codec::skip::skip_type_{}(tail, child)?;", elem.get())?;
    writeln!(output, "    }}")?;
    writeln!(output, "    if !tail.is_empty() {{ return Err(DecodeError::TrailingBytes); }}")?;
    writeln!(
        output,
        "    Ok(crate::cursor::Cursor::new(rest, count, child, decode_type_{}))",
        elem.get()
    )?;
    Ok(())
}

/// Emits fixed-size array decoding (byte chunk, unrolled `[T; N]` for N <= 32, or `Cursor`).
fn emit_array(
    model: &Model<'_>,
    len: u32,
    elem: TypeId,
    output: &mut String,
) -> Result<(), EmitError> {
    writeln!(output, "    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;")?;
    if schema::is_byte_array(model, elem)? {
        writeln!(output, "    let _ = child;")?;
        writeln!(output, "    crate::codec::take_chunk::<{len}>(input)")?;
        return Ok(());
    }
    if schema::is_array_cursor(model, len, elem)? {
        writeln!(output, "    let count: usize = {len};")?;
        writeln!(output, "    let mut tail = input;")?;
        writeln!(output, "    for _ in 0..count {{")?;
        writeln!(
            output,
            "        tail = crate::codec::skip::skip_type_{}(tail, child)?;",
            elem.get()
        )?;
        writeln!(output, "    }}")?;
        writeln!(output, "    let span = input.len().saturating_sub(tail.len());")?;
        writeln!(output, "    let slice = input.get(..span).ok_or(DecodeError::Malformed)?;")?;
        writeln!(
            output,
            "    Ok((crate::cursor::Cursor::new(slice, count, child, decode_type_{}), tail))",
            elem.get()
        )?;
        return Ok(());
    }
    writeln!(output, "    let cur = input;")?;
    for index in 0..len {
        writeln!(output, "    let (e{index}, cur) = decode_type_{}(cur, child)?;", elem.get())?;
    }
    write!(output, "    Ok(([")?;
    for index in 0..len {
        if index != 0 {
            write!(output, ", ")?;
        }
        write!(output, "e{index}")?;
    }
    writeln!(output, "], cur))")?;
    Ok(())
}

/// Emits tuple decoding (native tuple for <= 12 items, tuple struct for > 12 items).
fn emit_tuple(
    items: &bittensor_metadata::registry::TypeIds<'_>,
    target_path: Option<&str>,
    output: &mut String,
) -> Result<(), EmitError> {
    writeln!(output, "    let child = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;")?;
    writeln!(output, "    let cur = input;")?;
    let mut count: usize = 0;
    for (position, item) in items.iter().enumerate() {
        let item = item.map_err(|_err| EmitError::Malformed)?;
        writeln!(output, "    let (e{position}, cur) = decode_type_{}(cur, child)?;", item.get())?;
        count = count.saturating_add(1);
    }
    if let Some(path) = target_path {
        write!(output, "    Ok(({path}(")?;
    } else {
        write!(output, "    Ok(((")?;
    }
    for position in 0..count {
        if position != 0 {
            write!(output, ", ")?;
        }
        write!(output, "e{position}")?;
    }
    if count == 1 {
        write!(output, ",")?;
    }
    writeln!(output, "), cur))")?;
    Ok(())
}

/// Emits `BitSequence` decoding.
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
    writeln!(output, "    crate::codec::decode_bit_sequence(input, {store}, {order})")?;
    Ok(())
}

/// Emits composite struct decoding.
fn emit_composite(
    model: &Model<'_>,
    fields: &Fields<'_>,
    target_path: &str,
    output: &mut String,
) -> Result<(), EmitError> {
    let carried = types_emit::collect_carried_fields(model, fields)?;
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
    writeln!(output, "    let cur = input;")?;
    for (position, (_, field_ty)) in carried.items.iter().enumerate() {
        writeln!(
            output,
            "    let (f{position}, cur) = decode_type_{}(cur, child)?;",
            field_ty.get()
        )?;
    }
    if !carried.named {
        write!(output, "    Ok(({target_path}(")?;
        for position in 0..carried.items.len() {
            if position != 0 {
                write!(output, ", ")?;
            }
            write!(output, "f{position}")?;
        }
        writeln!(output, "), cur))")?;
        return Ok(());
    }
    let mut used = BTreeSet::new();
    write!(output, "    Ok(({target_path} {{ ")?;
    for (position, (field_name, _)) in carried.items.iter().enumerate() {
        if position != 0 {
            write!(output, ", ")?;
        }
        let ident = types_emit::field_ident(*field_name, carried.items.len(), position, &mut used)?;
        write!(output, "{ident}: f{position}")?;
    }
    writeln!(output, " }}, cur))")?;
    Ok(())
}

/// Emits data-carrying (or uninhabited) enum decoding.
fn emit_variant(
    model: &Model<'_>,
    variants: &Variants<'_>,
    target_path: &str,
    output: &mut String,
) -> Result<(), EmitError> {
    if variants.is_empty() {
        writeln!(output, "    let _ = (input, depth);")?;
        writeln!(output, "    Err(DecodeError::Malformed)")?;
        return Ok(());
    }
    writeln!(output, "    let ([tag], rest) = crate::codec::take_chunk::<1>(input)?;")?;
    writeln!(output, "    match tag {{")?;
    let mut used_variants = BTreeSet::new();
    for variant in variants {
        let variant = variant.map_err(|_err| EmitError::Malformed)?;
        emit_variant_decode_arm(model, &variant, target_path, &mut used_variants, output)?;
    }
    writeln!(output, "        _ => Err(DecodeError::Malformed),")?;
    writeln!(output, "    }}")?;
    Ok(())
}

/// Emits one discriminant match arm inside [`emit_variant`].
fn emit_variant_decode_arm(
    model: &Model<'_>,
    variant: &Variant<'_>,
    target_path: &str,
    used_variants: &mut BTreeSet<String>,
    output: &mut String,
) -> Result<(), EmitError> {
    let raw = names::identifier(variant.name, Case::Pascal).map_err(|_err| EmitError::Malformed)?;
    let var_name = plan::unique_pascal_ident(&rust_emit::rust_pascal_ident(&raw), used_variants);
    let carried = types_emit::collect_carried_fields(model, &variant.fields)?;
    let omitted =
        model.omitted_fields_depth(&variant.fields).map_err(|_err| EmitError::Malformed)?;
    writeln!(output, "        {} => {{", variant.index)?;
    if carried.items.is_empty() {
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
        writeln!(output, "            Ok(({target_path}::{var_name}, rest))")?;
        writeln!(output, "        }}")?;
        return Ok(());
    }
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
    writeln!(output, "            let cur = rest;")?;
    for (position, (_, field_ty)) in carried.items.iter().enumerate() {
        writeln!(
            output,
            "            let (f{position}, cur) = decode_type_{}(cur, child)?;",
            field_ty.get()
        )?;
    }
    emit_variant_construct(target_path, &var_name, &carried, output)?;
    writeln!(output, "        }}")?;
    Ok(())
}

/// Emits the closing `Ok((Enum::Variant(...), cur))` expression for a decoded variant arm.
fn emit_variant_construct(
    target_path: &str,
    var_name: &str,
    carried: &types_emit::CarriedFields<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    if !carried.named {
        write!(output, "            Ok(({target_path}::{var_name}(")?;
        for position in 0..carried.items.len() {
            if position != 0 {
                write!(output, ", ")?;
            }
            write!(output, "f{position}")?;
        }
        writeln!(output, "), cur))")?;
        return Ok(());
    }
    let mut used_fields = BTreeSet::new();
    write!(output, "            Ok(({target_path}::{var_name} {{ ")?;
    for (position, (field_name, _)) in carried.items.iter().enumerate() {
        if position != 0 {
            write!(output, ", ")?;
        }
        let ident =
            types_emit::field_ident(*field_name, carried.items.len(), position, &mut used_fields)?;
        write!(output, "{ident}: f{position}")?;
    }
    writeln!(output, " }}, cur))")?;
    Ok(())
}
