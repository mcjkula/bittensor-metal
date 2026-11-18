//! Every table of `vectors::scale`: its row count, the count of values
//! of each row, and the values of every column that is not text.

use vectors::scale;

use crate::support::{self, Kind};

#[test]
fn comment_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(scale::COMMENT, 1, &[]);
}

#[test]
fn compact_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(scale::COMPACT, 17, &[("value", Kind::Unsigned), ("bytes", Kind::Bytes)]);
}

#[test]
fn primitive_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(scale::PRIMITIVE, 19, &[("bytes", Kind::Bytes)]);
}

#[test]
fn sequence_holds_the_rows_of_the_fixture_and_they_read() {
    support::check(scale::SEQUENCE, 5, &[("value", Kind::Bytes), ("bytes", Kind::Bytes)]);
}
