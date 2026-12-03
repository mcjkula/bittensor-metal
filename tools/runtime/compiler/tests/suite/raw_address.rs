//! `MultiAddress::Raw` tag resolution, conditional code generation, and dynamic agreement tests.

use metadata::decode::open::Metadata;
use metadata::registry::{Primitive, TypeDef, TypeId};
use runtime::extrinsic::encoding::{EncodingError, VariantError};
use runtime::extrinsic::message::Payload;
use runtime::extrinsic::signed::in_place::{self, Placed};
use runtime::extrinsic::signed::{self, Address, AddressSigner, MultiSignature};
use runtime_compiler::admission::{self, AdmissionError};
use runtime_compiler::header;
use runtime_compiler::model::construction::ConstructionError;
use runtime_compiler::model::operation::{OperationDefinition, SignedTags};
use runtime_compiler::model::{self, DeriveError, Model};
use runtime_compiler::rust::{self, File};

use crate::patch;

/// Path of `sp_runtime::multiaddress::MultiAddress`.
const MULTI_ADDRESS_PATH: &[&[u8]] = &[b"sp_runtime", b"multiaddress", b"MultiAddress"];

/// Sample `System::remark([1, 2, 3])` call bytes on the pinned Subtensor metadata.
const REMARK_CALL: [u8; 6] = [0, 0, 12, 1, 2, 3];

/// Explicit extension bytes matching the pinned Subtensor metadata (immortal, nonce 0, tip 0,
/// metadata hash disabled).
const EXPLICIT_EXTENSION: [u8; 4] = [0, 0, 0, 0];

/// Subtensor `MultiAddress::Raw` proof payload lengths: Hashed v1, Falcon-512, Falcon-1024,
/// and ML-DSA-65.
const RAW_ADDRESS_LENGTHS: [usize; 4] = [106, 1_669, 3_179, 5_367];

/// Prime modulus used to build deterministic non-zero raw address bytes.
const PATTERN_MODULUS: usize = 251;

/// Returns the extrinsic `SignedTags` of `model`.
fn signed_tags(model: &Model<'_>) -> SignedTags {
    for operation in &model.operations {
        if let OperationDefinition::Extrinsic { supported_versions: _, parameters: _, tags } =
            operation.definition
        {
            return tags;
        }
    }
    panic!("model has no extrinsic operation");
}

/// Returns deterministic non-zero raw address bytes of `len`.
fn raw_address_bytes(len: usize) -> Vec<u8> {
    (0..len)
        .map(|index| {
            let reduced = index.checked_rem(PATTERN_MODULUS).unwrap();
            u8::try_from(reduced.checked_add(1).unwrap()).unwrap()
        })
        .collect()
}

/// Returns the implicit extension bytes for the pinned Subtensor metadata.
fn pinned_implicit() -> Vec<u8> {
    let mut implicit = Vec::with_capacity(73);
    implicit.extend_from_slice(&subtensor_metadata::SPEC_VERSION.to_le_bytes());
    implicit.extend_from_slice(&subtensor_metadata::TRANSACTION_VERSION.to_le_bytes());
    implicit.extend_from_slice(&[0_u8; 65]);
    implicit
}

/// Copies `source` into `destination`, which has the same length.
fn write_bytes(destination: &mut [u8], source: &[u8]) {
    assert_eq!(destination.len(), source.len());
    // reason: both slices have the exact same length, checked above.
    for (slot, &byte) in destination.iter_mut().zip(source) {
        *slot = byte;
    }
}

/// Renders the Rust files and C header for `bytes`.
fn compile_bytes(bytes: &[u8]) -> (SignedTags, Option<[String; 3]>, String, Vec<File>) {
    let mut workspace = Vec::new();
    let metadata = patch::open(bytes, &mut workspace);
    let model = model::derive(&metadata).unwrap();
    let tags = signed_tags(&model);
    let admitted = admission::admit(&model).unwrap();
    let target = header::lower(admitted.model()).unwrap();
    let header_text = patch::rendered(&target);
    let functions = target.extrinsic.raw_address_encode_functions.clone();
    let files = rust::render(&rust::lower(admitted, &target, &metadata).unwrap(), &target).unwrap();
    (tags, functions, header_text, files)
}

