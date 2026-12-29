//! The failure every encoder shares.

use core::error::Error;
use core::fmt;

/// Reasons an encoder writes nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// The output holds fewer bytes than the encoding.
    OutputTooSmall,
}

impl fmt::Display for EncodeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::OutputTooSmall => "output buffer is smaller than the SCALE encoding",
        })
    }
}

impl Error for EncodeError {}
