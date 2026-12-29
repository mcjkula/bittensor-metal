//! Emits `c/src/{cursors,calls,storage,constants,events,apis}.rs` covering 100% of cursor,
//! call, storage, constant, custom-value, event, error, runtime API, and view function exports.

use core::fmt::Write as _;

use bittensor_metadata::decode::pallet::StorageHasher;
use bittensor_metadata::registry::TypeId;

use crate::c_emit::carriers::RenderedCarriers;
use crate::c_emit::{self, EmitError, codecs};
use crate::header::Target;
use crate::header::lowering::{CursorPlan, OperationPlan, ParamField, StorageKeyPassing};
use crate::header::naming::Role;
use crate::model::Model;
use crate::model::operation::{CallIndex, OperationDefinition};

/// Generated contents of the six operation export modules.
pub(crate) struct RenderedOperations {
    /// `c/src/cursors.rs`.
    pub cursors: String,
    /// `c/src/calls.rs`.
    pub calls: String,
    /// `c/src/storage.rs`.
    pub storage: String,
    /// `c/src/constants.rs`.
    pub constants: String,
    /// `c/src/events.rs`.
    pub events: String,
    /// `c/src/apis.rs`.
    pub apis: String,
}

/// Renders all six operation export modules from `model` and `target`.
pub(crate) fn render(
    model: &Model<'_>,
    target: &Target<'_>,
    _carriers: &RenderedCarriers,
) -> Result<RenderedOperations, EmitError> {
    Ok(RenderedOperations {
        cursors: render_cursors(model, target)?,
        calls: render_calls(model, target)?,
        storage: render_storage(model, target)?,
        constants: render_constants(model, target)?,
        events: render_events(model, target)?,
        apis: render_apis(model, target)?,
    })
}

/// Renders `c/src/cursors.rs` for every deduplicated sequence cursor.
fn render_cursors(model: &Model<'_>, target: &Target<'_>) -> Result<String, EmitError> {
    let mut output = String::new();
    writeln!(output, "//! Deduplicated sequence cursor `next` exports.\n")?;
    for cursor in target.catalog.cursors() {
        emit_one_cursor(model, target, cursor, &mut output)?;
    }
    Ok(output)
}

/// Emits one deduplicated `bt_<stem>_<elem>_cursor_next` export.
fn emit_one_cursor(
    model: &Model<'_>,
    target: &Target<'_>,
    cursor: &CursorPlan,
    output: &mut String,
) -> Result<(), EmitError> {
    let next_fn = &cursor.next_function;
    writeln!(output, "#[unsafe(no_mangle)]")?;
    writeln!(output, "pub unsafe extern \"C\" fn {next_fn}(")?;
    writeln!(output, "    cursor: Option<core::ptr::NonNull<crate::support::SeqCursor>>,")?;
    if let Some(item_c) = &cursor.item_c_type {
        let item_rust = c_emit::rust_type_for_c(item_c);
        writeln!(output, "    out_item: Option<core::ptr::NonNull<{item_rust}>>,")?;
    }
    writeln!(output, "    out_has_item: Option<core::ptr::NonNull<u8>>,")?;
    writeln!(output, ") -> bittensor_c::status::Status {{")?;
    writeln!(
        output,
        "    crate::support::status((|| -> Result<(), bittensor_c::status::Status> {{"
    )?;
    writeln!(output, "        let carrier = bittensor_c::admission::admitted_struct(cursor)?;")?;
    if cursor.item_c_type.is_some() {
        writeln!(
            output,
            "        let item_ptr = bittensor_c::admission::admitted_struct(out_item)?;"
        )?;
    }
    writeln!(output, "        let flag = bittensor_c::admission::admitted(out_has_item)?;")?;
    writeln!(output, "        let mut stored = unsafe {{ carrier.read_unaligned() }};")?;
    writeln!(output, "        let slice = stored.admit_slice()?;")?;
    if cursor.item_c_type.is_some() {
        writeln!(
            output,
            "        let _ = bittensor_c::range::admit([bittensor_c::range::Extent::pointee(Some(carrier)), bittensor_c::range::Extent::pointee(Some(item_ptr)), bittensor_c::range::Extent::pointee(Some(flag))], [slice.extent()]).map_err(bittensor_c::status::Status::ranges)?;"
        )?;
    } else {
        writeln!(
            output,
            "        let _ = bittensor_c::range::admit([bittensor_c::range::Extent::pointee(Some(carrier)), bittensor_c::range::Extent::pointee(Some(flag))], [slice.extent()]).map_err(bittensor_c::status::Status::ranges)?;"
        )?;
    }
    emit_cursor_tag_check(cursor, output)?;
    writeln!(output, "        if stored.state.remaining == 0 {{")?;
    writeln!(output, "            unsafe {{ flag.write_unaligned(0) }};")?;
    writeln!(output, "            return Ok(());")?;
    writeln!(output, "        }}")?;
    writeln!(
        output,
        "        let bytes = unsafe {{ slice.bytes() }}.map_err(bittensor_c::status::Status::extent)?;"
    )?;
    writeln!(
        output,
        "        let tail = bytes.get(stored.state.offset..).ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;"
    )?;
    emit_cursor_dispatch(model, target, cursor, output)?;
    writeln!(output, "    }})())")?;
    writeln!(output, "}}\n")?;
    Ok(())
}

