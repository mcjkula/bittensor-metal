//! Generates `interface/src/storage.rs`, `interface/src/storage/<pallet>.rs`,
//! `interface/src/constants.rs`, `interface/src/events.rs`, `interface/src/errors.rs`,
//! `interface/src/apis.rs`, `interface/src/views.rs`, and `interface/src/custom.rs`.

extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};
use core::fmt::Write as _;

use bittensor_metadata::decode::pallet::StorageHasher;
use bittensor_metadata::registry::TypeId;

use crate::model::Model;
use crate::model::operation::{Operation, OperationDefinition, Parameter};
use crate::names::{self, Case};
use crate::rust::File;
use crate::rust_emit::plan::{self, FieldPosition, LifetimeRef, Plan};
use crate::rust_emit::schema::Role;
use crate::rust_emit::{self, EmitError};

/// Emits storage, constants, events, errors, runtime APIs, view functions, and custom values.
pub(crate) fn emit(model: &Model<'_>, plan: &Plan, files: &mut Vec<File>) -> Result<(), EmitError> {
    emit_storage(model, plan, files)?;
    rust_emit::push_file(files, "interface/src/constants.rs", render_constants(model, plan)?)?;
    rust_emit::push_file(
        files,
        "interface/src/events.rs",
        render_pallet_decoders(model, plan, DecoderFamily::Event)?,
    )?;
    rust_emit::push_file(
        files,
        "interface/src/errors.rs",
        render_pallet_decoders(model, plan, DecoderFamily::Error)?,
    )?;
    rust_emit::push_file(files, "interface/src/apis.rs", render_apis(model, plan)?)?;
    rust_emit::push_file(files, "interface/src/views.rs", render_views(model, plan)?)?;
    rust_emit::push_file(files, "interface/src/custom.rs", render_custom(model, plan)?)?;
    Ok(())
}

/// Groups operations of one kind by namespace while preserving first-seen metadata order.
fn group_by_namespace<'model, 'metadata>(
    operations: &'model [Operation<'metadata>],
    predicate: fn(&OperationDefinition<'_>) -> bool,
) -> Vec<(&'metadata [u8], Vec<&'model Operation<'metadata>>)> {
    let mut order: Vec<&'metadata [u8]> = Vec::new();
    let mut groups: BTreeMap<&'metadata [u8], Vec<&'model Operation<'metadata>>> = BTreeMap::new();
    for operation in operations {
        if !predicate(&operation.definition) {
            continue;
        }
        if !groups.contains_key(operation.name.namespace) {
            order.push(operation.name.namespace);
        }
        groups.entry(operation.name.namespace).or_insert(Vec::new()).push(operation);
    }
    let mut result = Vec::with_capacity(order.len());
    for ns in order {
        if let Some(items) = groups.remove(ns) {
            result.push((ns, items));
        }
    }
    result
}

/// Emits `interface/src/storage.rs` and one `interface/src/storage/<pallet>.rs` per pallet.
fn emit_storage(model: &Model<'_>, plan: &Plan, files: &mut Vec<File>) -> Result<(), EmitError> {
    let grouped = group_by_namespace(&model.operations, |def| {
        matches!(
            def,
            OperationDefinition::Storage { parameters: _, output: _, prefix: _, hashers: _ }
        )
    });
    let mut root = String::new();
    writeln!(root, "//! Pallet storage key encoders and value decoders.\n")?;
    let mut used_mods = BTreeSet::new();
    for (pallet_bytes, entries) in grouped {
        let raw =
            names::identifier(pallet_bytes, Case::Snake).map_err(|_err| EmitError::Malformed)?;
        let mod_name = plan::unique_ident(&rust_emit::rust_ident(&raw), &mut used_mods);
        writeln!(root, "pub mod {mod_name};")?;
        let pallet_src = render_storage_pallet(model, plan, pallet_bytes, &entries)?;
        let path = format!("interface/src/storage/{}.rs", mod_name.trim_start_matches("r#"));
        rust_emit::push_file(files, &path, pallet_src)?;
    }
    rust_emit::push_file(files, "interface/src/storage.rs", root)?;
    Ok(())
}

