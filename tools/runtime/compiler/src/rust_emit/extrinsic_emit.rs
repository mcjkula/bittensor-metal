//! Generates `interface/src/extensions.rs` and `interface/src/extrinsic.rs`:
//! unwrapped `TransactionExtensions`, per-extension encoders, bare/signed/raw-address extrinsic
//! encoders, zeroizing ed25519/sr25519/ecdsa signers, and static-dispatch `ExtrinsicCursor`.

extern crate alloc;

use alloc::collections::BTreeSet;
use core::fmt::Write as _;

use bittensor_metadata::registry::TypeId;

use crate::model::Model;
use crate::model::operation::{ImplicitVersion, OperationDefinition, SignedTags};
use crate::names::{self, Case};
use crate::rust::File;
use crate::rust_emit::plan::{self, FieldPosition, LifetimeRef, Plan};
use crate::rust_emit::schema::{self, Role};
use crate::rust_emit::{self, EmitError};

/// Lowered metadata for one transaction extension.
pub(crate) struct ExtensionPlan<'metadata> {
    /// Upstream metadata identifier (e.g. `b"CheckMortality"`).
    pub identifier: &'metadata [u8],
    /// Escaped Rust module name inside `extensions.rs` (e.g. `check_mortality`).
    pub module_name: String,
    /// Original explicit type id.
    pub explicit_ty: TypeId,
    /// Unwrapped explicit field info, when the explicit value carries data.
    pub explicit_input: Option<ExplicitField>,
    /// Implicit field info, when the caller supplies the implicit value.
    pub implicit_input: Option<ImplicitField>,
    /// Runtime-owned implicit version (`SPEC_VERSION` / `TRANSACTION_VERSION`), when applicable.
    pub implicit_version: Option<ImplicitVersion>,
}

const _: () = assert!(size_of::<ExtensionPlan<'_>>() <= 128, "one transaction extension plan");

/// Caller-supplied unwrapped explicit value for one transaction extension.
pub(crate) struct ExplicitField {
    /// Field name on `TransactionExtensions`.
    pub field_name: String,
    /// Unwrapped scale-info type id.
    pub ty: TypeId,
    /// Scale-info edges crossed while unwrapping extension wrappers.
    pub edges: u8,
}

/// Caller-supplied implicit value for one transaction extension.
pub(crate) struct ImplicitField {
    /// Field name on `TransactionExtensions`.
    pub field_name: String,
    /// Scale-info type id.
    pub ty: TypeId,
}

/// Whether one side of a transaction extension carries caller-supplied data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExtensionPayload {
    /// Extension side carries caller-supplied data.
    Present,
    /// Extension side is empty or runtime-bound.
    Empty,
}

/// Extracted wire header of the runtime extrinsic operation.
struct ExtrinsicHeader<'metadata> {
    /// Supported extrinsic versions.
    versions: &'metadata [u8],
    /// Address `TypeId`.
    address_ty: TypeId,
    /// Call `TypeId`.
    call_ty: TypeId,
    /// Signature `TypeId`.
    signature_ty: TypeId,
    /// `MultiAddress` and `MultiSignature` tags.
    tags: SignedTags,
}

/// Extracted extrinsic facts from `model`.
struct ExtrinsicFacts<'metadata> {
    /// Extrinsic wire header and tags.
    header: ExtrinsicHeader<'metadata>,
    /// Lowered transaction extensions in metadata order.
    extensions: Vec<ExtensionPlan<'metadata>>,
    /// Whether `TransactionExtensions` borrows `'a`.
    ext_needs_lt: bool,
    /// Whether `TransactionExtensions` can derive `Default`.
    ext_can_default: bool,
}

/// Descriptor for one signature scheme's signed extrinsic encoder.
struct SignatureVariant {
    /// Function suffix (`ed25519`, `sr25519`, `ecdsa`).
    name: &'static str,
    /// Fixed signature byte length (`64` or `65`).
    sig_len: usize,
    /// Index into `SIG_TAGS`.
    tag_index: usize,
    /// `bittensor_runtime::signed::MultiSignature` variant path.
    constructor: &'static str,
}

/// The three supported signature schemes in metadata tag order.
const SIGNATURE_VARIANTS: [SignatureVariant; 3] = [
    SignatureVariant {
        name: "ed25519",
        sig_len: 64,
        tag_index: 0,
        constructor: "MultiSignature::Ed25519",
    },
    SignatureVariant {
        name: "sr25519",
        sig_len: 64,
        tag_index: 1,
        constructor: "MultiSignature::Sr25519",
    },
    SignatureVariant {
        name: "ecdsa",
        sig_len: 65,
        tag_index: 2,
        constructor: "MultiSignature::Ecdsa",
    },
];

/// Collects lowered transaction extension plans (also queried by `codec_emit` for encode seeds).
pub(crate) fn collect_extensions<'metadata>(
    model: &Model<'metadata>,
) -> Result<Vec<ExtensionPlan<'metadata>>, EmitError> {
    let mut plans = Vec::new();
    let mut used_mods = BTreeSet::new();
    let mut used_fields = BTreeSet::new();
    for operation in &model.operations {
        let OperationDefinition::Extension { parameters, implicit_version } = &operation.definition
        else {
            continue;
        };
        let [explicit_param, implicit_param] = parameters.as_slice() else {
            return Err(EmitError::Malformed);
        };
        let snake = names::identifier(operation.name.operation, Case::Snake)
            .map_err(|_err| EmitError::Malformed)?;
        let module_name = plan::unique_ident(&rust_emit::rust_ident(&snake), &mut used_mods);
        let explicit_state =
            if model.type_carries_data(explicit_param.ty).map_err(|_err| EmitError::Malformed)? {
                ExtensionPayload::Present
            } else {
                ExtensionPayload::Empty
            };
        let implicit_state = if implicit_version.is_none()
            && model.type_carries_data(implicit_param.ty).map_err(|_err| EmitError::Malformed)?
        {
            ExtensionPayload::Present
        } else {
            ExtensionPayload::Empty
        };
        let (explicit_input, implicit_input) = resolve_ext_fields(
            model,
            &snake,
            explicit_param.ty,
            implicit_param.ty,
            explicit_state,
            implicit_state,
            &mut used_fields,
        )?;
        plans.push(ExtensionPlan {
            identifier: operation.name.operation,
            module_name,
            explicit_ty: explicit_param.ty,
            explicit_input,
            implicit_input,
            implicit_version: *implicit_version,
        });
    }
    Ok(plans)
}

