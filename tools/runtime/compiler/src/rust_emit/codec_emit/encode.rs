//! Generates `interface/src/codec/encode.rs`: static-dispatch SCALE encoders for every
//! input-reachable `TypeId`.

extern crate alloc;

use alloc::collections::BTreeSet;
use core::fmt::Write as _;

use bittensor_metadata::query;
use bittensor_metadata::registry::bits::{BitOrder, BitStore};
use bittensor_metadata::registry::field::Fields;
use bittensor_metadata::registry::variant::Variants;
use bittensor_metadata::registry::{Primitive, TypeDef, TypeId};

use crate::model::{Model, Type};
use crate::names::{self, Case};
use crate::rust_emit::plan::{self, FieldPosition, LifetimeRef, PalletCallModule, Plan};
use crate::rust_emit::schema::{self, Builtin, CompactStep, CompactTarget, Role};
use crate::rust_emit::{self, EmitError, types_emit};

/// Whether an `Option`/`Result` arm carries non-unit wire data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PayloadKind {
    /// Carries wire data encoded via `encode_type_<id>`.
    CarriesData,
    /// Zero-sized unit payload (`()`).
    Unit,
}

/// Whether a sequence is represented as a bare slice `&[T]` or a recursive newtype `T(pub &[T])`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SequenceForm {
    /// Self-recursive newtype struct wrapping a slice at `.0`.
    BareRecursive,
    /// Direct slice `&[T]`.
    Slice,
}

/// Renders `interface/src/codec/encode.rs` for every `TypeId` in `ids`.
pub(crate) fn render(
    model: &Model<'_>,
    plan: &Plan,
    ids: &BTreeSet<TypeId>,
) -> Result<String, EmitError> {
    let mut output = String::new();
    writeln!(output, "//! Static-dispatch SCALE encoders for input-reachable scale-info types.\n")?;
    writeln!(output, "use bittensor_metadata::depth::Depth;")?;
    writeln!(output, "use crate::codec::Sink;")?;
    writeln!(output, "use crate::error::EncodeError;\n")?;
    for &id in ids {
        emit_one(model, plan, id, &mut output)?;
    }
    Ok(output)
}

/// Emits `pub(crate) fn encode_type_<id>(...)` for one `TypeId`.
fn emit_one(
    model: &Model<'_>,
    plan: &Plan,
    id: TypeId,
    output: &mut String,
) -> Result<(), EmitError> {
    let ty = model.type_by_id(id).ok_or(EmitError::Malformed)?;
    let rust_ty =
        plan.type_expr(model, id, Role::Input, LifetimeRef::Elided, FieldPosition::TopLevel)?;
    writeln!(output, "pub(crate) fn encode_type_{}(", id.get())?;
    writeln!(output, "    value: &{rust_ty},")?;
    writeln!(output, "    depth: Depth,")?;
    writeln!(output, "    sink: &mut Sink<'_>,")?;
    writeln!(output, ") -> Result<(), EncodeError> {{")?;
    emit_body(model, plan, id, ty, output)?;
    writeln!(output, "}}\n")?;
    Ok(())
}

