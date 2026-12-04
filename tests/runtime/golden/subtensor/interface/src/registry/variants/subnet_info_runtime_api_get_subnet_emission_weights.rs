//! The type `Option`.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_subtensor::rpc_info::subnet_info::subnet_emission_weights::SubnetEmissionWeights;

/// The SCALE variants of `Option`.
#[expect(
    clippy::large_enum_variant,
    reason = "crate::registry::variants::subnet_info_runtime_api_get_subnet_emission_weights::read returns the decoded variant without allocation"
)]
#[derive(Debug, Clone, Copy)]
pub enum OptionKind<'input> {
    /// The upstream `None` variant.
    None,
    /// The upstream `Some` variant.
    Some {
        /// The `value` field of this event.
        value: SubnetEmissionWeights<'input>,
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(OptionKind<'_>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => Ok((OptionKind::None, rest)),
        1 => {
            let (value, rest) = SubnetEmissionWeights::read(rest)?;
            Ok((OptionKind::Some { value }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