/// Replaces the tag byte of `MultiAddress::Raw` in the pinned metadata with `replacement`.
fn with_raw_tag(replacement: u8) -> Vec<u8> {
    let mut workspace = Vec::new();
    let source = patch::open(subtensor_metadata::METADATA, &mut workspace);
    let address_id = patch::type_by_path(&source, MULTI_ADDRESS_PATH);
    let TypeDef::Variant(variants) = source.resolve(address_id).unwrap().type_def else {
        panic!("MultiAddress is not a variant");
    };
    let raw = variants.by_name(b"Raw").unwrap().unwrap();
    let fields = raw.fields.bytes();
    let tag_at = patch::after(patch::offset_in(subtensor_metadata::METADATA, fields), fields.len());
    assert_eq!(subtensor_metadata::METADATA[tag_at], raw.index);
    assert!(variants.by_index(replacement).unwrap().is_none());
    let mut bytes = Vec::from(subtensor_metadata::METADATA);
    bytes[tag_at] = replacement;
    bytes
}

/// Renames `MultiAddress::Raw` to `Alt` (same byte length) so `MultiAddress` lacks a `Raw`
/// variant.
fn without_raw_variant() -> Vec<u8> {
    let mut workspace = Vec::new();
    let source = patch::open(subtensor_metadata::METADATA, &mut workspace);
    let address_id = patch::type_by_path(&source, MULTI_ADDRESS_PATH);
    let TypeDef::Variant(variants) = source.resolve(address_id).unwrap().type_def else {
        panic!("MultiAddress is not a variant");
    };
    let raw = variants.by_name(b"Raw").unwrap().unwrap();
    let name_at = patch::offset_in(subtensor_metadata::METADATA, raw.name);
    let mut bytes = Vec::from(subtensor_metadata::METADATA);
    patch::write_at(&mut bytes, name_at, b"Alt");
    bytes
}

/// Replaces `MultiAddress::Raw`'s field type id with a `u32` primitive to test schema rejection.
fn with_malformed_raw_variant() -> Vec<u8> {
    let mut workspace = Vec::new();
    let source = patch::open(subtensor_metadata::METADATA, &mut workspace);
    let u32_id = (0..source.type_count())
        .map(TypeId::new)
        .find(|&id| source.resolve_definition(id) == Ok(TypeDef::Primitive(Primitive::U32)))
        .unwrap();
    let address_id = patch::type_by_path(&source, MULTI_ADDRESS_PATH);
    let TypeDef::Variant(variants) = source.resolve(address_id).unwrap().type_def else {
        panic!("MultiAddress is not a variant");
    };
    let raw = variants.by_name(b"Raw").unwrap().unwrap();
    let field_bytes = raw.fields.bytes();
    let field_start = patch::offset_in(subtensor_metadata::METADATA, field_bytes);
    assert_eq!(subtensor_metadata::METADATA[field_start], 0);
    let ty_start = patch::after(field_start, 1);
    let (ty_len, old_ty) = patch::read_compact(&subtensor_metadata::METADATA[ty_start..]);
    assert_ne!(old_ty, u32_id.get());
    let mut bytes = Vec::from(&subtensor_metadata::METADATA[..ty_start]);
    patch::push_compact(&mut bytes, u32_id.get());
    bytes.extend_from_slice(&subtensor_metadata::METADATA[patch::after(ty_start, ty_len)..]);
    bytes
}

