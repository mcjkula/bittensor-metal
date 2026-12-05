//! The fixtures in the order the C programs' header declares them: the pinned metadata and its
//! offsets, the bit-sequence and proof-occurrence fixtures, the proof, state, header, preimage,
//! Shield and order vectors, and the vectors of the hashes, keys and EVM transactions.

use metadata::decode::census;
use metadata::decode::extrinsic::ExtensionOrder;
use metadata::decode::open::Metadata;
use metadata::registry::{Primitive, TypeDef, TypeId};
use vectors::table::{Row, Table};
use vectors::{
    call_preimage, crypto, evm, foreign, metadata_proof, regression, shield, signing, state_proof,
    versioned_order,
};

use crate::emit::{self, Emitter};
use crate::error::FixtureError;
use crate::{bits, transactions};

/// Bytes between the start of the path of the `u8` primitive and its first segment's text.
const U8_PATH_SEGMENT_SKIP: usize = 2;

/// The fields of an order vector, in the order of `OrderFixture`.
const ORDER_FIELDS: [&str; 6] = [
    "encoded",
    "signer",
    "wrapped",
    "readable_payload",
    "readable_message",
    "readable_ed25519_signature",
];

/// Returns the texts of `c_fixtures.h` and `c_fixtures.c`.
pub(crate) fn generate() -> Result<Emitter, FixtureError> {
    let mut output = Emitter::EMPTY;
    output.header_text(
        "#ifndef C_FIXTURES_H\n#define C_FIXTURES_H\n#include \"bittensor_metal.h\"\n",
    );
    output.source_text("#include \"c_fixtures.h\"\n#include <string.h>\n");
    output.bytes("metadata_bytes", subtensor_metadata::METADATA)?;
    output.bytes("metadata_spec452_bytes", vectors::metadata::SUBTENSOR_SPEC452_V16)?;
    metadata_offsets(&mut output)?;
    output.bytes("rococo_v15", vectors::metadata::ROCOCO_V15)?;
    bits::bit_sequences(&mut output)?;
    bits::proof_occurrences(&mut output)?;
    proofs(&mut output)?;
    preimages(&mut output)?;
    orders(&mut output)?;
    hashes(&mut output)?;
    keys(&mut output)?;
    transactions::evm(&mut output)?;
    output.header_text("#endif\n");
    Ok(output)
}

/// Returns the first row of `table`.
pub(crate) fn first(table: Table) -> Result<Row, FixtureError> {
    emit::row(table.rows(), None)
}

/// Returns where `part` starts within `whole`.
pub(crate) fn offset_in(whole: &[u8], part: &[u8]) -> Result<usize, FixtureError> {
    part.as_ptr().addr().checked_sub(whole.as_ptr().addr()).ok_or(FixtureError::Overflow)
}

/// Defines where the extrinsic versions, the extension versions, the name of the `Ecdsa`
/// signature and the path of the `u8` primitive lie in the pinned metadata.
fn metadata_offsets(output: &mut Emitter) -> Result<(), FixtureError> {
    let mut workspace = vec![
        0_u8;
        census::workspace_len(subtensor_metadata::METADATA)
            .map_err(FixtureError::Size)?
    ];
    let source =
        Metadata::init(subtensor_metadata::METADATA, &mut workspace).map_err(FixtureError::Open)?;
    let extrinsic = source.extrinsic().map_err(FixtureError::Query)?;
    let versions = offset_in(subtensor_metadata::METADATA, extrinsic.header.supported_versions)?;
    output.header(format_args!("#define METADATA_EXTRINSIC_VERSIONS_OFFSET {versions}u\n"))?;
    let ExtensionOrder::Indexed(extension_versions) = extrinsic.extension_order else {
        return Err(FixtureError::MissingItem);
    };
    let extension = offset_in(subtensor_metadata::METADATA, extension_versions.bytes)?;
    output.header(format_args!("#define METADATA_EXTENSION_VERSION_OFFSET {extension}u\n"))?;
    let ecdsa = source
        .variant_by_name(extrinsic.header.signature_ty, b"Ecdsa")
        .map_err(FixtureError::Variant)?;
    let ecdsa_name =
        offset_in(subtensor_metadata::METADATA, ecdsa.ok_or(FixtureError::MissingItem)?.name)?;
    output.header(format_args!("#define METADATA_ECDSA_NAME_OFFSET {ecdsa_name}u\n"))?;
    for index in 0..source.type_count() {
        let ty = source.resolve(TypeId::new(index)).map_err(FixtureError::Query)?;
        if ty.type_def == TypeDef::Primitive(Primitive::U8) {
            let path = offset_in(subtensor_metadata::METADATA, ty.path.bytes())?;
            let segment = path.checked_add(U8_PATH_SEGMENT_SKIP).ok_or(FixtureError::Overflow)?;
            output.header(format_args!("#define METADATA_U8_PRIMITIVE_OFFSET {segment}u\n"))?;
            return Ok(());
        }
    }
    Err(FixtureError::MissingItem)
}

