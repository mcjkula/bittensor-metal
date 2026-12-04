//! The type `pallet_subtensor.pallet.RecycleOrBurnEnum`.

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::pallet_subtensor::pallet::recycle_or_burn_enum;

use crate::input::Mirror;

/// The C layout of the input of `pallet_subtensor.pallet.RecycleOrBurnEnum`
/// (`BittensorMetalNodeSubtensorPalletSubtensorPalletRecycleOrBurnEnum`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct RecycleOrBurnEnum {
    /// The index of the variant.
    kind: u8,
}

const _: () = assert!(
    size_of::<RecycleOrBurnEnum>() == 1,
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletRecycleOrBurnEnum` is 1 bytes"
);
const _: () = assert!(
    align_of::<RecycleOrBurnEnum>() == 1,
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletRecycleOrBurnEnum` is aligned to 1"
);

impl Mirror for RecycleOrBurnEnum {
    type Native<'call> = recycle_or_burn_enum::RecycleOrBurnEnum;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        match self.kind {
            0 => Ok(recycle_or_burn_enum::RecycleOrBurnEnum::Burn),
            1 => Ok(recycle_or_burn_enum::RecycleOrBurnEnum::Recycle),
            _ => Err(EncodeError::InvalidValue),
        }
    }
}
