//! The type `pallet_subtensor_swap::pallet::balancer::Balancer`.

use crate::fixed::DecodeError;
use crate::registry::sp_arithmetic::per_things::perquintill::Perquintill;

/// The layout of `pallet_subtensor_swap::pallet::balancer::Balancer`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Balancer {
    /// The field `quote`, of type `sp_arithmetic::per_things::Perquintill`.
    pub quote: Perquintill,
}

const _: () = assert!(
    size_of::<Balancer>() == 8,
    "`BittensorMetalNodeSubtensorPalletSubtensorSwapPalletBalancerBalancer` is 8 bytes"
);
const _: () = assert!(
    align_of::<Balancer>() == 8,
    "`BittensorMetalNodeSubtensorPalletSubtensorSwapPalletBalancerBalancer` is aligned to 8"
);

impl Balancer {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 8;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (quote, rest) = Perquintill::decode(rest)?;
        Ok((Self { quote }, rest))
    }
}