/// Defines the RFC-0078 proof vectors, the state proof, the block header and its transaction
/// proof nodes.
fn proofs(output: &mut Emitter) -> Result<(), FixtureError> {
    let current = first(metadata_proof::CURRENT)?;
    output.field("metadata_proof_sha256", &current, "proof_sha256")?;
    let proof_bytes: u64 = emit::unsigned(&current, "proof_bytes")?;
    output.header(format_args!("#define METADATA_PROOF_BYTES {proof_bytes}u\n"))?;
    for field in ["call", "extension", "implicit", "digest"] {
        output.field_fmt(format_args!("metadata_{field}"), &current, field)?;
    }
    let transaction = first(metadata_proof::TRANSACTION)?;
    for field in ["call", "extension", "implicit", "proof", "digest"] {
        output.field_fmt(format_args!("proof_transaction_{field}"), &transaction, field)?;
    }
    let state = first(state_proof::LAYOUT_V1)?;
    output.field("state_root", &state, "state_root")?;
    output.field("storage_key", &state, "key")?;
    output.field("storage_value", &state, "value")?;
    output.slices("state_nodes", emit::cell(&state, "proof_nodes")?)?;
    let header = first(signing::TRANSACTION)?;
    for field in [
        "block_hash",
        "parent_hash",
        "state_root",
        "extrinsics_root",
        "encoded_digest",
        "extension",
        "implicit",
        "encoded_header",
    ] {
        output.field_fmt(format_args!("header_{field}"), &header, field)?;
    }
    let number: u64 = emit::unsigned(&header, "block_number")?;
    output.header(format_args!("#define HEADER_BLOCK_NUMBER UINT64_C({number})\n"))?;
    output
        .slices("header_state_nodes", emit::cell(&header, "last_runtime_upgrade_proof_nodes")?)?;
    Ok(())
}

/// Defines the call preimage, its hash, the calls that contain it, and the Shield transaction.
fn preimages(output: &mut Emitter) -> Result<(), FixtureError> {
    let preimage = first(call_preimage::PREIMAGE)?;
    output.field("preimage_call", &preimage, "preimage")?;
    output.field("preimage_hash", &preimage, "call_hash")?;
    output.field("preimage_root", &first(call_preimage::ROOTS)?, "call")?;
    let count = call_preimage::ROOTS.rows().count();
    output.header_text(
        "typedef struct PreimageRootFixture { uint8_t kind; BittensorMetalSlice call; } PreimageRootFixture;\n",
    );
    output.header(format_args!(
        "extern const PreimageRootFixture preimage_root_fixtures[{count}];\n"
    ))?;
    for (index, root) in call_preimage::ROOTS.rows().enumerate() {
        output.field_fmt(format_args!("preimage_root_{index}"), &root, "call")?;
    }
    output.source_text("const PreimageRootFixture preimage_root_fixtures[] = {\n");
    for (index, root) in call_preimage::ROOTS.rows().enumerate() {
        let kind: u8 = emit::unsigned(&root, "kind")?;
        output.source(format_args!(
            "{{{kind}, {{preimage_root_{index}, sizeof(preimage_root_{index})}}}},\n"
        ))?;
    }
    output.source_text("};\n");
    let transaction = first(shield::TRANSACTION)?;
    for field in ["outer_call", "outer_extension", "outer_implicit", "encoded_next_key"] {
        output.field_fmt(format_args!("shield_{field}"), &transaction, field)?;
    }
    output.slices("shield_state_nodes", emit::cell(&transaction, "state_proof_nodes")?)?;
    let expires: u64 = emit::unsigned(&transaction, "next_key_expires_at")?;
    output.header(format_args!("#define SHIELD_NEXT_KEY_EXPIRES_AT UINT64_C({expires})\n"))?;
    Ok(())
}