/// Emits the body of `encode_type_<id>`.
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
                "    let _ = depth.require({edges}).map_err(|_| EncodeError::NestingTooDeep)?;"
            )?;
        } else {
            writeln!(output, "    let _ = depth;")?;
        }
        writeln!(output, "    let _ = (value, sink);")?;
        writeln!(output, "    Ok(())")?;
        return Ok(());
    }
    if let TypeDef::Compact(inner) = ty.source.type_def {
        return emit_compact(model, plan, inner, output);
    }
    if let Some(inner) = schema::transparent_container_inner(model, id) {
        writeln!(
            output,
            "    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;"
        )?;
        writeln!(output, "    encode_type_{}(value, child, sink)", inner.get())?;
        return Ok(());
    }
    if schema::is_raw_byte_sequence(model, id)? {
        writeln!(output, "    if !value.is_empty() {{")?;
        writeln!(
            output,
            "        let _ = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;"
        )?;
        writeln!(output, "    }}")?;
        writeln!(output, "    sink.write_byte_slice(value)")?;
        return Ok(());
    }
    if schema::is_string_type(model, id)? {
        writeln!(output, "    let _ = depth;")?;
        writeln!(output, "    sink.write_str(value)")?;
        return Ok(());
    }
    let canonical = model.canonical_id(id);
    if canonical != id {
        writeln!(output, "    encode_type_{}(value, depth, sink)", canonical.get())?;
        return Ok(());
    }
    if let Some(builtin) = schema::match_builtin(model, canonical) {
        return emit_builtin(builtin, output);
    }
    if let Some(opt) = schema::match_option(model, canonical) {
        return emit_option(model, plan, opt, output);
    }
    if let Some(result_parts) = schema::match_result(model, canonical) {
        return emit_result(model, plan, result_parts, output);
    }
    if canonical == plan.outer_call() {
        return emit_outer_call(plan, output);
    }
    if let Some(pallet) = plan.pallet_for_call_enum(model, canonical) {
        return emit_pallet_call(pallet, output);
    }
    if schema::is_fieldless_variant(model, canonical)? {
        return emit_fieldless_variant(model, plan, canonical, ty, output);
    }
    emit_compound(model, plan, canonical, ty, output)
}

/// Emits encoding for `Compact<inner>`.
fn emit_compact(
    model: &Model<'_>,
    plan: &Plan,
    inner: TypeId,
    output: &mut String,
) -> Result<(), EmitError> {
    let CompactTarget { edges, steps, primitive } =
        schema::trace_compact_leaf(model, inner, |ty_id| {
            plan.nominal_path(model, ty_id, Role::Input)
        })?;
    writeln!(
        output,
        "    let _ = depth.require({edges}).map_err(|_| EncodeError::NestingTooDeep)?;"
    )?;
    let Some(primitive) = primitive else {
        writeln!(output, "    let _ = (value, sink);")?;
        writeln!(output, "    Ok(())")?;
        return Ok(());
    };
    let mut expr = if steps.is_empty() { String::from("*value") } else { String::from("(*value)") };
    for step in &steps {
        match step {
            CompactStep::TupleStruct { type_path: _ } | CompactStep::UnitTuple => {
                expr.push_str(".0");
            }
            CompactStep::NamedStruct { type_path: _, field } => {
                write!(expr, ".{field}")?;
            }
            CompactStep::NetUid | CompactStep::NetUidStorageIndex => {
                expr.push_str(".get()");
            }
        }
    }
    if primitive == Primitive::U128 {
        writeln!(output, "    sink.write_compact({expr})")?;
    } else {
        writeln!(output, "    sink.write_compact(u128::from({expr}))")?;
    }
    Ok(())
}

/// Emits encoding for builtin types (`AccountId32`, `H160`, `H256`, `U256`, `NetUid`, `Era`).
fn emit_builtin(builtin: Builtin, output: &mut String) -> Result<(), EmitError> {
    match builtin {
        Builtin::AccountId32 | Builtin::H160 | Builtin::H256 | Builtin::U256 => {
            writeln!(
                output,
                "    let _ = depth.require(2).map_err(|_| EncodeError::NestingTooDeep)?;"
            )?;
            writeln!(output, "    sink.write_bytes(value.as_bytes())")?;
        }
        Builtin::NetUid | Builtin::NetUidStorageIndex => {
            writeln!(
                output,
                "    let _ = depth.require(1).map_err(|_| EncodeError::NestingTooDeep)?;"
            )?;
            writeln!(output, "    sink.write_bytes(&value.get().to_le_bytes())")?;
        }
        Builtin::Era => {
            writeln!(output, "    crate::codec::encode_era(value, depth, sink)")?;
        }
    }
    Ok(())
}

