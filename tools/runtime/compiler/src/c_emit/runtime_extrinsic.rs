//! Emits `c/src/extensions.rs` and `c/src/extrinsic.rs`: transaction extension encoders,
//! static-dispatch extrinsic cursor (`decode` + `cursor_next` with zero `wire_registry`),
//! signed extrinsic encoders, raw-address encoders, and zeroizing signers.

use core::fmt::Write as _;

use bittensor_metadata::registry::TypeId;

use crate::c_emit::carriers::RenderedCarriers;
use crate::c_emit::{self, EmitError, codecs};
use crate::header::lowering::{ExtensionInputMode, OperationPlan};
use crate::header::naming::Role;
use crate::header::{self, Target};
use crate::model::Model;
use crate::model::operation::{ImplicitVersion, OperationDefinition, SignedTags};

/// Generated contents of `c/src/extensions.rs` and `c/src/extrinsic.rs`.
pub(crate) struct RenderedExtrinsic {
    /// Complete source of `c/src/extensions.rs`.
    pub extensions: String,
    /// Complete source of `c/src/extrinsic.rs`.
    pub extrinsic: String,
}

/// Renders `extensions.rs` and `extrinsic.rs`.
pub(crate) fn render(
    model: &Model<'_>,
    target: &Target<'_>,
    _carriers: &RenderedCarriers,
) -> Result<RenderedExtrinsic, EmitError> {
    Ok(RenderedExtrinsic {
        extensions: render_extensions(model, target)?,
        extrinsic: render_extrinsic(model, target)?,
    })
}

/// Renders `c/src/extensions.rs`: standalone extension encoders plus aggregate `encode_all_explicit`
/// and `encode_all_implicit` helpers.
fn render_extensions(model: &Model<'_>, target: &Target<'_>) -> Result<String, EmitError> {
    let mut output = String::new();
    writeln!(
        output,
        "//! Transaction extension encoders and aggregate extrinsic extension helpers.\n"
    )?;
    for plan in target.catalog.operations() {
        let OperationPlan::Extension {
            encode_fn,
            input_mode,
            implicit_version,
            ext_field_name: _,
            explicit_ty: _,
            implicit_ty: _,
            operation_index: _,
        } = plan
        else {
            continue;
        };
        emit_one_extension(model, target, encode_fn, input_mode, *implicit_version, &mut output)?;
    }
    emit_aggregate_helpers(model, target, &mut output)?;
    Ok(output)
}

/// Emits one standalone `bt_<stem>_extension_<name>_encode` export.
fn emit_one_extension(
    model: &Model<'_>,
    target: &Target<'_>,
    encode_fn: &str,
    mode: &ExtensionInputMode,
    implicit_version: Option<ImplicitVersion>,
    output: &mut String,
) -> Result<(), EmitError> {
    writeln!(output, "#[unsafe(no_mangle)]")?;
    writeln!(output, "pub unsafe extern \"C\" fn {encode_fn}(")?;
    let input_expr = match mode {
        ExtensionInputMode::Empty => String::from("None::<core::ptr::NonNull<()>>"),
        ExtensionInputMode::DirectExplicit { c_type, ty: _, edges: _ }
        | ExtensionInputMode::DirectImplicit { c_type, ty: _ } => {
            writeln!(
                output,
                "    input: Option<core::ptr::NonNull<{}>>,",
                c_emit::rust_type_for_c(c_type)
            )?;
            String::from("input")
        }
        ExtensionInputMode::Pair {
            struct_name,
            explicit_field: _,
            explicit_ty: _,
            explicit_edges: _,
            implicit_field: _,
            implicit_ty: _,
        } => {
            writeln!(
                output,
                "    input: Option<core::ptr::NonNull<crate::types::{struct_name}>>,"
            )?;
            String::from("input")
        }
    };
    writeln!(output, "    value_out: bittensor_c::slice::MutSlice,")?;
    writeln!(output, "    value_written: Option<core::ptr::NonNull<usize>>,")?;
    writeln!(output, "    implicit_out: bittensor_c::slice::MutSlice,")?;
    writeln!(output, "    implicit_written: Option<core::ptr::NonNull<usize>>,")?;
    writeln!(output, ") -> bittensor_c::status::Status {{")?;
    writeln!(
        output,
        "    crate::support::status(unsafe {{ crate::support::publish_extension({input_expr}, value_out, value_written, implicit_out, implicit_written,"
    )?;
    write!(output, "        |ptr, sink| {{ ")?;
    emit_ext_explicit_body(model, target, mode, "ptr", output)?;
    writeln!(output, " }},")?;
    write!(output, "        |ptr, sink| {{ ")?;
    emit_ext_implicit_body(model, target, mode, implicit_version, "ptr", output)?;
    writeln!(output, " }},")?;
    writeln!(output, "    ) }})")?;
    writeln!(output, "}}\n")?;
    Ok(())
}

/// Emits the explicit-value encoding expression for one extension.
fn emit_ext_explicit_body(
    model: &Model<'_>,
    target: &Target<'_>,
    mode: &ExtensionInputMode,
    ptr_expr: &str,
    output: &mut String,
) -> Result<(), EmitError> {
    match mode {
        ExtensionInputMode::Empty | ExtensionInputMode::DirectImplicit { ty: _, c_type: _ } => {
            write!(output, "let _ = ({ptr_expr}, sink); Ok(())")?;
        }
        ExtensionInputMode::DirectExplicit { ty, edges, c_type: _ } => {
            let argument = match codecs::standalone_array_field(model, target, *ty, Role::Input) {
                Some(arr_field) => format!("&raw const (*{ptr_expr}).{arr_field}"),
                None => String::from(ptr_expr),
            };
            write!(
                output,
                "let d = bittensor_metadata::depth::Depth::try_from_level({edges}).map_err(|_| crate::support::EncodeError::NestingTooDeep)?; crate::encode::encode_type_{}({argument}, d, sink)",
                ty.get()
            )?;
        }
        ExtensionInputMode::Pair {
            explicit_field,
            explicit_ty,
            explicit_edges,
            struct_name: _,
            implicit_field: _,
            implicit_ty: _,
        } => {
            let ident = c_emit::rust_field_ident(explicit_field);
            write!(
                output,
                "let d = bittensor_metadata::depth::Depth::try_from_level({explicit_edges}).map_err(|_| crate::support::EncodeError::NestingTooDeep)?; crate::encode::encode_type_{}(&raw const (*{ptr_expr}).{ident}, d, sink)",
                explicit_ty.get()
            )?;
        }
    }
    Ok(())
}

