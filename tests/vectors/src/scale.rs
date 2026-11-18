//! SCALE encodings of `scale_crypto.json`.

use crate::table::Table;

/// The description of the SCALE vectors.
pub static COMMENT: Table = Table::from_text(include_str!("../scale_crypto.tsv"));

/// Compact encodings of unsigned integers up to `u128::MAX`.
pub static COMPACT: Table = Table::from_text(include_str!("../scale_crypto.compact.tsv"));

/// Encodings of booleans and fixed-width integers; `value` is `true`, `false` or an integer.
pub static PRIMITIVE: Table = Table::from_text(include_str!("../scale_crypto.primitive.tsv"));

/// Encodings of byte sequences.
pub static SEQUENCE: Table = Table::from_text(include_str!("../scale_crypto.sequence.tsv"));
