//! The type `pallet_admin_utils.pallet.PrecompileEnum`.

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::pallet_admin_utils::pallet::precompile_enum;

use crate::input::Mirror;

/// The C layout of the input of `pallet_admin_utils.pallet.PrecompileEnum`
/// (`BittensorMetalNodeSubtensorPalletAdminUtilsPalletPrecompileEnum`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct PrecompileEnum {
    /// The index of the variant.
    kind: u8,
}

const _: () = assert!(
    size_of::<PrecompileEnum>() == 1,
    "`BittensorMetalNodeSubtensorPalletAdminUtilsPalletPrecompileEnum` is 1 bytes"
);
const _: () = assert!(
    align_of::<PrecompileEnum>() == 1,
    "`BittensorMetalNodeSubtensorPalletAdminUtilsPalletPrecompileEnum` is aligned to 1"
);

impl Mirror for PrecompileEnum {
    type Native<'call> = precompile_enum::PrecompileEnum;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        match self.kind {
            0 => Ok(precompile_enum::PrecompileEnum::BalanceTransfer),
            1 => Ok(precompile_enum::PrecompileEnum::Staking),
            2 => Ok(precompile_enum::PrecompileEnum::Subnet),
            3 => Ok(precompile_enum::PrecompileEnum::Metagraph),
            4 => Ok(precompile_enum::PrecompileEnum::Neuron),
            5 => Ok(precompile_enum::PrecompileEnum::UidLookup),
            6 => Ok(precompile_enum::PrecompileEnum::Alpha),
            7 => Ok(precompile_enum::PrecompileEnum::Crowdloan),
            8 => Ok(precompile_enum::PrecompileEnum::Proxy),
            9 => Ok(precompile_enum::PrecompileEnum::Leasing),
            10 => Ok(precompile_enum::PrecompileEnum::AddressMapping),
            11 => Ok(precompile_enum::PrecompileEnum::VotingPower),
            12 => Ok(precompile_enum::PrecompileEnum::AccountBalance),
            13 => Ok(precompile_enum::PrecompileEnum::Scheduler),
            14 => Ok(precompile_enum::PrecompileEnum::Drand),
            15 => Ok(precompile_enum::PrecompileEnum::Timestamp),
            16 => Ok(precompile_enum::PrecompileEnum::RuntimeConfiguration),
            17 => Ok(precompile_enum::PrecompileEnum::PrecompileRegistry),
            18 => Ok(precompile_enum::PrecompileEnum::Gamma),
            _ => Err(EncodeError::InvalidValue),
        }
    }
}
