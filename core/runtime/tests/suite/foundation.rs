//! Foundation conformance KATs over Rococo V15, Polkadot Asset Hub V16, version ordering,
//! signing-scheme independence, bare-extrinsic independence and signed length boundaries.

use core::str;

use bittensor_crypto::ed25519::Seed;
use bittensor_metadata::decode::census;
use bittensor_metadata::decode::extrinsic::ExtensionOrder;
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::proof::generate::{Generator, TransactionParts};
use bittensor_metadata::proof::transaction::Transaction;
use bittensor_metadata::proof::wire::DigestFields;
use bittensor_metadata::proof::{GenerateError, ProofError};
use bittensor_metadata::registry::{Primitive, TypeDef, TypeId};
use bittensor_metadata::schema::SchemaError;
use bittensor_runtime::cursor::{CursorError, Decoder, ExtrinsicCursor, PartKind};
use bittensor_runtime::encoding::{self, EncodingError, TagError, VariantError};
use bittensor_runtime::extrinsic::SigningScheme;
use bittensor_runtime::message::{Payload, SignedExtensionsError};
use bittensor_runtime::sign::{self, SignError};
use bittensor_runtime::signed::{self, BareError, EncodeError, MultiSignature};
use bittensor_scale::{compact, primitive, sequence};
use vectors::polkadot;
use vectors::table::Row;

use crate::fixture;

/// Sentinel byte verifying atomic rejection leaves caller output untouched.
const UNTOUCHED: u8 = 0xA5;

/// Decimals of DOT used by the Polkadot proof vectors.
const DOT_DECIMALS: u8 = 10;

/// Returns the metadata capture bytes named by `filename`.
fn metadata_bytes(filename: &str) -> &'static [u8] {
    match filename {
        "rococo_v15.scale" => vectors::metadata::ROCOCO_V15,
        "polkadot_asset_hub_v16.scale" => vectors::metadata::POLKADOT_ASSET_HUB_V16,
        other => panic!("unexpected Polkadot metadata fixture: {other}"),
    }
}

/// Returns the parsed bytes of hex column `column` in `row`.
fn row_bytes(row: &Row, column: &str) -> Vec<u8> {
    let cell = row.get(column).unwrap();
    let mut output = vec![0_u8; cell.byte_len()];
    cell.parse_bytes_into(&mut output).unwrap();
    output
}

/// Returns the offset of `inner` within `outer`.
fn offset_of(outer: &[u8], inner: &[u8]) -> usize {
    inner.as_ptr().addr().checked_sub(outer.as_ptr().addr()).unwrap()
}

/// Builds the DOT [`DigestFields`] for `metadata`.
fn dot_info<'bytes>(metadata: &Metadata<'bytes>) -> DigestFields<'bytes> {
    DigestFields {
        spec_version: metadata.spec_version(),
        spec_name: metadata.spec_name(),
        base58_prefix: metadata.ss58_prefix(),
        decimals: DOT_DECIMALS,
        token_symbol: b"DOT",
    }
}

/// Returns the Ed25519 test seed filled with `0x21`.
fn ed25519_seed() -> Seed {
    let mut seed = Seed::ZERO;
    seed.fill(&[0x21; 32]);
    seed
}

/// Verifies a captured proof row and its generated proof round-trip through transaction cursors.
fn check_proof_round_trip(
    source: &Metadata<'_>,
    encoded_proof: &[u8],
    parts: &TransactionParts<'_>,
    expected_digest: &[u8; 32],
    proof_index: usize,
) {
    let mut proof_workspace = vec![0_u8; Transaction::workspace_len(encoded_proof).unwrap()];
    let transaction = Transaction::open(
        encoded_proof,
        parts.call,
        parts.extension,
        parts.implicit,
        &mut proof_workspace,
    )
    .unwrap();
    let view = transaction.parts().view();
    assert_eq!(view.digest(), expected_digest);
    let address = view.type_id(view.extrinsic().address_ty).unwrap();
    let signature = view.type_id(view.extrinsic().signature_ty).unwrap();
    if proof_index == 0 {
        assert!(!view.has_type(address.get()));
        assert_eq!(
            encoding::signed(view, address, signature),
            Err(EncodingError::InvalidPath(SchemaError::UnknownType))
        );
    } else {
        let _ = encoding::signed(view, address, signature).unwrap();
    }
    assert_eq!(
        usize::try_from(source.extension_count().unwrap()).unwrap(),
        transaction.extension_count()
    );
    let mut cursor = transaction.call_value_cursor();
    while let Some(node) = cursor.next_node().unwrap() {
        for segment in &transaction.path(node.type_id).unwrap() {
            let _: &str = str::from_utf8(segment.unwrap()).unwrap();
        }
    }
    for index in 0..transaction.extension_count() {
        let mut ext_cursor = transaction.extension_value_cursor(index).unwrap();
        while ext_cursor.next_node().unwrap().is_some() {}
        let mut imp_cursor = transaction.implicit_value_cursor(index).unwrap();
        while imp_cursor.next_node().unwrap().is_some() {}
    }
}

