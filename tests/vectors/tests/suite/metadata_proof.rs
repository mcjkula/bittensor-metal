//! Every table of `vectors::metadata_proof`: its row count, the count of values
//! of each row, and the values of every column that is not text.

use vectors::metadata_proof;

use crate::support::{self, Kind};

#[test]
fn current_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        metadata_proof::CURRENT,
        1,
        &[
            ("call", Kind::Bytes),
            ("extension", Kind::Bytes),
            ("implicit", Kind::Bytes),
            ("decimals", Kind::Unsigned),
            ("proof_bytes", Kind::Unsigned),
            ("proof_sha256", Kind::Bytes),
            ("digest", Kind::Bytes),
        ],
    );
}

#[test]
fn expectation_external_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        metadata_proof::EXPECTATION_EXTERNAL,
        1,
        &[
            ("extension", Kind::Bytes),
            ("implicit", Kind::Bytes),
            ("metadata_sha256", Kind::Bytes),
            ("digest", Kind::Bytes),
            ("spec_version", Kind::Unsigned),
            ("base58_prefix", Kind::Unsigned),
            ("decimals", Kind::Unsigned),
        ],
    );
}

#[test]
fn expectation_metadata_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(metadata_proof::EXPECTATION_METADATA, 16, &[("digest", Kind::Bytes)]);
}

#[test]
fn expectation_producer_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(metadata_proof::EXPECTATION_PRODUCER, 1, &[]);
}

#[test]
fn external_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        metadata_proof::EXTERNAL,
        1,
        &[("call", Kind::Bytes), ("proof", Kind::Bytes), ("digest", Kind::Bytes)],
    );
}

#[test]
fn malformed_proofs_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(metadata_proof::MALFORMED_PROOFS, 1, &[("malformed_proofs", Kind::BytesList)]);
}

#[test]
fn occurrence_census_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        metadata_proof::OCCURRENCE_CENSUS,
        29,
        &[
            ("version", Kind::Unsigned),
            ("call", Kind::Bytes),
            ("proof_sha256", Kind::Bytes),
            ("proof_size", Kind::Unsigned),
        ],
    );
}

#[test]
fn occurrence_closure_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        metadata_proof::OCCURRENCE_CLOSURE,
        2,
        &[
            ("version", Kind::Unsigned),
            ("call", Kind::Bytes),
            ("extension", Kind::Bytes),
            ("implicit", Kind::Bytes),
            ("proof", Kind::Bytes),
            ("digest", Kind::Bytes),
        ],
    );
}

#[test]
fn occurrence_zero_sized_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        metadata_proof::OCCURRENCE_ZERO_SIZED,
        1,
        &[
            ("proof", Kind::Bytes),
            ("call", Kind::Bytes),
            ("extension", Kind::Bytes),
            ("implicit", Kind::Bytes),
            ("header", Kind::Bytes),
        ],
    );
}

#[test]
fn transaction_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        metadata_proof::TRANSACTION,
        1,
        &[
            ("call", Kind::Bytes),
            ("extension", Kind::Bytes),
            ("implicit", Kind::Bytes),
            ("proof", Kind::Bytes),
            ("digest", Kind::Bytes),
        ],
    );
}
