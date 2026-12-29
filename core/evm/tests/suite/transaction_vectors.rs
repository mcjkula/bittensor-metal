//! Every row of `vectors::evm::TRANSACTION`: signing hashes, signatures, signed encodings and
//! sender recovery, with per-row boundary variations.

use bittensor_crypto::hash;
use bittensor_crypto::secp256k1::PrivateKey;
use bittensor_crypto::secp256k1::scalar::Scalar;
use bittensor_evm::rlp::{self, Item};
use bittensor_evm::transaction::item::AuthorizationListError;
use bittensor_evm::transaction::sender::{self, RecoverSenderError};
use bittensor_evm::transaction::{self, HashError, SignError, SignedEncodeError, Transaction};
use vectors::table::Row;

use crate::support;

/// The byte a test fills its buffers with, to see which bytes a call writes.
const MARKER: u8 = 0xA5;

/// The private key of the row.
fn private_key(row: &Row) -> PrivateKey {
    let mut key = PrivateKey::ZERO;
    key.fill(&support::array(row, "private_key"));
    key
}

/// The encoded signature of the row: r, s, then the recovery id or the y parity.
fn signature(row: &Row) -> [u8; 65] {
    let mut encoded = [0_u8; 65];
    support::put(&support::array::<32>(row, "r"), &mut encoded[..32]);
    support::put(&support::array::<32>(row, "s"), &mut encoded[32..64]);
    let parity_field =
        if row.get("kind").unwrap().as_str() == "legacy" { "recovery_id" } else { "y_parity" };
    encoded[64] = u8::try_from(support::unsigned(row, parity_field)).unwrap();
    encoded
}

/// `row` with its lent inputs.
fn with_lent(row: &Row) -> (Row, support::Lent) {
    (*row, support::lent(row))
}

/// Every row with its lent inputs.
fn rows() -> Vec<(Row, support::Lent)> {
    vectors::evm::TRANSACTION.rows().map(|row| with_lent(&row)).collect()
}

#[test]
fn transaction_rows_hash_sign_attach_and_recover() {
    let all = rows();
    assert_eq!(all.len(), 4);
    for (row, lent) in &all {
        let transaction = support::transaction(row, lent);
        let expected = support::bytes(row, "signed");
        let unsigned_encoding = support::bytes(row, "unsigned");
        let mut digest = [0_u8; 32];
        hash::keccak_256(&unsigned_encoding, &mut digest);
        assert_eq!(digest, support::array::<32>(row, "signing_hash"));
        assert_eq!(transaction::signing_hash(&transaction), Ok(digest));
        hash::keccak_256(&expected, &mut digest);
        assert_eq!(digest, support::array::<32>(row, "transaction_hash"));
        let key = private_key(row);
        let mut output = vec![MARKER; expected.len()];
        assert_eq!(transaction::sign(&transaction, &key, &mut output), Ok(expected.len()));
        assert_eq!(output, expected);
        let mut attached = vec![MARKER; expected.len()];
        assert_eq!(
            transaction::signed_encode(&transaction, &signature(row), &mut attached),
            Ok(expected.len())
        );
        assert_eq!(attached, expected);
        assert_eq!(sender::recover(&expected), Ok(support::array(row, "sender")));
        if row.get("kind").unwrap().as_str() == "legacy" {
            let v_value = support::unsigned(row, "v");
            let chain_id = support::unsigned(row, "chain_id");
            let eip155_v = chain_id.checked_mul(2).and_then(|doubled| doubled.checked_add(35));
            assert_eq!(
                eip155_v.and_then(|base| base.checked_add(support::unsigned(row, "recovery_id"))),
                Some(v_value)
            );
        }
    }
}

#[test]
fn transaction_rows_reject_a_zero_chain_id_before_writing() {
    for (row, lent) in &rows() {
        let transaction = support::with_chain_id(&support::transaction(row, lent), 0);
        let key = private_key(row);
        let mut output = vec![MARKER; 512];
        assert_eq!(transaction::sign(&transaction, &key, &mut []), Err(SignError::InvalidChainId));
        assert_eq!(
            transaction::sign(&transaction, &key, &mut output),
            Err(SignError::InvalidChainId)
        );
        assert_eq!(
            transaction::signed_encode(&transaction, &signature(row), &mut output),
            Err(SignedEncodeError::InvalidChainId)
        );
        assert!(output.iter().all(|byte| *byte == MARKER));
    }
}