#[test]
fn captured_rococo_v15_and_asset_hub_v16_proofs_and_extrinsic_round_trips() {
    let seed = ed25519_seed();
    let rows: Vec<Row> = polkadot::PROOFS.rows().collect();
    assert_eq!(rows.len(), 2);

    for row in &rows {
        let bytes = metadata_bytes(row.get("filename").unwrap().as_str());
        let expected_spec_name = row.get("spec_name").unwrap().as_str().as_bytes();
        let expected_spec_version =
            u32::try_from(row.get("spec_version").unwrap().parse_unsigned().unwrap()).unwrap();
        let expected_tx_version =
            u32::try_from(row.get("transaction_version").unwrap().parse_unsigned().unwrap())
                .unwrap();
        let expected_type_count =
            u32::try_from(row.get("type_count").unwrap().parse_unsigned().unwrap()).unwrap();

        let required = census::workspace_len(bytes).unwrap();
        let mut aligned = vec![0_u8; required + align_of::<u32>()];
        for offset in 0..align_of::<u32>() {
            let source = Metadata::init(bytes, &mut aligned[offset..offset + required]).unwrap();
            assert_eq!(source.spec_name(), expected_spec_name);
            assert_eq!(source.spec_version(), expected_spec_version);
            assert_eq!(source.transaction_version(), expected_tx_version);
            assert_eq!(source.type_count(), expected_type_count);
        }

        let source = Metadata::init(bytes, &mut aligned[..required]).unwrap();
        for index in 0..source.type_count() {
            let id = TypeId::new(index);
            assert_eq!(source.resolve(id).unwrap().type_id, id);
            for segment in &source.path(id).unwrap() {
                let _: &str = str::from_utf8(segment.unwrap()).unwrap();
            }
        }

        let call = row_bytes(row, "call");
        let extension = row_bytes(row, "extension");
        let implicit = row_bytes(row, "implicit");
        let expected_digest: [u8; 32] = row.get("digest").unwrap().parse_bytes().unwrap();
        let captured_proof = row_bytes(row, "proof");
        let parts = TransactionParts { call: &call, extension: &extension, implicit: &implicit };
        let info = dot_info(&source);
        let generator = Generator::transaction(&source, &parts, None, &info).unwrap();
        let mut scratch = vec![0_u8; generator.scratch_len()];
        let mut generated_proof = vec![0_u8; generator.output_len().unwrap()];
        let written = generator.write(&mut scratch, &mut generated_proof).unwrap();
        assert_eq!(written.len, generated_proof.len());
        assert_eq!(written.digest, expected_digest);

        for (proof_index, encoded_proof) in
            [&captured_proof, &generated_proof].into_iter().enumerate()
        {
            check_proof_round_trip(&source, encoded_proof, &parts, &expected_digest, proof_index);
        }

        for length in 0..captured_proof.len() {
            assert_eq!(
                Transaction::workspace_len(&captured_proof[..length]),
                Err(ProofError::ProofMalformed)
            );
        }

        let mut extrinsic = [0_u8; 256];
        let bare_len = signed::write_bare(&source, &call, &mut extrinsic).unwrap();
        let decoder = Decoder::Metadata(&source);
        let mut cursor = ExtrinsicCursor::open(decoder, &extrinsic[..bare_len]).unwrap();
        let part = cursor.next(decoder, &extrinsic[..bare_len]).unwrap().unwrap();
        assert_eq!(part.kind, PartKind::Call);
        assert_eq!(part.encoded, call.as_slice());
        assert_eq!(cursor.next(decoder, &extrinsic[..bare_len]), Ok(None));

        let payload = Payload { call: &call, extension: &extension, implicit: &implicit };
        let signed_len = sign::ed25519(&source, &payload, &seed, &mut extrinsic).unwrap();
        let mut signed_cursor = ExtrinsicCursor::open(decoder, &extrinsic[..signed_len]).unwrap();
        while signed_cursor.next(decoder, &extrinsic[..signed_len]).unwrap().is_some() {}
    }
}

