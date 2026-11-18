//! Every table of `vectors::polkadot`: its row count, the count of values
//! of each row, and the values of every column that is not text.

use vectors::polkadot;

use crate::support::{self, Kind};

#[test]
fn proofs_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        polkadot::PROOFS,
        2,
        &[
            ("spec_version", Kind::Unsigned),
            ("transaction_version", Kind::Unsigned),
            ("type_count", Kind::Unsigned),
            ("call", Kind::Bytes),
            ("extension", Kind::Bytes),
            ("implicit", Kind::Bytes),
            ("digest", Kind::Bytes),
            ("proof", Kind::Bytes),
        ],
    );
}
