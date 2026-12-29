//! Standalone C implementation package emitter (`c/` + `link_root/`).
//!
//! Emits two standalone `#![no_std]` Cargo packages (`<crate_name>-c` and
//! `<crate_name>-link-root`) implementing every `extern "C"` function declared in the lowered C
//! header with static-dispatch SCALE codecs, full admission, overlap rejection, failure
//! atomicity, and zero surviving panic paths.

extern crate alloc;

use alloc::collections::BTreeSet;
use core::fmt;

use crate::admission::Admitted;
use crate::growth::{self, GrowError};
use crate::header::Target;
use crate::header::function::Declaration;
use crate::rust::{DependencySource, File};

mod carriers;
mod codecs;
mod manifests;
mod operations;
mod runtime_extrinsic;
mod support_source;

/// Maximum files emitted by one standalone package generation.
pub const MAX_FILES: usize = 128;

/// Reasons standalone C package emission failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmitError {
    /// A formatting write failed.
    Format(fmt::Error),
    /// A collection exceeded its growth limit.
    Growth(GrowError),
    /// The admitted model and lowered C target disagreed or held an unsupported form.
    Malformed,
    /// One or more header C declarations were not emitted as `extern "C"` functions.
    UnloweredExports {
        /// Number of missing exports.
        count: usize,
        /// First missing C symbol name.
        first: String,
    },
}

impl From<fmt::Error> for EmitError {
    fn from(error: fmt::Error) -> Self {
        Self::Format(error)
    }
}

/// Emits the standalone `c/` and `link_root/` Cargo packages implementing every C function
/// declared in `target`.
pub fn emit(
    admitted: Admitted<'_, '_>,
    target: &Target<'_>,
    deps: &DependencySource,
) -> Result<Vec<File>, EmitError> {
    let model = admitted.model();
    let carrier_plan = carriers::render(target)?;
    let codecs = codecs::render(model, target, &carrier_plan)?;
    let ops = operations::render(model, target, &carrier_plan)?;
    let ext = runtime_extrinsic::render(model, target, &carrier_plan)?;
    let mut files = growth::with_room(18, MAX_FILES).map_err(EmitError::Growth)?;
    push_file(&mut files, "c/Cargo.toml", manifests::c_manifest(target, deps)?)?;
    push_file(&mut files, "link_root/Cargo.toml", manifests::link_root_manifest(target, deps)?)?;
    push_file(&mut files, "link_root/src/lib.rs", manifests::link_root_lib(target))?;
    push_file(&mut files, "c/src/lib.rs", manifests::c_lib(target)?)?;
    push_file(&mut files, "c/src/support.rs", support_source::render())?;
    push_file(&mut files, "c/src/types.rs", carrier_plan.source)?;
    push_file(&mut files, "c/src/encode.rs", codecs.encode)?;
    push_file(&mut files, "c/src/decode.rs", codecs.decode)?;
    push_file(&mut files, "c/src/skip.rs", codecs.skip)?;
    push_file(&mut files, "c/src/cursors.rs", ops.cursors)?;
    push_file(&mut files, "c/src/calls.rs", ops.calls)?;
    push_file(&mut files, "c/src/storage.rs", ops.storage)?;
    push_file(&mut files, "c/src/constants.rs", ops.constants)?;
    push_file(&mut files, "c/src/events.rs", ops.events)?;
    push_file(&mut files, "c/src/apis.rs", ops.apis)?;
    push_file(&mut files, "c/src/extensions.rs", ext.extensions)?;
    push_file(&mut files, "c/src/extrinsic.rs", ext.extrinsic)?;
    verify_exports(target, &files)?;
    Ok(files)
}

/// Appends one generated file within [`MAX_FILES`].
fn push_file(files: &mut Vec<File>, path: &str, text: String) -> Result<(), EmitError> {
    growth::push(files, File { path: String::from(path), text }, MAX_FILES)
        .map_err(EmitError::Growth)
}