/// Resolves flat field names on `TransactionExtensions` for one extension.
fn resolve_ext_fields(
    model: &Model<'_>,
    ext_snake: &str,
    explicit_ty: TypeId,
    implicit_ty: TypeId,
    explicit_state: ExtensionPayload,
    implicit_state: ExtensionPayload,
    used_fields: &mut BTreeSet<String>,
) -> Result<(Option<ExplicitField>, Option<ImplicitField>), EmitError> {
    match (explicit_state, implicit_state) {
        (ExtensionPayload::Empty, ExtensionPayload::Empty) => Ok((None, None)),
        (ExtensionPayload::Present, ExtensionPayload::Empty) => {
            let unwrapped = schema::unwrap_extension_explicit(model, explicit_ty)?;
            let field_name = plan::unique_ident(&rust_emit::rust_ident(ext_snake), used_fields);
            Ok((Some(ExplicitField { field_name, ty: unwrapped.ty, edges: unwrapped.edges }), None))
        }
        (ExtensionPayload::Empty, ExtensionPayload::Present) => {
            let field_name = plan::unique_ident(&rust_emit::rust_ident(ext_snake), used_fields);
            Ok((None, Some(ImplicitField { field_name, ty: implicit_ty })))
        }
        (ExtensionPayload::Present, ExtensionPayload::Present) => {
            let unwrapped = schema::unwrap_extension_explicit(model, explicit_ty)?;
            let (exp_base, imp_base) = match unwrapped.field_name {
                Some(inner_bytes) => {
                    let inner_snake = names::identifier(inner_bytes, Case::Snake)
                        .map_err(|_err| EmitError::Malformed)?;
                    (format!("{ext_snake}_{inner_snake}"), String::from(ext_snake))
                }
                None => (String::from(ext_snake), format!("{ext_snake}_implicit")),
            };
            let exp_field = plan::unique_ident(&rust_emit::rust_ident(&exp_base), used_fields);
            let imp_field = plan::unique_ident(&rust_emit::rust_ident(&imp_base), used_fields);
            Ok((
                Some(ExplicitField {
                    field_name: exp_field,
                    ty: unwrapped.ty,
                    edges: unwrapped.edges,
                }),
                Some(ImplicitField { field_name: imp_field, ty: implicit_ty }),
            ))
        }
    }
}

/// Emits `interface/src/extensions.rs` and `interface/src/extrinsic.rs`.
pub(crate) fn emit(model: &Model<'_>, plan: &Plan, files: &mut Vec<File>) -> Result<(), EmitError> {
    let facts = extract_facts(model, plan)?;
    let extensions_src = render_extensions(model, plan, &facts)?;
    let extrinsic_src = render_extrinsic(model, plan, &facts)?;
    rust_emit::push_file(files, "interface/src/extensions.rs", extensions_src)?;
    rust_emit::push_file(files, "interface/src/extrinsic.rs", extrinsic_src)?;
    Ok(())
}

/// Extracts [`ExtrinsicFacts`] from `model`.
fn extract_facts<'metadata>(
    model: &Model<'metadata>,
    plan: &Plan,
) -> Result<ExtrinsicFacts<'metadata>, EmitError> {
    let extensions = collect_extensions(model)?;
    let mut found: Option<ExtrinsicHeader<'metadata>> = None;
    for operation in &model.operations {
        if let OperationDefinition::Extrinsic { supported_versions, parameters, tags } =
            &operation.definition
        {
            let [address, call, signature] = parameters.as_slice() else {
                return Err(EmitError::Malformed);
            };
            found = Some(ExtrinsicHeader {
                versions: supported_versions,
                address_ty: address.ty,
                call_ty: call.ty,
                signature_ty: signature.ty,
                tags: *tags,
            });
        }
    }
    let header = found.unwrap_or(ExtrinsicHeader {
        versions: &[4_u8],
        address_ty: model.outer_call,
        call_ty: model.outer_call,
        signature_ty: model.outer_call,
        tags: SignedTags { address: 0, raw_address: None, signatures: [0, 1, 2] },
    });
    let mut ext_needs_lt = false;
    let mut ext_can_default = true;
    for ext in &extensions {
        if let Some(exp) = &ext.explicit_input {
            update_ext_traits(model, plan, exp.ty, &mut ext_needs_lt, &mut ext_can_default);
        }
        if let Some(imp) = &ext.implicit_input {
            update_ext_traits(model, plan, imp.ty, &mut ext_needs_lt, &mut ext_can_default);
        }
    }
    Ok(ExtrinsicFacts { header, extensions, ext_needs_lt, ext_can_default })
}

/// Updates `TransactionExtensions` lifetime and `Default` flags for one field type `ty`.
fn update_ext_traits(
    model: &Model<'_>,
    plan: &Plan,
    ty: TypeId,
    needs_lt: &mut bool,
    can_default: &mut bool,
) {
    if plan.needs_lifetime(model, ty, Role::Input) {
        *needs_lt = true;
    }
    if !plan.implements_default(model, ty, Role::Input) || plan.is_borrowed_pointer_field(model, ty)
    {
        *can_default = false;
    }
}

/// Renders `interface/src/extensions.rs`.
fn render_extensions(
    model: &Model<'_>,
    plan: &Plan,
    facts: &ExtrinsicFacts<'_>,
) -> Result<String, EmitError> {
    let mut output = String::new();
    writeln!(
        output,
        "//! Unwrapped [`TransactionExtensions`] and individual transaction extension encoders.\n"
    )?;
    emit_transaction_extensions_struct(model, plan, facts, &mut output)?;
    for ext in &facts.extensions {
        emit_extension_module(model, plan, ext, &mut output)?;
    }
    Ok(output)
}