/// Defines the versioned order vectors and their table.
fn orders(output: &mut Emitter) -> Result<(), FixtureError> {
    output.header_text("typedef struct OrderFixture {\n");
    for field in ORDER_FIELDS {
        output.header(format_args!("BittensorMetalSlice {field};\n"))?;
    }
    let count = versioned_order::ORDERS.rows().count();
    output.header(format_args!(
        "}} OrderFixture;\nextern const OrderFixture order_fixtures[{count}];\n"
    ))?;
    for (index, order) in versioned_order::ORDERS.rows().enumerate() {
        for field in ORDER_FIELDS {
            let value = emit::cell(&order, field)?;
            if !value.as_str().is_empty() {
                output.hex_fmt(format_args!("order_{index}_{field}"), value)?;
            }
        }
    }
    output.source_text("const OrderFixture order_fixtures[] = {\n");
    for (index, order) in versioned_order::ORDERS.rows().enumerate() {
        output.source_text("{\n");
        for field in ORDER_FIELDS {
            if emit::cell(&order, field)?.as_str().is_empty() {
                output.source(format_args!(".{field} = {{NULL, 0}},\n"))?;
            } else {
                output.source(format_args!(
                    ".{field} = {{order_{index}_{field}, sizeof(order_{index}_{field})}},\n"
                ))?;
            }
        }
        output.source_text("},\n");
    }
    output.source_text("};\n");
    Ok(())
}

/// Defines one input and digest of each hash.
fn hashes(output: &mut Emitter) -> Result<(), FixtureError> {
    for (name, table) in [
        ("blake2b", crypto::BLAKE2B),
        ("keccak_256", crypto::KECCAK256),
        ("sha256", crypto::SHA256),
        ("sha3_256", crypto::SHA3_256),
    ] {
        let second = table.rows().nth(1).ok_or(FixtureError::MissingRow)?;
        output.field_fmt(format_args!("{name}_input"), &second, "input")?;
        if name == "blake2b" {
            output.field("blake2b_128", &second, "digest_128")?;
            output.field("blake2b_256", &second, "digest_256")?;
        } else {
            output.field_fmt(format_args!("{name}_digest"), &second, "digest")?;
        }
    }
    let twox = first(regression::TWOX128)?;
    output.bytes("twox_input", emit::cell(&twox, "input")?.as_str().as_bytes())?;
    output.field("twox_digest", &twox, "expected")?;
    let twox_256 = first(crypto::TWOX256)?;
    output.field("twox_256_input", &twox_256, "input")?;
    output.field("twox_256_digest", &twox_256, "digest")?;
    Ok(())
}

