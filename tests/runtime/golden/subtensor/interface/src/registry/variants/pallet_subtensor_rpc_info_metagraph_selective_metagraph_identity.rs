//! The type `Option`.

use crate::fixed::{self, DecodeError};
use crate::registry::variants::pallet_subtensor_pallet_event_view_network_registration_queued_identity;

/// The SCALE variants of `Option`.
#[expect(
    clippy::large_enum_variant,
    reason = "crate::registry::variants::pallet_subtensor_rpc_info_metagraph_selective_metagraph_identity::read returns the decoded variant without allocation"
)]
#[derive(Debug, Clone, Copy)]
pub enum OptionKind<'input> {
    /// The upstream `None` variant.
    None,
    /// The upstream `Some` variant.
    Some {
        /// The `value` field of this event.
        value: pallet_subtensor_pallet_event_view_network_registration_queued_identity::OptionKind<
            'input,
        >,
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(OptionKind<'_>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => Ok((OptionKind::None, rest)),
        1 => {
            let (value, rest) =
                pallet_subtensor_pallet_event_view_network_registration_queued_identity::read(
                    rest,
                )?;
            Ok((OptionKind::Some { value }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