/// Emits `TransactionExtensions` struct and its explicit/implicit length & encode methods.
fn emit_transaction_extensions_struct(
    model: &Model<'_>,
    plan: &Plan,
    facts: &ExtrinsicFacts<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let lt_decl = if facts.ext_needs_lt { "<'a>" } else { "" };
    let derives = if facts.ext_can_default {
        "#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]"
    } else {
        "#[derive(Debug, Clone, Copy, PartialEq, Eq)]"
    };
    writeln!(output, "/// Caller-supplied transaction extension values in metadata order.")?;
    writeln!(output, "{derives}")?;
    writeln!(output, "pub struct TransactionExtensions{lt_decl} {{")?;
    for ext in &facts.extensions {
        if let Some(exp) = &ext.explicit_input {
            let ty_expr = plan.type_expr(
                model,
                exp.ty,
                Role::Input,
                LifetimeRef::Named,
                FieldPosition::Field,
            )?;
            writeln!(output, "    pub {}: {ty_expr},", exp.field_name)?;
        }
        if let Some(imp) = &ext.implicit_input {
            let ty_expr = plan.type_expr(
                model,
                imp.ty,
                Role::Input,
                LifetimeRef::Named,
                FieldPosition::Field,
            )?;
            writeln!(output, "    pub {}: {ty_expr},", imp.field_name)?;
        }
    }
    writeln!(output, "}}\n")?;
    writeln!(output, "impl{lt_decl} TransactionExtensions{lt_decl} {{")?;
    emit_ext_sink_method(model, plan, facts, SinkPart::Explicit, output)?;
    emit_ext_sink_method(model, plan, facts, SinkPart::Implicit, output)?;
    writeln!(output, "    /// Returns the SCALE-encoded length of all explicit extension values.")?;
    writeln!(
        output,
        "    pub fn explicit_len(&self) -> Result<usize, crate::error::EncodeError> {{"
    )?;
    writeln!(output, "        crate::codec::measure(|sink| self.encode_explicit_sink(sink))")?;
    writeln!(output, "    }}\n")?;
    writeln!(output, "    /// Returns the SCALE-encoded length of all implicit extension values.")?;
    writeln!(
        output,
        "    pub fn implicit_len(&self) -> Result<usize, crate::error::EncodeError> {{"
    )?;
    writeln!(output, "        crate::codec::measure(|sink| self.encode_implicit_sink(sink))")?;
    writeln!(output, "    }}\n")?;
    writeln!(output, "    /// Encodes all explicit extension values into `out`.")?;
    writeln!(
        output,
        "    pub fn encode_explicit_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {{"
    )?;
    writeln!(output, "        crate::codec::publish(out, |sink| self.encode_explicit_sink(sink))")?;
    writeln!(output, "    }}\n")?;
    writeln!(output, "    /// Encodes all implicit extension values into `out`.")?;
    writeln!(
        output,
        "    pub fn encode_implicit_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {{"
    )?;
    writeln!(output, "        crate::codec::publish(out, |sink| self.encode_implicit_sink(sink))")?;
    writeln!(output, "    }}")?;
    writeln!(output, "}}\n")?;
    Ok(())
}

/// Which half of `TransactionExtensions` is being streamed into a sink.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SinkPart {
    /// Explicit extension values carried inside the extrinsic body.
    Explicit,
    /// Implicit extension values carried inside the signing payload.
    Implicit,
}

/// Emits `encode_explicit_sink` or `encode_implicit_sink` on `TransactionExtensions`.
fn emit_ext_sink_method(
    model: &Model<'_>,
    plan: &Plan,
    facts: &ExtrinsicFacts<'_>,
    part: SinkPart,
    output: &mut String,
) -> Result<(), EmitError> {
    let fn_name = match part {
        SinkPart::Explicit => "encode_explicit_sink",
        SinkPart::Implicit => "encode_implicit_sink",
    };
    writeln!(
        output,
        "    pub(crate) fn {fn_name}(&self, sink: &mut crate::codec::Sink<'_>) -> Result<(), crate::error::EncodeError> {{"
    )?;
    writeln!(output, "        let _ = sink;")?;
    for ext in &facts.extensions {
        match part {
            SinkPart::Explicit => emit_explicit_sink_step(model, plan, ext, output)?,
            SinkPart::Implicit => emit_implicit_sink_step(model, plan, ext, output)?,
        }
    }
    writeln!(output, "        Ok(())")?;
    writeln!(output, "    }}\n")?;
    Ok(())
}

/// Emits one explicit extension field encode statement inside `encode_explicit_sink`.
fn emit_explicit_sink_step(
    model: &Model<'_>,
    plan: &Plan,
    ext: &ExtensionPlan<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let Some(exp) = &ext.explicit_input else { return Ok(()) };
    let value_ref = if plan.is_borrowed_pointer_field(model, exp.ty) {
        format!("self.{}", exp.field_name)
    } else {
        format!("&self.{}", exp.field_name)
    };
    writeln!(
        output,
        "        let depth = bittensor_metadata::depth::Depth::try_from_level({}).map_err(|_| crate::error::EncodeError::NestingTooDeep)?;",
        exp.edges
    )?;
    writeln!(
        output,
        "        crate::codec::encode::encode_type_{}({value_ref}, depth, sink)?;",
        exp.ty.get()
    )?;
    Ok(())
}

/// Emits one implicit extension encode statement inside `encode_implicit_sink`.
fn emit_implicit_sink_step(
    model: &Model<'_>,
    plan: &Plan,
    ext: &ExtensionPlan<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    if let Some(version) = ext.implicit_version {
        let constant = match version {
            ImplicitVersion::SpecVersion => "crate::runtime::SPEC_VERSION",
            ImplicitVersion::TransactionVersion => "crate::runtime::TRANSACTION_VERSION",
        };
        writeln!(output, "        sink.write_bytes(&{constant}.to_le_bytes())?;")?;
        return Ok(());
    }
    let Some(imp) = &ext.implicit_input else { return Ok(()) };
    let value_ref = if plan.is_borrowed_pointer_field(model, imp.ty) {
        format!("self.{}", imp.field_name)
    } else {
        format!("&self.{}", imp.field_name)
    };
    writeln!(
        output,
        "        crate::codec::encode::encode_type_{}({value_ref}, bittensor_metadata::depth::Depth::ROOT, sink)?;",
        imp.ty.get()
    )?;
    Ok(())
}

/// Emits one individual extension submodule inside `interface/src/extensions.rs`.
fn emit_extension_module(
    model: &Model<'_>,
    plan: &Plan,
    ext: &ExtensionPlan<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let ident_text: String = ext.identifier.iter().copied().map(char::from).collect();
    writeln!(output, "/// Transaction extension `{ident_text}`.")?;
    writeln!(output, "pub mod {} {{", ext.module_name)?;
    writeln!(output, "    /// Metadata identifier of this extension.")?;
    writeln!(output, "    pub const IDENTIFIER: &str = \"{ident_text}\";\n")?;
    match &ext.explicit_input {
        None => {
            writeln!(output, "    /// Encodes the empty explicit value (writes zero bytes).")?;
            writeln!(
                output,
                "    pub fn encode_explicit_into(_out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {{"
            )?;
            writeln!(output, "        Ok(0)")?;
            writeln!(output, "    }}\n")?;
        }
        Some(exp) => {
            let ty_expr = plan.type_expr(
                model,
                exp.ty,
                Role::Input,
                LifetimeRef::Elided,
                FieldPosition::Field,
            )?;
            let value_ref =
                if plan.is_borrowed_pointer_field(model, exp.ty) { "value" } else { "&value" };
            writeln!(output, "    /// Encodes the explicit value of `{ident_text}` into `out`.")?;
            writeln!(
                output,
                "    pub fn encode_explicit_into(value: {ty_expr}, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {{"
            )?;
            writeln!(
                output,
                "        let depth = bittensor_metadata::depth::Depth::try_from_level({}).map_err(|_| crate::error::EncodeError::NestingTooDeep)?;",
                exp.edges
            )?;
            writeln!(
                output,
                "        crate::codec::publish(out, |sink| crate::codec::encode::encode_type_{}({value_ref}, depth, sink))",
                exp.ty.get()
            )?;
            writeln!(output, "    }}\n")?;
        }
    }
    emit_extension_implicit_fn(model, plan, ext, &ident_text, output)?;
    writeln!(output, "}}\n")?;
    Ok(())
}