#[test]
fn transaction_rows_report_the_length_to_short_outputs_and_leave_them_untouched() {
    for (row, lent) in &rows() {
        let transaction = support::transaction(row, lent);
        let expected = support::bytes(row, "signed");
        let key = private_key(row);
        let Err(SignError::OutputTooSmall { required: bound }) =
            transaction::sign(&transaction, &key, &mut [])
        else {
            panic!("an empty output asks for the bound")
        };
        assert!(bound >= expected.len());
        for capacity in 1..expected.len() {
            let mut short = vec![MARKER; capacity];
            assert_eq!(
                transaction::signed_encode(&transaction, &signature(row), &mut short),
                Err(SignedEncodeError::OutputTooSmall { required: expected.len() })
            );
            assert!(short.iter().all(|byte| *byte == MARKER));
        }
        for capacity in [1, expected.len() - 1] {
            let mut short = vec![MARKER; capacity];
            assert_eq!(
                transaction::sign(&transaction, &key, &mut short),
                Err(SignError::OutputTooSmall { required: expected.len() })
            );
            assert!(short.iter().all(|byte| *byte == MARKER));
        }
    }
}

#[test]
fn transaction_rows_attach_the_smallest_scalars_with_minimal_fields() {
    for (row, lent) in &rows() {
        let transaction = support::transaction(row, lent);
        let legacy = row.get("kind").unwrap().as_str() == "legacy";
        let unsigned_encoding = support::bytes(row, "unsigned");
        let start = usize::from(!legacy);
        let Ok(Item::List(unsigned_payload)) = rlp::decode(&unsigned_encoding[start..]) else {
            panic!("the unsigned encoding is a list")
        };
        let common = if legacy {
            let (common, tail) =
                unsigned_payload.split_at_checked(unsigned_payload.len() - 3).unwrap();
            assert_eq!(tail, [1, 0x80, 0x80]);
            common
        } else {
            unsigned_payload
        };
        for small in [1_u8, 0x80] {
            let scalar_field: &[u8] = if small < 0x80 { &[small] } else { &[0x81, small] };
            let first_field = if legacy {
                u8::try_from(support::unsigned(row, "v") - support::unsigned(row, "recovery_id"))
                    .unwrap()
            } else {
                0x80
            };
            let payload_len = common.len() + 1 + 2 * scalar_field.len();
            let mut expected = Vec::new();
            if !legacy {
                expected.push(unsigned_encoding[0]);
            }
            expected.extend_from_slice(rlp::list_prefix(payload_len).as_bytes());
            expected.extend_from_slice(common);
            expected.push(first_field);
            expected.extend_from_slice(scalar_field);
            expected.extend_from_slice(scalar_field);
            let mut small_signature = [0_u8; 65];
            small_signature[31] = small;
            small_signature[63] = small;
            let mut output = vec![MARKER; expected.len()];
            assert_eq!(
                transaction::signed_encode(&transaction, &small_signature, &mut output),
                Ok(expected.len())
            );
            assert_eq!(output, expected);
            for capacity in 0..expected.len() {
                let mut short = vec![MARKER; capacity];
                assert_eq!(
                    transaction::signed_encode(&transaction, &small_signature, &mut short),
                    Err(SignedEncodeError::OutputTooSmall { required: expected.len() })
                );
                assert!(short.iter().all(|byte| *byte == MARKER));
            }
        }
    }
}

#[test]
fn transaction_rows_reject_recovery_ids_above_one() {
    for (row, lent) in &rows() {
        let transaction = support::transaction(row, lent);
        let mut encoded = signature(row);
        for recovery_id in [2, 3, 27, 28, 29, 30] {
            encoded[64] = recovery_id;
            let mut rejected = vec![MARKER; 512];
            assert_eq!(
                transaction::signed_encode(&transaction, &encoded, &mut rejected),
                Err(SignedEncodeError::InvalidSignature)
            );
            assert!(rejected.iter().all(|byte| *byte == MARKER));
        }
    }
}

/// The EIP-7702 `transaction` with the authorization list `encoded` and the destination `to`.
fn counted<'input>(
    transaction: &Transaction<'input>,
    encoded: &'input [u8],
    to: Option<&[u8; 20]>,
) -> Transaction<'input> {
    let Transaction::Eip7702(mut eip7702) = *transaction else { panic!("an EIP-7702 row") };
    eip7702.authorization_list_rlp = encoded;
    eip7702.to = to.copied();
    Transaction::Eip7702(eip7702)
}

