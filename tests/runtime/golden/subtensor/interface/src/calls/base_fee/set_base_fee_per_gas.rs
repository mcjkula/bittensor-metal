//! The call `BaseFee::set_base_fee_per_gas`.

use scale::output::EncodeError;

use crate::registry::primitive_types::u256;

/// The index of the pallet `BaseFee` in the runtime.
pub const PALLET_INDEX: u8 = 25;

/// The index of the call `BaseFee::set_base_fee_per_gas` in its pallet.
pub const CALL_INDEX: u8 = 0;

/// The layout of the arguments of the call `BaseFee::set_base_fee_per_gas`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `fee`, of type `primitive_types::U256`.
    pub fee: u256::U256,
}

const _: () = assert!(
    size_of::<Arguments>() == 32,
    "`BittensorMetalNodeSubtensorBaseFeeSetBaseFeePerGasArguments` is 32 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorBaseFeeSetBaseFeePerGasArguments` is aligned to 8"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 34;

    /// Writes the encoded call to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into<'output>(
        &self,
        output: &'output mut [u8],
    ) -> Result<&'output mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        let (prefix_wire, after_prefix) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *prefix_wire = [PALLET_INDEX, CALL_INDEX];
        rest = after_prefix;
        rest = self.fee.encode_into(rest)?;
        Ok(rest)
    }
}