/// Emits early tag validation so forged cursor tags fail even when `remaining == 0`.
fn emit_cursor_tag_check(cursor: &CursorPlan, output: &mut String) -> Result<(), EmitError> {
    write!(output, "        if !matches!(stored.state.tag, ")?;
    for (index, codec) in cursor.codecs.iter().enumerate() {
        if index != 0 {
            write!(output, " | ")?;
        }
        write!(output, "0x{:08X}u32", codec.tag)?;
    }
    writeln!(output, ") {{ return Err(bittensor_c::status::Status::InvalidArgument); }}")?;
    Ok(())
}

/// Emits the two-pass skip-then-decode match arms for one cursor's codec tags.
fn emit_cursor_dispatch(
    model: &Model<'_>,
    target: &Target<'_>,
    cursor: &CursorPlan,
    output: &mut String,
) -> Result<(), EmitError> {
    writeln!(output, "        match stored.state.tag {{")?;
    for codec in &cursor.codecs {
        let raw_id = codec.elem_ty.get();
        writeln!(output, "            0x{:08X}u32 => {{", codec.tag)?;
        writeln!(
            output,
            "                let after = crate::skip::skip_type_{raw_id}(tail, bittensor_metadata::depth::Depth::ROOT).map_err(crate::support::DecodeError::to_status)?;"
        )?;
        writeln!(
            output,
            "                if stored.state.remaining == 1 && !after.is_empty() {{ return Err(bittensor_c::status::Status::RuntimeDecodeMalformed); }}"
        )?;
        writeln!(output, "                let consumed = tail.len().saturating_sub(after.len());")?;
        writeln!(
            output,
            "                let next_offset = stored.state.offset.checked_add(consumed).ok_or(bittensor_c::status::Status::RuntimeDecodeMalformed)?;"
        )?;
        if cursor.item_c_type.is_some() {
            writeln!(output, "                unsafe {{ item_ptr.as_ptr().write_bytes(0, 1) }};")?;
            let target_expr =
                match codecs::standalone_array_field(model, target, codec.elem_ty, Role::View) {
                    Some(arr_field) => format!("&raw mut (*item_ptr.as_ptr()).{arr_field}"),
                    None => String::from("item_ptr.as_ptr()"),
                };
            writeln!(
                output,
                "                let _ = unsafe {{ crate::decode::decode_type_{raw_id}(tail, bittensor_metadata::depth::Depth::ROOT, {target_expr}) }}.map_err(crate::support::DecodeError::to_status)?;"
            )?;
        }
        writeln!(output, "                stored.state.offset = next_offset;")?;
        writeln!(
            output,
            "                stored.state.remaining = stored.state.remaining.saturating_sub(1);"
        )?;
        writeln!(output, "                unsafe {{ carrier.write_unaligned(stored) }};")?;
        writeln!(output, "                unsafe {{ flag.write_unaligned(1) }};")?;
        writeln!(output, "                Ok(())")?;
        writeln!(output, "            }}")?;
    }
    writeln!(output, "            _ => Err(bittensor_c::status::Status::InvalidArgument),")?;
    writeln!(output, "        }}")?;
    Ok(())
}

/// Parameters for emitting one pallet call encoder.
struct CallEmitSpec<'spec> {
    /// C export function name.
    encode_fn: &'spec str,
    /// Pallet and call wire indices.
    indices: CallIndex,
    /// Standalone args struct name, when non-empty.
    args_struct: Option<&'spec str>,
    /// Data-carrying parameter fields.
    args_fields: &'spec [ParamField],
    /// Exact encoded length when fixed-size.
    fixed_size: Option<usize>,
}