/// Checks that the EIP-7702 `candidate` with the 255 authorizations `encoded` hashes to
/// `expected_hash`, signs for the row's sender, and attaches with `to` and the list in place.
fn assert_accepted(
    row: &Row,
    candidate: &Transaction<'_>,
    encoded: &[u8],
    to: Option<&[u8; 20]>,
    expected_hash: &[u8; 32],
) {
    let key = private_key(row);
    let mut output = vec![MARKER; encoded.len().checked_add(512).unwrap()];
    assert_eq!(transaction::signing_hash(candidate), Ok(*expected_hash));
    let signed_len = transaction::sign(candidate, &key, &mut output).unwrap();
    assert_eq!(sender::recover(&output[..signed_len]), Ok(support::array(row, "sender")));
    output.fill(MARKER);
    let attached_len = transaction::signed_encode(candidate, &signature(row), &mut output).unwrap();
    let Ok(Item::List(mut fields)) = rlp::decode(&output[1..attached_len]) else {
        panic!("a list")
    };
    let expected_to: &[u8] = match to {
        Some(address) => address,
        None => &[],
    };
    for index in 0_usize..10 {
        let (field, rest) = rlp::decode_item(fields).unwrap();
        if index == 5_usize {
            assert_eq!(field, Item::Bytes(expected_to));
        }
        if index == 9_usize {
            let field_len = fields.len().checked_sub(rest.len()).unwrap();
            assert_eq!(&fields[..field_len], encoded);
        }
        fields = rest;
    }
}

/// Checks that every operation rejects the EIP-7702 `candidate` and leaves the output alone.
fn assert_rejected(row: &Row, candidate: &Transaction<'_>) {
    let key = private_key(row);
    let mut output = vec![MARKER; 512];
    let rejected =
        HashError::InvalidAuthorizationList(AuthorizationListError::InvalidAuthorizationList);
    assert_eq!(transaction::signing_hash(candidate), Err(rejected));
    assert_eq!(
        transaction::sign(candidate, &key, &mut output),
        Err(SignError::InvalidTransaction(rejected))
    );
    assert_eq!(
        transaction::sign(candidate, &key, &mut []),
        Err(SignError::InvalidTransaction(rejected))
    );
    assert_eq!(
        transaction::signed_encode(candidate, &signature(row), &mut output),
        Err(SignedEncodeError::InvalidTransaction(rejected))
    );
    assert!(output.iter().all(|byte| *byte == MARKER));
}

/// The authorization list of `count` copies of the authorization `entry`.
fn repeated(entry: &[u8], count: usize) -> Vec<u8> {
    let mut encoded: Vec<u8> = Vec::new();
    encoded.extend_from_slice(rlp::list_prefix(entry.len().checked_mul(count).unwrap()).as_bytes());
    for _ in 0..count {
        encoded.extend_from_slice(entry);
    }
    encoded
}

#[test]
fn eip7702_rows_accept_255_authorizations_and_reject_256_and_none() {
    let all = rows();
    let (row, lent) =
        all.iter().find(|(row, _)| row.get("kind").unwrap().as_str() == "eip7702").unwrap();
    let transaction = support::transaction(row, lent);
    let Ok(Item::List(entry)) = rlp::decode(&lent.authorization_list) else { panic!("a list") };
    let destination = lent_to(row);
    let call_hash =
        support::hex::<32>("41b980741c72979c111836fa01fb82bffba781441b3380b3e762037a24578466");
    let create_hash =
        support::hex::<32>("c4ade624b1e9d8e46d55642e42f51157224551b60f4444bf376e16e1da994ded");
    let full = repeated(entry, 255);
    assert_accepted(
        row,
        &counted(&transaction, &full, Some(&destination)),
        &full,
        Some(&destination),
        &call_hash,
    );
    assert_accepted(row, &counted(&transaction, &full, None), &full, None, &create_hash);
    for count in [256_usize, 0] {
        let encoded = repeated(entry, count);
        assert_rejected(row, &counted(&transaction, &encoded, Some(&destination)));
        assert_rejected(row, &counted(&transaction, &encoded, None));
    }
}

/// The destination of the row.
fn lent_to(row: &Row) -> [u8; 20] {
    support::array(row, "to")
}

#[test]
fn legacy_rows_require_a_protected_parity() {
    let all = rows();
    let (row, _) = &all[0];
    let mut signed = support::bytes(row, "signed");
    let v_offset = signed.len() - 67;
    assert_eq!(u128::from(signed[v_offset]), support::unsigned(row, "v"));
    for v_byte in [35, 36, 27, 28] {
        signed[v_offset] = v_byte;
        assert_eq!(sender::recover(&signed), Err(RecoverSenderError::MalformedTransaction));
    }
}

#[test]
fn typed_rows_reject_a_malleable_high_s() {
    let all = rows();
    let (row, _) = &all[1];
    let mut signed = support::bytes(row, "signed");
    let low_s = Scalar::decode(&support::array(row, "s")).unwrap();
    let high_s = low_s.negate().encode();
    let length = signed.len();
    support::put(&high_s, &mut signed[length - 32..]);
    signed[length - 67] = if support::unsigned(row, "y_parity") == 0 { 1 } else { 0x80 };
    assert_eq!(sender::recover(&signed), Err(RecoverSenderError::InvalidSignature));
}
