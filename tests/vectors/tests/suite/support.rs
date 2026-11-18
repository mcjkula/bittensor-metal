//! The check that every table of the fixture modules passes.

use vectors::table::{Cell, Table};

/// How the values of a column are read.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Kind {
    /// `true` or `false`.
    Boolean,
    /// Lowercase hex bytes.
    Bytes,
    /// A list of lowercase hex bytes.
    BytesList,
    /// A decimal integer that may be negative.
    Signed,
    /// A decimal integer without a sign.
    Unsigned,
    /// A list of decimal integers without a sign.
    UnsignedList,
}

/// Asserts that `table` has `rows` rows, that each row has one value for
/// each field, and that each value of the listed columns reads as its kind.
/// A cell that holds no value passes every kind.
pub(crate) fn check(table: Table, rows: usize, columns: &[(&str, Kind)]) {
    let fields = table.header().cells().count();
    for row in table.rows() {
        assert_eq!(row.cells().count(), fields);
        for &(field, kind) in columns {
            let Some(cell) = row.get(field) else { panic!("no field {field}") };
            if !cell.is_null() {
                check_cell(cell, kind);
            }
        }
    }
    assert_eq!(table.rows().count(), rows);
}

/// Asserts that `cell` reads as `kind`.
fn check_cell(cell: Cell, kind: Kind) {
    match kind {
        Kind::Boolean => assert!(matches!(cell.as_str(), "true" | "false"), "{}", cell.as_str()),
        Kind::Bytes => check_bytes(cell),
        Kind::BytesList => {
            for item in cell.items() {
                check_bytes(item);
            }
        }
        Kind::Signed => assert_eq!(cell.parse_signed().err(), None, "{}", cell.as_str()),
        Kind::Unsigned => check_unsigned(cell),
        Kind::UnsignedList => {
            for item in cell.items() {
                check_unsigned(item);
            }
        }
    }
}

/// Asserts that `cell` holds lowercase hex bytes.
fn check_bytes(cell: Cell) {
    let mut bytes = vec![0; cell.byte_len()];
    assert_eq!(cell.parse_bytes_into(&mut bytes), Ok(()), "{}", cell.as_str());
}

/// Asserts that `cell` holds a decimal integer without a sign.
fn check_unsigned(cell: Cell) {
    assert_eq!(cell.parse_unsigned().err(), None, "{}", cell.as_str());
}
