//! The type `pallet_balances::types::AccountData`.

use crate::fixed::DecodeError;
use crate::registry::pallet_balances::extra_flags::ExtraFlags;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The layout of `pallet_balances::types::AccountData`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Account {
    /// The field `free`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub free: TaoBalance,
    /// The field `reserved`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub reserved: TaoBalance,
    /// The field `frozen`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub frozen: TaoBalance,
    /// The field `flags`, of type `pallet_balances::types::ExtraFlags`.
    pub flags: ExtraFlags,
}

const _: () = assert!(
    size_of::<Account>() == 40,
    "`BittensorMetalNodeSubtensorPalletBalancesTypesAccount` is 40 bytes"
);
const _: () = assert!(
    align_of::<Account>() == 8,
    "`BittensorMetalNodeSubtensorPalletBalancesTypesAccount` is aligned to 8"
);

impl Account {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 40;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (free, rest) = TaoBalance::decode(rest)?;
        let (reserved, rest) = TaoBalance::decode(rest)?;
        let (frozen, rest) = TaoBalance::decode(rest)?;
        let (flags, rest) = ExtraFlags::decode(rest)?;
        Ok((Self { free, reserved, frozen, flags }, rest))
    }
}
