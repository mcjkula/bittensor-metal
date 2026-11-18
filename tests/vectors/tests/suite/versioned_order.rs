//! Every table of `vectors::versioned_order`: its row count, the count of values
//! of each row, and the values of every column that is not text.

use vectors::versioned_order;

use crate::support::{self, Kind};

#[test]
fn orders_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        versioned_order::ORDERS,
        3,
        &[
            ("encoded", Kind::Bytes),
            ("signer", Kind::Bytes),
            ("wrapped", Kind::Bytes),
            ("readable_payload", Kind::Bytes),
            ("readable_message", Kind::Bytes),
            ("readable_ed25519_signature", Kind::Bytes),
        ],
    );
}
