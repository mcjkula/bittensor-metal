//! The constant `HashedAccounts::MldsaAccountProfiles`.

use scale::output::EncodeError;

/// The layout of the result of `HashedAccounts.MldsaAccountProfiles`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct HashedAccountsMldsaAccountProfiles {
    /// The field `value`, of type `[u8; 2]`.
    pub value: [u8; Self::VALUE_BYTES],
}

const _: () = assert!(
    size_of::<HashedAccountsMldsaAccountProfiles>() == 2,
    "`BittensorMetalNodeSubtensorHashedAccountsMldsaAccountProfiles` is 2 bytes"
);
const _: () = assert!(
    align_of::<HashedAccountsMldsaAccountProfiles>() == 1,
    "`BittensorMetalNodeSubtensorHashedAccountsMldsaAccountProfiles` is aligned to 1"
);

impl HashedAccountsMldsaAccountProfiles {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 2;

    /// The elements of the field `value`.
    pub const VALUE_BYTES: usize = 2;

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

/// The value of the constant `HashedAccounts::MldsaAccountProfiles`, decoded from the metadata.
pub const VALUE: HashedAccountsMldsaAccountProfiles =
    HashedAccountsMldsaAccountProfiles { value: [0x04, 0x05] };
