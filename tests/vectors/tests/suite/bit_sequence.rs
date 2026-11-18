//! Every table of `vectors::bit_sequence`: its row count, the count of values
//! of each row, and the values of every column that is not text.

use vectors::bit_sequence;

use crate::support::{self, Kind};

#[test]
fn invalid_metadata_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        bit_sequence::INVALID_METADATA,
        16,
        &[("base_sha256", Kind::Bytes), ("type_id", Kind::Unsigned), ("version", Kind::Unsigned)],
    );
}

#[test]
fn invalid_metadata_patches_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        bit_sequence::INVALID_METADATA_PATCHES,
        32,
        &[
            ("row", Kind::Unsigned),
            ("expected", Kind::Bytes),
            ("offset", Kind::Unsigned),
            ("replacement", Kind::Bytes),
        ],
    );
}

#[test]
fn metadata_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        bit_sequence::METADATA,
        16,
        &[
            ("base_sha256", Kind::Bytes),
            ("call_prefix", Kind::Bytes),
            ("call_type_id", Kind::Unsigned),
            ("extension_index", Kind::Unsigned),
            ("order", Kind::Unsigned),
            ("store", Kind::Unsigned),
            ("type_id", Kind::Unsigned),
            ("version", Kind::Unsigned),
        ],
    );
}

#[test]
fn metadata_patches_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        bit_sequence::METADATA_PATCHES,
        80,
        &[
            ("row", Kind::Unsigned),
            ("expected", Kind::Bytes),
            ("offset", Kind::Unsigned),
            ("replacement", Kind::Bytes),
        ],
    );
}

#[test]
fn provenance_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(bit_sequence::PROVENANCE, 1, &[]);
}

#[test]
fn vectors_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        bit_sequence::VECTORS,
        144,
        &[
            ("bit_len", Kind::Unsigned),
            ("encoded", Kind::Bytes),
            ("order", Kind::Unsigned),
            ("storage", Kind::Bytes),
            ("store", Kind::Unsigned),
        ],
    );
}
