//! Every table of `vectors::foreign`: its row count, the count of values
//! of each row, and the values of every column that is not text.

use vectors::foreign;

use crate::support::{self, Kind};

#[test]
fn aes256_gcm_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::AES256_GCM,
        3,
        &[
            ("aad", Kind::Bytes),
            ("ciphertext", Kind::Bytes),
            ("combined", Kind::Bytes),
            ("key", Kind::Bytes),
            ("nonce", Kind::Bytes),
            ("output_ark", Kind::Bytes),
            ("plaintext", Kind::Bytes),
            ("tag", Kind::Bytes),
        ],
    );
}

#[test]
fn bls12_381_fp_binary_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::BLS12_381_FP_BINARY,
        5,
        &[("a", Kind::Bytes), ("b", Kind::Bytes), ("expected", Kind::Bytes)],
    );
}

#[test]
fn bls12_381_fp_canonical_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::BLS12_381_FP_CANONICAL,
        5,
        &[("canonical", Kind::Boolean), ("input", Kind::Bytes)],
    );
}

#[test]
fn bls12_381_fp_invalid_length_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(foreign::BLS12_381_FP_INVALID_LENGTH, 2, &[("input", Kind::Bytes)]);
}

#[test]
fn bls12_381_fp_sgn0_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::BLS12_381_FP_SGN0,
        3,
        &[("input", Kind::Bytes), ("sgn0", Kind::Boolean)],
    );
}

#[test]
fn bls12_381_fp_sqrt_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::BLS12_381_FP_SQRT,
        2,
        &[
            ("has_root", Kind::Boolean),
            ("input", Kind::Bytes),
            ("root_a", Kind::Bytes),
            ("root_b", Kind::Bytes),
        ],
    );
}

#[test]
fn bls12_381_fp_unary_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::BLS12_381_FP_UNARY,
        3,
        &[("expected", Kind::Bytes), ("input", Kind::Bytes)],
    );
}

#[test]
fn bls12_381_fp_wide_be_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::BLS12_381_FP_WIDE_BE,
        3,
        &[("expected", Kind::Bytes), ("input", Kind::Bytes)],
    );
}

#[test]
fn bls12_381_fr_ark_canonical_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::BLS12_381_FR_ARK_CANONICAL,
        5,
        &[("canonical", Kind::Boolean), ("input", Kind::Bytes)],
    );
}

#[test]
fn bls12_381_fr_binary_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::BLS12_381_FR_BINARY,
        5,
        &[("a", Kind::Bytes), ("b", Kind::Bytes), ("expected", Kind::Bytes)],
    );
}

#[test]
fn bls12_381_fr_invalid_length_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(foreign::BLS12_381_FR_INVALID_LENGTH, 2, &[("input", Kind::Bytes)]);
}

#[test]
fn bls12_381_fr_reduce_be_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::BLS12_381_FR_REDUCE_BE,
        3,
        &[("expected_ark_le", Kind::Bytes), ("input", Kind::Bytes)],
    );
}

#[test]
fn bls12_381_fr_unary_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::BLS12_381_FR_UNARY,
        2,
        &[("expected", Kind::Bytes), ("input", Kind::Bytes)],
    );
}

#[test]
fn bls12_381_g1_decode_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::BLS12_381_G1_DECODE,
        11,
        &[("canonical", Kind::Boolean), ("input", Kind::Bytes), ("reencoded", Kind::Bytes)],
    );
}

#[test]
fn bls12_381_g1_points_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::BLS12_381_G1_POINTS,
        9,
        &[
            ("ark_sort_y", Kind::Boolean),
            ("compressed", Kind::Bytes),
            ("in_subgroup", Kind::Boolean),
            ("infinity", Kind::Boolean),
            ("on_curve", Kind::Boolean),
            ("rfc_sgn0_y", Kind::Boolean),
            ("x", Kind::Bytes),
            ("y", Kind::Bytes),
        ],
    );
}