#[test]
fn raw_address_tag_resolves_from_metadata_and_emits_rust_and_c_encoders() {
    let (tags, functions, _, files) = compile_bytes(subtensor_metadata::METADATA);
    assert_eq!(tags.address, 0);
    assert_eq!(tags.raw_address, Some(2));
    assert_eq!(tags.signatures, [0, 1, 2]);
    assert_eq!(
        functions,
        Some([
            String::from("bittensor_metal_node_subtensor_extrinsic_ed25519_raw_address_encode"),
            String::from("bittensor_metal_node_subtensor_extrinsic_sr25519_raw_address_encode"),
            String::from("bittensor_metal_node_subtensor_extrinsic_ecdsa_raw_address_encode"),
        ])
    );
    let native = files.iter().find(|file| file.path == "interface/src/extrinsic.rs").unwrap();
    assert!(native.text.contains("const RAW_TAG: u8 = 2;"));
    assert!(native.text.contains("pub const RAW_ADDRESS_TAG: Option<u8> = Some(RAW_TAG);"));
    assert!(native.text.contains("pub fn raw_address_encoded_len("));
    assert!(native.text.contains("pub fn encode_raw_address_into("));
    assert!(native.text.contains("signed::encoded_len_with_raw_address("));
    assert!(native.text.contains("signed::write_address_parts("));
    let raw_c =
        files.iter().find(|file| file.path == "c/src/extrinsic/signed/raw_address.rs").unwrap();
    assert!(raw_c.text.contains("extrinsic::signed::encoded_len_with_raw_address("));
    assert!(raw_c.text.contains("Address::Raw(raw_bytes)"));
    assert!(raw_c.text.contains("signed::publish_address("));
    for scheme in ["ed25519", "sr25519", "ecdsa"] {
        let name = format!("bittensor_metal_node_subtensor_extrinsic_{scheme}_raw_address_encode");
        assert!(raw_c.text.contains(&name));
    }

    let moved_bytes = with_raw_tag(77);
    let (moved_tags, _, _, moved_files) = compile_bytes(&moved_bytes);
    assert_eq!(moved_tags.raw_address, Some(77));
    let moved_native =
        moved_files.iter().find(|file| file.path == "interface/src/extrinsic.rs").unwrap();
    assert!(moved_native.text.contains("const RAW_TAG: u8 = 77;"));
    let moved_c = moved_files
        .iter()
        .find(|file| file.path == "c/src/extrinsic/signed/raw_address.rs")
        .unwrap();
    assert!(moved_c.text.contains("[77, 0]"));
    assert!(moved_c.text.contains("[77, 1]"));
    assert!(moved_c.text.contains("[77, 2]"));
}

#[test]
fn absent_raw_variant_omits_raw_address_encoders() {
    let absent_bytes = without_raw_variant();
    let (tags, functions, header_text, files) = compile_bytes(&absent_bytes);
    assert_eq!(tags.raw_address, None);
    assert_eq!(functions, None);
    assert!(!header_text.contains("raw_address_encode"));
    let native = files.iter().find(|file| file.path == "interface/src/extrinsic.rs").unwrap();
    assert!(native.text.contains("pub const RAW_ADDRESS_TAG: Option<u8> = None;"));
    assert!(!native.text.contains("encode_raw_address_into"));
    assert!(!native.text.contains("raw_address_encoded_len"));
    assert!(!files.iter().any(|file| file.path == "c/src/extrinsic/signed/raw_address.rs"));
}

#[test]
fn malformed_raw_address_variant_is_rejected_by_derivation_and_admission() {
    let malformed_bytes = with_malformed_raw_variant();
    let mut workspace = Vec::new();
    let metadata = patch::open(&malformed_bytes, &mut workspace);
    let expected = EncodingError::InvalidVariant(VariantError::MetadataMismatch);
    assert_eq!(
        model::derive(&metadata).unwrap_err(),
        DeriveError::Construction(ConstructionError::Encoding(expected))
    );

    let mut base_workspace = Vec::new();
    let base = patch::open(subtensor_metadata::METADATA, &mut base_workspace);
    let mut mutated_model = model::derive(&base).unwrap();
    let address_id = patch::type_by_path(&base, MULTI_ADDRESS_PATH);
    let address_index = usize::try_from(mutated_model.type_index(address_id).unwrap()).unwrap();
    let malformed_address = metadata.resolve(address_id).unwrap();
    mutated_model.types[address_index].source = malformed_address;
    assert_eq!(
        admission::admit(&mutated_model),
        Err(AdmissionError::InvalidSignedEncoding(expected))
    );
}

