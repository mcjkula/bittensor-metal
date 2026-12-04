//! The decoded sequence `StakeInfoRuntimeApi.get_stake_availability_for_coldkeys`.

use crate::fixed;
use crate::registry::tuples::stake_info_runtime_api_get_stake_availability_for_coldkeys_item::StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItem;
use crate::sequence::{self, Sequence};

/// A cursor over the decoded sequence
/// `StakeInfoRuntimeApi.get_stake_availability_for_coldkeys`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(
            input,
            None,
            StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItem::read,
        )?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(
        &mut self,
    ) -> Result<
        Option<StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItem<'input>>,
        fixed::DecodeError,
    > {
        self.items.next_item(StakeInfoRuntimeApiGetStakeAvailabilityForColdkeysItem::read)
    }
}