/// Renders `c/src/calls.rs` for every pallet call encoder.
fn render_calls(model: &Model<'_>, target: &Target<'_>) -> Result<String, EmitError> {
    let mut output = String::new();
    writeln!(output, "//! Pallet call encoders.\n")?;
    for plan in target.catalog.operations() {
        let OperationPlan::Call { indices, encode_fn, args_struct, args_fields, fixed_size } = plan
        else {
            continue;
        };
        let spec = CallEmitSpec {
            encode_fn,
            indices: *indices,
            args_struct: args_struct.as_deref(),
            args_fields,
            fixed_size: *fixed_size,
        };
        emit_one_call(model, target, &spec, &mut output)?;
    }
    Ok(output)
}

/// Emits one call encoder export.
fn emit_one_call(
    model: &Model<'_>,
    target: &Target<'_>,
    spec: &CallEmitSpec<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    writeln!(output, "#[unsafe(no_mangle)]")?;
    writeln!(output, "pub unsafe extern \"C\" fn {}(", spec.encode_fn)?;
    if let Some(args) = spec.args_struct {
        writeln!(output, "    args: Option<core::ptr::NonNull<crate::types::{args}>>,")?;
    }
    if spec.fixed_size.is_some() {
        writeln!(output, "    out: Option<core::ptr::NonNull<u8>>,")?;
    } else {
        writeln!(output, "    out: bittensor_c::slice::MutSlice,")?;
        writeln!(output, "    out_written: Option<core::ptr::NonNull<usize>>,")?;
    }
    writeln!(output, ") -> bittensor_c::status::Status {{")?;
    match (spec.args_struct, spec.fixed_size) {
        (None, Some(_)) => {
            writeln!(
                output,
                "    crate::support::status(unsafe {{ crate::support::publish_fixed_empty({}, {}, out) }})",
                spec.indices.pallet, spec.indices.call
            )?;
        }
        (Some(_), Some(size)) => {
            writeln!(
                output,
                "    crate::support::status(unsafe {{ crate::support::publish_fixed::<{size}, _, _>(args, out, |ptr, sink| {{"
            )?;
            writeln!(
                output,
                "        sink.write_bytes(&[{}, {}])?;",
                spec.indices.pallet, spec.indices.call
            )?;
            emit_param_encodes(model, target, spec.args_fields, InitialDepth::CallField, output)?;
            writeln!(output, "        Ok(())")?;
            writeln!(output, "    }}) }})")?;
        }
        (None, None) => {
            writeln!(
                output,
                "    crate::support::status(unsafe {{ crate::support::publish_dynamic_empty(out, out_written, |sink| sink.write_bytes(&[{}, {}])) }})",
                spec.indices.pallet, spec.indices.call
            )?;
        }
        (Some(_), None) => {
            writeln!(
                output,
                "    crate::support::status(unsafe {{ crate::support::publish_dynamic(args, out, out_written, |ptr, sink| {{"
            )?;
            writeln!(
                output,
                "        sink.write_bytes(&[{}, {}])?;",
                spec.indices.pallet, spec.indices.call
            )?;
            emit_param_encodes(model, target, spec.args_fields, InitialDepth::CallField, output)?;
            writeln!(output, "        Ok(())")?;
            writeln!(output, "    }}) }})")?;
        }
    }
    writeln!(output, "}}\n")?;
    Ok(())
}

/// Parameters for emitting one storage key encoder.
struct StorageEncodeSpec<'spec> {
    /// C export function name.
    encode_fn: &'spec str,
    /// 32-byte storage prefix.
    prefix: &'spec [u8; crate::model::STORAGE_PREFIX_BYTES],
    /// Per-key hashers in metadata order.
    hashers: &'spec [StorageHasher],
    /// Original key parameter type ids.
    key_params: &'spec [TypeId],
    /// Key passing mode.
    key_passing: &'spec StorageKeyPassing,
}