/// Renders one `interface/src/storage/<pallet>.rs` file.
fn render_storage_pallet(
    model: &Model<'_>,
    plan: &Plan,
    pallet_bytes: &[u8],
    entries: &[&Operation<'_>],
) -> Result<String, EmitError> {
    let pallet_text = ascii_string(pallet_bytes);
    let mut output = String::new();
    writeln!(output, "//! Storage entries for pallet `{pallet_text}`.\n")?;
    let mut used_structs = BTreeSet::new();
    for operation in entries {
        let OperationDefinition::Storage { parameters, output: value_ty, prefix, hashers } =
            &operation.definition
        else {
            continue;
        };
        let raw = names::identifier(operation.name.operation, Case::Pascal)
            .map_err(|_err| EmitError::Malformed)?;
        let struct_name =
            plan::unique_pascal_ident(&rust_emit::rust_pascal_ident(&raw), &mut used_structs);
        let entry_text = ascii_string(operation.name.operation);
        emit_storage_entry(
            model,
            plan,
            &StorageEntrySpec {
                pallet_text: &pallet_text,
                entry_text: &entry_text,
                struct_name: &struct_name,
                prefix,
                hashers,
                parameters,
                value_ty: *value_ty,
            },
            &mut output,
        )?;
    }
    Ok(output)
}

/// Borrowed descriptor for emitting one storage entry.
struct StorageEntrySpec<'spec> {
    /// Upstream pallet name.
    pallet_text: &'spec str,
    /// Upstream storage entry name.
    entry_text: &'spec str,
    /// Generated `PascalCase` unit struct name.
    struct_name: &'spec str,
    /// 32-byte `Twox128(pallet) || Twox128(entry)` prefix.
    prefix: &'spec [u8; crate::model::STORAGE_PREFIX_BYTES],
    /// Per-key hashers in metadata order.
    hashers: &'spec [StorageHasher],
    /// Key parameters in metadata order (matching `hashers`).
    parameters: &'spec [Parameter<'spec>],
    /// Stored value `TypeId`.
    value_ty: TypeId,
}

/// Emits one storage entry struct with `PREFIX`, `key_len`, `encode_key_into`, and `decode_value`.
fn emit_storage_entry(
    model: &Model<'_>,
    plan: &Plan,
    spec: &StorageEntrySpec<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let prefix_arr = byte_array_literal(spec.prefix)?;
    let carried_keys = collect_carried_params(model, spec.parameters, "key")?;
    let param_sig = format_param_signature(model, plan, &carried_keys)?;
    let encode_params = if param_sig.is_empty() {
        String::from("out: &mut [u8]")
    } else {
        format!("{param_sig}, out: &mut [u8]")
    };
    let (decode_lt, view_ty) = decode_signature_types(model, plan, spec.value_ty)?;
    writeln!(output, "/// Storage entry `{}::{}`.", spec.pallet_text, spec.entry_text)?;
    writeln!(output, "pub struct {};\n", spec.struct_name)?;
    writeln!(output, "impl {} {{", spec.struct_name)?;
    writeln!(output, "    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).")?;
    writeln!(output, "    pub const PREFIX: [u8; 32] = {prefix_arr};\n")?;
    writeln!(output, "    /// Returns the encoded storage key byte length.")?;
    writeln!(
        output,
        "    pub fn key_len({param_sig}) -> Result<usize, crate::error::EncodeError> {{"
    )?;
    writeln!(output, "        crate::codec::measure(|sink| {{")?;
    emit_storage_key_body(model, plan, spec, &carried_keys, output)?;
    writeln!(output, "        }})")?;
    writeln!(output, "    }}\n")?;
    writeln!(output, "    /// Encodes the storage key into `out` and returns the bytes written.")?;
    writeln!(
        output,
        "    pub fn encode_key_into({encode_params}) -> Result<usize, crate::error::EncodeError> {{"
    )?;
    writeln!(output, "        crate::codec::publish(out, |sink| {{")?;
    emit_storage_key_body(model, plan, spec, &carried_keys, output)?;
    writeln!(output, "        }})")?;
    writeln!(output, "    }}\n")?;
    writeln!(output, "    /// Decodes a stored value from its SCALE wire bytes.")?;
    writeln!(
        output,
        "    pub fn decode_value{decode_lt}(encoded: {}[u8]) -> Result<{view_ty}, crate::error::DecodeError> {{",
        if decode_lt.is_empty() { "&" } else { "&'a " }
    )?;
    writeln!(
        output,
        "        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_{})",
        spec.value_ty.get()
    )?;
    writeln!(output, "    }}")?;
    writeln!(output, "}}\n")?;
    Ok(())
}