/// Emits encoding for `Option<T>`.
fn emit_option(
    model: &Model<'_>,
    plan: &Plan,
    opt: schema::OptionParts,
    output: &mut String,
) -> Result<(), EmitError> {
    let carries = model.type_carries_data(opt.some_ty).map_err(|_err| EmitError::Malformed)?;
    writeln!(output, "    match value {{")?;
    writeln!(output, "        None => {{ let _ = depth; sink.write_byte({}) }}", opt.none_index)?;
    if carries {
        let value_ref =
            if plan.is_borrowed_pointer_field(model, opt.some_ty) { "*inner" } else { "inner" };
        writeln!(output, "        Some(inner) => {{")?;
        writeln!(output, "            sink.write_byte({})?;", opt.some_index)?;
        writeln!(
            output,
            "            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;"
        )?;
        writeln!(
            output,
            "            encode_type_{}({value_ref}, child, sink)",
            opt.some_ty.get()
        )?;
        writeln!(output, "        }}")?;
    } else {
        let required =
            model.zero_depth(opt.some_ty).map_err(|_err| EmitError::Malformed)?.saturating_add(1);
        writeln!(
            output,
            "        Some(()) => {{ let _ = depth.require({required}).map_err(|_| EncodeError::NestingTooDeep)?; sink.write_byte({}) }}",
            opt.some_index
        )?;
    }
    writeln!(output, "    }}")?;
    Ok(())
}

/// Emits encoding for `Result<T, E>`.
fn emit_result(
    model: &Model<'_>,
    plan: &Plan,
    result_parts: schema::ResultParts,
    output: &mut String,
) -> Result<(), EmitError> {
    let ok_kind = payload_kind(model, result_parts.ok_ty)?;
    let err_kind = payload_kind(model, result_parts.err_ty)?;
    writeln!(output, "    match value {{")?;
    emit_result_arm("Ok", result_parts.ok_index, result_parts.ok_ty, ok_kind, model, plan, output)?;
    emit_result_arm(
        "Err",
        result_parts.err_index,
        result_parts.err_ty,
        err_kind,
        model,
        plan,
        output,
    )?;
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

/// Emits one `Ok`/`Err` arm for `Result<T, E>` encoding.
fn emit_result_arm(
    arm: &str,
    tag: u8,
    ty: TypeId,
    payload: PayloadKind,
    model: &Model<'_>,
    plan: &Plan,
    output: &mut String,
) -> Result<(), EmitError> {
    match payload {
        PayloadKind::CarriesData => {
            let value_ref =
                if plan.is_borrowed_pointer_field(model, ty) { "*inner" } else { "inner" };
            writeln!(output, "        {arm}(inner) => {{")?;
            writeln!(output, "            sink.write_byte({tag})?;")?;
            writeln!(
                output,
                "            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;"
            )?;
            writeln!(output, "            encode_type_{}({value_ref}, child, sink)", ty.get())?;
            writeln!(output, "        }}")?;
        }
        PayloadKind::Unit => {
            let required =
                model.zero_depth(ty).map_err(|_err| EmitError::Malformed)?.saturating_add(1);
            writeln!(
                output,
                "        {arm}(()) => {{ let _ = depth.require({required}).map_err(|_| EncodeError::NestingTooDeep)?; sink.write_byte({tag}) }}"
            )?;
        }
    }
    Ok(())
}

/// Emits encoding for a fieldless `#[repr(u8)]` enum, preserving omitted zero-sized field depth.
fn emit_fieldless_variant(
    model: &Model<'_>,
    plan: &Plan,
    canonical: TypeId,
    ty: &Type<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let TypeDef::Variant(variants) = ty.source.type_def else { return Err(EmitError::Malformed) };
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
        writeln!(output, "    sink.write_byte(*value as u8)")?;
        return Ok(());
    }
    let enum_path = plan.nominal_path(model, canonical, Role::Input)?;
    writeln!(output, "    match value {{")?;
    for (var_name, tag, omitted) in arms {
        match omitted {
            Some(edges) => {
                let required = edges.saturating_add(1);
                writeln!(
                    output,
                    "        {enum_path}::{var_name} => {{ let _ = depth.require({required}).map_err(|_| EncodeError::NestingTooDeep)?; sink.write_byte({tag}) }}"
                )?;
            }
            None => {
                writeln!(
                    output,
                    "        {enum_path}::{var_name} => {{ let _ = depth; sink.write_byte({tag}) }}"
                )?;
            }
        }
    }
    writeln!(output, "    }}")?;
    Ok(())
}

