//! The type `frame_system::CodeUpgradeAuthorization`.

use crate::fixed::{self, DecodeError};
use crate::registry::primitive_types::h256;

/// The layout of `frame_system::CodeUpgradeAuthorization`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct CodeUpgradeAuthorization {
    /// The field `code_hash`, of type `primitive_types::H256`.
    pub code_hash: h256::H256,
    /// The field `check_version`, of type `bool`. A `bool`, held as its byte, which is 0 or 1.
    pub check_version: u8,
}

const _: () = assert!(
    size_of::<CodeUpgradeAuthorization>() == 33,
    "`BittensorMetalNodeSubtensorFrameSystemCodeUpgradeAuthorization` is 33 bytes"
);
const _: () = assert!(
    align_of::<CodeUpgradeAuthorization>() == 1,
    "`BittensorMetalNodeSubtensorFrameSystemCodeUpgradeAuthorization` is aligned to 1"
);

impl CodeUpgradeAuthorization {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 33;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (code_hash, rest) = h256::H256::decode(rest)?;
        let (check_version, rest) = fixed::boolean(rest)?;
        Ok((Self { code_hash, check_version }, rest))
    }
}
