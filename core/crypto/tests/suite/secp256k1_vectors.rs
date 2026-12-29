//! Every row of the secp256k1 tables of `vectors::evm`, and the scalar arithmetic against wide
//! integers that share no code with the crate.

use bittensor_crypto::hash::keccak::Keccak256;
use bittensor_crypto::hash::sha2::Sha256;
use bittensor_crypto::secp256k1::ecdsa::{self, RecoverError, Signature};
use bittensor_crypto::secp256k1::group::Point;
use bittensor_crypto::secp256k1::scalar::{DecodeError, PrivateKeyError, Scalar};
use bittensor_crypto::secp256k1::{self, PrivateKey};
use vectors::evm;
use vectors::table::Row;

use crate::wide::Wide;

/// The group order n of secp256k1, least significant word first.
const ORDER: [u64; 4] =
    [0xBFD2_5E8C_D036_4141, 0xBAAE_DCE6_AF48_A03B, 0xFFFF_FFFF_FFFF_FFFE, 0xFFFF_FFFF_FFFF_FFFF];

/// The fixed-length bytes of the hex cell `field` of `row`.
fn bytes<const N: usize>(row: &Row, field: &str) -> [u8; N] {
    row.get(field)
        .expect("the table has the field")
        .parse_bytes()
        .expect("the cell holds the length in hex")
}

/// The scalar of the hex cell `field` of `row`.
fn scalar(row: &Row, field: &str) -> Scalar {
    Scalar::decode(&bytes(row, field)).expect("the cell holds a canonical scalar")
}

/// The big-endian bytes of the wide integer `value`, below 2^256.
fn big_endian(value: &Wide) -> [u8; 32] {
    let mut bytes = value.to_le_bytes_32();
    bytes.reverse();
    bytes
}

/// The SHA-256 of the hex cell `message` of `row`.
fn message_hash(row: &Row) -> [u8; 32] {
    let cell = row.get("message").unwrap();
    let mut message = vec![0; cell.byte_len()];
    cell.parse_bytes_into(&mut message).unwrap();
    let mut digest = [0_u8; 32];
    let mut sha256 = Sha256::EMPTY;
    sha256.update(&message);
    sha256.finalize(&mut digest);
    digest
}

/// The 65 bytes r, s and the recovery id of `signature`.
fn encoded(signature: &Signature) -> [u8; 65] {
    let mut bytes = [0_u8; 65];
    let (halves, rest) = bytes.split_first_chunk_mut::<64>().unwrap();
    let (r_bytes, s_bytes) = halves.split_first_chunk_mut::<32>().unwrap();
    *r_bytes = signature.r_scalar.encode();
    *<&mut [u8; 32]>::try_from(s_bytes).unwrap() = signature.s_scalar.encode();
    rest[0] = signature.recovery_id;
    bytes
}

/// Checks the recovered key of `signature` against the encodings and the H160 of `row`.
fn check_recovery(row: &Row, hash: &[u8; 32], signature: &Signature) {
    let recovered =
        ecdsa::recover(hash, &signature.r_scalar, &signature.s_scalar, signature.recovery_id);
    let uncompressed = recovered.unwrap().to_uncompressed();
    assert_eq!(uncompressed, bytes::<65>(row, "uncompressed_public_key"));
    let mut address = [0_u8; 32];
    let mut keccak = Keccak256::EMPTY;
    keccak.update(&uncompressed[1..]);
    keccak.finalize(&mut address);
    assert_eq!(address[12..], bytes::<20>(row, "h160"));
    let decoded = Point::decode_uncompressed(&uncompressed).unwrap();
    let compressed = decoded.to_affine().unwrap().to_compressed();
    assert_eq!(compressed, bytes::<33>(row, "compressed_public_key"));
    let out_of_range = ecdsa::recover(hash, &signature.r_scalar, &signature.s_scalar, 4);
    assert_eq!(out_of_range.err(), Some(RecoverError::InvalidSignature));
}

#[test]
fn ecdsa_rows_sign_recover_and_encode() {
    for row in evm::ECDSA.rows() {
        let id = row.get("id").unwrap().as_str();
        let hash = bytes::<32>(&row, "message_hash");
        assert_eq!(message_hash(&row), hash, "{id}");
        let mut private_key = PrivateKey::ZERO;
        private_key.fill(&bytes(&row, "private_key"));
        let output = secp256k1::sign_with_public_key(&private_key, &hash).unwrap();
        let signature = secp256k1::sign(&private_key, &hash).unwrap();
        let public_key = secp256k1::public_key(&private_key).unwrap();
        let derived_key = ecdsa::public_key_derive(&private_key).unwrap();
        drop(private_key);
        assert_eq!(derived_key, public_key, "{id}");
        assert_eq!(signature.r_scalar.encode(), bytes::<32>(&row, "r"), "{id}");
        assert_eq!(signature.s_scalar.encode(), bytes::<32>(&row, "s"), "{id}");
        let recovery_id = row.get("recovery_id").unwrap().parse_unsigned().unwrap();
        assert_eq!(u128::from(signature.recovery_id), recovery_id, "{id}");
        let encoded_sig = encoded(&signature);
        assert_eq!(encoded_sig, bytes::<65>(&row, "signature"), "{id}");
        assert_eq!(encoded(&output.signature), encoded_sig, "{id}");
        assert_eq!(output.public_key, bytes::<33>(&row, "compressed_public_key"), "{id}");
        assert_eq!(public_key, output.public_key, "{id}");
        assert_eq!(ecdsa::verify(&encoded_sig, &derived_key, &hash), Ok(true), "{id}");
        let nonce_point = Point::mul_generator_affine(&scalar(&row, "nonce")).to_compressed();
        let nonce_x = <[u8; 32]>::try_from(&nonce_point[1..]).unwrap();
        assert_eq!(Scalar::reduce(&nonce_x).encode(), signature.r_scalar.encode(), "{id}");
        check_recovery(&row, &hash, &signature);
    }
}

