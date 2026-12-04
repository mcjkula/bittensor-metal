//! The type `pallet_subtensor::pallet::AxonInfo`.

use crate::fixed::{self, DecodeError};

/// The layout of `pallet_subtensor::pallet::AxonInfo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Axon {
    /// The field `block`, of type `u64`.
    pub block: u64,
    /// The field `version`, of type `u32`.
    pub version: u32,
    /// The field `ip`, of type `u128`.
    pub ip: [u8; Self::IP_BYTES],
    /// The field `port`, of type `u16`.
    pub port: u16,
    /// The field `ip_type`, of type `u8`.
    pub ip_type: u8,
    /// The field `protocol`, of type `u8`.
    pub protocol: u8,
    /// The field `placeholder1`, of type `u8`.
    pub placeholder1: u8,
    /// The field `placeholder2`, of type `u8`.
    pub placeholder2: u8,
}

const _: () = assert!(
    size_of::<Axon>() == 40,
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletAxon` is 40 bytes"
);
const _: () = assert!(
    align_of::<Axon>() == 8,
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletAxon` is aligned to 8"
);

impl Axon {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 34;

    /// The elements of the field `ip`.
    pub const IP_BYTES: usize = 16;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (block, rest) = fixed::scalar::<u64>(rest)?;
        let (version, rest) = fixed::scalar::<u32>(rest)?;
        let (ip, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 16])?;
        let (port, rest) = fixed::scalar::<u16>(rest)?;
        let (ip_type, rest) = fixed::scalar::<u8>(rest)?;
        let (protocol, rest) = fixed::scalar::<u8>(rest)?;
        let (placeholder1, rest) = fixed::scalar::<u8>(rest)?;
        let (placeholder2, rest) = fixed::scalar::<u8>(rest)?;
        Ok((Self { block, version, ip, port, ip_type, protocol, placeholder1, placeholder2 }, rest))
    }
}