#[test]
fn valid_metadata_does_not_require_every_signing_scheme() {
    let seed = ed25519_seed();
    let account = [0_u8; 32];
    let ecdsa = [0_u8; 65];

    for row in polkadot::PROOFS.rows() {
        let original_bytes = metadata_bytes(row.get("filename").unwrap().as_str());
        let mut bytes = Vec::from(original_bytes);
        let ecdsa_offset = {
            let mut work = fixture::workspace(original_bytes);
            let original = fixture::open(original_bytes, &mut work);
            let signature_ty = original.extrinsic_header().unwrap().signature_ty;
            let TypeDef::Variant(variants) = original.resolve(signature_ty).unwrap().type_def
            else {
                panic!("MultiSignature is not a variant");
            };
            variants
                .iter()
                .map(Result::unwrap)
                .find(|variant| variant.name == b"Ecdsa")
                .map(|variant| offset_of(original_bytes, variant.name))
                .expect("MultiSignature contains Ecdsa")
        };
        for (slot, &byte) in bytes[ecdsa_offset..ecdsa_offset + 5].iter_mut().zip(b"Other") {
            *slot = byte;
        }

        let mut work = fixture::workspace(&bytes);
        let source = fixture::open(&bytes, &mut work);
        let call = row_bytes(&row, "call");
        let extension = row_bytes(&row, "extension");
        let implicit = row_bytes(&row, "implicit");
        let payload = Payload { call: &call, extension: &extension, implicit: &implicit };

        let mut output = [0_u8; 256];
        let written = sign::ed25519(&source, &payload, &seed, &mut output).unwrap();
        let decoder = Decoder::Metadata(&source);
        let mut cursor = ExtrinsicCursor::open(decoder, &output[..written]).unwrap();
        while cursor.next(decoder, &output[..written]).unwrap().is_some() {}

        output.fill(UNTOUCHED);
        assert_eq!(
            signed::encode(&source, &payload, &account, MultiSignature::Ecdsa(&ecdsa), &mut output),
            Err(EncodeError::InvalidSignatureTag(TagError::InvalidVariant(
                VariantError::MissingVariant
            )))
        );
        assert!(output.iter().all(|&byte| byte == UNTOUCHED));
    }
}