/// Defines the vectors of the keys, signatures, mnemonics, Drand, timelock, ML-KEM, Shield
/// ciphertexts, ECDSA and the hotkey association.
fn keys(output: &mut Emitter) -> Result<(), FixtureError> {
    let ed25519 = crypto::ED25519.rows().nth(1).ok_or(FixtureError::MissingRow)?;
    for field in ["seed", "public", "message", "signature"] {
        output.field_fmt(format_args!("ed25519_{field}"), &ed25519, field)?;
    }
    output.field("ed25519_derived_public", &first(crypto::ED25519_DERIVE)?, "public")?;
    // reason: the derivation table lists the hard derivation and then the soft one.
    for (kind, derive) in ["hard", "soft"].into_iter().zip(crypto::SR25519_DERIVE.rows()) {
        output.field_fmt(format_args!("sr25519_{kind}_seed"), &derive, "parent_seed")?;
        output.field_fmt(format_args!("sr25519_{kind}_cc"), &derive, "cc")?;
        output.field_fmt(format_args!("sr25519_{kind}_public"), &derive, "child_public")?;
    }
    let mnemonic = first(crypto::ENTROPY_TO_MNEMONIC)?;
    output.field("mnemonic_entropy", &mnemonic, "entropy")?;
    output.bytes("mnemonic_text", emit::cell(&mnemonic, "mnemonic")?.as_str().as_bytes())?;
    output.field("mnemonic_seed", &mnemonic, "seed")?;
    group(
        foreign::SR25519_SIGN,
        "caller_entropy",
        "sr25519_",
        &["seed", "public", "ctx", "msg", "entropy", "signature"],
        output,
    )?;
    group(
        foreign::QUICKNET_VERIFY,
        "valid_round_1000",
        "drand_",
        &["public_key", "signature", "randomness"],
        output,
    )?;
    let weights = emit::row(foreign::WEIGHTS_TLOCK_PAYLOAD.rows(), Some("current"))?;
    output.field("weights_payload", &weights, "scale")?;
    output.field("weights_hotkey", &weights, "hotkey")?;
    group(
        foreign::FULLIDENT_NONZERO_SCALAR,
        "nonzero_scalar",
        "fullident_nonzero_",
        &["public_key", "t_ark_le", "aes_key", "nonce", "plaintext", "ciphertext_ark"],
        output,
    )?;
    group(foreign::ML_KEM768, "sequential", "mlkem_", &["d", "z", "ek", "dk"], output)?;
    group(
        foreign::SHIELD_CIPHERTEXTS,
        "small",
        "shield_",
        &["m", "nonce", "plaintext", "ciphertext"],
        output,
    )?;
    group(
        foreign::SHIELD_CIPHERTEXTS,
        "exact_max",
        "shield_exact_max_",
        &["m", "nonce", "ciphertext"],
        output,
    )?;
    evm_keys(output)
}

/// Defines `prefix` followed by each of `fields` as that hex field of the row `id` of `table`.
fn group(
    table: Table,
    id: &str,
    prefix: &str,
    fields: &[&'static str],
    output: &mut Emitter,
) -> Result<(), FixtureError> {
    let vector = emit::row(table.rows(), Some(id))?;
    for &field in fields {
        output.field_fmt(format_args!("{prefix}{field}"), &vector, field)?;
    }
    Ok(())
}

/// Defines the ECDSA, account and hotkey association vectors.
fn evm_keys(output: &mut Emitter) -> Result<(), FixtureError> {
    let ecdsa = first(evm::ECDSA)?;
    for field in [
        "private_key",
        "message_hash",
        "signature",
        "compressed_public_key",
        "uncompressed_public_key",
        "h160",
    ] {
        output.field_fmt(format_args!("ecdsa_{field}"), &ecdsa, field)?;
    }
    let h160 = first(evm::H160)?;
    output.field("evm_account", &h160, "account_id")?;
    output.field("evm_address", &h160, "h160")?;
    let association = first(evm::ASSOCIATION)?;
    for field in ["hotkey", "message_hash", "private_key", "signature_v27", "evm_address"] {
        output.field_fmt(format_args!("association_{field}"), &association, field)?;
    }
    let block: u64 = emit::unsigned(&association, "block_number")?;
    output.header(format_args!("#define ASSOCIATION_BLOCK_NUMBER UINT64_C({block})\n"))?;
    Ok(())
}