/// Renders `c/src/storage.rs` for every storage entry key encoder and value decoder.
fn render_storage(model: &Model<'_>, target: &Target<'_>) -> Result<String, EmitError> {
    let mut output = String::new();
    writeln!(output, "//! Storage key encoders and value decoders.\n")?;
    for plan in target.catalog.operations() {
        let OperationPlan::Storage {
            prefix,
            hashers,
            key_params,
            key_passing,
            encode_fn,
            decode_fn,
            output_ty,
            output_c_type,
        } = plan
        else {
            continue;
        };
        let spec = StorageEncodeSpec { encode_fn, prefix, hashers, key_params, key_passing };
        emit_storage_encode(model, target, &spec, &mut output)?;
        emit_external_decode(
            model,
            target,
            decode_fn,
            *output_ty,
            output_c_type.as_deref(),
            &mut output,
        )?;
    }
    Ok(output)
}

/// Emits one storage key encoder export.
fn emit_storage_encode(
    model: &Model<'_>,
    target: &Target<'_>,
    spec: &StorageEncodeSpec<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let prefix_lit = c_emit::byte_slice_literal(spec.prefix)?;
    writeln!(output, "#[unsafe(no_mangle)]")?;
    writeln!(output, "pub unsafe extern \"C\" fn {}(", spec.encode_fn)?;
    match spec.key_passing {
        StorageKeyPassing::Empty => {}
        StorageKeyPassing::Direct { c_type, ty: _ } => {
            writeln!(
                output,
                "    key: Option<core::ptr::NonNull<{}>>,",
                c_emit::rust_type_for_c(c_type)
            )?;
        }
        StorageKeyPassing::Struct { name, fields: _ } => {
            writeln!(output, "    key: Option<core::ptr::NonNull<crate::types::{name}>>,")?;
        }
    }
    writeln!(output, "    out: bittensor_c::slice::MutSlice,")?;
    writeln!(output, "    out_written: Option<core::ptr::NonNull<usize>>,")?;
    writeln!(output, ") -> bittensor_c::status::Status {{")?;
    match spec.key_passing {
        StorageKeyPassing::Empty => emit_storage_empty_body(&prefix_lit, spec.hashers, output)?,
        StorageKeyPassing::Direct { ty, c_type: _ } => {
            emit_storage_direct_body(
                model,
                &prefix_lit,
                spec.hashers,
                spec.key_params,
                *ty,
                output,
            )?;
        }
        StorageKeyPassing::Struct { name: _, fields } => {
            emit_storage_struct_body(
                model,
                target,
                &prefix_lit,
                spec.hashers,
                spec.key_params,
                fields,
                output,
            )?;
        }
    }
    writeln!(output, "}}\n")?;
    Ok(())
}

/// Emits body for a zero-key storage entry encoder.
fn emit_storage_empty_body(
    prefix_lit: &str,
    hashers: &[StorageHasher],
    output: &mut String,
) -> Result<(), EmitError> {
    writeln!(
        output,
        "    crate::support::status(unsafe {{ crate::support::publish_dynamic_empty(out, out_written, |sink| {{"
    )?;
    writeln!(output, "        sink.write_bytes({prefix_lit})?;")?;
    for &hasher in hashers {
        let tag = hasher_tag(hasher);
        writeln!(output, "        crate::support::encode_hashed_key({tag}, sink, |_| Ok(()))?;")?;
    }
    writeln!(output, "        Ok(())")?;
    writeln!(output, "    }}) }})")?;
    Ok(())
}

/// Emits body for a single direct storage key encoder.
fn emit_storage_direct_body(
    model: &Model<'_>,
    prefix_lit: &str,
    hashers: &[StorageHasher],
    key_params: &[TypeId],
    key_ty: TypeId,
    output: &mut String,
) -> Result<(), EmitError> {
    writeln!(
        output,
        "    crate::support::status(unsafe {{ crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {{"
    )?;
    writeln!(output, "        sink.write_bytes({prefix_lit})?;")?;
    // reason: `hashers` and `key_params` have one entry per storage key part.
    for (&hasher, &param_ty) in hashers.iter().zip(key_params) {
        let tag = hasher_tag(hasher);
        if model.type_carries_data(param_ty).map_err(|_err| EmitError::Malformed)? {
            writeln!(
                output,
                "        crate::support::encode_hashed_key({tag}, sink, |part| crate::encode::encode_type_{}(ptr, bittensor_metadata::depth::Depth::ROOT, part))?;",
                key_ty.get()
            )?;
        } else {
            writeln!(
                output,
                "        crate::support::encode_hashed_key({tag}, sink, |_| Ok(()))?;"
            )?;
        }
    }
    writeln!(output, "        Ok(())")?;
    writeln!(output, "    }}) }})")?;
    Ok(())
}