/// Emits the shared key-streaming closure body for `key_len` and `encode_key_into`.
fn emit_storage_key_body(
    model: &Model<'_>,
    plan: &Plan,
    spec: &StorageEntrySpec<'_>,
    carried_keys: &[(String, TypeId)],
    output: &mut String,
) -> Result<(), EmitError> {
    writeln!(output, "            sink.write_bytes(&Self::PREFIX)?;")?;
    let mut key_iter = carried_keys.iter();
    // reason: `hashers` and `parameters` have one entry per storage key component.
    for (&hasher, param) in spec.hashers.iter().zip(spec.parameters) {
        let tag = hasher_tag(hasher);
        if !model.type_carries_data(param.ty).map_err(|_err| EmitError::Malformed)? {
            writeln!(
                output,
                "            crate::codec::encode_hashed_key({tag}, sink, |_| Ok(()))?;"
            )?;
            continue;
        }
        let (key_ident, key_ty) = key_iter.next().ok_or(EmitError::Malformed)?;
        let value_ref = if plan.is_borrowed_pointer_field(model, *key_ty) {
            key_ident.clone()
        } else {
            format!("&{key_ident}")
        };
        writeln!(
            output,
            "            crate::codec::encode_hashed_key({tag}, sink, |part| crate::codec::encode::encode_type_{}({value_ref}, bittensor_metadata::depth::Depth::ROOT, part))?;",
            key_ty.get()
        )?;
    }
    writeln!(output, "            Ok(())")?;
    Ok(())
}

/// Disambiguation sets for embedded constant / custom-value functions and byte constants.
#[derive(Default)]
struct EmbeddedNames {
    /// Claimed snake-case decoder function names in the current module.
    functions: BTreeSet<String>,
    /// Claimed screaming-snake byte constant names in the current module.
    constants: BTreeSet<String>,
}

/// Descriptor for one metadata-embedded constant or custom value.
struct EmbeddedSpec<'spec> {
    /// Raw ASCII name bytes from metadata.
    raw_name: &'spec [u8],
    /// Decoded value `TypeId`.
    value_ty: TypeId,
    /// Embedded SCALE bytes.
    bytes: &'spec [u8],
    /// Leading indentation (`""` or `"    "`).
    indent: &'spec str,
}

/// Renders `interface/src/constants.rs`.
fn render_constants(model: &Model<'_>, plan: &Plan) -> Result<String, EmitError> {
    let grouped = group_by_namespace(&model.operations, |def| {
        matches!(def, OperationDefinition::Constant { output: _, value: _ })
    });
    let mut output = String::new();
    writeln!(output, "//! Typed pallet constants decoded from metadata-embedded SCALE bytes.\n")?;
    let mut used_mods = BTreeSet::new();
    for (pallet_bytes, entries) in grouped {
        let raw =
            names::identifier(pallet_bytes, Case::Snake).map_err(|_err| EmitError::Malformed)?;
        let mod_name = plan::unique_ident(&rust_emit::rust_ident(&raw), &mut used_mods);
        let pallet_text = ascii_string(pallet_bytes);
        writeln!(output, "/// Constants of pallet `{pallet_text}`.")?;
        writeln!(output, "pub mod {mod_name} {{")?;
        let mut used = EmbeddedNames::default();
        for operation in entries {
            let OperationDefinition::Constant { output: value_ty, value } = operation.definition
            else {
                continue;
            };
            let spec = EmbeddedSpec {
                raw_name: operation.name.operation,
                value_ty,
                bytes: value,
                indent: "    ",
            };
            emit_embedded_entry(model, plan, &spec, &mut used, &mut output)?;
        }
        writeln!(output, "}}\n")?;
    }
    Ok(output)
}