/// Emits encoding for `calls::RuntimeCall`.
fn emit_outer_call(plan: &Plan, output: &mut String) -> Result<(), EmitError> {
    if plan.pallets().is_empty() {
        writeln!(output, "    let _ = (depth, sink);")?;
        writeln!(output, "    match *value {{}}")?;
        return Ok(());
    }
    writeln!(output, "    match value {{")?;
    for pallet in plan.pallets() {
        writeln!(
            output,
            "        crate::calls::RuntimeCall::{}(inner) => {{",
            pallet.variant_name
        )?;
        writeln!(output, "            sink.write_byte({})?;", pallet.pallet_index)?;
        writeln!(
            output,
            "            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;"
        )?;
        writeln!(
            output,
            "            encode_type_{}(inner, child, sink)",
            pallet.call_enum_id.get()
        )?;
        writeln!(output, "        }}")?;
    }
    writeln!(output, "    }}")?;
    Ok(())
}

/// Emits encoding for one pallet `calls::<pallet>::Call` enum.
fn emit_pallet_call(pallet: &PalletCallModule, output: &mut String) -> Result<(), EmitError> {
    if pallet.calls.is_empty() {
        writeln!(output, "    let _ = (depth, sink);")?;
        writeln!(output, "    match *value {{}}")?;
        return Ok(());
    }
    writeln!(output, "    match value {{")?;
    for call in &pallet.calls {
        writeln!(
            output,
            "        crate::calls::{}::{}::{}(inner) => {{",
            pallet.module_name, pallet.enum_name, call.struct_name
        )?;
        writeln!(output, "            sink.write_byte({})?;", call.call_index)?;
        writeln!(output, "            inner.encode_fields(depth, sink)")?;
        writeln!(output, "        }}")?;
    }
    writeln!(output, "    }}")?;
    Ok(())
}

/// Emits encoding for primitives, sequences, arrays, tuples, bit sequences, composites, and
/// data-carrying variants.
fn emit_compound(
    model: &Model<'_>,
    plan: &Plan,
    canonical: TypeId,
    ty: &Type<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    match ty.source.type_def {
        TypeDef::Primitive(primitive) => emit_primitive(primitive, output),
        TypeDef::Sequence(elem) => {
            let form = if plan.is_bare_recursive_seq(model, canonical) {
                SequenceForm::BareRecursive
            } else {
                SequenceForm::Slice
            };
            emit_sequence(model, form, elem, output)
        }
        TypeDef::Array { len, ty: elem } => emit_array(model, plan, len, elem, output),
        TypeDef::Tuple(items) => emit_tuple(model, plan, &items, output),
        TypeDef::BitSequence(bits) => emit_bit_sequence(model, bits, output),
        TypeDef::Composite(fields) => emit_composite(model, plan, &fields, output),
        TypeDef::Variant(variants) => emit_variant(model, plan, canonical, &variants, output),
        TypeDef::Compact(_) => Err(EmitError::Malformed),
    }
}

/// Emits primitive encoding.
fn emit_primitive(primitive: Primitive, output: &mut String) -> Result<(), EmitError> {
    writeln!(output, "    let _ = depth;")?;
    match primitive {
        Primitive::Bool => writeln!(output, "    sink.write_byte(u8::from(*value))")?,
        Primitive::Char => {
            writeln!(output, "    sink.write_bytes(&u32::from(*value).to_le_bytes())")?
        }
        Primitive::Str => writeln!(output, "    sink.write_str(value)")?,
        Primitive::U8 => writeln!(output, "    sink.write_byte(*value)")?,
        Primitive::U16
        | Primitive::U32
        | Primitive::U64
        | Primitive::U128
        | Primitive::I8
        | Primitive::I16
        | Primitive::I32
        | Primitive::I64
        | Primitive::I128 => writeln!(output, "    sink.write_bytes(&value.to_le_bytes())")?,
        Primitive::U256 | Primitive::I256 => writeln!(output, "    sink.write_bytes(value)")?,
    }
    Ok(())
}

