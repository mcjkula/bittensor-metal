//! The constant `HashedAccounts::FalconAccountProfiles`.

use scale::output::EncodeError;

/// The layout of the result of `HashedAccounts.FalconAccountProfiles`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct HashedAccountsFalconAccountProfiles {
    /// The field `value`, of type `[u8; 4]`.
    pub value: [u8; Self::VALUE_BYTES],
}

const _: () = assert!(
    size_of::<HashedAccountsFalconAccountProfiles>() == 4,
    "`BittensorMetalNodeSubtensorHashedAccountsFalconAccountProfiles` is 4 bytes"
);
const _: () = assert!(
    align_of::<HashedAccountsFalconAccountProfiles>() == 1,
    "`BittensorMetalNodeSubtensorHashedAccountsFalconAccountProfiles` is aligned to 1"
);

impl HashedAccountsFalconAccountProfiles {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 4;

    /// The elements of the field `value`.
    pub const VALUE_BYTES: usize = 4;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into(self, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        let (value_wire, after_value) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *value_wire = self.value;
        rest = after_value;
        Ok(rest)
    }
}

/// The value of the constant `HashedAccounts::FalconAccountProfiles`, decoded from the
/// metadata.
pub const VALUE: HashedAccountsFalconAccountProfiles =
    HashedAccountsFalconAccountProfiles { value: [0x06, 0x07, 0x08, 0x09] };