/// Renders `interface/src/custom.rs`.
fn render_custom(model: &Model<'_>, plan: &Plan) -> Result<String, EmitError> {
    let mut output = String::new();
    writeln!(output, "//! Typed metadata custom values.\n")?;
    let mut used = EmbeddedNames::default();
    for operation in &model.operations {
        let OperationDefinition::CustomValue { output: value_ty, value } = operation.definition
        else {
            continue;
        };
        let spec =
            EmbeddedSpec { raw_name: operation.name.operation, value_ty, bytes: value, indent: "" };
        emit_embedded_entry(model, plan, &spec, &mut used, &mut output)?;
    }
    Ok(output)
}

/// Emits one `<NAME>_BYTES` constant and `<name>()` decoder function.
fn emit_embedded_entry(
    model: &Model<'_>,
    plan: &Plan,
    spec: &EmbeddedSpec<'_>,
    used: &mut EmbeddedNames,
    output: &mut String,
) -> Result<(), EmitError> {
    let snake =
        names::identifier(spec.raw_name, Case::Snake).map_err(|_err| EmitError::Malformed)?;
    let upper =
        names::identifier(spec.raw_name, Case::Upper).map_err(|_err| EmitError::Malformed)?;
    let fn_name = plan::unique_ident(&rust_emit::rust_ident(&snake), &mut used.functions);
    let const_name = plan::unique_ident(&format!("{upper}_BYTES"), &mut used.constants);
    let literal = rust_emit::byte_slice_literal(spec.bytes)?;
    let view_ty = plan.type_expr(
        model,
        spec.value_ty,
        Role::View,
        LifetimeRef::Static,
        FieldPosition::TopLevel,
    )?;
    let label = ascii_string(spec.raw_name);
    let indent = spec.indent;
    writeln!(output, "{indent}/// Raw SCALE bytes of `{label}`.")?;
    writeln!(output, "{indent}pub const {const_name}: &[u8] = {literal};")?;
    writeln!(output, "{indent}/// Decodes `{label}`.")?;
    writeln!(
        output,
        "{indent}pub fn {fn_name}() -> Result<{view_ty}, crate::error::DecodeError> {{"
    )?;
    writeln!(
        output,
        "{indent}    crate::codec::decode_complete({const_name}, crate::codec::decode::decode_type_{})",
        spec.value_ty.get()
    )?;
    writeln!(output, "{indent}}}\n")?;
    Ok(())
}

/// Whether [`render_pallet_decoders`] renders `events.rs` or `errors.rs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DecoderFamily {
    /// Pallet event enums (`interface/src/events.rs`).
    Event,
    /// Pallet error enums (`interface/src/errors.rs`).
    Error,
}

/// Renders `interface/src/events.rs` or `interface/src/errors.rs`.
fn render_pallet_decoders(
    model: &Model<'_>,
    plan: &Plan,
    family: DecoderFamily,
) -> Result<String, EmitError> {
    let mut output = String::new();
    match family {
        DecoderFamily::Event => writeln!(output, "//! Per-pallet event decoders.\n")?,
        DecoderFamily::Error => writeln!(output, "//! Per-pallet error decoders.\n")?,
    }
    let mut used = BTreeSet::new();
    for operation in &model.operations {
        let value_ty = match (family, &operation.definition) {
            (DecoderFamily::Event, OperationDefinition::Event { output: ty })
            | (DecoderFamily::Error, OperationDefinition::PalletError { output: ty }) => *ty,
            _ => continue,
        };
        let raw = names::identifier(operation.name.namespace, Case::Snake)
            .map_err(|_err| EmitError::Malformed)?;
        let fn_name = plan::unique_ident(&rust_emit::rust_ident(&raw), &mut used);
        let (decode_lt, view_ty) = decode_signature_types(model, plan, value_ty)?;
        let pallet_text = ascii_string(operation.name.namespace);
        let kind_word = match family {
            DecoderFamily::Event => "event",
            DecoderFamily::Error => "error",
        };
        writeln!(output, "/// Decodes a `{pallet_text}` pallet {kind_word}.")?;
        writeln!(
            output,
            "pub fn {fn_name}{decode_lt}(encoded: {}[u8]) -> Result<{view_ty}, crate::error::DecodeError> {{",
            if decode_lt.is_empty() { "&" } else { "&'a " }
        )?;
        writeln!(
            output,
            "    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_{})",
            value_ty.get()
        )?;
        writeln!(output, "}}\n")?;
    }
    Ok(output)
}

