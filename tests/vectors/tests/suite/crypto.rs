//! Every table of `vectors::crypto`: its row count, the count of values
//! of each row, and the values of every column that is not text.

use vectors::crypto;

use crate::support::{self, Kind};

#[test]
fn blake2b_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        crypto::BLAKE2B,
        3,
        &[
            ("input", Kind::Bytes),
            ("digest_64", Kind::Bytes),
            ("digest_128", Kind::Bytes),
            ("digest_256", Kind::Bytes),
        ],
    );
}

#[test]
fn blake3_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(crypto::BLAKE3, 6, &[("length", Kind::Unsigned), ("digest", Kind::Bytes)]);
}

#[test]
fn curve25519_field_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        crypto::CURVE25519_FIELD,
        6,
        &[
            ("input", Kind::Bytes),
            ("reduced", Kind::Bytes),
            ("canonical", Kind::Boolean),
            ("canonical_ignore_top_bit", Kind::Boolean),
        ],
    );
}

#[test]
fn curve25519_scalar_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        crypto::CURVE25519_SCALAR,
        6,
        &[("input", Kind::Bytes), ("reduced", Kind::Bytes), ("canonical", Kind::Boolean)],
    );
}

#[test]
fn ed25519_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        crypto::ED25519,
        4,
        &[
            ("seed", Kind::Bytes),
            ("public", Kind::Bytes),
            ("message", Kind::Bytes),
            ("signature", Kind::Bytes),
        ],
    );
}

#[test]
fn ed25519_derive_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(crypto::ED25519_DERIVE, 1, &[("public", Kind::Bytes)]);
}

#[test]
fn entropy_to_mnemonic_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        crypto::ENTROPY_TO_MNEMONIC,
        1,
        &[("entropy", Kind::Bytes), ("seed", Kind::Bytes)],
    );
}

#[test]
fn hmac_sha256_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        crypto::HMAC_SHA256,
        5,
        &[("key", Kind::Bytes), ("input", Kind::Bytes), ("digest", Kind::Bytes)],
    );
}

#[test]
fn keccak256_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(crypto::KECCAK256, 3, &[("input", Kind::Bytes), ("digest", Kind::Bytes)]);
}

#[test]
fn mnemonic_to_entropy_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        crypto::MNEMONIC_TO_ENTROPY,
        4,
        &[("entropy", Kind::Bytes), ("valid", Kind::Boolean)],
    );
}

#[test]
fn ristretto255_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        crypto::RISTRETTO255,
        3,
        &[("scalar", Kind::Unsigned), ("encoded", Kind::Bytes)],
    );
}

#[test]
fn ristretto255_invalid_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(crypto::RISTRETTO255_INVALID, 2, &[("encoded", Kind::Bytes)]);
}

#[test]
fn ristretto255_invalid_additional_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(crypto::RISTRETTO255_INVALID_ADDITIONAL, 19, &[("encoded", Kind::Bytes)]);
}

#[test]
fn sha256_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(crypto::SHA256, 3, &[("input", Kind::Bytes), ("digest", Kind::Bytes)]);
}

#[test]
fn sha3_256_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(crypto::SHA3_256, 4, &[("input", Kind::Bytes), ("digest", Kind::Bytes)]);
}

#[test]
fn sr25519_derive_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        crypto::SR25519_DERIVE,
        2,
        &[
            ("hard", Kind::Boolean),
            ("parent_seed", Kind::Bytes),
            ("cc", Kind::Bytes),
            ("child_public", Kind::Bytes),
        ],
    );
}

#[test]
fn sr25519_public_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(crypto::SR25519_PUBLIC, 2, &[("seed", Kind::Bytes), ("public", Kind::Bytes)]);
}

#[test]
fn twox256_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(crypto::TWOX256, 1, &[("input", Kind::Bytes), ("digest", Kind::Bytes)]);
}

#[test]
fn xxhash64_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(crypto::XXHASH64, 6, &[("length", Kind::Unsigned), ("digest", Kind::Unsigned)]);
}