#[test]
fn bls12_381_g2_decode_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::BLS12_381_G2_DECODE,
        12,
        &[("canonical", Kind::Boolean), ("input", Kind::Bytes), ("reencoded", Kind::Bytes)],
    );
}

#[test]
fn bls12_381_g2_points_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::BLS12_381_G2_POINTS,
        9,
        &[
            ("ark_sort_y", Kind::Boolean),
            ("compressed", Kind::Bytes),
            ("in_subgroup", Kind::Boolean),
            ("infinity", Kind::Boolean),
            ("on_curve", Kind::Boolean),
            ("rfc_first_nonzero_sgn0_y", Kind::Boolean),
            ("x_c0", Kind::Bytes),
            ("x_c1", Kind::Bytes),
            ("y_c0", Kind::Bytes),
            ("y_c1", Kind::Bytes),
        ],
    );
}

#[test]
fn bls12_381_hash_to_curve_parameters_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::BLS12_381_HASH_TO_CURVE_PARAMETERS,
        1,
        &[
            ("isogeny_coefficients_sha256", Kind::Bytes),
            ("swu_a", Kind::Bytes),
            ("swu_b", Kind::Bytes),
            ("swu_z", Kind::Bytes),
            ("xmd_count", Kind::Unsigned),
            ("xmd_len_per_element", Kind::Unsigned),
        ],
    );
}

#[test]
fn bls12_381_hash_to_g1_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::BLS12_381_HASH_TO_G1,
        4,
        &[
            ("compressed", Kind::Bytes),
            ("dst", Kind::Bytes),
            ("message", Kind::Bytes),
            ("output_x", Kind::Bytes),
            ("output_y", Kind::Bytes),
        ],
    );
}

#[test]
fn bls12_381_hash_to_g1_intermediate_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::BLS12_381_HASH_TO_G1_INTERMEDIATE,
        2,
        &[
            ("compressed", Kind::Bytes),
            ("dst", Kind::Bytes),
            ("message", Kind::Bytes),
            ("output_x", Kind::Bytes),
            ("output_y", Kind::Bytes),
            ("q0_x", Kind::Bytes),
            ("q0_y", Kind::Bytes),
            ("q1_x", Kind::Bytes),
            ("q1_y", Kind::Bytes),
            ("sum_x", Kind::Bytes),
            ("sum_y", Kind::Bytes),
            ("swu0_x", Kind::Bytes),
            ("swu0_y", Kind::Bytes),
            ("swu1_x", Kind::Bytes),
            ("swu1_y", Kind::Bytes),
            ("u0", Kind::Bytes),
            ("u1", Kind::Bytes),
            ("xmd", Kind::Bytes),
        ],
    );
}

#[test]
fn bls12_381_pairing_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::BLS12_381_PAIRING,
        1,
        &[
            ("bilinear_2_3_ark", Kind::Bytes),
            ("easy_final_ark", Kind::Bytes),
            ("final_ark", Kind::Bytes),
            ("g1_infinity_ark", Kind::Bytes),
            ("g2_infinity_ark", Kind::Bytes),
            ("miller_ark", Kind::Bytes),
        ],
    );
}

#[test]
fn bls12_381_pairing_prepared_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::BLS12_381_PAIRING_PREPARED,
        1,
        &[
            ("coefficient_count", Kind::Unsigned),
            ("coefficients_sha256", Kind::Bytes),
            ("first_add.0", Kind::Bytes),
            ("first_add.1", Kind::Bytes),
            ("first_add.2", Kind::Bytes),
            ("first_add.3", Kind::Bytes),
            ("first_add.4", Kind::Bytes),
            ("first_add.5", Kind::Bytes),
            ("first_double.0", Kind::Bytes),
            ("first_double.1", Kind::Bytes),
            ("first_double.2", Kind::Bytes),
            ("first_double.3", Kind::Bytes),
            ("first_double.4", Kind::Bytes),
            ("first_double.5", Kind::Bytes),
        ],
    );
}