/// Checks bare and signed framing behavior for one supported-versions list.
fn check_version_order_framing(
    source: &Metadata<'_>,
    versions: &[u8],
    parts: &TransactionParts<'_>,
    payload: &Payload<'_>,
    expected_digest: &[u8; 32],
) {
    let has_v4 = versions.contains(&4);
    let has_v5 = versions.contains(&5);
    let info = dot_info(source);
    let seed = ed25519_seed();
    if has_v4 {
        let generator = Generator::transaction(source, parts, None, &info).unwrap();
        let mut scratch = vec![0_u8; generator.scratch_len()];
        let mut proof = vec![0_u8; generator.output_len().unwrap()];
        let written = generator.write(&mut scratch, &mut proof).unwrap();
        assert_eq!(&written.digest, expected_digest);
    } else {
        assert_eq!(
            Generator::transaction(source, parts, None, &info).err(),
            Some(GenerateError::UnsupportedExtrinsicVersion)
        );
    }
    let mut output = [UNTOUCHED; 256];
    if has_v4 || has_v5 {
        let written = signed::write_bare(source, parts.call, &mut output).unwrap();
        assert_eq!(output[1], if has_v4 { 4 } else { 5 });
        assert_eq!(written, parts.call.len() + 2);
        assert_eq!(output[0], u8::try_from((parts.call.len() + 1) << 2_usize).unwrap());
    } else {
        assert_eq!(
            signed::write_bare(source, parts.call, &mut output),
            Err(BareError::UnsupportedExtrinsicVersion)
        );
        assert!(output.iter().all(|&byte| byte == UNTOUCHED));
    }
    check_preamble_and_general_v5(source, versions, parts, &mut output);
    output.fill(UNTOUCHED);
    if has_v4 {
        let written = sign::ed25519(source, payload, &seed, &mut output).unwrap();
        let decoder = Decoder::Metadata(source);
        let mut cursor = ExtrinsicCursor::open(decoder, &output[..written]).unwrap();
        let mut count = 0_usize;
        while cursor.next(decoder, &output[..written]).unwrap().is_some() {
            count += 1;
        }
        assert_eq!(usize::try_from(source.extension_count().unwrap()).unwrap() + 3, count);
    } else {
        assert_eq!(
            sign::ed25519(source, payload, &seed, &mut output),
            Err(SignError::InvalidSignedExtensions(
                SignedExtensionsError::UnsupportedExtrinsicVersion
            ))
        );
        assert!(output.iter().all(|&byte| byte == UNTOUCHED));
    }
}

/// Checks bare, unsupported, and General-v5 (`0x45`) extrinsic preambles against `source`.
fn check_preamble_and_general_v5(
    source: &Metadata<'_>,
    versions: &[u8],
    parts: &TransactionParts<'_>,
    output: &mut [u8; 256],
) {
    let has_v4 = versions.contains(&4);
    let has_v5 = versions.contains(&5);
    let decoder = Decoder::Metadata(source);
    for preamble in [4_u8, 5, 0x44, 0x85, 0xC4, 0xC5] {
        output[0] = u8::try_from((parts.call.len() + 1) << 2_usize).unwrap();
        output[1] = preamble;
        for (slot, &byte) in output[2..2 + parts.call.len()].iter_mut().zip(parts.call) {
            *slot = byte;
        }
        let encoded = &output[..parts.call.len() + 2];
        if (preamble == 4 && has_v4) || (preamble == 5 && has_v5) {
            let mut cursor = ExtrinsicCursor::open(decoder, encoded).unwrap();
            let part = cursor.next(decoder, encoded).unwrap().unwrap();
            assert_eq!(part.kind, PartKind::Call);
            assert_eq!(part.encoded, parts.call);
            assert_eq!(cursor.next(decoder, encoded), Ok(None));
        } else {
            assert_eq!(
                ExtrinsicCursor::open(decoder, encoded),
                Err(CursorError::UnsupportedExtrinsicVersion)
            );
        }
    }
    let general_body_len = 2_usize + parts.extension.len() + parts.call.len();
    let mut general = fixture::compact_bytes(u128::try_from(general_body_len).unwrap());
    general.push(0x45);
    general.push(0);
    general.extend_from_slice(parts.extension);
    general.extend_from_slice(parts.call);
    if has_v5 {
        let mut cursor = ExtrinsicCursor::open(decoder, &general).unwrap();
        let mut count = 0_usize;
        let mut last_call = None;
        while let Some(part) = cursor.next(decoder, &general).unwrap() {
            count += 1;
            if part.kind == PartKind::Call {
                last_call = Some(part.encoded);
            }
        }
        assert_eq!(usize::try_from(source.extension_count().unwrap()).unwrap() + 1, count);
        assert_eq!(last_call, Some(parts.call));
        let ext_version_offset = general.len() - general_body_len + 1;
        general[ext_version_offset] = 1;
    }
    assert_eq!(
        ExtrinsicCursor::open(decoder, &general),
        Err(CursorError::UnsupportedExtrinsicVersion)
    );
}

