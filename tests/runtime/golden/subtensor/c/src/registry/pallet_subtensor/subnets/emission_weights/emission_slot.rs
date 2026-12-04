//! The type `pallet_subtensor.subnets.emission_weights.EmissionSlot`.

use core::fmt;

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::pallet_subtensor::subnets::emission_weights::emission_slot;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::input::Mirror;

/// The C layout of the input of `pallet_subtensor.subnets.emission_weights.EmissionSlot`.
///
/// C type: `BittensorMetalNodeSubtensorPalletSubtensorSubnetsEmissionWeightsEmissionSlot`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct EmissionSlot {
    /// The index of the variant.
    kind: u8,
    /// The fields of the variant.
    value: EmissionSlotVariants,
}

const _: () = assert!(
    size_of::<EmissionSlot>() == 4,
    "`BittensorMetalNodeSubtensorPalletSubtensorSubnetsEmissionWeightsEmissionSlot` is 4 bytes"
);
const _: () = assert!(
    align_of::<EmissionSlot>() == 2,
    "`BittensorMetalNodeSubtensorPalletSubtensorSubnetsEmissionWeightsEmissionSlot` is aligned to 2"
);

/// The fields of each variant of [`EmissionSlot`] that carries data.
#[derive(Clone, Copy)]
#[repr(C)]
union EmissionSlotVariants {
    /// The fields of the variant `Gamma`.
    gamma: NetUid,
}

impl fmt::Debug for EmissionSlotVariants {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EmissionSlotVariants")
    }
}

const _: () = assert!(
    size_of::<EmissionSlotVariants>() == 2,
    "The union of `BittensorMetalNodeSubtensorPalletSubtensorSubnetsEmissionWeightsEmissionSlot` is 2 bytes"
);
const _: () = assert!(
    align_of::<EmissionSlotVariants>() == 2,
    "The union of `BittensorMetalNodeSubtensorPalletSubtensorSubnetsEmissionWeightsEmissionSlot` is aligned to 2"
);

impl Mirror for EmissionSlot {
    type Native<'call> = emission_slot::EmissionSlot;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        match self.kind {
            0 => Ok(emission_slot::EmissionSlot::Burn),
            1 => Ok(emission_slot::EmissionSlot::Recycle),
            2 => Ok(emission_slot::EmissionSlot::Owner),
            3 => Ok(emission_slot::EmissionSlot::Validator),
            4 => Ok(emission_slot::EmissionSlot::Miner),
            5 => {
                // SAFETY: the kind selects the variant `Gamma`, whose fields the union holds.
                let payload = unsafe { &self.value.gamma };
                let netuid = *payload;
                Ok(emission_slot::EmissionSlot::Gamma { netuid })
            }
            _ => Err(EncodeError::InvalidValue),
        }
    }
}