/// Emits body for a multi-part or array-wrapped storage key struct encoder.
fn emit_storage_struct_body(
    model: &Model<'_>,
    target: &Target<'_>,
    prefix_lit: &str,
    hashers: &[StorageHasher],
    key_params: &[TypeId],
    fields: &[ParamField],
    output: &mut String,
) -> Result<(), EmitError> {
    writeln!(
        output,
        "    crate::support::status(unsafe {{ crate::support::publish_dynamic(key, out, out_written, |ptr, sink| {{"
    )?;
    writeln!(output, "        sink.write_bytes({prefix_lit})?;")?;
    let mut field_iter = fields.iter();
    // reason: `hashers` and `key_params` have one entry per storage key part.
    for (&hasher, &param_ty) in hashers.iter().zip(key_params) {
        let tag = hasher_tag(hasher);
        if !model.type_carries_data(param_ty).map_err(|_err| EmitError::Malformed)? {
            writeln!(
                output,
                "        crate::support::encode_hashed_key({tag}, sink, |_| Ok(()))?;"
            )?;
            continue;
        }
        let field = field_iter.next().ok_or(EmitError::Malformed)?;
        let ident = c_emit::rust_field_ident(&field.name);
        if codecs::is_pointer_field(model, target, field.ty) {
            writeln!(
                output,
                "        crate::support::encode_hashed_key({tag}, sink, |part| {{ let sub = (&raw const (*ptr).{ident}).read_unaligned(); let nn = crate::support::admit_child_ptr(sub, part)?; crate::encode::encode_type_{}(nn.as_ptr().cast_const(), bittensor_metadata::depth::Depth::ROOT, part) }})?;",
                field.ty.get()
            )?;
        } else {
            writeln!(
                output,
                "        crate::support::encode_hashed_key({tag}, sink, |part| crate::encode::encode_type_{}(&raw const (*ptr).{ident}, bittensor_metadata::depth::Depth::ROOT, part))?;",
                field.ty.get()
            )?;
        }
    }
    writeln!(output, "        Ok(())")?;
    writeln!(output, "    }}) }})")?;
    Ok(())
}

/// Extracted metadata for one embedded constant or custom-value decoder.
struct EmbeddedSpec<'spec> {
    /// C decoder export name.
    decode_fn: &'spec str,
    /// Decoded value type id.
    output_ty: TypeId,
    /// Optional C output type name (`None` for unit outputs).
    output_c_type: Option<&'spec str>,
    /// Index of the owning operation in `model.operations`.
    operation_index: usize,
}

/// Extracts [`EmbeddedSpec`] when `plan` is a constant or custom-value decoder.
fn embedded_spec(plan: &OperationPlan) -> Option<EmbeddedSpec<'_>> {
    match plan {
        OperationPlan::Constant { decode_fn, output_ty, output_c_type, operation_index }
        | OperationPlan::CustomValue { decode_fn, output_ty, output_c_type, operation_index } => {
            Some(EmbeddedSpec {
                decode_fn,
                output_ty: *output_ty,
                output_c_type: output_c_type.as_deref(),
                operation_index: *operation_index,
            })
        }
        OperationPlan::Call {
            indices: _,
            encode_fn: _,
            args_struct: _,
            args_fields: _,
            fixed_size: _,
        }
        | OperationPlan::Storage {
            prefix: _,
            hashers: _,
            key_params: _,
            key_passing: _,
            encode_fn: _,
            decode_fn: _,
            output_ty: _,
            output_c_type: _,
        }
        | OperationPlan::Event { decode_fn: _, output_ty: _, output_c_type: _ }
        | OperationPlan::PalletError { decode_fn: _, output_ty: _, output_c_type: _ }
        | OperationPlan::RuntimeApi {
            encode_fn: _,
            input_struct: _,
            input_fields: _,
            decode_fn: _,
            output_ty: _,
            output_c_type: _,
        }
        | OperationPlan::ViewFunction {
            encode_fn: _,
            input_struct: _,
            input_fields: _,
            decode_fn: _,
            output_ty: _,
            output_c_type: _,
            operation_index: _,
        }
        | OperationPlan::Extension {
            encode_fn: _,
            ext_field_name: _,
            input_mode: _,
            explicit_ty: _,
            implicit_ty: _,
            implicit_version: _,
            operation_index: _,
        }
        | OperationPlan::Extrinsic { operation_index: _ } => None,
    }
}

