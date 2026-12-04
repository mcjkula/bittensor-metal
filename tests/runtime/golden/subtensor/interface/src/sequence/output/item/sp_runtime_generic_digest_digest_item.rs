//! The variant item with scale-info id 18.

use scale::sequence;

use crate::fixed::{self, DecodeError};
use crate::sequence::output::SequenceError;

/// One decoded variant and the original tag that selects its payload.
#[derive(Debug, Clone, Copy)]
pub struct Variant<'input> {
    /// The upstream SCALE variant index.
    pub tag: u8,
    /// The borrowed fields of the variant.
    pub payload: Payload<'input>,
}

/// The data carried by an admitted variant.
#[derive(Debug, Clone, Copy)]
pub enum Payload<'input> {
    /// The variant has no fields.
    Empty,
    /// The complete payload is a byte sequence.
    Bytes(&'input [u8]),
    /// A fixed consensus engine identifier precedes the bytes.
    Engine {
        /// The bytes of the consensus engine identifier.
        engine_id: [u8; 4],
        /// The bytes of the engine's payload.
        bytes: &'input [u8],
    },
}

/// Reads one admitted variant and returns the suffix after its payload.
pub fn read(input: &[u8]) -> Result<(Variant<'_>, &[u8]), SequenceError> {
    let (tag, rest) = fixed::scalar::<u8>(input).map_err(SequenceError::Item)?;
    match tag {
        8 => Ok((Variant { tag, payload: Payload::Empty }, rest)),
        0 => {
            let (bytes, rest) = sequence::decode_bytes(rest).map_err(SequenceError::Bytes)?;
            Ok((Variant { tag, payload: Payload::Bytes(bytes) }, rest))
        }
        4..=6 => {
            let (engine_id, rest) =
                fixed::array(rest, fixed::scalar::<u8>, [0; 4]).map_err(SequenceError::Item)?;
            let (bytes, rest) = sequence::decode_bytes(rest).map_err(SequenceError::Bytes)?;
            Ok((Variant { tag, payload: Payload::Engine { engine_id, bytes } }, rest))
        }
        _ => Err(SequenceError::Item(DecodeError::InvalidTag)),
    }
}
