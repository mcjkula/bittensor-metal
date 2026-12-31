use super::*;
use crate::p384::field::Fp;

fn scalar_from_u8(value: u8) -> [u8; PRIVATE_KEY_BYTES] {
    let mut bytes = [0_u8; PRIVATE_KEY_BYTES];
    bytes[PRIVATE_KEY_BYTES - 1] = value;
    bytes
}

#[test]
fn field_invert_sqrt_and_point_order_hold() {
    let mut seven_bytes = [0_u8; PRIVATE_KEY_BYTES];
    seven_bytes[PRIVATE_KEY_BYTES - 1] = 7;
    let seven = Fp::decode_strict(&seven_bytes).unwrap();
    let inv = seven.invert();
    assert!(seven.mul(&inv).ct_eq(&Fp::ONE));
    let sq = seven.sqr();
    let root = sq.sqrt().unwrap();
    assert!(root.ct_eq(&seven) || root.ct_eq(&seven.neg()));

    let g_compressed = Point::GENERATOR.encode_compressed().unwrap();
    let decoded_g = Point::decode_compressed(&g_compressed).unwrap();
    assert_eq!(decoded_g.encode_compressed().unwrap(), g_compressed);
    assert!(validate_public_key(&g_compressed));

    // `(n - 1) * G + G == O`.
    let n_minus_1 = Scalar::ONE.neg();
    let p_n_minus_1 = Point::mul_generator_ct(&n_minus_1);
    assert!(p_n_minus_1.add(&Point::GENERATOR).affine().is_none());
}

#[test]
fn sign_verify_round_trip_and_strict_rejections() {
    let mut key = PrivateKey::ZERO;
    key.fill(&scalar_from_u8(42));
    let pubkey = public_key_derive(&key).unwrap();
    assert!(validate_public_key(&pubkey));

    let message = b"bittensor/p384-rolling/v1/test";
    let mut signature = [0_u8; SIGNATURE_BYTES];
    sign_message(&key, message, &mut signature).unwrap();
    assert!(verify_message(&pubkey, message, &signature));

    // Tampered message & signature fail.
    assert!(!verify_message(&pubkey, b"wrong", &signature));
    let mut bad_sig = signature;
    bad_sig[0] ^= 1;
    assert!(!verify_message(&pubkey, message, &bad_sig));

    // High-S malleable twin `(r, n - s)` is strictly rejected.
    let mut high_s_sig = signature;
    let s_scalar = Scalar::decode_strict(signature[48..96].first_chunk::<48>().unwrap()).unwrap();
    let high_s = s_scalar.neg();
    high_s.encode_into(high_s_sig[48..96].first_chunk_mut::<48>().unwrap());
    assert!(!verify_message(&pubkey, message, &high_s_sig));

    // Invalid private keys (0 and >= n) rejected.
    let mut zero_key = PrivateKey::ZERO;
    assert_eq!(public_key_derive(&zero_key), Err(PrivateKeyError::InvalidPrivateKey));
    zero_key.fill(&[0xFF; PRIVATE_KEY_BYTES]);
    assert_eq!(public_key_derive(&zero_key), Err(PrivateKeyError::InvalidPrivateKey));

    // Bad SEC1 prefix rejected.
    let mut bad_pk = pubkey;
    bad_pk[0] = 0x04;
    assert!(!validate_public_key(&bad_pk));
    assert!(!verify_message(&bad_pk, message, &signature));
}