/// Emits `encode_implicit_into` for one extension submodule.
fn emit_extension_implicit_fn(
    model: &Model<'_>,
    plan: &Plan,
    ext: &ExtensionPlan<'_>,
    ident_text: &str,
    output: &mut String,
) -> Result<(), EmitError> {
    if let Some(version) = ext.implicit_version {
        let constant = match version {
            ImplicitVersion::SpecVersion => "crate::runtime::SPEC_VERSION",
            ImplicitVersion::TransactionVersion => "crate::runtime::TRANSACTION_VERSION",
        };
        writeln!(output, "    /// Runtime-bound implicit version bytes.")?;
        writeln!(output, "    pub const IMPLICIT: [u8; 4] = {constant}.to_le_bytes();\n")?;
        writeln!(output, "    /// Encodes the runtime-bound implicit version into `out`.")?;
        writeln!(
            output,
            "    pub fn encode_implicit_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {{"
        )?;
        writeln!(output, "        crate::codec::publish(out, |sink| sink.write_bytes(&IMPLICIT))")?;
        writeln!(output, "    }}")?;
        return Ok(());
    }
    match &ext.implicit_input {
        None => {
            writeln!(output, "    /// Encodes the empty implicit value (writes zero bytes).")?;
            writeln!(
                output,
                "    pub fn encode_implicit_into(_out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {{"
            )?;
            writeln!(output, "        Ok(0)")?;
            writeln!(output, "    }}")?;
        }
        Some(imp) => {
            let ty_expr = plan.type_expr(
                model,
                imp.ty,
                Role::Input,
                LifetimeRef::Elided,
                FieldPosition::Field,
            )?;
            let value_ref = if plan.is_borrowed_pointer_field(model, imp.ty) {
                "implicit"
            } else {
                "&implicit"
            };
            writeln!(output, "    /// Encodes the implicit value of `{ident_text}` into `out`.")?;
            writeln!(
                output,
                "    pub fn encode_implicit_into(implicit: {ty_expr}, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {{"
            )?;
            writeln!(
                output,
                "        crate::codec::publish(out, |sink| crate::codec::encode::encode_type_{}({value_ref}, bittensor_metadata::depth::Depth::ROOT, sink))",
                imp.ty.get()
            )?;
            writeln!(output, "    }}")?;
        }
    }
    Ok(())
}

/// Renders `interface/src/extrinsic.rs`.
fn render_extrinsic(
    model: &Model<'_>,
    plan: &Plan,
    facts: &ExtrinsicFacts<'_>,
) -> Result<String, EmitError> {
    let ext_ty = if facts.ext_needs_lt {
        "crate::extensions::TransactionExtensions<'_>"
    } else {
        "crate::extensions::TransactionExtensions"
    };
    let call_ty = if plan.needs_lifetime(model, plan.outer_call(), Role::Input) {
        "crate::calls::RuntimeCall<'_>"
    } else {
        "crate::calls::RuntimeCall"
    };
    let mut output = String::new();
    emit_extrinsic_preamble(facts, &mut output)?;
    emit_bare_encoder(call_ty, facts, &mut output)?;
    emit_signed_frame_helpers(ext_ty, call_ty, facts, &mut output)?;
    emit_signed_scheme_encoders(ext_ty, call_ty, facts, &mut output)?;
    emit_sign_with_helper(ext_ty, call_ty, facts, &mut output)?;
    emit_scheme_signers(ext_ty, call_ty, &mut output)?;
    emit_extrinsic_cursor_types(&mut output)?;
    emit_extrinsic_decode_fn(facts, &mut output)?;
    emit_extrinsic_cursor_iterator(facts, &mut output)?;
    Ok(output)
}

/// Emits imports and runtime extrinsic wire constants.
fn emit_extrinsic_preamble(
    facts: &ExtrinsicFacts<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let versions_lit = rust_emit::byte_slice_literal(facts.header.versions)?;
    writeln!(
        output,
        "//! Bare and signed extrinsic encoders, zeroizing signers, and static-dispatch cursor.\n"
    )?;
    writeln!(output, "use bittensor_crypto::ed25519;")?;
    writeln!(output, "use bittensor_crypto::hash::{{self, blake2b::Blake2b}};")?;
    writeln!(output, "use bittensor_crypto::secp256k1::{{self, ecdsa}};")?;
    writeln!(output, "use bittensor_crypto::sr25519;")?;
    writeln!(output, "use bittensor_crypto::ss58;")?;
    writeln!(output, "use bittensor_metadata::depth::Depth;")?;
    writeln!(output, "use bittensor_runtime::extrinsic::{{self, SigningScheme}};")?;
    writeln!(output, "use bittensor_runtime::message;")?;
    writeln!(output, "use bittensor_runtime::sign;")?;
    writeln!(
        output,
        "use bittensor_runtime::signed::{{self, Address, AddressSigner, MultiSignature}};"
    )?;
    writeln!(output, "use bittensor_scale::{{compact, sequence}};")?;
    writeln!(output, "use zeroize::Zeroizing;\n")?;
    writeln!(output, "use crate::codec::Sink;")?;
    writeln!(output, "use crate::error::{{DecodeError, EncodeError, SignError}};\n")?;
    writeln!(output, "const VERSION_MASK: u8 = 0x3F;")?;
    writeln!(output, "const KIND_MASK: u8 = 0xC0;")?;
    writeln!(output, "const BARE: u8 = 0x00;")?;
    writeln!(output, "const GENERAL: u8 = 0x40;")?;
    writeln!(output, "const SIGNED: u8 = 0x80;")?;
    writeln!(output, "const SIGNED_VERSION: u8 = 4;")?;
    writeln!(output, "const VERSION_5: u8 = 5;")?;
    writeln!(output, "const GENERAL_EXT_VERSION: u8 = 0;")?;
    writeln!(output, "const SUPPORTED_VERSIONS: &[u8] = {versions_lit};")?;
    writeln!(output, "const EXTENSION_COUNT: usize = {};", facts.extensions.len())?;
    writeln!(output, "const ADDRESS_TAG: u8 = {};", facts.header.tags.address)?;
    if let Some(raw_tag) = facts.header.tags.raw_address {
        writeln!(output, "const RAW_ADDRESS_TAG: u8 = {raw_tag};")?;
    }
    writeln!(
        output,
        "const SIG_TAGS: [u8; 3] = [{}, {}, {}];\n",
        facts.header.tags.signatures[0],
        facts.header.tags.signatures[1],
        facts.header.tags.signatures[2]
    )?;
    Ok(())
}