/// Renders `interface/src/apis.rs`.
fn render_apis(model: &Model<'_>, plan: &Plan) -> Result<String, EmitError> {
    let grouped = group_by_namespace(&model.operations, |def| {
        matches!(def, OperationDefinition::RuntimeApi { parameters: _, output: _ })
    });
    let mut output = String::new();
    writeln!(output, "//! Runtime API input encoders and result decoders.\n")?;
    let mut used_mods = BTreeSet::new();
    for (api_bytes, methods) in grouped {
        let raw = names::identifier(api_bytes, Case::Snake).map_err(|_err| EmitError::Malformed)?;
        let mod_name = plan::unique_ident(&rust_emit::rust_ident(&raw), &mut used_mods);
        let api_text = ascii_string(api_bytes);
        writeln!(output, "/// Runtime API `{api_text}`.")?;
        writeln!(output, "pub mod {mod_name} {{")?;
        let mut used_structs = BTreeSet::new();
        for operation in methods {
            let OperationDefinition::RuntimeApi { parameters, output: value_ty } =
                &operation.definition
            else {
                continue;
            };
            let method_raw = names::identifier(operation.name.operation, Case::Pascal)
                .map_err(|_err| EmitError::Malformed)?;
            let struct_name = plan::unique_pascal_ident(
                &rust_emit::rust_pascal_ident(&method_raw),
                &mut used_structs,
            );
            emit_query_entry(
                model,
                plan,
                &QueryEntrySpec {
                    namespace_text: &api_text,
                    method_text: &ascii_string(operation.name.operation),
                    struct_name: &struct_name,
                    parameters,
                    value_ty: *value_ty,
                    query_id: None,
                },
                &mut output,
            )?;
        }
        writeln!(output, "}}\n")?;
    }
    Ok(output)
}

/// Renders `interface/src/views.rs`.
fn render_views(model: &Model<'_>, plan: &Plan) -> Result<String, EmitError> {
    let grouped = group_by_namespace(&model.operations, |def| {
        matches!(def, OperationDefinition::ViewFunction { parameters: _, output: _, query_id: _ })
    });
    let mut output = String::new();
    writeln!(output, "//! Pallet view function input encoders and result decoders.\n")?;
    let mut used_mods = BTreeSet::new();
    for (pallet_bytes, methods) in grouped {
        let raw =
            names::identifier(pallet_bytes, Case::Snake).map_err(|_err| EmitError::Malformed)?;
        let mod_name = plan::unique_ident(&rust_emit::rust_ident(&raw), &mut used_mods);
        let pallet_text = ascii_string(pallet_bytes);
        writeln!(output, "/// View functions of pallet `{pallet_text}`.")?;
        writeln!(output, "pub mod {mod_name} {{")?;
        let mut used_structs = BTreeSet::new();
        for operation in methods {
            let OperationDefinition::ViewFunction { parameters, output: value_ty, query_id } =
                &operation.definition
            else {
                continue;
            };
            let method_raw = names::identifier(operation.name.operation, Case::Pascal)
                .map_err(|_err| EmitError::Malformed)?;
            let struct_name = plan::unique_pascal_ident(
                &rust_emit::rust_pascal_ident(&method_raw),
                &mut used_structs,
            );
            emit_query_entry(
                model,
                plan,
                &QueryEntrySpec {
                    namespace_text: &pallet_text,
                    method_text: &ascii_string(operation.name.operation),
                    struct_name: &struct_name,
                    parameters,
                    value_ty: *value_ty,
                    query_id: Some(query_id),
                },
                &mut output,
            )?;
        }
        writeln!(output, "}}\n")?;
    }
    Ok(output)
}

