//! drand quicknet against the `quicknet_round_message` and `quicknet_verify` tables of
//! `vectors::foreign`.

use bittensor_crypto::hash::sha2::Sha256;
use bittensor_timelock::bls12_381::group::g1;
use bittensor_timelock::bls12_381::{hash_to_g1, pairing};
use bittensor_timelock::quicknet::{self, RoundError, VerifyError};
use vectors::foreign;
use vectors::table::Row;

/// The fixed-length bytes of the hex cell `field` of `row`.
fn array<const N: usize>(row: &Row, field: &str) -> [u8; N] {
    row.get(field)
        .expect("the table has the field")
        .parse_bytes()
        .expect("the cell holds the length")
}

/// The round of `row`.
fn round(row: &Row) -> u64 {
    let value = row.get("round").expect("the table has rounds").parse_unsigned().expect("a round");
    u64::try_from(value).expect("a round fits u64")
}

/// Whether the cell `field` of `row` is `true`.
fn flag(row: &Row, field: &str) -> bool {
    row.get(field).expect("the table has the field").as_str() == "true"
}

/// The id of `row`.
fn id(row: &Row) -> &'static str {
    row.get("id").expect("the table has ids").as_str()
}

/// The pulse of the row `wanted` of the verification table.
fn pulse(wanted: &str) -> Row {
    foreign::QUICKNET_VERIFY.rows().find(|row| id(row) == wanted).expect("the table has the row")
}

#[test]
fn the_identity_of_every_round_matches_the_foreign_table() {
    for row in foreign::QUICKNET_ROUND_MESSAGE.rows() {
        assert_eq!(
            quicknet::round_identity(round(&row)).unwrap(),
            array(&row, "identity_sha256"),
            "{}",
            id(&row)
        );
    }
    assert_eq!(quicknet::round_identity(0), Err(RoundError::InvalidRound));
}

#[test]
fn the_identity_hashes_the_message_bytes_rather_than_their_shake128_digest() {
    for row in foreign::QUICKNET_ROUND_MESSAGE.rows() {
        let message: [u8; 32] = array(&row, "w3f_message_bytes");
        let expected = g1::decode_compressed(&array::<48>(&row, "output")).unwrap();
        assert!(
            hash_to_g1::hash(&message, quicknet::DST).point().eql(expected.point()),
            "{}",
            id(&row)
        );
        let digest: [u8; 32] = array(&row, "w3f_shake128_digest");
        let expected_shake =
            g1::decode_compressed(&array::<48>(&row, "shake_digest_output")).unwrap();
        assert!(
            hash_to_g1::hash(&digest, quicknet::DST).point().eql(expected_shake.point()),
            "{}",
            id(&row)
        );
    }
}

#[test]
fn verification_classifies_every_row_of_the_foreign_table() {
    let mut scratch = pairing::SecretScratch::ZERO;
    for row in foreign::QUICKNET_VERIFY.rows() {
        let public_key = array(&row, "public_key");
        let signature = array(&row, "signature");
        let randomness = array(&row, "randomness");
        let mut expected_randomness = [0_u8; 32];
        let mut state = Sha256::EMPTY;
        state.update(&signature);
        state.finalize(&mut expected_randomness);
        let result =
            quicknet::verify(&public_key, &signature, round(&row), &randomness, &mut scratch);
        let expected = if flag(&row, "pulse_valid") {
            None
        } else if !flag(&row, "key_valid") {
            Some(VerifyError::InfinityPublicKey)
        } else if !flag(&row, "signature_valid") {
            Some(VerifyError::InfinitySignature)
        } else if expected_randomness != randomness {
            Some(VerifyError::RandomnessMismatch)
        } else if !flag(&row, "pairing_valid") {
            Some(VerifyError::PairingMismatch)
        } else {
            panic!("{}: the row names no outcome", id(&row));
        };
        assert_eq!(result.err(), expected, "{}", id(&row));
    }
}

#[test]
fn a_valid_pulse_is_rejected_at_round_zero_and_with_a_changed_randomness() {
    let row = pulse("valid_round_1000");
    let public_key = array(&row, "public_key");
    let signature = array(&row, "signature");
    let mut randomness: [u8; 32] = array(&row, "randomness");
    let mut scratch = pairing::SecretScratch::ZERO;
    assert_eq!(
        quicknet::verify(&public_key, &signature, 0, &randomness, &mut scratch).unwrap_err(),
        VerifyError::InvalidRound
    );
    let wrong_signature = array(&pulse("wrong_signature"), "signature");
    randomness[0] ^= 1;
    assert_eq!(
        quicknet::verify(&public_key, &wrong_signature, round(&row), &randomness, &mut scratch)
            .unwrap_err(),
        VerifyError::RandomnessMismatch
    );
}

#[test]
fn the_network_public_key_is_the_key_of_the_foreign_pulses() {
    assert_eq!(array(&pulse("valid_round_1000"), "public_key"), quicknet::PUBLIC_KEY);
}