/// Emits the implicit-value encoding expression for one extension.
fn emit_ext_implicit_body(
    model: &Model<'_>,
    target: &Target<'_>,
    mode: &ExtensionInputMode,
    implicit_version: Option<ImplicitVersion>,
    ptr_expr: &str,
    output: &mut String,
) -> Result<(), EmitError> {
    if let Some(version) = implicit_version {
        let constant = match version {
            ImplicitVersion::SpecVersion => "crate::SPEC_VERSION",
            ImplicitVersion::TransactionVersion => "crate::TRANSACTION_VERSION",
        };
        write!(output, "let _ = {ptr_expr}; sink.write_bytes(&{constant}.to_le_bytes())")?;
        return Ok(());
    }
    match mode {
        ExtensionInputMode::Empty
        | ExtensionInputMode::DirectExplicit { ty: _, c_type: _, edges: _ } => {
            write!(output, "let _ = ({ptr_expr}, sink); Ok(())")?;
        }
        ExtensionInputMode::DirectImplicit { ty, c_type: _ } => {
            let argument = match codecs::standalone_array_field(model, target, *ty, Role::Input) {
                Some(arr_field) => format!("&raw const (*{ptr_expr}).{arr_field}"),
                None => String::from(ptr_expr),
            };
            write!(
                output,
                "crate::encode::encode_type_{}({argument}, bittensor_metadata::depth::Depth::ROOT, sink)",
                ty.get()
            )?;
        }
        ExtensionInputMode::Pair {
            implicit_field,
            implicit_ty,
            struct_name: _,
            explicit_field: _,
            explicit_ty: _,
            explicit_edges: _,
        } => {
            let ident = c_emit::rust_field_ident(implicit_field);
            write!(
                output,
                "crate::encode::encode_type_{}(&raw const (*{ptr_expr}).{ident}, bittensor_metadata::depth::Depth::ROOT, sink)",
                implicit_ty.get()
            )?;
        }
    }
    Ok(())
}

/// Emits `encode_all_explicit` and `encode_all_implicit` over `Bt<Stem>TransactionExtensions`.
fn emit_aggregate_helpers(
    model: &Model<'_>,
    target: &Target<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    emit_aggregate_explicit(model, target, output)?;
    emit_aggregate_implicit(model, target, output)
}

/// Emits `encode_all_explicit` over `Bt<Stem>TransactionExtensions`.
fn emit_aggregate_explicit(
    model: &Model<'_>,
    target: &Target<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let ext_ty = &target.extrinsic.extensions_type;
    writeln!(output, "pub unsafe fn encode_all_explicit(")?;
    writeln!(output, "    ext: *const crate::types::{ext_ty},")?;
    writeln!(output, "    sink: &mut crate::support::Sink<'_>,")?;
    writeln!(output, ") -> Result<(), crate::support::EncodeError> {{")?;
    writeln!(output, "    let _ = (&ext, &sink);")?;
    for plan in target.catalog.operations() {
        let OperationPlan::Extension {
            ext_field_name,
            input_mode,
            encode_fn: _,
            explicit_ty: _,
            implicit_ty: _,
            implicit_version: _,
            operation_index: _,
        } = plan
        else {
            continue;
        };
        if matches!(
            input_mode,
            ExtensionInputMode::Empty | ExtensionInputMode::DirectImplicit { ty: _, c_type: _ }
        ) {
            continue;
        }
        let ident = c_emit::rust_field_ident(ext_field_name);
        write!(output, "    unsafe {{ let field = &raw const (*ext).{ident}; ")?;
        emit_ext_explicit_body(model, target, input_mode, "field", output)?;
        writeln!(output, " }}?;")?;
    }
    writeln!(output, "    Ok(())")?;
    writeln!(output, "}}\n")?;
    Ok(())
}

/// Emits `encode_all_implicit` over `Bt<Stem>TransactionExtensions`.
fn emit_aggregate_implicit(
    model: &Model<'_>,
    target: &Target<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let ext_ty = &target.extrinsic.extensions_type;
    writeln!(output, "pub unsafe fn encode_all_implicit(")?;
    writeln!(output, "    ext: *const crate::types::{ext_ty},")?;
    writeln!(output, "    sink: &mut crate::support::Sink<'_>,")?;
    writeln!(output, ") -> Result<(), crate::support::EncodeError> {{")?;
    writeln!(output, "    let _ = (&ext, &sink);")?;
    for plan in target.catalog.operations() {
        let OperationPlan::Extension {
            ext_field_name,
            input_mode,
            implicit_version,
            encode_fn: _,
            explicit_ty: _,
            implicit_ty: _,
            operation_index: _,
        } = plan
        else {
            continue;
        };
        if let Some(version) = implicit_version {
            let constant = match version {
                ImplicitVersion::SpecVersion => "crate::SPEC_VERSION",
                ImplicitVersion::TransactionVersion => "crate::TRANSACTION_VERSION",
            };
            writeln!(output, "    sink.write_bytes(&{constant}.to_le_bytes())?;")?;
            continue;
        }
        if matches!(
            input_mode,
            ExtensionInputMode::Empty
                | ExtensionInputMode::DirectExplicit { ty: _, c_type: _, edges: _ }
        ) {
            continue;
        }
        let ident = c_emit::rust_field_ident(ext_field_name);
        write!(output, "    unsafe {{ let field = &raw const (*ext).{ident}; ")?;
        emit_ext_implicit_body(model, target, input_mode, None, "field", output)?;
        writeln!(output, " }}?;")?;
    }
    writeln!(output, "    Ok(())")?;
    writeln!(output, "}}\n")?;
    Ok(())
}

/// Extrinsic facts extracted from `model` for `c/src/extrinsic.rs`.
struct ExtrinsicFacts<'metadata> {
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
    /// Ordered explicit transaction extensions: `(identifier_bytes, explicit_type_id)`.
    extensions: Vec<(&'metadata [u8], TypeId)>,
}

/// Extracted extrinsic header facts prior to attaching extensions.
struct ExtractedExtrinsic<'metadata> {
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

/// Extracts `ExtrinsicFacts` from `model`, falling back cleanly for synthetic models without an
/// explicit `Extrinsic` operation.
fn extract_facts<'metadata>(
    model: &Model<'metadata>,
) -> Result<ExtrinsicFacts<'metadata>, EmitError> {
    let mut extensions = Vec::new();
    let mut found = None;
    for operation in &model.operations {
        match &operation.definition {
            OperationDefinition::Extension { parameters, implicit_version: _ } => {
                let explicit = parameters.first().ok_or(EmitError::Malformed)?;
                extensions.push((operation.name.operation, explicit.ty));
            }
            OperationDefinition::Extrinsic { supported_versions, parameters, tags } => {
                let [address, call, signature] = parameters.as_slice() else {
                    return Err(EmitError::Malformed);
                };
                found = Some(ExtractedExtrinsic {
                    versions: supported_versions,
                    address_ty: address.ty,
                    call_ty: call.ty,
                    signature_ty: signature.ty,
                    tags: *tags,
                });
            }
            OperationDefinition::Call { indices: _, parameters: _ }
            | OperationDefinition::Constant { output: _, value: _ }
            | OperationDefinition::CustomValue { output: _, value: _ }
            | OperationDefinition::Event { output: _ }
            | OperationDefinition::PalletError { output: _ }
            | OperationDefinition::RuntimeApi { parameters: _, output: _ }
            | OperationDefinition::Storage { parameters: _, output: _, prefix: _, hashers: _ }
            | OperationDefinition::ViewFunction { parameters: _, output: _, query_id: _ } => {}
        }
    }
    let extracted = match found {
        Some(value) => value,
        None => ExtractedExtrinsic {
            versions: &[4_u8][..],
            address_ty: model.outer_call,
            call_ty: model.outer_call,
            signature_ty: model.outer_call,
            tags: SignedTags { address: 0, raw_address: None, signatures: [0, 1, 2] },
        },
    };
    Ok(ExtrinsicFacts {
        versions: extracted.versions,
        address_ty: extracted.address_ty,
        call_ty: extracted.call_ty,
        signature_ty: extracted.signature_ty,
        tags: extracted.tags,
        extensions,
    })
}