/// Emits non-byte sequence encoding (`&[T]` or self-recursive newtype `Type(pub &[Self])`).
fn emit_sequence(
    model: &Model<'_>,
    form: SequenceForm,
    elem: TypeId,
    output: &mut String,
) -> Result<(), EmitError> {
    let slice_expr = match form {
        SequenceForm::BareRecursive => "value.0",
        SequenceForm::Slice => "*value",
    };
    let carries = model.type_carries_data(elem).map_err(|_err| EmitError::Malformed)?;
    writeln!(output, "    let items = {slice_expr};")?;
    writeln!(
        output,
        "    let count = u32::try_from(items.len()).map_err(|_| EncodeError::LengthOverflow)?;"
    )?;
    writeln!(output, "    sink.write_compact(u128::from(count))?;")?;
    writeln!(output, "    if !items.is_empty() {{")?;
    writeln!(
        output,
        "        let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;"
    )?;
    if carries {
        writeln!(output, "        for item in items {{")?;
        writeln!(output, "            encode_type_{}(item, child, sink)?;", elem.get())?;
        writeln!(output, "        }}")?;
    } else {
        writeln!(output, "        let _ = child;")?;
    }
    writeln!(output, "    }}")?;
    writeln!(output, "    Ok(())")?;
    Ok(())
}

/// Emits fixed-size array encoding.
fn emit_array(
    model: &Model<'_>,
    plan: &Plan,
    len: u32,
    elem: TypeId,
    output: &mut String,
) -> Result<(), EmitError> {
    let _ = len;
    writeln!(output, "    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;")?;
    if schema::is_byte_array(model, elem)? {
        writeln!(output, "    let _ = child;")?;
        writeln!(output, "    sink.write_bytes(value)")?;
        return Ok(());
    }
    let value_ref = if plan.is_borrowed_pointer_field(model, elem) { "*item" } else { "item" };
    writeln!(output, "    for item in value {{")?;
    writeln!(output, "        encode_type_{}({value_ref}, child, sink)?;", elem.get())?;
    writeln!(output, "    }}")?;
    writeln!(output, "    Ok(())")?;
    Ok(())
}

/// Emits tuple encoding (both native Rust tuples and wide >12-item tuple structs).
fn emit_tuple(
    model: &Model<'_>,
    plan: &Plan,
    items: &bittensor_metadata::registry::TypeIds<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    writeln!(output, "    let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;")?;
    for (index, item) in items.iter().enumerate() {
        let item = item.map_err(|_err| EmitError::Malformed)?;
        let value_ref = if plan.is_borrowed_pointer_field(model, item) {
            format!("value.{index}")
        } else {
            format!("&value.{index}")
        };
        writeln!(output, "    encode_type_{}({value_ref}, child, sink)?;", item.get())?;
    }
    writeln!(output, "    let _ = (value, child, sink);")?;
    writeln!(output, "    Ok(())")?;
    Ok(())
}

/// Emits `BitSequence` encoding.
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
    writeln!(output, "    crate::codec::encode_bit_sequence(value, {store}, {order}, sink)")?;
    Ok(())
}

/// Emits composite struct encoding (named or tuple struct).
fn emit_composite(
    model: &Model<'_>,
    plan: &Plan,
    fields: &Fields<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let carried = types_emit::collect_carried_fields(model, fields)?;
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
    let mut used = BTreeSet::new();
    for (position, (field_name, field_ty)) in carried.items.iter().enumerate() {
        let access = if carried.named {
            types_emit::field_ident(*field_name, carried.items.len(), position, &mut used)?
        } else {
            format!("{position}")
        };
        let value_ref = if plan.is_borrowed_pointer_field(model, *field_ty) {
            format!("value.{access}")
        } else {
            format!("&value.{access}")
        };
        writeln!(output, "    encode_type_{}({value_ref}, child, sink)?;", field_ty.get())?;
    }
    writeln!(output, "    let _ = (value, child, sink);")?;
    writeln!(output, "    Ok(())")?;
    Ok(())
}

