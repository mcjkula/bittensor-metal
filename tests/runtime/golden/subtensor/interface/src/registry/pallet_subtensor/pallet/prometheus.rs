//! The type `pallet_subtensor::pallet::PrometheusInfo`.

use crate::fixed::{self, DecodeError};

/// The layout of `pallet_subtensor::pallet::PrometheusInfo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Prometheus {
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
}

const _: () = assert!(
    size_of::<Prometheus>() == 32,
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletPrometheus` is 32 bytes"
);
const _: () = assert!(
    align_of::<Prometheus>() == 8,
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletPrometheus` is aligned to 8"
);

impl Prometheus {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 31;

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
        Ok((Self { block, version, ip, port, ip_type }, rest))
    }
}