#[test]
fn scalar_rows_give_their_results() {
    for row in evm::SCALAR.rows() {
        let id = row.get("id").unwrap().as_str();
        let left = scalar(&row, "a");
        let right = scalar(&row, "b");
        assert_eq!(left.add(&right).encode(), bytes::<32>(&row, "add"), "{id}");
        assert_eq!(left.sub(&right).encode(), bytes::<32>(&row, "sub"), "{id}");
        assert_eq!(left.mul(&right).encode(), bytes::<32>(&row, "mul"), "{id}");
        assert_eq!(left.inverse().encode(), bytes::<32>(&row, "inverse_a"), "{id}");
        assert_eq!(left.negate().encode(), bytes::<32>(&row, "negate_a"), "{id}");
        assert_eq!(left.low_s().encode(), bytes::<32>(&row, "low_s_a"), "{id}");
    }
}

#[test]
fn private_keys_outside_the_group_are_rejected() {
    for invalid in [[0_u8; 32], [0xFF; 32], big_endian(&Wide::from_words(&ORDER))] {
        let mut private_key = PrivateKey::ZERO;
        private_key.fill(&invalid);
        assert_eq!(
            secp256k1::sign(&private_key, &[1; 32]).err(),
            Some(ecdsa::SignError::InvalidPrivateKey)
        );
        assert_eq!(
            secp256k1::sign_with_public_key(&private_key, &[1; 32]).err(),
            Some(ecdsa::SignError::InvalidPrivateKey)
        );
        let public_key = secp256k1::public_key(&private_key);
        let derived_key = ecdsa::public_key_derive(&private_key);
        drop(private_key);
        assert_eq!(public_key, Err(PrivateKeyError::InvalidPrivateKey));
        assert_eq!(derived_key, Err(PrivateKeyError::InvalidPrivateKey));
    }
}

#[test]
fn scalar_arithmetic_agrees_with_independent_wide_integers() {
    let order = Wide::from_words(&ORDER);
    let one = Wide::from_words(&[1]);
    let cases = [
        Wide::ZERO,
        one,
        Wide::from_words(&[2]),
        Wide::power_of_two(64).checked_sub(one).unwrap(),
        Wide::power_of_two(64),
        Wide::power_of_two(128).checked_sub(one).unwrap(),
        Wide::power_of_two(128),
        Wide::power_of_two(192).checked_sub(one).unwrap(),
        Wide::power_of_two(192),
        Wide::from_words(&[
            0xDFE9_2F46_681B_20A0,
            0x5D57_6E73_57A4_501D,
            0xFFFF_FFFF_FFFF_FFFF,
            0x7FFF_FFFF_FFFF_FFFF,
        ]),
        order.checked_sub(Wide::from_words(&[2])).unwrap(),
        order.checked_sub(one).unwrap(),
        order,
        order.checked_add(one).unwrap(),
        Wide::power_of_two(256).checked_sub(one).unwrap(),
    ];
    for value in cases {
        check_scalar(&value, &cases, &order);
    }
}

/// Checks reduction, decoding and the arithmetic of `value` against every case it pairs with.
fn check_scalar(value: &Wide, cases: &[Wide], order: &Wide) {
    let value_bytes = big_endian(value);
    assert_eq!(Scalar::reduce(&value_bytes).encode(), big_endian(&value.rem(*order)));
    let decoded = Scalar::decode(&value_bytes);
    if value.checked_sub(*order).is_some() {
        assert_eq!(decoded.err(), Some(DecodeError::NonCanonical));
        return;
    }
    let left = decoded.unwrap();
    for other in cases {
        let Ok(right) = Scalar::decode(&big_endian(other)) else { continue };
        let sum = value.checked_add(*other).unwrap().rem(*order);
        let difference =
            value.checked_add(*order).unwrap().checked_sub(*other).unwrap().rem(*order);
        let product = Wide::mul_mod(*value, *other, *order);
        assert_eq!(left.add(&right).encode(), big_endian(&sum));
        assert_eq!(left.sub(&right).encode(), big_endian(&difference));
        assert_eq!(left.mul(&right).encode(), big_endian(&product));
        let square = Wide::mul_mod(*value, *value, *order);
        assert_eq!(left.mul(&left).encode(), big_endian(&square));
    }
    let inverse_exponent = order.checked_sub(Wide::from_words(&[2])).unwrap();
    let inverse = Wide::pow_mod(*value, inverse_exponent, *order);
    assert_eq!(left.inverse().encode(), big_endian(&inverse));
}