/// Whether a query input prepends a static view-function query id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum QueryPrefix {
    /// Prepends `Self::QUERY_ID` before arguments.
    QueryId,
    /// No leading query id bytes.
    None,
}

/// Borrowed descriptor for emitting one runtime API method or pallet view function.
struct QueryEntrySpec<'spec> {
    /// Upstream trait or pallet name.
    namespace_text: &'spec str,
    /// Upstream method name.
    method_text: &'spec str,
    /// Generated `PascalCase` unit struct name.
    struct_name: &'spec str,
    /// Method input parameters.
    parameters: &'spec [Parameter<'spec>],
    /// Method return `TypeId`.
    value_ty: TypeId,
    /// Optional view-function query id bytes prepended to the encoded input.
    query_id: Option<&'spec [u8]>,
}

/// Emits one runtime API or view function struct with `input_len`, `encode_input_into`, and
/// `decode_output`.
fn emit_query_entry(
    model: &Model<'_>,
    plan: &Plan,
    spec: &QueryEntrySpec<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let carried = collect_carried_params(model, spec.parameters, "arg")?;
    let param_sig = format_param_signature(model, plan, &carried)?;
    let encode_params = if param_sig.is_empty() {
        String::from("out: &mut [u8]")
    } else {
        format!("{param_sig}, out: &mut [u8]")
    };
    let (decode_lt, view_ty) = decode_signature_types(model, plan, spec.value_ty)?;
    let prefix = if spec.query_id.is_some() { QueryPrefix::QueryId } else { QueryPrefix::None };
    writeln!(output, "    /// `{}::{}`.", spec.namespace_text, spec.method_text)?;
    writeln!(output, "    pub struct {};\n", spec.struct_name)?;
    writeln!(output, "    impl {} {{", spec.struct_name)?;
    if let Some(qid) = spec.query_id {
        let qid_lit = rust_emit::byte_slice_literal(qid)?;
        writeln!(
            output,
            "        /// View function query identifier prepended to encoded arguments."
        )?;
        writeln!(output, "        pub const QUERY_ID: &[u8] = {qid_lit};\n")?;
    } else {
        writeln!(output, "        /// Runtime API trait name.")?;
        writeln!(output, "        pub const API: &str = \"{}\";\n", spec.namespace_text)?;
        writeln!(output, "        /// Runtime API method name.")?;
        writeln!(output, "        pub const METHOD: &str = \"{}\";\n", spec.method_text)?;
    }
    writeln!(output, "        /// Returns the SCALE-encoded input byte length.")?;
    writeln!(
        output,
        "        pub fn input_len({param_sig}) -> Result<usize, crate::error::EncodeError> {{"
    )?;
    writeln!(output, "            crate::codec::measure(|sink| {{")?;
    emit_query_body(model, plan, prefix, &carried, output)?;
    writeln!(output, "            }})")?;
    writeln!(output, "        }}\n")?;
    writeln!(output, "        /// Encodes the input arguments into `out`.")?;
    writeln!(
        output,
        "        pub fn encode_input_into({encode_params}) -> Result<usize, crate::error::EncodeError> {{"
    )?;
    writeln!(output, "            crate::codec::publish(out, |sink| {{")?;
    emit_query_body(model, plan, prefix, &carried, output)?;
    writeln!(output, "            }})")?;
    writeln!(output, "        }}\n")?;
    writeln!(output, "        /// Decodes the result from SCALE wire bytes.")?;
    writeln!(
        output,
        "        pub fn decode_output{decode_lt}(encoded: {}[u8]) -> Result<{view_ty}, crate::error::DecodeError> {{",
        if decode_lt.is_empty() { "&" } else { "&'a " }
    )?;
    writeln!(
        output,
        "            crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_{})",
        spec.value_ty.get()
    )?;
    writeln!(output, "        }}")?;
    writeln!(output, "    }}\n")?;
    Ok(())
}

