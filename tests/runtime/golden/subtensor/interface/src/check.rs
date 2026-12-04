//! The failures of the encoders of layouts that hold a `bool` or a `char`.

use scale::output::EncodeError;

/// Reasons the encoder of a layout that holds a `bool` or a `char` writes nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckedEncodeError {
    /// A `bool` field holds a byte other than 0 and 1.
    Bool,
    /// A `char` field holds a number that is not a Unicode scalar value.
    Char,
    /// The output holds fewer bytes than the encoding; the inner error says so.
    Output(EncodeError),
}