/// Renders `c/src/constants.rs` for all embedded pallet constants and metadata custom values.
fn render_constants(model: &Model<'_>, target: &Target<'_>) -> Result<String, EmitError> {
    let mut output = String::new();
    writeln!(output, "//! Embedded pallet constant and custom value decoders.\n")?;
    for plan in target.catalog.operations() {
        let Some(spec) = embedded_spec(plan) else { continue };
        let bytes = embedded_operation_bytes(model, spec.operation_index)?;
        emit_embedded_decode(
            model,
            target,
            spec.decode_fn,
            spec.output_ty,
            spec.output_c_type,
            bytes,
            &mut output,
        )?;
    }
    Ok(output)
}

/// Extracts the embedded SCALE bytes of a constant or custom-value operation.
fn embedded_operation_bytes<'metadata>(
    model: &Model<'metadata>,
    op_index: usize,
) -> Result<&'metadata [u8], EmitError> {
    match &model.operations.get(op_index).ok_or(EmitError::Malformed)?.definition {
        OperationDefinition::Constant { value, output: _ }
        | OperationDefinition::CustomValue { value, output: _ } => Ok(*value),
        OperationDefinition::Call { indices: _, parameters: _ }
        | OperationDefinition::Event { output: _ }
        | OperationDefinition::Extension { parameters: _, implicit_version: _ }
        | OperationDefinition::Extrinsic { supported_versions: _, parameters: _, tags: _ }
        | OperationDefinition::PalletError { output: _ }
        | OperationDefinition::RuntimeApi { parameters: _, output: _ }
        | OperationDefinition::Storage { parameters: _, output: _, prefix: _, hashers: _ }
        | OperationDefinition::ViewFunction { parameters: _, output: _, query_id: _ } => {
            Err(EmitError::Malformed)
        }
    }
}

/// Emits one embedded constant or custom-value decoder export.
fn emit_embedded_decode(
    model: &Model<'_>,
    target: &Target<'_>,
    decode_fn: &str,
    output_ty: TypeId,
    output_c_type: Option<&str>,
    bytes: &[u8],
    output: &mut String,
) -> Result<(), EmitError> {
    writeln!(output, "#[unsafe(no_mangle)]")?;
    let Some(out_c) = output_c_type else {
        writeln!(
            output,
            "pub unsafe extern \"C\" fn {decode_fn}() -> bittensor_c::status::Status {{"
        )?;
        writeln!(output, "    bittensor_c::status::Status::Ok")?;
        writeln!(output, "}}\n")?;
        return Ok(());
    };
    let out_rust = c_emit::rust_type_for_c(out_c);
    let raw_id = output_ty.get();
    let literal = c_emit::byte_slice_literal(bytes)?;
    let target_expr = match codecs::standalone_array_field(model, target, output_ty, Role::View) {
        Some(arr_field) => format!("&raw mut (*out).{arr_field}"),
        None => String::from("out"),
    };
    writeln!(output, "pub unsafe extern \"C\" fn {decode_fn}(")?;
    writeln!(output, "    out_value: Option<core::ptr::NonNull<{out_rust}>>,")?;
    writeln!(output, ") -> bittensor_c::status::Status {{")?;
    writeln!(output, "    static BYTES: &[u8] = {literal};")?;
    writeln!(
        output,
        "    crate::support::status(unsafe {{ crate::support::decode_embedded(BYTES, out_value, |b| crate::skip::skip_type_{raw_id}(b, bittensor_metadata::depth::Depth::ROOT), |b, out| crate::decode::decode_type_{raw_id}(b, bittensor_metadata::depth::Depth::ROOT, {target_expr})) }})"
    )?;
    writeln!(output, "}}\n")?;
    Ok(())
}

/// Renders `c/src/events.rs` for all pallet event and error decoders.
fn render_events(model: &Model<'_>, target: &Target<'_>) -> Result<String, EmitError> {
    let mut output = String::new();
    writeln!(output, "//! Pallet event and error decoders.\n")?;
    for plan in target.catalog.operations() {
        if let OperationPlan::Event { decode_fn, output_ty, output_c_type }
        | OperationPlan::PalletError { decode_fn, output_ty, output_c_type } = plan
        {
            emit_external_decode(
                model,
                target,
                decode_fn,
                *output_ty,
                output_c_type.as_deref(),
                &mut output,
            )?;
        }
    }
    Ok(output)
}