/// Emits the query input streaming body.
fn emit_query_body(
    model: &Model<'_>,
    plan: &Plan,
    prefix: QueryPrefix,
    carried: &[(String, TypeId)],
    output: &mut String,
) -> Result<(), EmitError> {
    if prefix == QueryPrefix::QueryId {
        writeln!(output, "                sink.write_bytes(Self::QUERY_ID)?;")?;
    } else if carried.is_empty() {
        writeln!(output, "                let _ = sink;")?;
    }
    for (ident, param_ty) in carried {
        let value_ref = if plan.is_borrowed_pointer_field(model, *param_ty) {
            ident.clone()
        } else {
            format!("&{ident}")
        };
        writeln!(
            output,
            "                crate::codec::encode::encode_type_{}({value_ref}, bittensor_metadata::depth::Depth::ROOT, sink)?;",
            param_ty.get()
        )?;
    }
    writeln!(output, "                Ok(())")?;
    Ok(())
}

/// Collects data-carrying parameters with unique escaped Rust parameter identifiers.
fn collect_carried_params(
    model: &Model<'_>,
    parameters: &[Parameter<'_>],
    fallback_prefix: &str,
) -> Result<Vec<(String, TypeId)>, EmitError> {
    let mut raw = Vec::new();
    for (index, param) in parameters.iter().enumerate() {
        if model.type_carries_data(param.ty).map_err(|_err| EmitError::Malformed)? {
            raw.push((index, param.name, param.ty));
        }
    }
    let count = raw.len();
    let mut used = BTreeSet::new();
    let _: bool = used.insert(String::from("out"));
    let mut output = Vec::with_capacity(count);
    for (position, name, ty) in raw {
        let base = match name {
            Some(bytes) => {
                let snake =
                    names::identifier(bytes, Case::Snake).map_err(|_err| EmitError::Malformed)?;
                rust_emit::rust_ident(&snake)
            }
            None if count == 1 => String::from(fallback_prefix),
            None => format!("{fallback_prefix}_{position}"),
        };
        let unique = plan::unique_ident(&base, &mut used);
        output.push((unique, ty));
    }
    Ok(output)
}

/// Formats `ident: Type, ...` parameter list using elided lifetimes.
fn format_param_signature(
    model: &Model<'_>,
    plan: &Plan,
    params: &[(String, TypeId)],
) -> Result<String, EmitError> {
    let mut output = String::new();
    for (index, (ident, ty)) in params.iter().enumerate() {
        if index != 0 {
            output.push_str(", ");
        }
        let ty_expr =
            plan.type_expr(model, *ty, Role::Input, LifetimeRef::Elided, FieldPosition::Field)?;
        write!(output, "{ident}: {ty_expr}")?;
    }
    Ok(output)
}

/// Returns `("<'a>", view_ty)` when `value_ty` borrows `'a` in `Role::View`, else `("", view_ty)`.
fn decode_signature_types(
    model: &Model<'_>,
    plan: &Plan,
    value_ty: TypeId,
) -> Result<(&'static str, String), EmitError> {
    let borrows = plan.needs_lifetime(model, value_ty, Role::View);
    let view_ty =
        plan.type_expr(model, value_ty, Role::View, LifetimeRef::Named, FieldPosition::TopLevel)?;
    let lt_decl = if borrows { "<'a>" } else { "" };
    Ok((lt_decl, view_ty))
}

/// Maps `StorageHasher` to its compact tag in `codec::encode_hashed_key`.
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

/// Formats a fixed byte array `[0x01, 0x02, ...]`.
fn byte_array_literal(bytes: &[u8]) -> Result<String, EmitError> {
    let mut output = String::with_capacity(bytes.len().saturating_mul(6).saturating_add(2));
    output.push('[');
    for (index, &byte) in bytes.iter().enumerate() {
        if index != 0 {
            output.push_str(", ");
        }
        write!(output, "0x{byte:02X}")?;
    }
    output.push(']');
    Ok(output)
}

/// Converts ASCII bytes to a `String`.
fn ascii_string(bytes: &[u8]) -> String {
    bytes.iter().copied().map(char::from).collect()
}