#[test]
fn bls12_381_xmd_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::BLS12_381_XMD,
        1,
        &[
            ("dst", Kind::Bytes),
            ("message", Kind::Bytes),
            ("u0", Kind::Bytes),
            ("u1", Kind::Bytes),
            ("xmd", Kind::Bytes),
        ],
    );
}

#[test]
fn ed25519_suri_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(foreign::ED25519_SURI, 1, &[("public", Kind::Bytes)]);
}

#[test]
fn format_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(foreign::FORMAT, 1, &[]);
}

#[test]
fn fullident_components_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::FULLIDENT_COMPONENTS,
        1,
        &[
            ("aes_key", Kind::Bytes),
            ("ciphertext_ark", Kind::Bytes),
            ("identity_digest", Kind::Bytes),
            ("identity_point", Kind::Bytes),
            ("pairing_target_ark", Kind::Bytes),
            ("public_key", Kind::Bytes),
            ("public_key_times_r", Kind::Bytes),
            ("r_ark_le", Kind::Bytes),
            ("round", Kind::Unsigned),
            ("t_ark_le", Kind::Bytes),
            ("u", Kind::Bytes),
            ("v_mask", Kind::Bytes),
        ],
    );
}

#[test]
fn fullident_entropy_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::FULLIDENT_ENTROPY,
        3,
        &[
            ("aes_key", Kind::Bytes),
            ("r_ark_le", Kind::Bytes),
            ("r_digest_be", Kind::Bytes),
            ("sigma", Kind::Bytes),
            ("t_ark_le", Kind::Bytes),
        ],
    );
}

#[test]
fn fullident_h2_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(foreign::FULLIDENT_H2, 1, &[("output", Kind::Bytes)]);
}

#[test]
fn fullident_h3_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::FULLIDENT_H3,
        2,
        &[
            ("a", Kind::Bytes),
            ("b", Kind::Bytes),
            ("digest", Kind::Bytes),
            ("scalar_ark_le", Kind::Bytes),
        ],
    );
}

#[test]
fn fullident_h4_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::FULLIDENT_H4,
        4,
        &[("digest", Kind::Bytes), ("input", Kind::Bytes), ("output", Kind::Bytes)],
    );
}

#[test]
fn fullident_nonzero_scalar_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::FULLIDENT_NONZERO_SCALAR,
        1,
        &[
            ("round", Kind::Unsigned),
            ("t_ark_le", Kind::Bytes),
            ("aes_key", Kind::Bytes),
            ("nonce", Kind::Bytes),
            ("plaintext", Kind::Bytes),
            ("r_ark_le", Kind::Bytes),
            ("public_key_times_r", Kind::Bytes),
            ("pairing_target_ark", Kind::Bytes),
            ("v_mask", Kind::Bytes),
            ("public_key", Kind::Bytes),
            ("header_ark", Kind::Bytes),
            ("body_ark", Kind::Bytes),
            ("cipher_suite", Kind::Bytes),
            ("ciphertext_ark", Kind::Bytes),
        ],
    );
}

#[test]
fn ml_kem768_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::ML_KEM768,
        2,
        &[
            ("ciphertext", Kind::Bytes),
            ("d", Kind::Bytes),
            ("dk", Kind::Bytes),
            ("ek", Kind::Bytes),
            ("implicit_rejection.ciphertext", Kind::Bytes),
            ("implicit_rejection.shared_secret", Kind::Bytes),
            ("m", Kind::Bytes),
            ("shared_secret", Kind::Bytes),
            ("z", Kind::Bytes),
        ],
    );
}

#[test]
fn ml_kem768_malformed_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::ML_KEM768_MALFORMED,
        4,
        &[("offset", Kind::Unsigned), ("replacement", Kind::Bytes)],
    );
}