/// Renders `c/src/extrinsic.rs`.
fn render_extrinsic(model: &Model<'_>, target: &Target<'_>) -> Result<String, EmitError> {
    let facts = extract_facts(model)?;
    let mut output = String::new();
    emit_extrinsic_header(target, &facts, &mut output)?;
    emit_extrinsic_cursor_runtime(&facts, &mut output)?;
    emit_extrinsic_cursor_exports(target, &mut output)?;
    emit_signed_frame_helper(target, &facts, &mut output)?;
    emit_signed_account_helper(target, &facts, &mut output)?;
    if facts.tags.raw_address.is_some() {
        emit_raw_address_helper(target, &facts, &mut output)?;
    }
    emit_sign_helper(target, &facts, &mut output)?;
    emit_signed_encode_exports(target, &facts, &mut output)?;
    emit_signed_sign_exports(target, &mut output)?;
    Ok(output)
}

/// Emits imports and runtime extrinsic constants for `c/src/extrinsic.rs`.
fn emit_extrinsic_header(
    target: &Target<'_>,
    facts: &ExtrinsicFacts<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let versions_lit = c_emit::byte_slice_literal(facts.versions)?;
    let ext_ty = &target.extrinsic.extensions_type;
    let call_ty = target.catalog.outer_call_c_type();
    writeln!(output, "//! Runtime extrinsic cursor, signed encoders, and zeroizing signers.\n")?;
    writeln!(output, "use core::ptr::{{self, NonNull}};")?;
    writeln!(output, "use bittensor_c::admission;")?;
    writeln!(output, "use bittensor_c::crypto::account_ids::AccountId32;")?;
    writeln!(output, "use bittensor_c::crypto::ecdsa::{{EcdsaPrivateKey, EcdsaSignature}};")?;
    writeln!(output, "use bittensor_c::crypto::ed25519::{{Ed25519Seed, Ed25519Signature}};")?;
    writeln!(
        output,
        "use bittensor_c::crypto::sr25519::{{Sr25519Keypair, Sr25519Signature, Sr25519SigningEntropy}};"
    )?;
    writeln!(output, "use bittensor_c::range::{{self, Extent, Lending}};")?;
    writeln!(output, "use bittensor_c::runtime::signers;")?;
    writeln!(
        output,
        "use bittensor_c::runtime::walk::{{ExtrinsicPart, EXTRINSIC_PART_ADDRESS, EXTRINSIC_PART_CALL, EXTRINSIC_PART_EXTENSION, EXTRINSIC_PART_SIGNATURE}};"
    )?;
    writeln!(output, "use bittensor_c::slice::{{self, MutSlice, Slice}};")?;
    writeln!(output, "use bittensor_c::status::Status;")?;
    writeln!(output, "use bittensor_crypto::hash::blake2b::Blake2b;")?;
    writeln!(output, "use bittensor_crypto::{{hash, ss58}};")?;
    writeln!(output, "use bittensor_metadata::depth::Depth;")?;
    writeln!(output, "use bittensor_runtime::cursor::{{self, ExtrinsicCursor as CoreCursor}};")?;
    writeln!(output, "use bittensor_runtime::extrinsic::{{self, SigningScheme}};")?;
    writeln!(output, "use bittensor_runtime::message;")?;
    writeln!(
        output,
        "use bittensor_runtime::signed::{{self, Address, AddressSigner, MultiSignature}};"
    )?;
    writeln!(output, "use bittensor_scale::sequence;")?;
    writeln!(output, "use zeroize::Zeroizing;")?;
    writeln!(
        output,
        "use crate::support::{{self, DecodeError, EncodeError, ExtrinsicCursor, ExtrinsicCursorState, Sink}};"
    )?;
    writeln!(output, "use crate::types::{{{call_ty}, {ext_ty}}};\n")?;
    writeln!(output, "const CURSOR_TAG: u32 = 0x5358_5443;")?;
    writeln!(output, "const VERSION_MASK: u8 = 0x3F;")?;
    writeln!(output, "const KIND_MASK: u8 = 0xC0;")?;
    writeln!(output, "const BARE: u8 = 0x00;")?;
    writeln!(output, "const GENERAL: u8 = 0x40;")?;
    writeln!(output, "const SIGNED: u8 = 0x80;")?;
    writeln!(output, "const SIGNED_VERSION: u8 = 4;")?;
    writeln!(output, "const VERSION_5: u8 = 5;")?;
    writeln!(output, "const GENERAL_EXT_VERSION: u8 = 0;")?;
    writeln!(output, "const STAGE_ADDRESS: u32 = 0;")?;
    writeln!(output, "const STAGE_SIGNATURE: u32 = 1;")?;
    writeln!(output, "const STAGE_EXTENSION: u32 = 2;")?;
    writeln!(output, "const STAGE_CALL: u32 = 3;")?;
    writeln!(output, "const STAGE_DONE: u32 = 4;")?;
    writeln!(output, "const SUPPORTED_VERSIONS: &[u8] = {versions_lit};")?;
    writeln!(output, "const EXTENSION_COUNT: u32 = {};", facts.extensions.len())?;
    writeln!(output, "const ADDRESS_TAG: u8 = {};", facts.tags.address)?;
    if let Some(raw_tag) = facts.tags.raw_address {
        writeln!(output, "const RAW_ADDRESS_TAG: u8 = {raw_tag};")?;
    }
    writeln!(
        output,
        "const SIG_TAGS: [u8; 3] = [{}, {}, {}];\n",
        facts.tags.signatures[0], facts.tags.signatures[1], facts.tags.signatures[2]
    )?;
    Ok(())
}

/// Emits the static-dispatch extrinsic cursor state machine (using `crate::skip`, zero
/// `wire_registry`!).
fn emit_extrinsic_cursor_runtime(
    facts: &ExtrinsicFacts<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let addr_id = facts.address_ty.get();
    let sig_id = facts.signature_ty.get();
    let call_id = facts.call_ty.get();
    writeln!(
        output,
        "fn skip_extension(index: u32, input: &[u8]) -> Result<(&'static [u8], u32, &[u8]), Status> {{"
    )?;
    writeln!(output, "    let _ = input;")?;
    writeln!(output, "    match index {{")?;
    for (index, &(ident, ty_id)) in facts.extensions.iter().enumerate() {
        let ident_lit = c_emit::byte_slice_literal(ident)?;
        let raw_id = ty_id.get();
        writeln!(
            output,
            "        {index} => Ok(({ident_lit}, {raw_id}, crate::skip::skip_type_{raw_id}(input, Depth::ROOT).map_err(DecodeError::to_status)?)),"
        )?;
    }
    writeln!(output, "        _ => Err(Status::RuntimeDecodeMalformed),")?;
    writeln!(output, "    }}")?;
    writeln!(output, "}}\n")?;
    output.push_str(CURSOR_MACHINE_PREFIX);
    writeln!(
        output,
        "            STAGE_ADDRESS => {{\n\
         \x20               state.stage = STAGE_SIGNATURE;\n\
         \x20               let rest = crate::skip::skip_type_{addr_id}(encoded, Depth::ROOT).map_err(DecodeError::to_status)?;\n\
         \x20               return commit_part(state, encoded, rest, {addr_id}, EXTRINSIC_PART_ADDRESS, &[]);\n\
         \x20           }}\n\
         \x20           STAGE_SIGNATURE => {{\n\
         \x20               state.stage = STAGE_EXTENSION;\n\
         \x20               let rest = crate::skip::skip_type_{sig_id}(encoded, Depth::ROOT).map_err(DecodeError::to_status)?;\n\
         \x20               return commit_part(state, encoded, rest, {sig_id}, EXTRINSIC_PART_SIGNATURE, &[]);\n\
         \x20           }}\n\
         \x20           STAGE_EXTENSION => {{\n\
         \x20               if state.extension_index >= state.extension_count {{\n\
         \x20                   state.stage = STAGE_CALL;\n\
         \x20                   continue;\n\
         \x20               }}\n\
         \x20               let (ident, ty_id, rest) = skip_extension(state.extension_index, encoded)?;\n\
         \x20               state.extension_index = state.extension_index.saturating_add(1);\n\
         \x20               return commit_part(state, encoded, rest, ty_id, EXTRINSIC_PART_EXTENSION, ident);\n\
         \x20           }}\n\
         \x20           STAGE_CALL => {{\n\
         \x20               state.stage = STAGE_DONE;\n\
         \x20               let rest = crate::skip::skip_type_{call_id}(encoded, Depth::ROOT).map_err(DecodeError::to_status)?;\n\
         \x20               if !rest.is_empty() {{ return Err(Status::RuntimeDecodeMalformed); }}\n\
         \x20               return commit_part(state, encoded, rest, {call_id}, EXTRINSIC_PART_CALL, &[]);\n\
         \x20           }}\n\
         \x20           STAGE_DONE => return Ok(None),\n\
         \x20           _ => return Err(Status::InvalidArgument),\n\
         \x20       }}\n\
         \x20   }}\n\
         }}\n\n"
    )?;
    Ok(())
}

