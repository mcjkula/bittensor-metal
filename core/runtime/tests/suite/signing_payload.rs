//! The captured spec-432 signing vector: payload, signing message, the signed extrinsic of each
//! scheme, its decoding, and a signature made and verified through the composite signer.

use bittensor_crypto::sr25519::{self, Keypair};
use bittensor_crypto::ss58;
use bittensor_metadata::value::walk;
use bittensor_runtime::cursor::{Decoder, ExtrinsicCursor, PartKind};
use bittensor_runtime::extrinsic::{self, SigningScheme};
use bittensor_runtime::message::{self, Payload, PayloadError, SignedExtensionsError};
use bittensor_runtime::sign::{self, SignError};
use bittensor_runtime::signed::{self, EncodeError, MultiSignature};
use bittensor_scale::compact;
use vectors::regression;
use vectors::table::Row;

use crate::fixture;

/// The spec version of the metadata the tests open.
const SPEC_432: u32 = 432;

/// The spec version the vector's transaction was captured at.
const SPEC_428: u32 = 428;

/// One row of the signing payload table.
struct Vector {
    extension_count: u32,
    account: [u8; 32],
    call: Vec<u8>,
    payload_expected: [u8; 32],
    genesis_hash: [u8; 32],
    head_hash: [u8; 32],
    signature: [u8; 64],
    signed_expected: Vec<u8>,
}

fn vector() -> Vector {
    let mut rows = regression::SIGNING_PAYLOAD.rows();
    let row = rows.next().unwrap();
    assert!(rows.next().is_none(), "the table holds one row");
    Vector {
        extension_count: text(&row, "extension_count").parse().unwrap(),
        account: fixture::array(text(&row, "account")),
        call: fixture::bytes(text(&row, "call")),
        payload_expected: fixture::array(text(&row, "payload_expected")),
        genesis_hash: fixture::array(text(&row, "genesis_hash")),
        head_hash: fixture::array(text(&row, "head_hash")),
        signature: fixture::array(text(&row, "signature")),
        signed_expected: fixture::bytes(text(&row, "signed_expected")),
    }
}

/// The text of the column `name` of `row`.
fn text(row: &Row, name: &str) -> &'static str {
    row.get(name).unwrap().as_str()
}

/// The captured transaction's values at spec 432, the spec of its metadata.
fn captured(vector: &Vector) -> ([u8; 8], [u8; fixture::IMPLICIT_BYTES]) {
    (fixture::EXTENSION, fixture::implicit(SPEC_432, &vector.genesis_hash, &vector.head_hash))
}

/// Offset of the signature tag in a signed extrinsic of `required` bytes in all: after the
/// compact length, the version byte, the address tag and the account.
fn signature_tag_offset(required: usize) -> usize {
    let prefix = (1..=compact::MAX_ENCODED_BYTES).find(|len| is_prefix(required, *len)).unwrap();
    prefix.checked_add(2 + ss58::ACCOUNT_ID_BYTES).unwrap()
}

/// Whether a compact length of `len` bytes prefixes an extrinsic of `required` bytes.
fn is_prefix(required: usize, len: usize) -> bool {
    let inner = required.checked_sub(len).unwrap();
    fixture::compact_bytes(u128::try_from(inner).unwrap()).len() == len
}

#[test]
fn the_vector_payload_hashes_to_its_signing_message() {
    let vector = vector();
    let mut space = fixture::workspace(vectors::metadata::SUBTENSOR_SPEC432);
    let metadata = fixture::open(vectors::metadata::SUBTENSOR_SPEC432, &mut space);
    assert_eq!(metadata.extension_count(), Some(vector.extension_count));
    let (extension, implicit) = captured(&vector);
    let payload = Payload { call: &vector.call, extension: &extension, implicit: &implicit };

    let total = vector.call.len().checked_add(extension.len() + fixture::IMPLICIT_BYTES).unwrap();
    assert_eq!(
        message::write_payload(&metadata, &payload, &mut []),
        Err(PayloadError::OutputTooSmall { required: total })
    );
    let mut payload_bytes = vec![0xA5; total];
    assert_eq!(message::write_payload(&metadata, &payload, &mut payload_bytes), Ok(total));
    assert_eq!(payload_bytes, [vector.call.as_slice(), &extension, &implicit].concat());

    let mut signing_message = [0xA5_u8; extrinsic::MAX_SIGNING_MESSAGE_BYTES];
    assert_eq!(
        message::write_validated_transaction(&metadata, &payload, &mut signing_message),
        Ok(32)
    );
    assert!(signing_message[32..].iter().all(|byte| *byte == 0xA5));
    let mut direct = [0_u8; 32];
    assert_eq!(message::write(&payload_bytes, &mut direct), Ok(32));
    assert_eq!(direct[..], signing_message[..32]);

    // reason: the vector's message was captured at runtime 428, so its implicit holds 428.
    let captured_implicit = fixture::implicit(SPEC_428, &vector.genesis_hash, &vector.head_hash);
    let captured_payload =
        Payload { call: &vector.call, extension: &extension, implicit: &captured_implicit };
    let mut captured_message = [0_u8; extrinsic::MAX_SIGNING_MESSAGE_BYTES];
    assert_eq!(message::write_transaction(&captured_payload, &mut captured_message), Ok(32));
    assert_eq!(captured_message[..32], vector.payload_expected);
}

