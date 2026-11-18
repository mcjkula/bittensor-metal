//! Every table of `vectors::evm`: its row count, the count of values
//! of each row, and the values of every column that is not text.

use vectors::evm;

use crate::support::{self, Kind};

#[test]
fn association_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        evm::ASSOCIATION,
        1,
        &[
            ("hotkey", Kind::Bytes),
            ("block_number", Kind::Unsigned),
            ("block_scale", Kind::Bytes),
            ("block_hash", Kind::Bytes),
            ("message", Kind::Bytes),
            ("eip191_preimage", Kind::Bytes),
            ("message_hash", Kind::Bytes),
            ("private_key", Kind::Bytes),
            ("r", Kind::Bytes),
            ("s", Kind::Bytes),
            ("recovery_id", Kind::Unsigned),
            ("signature_v27", Kind::Bytes),
            ("evm_address", Kind::Bytes),
        ],
    );
}

#[test]
fn ecdsa_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        evm::ECDSA,
        3,
        &[
            ("private_key", Kind::Bytes),
            ("message", Kind::Bytes),
            ("message_hash", Kind::Bytes),
            ("nonce", Kind::Bytes),
            ("r", Kind::Bytes),
            ("s", Kind::Bytes),
            ("recovery_id", Kind::Unsigned),
            ("signature", Kind::Bytes),
            ("compressed_public_key", Kind::Bytes),
            ("uncompressed_public_key", Kind::Bytes),
            ("h160", Kind::Bytes),
        ],
    );
}

#[test]
fn field_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        evm::FIELD,
        3,
        &[
            ("a", Kind::Bytes),
            ("b", Kind::Bytes),
            ("add", Kind::Bytes),
            ("sub", Kind::Bytes),
            ("mul", Kind::Bytes),
            ("square_a", Kind::Bytes),
            ("inverse_a", Kind::Bytes),
            ("sqrt_input", Kind::Bytes),
            ("sqrt_root_a", Kind::Bytes),
            ("sqrt_root_b", Kind::Bytes),
        ],
    );
}

#[test]
fn group_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        evm::GROUP,
        5,
        &[
            ("scalar", Kind::Bytes),
            ("compressed", Kind::Bytes),
            ("uncompressed", Kind::Bytes),
            ("x", Kind::Bytes),
            ("y", Kind::Bytes),
        ],
    );
}

#[test]
fn h160_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        evm::H160,
        3,
        &[
            ("compressed_public_key", Kind::Bytes),
            ("uncompressed_public_key", Kind::Bytes),
            ("h160", Kind::Bytes),
            ("account_id", Kind::Bytes),
        ],
    );
}

#[test]
fn producer_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(evm::PRODUCER, 1, &[]);
}

#[test]
fn rfc6979_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        evm::RFC6979,
        3,
        &[
            ("private_key", Kind::Bytes),
            ("message", Kind::Bytes),
            ("message_hash", Kind::Bytes),
            ("nonce", Kind::Bytes),
        ],
    );
}

#[test]
fn rlp_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        evm::RLP,
        7,
        &[("input", Kind::Bytes), ("encoded", Kind::Bytes), ("item_count", Kind::Unsigned)],
    );
}

#[test]
fn scalar_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        evm::SCALAR,
        3,
        &[
            ("a", Kind::Bytes),
            ("b", Kind::Bytes),
            ("add", Kind::Bytes),
            ("sub", Kind::Bytes),
            ("mul", Kind::Bytes),
            ("inverse_a", Kind::Bytes),
            ("negate_a", Kind::Bytes),
            ("low_s_a", Kind::Bytes),
        ],
    );
}

#[test]
fn transaction_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(
        evm::TRANSACTION,
        4,
        &[
            ("private_key", Kind::Bytes),
            ("chain_id", Kind::Unsigned),
            ("nonce", Kind::Unsigned),
            ("gas_limit", Kind::Unsigned),
            ("to", Kind::Bytes),
            ("value", Kind::Unsigned),
            ("data", Kind::Bytes),
            ("gas_price", Kind::Unsigned),
            ("max_priority_fee_per_gas", Kind::Unsigned),
            ("max_fee_per_gas", Kind::Unsigned),
            ("access_list_rlp", Kind::Bytes),
            ("authorization_list_rlp", Kind::Bytes),
            ("unsigned", Kind::Bytes),
            ("signing_hash", Kind::Bytes),
            ("r", Kind::Bytes),
            ("s", Kind::Bytes),
            ("v", Kind::Unsigned),
            ("y_parity", Kind::Unsigned),
            ("recovery_id", Kind::Unsigned),
            ("signed", Kind::Bytes),
            ("transaction_hash", Kind::Bytes),
            ("sender", Kind::Bytes),
        ],
    );
}
