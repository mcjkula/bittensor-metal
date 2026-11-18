//! Every table of `vectors::shield`: its row count, the count of values
//! of each row, and the values of every column that is not text.

use vectors::shield;

use crate::support::{self, Kind};

#[test]
fn transaction_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        shield::TRANSACTION,
        1,
        &[
            ("outer_call", Kind::Bytes),
            ("outer_extension", Kind::Bytes),
            ("outer_implicit", Kind::Bytes),
            ("outer_proof", Kind::Bytes),
            ("outer_proof_bytes", Kind::Unsigned),
            ("outer_proof_sha256", Kind::Bytes),
            ("state_proof_nodes", Kind::BytesList),
            ("encoded_next_key", Kind::Bytes),
            ("next_key_expires_at", Kind::Unsigned),
        ],
    );
}
