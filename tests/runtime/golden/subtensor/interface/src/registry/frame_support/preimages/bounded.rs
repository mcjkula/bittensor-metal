//! The type `frame_support.traits.preimages.Bounded`.

use crate::fixed::{self, DecodeError};
use crate::registry::primitive_types::h256;
use crate::sequence::system_extrinsic_data::Cursor;

/// The SCALE variants of `frame_support.traits.preimages.Bounded`.
#[derive(Debug, Clone, Copy)]
pub enum Bounded<'input> {
    /// The upstream `Legacy` variant.
    Legacy {
        /// The `hash` field of this event.
        hash: h256::H256,
    },
    /// The upstream `Inline` variant.
    Inline {
        /// The `value` field of this event.
        value: Cursor<'input>,
    },
    /// The upstream `Lookup` variant.
    Lookup {
        /// The `hash` field of this event.
        hash: h256::H256,
        /// The `len` field of this event.
        len: u32,
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(Bounded<'_>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => {
            let (hash, rest) = h256::H256::decode(rest)?;
            Ok((Bounded::Legacy { hash }, rest))
        }
        1 => {
            let (value, rest) = Cursor::read_event(rest)?;
            Ok((Bounded::Inline { value }, rest))
        }
        2 => {
            let (hash, rest) = h256::H256::decode(rest)?;
            let (len, rest) = fixed::scalar::<u32>(rest)?;
            Ok((Bounded::Lookup { hash, len }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