/// Emits data-carrying (or uninhabited) enum encoding.
fn emit_variant(
    model: &Model<'_>,
    plan: &Plan,
    canonical: TypeId,
    variants: &Variants<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    if variants.is_empty() {
        writeln!(output, "    let _ = (depth, sink);")?;
        writeln!(output, "    match *value {{}}")?;
        return Ok(());
    }
    let enum_path = plan.nominal_path(model, canonical, Role::Input)?;
    writeln!(output, "    match value {{")?;
    let mut used_variants = BTreeSet::new();
    for variant in variants {
        let variant = variant.map_err(|_err| EmitError::Malformed)?;
        let raw =
            names::identifier(variant.name, Case::Pascal).map_err(|_err| EmitError::Malformed)?;
        let var_name =
            plan::unique_pascal_ident(&rust_emit::rust_pascal_ident(&raw), &mut used_variants);
        let carried = types_emit::collect_carried_fields(model, &variant.fields)?;
        let omitted =
            model.omitted_fields_depth(&variant.fields).map_err(|_err| EmitError::Malformed)?;
        if carried.items.is_empty() {
            match omitted {
                Some(edges) => {
                    let required = edges.saturating_add(1);
                    writeln!(
                        output,
                        "        {enum_path}::{var_name} => {{ let _ = depth.require({required}).map_err(|_| EncodeError::NestingTooDeep)?; sink.write_byte({}) }}",
                        variant.index
                    )?;
                }
                None => {
                    writeln!(
                        output,
                        "        {enum_path}::{var_name} => {{ let _ = depth; sink.write_byte({}) }}",
                        variant.index
                    )?;
                }
            }
            continue;
        }
        emit_variant_payload_arm(
            model,
            plan,
            &VariantArmSpec {
                enum_path: &enum_path,
                var_name: &var_name,
                tag: variant.index,
                omitted,
            },
            &carried,
            output,
        )?;
    }
    writeln!(output, "    }}")?;
    Ok(())
}

/// Descriptor for emitting one data-carrying enum match arm.
struct VariantArmSpec<'arm> {
    /// Qualified Rust enum path.
    enum_path: &'arm str,
    /// Escaped `PascalCase` variant name.
    var_name: &'arm str,
    /// SCALE wire discriminant byte.
    tag: u8,
    /// Maximum `zero_depth` of omitted zero-sized fields on this variant, if any.
    omitted: Option<u8>,
}

/// Emits one data-carrying enum match arm for encoding.
fn emit_variant_payload_arm(
    model: &Model<'_>,
    plan: &Plan,
    arm: &VariantArmSpec<'_>,
    carried: &types_emit::CarriedFields<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let mut bindings = Vec::with_capacity(carried.items.len());
    if !carried.named {
        write!(output, "        {}::{}(", arm.enum_path, arm.var_name)?;
        for (position, (_, field_ty)) in carried.items.iter().enumerate() {
            if position != 0 {
                write!(output, ", ")?;
            }
            let bind = format!("f{position}");
            write!(output, "{bind}")?;
            bindings.push((bind, *field_ty));
        }
        writeln!(output, ") => {{")?;
    } else {
        let mut used = BTreeSet::new();
        write!(output, "        {}::{} {{ ", arm.enum_path, arm.var_name)?;
        for (position, (field_name, field_ty)) in carried.items.iter().enumerate() {
            if position != 0 {
                write!(output, ", ")?;
            }
            let ident =
                types_emit::field_ident(*field_name, carried.items.len(), position, &mut used)?;
            let bind = format!("f{position}");
            write!(output, "{ident}: {bind}")?;
            bindings.push((bind, *field_ty));
        }
        writeln!(output, " }} => {{")?;
    }
    writeln!(output, "            sink.write_byte({})?;", arm.tag)?;
    writeln!(
        output,
        "            let child = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;"
    )?;
    if let Some(edges) = arm.omitted
        && edges > 0
    {
        writeln!(
            output,
            "            let _ = child.require({edges}).map_err(|_| EncodeError::NestingTooDeep)?;"
        )?;
    }
    for (bind, field_ty) in bindings {
        let value_ref =
            if plan.is_borrowed_pointer_field(model, field_ty) { format!("*{bind}") } else { bind };
        writeln!(output, "            encode_type_{}({value_ref}, child, sink)?;", field_ty.get())?;
    }
    writeln!(output, "            Ok(())")?;
    writeln!(output, "        }}")?;
    Ok(())
}
