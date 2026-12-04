//! The runtime API method `EthereumRuntimeRPCApi::storage_at`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::primitive_types::{h160, h256, u256};

/// The layout of the inputs of `EthereumRuntimeRPCApi::storage_at`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Input {
    /// The field `address`, of type `primitive_types::H160`.
    pub address: h160::H160,
    /// The field `index`, of type `primitive_types::U256`.
    pub index: u256::U256,
}

const _: () = assert!(
    size_of::<Input>() == 56,
    "`BittensorMetalNodeSubtensorEthereumRuntimeRpcApiStorageAtInput` is 56 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 8,
    "`BittensorMetalNodeSubtensorEthereumRuntimeRpcApiStorageAtInput` is aligned to 8"
);

impl Input {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 52;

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
        rest = self.index.encode_into(rest)?;
        Ok(rest)
    }
}

/// Decodes the entire encoded value of `EthereumRuntimeRPCApi::storage_at`.
pub fn decode(input: &[u8]) -> Result<h256::H256, DecodeError> {
    fixed::complete(input, h256::H256::decode)
}
