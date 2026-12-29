//! Reasons the fixtures cannot be written.

use core::fmt;

use bittensor_metadata::decode::census::SizeError;
use bittensor_metadata::decode::{OpenError, QueryError, VariantError};
use bittensor_metadata::proof::GenerateError;
use vectors::table::{HexError, IntegerError};

/// Reasons the fixtures cannot be generated from the vectors and the metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FixtureError {
    /// A byte array would be empty, which C does not allow.
    Empty,
    /// A text cannot be formatted.
    Format(fmt::Error),
    /// The metadata cannot be opened, measured or generated from.
    Generate(GenerateError),
    /// A cell is not lowercase hex.
    Hex(HexError),
    /// A cell is not an unsigned integer.
    Integer(IntegerError),
    /// The parts of a patched metadata do not join into it.
    Mismatch,
    /// A table has no such field.
    MissingField(&'static str),
    /// The metadata has no such call, variant or vector.
    MissingItem,
    /// A table has no such row.
    MissingRow,
    /// The metadata cannot be opened.
    Open(OpenError),
    /// A size or an offset overflows its type.
    Overflow,
    /// The metadata cannot be queried.
    Query(QueryError),
    /// The workspace of the metadata cannot be measured.
    Size(SizeError),
    /// An enum of the metadata cannot be read.
    Variant(VariantError),
}
