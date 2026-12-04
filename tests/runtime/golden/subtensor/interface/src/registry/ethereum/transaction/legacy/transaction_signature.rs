//! The type `ethereum::transaction::legacy::TransactionSignature`.

use crate::fixed::DecodeError;
use crate::registry::ethereum::transaction::legacy::transaction_recovery_id::TransactionRecoveryId;
use crate::registry::primitive_types::h256;

/// The layout of `ethereum::transaction::legacy::TransactionSignature`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct TransactionSignature {
    /// The field `v`, of type `ethereum::transaction::legacy::TransactionRecoveryId`.
    #[expect(clippy::min_ident_chars, reason = "the scale-info field name")]
    pub v: TransactionRecoveryId,
    /// The field `r`, of type `primitive_types::H256`.
    #[expect(clippy::min_ident_chars, reason = "the scale-info field name")]
    pub r: h256::H256,
    /// The field `s`, of type `primitive_types::H256`.
    #[expect(clippy::min_ident_chars, reason = "the scale-info field name")]
    pub s: h256::H256,
}

const _: () = assert!(
    size_of::<TransactionSignature>() == 72,
    "`BittensorMetalNodeSubtensorEthereumTransactionLegacyTransactionSignature` is 72 bytes"
);
const _: () = assert!(
    align_of::<TransactionSignature>() == 8,
    "`BittensorMetalNodeSubtensorEthereumTransactionLegacyTransactionSignature` is aligned to 8"
);

impl TransactionSignature {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 72;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (decoded_v, rest) = TransactionRecoveryId::decode(rest)?;
        let (decoded_r, rest) = h256::H256::decode(rest)?;
        let (decoded_s, rest) = h256::H256::decode(rest)?;
        Ok((Self { v: decoded_v, r: decoded_r, s: decoded_s }, rest))
    }
}