/// Verifies Rust and C raw-address delegation match dynamic `encode_address` for one case.
fn verify_raw_delegation(
    metadata: &Metadata<'_>,
    payload: &Payload<'_>,
    signer: &AddressSigner<'_>,
    raw: &[u8],
) {
    let scheme = signer.signature.scheme();
    let required = signed::encoded_len_with_raw_address(
        raw.len(),
        scheme,
        EXPLICIT_EXTENSION.len(),
        REMARK_CALL.len(),
    )
    .unwrap();
    let mut dynamic_output = vec![0_u8; required];
    let dynamic_len = signed::encode_address(
        metadata,
        payload,
        Address::Raw(raw),
        signer.signature,
        &mut dynamic_output,
    )
    .unwrap();
    assert_eq!(dynamic_len, required);

    let mut rust_output = vec![0_u8; required];
    let rust_len =
        signed::write_address_parts(signer, &EXPLICIT_EXTENSION, &REMARK_CALL, &mut rust_output)
            .unwrap();
    assert_eq!(rust_len, required);
    assert_eq!(rust_output, dynamic_output);

    let mut c_output = vec![0_u8; required];
    let call_start = required.checked_sub(REMARK_CALL.len()).unwrap();
    let extension_start = call_start.checked_sub(EXPLICIT_EXTENSION.len()).unwrap();
    write_bytes(&mut c_output[call_start..], &REMARK_CALL);
    write_bytes(&mut c_output[extension_start..call_start], &EXPLICIT_EXTENSION);
    let mut staging = EXPLICIT_EXTENSION;
    let placed_extension = Placed { before: &[], within: extension_start..call_start, after: &[] };
    let placed_call = Placed { before: &[], within: call_start..required, after: &[] };
    let c_len = in_place::write_constructed_address(
        signer,
        &placed_extension,
        &placed_call,
        &mut staging,
        &mut c_output,
    )
    .unwrap();
    assert_eq!(c_len, required);
    assert_eq!(c_output, dynamic_output);
}

#[test]
fn compiler_derived_raw_address_delegation_matches_dynamic_encode_address() {
    let mut workspace = Vec::new();
    let metadata = patch::open(subtensor_metadata::METADATA, &mut workspace);
    let model = model::derive(&metadata).unwrap();
    let tags = signed_tags(&model);
    let raw_tag = tags.raw_address.unwrap();
    let implicit = pinned_implicit();
    let payload =
        Payload { call: &REMARK_CALL, extension: &EXPLICIT_EXTENSION, implicit: &implicit };
    let ed_sig = [0x11_u8; 64];
    let sr_sig = [0x22_u8; 64];
    let ecdsa_sig = [0x33_u8; 65];
    let schemes: [(u8, MultiSignature<'_>); 3] = [
        (tags.signatures[0], MultiSignature::Ed25519(&ed_sig)),
        (tags.signatures[1], MultiSignature::Sr25519(&sr_sig)),
        (tags.signatures[2], MultiSignature::Ecdsa(&ecdsa_sig)),
    ];
    for raw_len in RAW_ADDRESS_LENGTHS {
        let raw = raw_address_bytes(raw_len);
        for (signature_tag, signature) in schemes {
            let signer = AddressSigner {
                address_tag: raw_tag,
                address: Address::Raw(&raw),
                signature_tag,
                signature,
            };
            verify_raw_delegation(&metadata, &payload, &signer, &raw);
        }
    }
}
