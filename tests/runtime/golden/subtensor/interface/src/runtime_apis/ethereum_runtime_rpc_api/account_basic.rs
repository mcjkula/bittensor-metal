//! The runtime API method `EthereumRuntimeRPCApi::account_basic`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::evm::backend::basic::Basic;
use crate::registry::primitive_types::h160;

/// The layout of the inputs of `EthereumRuntimeRPCApi::account_basic`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Input {
    /// The field `address`, of type `primitive_types::H160`.
    pub address: h160::H160,
}

const _: () = assert!(
    size_of::<Input>() == 20,
    "`BittensorMetalNodeSubtensorEthereumRuntimeRpcApiAccountBasicInput` is 20 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 1,
    "`BittensorMetalNodeSubtensorEthereumRuntimeRpcApiAccountBasicInput` is aligned to 1"
);

impl Input {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 20;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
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
        rest = self.address.encode_into(rest)?;
        Ok(rest)
    }
}

/// Decodes the entire encoded value of `EthereumRuntimeRPCApi::account_basic`.
pub fn decode(input: &[u8]) -> Result<Basic, DecodeError> {
    fixed::complete(input, Basic::decode)
}