/// Verifies every function declared in `target.declarations` is exported exactly once by `files`.
fn verify_exports(target: &Target<'_>, files: &[File]) -> Result<(), EmitError> {
    let mut emitted: BTreeSet<String> = BTreeSet::new();
    for file in files {
        if !file.path.starts_with("c/src/") {
            continue;
        }
        for line in file.text.lines() {
            let Some((_, rest)) = line.split_once("extern \"C\" fn ") else { continue };
            let name: String =
                rest.chars().take_while(|&ch| ch == '_' || ch.is_ascii_alphanumeric()).collect();
            if !emitted.insert(name) {
                return Err(EmitError::Malformed);
            }
        }
    }
    let mut missing_count: usize = 0;
    let mut first_missing = None;
    for declaration in &target.declarations {
        if let Declaration::Function(function) = declaration
            && !emitted.contains(&function.name)
        {
            missing_count = missing_count.saturating_add(1);
            if first_missing.is_none() {
                first_missing = Some(function.name.clone());
            }
        }
    }
    if let Some(first) = first_missing {
        return Err(EmitError::UnloweredExports { count: missing_count, first });
    }
    Ok(())
}

/// Formats `bytes` as a Rust byte-array literal `&[0x01, 0x02, ...]`.
pub(crate) fn byte_slice_literal(bytes: &[u8]) -> Result<String, EmitError> {
    let mut output = String::with_capacity(bytes.len().saturating_mul(6).saturating_add(4));
    output.push_str("&[");
    for (index, &byte) in bytes.iter().enumerate() {
        if index != 0 {
            output.push_str(", ");
        }
        fmt::Write::write_fmt(&mut output, format_args!("0x{byte:02X}"))?;
    }
    output.push(']');
    Ok(output)
}

/// Returns the Rust module-visible type expression for a C type name from the header.
pub(crate) fn rust_type_for_c(c_name: &str) -> String {
    match c_name {
        "BtBool" | "uint8_t" => String::from("u8"),
        "uint16_t" => String::from("u16"),
        "uint32_t" => String::from("u32"),
        "uint64_t" => String::from("u64"),
        "int8_t" => String::from("i8"),
        "int16_t" => String::from("i16"),
        "int32_t" => String::from("i32"),
        "int64_t" => String::from("i64"),
        "size_t" => String::from("usize"),
        "BtSlice" => String::from("bittensor_c::slice::Slice"),
        "BtMutSlice" => String::from("bittensor_c::slice::MutSlice"),
        "BtAccountId32" => String::from("bittensor_c::crypto::account_ids::AccountId32"),
        "BtH160" => String::from("bittensor_c::evm::H160"),
        "BtH256" => String::from("bittensor_c::crypto::ecdsa::H256"),
        "BtU128" => String::from("bittensor_c::scale::U128"),
        "BtI128" => String::from("bittensor_c::scale::I128"),
        "BtU256" => String::from("bittensor_c::scale::U256"),
        "BtI256" => String::from("bittensor_c::scale::I256"),
        "BtNetUid" => String::from("bittensor_c::subtensor::weights::NetUid"),
        "BtNetUidStorageIndex" => {
            String::from("bittensor_c::subtensor::weights::NetUidStorageIndex")
        }
        "BtRuntimeOptionalEra" => {
            String::from("bittensor_c::runtime::mortality::RuntimeOptionalEra")
        }
        "BtExtrinsicPart" => String::from("bittensor_c::runtime::walk::ExtrinsicPart"),
        "BtEd25519Seed" => String::from("bittensor_c::crypto::ed25519::Ed25519Seed"),
        "BtEd25519Signature" => String::from("bittensor_c::crypto::ed25519::Ed25519Signature"),
        "BtSr25519Keypair" => String::from("bittensor_c::crypto::sr25519::Sr25519Keypair"),
        "BtSr25519SigningEntropy" => {
            String::from("bittensor_c::crypto::sr25519::Sr25519SigningEntropy")
        }
        "BtSr25519Signature" => String::from("bittensor_c::crypto::sr25519::Sr25519Signature"),
        "BtEcdsaPrivateKey" => String::from("bittensor_c::crypto::ecdsa::EcdsaPrivateKey"),
        "BtEcdsaSignature" => String::from("bittensor_c::crypto::ecdsa::EcdsaSignature"),
        other => format!("crate::types::{other}"),
    }
}

/// Returns the Rust field identifier for a C field name, sharing Rust 2024 escaping rules with
/// [`crate::rust_emit::rust_ident`].
pub(crate) fn rust_field_ident(c_field: &str) -> String {
    crate::rust_emit::rust_ident(c_field)
}
