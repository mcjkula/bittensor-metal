//! The type `pallet_hashed_accounts.AccountRecord`.

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_hashed::descriptor::view::DescriptorView;

/// The decoded fields of `pallet_hashed_accounts.AccountRecord`.
#[derive(Debug, Clone, Copy)]
pub struct AccountRecord {
    /// The `descriptor` field of this event.
    pub descriptor: DescriptorView,
    /// The `generation` field of this event.
    pub generation: u64,
    /// The `commitment` field of this event.
    pub commitment: [u8; 32],
}

impl AccountRecord {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (descriptor, rest) = DescriptorView::read(rest)?;
        let (generation, rest) = fixed::scalar::<u64>(rest)?;
        let (commitment, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 32])?;
        Ok((Self { descriptor, generation, commitment }, rest))
    }
}
