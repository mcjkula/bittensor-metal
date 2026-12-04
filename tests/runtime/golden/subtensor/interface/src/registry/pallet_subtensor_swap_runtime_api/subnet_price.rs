//! The type `pallet_subtensor_swap_runtime_api::SubnetPrice`.

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The layout of `pallet_subtensor_swap_runtime_api::SubnetPrice`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubnetPrice {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `price`, of type `u64`.
    pub price: u64,
}

const _: () = assert!(
    size_of::<SubnetPrice>() == 16,
    "`BittensorMetalNodeSubtensorPalletSubtensorSwapRuntimeApiSubnetPrice` is 16 bytes"
);
const _: () = assert!(
    align_of::<SubnetPrice>() == 8,
    "`BittensorMetalNodeSubtensorPalletSubtensorSwapRuntimeApiSubnetPrice` is aligned to 8"
);

impl SubnetPrice {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 10;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (netuid, rest) = NetUid::decode(rest)?;
        let (price, rest) = fixed::scalar::<u64>(rest)?;
        Ok((Self { netuid, price }, rest))
    }
}
