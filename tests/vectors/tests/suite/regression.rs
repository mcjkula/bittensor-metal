//! Every table of `vectors::regression`: its row count, the count of values
//! of each row, and the values of every column that is not text.

use vectors::regression;

use crate::support::{self, Kind};

#[test]
fn compact_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(regression::COMPACT, 4, &[("expected", Kind::Bytes)]);
}

#[test]
fn derive_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(regression::DERIVE, 2, &[("seed", Kind::Bytes), ("public", Kind::Bytes)]);
}

#[test]
fn derive_reject_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        regression::DERIVE_REJECT,
        1,
        &[("seed", Kind::Bytes), ("status", Kind::Signed)],
    );
}

#[test]
fn ed25519_signature_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        regression::ED25519_SIGNATURE,
        1,
        &[
            ("seed", Kind::Bytes),
            ("public", Kind::Bytes),
            ("message", Kind::Bytes),
            ("signature", Kind::Bytes),
        ],
    );
}

#[test]
fn event_record_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(regression::EVENT_RECORD, 1, &[("events", Kind::Bytes)]);
}

#[test]
fn evm_address_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        regression::EVM_ADDRESS,
        1,
        &[("public_key", Kind::Bytes), ("expected", Kind::Bytes)],
    );
}

#[test]
fn keccak256_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(regression::KECCAK256, 1, &[("expected", Kind::Bytes)]);
}

#[test]
fn mnemonic_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(regression::MNEMONIC, 2, &[("expected", Kind::Bytes)]);
}

#[test]
fn runtime_decode_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(regression::RUNTIME_DECODE, 9, &[("response", Kind::Bytes)]);
}

#[test]
fn sha256_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(regression::SHA256, 1, &[("expected", Kind::Bytes)]);
}

#[test]
fn sha3_256_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(regression::SHA3_256, 1, &[("expected", Kind::Bytes)]);
}

#[test]
fn signing_payload_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        regression::SIGNING_PAYLOAD,
        1,
        &[
            ("extension_count", Kind::Unsigned),
            ("account", Kind::Bytes),
            ("call", Kind::Bytes),
            ("payload_expected", Kind::Bytes),
            ("genesis_hash", Kind::Bytes),
            ("head_hash", Kind::Bytes),
            ("signature", Kind::Bytes),
            ("signed_expected", Kind::Bytes),
        ],
    );
}

#[test]
fn storage_key_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(regression::STORAGE_KEY, 1, &[("expected", Kind::Bytes)]);
}

#[test]
fn suri_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(regression::SURI, 4, &[("seed", Kind::Bytes), ("public", Kind::Bytes)]);
}

#[test]
fn twox128_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(regression::TWOX128, 4, &[("expected", Kind::Bytes)]);
}
