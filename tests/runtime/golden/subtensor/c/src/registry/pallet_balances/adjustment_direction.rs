//! The type `pallet_balances.types.AdjustmentDirection`.

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::pallet_balances::adjustment_direction;

use crate::input::Mirror;

/// The C layout of the input of `pallet_balances.types.AdjustmentDirection`
/// (`BittensorMetalNodeSubtensorPalletBalancesTypesAdjustmentDirection`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct AdjustmentDirection {
    /// The index of the variant.
    kind: u8,
}

const _: () = assert!(
    size_of::<AdjustmentDirection>() == 1,
    "`BittensorMetalNodeSubtensorPalletBalancesTypesAdjustmentDirection` is 1 bytes"
);
const _: () = assert!(
    align_of::<AdjustmentDirection>() == 1,
    "`BittensorMetalNodeSubtensorPalletBalancesTypesAdjustmentDirection` is aligned to 1"
);

impl Mirror for AdjustmentDirection {
    type Native<'call> = adjustment_direction::AdjustmentDirection;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        match self.kind {
            0 => Ok(adjustment_direction::AdjustmentDirection::Increase),
            1 => Ok(adjustment_direction::AdjustmentDirection::Decrease),
            _ => Err(EncodeError::InvalidValue),
        }
    }
}
