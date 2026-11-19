//! The failure every encoder shares.

/// Reasons an encoder writes nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// The output holds fewer bytes than the encoding.
    OutputTooSmall,
}