#[test]
fn v4_signed_and_v4_v5_bare_framing_is_independent_of_metadata_version_order() {
    let row = polkadot::PROOFS.rows().nth(1).unwrap();
    let original_bytes = metadata_bytes(row.get("filename").unwrap().as_str());
    let (versions_offset, versions_len) = {
        let mut work = fixture::workspace(original_bytes);
        let original = fixture::open(original_bytes, &mut work);
        let versions = original.extrinsic_header().unwrap().supported_versions;
        assert!(versions.len() < 64);
        (offset_of(original_bytes, versions), versions.len())
    };
    let call = row_bytes(&row, "call");
    let extension = row_bytes(&row, "extension");
    let implicit = row_bytes(&row, "implicit");
    let expected_digest: [u8; 32] = row.get("digest").unwrap().parse_bytes().unwrap();
    let parts = TransactionParts { call: &call, extension: &extension, implicit: &implicit };
    let payload = Payload { call: &call, extension: &extension, implicit: &implicit };

    let orders: [&[u8]; 5] = [&[4, 5], &[5, 4], &[5], &[4], &[3]];
    for versions in orders {
        let mut bytes = Vec::with_capacity(original_bytes.len() - versions_len + versions.len());
        bytes.extend_from_slice(&original_bytes[..versions_offset - 1]);
        bytes.push(u8::try_from(versions.len()).unwrap() << 2_u8);
        bytes.extend_from_slice(versions);
        bytes.extend_from_slice(&original_bytes[versions_offset + versions_len..]);
        let mut work = fixture::workspace(&bytes);
        let source = fixture::open(&bytes, &mut work);
        check_version_order_framing(&source, versions, &parts, &payload, &expected_digest);
    }
}

#[test]
fn bare_extrinsics_do_not_require_signed_v4_extensions_or_byte_array_identities() {
    let row = polkadot::PROOFS.rows().nth(1).unwrap();
    let original_bytes = metadata_bytes(row.get("filename").unwrap().as_str());
    let call = row_bytes(&row, "call");
    let extension = row_bytes(&row, "extension");
    let implicit = row_bytes(&row, "implicit");
    let payload = Payload { call: &call, extension: &extension, implicit: &implicit };
    let seed = ed25519_seed();

    for missing_extensions in [false, true] {
        let mut bytes = Vec::from(original_bytes);
        {
            let mut work = fixture::workspace(original_bytes);
            let original = fixture::open(original_bytes, &mut work);
            if missing_extensions {
                let ExtensionOrder::Indexed(versions) =
                    original.extrinsic().unwrap().extension_order
                else {
                    panic!("V16 extrinsic does not use indexed extension order");
                };
                let offset = offset_of(original_bytes, versions.bytes);
                let mut reader = versions.bytes;
                for _ in 0..versions.count {
                    let version_offset = versions.bytes.len() - reader.len();
                    let (version, rest) = primitive::decode::<u8>(reader).unwrap();
                    bytes[offset + version_offset] = version.checked_add(1).unwrap();
                    let (count, mut rest) = sequence::decode_length(rest).unwrap();
                    for _ in 0..count {
                        let (_, next) = compact::decode::<u32>(rest).unwrap();
                        rest = next;
                    }
                    reader = rest;
                }
            } else {
                let mut changed = false;
                for index in 0..original.type_count() {
                    let ty = original.resolve(TypeId::new(index)).unwrap();
                    if ty.type_def != TypeDef::Primitive(Primitive::U8) {
                        continue;
                    }
                    let offset = offset_of(original_bytes, ty.path.bytes());
                    assert_eq!(&bytes[offset..offset + 3], &[0, 5, 3]);
                    bytes[offset + 2] = 9;
                    changed = true;
                }
                assert!(changed);
            }
        }

        let mut work = fixture::workspace(&bytes);
        let source = fixture::open(&bytes, &mut work);
        let mut output = [0_u8; 256];
        let written = signed::write_bare(&source, &call, &mut output).unwrap();
        let decoder = Decoder::Metadata(&source);
        let mut cursor = ExtrinsicCursor::open(decoder, &output[..written]).unwrap();
        assert_eq!(cursor.next(decoder, &output[..written]).unwrap().unwrap().encoded, call);
        assert_eq!(cursor.next(decoder, &output[..written]), Ok(None));

        output.fill(UNTOUCHED);
        let expected = if missing_extensions {
            SignError::InvalidSignedExtensions(SignedExtensionsError::UnsupportedExtrinsicVersion)
        } else {
            SignError::InvalidAddressTag(TagError::InvalidVariant(VariantError::InvalidField(
                SchemaError::MetadataMismatch,
            )))
        };
        assert_eq!(sign::ed25519(&source, &payload, &seed, &mut output), Err(expected));
        assert!(output.iter().all(|&byte| byte == UNTOUCHED));
    }
}