#[test]
fn a_wrong_version_is_reported_before_any_byte_is_written() {
    let vector = vector();
    let mut space = fixture::workspace(vectors::metadata::SUBTENSOR_SPEC432);
    let metadata = fixture::open(vectors::metadata::SUBTENSOR_SPEC432, &mut space);
    let (extension, mut implicit) = captured(&vector);
    for (offset, expected) in [
        (0, SignedExtensionsError::SpecVersionMismatch),
        (4, SignedExtensionsError::TransactionVersionMismatch),
    ] {
        implicit[offset] ^= 1;
        let payload = Payload { call: &vector.call, extension: &extension, implicit: &implicit };
        let mut output = [0xA5_u8; 1024];
        assert_eq!(
            message::write_payload(&metadata, &payload, &mut output),
            Err(PayloadError::InvalidSignedExtensions(expected))
        );
        assert_eq!(
            message::write_validated_transaction(&metadata, &payload, &mut output),
            Err(PayloadError::InvalidSignedExtensions(expected))
        );
        assert!(output.iter().all(|byte| *byte == 0xA5));
        implicit[offset] ^= 1;
    }
}

#[test]
fn signed_extrinsics_keep_each_signature_scheme() {
    let vector = vector();
    let mut space = fixture::workspace(vectors::metadata::SUBTENSOR_SPEC432);
    let metadata = fixture::open(vectors::metadata::SUBTENSOR_SPEC432, &mut space);
    let (extension, implicit) = captured(&vector);
    let payload = Payload { call: &vector.call, extension: &extension, implicit: &implicit };
    let required = vector.signed_expected.len();
    let sr25519_signature = MultiSignature::Sr25519(&vector.signature);
    assert_eq!(
        signed::encode(&metadata, &payload, &vector.account, sr25519_signature, &mut []),
        Err(EncodeError::OutputTooSmall { required })
    );
    assert_eq!(
        signed::encoded_len(SigningScheme::Sr25519, extension.len(), vector.call.len()),
        Some(required)
    );
    let mut output = vec![0xA5; required];
    assert_eq!(
        signed::encode(&metadata, &payload, &vector.account, sr25519_signature, &mut output),
        Ok(required)
    );
    assert_eq!(output, vector.signed_expected);

    let ed25519_signature = MultiSignature::Ed25519(&vector.signature);
    let mut ed25519_output = vec![0xA5; required];
    assert_eq!(
        signed::encode(
            &metadata,
            &payload,
            &vector.account,
            ed25519_signature,
            &mut ed25519_output
        ),
        Ok(required)
    );
    let tag = signature_tag_offset(required);
    let (ed25519_head, ed25519_tail) = ed25519_output.split_at_checked(tag).unwrap();
    let (sr25519_head, sr25519_tail) = output.split_at_checked(tag).unwrap();
    assert_eq!(ed25519_head, sr25519_head);
    assert_eq!(ed25519_tail.split_first(), Some((&0, &sr25519_tail[1..])));
    assert_eq!(sr25519_tail.first(), Some(&1));

    let ecdsa_signature = <[u8; 65]>::try_from([&vector.signature[..], &[0x55]].concat()).unwrap();
    let ecdsa_required = required.checked_add(1).unwrap();
    let mut ecdsa_output = vec![0xA5; ecdsa_required];
    assert_eq!(
        signed::encode(
            &metadata,
            &payload,
            &vector.account,
            MultiSignature::Ecdsa(&ecdsa_signature),
            &mut ecdsa_output
        ),
        Ok(ecdsa_required)
    );
    let ecdsa_tail = &ecdsa_output[tag..];
    assert_eq!(ecdsa_tail.split_first().map(|(tag_byte, _)| *tag_byte), Some(2));
    assert_eq!(ecdsa_tail[1..66], ecdsa_signature);
    assert_eq!(ecdsa_tail[66..], sr25519_tail[65..]);
}

