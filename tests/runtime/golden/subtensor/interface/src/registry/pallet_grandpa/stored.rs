//! The type The SCALE variants of `Stored`..

use crate::fixed::{self, DecodeError};

/// The SCALE variants of `Stored`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stored {
    /// The upstream `Live` variant.
    Live,
    /// The upstream `PendingPause` variant.
    PendingPause {
        /// The upstream `scheduled_at` field.
        scheduled_at: u32,
        /// The upstream `delay` field.
        delay: u32,
    },
    /// The upstream `Paused` variant.
    Paused,
    /// The upstream `PendingResume` variant.
    PendingResume {
        /// The upstream `scheduled_at` field.
        scheduled_at: u32,
        /// The upstream `delay` field.
        delay: u32,
    },
}

impl Stored {
    /// Reads the SCALE tag and its payload.
    pub fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        match tag {
            0 => Ok((Self::Live, rest)),
            1 => {
                let (scheduled_at, rest) = fixed::scalar::<u32>(rest)?;
                let (delay, rest) = fixed::scalar::<u32>(rest)?;
                Ok((Self::PendingPause { scheduled_at, delay }, rest))
            }
            2 => Ok((Self::Paused, rest)),
            3 => {
                let (scheduled_at, rest) = fixed::scalar::<u32>(rest)?;
                let (delay, rest) = fixed::scalar::<u32>(rest)?;
                Ok((Self::PendingResume { scheduled_at, delay }, rest))
            }
            _ => Err(DecodeError::InvalidTag),
        }
    }
}