/// Emits `encode_bare`.
fn emit_bare_encoder(
    call_ty: &str,
    facts: &ExtrinsicFacts<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let call_id = facts.header.call_ty.get();
    writeln!(
        output,
        "/// Encodes a bare (unsigned) extrinsic carrying `call` into `out`.\n\
         pub fn encode_bare(call: &{call_ty}, out: &mut [u8]) -> Result<usize, EncodeError> {{\n\
         \x20   let version = if SUPPORTED_VERSIONS.contains(&SIGNED_VERSION) {{\n\
         \x20       SIGNED_VERSION\n\
         \x20   }} else if SUPPORTED_VERSIONS.contains(&VERSION_5) {{\n\
         \x20       VERSION_5\n\
         \x20   }} else {{\n\
         \x20       return Err(EncodeError::InvalidValue);\n\
         \x20   }};\n\
         \x20   let call_len = crate::codec::measure(|sink| crate::codec::encode::encode_type_{call_id}(call, Depth::ROOT, sink))?;\n\
         \x20   let inner_len = 1_usize.checked_add(call_len).ok_or(EncodeError::LengthOverflow)?;\n\
         \x20   let inner_u32 = u32::try_from(inner_len).map_err(|_| EncodeError::LengthOverflow)?;\n\
         \x20   let required = compact::byte_len(u128::from(inner_u32))\n\
         \x20       .checked_add(inner_len)\n\
         \x20       .ok_or(EncodeError::LengthOverflow)?;\n\
         \x20   let target = out.get_mut(..required).ok_or(EncodeError::OutputTooSmall {{ required }})?;\n\
         \x20   let mut sink = Sink::write(target);\n\
         \x20   sink.write_compact(u128::from(inner_u32))?;\n\
         \x20   sink.write_byte(version)?;\n\
         \x20   crate::codec::encode::encode_type_{call_id}(call, Depth::ROOT, &mut sink)?;\n\
         \x20   Ok(required)\n\
         }}\n"
    )?;
    Ok(())
}

/// Emits internal `write_signed_frame` and `encode_signed_with_signer`.
fn emit_signed_frame_helpers(
    ext_ty: &str,
    call_ty: &str,
    facts: &ExtrinsicFacts<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let call_id = facts.header.call_ty.get();
    writeln!(
        output,
        "fn write_signed_frame(\n\
         \x20   signer: &AddressSigner<'_>,\n\
         \x20   extensions: &{ext_ty},\n\
         \x20   ext_len: usize,\n\
         \x20   call: &{call_ty},\n\
         \x20   call_len: usize,\n\
         \x20   out: &mut [u8],\n\
         ) -> Result<usize, EncodeError> {{\n\
         \x20   if !SUPPORTED_VERSIONS.contains(&SIGNED_VERSION) {{\n\
         \x20       return Err(EncodeError::InvalidValue);\n\
         \x20   }}\n\
         \x20   let addr_len = signer.address.encoded_len().ok_or(EncodeError::LengthOverflow)?;\n\
         \x20   let sig_len = 1_usize\n\
         \x20       .checked_add(signer.signature.bytes().len())\n\
         \x20       .ok_or(EncodeError::LengthOverflow)?;\n\
         \x20   let inner_len = 1_usize\n\
         \x20       .checked_add(addr_len)\n\
         \x20       .and_then(|v| v.checked_add(sig_len))\n\
         \x20       .and_then(|v| v.checked_add(ext_len))\n\
         \x20       .and_then(|v| v.checked_add(call_len))\n\
         \x20       .ok_or(EncodeError::LengthOverflow)?;\n\
         \x20   let inner_u32 = u32::try_from(inner_len).map_err(|_| EncodeError::LengthOverflow)?;\n\
         \x20   let required = compact::byte_len(u128::from(inner_u32))\n\
         \x20       .checked_add(inner_len)\n\
         \x20       .ok_or(EncodeError::LengthOverflow)?;\n\
         \x20   let target = out.get_mut(..required).ok_or(EncodeError::OutputTooSmall {{ required }})?;\n\
         \x20   let mut sink = Sink::write(target);\n\
         \x20   sink.write_compact(u128::from(inner_u32))?;\n\
         \x20   sink.write_byte(SIGNED | SIGNED_VERSION)?;\n\
         \x20   sink.write_byte(signer.address_tag)?;\n\
         \x20   match signer.address {{\n\
         \x20       Address::Id(id) => sink.write_bytes(id)?,\n\
         \x20       Address::Raw(raw) => {{\n\
         \x20           let raw_u32 = u32::try_from(raw.len()).map_err(|_| EncodeError::LengthOverflow)?;\n\
         \x20           sink.write_compact(u128::from(raw_u32))?;\n\
         \x20           sink.write_bytes(raw)?;\n\
         \x20       }}\n\
         \x20   }}\n\
         \x20   sink.write_byte(signer.signature_tag)?;\n\
         \x20   sink.write_bytes(signer.signature.bytes())?;\n\
         \x20   extensions.encode_explicit_sink(&mut sink)?;\n\
         \x20   crate::codec::encode::encode_type_{call_id}(call, Depth::ROOT, &mut sink)?;\n\
         \x20   Ok(required)\n\
         }}\n\n\
         fn encode_signed_with_signer(\n\
         \x20   signer: &AddressSigner<'_>,\n\
         \x20   extensions: &{ext_ty},\n\
         \x20   call: &{call_ty},\n\
         \x20   out: &mut [u8],\n\
         ) -> Result<usize, EncodeError> {{\n\
         \x20   let ext_len = extensions.explicit_len()?;\n\
         \x20   let call_len = crate::codec::measure(|sink| crate::codec::encode::encode_type_{call_id}(call, Depth::ROOT, sink))?;\n\
         \x20   write_signed_frame(signer, extensions, ext_len, call, call_len, out)\n\
         }}\n"
    )?;
    Ok(())
}