/// Static cursor open/validate/commit helpers for `c/src/extrinsic.rs`.
const CURSOR_MACHINE_PREFIX: &str = "fn open_core(encoded: &[u8]) -> Result<CoreCursor, Status> {
    let (inner_len, input) =
        sequence::decode_length(encoded).map_err(|_| Status::RuntimeDecodeMalformed)?;
    if input.len() != inner_len {
        return Err(Status::RuntimeDecodeMalformed);
    }
    let [version_byte, rest @ ..] = input else { return Err(Status::RuntimeDecodeMalformed) };
    let version = version_byte & VERSION_MASK;
    let kind = version_byte & KIND_MASK;
    if !SUPPORTED_VERSIONS.contains(&version) {
        return Err(Status::RuntimeUnsupportedExtrinsicVersion);
    }
    let (body, ext_count, stage) = match kind {
        BARE if version == SIGNED_VERSION || version == VERSION_5 => (rest, 0, STAGE_CALL),
        GENERAL if version == VERSION_5 => {
            let [ext_ver, after @ ..] = rest else { return Err(Status::RuntimeDecodeMalformed) };
            if *ext_ver != GENERAL_EXT_VERSION {
                return Err(Status::RuntimeUnsupportedExtrinsicVersion);
            }
            (after, EXTENSION_COUNT, STAGE_EXTENSION)
        }
        SIGNED if version == SIGNED_VERSION => (rest, EXTENSION_COUNT, STAGE_ADDRESS),
        _ => return Err(Status::RuntimeUnsupportedExtrinsicVersion),
    };
    let remaining = u32::try_from(body.len()).map_err(|_| Status::RuntimeDecodeMalformed)?;
    Ok(CoreCursor { remaining, extension_count: ext_count, extension_index: 0, stage })
}

fn core_valid(state: CoreCursor, encoded_len: usize) -> bool {
    let Some(available) = encoded_len.checked_sub(cursor::MIN_EXTRINSIC_BYTES) else { return false };
    let Ok(remaining) = usize::try_from(state.remaining) else { return false };
    if remaining > available {
        return false;
    }
    match state.stage {
        STAGE_ADDRESS | STAGE_SIGNATURE => {
            state.extension_count == EXTENSION_COUNT && state.extension_index == 0
        }
        STAGE_EXTENSION => {
            state.extension_count == EXTENSION_COUNT && state.extension_index <= state.extension_count
        }
        STAGE_CALL => state.extension_count == 0 && state.extension_index == 0,
        STAGE_DONE => {
            let counted = state.extension_count == 0 || state.extension_count == EXTENSION_COUNT;
            state.remaining == 0 && state.extension_index == state.extension_count && counted
        }
        _ => false,
    }
}

fn commit_part(
    state: &mut CoreCursor,
    encoded: &[u8],
    rest: &[u8],
    type_id: u32,
    kind: u8,
    ident: &'static [u8],
) -> Result<Option<ExtrinsicPart>, Status> {
    let consumed = encoded.len().saturating_sub(rest.len());
    let consumed_u32 = u32::try_from(consumed).map_err(|_| Status::RuntimeDecodeMalformed)?;
    state.remaining =
        state.remaining.checked_sub(consumed_u32).ok_or(Status::RuntimeDecodeMalformed)?;
    let slice = encoded.get(..consumed).ok_or(Status::RuntimeDecodeMalformed)?;
    Ok(Some(ExtrinsicPart {
        encoded: support::slice_from_bytes(slice),
        extension_identifier: support::slice_from_bytes(ident),
        type_id,
        kind,
        tail: [0; 3],
    }))
}

