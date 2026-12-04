//! The type `pallet_subtensor.pallet.ConsensusMode`.

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::pallet_subtensor::pallet::consensus_mode;

use crate::input::Mirror;

/// The C layout of the input of `pallet_subtensor.pallet.ConsensusMode`
/// (`BittensorMetalNodeSubtensorPalletSubtensorPalletConsensusMode`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct ConsensusMode {
    /// The index of the variant.
    kind: u8,
}

const _: () = assert!(
    size_of::<ConsensusMode>() == 1,
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletConsensusMode` is 1 bytes"
);
const _: () = assert!(
    align_of::<ConsensusMode>() == 1,
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletConsensusMode` is aligned to 1"
);

impl Mirror for ConsensusMode {
    type Native<'call> = consensus_mode::ConsensusMode;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        match self.kind {
            0 => Ok(consensus_mode::ConsensusMode::Current),
            1 => Ok(consensus_mode::ConsensusMode::Previous),
            2 => Ok(consensus_mode::ConsensusMode::Auto),
            _ => Err(EncodeError::InvalidValue),
        }
    }
}