/// Renders `c/src/apis.rs` for all runtime API methods and pallet view functions.
fn render_apis(model: &Model<'_>, target: &Target<'_>) -> Result<String, EmitError> {
    let mut output = String::new();
    writeln!(output, "//! Runtime API and pallet view function encoders and decoders.\n")?;
    for plan in target.catalog.operations() {
        if let OperationPlan::RuntimeApi {
            encode_fn,
            input_struct,
            input_fields,
            decode_fn,
            output_ty,
            output_c_type,
        } = plan
        {
            emit_query_encode(
                model,
                target,
                encode_fn,
                input_struct.as_deref(),
                input_fields,
                None,
                &mut output,
            )?;
            emit_external_decode(
                model,
                target,
                decode_fn,
                *output_ty,
                output_c_type.as_deref(),
                &mut output,
            )?;
        } else if let OperationPlan::ViewFunction {
            encode_fn,
            input_struct,
            input_fields,
            decode_fn,
            output_ty,
            output_c_type,
            operation_index,
        } = plan
        {
            let query_id = view_query_id(model, *operation_index)?;
            emit_query_encode(
                model,
                target,
                encode_fn,
                input_struct.as_deref(),
                input_fields,
                Some(query_id),
                &mut output,
            )?;
            emit_external_decode(
                model,
                target,
                decode_fn,
                *output_ty,
                output_c_type.as_deref(),
                &mut output,
            )?;
        }
    }
    Ok(output)
}

/// Extracts the 32-byte `query_id` of a `ViewFunction` operation.
fn view_query_id<'metadata>(
    model: &Model<'metadata>,
    op_index: usize,
) -> Result<&'metadata [u8], EmitError> {
    match &model.operations.get(op_index).ok_or(EmitError::Malformed)?.definition {
        OperationDefinition::ViewFunction { query_id, parameters: _, output: _ } => Ok(*query_id),
        OperationDefinition::Call { indices: _, parameters: _ }
        | OperationDefinition::Constant { output: _, value: _ }
        | OperationDefinition::CustomValue { output: _, value: _ }
        | OperationDefinition::Event { output: _ }
        | OperationDefinition::Extension { parameters: _, implicit_version: _ }
        | OperationDefinition::Extrinsic { supported_versions: _, parameters: _, tags: _ }
        | OperationDefinition::PalletError { output: _ }
        | OperationDefinition::RuntimeApi { parameters: _, output: _ }
        | OperationDefinition::Storage { parameters: _, output: _, prefix: _, hashers: _ } => {
            Err(EmitError::Malformed)
        }
    }
}

/// Emits one runtime API or view function input encoder export.
fn emit_query_encode(
    model: &Model<'_>,
    target: &Target<'_>,
    encode_fn: &str,
    input_struct: Option<&str>,
    input_fields: &[ParamField],
    query_id: Option<&[u8]>,
    output: &mut String,
) -> Result<(), EmitError> {
    writeln!(output, "#[unsafe(no_mangle)]")?;
    writeln!(output, "pub unsafe extern \"C\" fn {encode_fn}(")?;
    if let Some(input_ty) = input_struct {
        writeln!(output, "    input: Option<core::ptr::NonNull<crate::types::{input_ty}>>,")?;
    }
    writeln!(output, "    out: bittensor_c::slice::MutSlice,")?;
    writeln!(output, "    out_written: Option<core::ptr::NonNull<usize>>,")?;
    writeln!(output, ") -> bittensor_c::status::Status {{")?;
    match input_struct {
        None => {
            writeln!(
                output,
                "    crate::support::status(unsafe {{ crate::support::publish_dynamic_empty(out, out_written, |sink| {{"
            )?;
            if let Some(qid) = query_id {
                writeln!(
                    output,
                    "        sink.write_bytes({})?;",
                    c_emit::byte_slice_literal(qid)?
                )?;
            } else {
                writeln!(output, "        let _ = sink;")?;
            }
            writeln!(output, "        Ok(())")?;
            writeln!(output, "    }}) }})")?;
        }
        Some(_) => {
            writeln!(
                output,
                "    crate::support::status(unsafe {{ crate::support::publish_dynamic(input, out, out_written, |ptr, sink| {{"
            )?;
            if let Some(qid) = query_id {
                writeln!(
                    output,
                    "        sink.write_bytes({})?;",
                    c_emit::byte_slice_literal(qid)?
                )?;
            }
            emit_param_encodes(model, target, input_fields, InitialDepth::Root, output)?;
            writeln!(output, "        Ok(())")?;
            writeln!(output, "    }}) }})")?;
        }
    }
    writeln!(output, "}}\n")?;
    Ok(())
}

