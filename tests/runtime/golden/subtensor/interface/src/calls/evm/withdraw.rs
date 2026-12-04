//! The call `EVM::withdraw`.

use scale::output::EncodeError;

use crate::registry::primitive_types::h160;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The index of the pallet `EVM` in the runtime.
pub const PALLET_INDEX: u8 = 22;

/// The index of the call `EVM::withdraw` in its pallet.
pub const CALL_INDEX: u8 = 0;

/// The layout of the arguments of the call `EVM::withdraw`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `address`, of type `primitive_types::H160`.
    pub address: h160::H160,
    /// The field `value`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub value: TaoBalance,
}

const _: () = assert!(
    size_of::<Arguments>() == 32,
    "`BittensorMetalNodeSubtensorEvmWithdrawArguments` is 32 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorEvmWithdrawArguments` is aligned to 8"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 30;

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
        rest = self.address.encode_into(rest)?;
        rest = self.value.encode_into(rest)?;
        Ok(rest)
    }
}
