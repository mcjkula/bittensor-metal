//! Versioned orders of the pinned runtime: each signing form's payload and message, and the
//! `MultiSignature` of the vectors' signatures.

use core::iter;

use bittensor_crypto::ed25519;
use bittensor_metadata::decode::census;
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::proof::generate::Generator;
use bittensor_metadata::proof::value::ProofValueCursor;
use bittensor_metadata::proof::wire::DigestFields;
use bittensor_metadata::registry::TypeId;
use bittensor_subtensor::versioned_order::{
    self, Order, OrderError, PayloadError, SignatureError, SigningForm,
};
use vectors::table::Row;

/// The type id of `pallet_limit_orders::VersionedOrder` in the pinned metadata.
const VERSIONED_ORDER: u32 = 394;

/// Rows of the table.
const ROWS: usize = 3;

/// The forms in header order.
const FORMS: [SigningForm; 3] = [SigningForm::Raw, SigningForm::Wrapped, SigningForm::Readable];

fn field(row: &Row, name: &str) -> Vec<u8> {
    let cell = row.get(name).expect("the row has the field");
    let mut output = vec![0_u8; cell.byte_len()];
    cell.parse_bytes_into(&mut output).expect("the cell holds hex bytes");
    output
}

/// The envelope the proof value encode export writes for `encoded`, with the token TAO of nine
/// decimals.
fn envelope(encoded: &[u8]) -> Vec<u8> {
    let mut work = vec![
        0_u8;
        census::workspace_len(subtensor_metadata::METADATA)
            .expect("the metadata counts")
    ];
    let metadata =
        Metadata::init(subtensor_metadata::METADATA, &mut work).expect("the pinned metadata opens");
    let info = DigestFields {
        spec_version: metadata.spec_version(),
        spec_name: metadata.spec_name(),
        base58_prefix: metadata.ss58_prefix(),
        decimals: 9,
        token_symbol: b"TAO",
    };
    let generator = Generator::value(&metadata, TypeId::new(VERSIONED_ORDER), encoded, &info)
        .expect("the order is a value of its type");
    let mut scratch = vec![0_u8; generator.scratch_len()];
    let mut output = vec![0_u8; generator.output_len().expect("the envelope has a size")];
    let written = generator.write(&mut scratch, &mut output).expect("the envelope is written");
    output.truncate(written.len);
    output
}

/// Runs `check` on the proven value of `encoded`.
fn proven<F: FnOnce(&ProofValueCursor<'_>)>(encoded: &[u8], check: F) {
    let envelope = envelope(encoded);
    let mut scratch =
        vec![0_u8; ProofValueCursor::scratch_len(&envelope).expect("the envelope measures")];
    let value =
        ProofValueCursor::open(&envelope, encoded, &mut scratch).expect("the proof verifies");
    check(&value);
}

fn payload(order: &Order, value: &ProofValueCursor<'_>) -> Vec<u8> {
    let mut output = vec![0xA5_u8; order.payload_len()];
    order.signing_payload(value, &mut output).expect("the payload is written");
    output
}

fn message(order: &Order, value: &ProofValueCursor<'_>) -> Vec<u8> {
    let mut output = vec![0xA5_u8; order.message_len()];
    order.signing_message(value, &mut output).expect("the message is written");
    output
}

/// Checks the order of `value` in `form` against the row's payload and message.
fn signs_in(row: &Row, value: &ProofValueCursor<'_>, signer: &[u8; 32], form: SigningForm) {
    let encoded = field(row, "encoded");
    let order = Order::try_new(value, signer, form).expect("the order binds");
    let (expected_payload, expected_message) = match form {
        SigningForm::Raw => (encoded.clone(), encoded),
        SigningForm::Wrapped => (field(row, "wrapped"), field(row, "wrapped")),
        SigningForm::Readable => (field(row, "readable_payload"), field(row, "readable_message")),
    };
    assert_eq!(payload(&order, value), expected_payload);
    assert_eq!(message(&order, value), expected_message);
    let mut short_payload = vec![0_u8; order.payload_len().saturating_sub(1)];
    assert_eq!(order.signing_payload(value, &mut short_payload), Err(PayloadError::OutputTooSmall));
    let mut short_message = vec![0_u8; order.message_len().saturating_sub(1)];
    assert_eq!(order.signing_message(value, &mut short_message), Err(PayloadError::OutputTooSmall));
    assert_eq!(order.form_byte(), form.byte());
}

#[test]
fn every_vector_order_signs_in_every_form() {
    let mut rows = 0_usize;
    for row in vectors::versioned_order::ORDERS.rows() {
        let encoded = field(&row, "encoded");
        let signer = <[u8; 32]>::try_from(field(&row, "signer")).expect("32 bytes");
        proven(&encoded, |value| {
            for form in FORMS {
                signs_in(&row, value, &signer, form);
            }
            let mut other = signer;
            other[0] ^= 1;
            assert_eq!(
                Order::try_new(value, &other, SigningForm::Raw),
                Err(OrderError::SignerMismatch)
            );
        });
        rows += 1;
    }
    assert_eq!(rows, ROWS);
}

#[test]
fn the_vector_signatures_verify_over_the_readable_message() {
    for row in vectors::versioned_order::ORDERS.rows() {
        let signature = field(&row, "readable_ed25519_signature");
        if signature.is_empty() {
            continue;
        }
        let encoded = field(&row, "encoded");
        let signer = <[u8; 32]>::try_from(field(&row, "signer")).expect("32 bytes");
        let signature =
            ed25519::Signature { bytes: <[u8; 64]>::try_from(signature).expect("64 bytes") };
        proven(&encoded, |value| {
            let order = Order::try_new(value, &signer, SigningForm::Readable).expect("binds");
            let expected: Vec<u8> = iter::once(0_u8).chain(signature.bytes).collect();
            assert_eq!(expected.len(), versioned_order::MULTISIGNATURE_BYTES);
            assert_eq!(
                order.multi_signature_ed25519(value, &signature).map(Vec::from),
                Ok(expected)
            );
            let mut tampered = signature;
            tampered.bytes[0] ^= 1;
            assert!(matches!(
                order.multi_signature_ed25519(value, &tampered),
                Err(SignatureError::InvalidSignature | SignatureError::CryptoMalformed)
            ));
            for form in [SigningForm::Raw, SigningForm::Wrapped] {
                let other = Order::try_new(value, &signer, form).expect("binds");
                assert_eq!(
                    other.multi_signature_ed25519(value, &signature),
                    Err(SignatureError::InvalidSignature)
                );
            }
        });
    }
}
