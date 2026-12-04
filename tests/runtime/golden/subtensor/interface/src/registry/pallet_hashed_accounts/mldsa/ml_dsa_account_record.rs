//! The type `pallet_hashed_accounts::mldsa::MlDsaAccountRecord`.

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_hashed::mldsa::descriptor::Descriptor;

/// The layout of `pallet_hashed_accounts::mldsa::MlDsaAccountRecord`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct MlDsaAccountRecord {
    /// The field `descriptor`, of type `subtensor_hashed::mldsa::Descriptor`.
    pub descriptor: Descriptor,
    /// The field `generation`, of type `u64`.
    pub generation: u64,
    /// The field `commitment`, of type `[u8; 64]`.
    pub commitment: [u8; Self::COMMITMENT_BYTES],
}

const _: () = assert!(
    size_of::<MlDsaAccountRecord>() == 144,
    "`BittensorMetalNodeSubtensorPalletHashedAccountsMldsaMlDsaAccountRecord` is 144 bytes"
);
const _: () = assert!(
    align_of::<MlDsaAccountRecord>() == 8,
    "`BittensorMetalNodeSubtensorPalletHashedAccountsMldsaMlDsaAccountRecord` is aligned to 8"
);

impl MlDsaAccountRecord {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 138;

    /// The elements of the field `commitment`.
    pub const COMMITMENT_BYTES: usize = 64;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (descriptor, rest) = Descriptor::decode(rest)?;
        let (generation, rest) = fixed::scalar::<u64>(rest)?;
        let (commitment, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 64])?;
        Ok((Self { descriptor, generation, commitment }, rest))
    }
}