/// Emits `encode_signed_*` and conditional `encode_signed_raw_address_*` functions.
fn emit_signed_scheme_encoders(
    ext_ty: &str,
    call_ty: &str,
    facts: &ExtrinsicFacts<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    for variant in &SIGNATURE_VARIANTS {
        writeln!(
            output,
            "/// Encodes a signed extrinsic using a `{}` signature and `MultiAddress::Id`.\n\
             pub fn encode_signed_{}(\n\
             \x20   extensions: &{ext_ty},\n\
             \x20   account: &[u8; 32],\n\
             \x20   signature: &[u8; {}],\n\
             \x20   call: &{call_ty},\n\
             \x20   out: &mut [u8],\n\
             ) -> Result<usize, EncodeError> {{\n\
             \x20   let signer = AddressSigner {{\n\
             \x20       address_tag: ADDRESS_TAG,\n\
             \x20       address: Address::Id(account),\n\
             \x20       signature_tag: SIG_TAGS[{}],\n\
             \x20       signature: {}(signature),\n\
             \x20   }};\n\
             \x20   encode_signed_with_signer(&signer, extensions, call, out)\n\
             }}\n",
            variant.name, variant.name, variant.sig_len, variant.tag_index, variant.constructor
        )?;
    }
    if facts.header.tags.raw_address.is_none() {
        return Ok(());
    }
    for variant in &SIGNATURE_VARIANTS {
        writeln!(
            output,
            "/// Encodes a signed extrinsic using a `{}` signature and `MultiAddress::Raw`.\n\
             pub fn encode_signed_raw_address_{}(\n\
             \x20   extensions: &{ext_ty},\n\
             \x20   raw_address: &[u8],\n\
             \x20   signature: &[u8; {}],\n\
             \x20   call: &{call_ty},\n\
             \x20   out: &mut [u8],\n\
             ) -> Result<usize, EncodeError> {{\n\
             \x20   let signer = AddressSigner {{\n\
             \x20       address_tag: RAW_ADDRESS_TAG,\n\
             \x20       address: Address::Raw(raw_address),\n\
             \x20       signature_tag: SIG_TAGS[{}],\n\
             \x20       signature: {}(signature),\n\
             \x20   }};\n\
             \x20   encode_signed_with_signer(&signer, extensions, call, out)\n\
             }}\n",
            variant.name, variant.name, variant.sig_len, variant.tag_index, variant.constructor
        )?;
    }
    Ok(())
}

/// Emits internal `sign_with` zeroizing payload builder and frame writer.
fn emit_sign_with_helper(
    ext_ty: &str,
    call_ty: &str,
    facts: &ExtrinsicFacts<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let call_id = facts.header.call_ty.get();
    writeln!(
        output,
        "fn sign_with<\n\
         \x20   const N: usize,\n\
         \x20   F: FnOnce(&[u8], &mut [u8; ss58::ACCOUNT_ID_BYTES], &mut [u8; N]) -> Result<(), SignError>,\n\
         >(\n\
         \x20   extensions: &{ext_ty},\n\
         \x20   call: &{call_ty},\n\
         \x20   scheme: SigningScheme,\n\
         \x20   sig_tag: u8,\n\
         \x20   sign_msg: F,\n\
         \x20   to_sig: for<'b> fn(&'b [u8; N]) -> MultiSignature<'b>,\n\
         \x20   out: &mut [u8],\n\
         ) -> Result<usize, SignError> {{\n\
         \x20   if !SUPPORTED_VERSIONS.contains(&SIGNED_VERSION) {{\n\
         \x20       return Err(SignError::Encode(EncodeError::InvalidValue));\n\
         \x20   }}\n\
         \x20   let call_len = crate::codec::measure(|sink| crate::codec::encode::encode_type_{call_id}(call, Depth::ROOT, sink))?;\n\
         \x20   let ext_len = extensions.explicit_len()?;\n\
         \x20   let imp_len = extensions.implicit_len()?;\n\
         \x20   let payload_len = message::payload_len(call_len, ext_len, imp_len).ok_or(EncodeError::LengthOverflow)?;\n\
         \x20   let required = signed::encoded_len(scheme, ext_len, call_len).ok_or(EncodeError::LengthOverflow)?;\n\
         \x20   if out.len() < required {{\n\
         \x20       return Err(SignError::Encode(EncodeError::OutputTooSmall {{ required }}));\n\
         \x20   }}\n\
         \x20   let mut direct = Zeroizing::new([0_u8; extrinsic::MAX_SIGNING_MESSAGE_BYTES]);\n\
         \x20   let mut digest = Zeroizing::new([0_u8; hash::BLAKE2_256_BYTES]);\n\
         \x20   let signing_msg: &[u8] = if message::is_direct(payload_len) {{\n\
         \x20       let slot = direct.get_mut(..payload_len).ok_or(EncodeError::LengthOverflow)?;\n\
         \x20       let mut sink = Sink::write(slot);\n\
         \x20       crate::codec::encode::encode_type_{call_id}(call, Depth::ROOT, &mut sink)?;\n\
         \x20       extensions.encode_explicit_sink(&mut sink)?;\n\
         \x20       extensions.encode_implicit_sink(&mut sink)?;\n\
         \x20       direct.get(..payload_len).ok_or(EncodeError::LengthOverflow)?\n\
         \x20   }} else {{\n\
         \x20       let mut sink = Sink::Blake2_256(Blake2b::EMPTY);\n\
         \x20       crate::codec::encode::encode_type_{call_id}(call, Depth::ROOT, &mut sink)?;\n\
         \x20       extensions.encode_explicit_sink(&mut sink)?;\n\
         \x20       extensions.encode_implicit_sink(&mut sink)?;\n\
         \x20       if let Sink::Blake2_256(mut hasher) = sink {{\n\
         \x20           hasher.finalize_public(&mut digest);\n\
         \x20       }}\n\
         \x20       digest.as_slice()\n\
         \x20   }};\n\
         \x20   let mut account = Zeroizing::new([0_u8; ss58::ACCOUNT_ID_BYTES]);\n\
         \x20   let mut sig_bytes = Zeroizing::new([0_u8; N]);\n\
         \x20   sign_msg(signing_msg, &mut account, &mut sig_bytes)?;\n\
         \x20   let signer = AddressSigner {{\n\
         \x20       address_tag: ADDRESS_TAG,\n\
         \x20       address: Address::Id(&account),\n\
         \x20       signature_tag: sig_tag,\n\
         \x20       signature: to_sig(&sig_bytes),\n\
         \x20   }};\n\
         \x20   Ok(write_signed_frame(&signer, extensions, ext_len, call, call_len, out)?)\n\
         }}\n"
    )?;
    Ok(())
}

