//! The type `pallet_subtensor_proxy::Announcement`.

use crate::fixed::{self, DecodeError};
use crate::registry::primitive_types::h256;
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// The layout of `pallet_subtensor_proxy::Announcement`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Announcement {
    /// The field `real`, of type `sp_core::crypto::AccountId32`.
    pub real: AccountId32,
    /// The field `call_hash`, of type `primitive_types::H256`.
    pub call_hash: h256::H256,
    /// The field `height`, of type `u32`.
    pub height: u32,
}

const _: () = assert!(
    size_of::<Announcement>() == 68,
    "`BittensorMetalNodeSubtensorPalletSubtensorProxyAnnouncement` is 68 bytes"
);
const _: () = assert!(
    align_of::<Announcement>() == 4,
    "`BittensorMetalNodeSubtensorPalletSubtensorProxyAnnouncement` is aligned to 4"
);

impl Announcement {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 68;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (real, rest) = AccountId32::decode(rest)?;
        let (call_hash, rest) = h256::H256::decode(rest)?;
        let (height, rest) = fixed::scalar::<u32>(rest)?;
        Ok((Self { real, call_hash, height }, rest))
    }
}
