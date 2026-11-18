//! Every table of `vectors::rpc`: its row count, the count of values
//! of each row, and the values of every column that is not text.

use vectors::rpc;

use crate::support::{self, Kind};

#[test]
fn call_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(rpc::CALL, 5, &[("request_id", Kind::Unsigned), ("hex_param", Kind::Bytes)]);
}

#[test]
fn json_malformed_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(rpc::JSON_MALFORMED, 11, &[]);
}

#[test]
fn json_number_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(rpc::JSON_NUMBER, 5, &[("value", Kind::Signed)]);
}

#[test]
fn json_token_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(rpc::JSON_TOKEN, 3, &[]);
}

#[test]
fn json_unescape_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(rpc::JSON_UNESCAPE, 4, &[("utf8", Kind::Bytes)]);
}

#[test]
fn producer_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(rpc::PRODUCER, 1, &[]);
}
