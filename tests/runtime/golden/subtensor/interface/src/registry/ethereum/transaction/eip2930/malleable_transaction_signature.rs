//! The type `ethereum::transaction::eip2930::MalleableTransactionSignature`.

use crate::fixed::{self, DecodeError};
use crate::registry::primitive_types::h256;

/// The layout of `ethereum::transaction::eip2930::MalleableTransactionSignature`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct MalleableTransactionSignature {
    /// The field `odd_y_parity`, of type `bool`. A `bool`, held as its byte, which is 0 or 1.
    pub odd_y_parity: u8,
    /// The field `r`, of type `primitive_types::H256`.
    #[expect(clippy::min_ident_chars, reason = "the scale-info field name")]
    pub r: h256::H256,
    /// The field `s`, of type `primitive_types::H256`.
    #[expect(clippy::min_ident_chars, reason = "the scale-info field name")]
    pub s: h256::H256,
}

const _: () = assert!(
    size_of::<MalleableTransactionSignature>() == 65,
    "`BittensorMetalNodeSubtensorEthereumTransactionEip2930MalleableTransactionSignature` is 65 bytes"
);
const _: () = assert!(
    align_of::<MalleableTransactionSignature>() == 1,
    "`BittensorMetalNodeSubtensorEthereumTransactionEip2930MalleableTransactionSignature` is aligned to 1"
);

impl MalleableTransactionSignature {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 65;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (odd_y_parity, rest) = fixed::boolean(rest)?;
        let (decoded_r, rest) = h256::H256::decode(rest)?;
        let (decoded_s, rest) = h256::H256::decode(rest)?;
        Ok((Self { odd_y_parity, r: decoded_r, s: decoded_s }, rest))
    }
}
