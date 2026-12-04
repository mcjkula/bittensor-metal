//! The type `pallet_subtensor.pallet.EpochConsensus`.

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::pallet_subtensor::pallet::epoch_consensus;

use crate::input::Mirror;

/// The C layout of the input of `pallet_subtensor.pallet.EpochConsensus`
/// (`BittensorMetalNodeSubtensorPalletSubtensorPalletEpochConsensus`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct EpochConsensus {
    /// The index of the variant.
    kind: u8,
}

const _: () = assert!(
    size_of::<EpochConsensus>() == 1,
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletEpochConsensus` is 1 bytes"
);
const _: () = assert!(
    align_of::<EpochConsensus>() == 1,
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletEpochConsensus` is aligned to 1"
);

impl Mirror for EpochConsensus {
    type Native<'call> = epoch_consensus::EpochConsensus;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        match self.kind {
            0 => Ok(epoch_consensus::EpochConsensus::Yuma),
            1 => Ok(epoch_consensus::EpochConsensus::Null),
            _ => Err(EncodeError::InvalidValue),
        }
    }
}