#[test]
fn signed_extrinsic_length_preserves_compact_boundaries_and_every_checked_sum() {
    // 1-byte vs 2-byte compact prefix boundary (62 -> inner 63 -> 64 bytes, 63 -> inner 64 -> 66).
    let mut work = fixture::workspace(vectors::metadata::POLKADOT_ASSET_HUB_V16);
    let source = fixture::open(vectors::metadata::POLKADOT_ASSET_HUB_V16, &mut work);
    let mut bare_output = [0_u8; 128];
    for (remark_len, expected_call_len, expected_bare_len) in [(59_usize, 62, 64), (60, 63, 66)] {
        let mut call = Vec::with_capacity(expected_call_len);
        call.extend_from_slice(&[0, 0]);
        call.push(u8::try_from(remark_len << 2_usize).unwrap());
        call.resize(expected_call_len, 0x11);
        assert_eq!(call.len(), expected_call_len);
        assert_eq!(signed::write_bare(&source, &call, &mut bare_output), Ok(expected_bare_len));
    }

    // Signed extrinsic fixed overhead for Ed25519/Sr25519 is 1 + 33 + 65 = 99 bytes;
    // for Ecdsa it is 1 + 33 + 66 = 100 bytes.
    let ed_base: usize = 99;
    let ecdsa_base: usize = 100;
    assert_eq!(signed::encoded_len(SigningScheme::Ed25519, 0, 0), Some(101));
    assert_eq!(signed::encoded_len(SigningScheme::Sr25519, 0, 0), Some(101));
    assert_eq!(signed::encoded_len(SigningScheme::Ecdsa, 0, 0), Some(102));

    let boundaries: [(usize, usize, usize); 4] = [
        (0, 16_383 - ed_base, 16_385),
        (0, 16_384 - ed_base, 16_388),
        (0, 0x3FFF_FFFF - ed_base, 0x4000_0003),
        (0, 0x4000_0000 - ed_base, 0x4000_0005),
    ];
    for (ext_len, call_len, expected) in boundaries {
        assert_eq!(signed::encoded_len(SigningScheme::Ed25519, ext_len, call_len), Some(expected));
        assert_eq!(signed::encoded_len(SigningScheme::Ed25519, call_len, ext_len), Some(expected));
    }
    assert_eq!(signed::encoded_len(SigningScheme::Ecdsa, 0, 16_383 - ecdsa_base), Some(16_385));
    assert_eq!(signed::encoded_len(SigningScheme::Ecdsa, 0, 16_384 - ecdsa_base), Some(16_388));

    let max_u32 = usize::try_from(u32::MAX).unwrap();
    if size_of::<usize>() > 4 {
        assert_eq!(
            signed::encoded_len(SigningScheme::Ed25519, 0, max_u32 - ed_base),
            Some(0x1_0000_0004)
        );
        assert_eq!(
            signed::encoded_len(SigningScheme::Ecdsa, 0, max_u32 - ecdsa_base),
            Some(0x1_0000_0004)
        );
    } else {
        assert_eq!(signed::encoded_len(SigningScheme::Ed25519, 0, max_u32 - ed_base), None);
    }

    assert_eq!(signed::encoded_len(SigningScheme::Ed25519, 1, max_u32 - ed_base), None);
    assert_eq!(signed::encoded_len(SigningScheme::Ecdsa, 1, max_u32 - ecdsa_base), None);
    for scheme in [SigningScheme::Ed25519, SigningScheme::Sr25519, SigningScheme::Ecdsa] {
        assert_eq!(signed::encoded_len(scheme, usize::MAX, 0), None);
        assert_eq!(signed::encoded_len(scheme, 0, usize::MAX), None);
        assert_eq!(signed::encoded_len(scheme, usize::MAX, usize::MAX), None);
    }
}
