//! The type `Option`.

use metadata::registry::TypeId;

use crate::fixed::{self, DecodeError};
use crate::sequence::output::{self, DecodedSequence};
use crate::wire_registry;

/// The SCALE variants of `Option`.
#[derive(Debug, Clone, Copy)]
pub enum OptionKind<'input> {
    /// The upstream `None` variant.
    None,
    /// The upstream `Some` variant.
    Some {
        /// The `value` field of this event.
        value: DecodedSequence<'input>,
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(OptionKind<'_>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => Ok((OptionKind::None, rest)),
        1 => {
            let (value, rest) =
                output::read_field(rest, &wire_registry::REGISTRY, TypeId::new(20), 2)?;
            Ok((OptionKind::Some { value }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
