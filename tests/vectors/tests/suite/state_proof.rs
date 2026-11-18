//! Every table of `vectors::state_proof`: its row count, the count of values
//! of each row, and the values of every column that is not text.

use vectors::state_proof;

use crate::support::{self, Kind};

#[test]
fn layout_v1_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        state_proof::LAYOUT_V1,
        3,
        &[
            ("state_root", Kind::Bytes),
            ("key", Kind::Bytes),
            ("value", Kind::Bytes),
            ("proof_nodes", Kind::BytesList),
        ],
    );
}

#[test]
fn read_proof_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        state_proof::READ_PROOF,
        1,
        &[
            ("block_number", Kind::Unsigned),
            ("block_hash", Kind::Bytes),
            ("state_root", Kind::Bytes),
            ("storage_key", Kind::Bytes),
            ("expected_value", Kind::Bytes),
            ("proof_nodes", Kind::BytesList),
            ("absent_key", Kind::Bytes),
        ],
    );
}

#[test]
fn tampered_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        state_proof::TAMPERED,
        1,
        &[("node_index", Kind::Unsigned), ("byte_index", Kind::Unsigned), ("xor", Kind::Unsigned)],
    );
}
