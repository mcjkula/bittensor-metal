//! The type `ethereum::transaction::eip7702::AuthorizationListItem`.

use crate::fixed::{self, DecodeError};
use crate::registry::ethereum::transaction::eip2930::malleable_transaction_signature::MalleableTransactionSignature;
use crate::registry::primitive_types::{h160, u256};

/// The layout of `ethereum::transaction::eip7702::AuthorizationListItem`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct AuthorizationListItem {
    /// The field `chain_id`, of type `u64`.
    pub chain_id: u64,
    /// The field `address`, of type `primitive_types::H160`.
    pub address: h160::H160,
    /// The field `nonce`, of type `primitive_types::U256`.
    pub nonce: u256::U256,
    /// The field `signature`, of type
    /// `ethereum::transaction::eip2930::MalleableTransactionSignature`.
    pub signature: MalleableTransactionSignature,
}

const _: () = assert!(
    size_of::<AuthorizationListItem>() == 136,
    "`BittensorMetalNodeSubtensorEthereumTransactionEip7702AuthorizationListItem` is 136 bytes"
);
const _: () = assert!(
    align_of::<AuthorizationListItem>() == 8,
    "`BittensorMetalNodeSubtensorEthereumTransactionEip7702AuthorizationListItem` is aligned to 8"
);

impl AuthorizationListItem {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 125;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (chain_id, rest) = fixed::scalar::<u64>(rest)?;
        let (address, rest) = h160::H160::decode(rest)?;
        let (nonce, rest) = u256::U256::decode(rest)?;
        let (signature, rest) = MalleableTransactionSignature::decode(rest)?;
        Ok((Self { chain_id, address, nonce, signature }, rest))
    }
}
