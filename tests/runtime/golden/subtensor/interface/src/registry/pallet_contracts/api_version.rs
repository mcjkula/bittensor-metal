//! The type `pallet_contracts::ApiVersion`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

/// The layout of `pallet_contracts::ApiVersion`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct ApiVersion {
    /// The field `value`, of type `u16`.
    pub value: u16,
}

const _: () = assert!(
    size_of::<ApiVersion>() == 2,
    "`BittensorMetalNodeSubtensorPalletContractsApiVersion` is 2 bytes"
);
const _: () = assert!(
    align_of::<ApiVersion>() == 2,
    "`BittensorMetalNodeSubtensorPalletContractsApiVersion` is aligned to 2"
);

impl ApiVersion {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 2;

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
        *value_wire = self.value.to_wire();
        rest = after_value;
        Ok(rest)
    }
}
