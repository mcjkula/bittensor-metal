//! Every table of `vectors::signing`: its row count, the count of values
//! of each row, and the values of every column that is not text.

use vectors::signing;

use crate::support::{self, Kind};

#[test]
fn transaction_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        signing::TRANSACTION,
        1,
        &[
            ("block_number", Kind::Unsigned),
            ("block_hash", Kind::Bytes),
            ("parent_hash", Kind::Bytes),
            ("state_root", Kind::Bytes),
            ("extrinsics_root", Kind::Bytes),
            ("encoded_digest", Kind::Bytes),
            ("extension", Kind::Bytes),
            ("implicit", Kind::Bytes),
            ("encoded_header", Kind::Bytes),
            ("last_runtime_upgrade_proof_nodes", Kind::BytesList),
        ],
    );
}

#[test]
fn rfc0078_modes_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        signing::RFC0078_MODES,
        2,
        &[
            ("proof", Kind::Bytes),
            ("call", Kind::Bytes),
            ("extension", Kind::Bytes),
            ("implicit", Kind::Bytes),
        ],
    );
}