/// Emits public `sign_ed25519`, `sign_sr25519`, and `sign_ecdsa`.
fn emit_scheme_signers(ext_ty: &str, call_ty: &str, output: &mut String) -> Result<(), EmitError> {
    writeln!(
        output,
        "/// Signs and encodes a version-4 extrinsic with an Ed25519 seed.\n\
         pub fn sign_ed25519(\n\
         \x20   extensions: &{ext_ty},\n\
         \x20   call: &{call_ty},\n\
         \x20   seed: &ed25519::Seed,\n\
         \x20   out: &mut [u8],\n\
         ) -> Result<usize, SignError> {{\n\
         \x20   sign_with::<64, _>(\n\
         \x20       extensions,\n\
         \x20       call,\n\
         \x20       SigningScheme::Ed25519,\n\
         \x20       SIG_TAGS[0],\n\
         \x20       |msg, account, sig| Ok(sign::ed25519_message(seed, msg, account, sig)?),\n\
         \x20       |b| MultiSignature::Ed25519(b),\n\
         \x20       out,\n\
         \x20   )\n\
         }}\n\n\
         /// Signs and encodes a version-4 extrinsic with an sr25519 keypair and fresh entropy.\n\
         pub fn sign_sr25519(\n\
         \x20   extensions: &{ext_ty},\n\
         \x20   call: &{call_ty},\n\
         \x20   keypair: &sr25519::Keypair,\n\
         \x20   entropy: &[u8; sr25519::ENTROPY_BYTES],\n\
         \x20   out: &mut [u8],\n\
         ) -> Result<usize, SignError> {{\n\
         \x20   sign_with::<64, _>(\n\
         \x20       extensions,\n\
         \x20       call,\n\
         \x20       SigningScheme::Sr25519,\n\
         \x20       SIG_TAGS[1],\n\
         \x20       |msg, account, sig| Ok(sign::sr25519_message(keypair, entropy, msg, account, sig)?),\n\
         \x20       |b| MultiSignature::Sr25519(b),\n\
         \x20       out,\n\
         \x20   )\n\
         }}\n\n\
         /// Signs and encodes a version-4 extrinsic with a secp256k1 private key.\n\
         pub fn sign_ecdsa(\n\
         \x20   extensions: &{ext_ty},\n\
         \x20   call: &{call_ty},\n\
         \x20   private_key: &secp256k1::PrivateKey,\n\
         \x20   out: &mut [u8],\n\
         ) -> Result<usize, SignError> {{\n\
         \x20   sign_with::<{{ ecdsa::SIGNATURE_BYTES }}, _>(\n\
         \x20       extensions,\n\
         \x20       call,\n\
         \x20       SigningScheme::Ecdsa,\n\
         \x20       SIG_TAGS[2],\n\
         \x20       |msg, account, sig| Ok(sign::ecdsa_message(private_key, msg, account, sig)?),\n\
         \x20       |b| MultiSignature::Ecdsa(b),\n\
         \x20       out,\n\
         \x20   )\n\
         }}\n"
    )?;
    Ok(())
}

/// Emits `ExtrinsicPart`, `Stage`, and `ExtrinsicCursor` declarations and accessors.
fn emit_extrinsic_cursor_types(output: &mut String) -> Result<(), EmitError> {
    writeln!(
        output,
        "/// One decoded part yielded by [`ExtrinsicCursor`].\n\
         #[derive(Debug, Clone, Copy, PartialEq, Eq)]\n\
         pub enum ExtrinsicPart<'a> {{\n\
         \x20   /// Encoded sender address bytes (`MultiAddress`).\n\
         \x20   Address(&'a [u8]),\n\
         \x20   /// Encoded signature bytes (`MultiSignature`).\n\
         \x20   Signature(&'a [u8]),\n\
         \x20   /// One explicit transaction extension identifier and its encoded bytes.\n\
         \x20   Extension {{\n\
         \x20       /// Metadata identifier of this transaction extension.\n\
         \x20       identifier: &'static str,\n\
         \x20       /// Encoded explicit extension bytes.\n\
         \x20       encoded: &'a [u8],\n\
         \x20   }},\n\
         \x20   /// Encoded call bytes (`RuntimeCall`).\n\
         \x20   Call(&'a [u8]),\n\
         }}\n\n\
         #[derive(Debug, Clone, Copy, PartialEq, Eq)]\n\
         enum Stage {{\n\
         \x20   Address,\n\
         \x20   Signature,\n\
         \x20   Extension(usize),\n\
         \x20   Call,\n\
         \x20   Done,\n\
         }}\n\n\
         /// Static-dispatch iterator over the parts of an encoded Substrate extrinsic.\n\
         #[derive(Debug, Clone, Copy, PartialEq, Eq)]\n\
         pub struct ExtrinsicCursor<'a> {{\n\
         \x20   rest: &'a [u8],\n\
         \x20   version: u8,\n\
         \x20   kind: u8,\n\
         \x20   stage: Stage,\n\
         }}\n\n\
         impl ExtrinsicCursor<'_> {{\n\
         \x20   /// Returns the extrinsic format version (e.g. `4` or `5`).\n\
         \x20   #[must_use]\n\
         \x20   pub const fn version(&self) -> u8 {{\n\
         \x20       self.version\n\
         \x20   }}\n\n\
         \x20   /// Returns whether this extrinsic carries a legacy version-4 signature.\n\
         \x20   #[must_use]\n\
         \x20   pub const fn is_signed(&self) -> bool {{\n\
         \x20       self.kind == SIGNED\n\
         \x20   }}\n\n\
         \x20   /// Returns whether this extrinsic is bare (no signature and no extensions).\n\
         \x20   #[must_use]\n\
         \x20   pub const fn is_bare(&self) -> bool {{\n\
         \x20       self.kind == BARE\n\
         \x20   }}\n\
         }}\n"
    )?;
    Ok(())
}

