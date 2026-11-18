//! Every table of `vectors::call_preimage`: its row count, the count of values
//! of each row, and the values of every column that is not text.

use vectors::call_preimage;

use crate::support::{self, Kind};

#[test]
fn preimage_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        call_preimage::PREIMAGE,
        1,
        &[
            ("preimage", Kind::Bytes),
            ("call_hash", Kind::Bytes),
            ("nested", Kind::Bytes),
            ("nested_relations", Kind::Bytes),
        ],
    );
}

#[test]
fn roots_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(call_preimage::ROOTS, 6, &[("kind", Kind::Unsigned), ("call", Kind::Bytes)]);
}
