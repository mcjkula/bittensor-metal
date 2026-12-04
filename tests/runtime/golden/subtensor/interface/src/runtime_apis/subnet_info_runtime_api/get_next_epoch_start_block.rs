//! The runtime API method `SubnetInfoRuntimeApi::get_next_epoch_start_block`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The layout of the inputs of `SubnetInfoRuntimeApi::get_next_epoch_start_block`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Input {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
}

const _: () = assert!(
    size_of::<Input>() == 2,
    "`BittensorMetalNodeSubtensorSubnetInfoRuntimeApiGetNextEpochStartBlockInput` is 2 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 2,
    "`BittensorMetalNodeSubtensorSubnetInfoRuntimeApiGetNextEpochStartBlockInput` is aligned to 2"
);

impl Input {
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
        rest = self.netuid.encode_into(rest)?;
        Ok(rest)
    }
}

/// Decodes the entire encoded value of `SubnetInfoRuntimeApi::get_next_epoch_start_block`.
pub fn decode(input: &[u8]) -> Result<Option<u64>, DecodeError> {
    fixed::complete(input, |input| {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        match tag {
            0 => Ok((None, rest)),
            1 => {
                let (value, rest) = fixed::scalar::<u64>(rest)?;
                Ok((Some(value), rest))
            }
            _ => Err(DecodeError::InvalidTag),
        }
    })
}