fn step_core(state: &mut CoreCursor, input: &[u8]) -> Result<Option<ExtrinsicPart>, Status> {
    if !core_valid(*state, input.len()) {
        return Err(Status::InvalidArgument);
    }
    let remaining = usize::try_from(state.remaining).map_err(|_| Status::InvalidArgument)?;
    let start = input.len().checked_sub(remaining).ok_or(Status::InvalidArgument)?;
    let encoded = input.get(start..).ok_or(Status::InvalidArgument)?;
    loop {
        match state.stage {
";

/// Emits the `extrinsic_decode` and `extrinsic_cursor_next` C exports.
fn emit_extrinsic_cursor_exports(
    target: &Target<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let open_fn = &target.extrinsic.cursor_function;
    let next_fn = &target.extrinsic.cursor_next_function;
    writeln!(
        output,
        "#[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn {open_fn}(\n\
         \x20   encoded: Slice,\n\
         \x20   out_cursor: Option<NonNull<ExtrinsicCursor>>,\n\
         ) -> Status {{\n\
         \x20   support::status((|| -> Result<(), Status> {{\n\
         \x20       let input = unsafe {{ encoded.bytes() }}.map_err(Status::extent)?;\n\
         \x20       let output = admission::admitted_struct(out_cursor)?;\n\
         \x20       let _ = range::admit([Extent::pointee(Some(output))], [encoded.extent()]).map_err(Status::ranges)?;\n\
         \x20       let mut core = open_core(input)?;\n\
         \x20       core.stage = core.stage.to_le();\n\
         \x20       let cursor = ExtrinsicCursor {{\n\
         \x20           state: ExtrinsicCursorState {{\n\
         \x20               tag: CURSOR_TAG,\n\
         \x20               reserved: [0; align_of::<usize>() - size_of::<u32>()],\n\
         \x20               encoded,\n\
         \x20               core,\n\
         \x20           }},\n\
         \x20           tail: [0; 48 - size_of::<ExtrinsicCursorState>()],\n\
         \x20       }};\n\
         \x20       unsafe {{ output.write_unaligned(cursor) }};\n\
         \x20       Ok(())\n\
         \x20   }})())\n\
         }}\n\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn {next_fn}(\n\
         \x20   cursor: Option<NonNull<ExtrinsicCursor>>,\n\
         \x20   out_part: Option<NonNull<ExtrinsicPart>>,\n\
         \x20   out_has_value: Option<NonNull<u8>>,\n\
         ) -> Status {{\n\
         \x20   support::status((|| -> Result<(), Status> {{\n\
         \x20       let carrier = admission::admitted_struct(cursor)?;\n\
         \x20       let part_out = admission::admitted_struct(out_part)?;\n\
         \x20       let flag = admission::admitted(out_has_value)?;\n\
         \x20       let mut stored = unsafe {{ carrier.read_unaligned() }};\n\
         \x20       if stored.state.tag != CURSOR_TAG\n\
         \x20           || stored.state.reserved != [0; align_of::<usize>() - size_of::<u32>()]\n\
         \x20           || stored.tail != [0; 48 - size_of::<ExtrinsicCursorState>()]\n\
         \x20           || stored.state.encoded.len < cursor::MIN_EXTRINSIC_BYTES\n\
         \x20       {{\n\
         \x20           return Err(Status::InvalidArgument);\n\
         \x20       }}\n\
         \x20       let _ = stored.state.encoded.extent().range().map_err(Status::extent)?;\n\
         \x20       let _ = range::admit(\n\
         \x20           [Extent::pointee(Some(carrier)), Extent::pointee(Some(part_out)), Extent::pointee(Some(flag))],\n\
         \x20           [stored.state.encoded.extent()],\n\
         \x20       ).map_err(Status::ranges)?;\n\
         \x20       let input = unsafe {{ stored.state.encoded.bytes() }}.map_err(Status::extent)?;\n\
         \x20       let mut staged = stored.state.core;\n\
         \x20       staged.stage = u32::from_le(staged.stage);\n\
         \x20       let next_part = step_core(&mut staged, input)?;\n\
         \x20       staged.stage = staged.stage.to_le();\n\
         \x20       stored.state.core = staged;\n\
         \x20       let present = u8::from(next_part.is_some());\n\
         \x20       let part = match next_part {{ Some(p) => p, None => ExtrinsicPart::ZERO }};\n\
         \x20       unsafe {{ carrier.write_unaligned(stored) }};\n\
         \x20       unsafe {{ part_out.write_unaligned(part) }};\n\
         \x20       unsafe {{ flag.write_unaligned(present) }};\n\
         \x20       Ok(())\n\
         \x20   }})())\n\
         }}\n"
    )?;
    Ok(())
}

/// Emits the shared signed extrinsic frame writer.
fn emit_signed_frame_helper(
    target: &Target<'_>,
    facts: &ExtrinsicFacts<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let ext_ty = &target.extrinsic.extensions_type;
    let call_ty = target.catalog.outer_call_c_type();
    let call_id = facts.call_ty.get();
    writeln!(
        output,
        "unsafe fn write_signed_frame(\n\
         \x20   signer: &AddressSigner<'_>,\n\
         \x20   ext: *const {ext_ty},\n\
         \x20   ext_len: usize,\n\
         \x20   call: *const {call_ty},\n\
         \x20   call_len: usize,\n\
         \x20   output: &mut [u8],\n\
         ) -> Result<(), Status> {{\n\
         \x20   let addr_len = signer.address.encoded_len().ok_or(Status::InvalidArgument)?;\n\
         \x20   let sig_len = 1usize.checked_add(signer.signature.bytes().len()).ok_or(Status::InvalidArgument)?;\n\
         \x20   let inner_len = 1usize\n\
         \x20       .checked_add(addr_len)\n\
         \x20       .and_then(|v| v.checked_add(sig_len))\n\
         \x20       .and_then(|v| v.checked_add(ext_len))\n\
         \x20       .and_then(|v| v.checked_add(call_len))\n\
         \x20       .ok_or(Status::InvalidArgument)?;\n\
         \x20   let inner_u32 = u32::try_from(inner_len).map_err(|_| Status::InvalidArgument)?;\n\
         \x20   let mut sink = Sink::write(output);\n\
         \x20   sink.write_compact(u128::from(inner_u32)).map_err(EncodeError::to_status)?;\n\
         \x20   sink.write_byte(0x80u8 | SIGNED_VERSION).map_err(EncodeError::to_status)?;\n\
         \x20   sink.write_byte(signer.address_tag).map_err(EncodeError::to_status)?;\n\
         \x20   match signer.address {{\n\
         \x20       Address::Id(id) => sink.write_bytes(id).map_err(EncodeError::to_status)?,\n\
         \x20       Address::Raw(raw) => {{\n\
         \x20           let raw_u32 = u32::try_from(raw.len()).map_err(|_| Status::InvalidArgument)?;\n\
         \x20           sink.write_compact(u128::from(raw_u32)).map_err(EncodeError::to_status)?;\n\
         \x20           sink.write_bytes(raw).map_err(EncodeError::to_status)?;\n\
         \x20       }}\n\
         \x20   }}\n\
         \x20   sink.write_byte(signer.signature_tag).map_err(EncodeError::to_status)?;\n\
         \x20   sink.write_bytes(signer.signature.bytes()).map_err(EncodeError::to_status)?;\n\
         \x20   unsafe {{ crate::extensions::encode_all_explicit(ext, &mut sink) }}.map_err(EncodeError::to_status)?;\n\
         \x20   unsafe {{ crate::encode::encode_type_{call_id}(call, Depth::ROOT, &mut sink) }}.map_err(EncodeError::to_status)?;\n\
         \x20   if sink.position() != output.len() {{ return Err(Status::RuntimeEncodeMismatch); }}\n\
         \x20   Ok(())\n\
         }}\n"
    )?;
    Ok(())
}

/// Emits the shared `MultiAddress::Id` signed extrinsic encoder helper.
fn emit_signed_account_helper(
    target: &Target<'_>,
    facts: &ExtrinsicFacts<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let ext_ty = &target.extrinsic.extensions_type;
    let call_ty = target.catalog.outer_call_c_type();
    let call_id = facts.call_ty.get();
    writeln!(
        output,
        "unsafe fn encode_signed_account<S: Copy>(\n\
         \x20   extensions: Option<NonNull<{ext_ty}>>,\n\
         \x20   account_id: Option<NonNull<AccountId32>>,\n\
         \x20   signature: Option<NonNull<S>>,\n\
         \x20   call: Option<NonNull<{call_ty}>>,\n\
         \x20   output: MutSlice,\n\
         \x20   out_written: Option<NonNull<usize>>,\n\
         \x20   sig_tag: u8,\n\
         \x20   to_sig: for<'b> fn(&'b S) -> MultiSignature<'b>,\n\
         ) -> Result<(), Status> {{\n\
         \x20   let ext_ptr = if size_of::<{ext_ty}>() == 0 {{ NonNull::dangling() }} else {{ admission::admitted_struct(extensions)? }};\n\
         \x20   let acc_ptr = slice::unaligned(account_id).map_err(Status::pointer)?;\n\
         \x20   let sig_ptr = slice::unaligned(signature).map_err(Status::pointer)?;\n\
         \x20   let call_ptr = admission::admitted_struct(call)?;\n\
         \x20   let written = admission::admitted(out_written)?;\n\
         \x20   let out_ext = output.extent();\n\
         \x20   let _ = out_ext.range().map_err(Status::extent)?;\n\
         \x20   let len_ext = Extent::pointee(Some(written));\n\
         \x20   let ext_in = if size_of::<{ext_ty}>() == 0 {{ Extent::elements(ptr::null::<u8>(), 0) }} else {{ Extent::pointee(Some(ext_ptr)) }};\n\
         \x20   let separated = range::admit([out_ext, len_ext], [ext_in, Extent::pointee(Some(acc_ptr)), Extent::pointee(Some(sig_ptr)), Extent::pointee(Some(call_ptr))]).map_err(Status::ranges)?;\n\
         \x20   let empty = Extent::elements(ptr::null::<u8>(), 0);\n\
         \x20   let mut lending = Lending::new(&[out_ext, empty], &[len_ext, empty]).map_err(Status::extent)?;\n\
         \x20   let mut m_call = Sink::measure(&mut lending);\n\
         \x20   unsafe {{ crate::encode::encode_type_{call_id}(call_ptr.as_ptr().cast_const(), Depth::ROOT, &mut m_call) }}.map_err(EncodeError::to_status)?;\n\
         \x20   let call_len = m_call.position();\n\
         \x20   let mut m_ext = Sink::measure(&mut lending);\n\
         \x20   unsafe {{ crate::extensions::encode_all_explicit(ext_ptr.as_ptr().cast_const(), &mut m_ext) }}.map_err(EncodeError::to_status)?;\n\
         \x20   let ext_len = m_ext.position();\n\
         \x20   let acc = unsafe {{ acc_ptr.read_unaligned() }};\n\
         \x20   let sig = unsafe {{ sig_ptr.read_unaligned() }};\n\
         \x20   let signer = AddressSigner {{ address_tag: ADDRESS_TAG, address: Address::Id(&acc.bytes), signature_tag: sig_tag, signature: to_sig(&sig) }};\n\
         \x20   let required = signed::encoded_len(signer.signature.scheme(), ext_len, call_len).ok_or(Status::InvalidArgument)?;\n\
         \x20   if output.len < required {{\n\
         \x20       unsafe {{ written.write_unaligned(required) }};\n\
         \x20       return Err(Status::OutputTooSmall);\n\
         \x20   }}\n\
         \x20   if lending.reaches([required, 0]) {{ return Err(Status::OverlappingRanges); }}\n\
         \x20   let target = unsafe {{ output.zeroed_prefix(required, separated) }}.map_err(Status::extent)?;\n\
         \x20   unsafe {{ write_signed_frame(&signer, ext_ptr.as_ptr().cast_const(), ext_len, call_ptr.as_ptr().cast_const(), call_len, target) }}?;\n\
         \x20   unsafe {{ written.write_unaligned(required) }};\n\
         \x20   Ok(())\n\
         }}\n"
    )?;
    Ok(())
}

/// Emits the shared `MultiAddress::Raw` signed extrinsic helper.
fn emit_raw_address_helper(
    target: &Target<'_>,
    facts: &ExtrinsicFacts<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let ext_ty = &target.extrinsic.extensions_type;
    let call_ty = target.catalog.outer_call_c_type();
    let call_id = facts.call_ty.get();
    writeln!(
        output,
        "unsafe fn encode_signed_raw<S: Copy>(\n\
         \x20   extensions: Option<NonNull<{ext_ty}>>,\n\
         \x20   raw_address: Slice,\n\
         \x20   signature: Option<NonNull<S>>,\n\
         \x20   call: Option<NonNull<{call_ty}>>,\n\
         \x20   output: MutSlice,\n\
         \x20   out_written: Option<NonNull<usize>>,\n\
         \x20   sig_tag: u8,\n\
         \x20   to_sig: for<'b> fn(&'b S) -> MultiSignature<'b>,\n\
         ) -> Result<(), Status> {{\n\
         \x20   let ext_ptr = if size_of::<{ext_ty}>() == 0 {{ NonNull::dangling() }} else {{ admission::admitted_struct(extensions)? }};\n\
         \x20   let raw_bytes = unsafe {{ raw_address.bytes() }}.map_err(Status::extent)?;\n\
         \x20   let sig_ptr = slice::unaligned(signature).map_err(Status::pointer)?;\n\
         \x20   let call_ptr = admission::admitted_struct(call)?;\n\
         \x20   let written = admission::admitted(out_written)?;\n\
         \x20   let out_ext = output.extent();\n\
         \x20   let _ = out_ext.range().map_err(Status::extent)?;\n\
         \x20   let len_ext = Extent::pointee(Some(written));\n\
         \x20   let ext_in = if size_of::<{ext_ty}>() == 0 {{ Extent::elements(ptr::null::<u8>(), 0) }} else {{ Extent::pointee(Some(ext_ptr)) }};\n\
         \x20   let separated = range::admit([out_ext, len_ext], [ext_in, raw_address.extent(), Extent::pointee(Some(sig_ptr)), Extent::pointee(Some(call_ptr))]).map_err(Status::ranges)?;\n\
         \x20   let empty = Extent::elements(ptr::null::<u8>(), 0);\n\
         \x20   let mut lending = Lending::new(&[out_ext, empty], &[len_ext, empty]).map_err(Status::extent)?;\n\
         \x20   let mut m_call = Sink::measure(&mut lending);\n\
         \x20   unsafe {{ crate::encode::encode_type_{call_id}(call_ptr.as_ptr().cast_const(), Depth::ROOT, &mut m_call) }}.map_err(EncodeError::to_status)?;\n\
         \x20   let call_len = m_call.position();\n\
         \x20   let mut m_ext = Sink::measure(&mut lending);\n\
         \x20   unsafe {{ crate::extensions::encode_all_explicit(ext_ptr.as_ptr().cast_const(), &mut m_ext) }}.map_err(EncodeError::to_status)?;\n\
         \x20   let ext_len = m_ext.position();\n\
         \x20   let sig = unsafe {{ sig_ptr.read_unaligned() }};\n\
         \x20   let signer = AddressSigner {{ address_tag: RAW_ADDRESS_TAG, address: Address::Raw(raw_bytes), signature_tag: sig_tag, signature: to_sig(&sig) }};\n\
         \x20   let required = signed::encoded_len_with_raw_address(raw_bytes.len(), signer.signature.scheme(), ext_len, call_len).ok_or(Status::InvalidArgument)?;\n\
         \x20   if output.len < required {{\n\
         \x20       unsafe {{ written.write_unaligned(required) }};\n\
         \x20       return Err(Status::OutputTooSmall);\n\
         \x20   }}\n\
         \x20   if lending.reaches([required, 0]) {{ return Err(Status::OverlappingRanges); }}\n\
         \x20   let target = unsafe {{ output.zeroed_prefix(required, separated) }}.map_err(Status::extent)?;\n\
         \x20   unsafe {{ write_signed_frame(&signer, ext_ptr.as_ptr().cast_const(), ext_len, call_ptr.as_ptr().cast_const(), call_len, target) }}?;\n\
         \x20   unsafe {{ written.write_unaligned(required) }};\n\
         \x20   Ok(())\n\
         }}\n"
    )?;
    Ok(())
}

/// Emits the shared zeroizing signing helper.
fn emit_sign_helper(
    target: &Target<'_>,
    facts: &ExtrinsicFacts<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let ext_ty = &target.extrinsic.extensions_type;
    let call_ty = target.catalog.outer_call_c_type();
    let call_id = facts.call_ty.get();
    emit_sign_helper_preamble(ext_ty, call_ty, call_id, output)?;
    emit_sign_helper_body(call_id, output)
}

/// Emits signature admission and measurement for `sign_extrinsic`.
fn emit_sign_helper_preamble(
    ext_ty: &str,
    call_ty: &str,
    call_id: u32,
    output: &mut String,
) -> Result<(), EmitError> {
    writeln!(
        output,
        "unsafe fn sign_extrinsic<\n\
         \x20   const N: usize,\n\
         \x20   Secret,\n\
         \x20   I: FnOnce(&Secret, Option<&Sr25519SigningEntropy>, &[u8], &mut [u8; ss58::ACCOUNT_ID_BYTES], &mut [u8; N]) -> Result<(), Status>,\n\
         >(\n\
         \x20   extensions: Option<NonNull<{ext_ty}>>,\n\
         \x20   call: Option<NonNull<{call_ty}>>,\n\
         \x20   secret: Option<NonNull<Secret>>,\n\
         \x20   entropy: Option<NonNull<Sr25519SigningEntropy>>,\n\
         \x20   output: MutSlice,\n\
         \x20   out_written: Option<NonNull<usize>>,\n\
         \x20   scheme: SigningScheme,\n\
         \x20   sig_tag: u8,\n\
         \x20   identity: I,\n\
         \x20   to_sig: for<'b> fn(&'b [u8; N]) -> MultiSignature<'b>,\n\
         ) -> Result<(), Status> {{\n\
         \x20   let ext_ptr = if size_of::<{ext_ty}>() == 0 {{ NonNull::dangling() }} else {{ admission::admitted_struct(extensions)? }};\n\
         \x20   let call_ptr = admission::admitted_struct(call)?;\n\
         \x20   let secret_ptr = slice::unaligned(secret).map_err(Status::pointer)?;\n\
         \x20   let entropy_ptr = if matches!(scheme, SigningScheme::Sr25519) {{ Some(slice::unaligned(entropy).map_err(Status::pointer)?) }} else {{ None }};\n\
         \x20   let written = admission::admitted(out_written)?;\n\
         \x20   let out_ext = output.extent();\n\
         \x20   let _ = out_ext.range().map_err(Status::extent)?;\n\
         \x20   let len_ext = Extent::pointee(Some(written));\n\
         \x20   let ext_in = if size_of::<{ext_ty}>() == 0 {{ Extent::elements(ptr::null::<u8>(), 0) }} else {{ Extent::pointee(Some(ext_ptr)) }};\n\
         \x20   let separated = range::admit([out_ext, len_ext], [ext_in, Extent::pointee(Some(call_ptr)), Extent::pointee(Some(secret_ptr)), Extent::pointee(entropy_ptr)]).map_err(Status::ranges)?;\n\
         \x20   let empty = Extent::elements(ptr::null::<u8>(), 0);\n\
         \x20   let mut lending = Lending::new(&[out_ext, empty], &[len_ext, empty]).map_err(Status::extent)?;\n\
         \x20   let mut m_call = Sink::measure(&mut lending);\n\
         \x20   unsafe {{ crate::encode::encode_type_{call_id}(call_ptr.as_ptr().cast_const(), Depth::ROOT, &mut m_call) }}.map_err(EncodeError::to_status)?;\n\
         \x20   let call_len = m_call.position();\n\
         \x20   let mut m_ext = Sink::measure(&mut lending);\n\
         \x20   unsafe {{ crate::extensions::encode_all_explicit(ext_ptr.as_ptr().cast_const(), &mut m_ext) }}.map_err(EncodeError::to_status)?;\n\
         \x20   let ext_len = m_ext.position();\n\
         \x20   let mut m_imp = Sink::measure(&mut lending);\n\
         \x20   unsafe {{ crate::extensions::encode_all_implicit(ext_ptr.as_ptr().cast_const(), &mut m_imp) }}.map_err(EncodeError::to_status)?;\n\
         \x20   let imp_len = m_imp.position();"
    )?;
    Ok(())
}

/// Emits payload hashing/signing and frame publication for `sign_extrinsic`.
fn emit_sign_helper_body(call_id: u32, output: &mut String) -> Result<(), EmitError> {
    writeln!(
        output,
        "    let payload_len = message::payload_len(call_len, ext_len, imp_len).ok_or(Status::InvalidArgument)?;\n\
         \x20   let required = signed::encoded_len(scheme, ext_len, call_len).ok_or(Status::InvalidArgument)?;\n\
         \x20   if output.len < required {{\n\
         \x20       unsafe {{ written.write_unaligned(required) }};\n\
         \x20       return Err(Status::OutputTooSmall);\n\
         \x20   }}\n\
         \x20   if lending.reaches([required, 0]) {{ return Err(Status::OverlappingRanges); }}\n\
         \x20   let mut direct = Zeroizing::new([0u8; extrinsic::MAX_SIGNING_MESSAGE_BYTES]);\n\
         \x20   let mut digest = Zeroizing::new([0u8; hash::BLAKE2_256_BYTES]);\n\
         \x20   let signing_msg: &[u8] = if message::is_direct(payload_len) {{\n\
         \x20       let slot = direct.get_mut(..payload_len).ok_or(Status::RuntimeEncodeMismatch)?;\n\
         \x20       let mut sink = Sink::write(slot);\n\
         \x20       unsafe {{ crate::encode::encode_type_{call_id}(call_ptr.as_ptr().cast_const(), Depth::ROOT, &mut sink) }}.map_err(EncodeError::to_status)?;\n\
         \x20       unsafe {{ crate::extensions::encode_all_explicit(ext_ptr.as_ptr().cast_const(), &mut sink) }}.map_err(EncodeError::to_status)?;\n\
         \x20       unsafe {{ crate::extensions::encode_all_implicit(ext_ptr.as_ptr().cast_const(), &mut sink) }}.map_err(EncodeError::to_status)?;\n\
         \x20       direct.get(..payload_len).ok_or(Status::RuntimeEncodeMismatch)?\n\
         \x20   }} else {{\n\
         \x20       let mut sink = Sink::Blake2_256(Blake2b::EMPTY);\n\
         \x20       unsafe {{ crate::encode::encode_type_{call_id}(call_ptr.as_ptr().cast_const(), Depth::ROOT, &mut sink) }}.map_err(EncodeError::to_status)?;\n\
         \x20       unsafe {{ crate::extensions::encode_all_explicit(ext_ptr.as_ptr().cast_const(), &mut sink) }}.map_err(EncodeError::to_status)?;\n\
         \x20       unsafe {{ crate::extensions::encode_all_implicit(ext_ptr.as_ptr().cast_const(), &mut sink) }}.map_err(EncodeError::to_status)?;\n\
         \x20       if let Sink::Blake2_256(mut hasher) = sink {{\n\
         \x20           hasher.finalize_public(&mut digest);\n\
         \x20       }}\n\
         \x20       digest.as_slice()\n\
         \x20   }};\n\
         \x20   let mut account = Zeroizing::new([0u8; ss58::ACCOUNT_ID_BYTES]);\n\
         \x20   let mut sig_bytes = Zeroizing::new([0u8; N]);\n\
         \x20   let key_ref = unsafe {{ secret_ptr.as_ref() }};\n\
         \x20   let random_ref = entropy_ptr.map(|p| unsafe {{ p.as_ref() }});\n\
         \x20   identity(key_ref, random_ref, signing_msg, &mut account, &mut sig_bytes)?;\n\
         \x20   let signer = AddressSigner {{ address_tag: ADDRESS_TAG, address: Address::Id(&account), signature_tag: sig_tag, signature: to_sig(&sig_bytes) }};\n\
         \x20   let target = unsafe {{ output.zeroed_prefix(required, separated) }}.map_err(Status::extent)?;\n\
         \x20   unsafe {{ write_signed_frame(&signer, ext_ptr.as_ptr().cast_const(), ext_len, call_ptr.as_ptr().cast_const(), call_len, target) }}?;\n\
         \x20   unsafe {{ written.write_unaligned(required) }};\n\
         \x20   Ok(())\n\
         }}\n"
    )?;
    Ok(())
}

/// Descriptor for one signed extrinsic encoder export.
struct SignedExportSpec<'spec> {
    /// C export function name.
    fn_name: &'spec str,
    /// Base `bittensor_c` signature type name.
    sig_ty: &'static str,
    /// Index into `SIG_TAGS`.
    tag_index: usize,
    /// `MultiSignature` variant constructor path.
    variant: &'static str,
}

/// Builds the signature-scheme export descriptors for `names`.
fn signed_export_specs(
    names: &[String; header::SIGNATURE_SCHEMES],
) -> [SignedExportSpec<'_>; header::SIGNATURE_SCHEMES] {
    [
        SignedExportSpec {
            fn_name: &names[0],
            sig_ty: "Ed25519Signature",
            tag_index: 0,
            variant: "MultiSignature::Ed25519",
        },
        SignedExportSpec {
            fn_name: &names[1],
            sig_ty: "Sr25519Signature",
            tag_index: 1,
            variant: "MultiSignature::Sr25519",
        },
        SignedExportSpec {
            fn_name: &names[2],
            sig_ty: "EcdsaSignature",
            tag_index: 2,
            variant: "MultiSignature::Ecdsa",
        },
    ]
}

/// Emits the account and optional `MultiAddress::Raw` signed extrinsic encoder exports.
fn emit_signed_encode_exports(
    target: &Target<'_>,
    facts: &ExtrinsicFacts<'_>,
    output: &mut String,
) -> Result<(), EmitError> {
    let ext_ty = &target.extrinsic.extensions_type;
    let call_ty = target.catalog.outer_call_c_type();
    for spec in signed_export_specs(&target.extrinsic.encode_functions) {
        let SignedExportSpec { fn_name, sig_ty, tag_index, variant } = spec;
        writeln!(
            output,
            "#[unsafe(no_mangle)]\n\
             pub unsafe extern \"C\" fn {fn_name}(\n\
             \x20   extensions: Option<NonNull<{ext_ty}>>,\n\
             \x20   account_id: Option<NonNull<AccountId32>>,\n\
             \x20   signature: Option<NonNull<{sig_ty}>>,\n\
             \x20   call: Option<NonNull<{call_ty}>>,\n\
             \x20   out: MutSlice,\n\
             \x20   out_written: Option<NonNull<usize>>,\n\
             ) -> Status {{\n\
             \x20   support::status(unsafe {{ encode_signed_account(extensions, account_id, signature, call, out, out_written, SIG_TAGS[{tag_index}], |s| {variant}(&s.bytes)) }})\n\
             }}\n"
        )?;
    }
    if let Some(raw_fns) = &target.extrinsic.raw_address_encode_functions
        && facts.tags.raw_address.is_some()
    {
        for spec in signed_export_specs(raw_fns) {
            let SignedExportSpec { fn_name, sig_ty, tag_index, variant } = spec;
            writeln!(
                output,
                "#[unsafe(no_mangle)]\n\
                 pub unsafe extern \"C\" fn {fn_name}(\n\
                 \x20   extensions: Option<NonNull<{ext_ty}>>,\n\
                 \x20   raw_address: Slice,\n\
                 \x20   signature: Option<NonNull<{sig_ty}>>,\n\
                 \x20   call: Option<NonNull<{call_ty}>>,\n\
                 \x20   out: MutSlice,\n\
                 \x20   out_written: Option<NonNull<usize>>,\n\
                 ) -> Status {{\n\
                 \x20   support::status(unsafe {{ encode_signed_raw(extensions, raw_address, signature, call, out, out_written, SIG_TAGS[{tag_index}], |s| {variant}(&s.bytes)) }})\n\
                 }}\n"
            )?;
        }
    }
    Ok(())
}

/// Emits the three zeroizing extrinsic signer exports (`ed25519`, `sr25519`, `ecdsa`).
fn emit_signed_sign_exports(target: &Target<'_>, output: &mut String) -> Result<(), EmitError> {
    let ext_ty = &target.extrinsic.extensions_type;
    let call_ty = target.catalog.outer_call_c_type();
    let sign_ed = &target.extrinsic.sign_functions[0];
    let sign_sr = &target.extrinsic.sign_functions[1];
    let sign_ec = &target.extrinsic.sign_functions[2];
    writeln!(
        output,
        "#[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn {sign_ed}(\n\
         \x20   extensions: Option<NonNull<{ext_ty}>>,\n\
         \x20   call: Option<NonNull<{call_ty}>>,\n\
         \x20   seed: Option<NonNull<Ed25519Seed>>,\n\
         \x20   output: MutSlice,\n\
         \x20   out_written: Option<NonNull<usize>>,\n\
         ) -> Status {{\n\
         \x20   support::status(unsafe {{ sign_extrinsic::<64, _, _>(extensions, call, seed, None, output, out_written, SigningScheme::Ed25519, SIG_TAGS[0], |k, _, m, a, s| signers::ed25519_identity(k, m, a, s), |b| MultiSignature::Ed25519(b)) }})\n\
         }}\n\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn {sign_sr}(\n\
         \x20   extensions: Option<NonNull<{ext_ty}>>,\n\
         \x20   call: Option<NonNull<{call_ty}>>,\n\
         \x20   keypair: Option<NonNull<Sr25519Keypair>>,\n\
         \x20   entropy: Option<NonNull<Sr25519SigningEntropy>>,\n\
         \x20   output: MutSlice,\n\
         \x20   out_written: Option<NonNull<usize>>,\n\
         ) -> Status {{\n\
         \x20   support::status(unsafe {{ sign_extrinsic::<64, _, _>(extensions, call, keypair, entropy, output, out_written, SigningScheme::Sr25519, SIG_TAGS[1], |k, e, m, a, s| signers::sr25519_identity(k, e.ok_or(Status::InvalidArgument)?, m, a, s), |b| MultiSignature::Sr25519(b)) }})\n\
         }}\n\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn {sign_ec}(\n\
         \x20   extensions: Option<NonNull<{ext_ty}>>,\n\
         \x20   call: Option<NonNull<{call_ty}>>,\n\
         \x20   private_key: Option<NonNull<EcdsaPrivateKey>>,\n\
         \x20   output: MutSlice,\n\
         \x20   out_written: Option<NonNull<usize>>,\n\
         ) -> Status {{\n\
         \x20   support::status(unsafe {{ sign_extrinsic::<65, _, _>(extensions, call, private_key, None, output, out_written, SigningScheme::Ecdsa, SIG_TAGS[2], |k, _, m, a, s| signers::ecdsa_identity(k, m, a, s), |b| MultiSignature::Ecdsa(b)) }})\n\
         }}\n"
    )?;
    Ok(())
}