/// Emits one external `encoded: BtSlice` decoder export.
fn emit_external_decode(
    model: &Model<'_>,
    target: &Target<'_>,
    decode_fn: &str,
    output_ty: TypeId,
    output_c_type: Option<&str>,
    output: &mut String,
) -> Result<(), EmitError> {
    let raw_id = output_ty.get();
    writeln!(output, "#[unsafe(no_mangle)]")?;
    writeln!(output, "pub unsafe extern \"C\" fn {decode_fn}(")?;
    writeln!(output, "    encoded: bittensor_c::slice::Slice,")?;
    if let Some(out_c) = output_c_type {
        let out_rust = c_emit::rust_type_for_c(out_c);
        let target_expr = match codecs::standalone_array_field(model, target, output_ty, Role::View)
        {
            Some(arr_field) => format!("&raw mut (*out).{arr_field}"),
            None => String::from("out"),
        };
        writeln!(output, "    out_value: Option<core::ptr::NonNull<{out_rust}>>,")?;
        writeln!(output, ") -> bittensor_c::status::Status {{")?;
        writeln!(
            output,
            "    crate::support::status(unsafe {{ crate::support::decode_external(encoded, out_value, |b| crate::skip::skip_type_{raw_id}(b, bittensor_metadata::depth::Depth::ROOT), |b, out| crate::decode::decode_type_{raw_id}(b, bittensor_metadata::depth::Depth::ROOT, {target_expr})) }})"
        )?;
    } else {
        writeln!(output, ") -> bittensor_c::status::Status {{")?;
        writeln!(
            output,
            "    crate::support::status(unsafe {{ crate::support::decode_external_unit(encoded, |b| crate::skip::skip_type_{raw_id}(b, bittensor_metadata::depth::Depth::ROOT)) }})"
        )?;
    }
    writeln!(output, "}}\n")?;
    Ok(())
}

/// Starting nesting depth for parameter encoders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InitialDepth {
    /// Top-level runtime API or view function parameters (depth 0).
    Root,
    /// Pallet call parameters inside outer `RuntimeCall` -> pallet `Call` (depth 2).
    CallField,
}

/// Emits per-field encode statements inside a closure receiving `(ptr, sink)`.
fn emit_param_encodes(
    model: &Model<'_>,
    target: &Target<'_>,
    fields: &[ParamField],
    initial: InitialDepth,
    output: &mut String,
) -> Result<(), EmitError> {
    let depth_expr = match initial {
        InitialDepth::Root => "bittensor_metadata::depth::Depth::ROOT",
        InitialDepth::CallField => {
            writeln!(
                output,
                "        let field_depth = bittensor_metadata::depth::Depth::ROOT.descend().map_err(|_| crate::support::EncodeError::NestingTooDeep)?.descend().map_err(|_| crate::support::EncodeError::NestingTooDeep)?;"
            )?;
            "field_depth"
        }
    };
    for field in fields {
        let ident = c_emit::rust_field_ident(&field.name);
        if codecs::is_pointer_field(model, target, field.ty) {
            writeln!(output, "        let sub = (&raw const (*ptr).{ident}).read_unaligned();")?;
            writeln!(output, "        let sub_nn = crate::support::admit_child_ptr(sub, sink)?;")?;
            writeln!(
                output,
                "        crate::encode::encode_type_{}(sub_nn.as_ptr().cast_const(), {depth_expr}, sink)?;",
                field.ty.get()
            )?;
        } else {
            writeln!(
                output,
                "        crate::encode::encode_type_{}(&raw const (*ptr).{ident}, {depth_expr}, sink)?;",
                field.ty.get()
            )?;
        }
    }
    Ok(())
}

/// Maps `StorageHasher` to the compact discriminant accepted by `support::encode_hashed_key`.
const fn hasher_tag(hasher: StorageHasher) -> u8 {
    match hasher {
        StorageHasher::Blake2_128 => 0,
        StorageHasher::Blake2_256 => 1,
        StorageHasher::Blake2_128Concat => 2,
        StorageHasher::Twox128 => 3,
        StorageHasher::Twox256 => 4,
        StorageHasher::Twox64Concat => 5,
        StorageHasher::Identity => 6,
    }
}