#[test]
fn producers_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(foreign::PRODUCERS, 1, &[]);
}

#[test]
fn quicknet_round_message_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::QUICKNET_ROUND_MESSAGE,
        3,
        &[
            ("identity_sha256", Kind::Bytes),
            ("output", Kind::Bytes),
            ("round", Kind::Unsigned),
            ("shake_digest_output", Kind::Bytes),
            ("w3f_message_bytes", Kind::Bytes),
            ("w3f_shake128_digest", Kind::Bytes),
        ],
    );
}

#[test]
fn quicknet_verify_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::QUICKNET_VERIFY,
        8,
        &[
            ("key_valid", Kind::Boolean),
            ("pairing_valid", Kind::Boolean),
            ("public_key", Kind::Bytes),
            ("pulse_valid", Kind::Boolean),
            ("randomness", Kind::Bytes),
            ("round", Kind::Unsigned),
            ("signature", Kind::Bytes),
            ("signature_valid", Kind::Boolean),
        ],
    );
}

#[test]
fn shield_ciphertexts_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::SHIELD_CIPHERTEXTS,
        2,
        &[
            ("ciphertext", Kind::Bytes),
            ("m", Kind::Bytes),
            ("nonce", Kind::Bytes),
            ("plaintext", Kind::Bytes),
        ],
    );
}

#[test]
fn shield_ciphertext_malformed_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::SHIELD_CIPHERTEXT_MALFORMED,
        7,
        &[("offset", Kind::Unsigned), ("xor", Kind::Unsigned), ("replacement", Kind::Bytes)],
    );
}

#[test]
fn sr25519_sign_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::SR25519_SIGN,
        1,
        &[
            ("ctx", Kind::Bytes),
            ("entropy", Kind::Bytes),
            ("msg", Kind::Bytes),
            ("public", Kind::Bytes),
            ("seed", Kind::Bytes),
            ("signature", Kind::Bytes),
        ],
    );
}

#[test]
fn sr25519_soft_derive_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::SR25519_SOFT_DERIVE,
        1,
        &[
            ("chain_code", Kind::Bytes),
            ("child_public", Kind::Bytes),
            ("parent_seed", Kind::Bytes),
            ("returned_chain_code", Kind::Bytes),
        ],
    );
}

#[test]
fn tle_ciphertext_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::TLE_CIPHERTEXT,
        1,
        &[
            ("aes_key", Kind::Bytes),
            ("body_ark", Kind::Bytes),
            ("cipher_suite", Kind::Bytes),
            ("ciphertext_ark", Kind::Bytes),
            ("header_ark", Kind::Bytes),
            ("nonce", Kind::Bytes),
            ("plaintext", Kind::Bytes),
            ("round", Kind::Unsigned),
            ("t_ark_le", Kind::Bytes),
        ],
    );
}

#[test]
fn weights_commit_hash_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::WEIGHTS_COMMIT_HASH,
        3,
        &[
            ("account", Kind::Bytes),
            ("hash", Kind::Bytes),
            ("netuid", Kind::Unsigned),
            ("salt", Kind::UnsignedList),
            ("uids", Kind::UnsignedList),
            ("values", Kind::UnsignedList),
            ("version_key", Kind::Unsigned),
        ],
    );
}

#[test]
fn weights_tlock_decode_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(foreign::WEIGHTS_TLOCK_DECODE, 1, &[("scale", Kind::Bytes)]);
}

#[test]
fn weights_tlock_payload_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        foreign::WEIGHTS_TLOCK_PAYLOAD,
        1,
        &[
            ("ciphertext_ark", Kind::Bytes),
            ("hotkey", Kind::Bytes),
            ("scale", Kind::Bytes),
            ("uids", Kind::UnsignedList),
            ("values", Kind::UnsignedList),
            ("version_key", Kind::Unsigned),
        ],
    );
}
