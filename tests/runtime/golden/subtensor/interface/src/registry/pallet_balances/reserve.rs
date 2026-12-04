//! The type `pallet_balances::types::ReserveData`.

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The layout of `pallet_balances::types::ReserveData`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Reserve {
    /// The field `id`, of type `[u8; 8]`.
    pub id: [u8; Self::ID_BYTES],
    /// The field `amount`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub amount: TaoBalance,
}

const _: () = assert!(
    size_of::<Reserve>() == 16,
    "`BittensorMetalNodeSubtensorPalletBalancesTypesReserve` is 16 bytes"
);
const _: () = assert!(
    align_of::<Reserve>() == 8,
    "`BittensorMetalNodeSubtensorPalletBalancesTypesReserve` is aligned to 8"
);

impl Reserve {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 16;

    /// The elements of the field `id`.
    pub const ID_BYTES: usize = 8;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (id, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 8])?;
        let (amount, rest) = TaoBalance::decode(rest)?;
        Ok((Self { id, amount }, rest))
    }
}