#[test]
fn the_signed_vector_decodes_to_its_parts() {
    let vector = vector();
    let mut space = fixture::workspace(vectors::metadata::SUBTENSOR_SPEC432);
    let metadata = fixture::open(vectors::metadata::SUBTENSOR_SPEC432, &mut space);
    let extension = fixture::EXTENSION;
    let decoder = Decoder::Metadata(&metadata);
    let encoded = vector.signed_expected.as_slice();
    let mut cursor = ExtrinsicCursor::open(decoder, encoded).unwrap();
    let header = metadata.extrinsic_header().unwrap();

    let address = cursor.next(decoder, encoded).unwrap().unwrap();
    assert_eq!(address.kind, PartKind::Address);
    assert_eq!(address.type_id, header.address_ty);
    assert_eq!(address.encoded, [&[0][..], &vector.account].concat());
    let signature = cursor.next(decoder, encoded).unwrap().unwrap();
    assert_eq!(signature.kind, PartKind::Signature);
    assert_eq!(signature.encoded, [&[1][..], &vector.signature].concat());

    let mut values = Vec::new();
    let mut count = 0_u32;
    let call = loop {
        let part = cursor.next(decoder, encoded).unwrap().unwrap();
        match part.kind {
            PartKind::Extension(_) => {
                count = count.checked_add(1).unwrap();
                values.extend_from_slice(part.encoded);
            }
            PartKind::Call => break part,
            PartKind::Address | PartKind::Signature => panic!("a signer part after extensions"),
        }
    };
    assert_eq!(count, vector.extension_count);
    assert_eq!(values, extension);
    assert_eq!(call.type_id, metadata.call_ty());
    assert_eq!(call.encoded, vector.call);
    walk::validate(&metadata, call.type_id, call.encoded).unwrap();
    assert_eq!(cursor.next(decoder, encoded), Ok(None));
    assert_eq!(cursor.next(decoder, encoded), Ok(None));
}

#[test]
fn the_composite_sr25519_signer_matches_its_decomposition() {
    let vector = vector();
    let mut space = fixture::workspace(vectors::metadata::SUBTENSOR_SPEC432);
    let metadata = fixture::open(vectors::metadata::SUBTENSOR_SPEC432, &mut space);
    let (extension, implicit) = captured(&vector);
    let payload = Payload { call: &vector.call, extension: &extension, implicit: &implicit };
    let mut keypair = Keypair::ZERO;
    keypair.expand(&[0x42; 32]);
    let entropy = [0x24_u8; sr25519::ENTROPY_BYTES];

    let required = vector.signed_expected.len();
    assert_eq!(
        sign::sr25519(&metadata, &payload, &keypair, &entropy, &mut []),
        Err(SignError::OutputTooSmall { required })
    );
    let mut composite = vec![0xA5; required];
    assert_eq!(
        sign::sr25519(&metadata, &payload, &keypair, &entropy, &mut composite),
        Ok(required)
    );

    let mut signing_message = [0_u8; extrinsic::MAX_SIGNING_MESSAGE_BYTES];
    let message_len =
        message::write_validated_transaction(&metadata, &payload, &mut signing_message).unwrap();
    let account = keypair.public_key().bytes;
    let tag = signature_tag_offset(required);
    assert_eq!(composite[tag - ss58::ACCOUNT_ID_BYTES..tag], account);
    let signature = <[u8; 64]>::try_from(&composite[tag + 1..tag + 65]).unwrap();
    assert_eq!(
        sign::verify_constructed_signature(
            &account,
            MultiSignature::Sr25519(&signature),
            &signing_message[..message_len]
        ),
        Ok(true)
    );
    let mut decomposed = vec![0xA5; required];
    assert_eq!(
        signed::encode(
            &metadata,
            &payload,
            &account,
            MultiSignature::Sr25519(&signature),
            &mut decomposed
        ),
        Ok(required)
    );
    assert_eq!(composite, decomposed);
}