/// Emits `decode` and `skip_extension`.
fn emit_extrinsic_decode_fn(
    facts: &ExtrinsicFacts<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    writeln!(
        output,
        "/// Opens a static-dispatch [`ExtrinsicCursor`] over `encoded`.\n\
         pub fn decode<'a>(encoded: &'a [u8]) -> Result<ExtrinsicCursor<'a>, DecodeError> {{\n\
         \x20   let (inner_len, input) = sequence::decode_length(encoded).map_err(|_| DecodeError::Malformed)?;\n\
         \x20   if input.len() != inner_len {{\n\
         \x20       return Err(DecodeError::Malformed);\n\
         \x20   }}\n\
         \x20   let [version_byte, rest @ ..] = input else {{ return Err(DecodeError::Malformed) }};\n\
         \x20   let version = version_byte & VERSION_MASK;\n\
         \x20   let kind = version_byte & KIND_MASK;\n\
         \x20   if !SUPPORTED_VERSIONS.contains(&version) {{\n\
         \x20       return Err(DecodeError::UnsupportedExtrinsicVersion);\n\
         \x20   }}\n\
         \x20   let (body, stage) = match kind {{\n\
         \x20       BARE if version == SIGNED_VERSION || version == VERSION_5 => (rest, Stage::Call),\n\
         \x20       GENERAL if version == VERSION_5 => {{\n\
         \x20           let [ext_ver, after @ ..] = rest else {{ return Err(DecodeError::Malformed) }};\n\
         \x20           if *ext_ver != GENERAL_EXT_VERSION {{\n\
         \x20               return Err(DecodeError::UnsupportedExtrinsicVersion);\n\
         \x20           }}\n\
         \x20           (after, Stage::Extension(0))\n\
         \x20       }}\n\
         \x20       SIGNED if version == SIGNED_VERSION => (rest, Stage::Address),\n\
         \x20       _ => return Err(DecodeError::UnsupportedExtrinsicVersion),\n\
         \x20   }};\n\
         \x20   Ok(ExtrinsicCursor {{ rest: body, version, kind, stage }})\n\
         }}\n"
    )?;
    writeln!(
        output,
        "fn skip_extension<'a>(index: usize, input: &'a [u8]) -> Result<(&'static str, &'a [u8]), DecodeError> {{\n\
         \x20   let _ = input;\n\
         \x20   match index {{"
    )?;
    for (index, ext) in facts.extensions.iter().enumerate() {
        let ident_text: String = ext.identifier.iter().copied().map(char::from).collect();
        writeln!(
            output,
            "        {index} => Ok((\"{ident_text}\", crate::codec::skip::skip_type_{}(input, Depth::ROOT)?)),",
            ext.explicit_ty.get()
        )?;
    }
    writeln!(
        output,
        "        _ => Err(DecodeError::Malformed),\n\
         \x20   }}\n\
         }}\n"
    )?;
    Ok(())
}

/// Emits `Iterator` for `ExtrinsicCursor`.
fn emit_extrinsic_cursor_iterator(
    facts: &ExtrinsicFacts<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let addr_id = facts.header.address_ty.get();
    let sig_id = facts.header.signature_ty.get();
    let call_id = facts.header.call_ty.get();
    writeln!(
        output,
        "impl<'a> Iterator for ExtrinsicCursor<'a> {{\n\
         \x20   type Item = Result<ExtrinsicPart<'a>, DecodeError>;\n\n\
         \x20   fn next(&mut self) -> Option<Self::Item> {{\n\
         \x20       loop {{\n\
         \x20           match self.stage {{\n\
         \x20               Stage::Address => {{\n\
         \x20                   let after = match crate::codec::skip::skip_type_{addr_id}(self.rest, Depth::ROOT) {{\n\
         \x20                       Ok(after) => after,\n\
         \x20                       Err(err) => {{ self.stage = Stage::Done; return Some(Err(err)); }}\n\
         \x20                   }};\n\
         \x20                   let consumed = self.rest.len().saturating_sub(after.len());\n\
         \x20                   let Some(slice) = self.rest.get(..consumed) else {{ self.stage = Stage::Done; return Some(Err(DecodeError::Malformed)); }};\n\
         \x20                   self.rest = after;\n\
         \x20                   self.stage = Stage::Signature;\n\
         \x20                   return Some(Ok(ExtrinsicPart::Address(slice)));\n\
         \x20               }}\n\
         \x20               Stage::Signature => {{\n\
         \x20                   let after = match crate::codec::skip::skip_type_{sig_id}(self.rest, Depth::ROOT) {{\n\
         \x20                       Ok(after) => after,\n\
         \x20                       Err(err) => {{ self.stage = Stage::Done; return Some(Err(err)); }}\n\
         \x20                   }};\n\
         \x20                   let consumed = self.rest.len().saturating_sub(after.len());\n\
         \x20                   let Some(slice) = self.rest.get(..consumed) else {{ self.stage = Stage::Done; return Some(Err(DecodeError::Malformed)); }};\n\
         \x20                   self.rest = after;\n\
         \x20                   self.stage = Stage::Extension(0);\n\
         \x20                   return Some(Ok(ExtrinsicPart::Signature(slice)));\n\
         \x20               }}\n\
         \x20               Stage::Extension(index) => {{\n\
         \x20                   if index >= EXTENSION_COUNT {{\n\
         \x20                       self.stage = Stage::Call;\n\
         \x20                       continue;\n\
         \x20                   }}\n\
         \x20                   let (identifier, after) = match skip_extension(index, self.rest) {{\n\
         \x20                       Ok(pair) => pair,\n\
         \x20                       Err(err) => {{ self.stage = Stage::Done; return Some(Err(err)); }}\n\
         \x20                   }};\n\
         \x20                   let consumed = self.rest.len().saturating_sub(after.len());\n\
         \x20                   let Some(encoded) = self.rest.get(..consumed) else {{ self.stage = Stage::Done; return Some(Err(DecodeError::Malformed)); }};\n\
         \x20                   self.rest = after;\n\
         \x20                   self.stage = Stage::Extension(index.saturating_add(1));\n\
         \x20                   return Some(Ok(ExtrinsicPart::Extension {{ identifier, encoded }}));\n\
         \x20               }}\n\
         \x20               Stage::Call => {{\n\
         \x20                   self.stage = Stage::Done;\n\
         \x20                   let after = match crate::codec::skip::skip_type_{call_id}(self.rest, Depth::ROOT) {{\n\
         \x20                       Ok(after) => after,\n\
         \x20                       Err(err) => return Some(Err(err)),\n\
         \x20                   }};\n\
         \x20                   if !after.is_empty() {{\n\
         \x20                       return Some(Err(DecodeError::TrailingBytes));\n\
         \x20                   }}\n\
         \x20                   let call_bytes = self.rest;\n\
         \x20                   self.rest = &[];\n\
         \x20                   return Some(Ok(ExtrinsicPart::Call(call_bytes)));\n\
         \x20               }}\n\
         \x20               Stage::Done => return None,\n\
         \x20           }}\n\
         \x20       }}\n\
         \x20   }}\n\
         }}\n"
    )?;
    Ok(())
}
