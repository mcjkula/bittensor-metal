//! The type `subtensor_runtime_common::currency::GammaBalance`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::fixed::{self, DecodeError};

/// Decodes the SCALE option at the start of the input.
pub(crate) fn read_optional(input: &[u8]) -> Result<(Option<GammaBalance>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => Ok((None, rest)),
        1 => {
            let (value, rest) = GammaBalance::decode(rest)?;
            Ok((Some(value), rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}

/// The layout of `subtensor_runtime_common::currency::GammaBalance`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct GammaBalance {
    /// The field `value`, of type `u64`.
    pub value: u64,
}

const _: () = assert!(
    size_of::<GammaBalance>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorRuntimeCommonCurrencyGammaBalance` is 8 bytes"
);
const _: () = assert!(
    align_of::<GammaBalance>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorRuntimeCommonCurrencyGammaBalance` is aligned to 8"
);

impl GammaBalance {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 8;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = fixed::scalar::<u64>(rest)?;
        Ok((Self { value }, rest))
    }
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
