//! The type `pallet_contracts::primitives::CodeUploadReturnValue`.

use crate::fixed::DecodeError;
use crate::registry::primitive_types::h256;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The layout of `pallet_contracts::primitives::CodeUploadReturnValue`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct CodeUploadReturn {
    /// The field `code_hash`, of type `primitive_types::H256`.
    pub code_hash: h256::H256,
    /// The field `deposit`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub deposit: TaoBalance,
}

const _: () = assert!(
    size_of::<CodeUploadReturn>() == 40,
    "`BittensorMetalNodeSubtensorPalletContractsPrimitivesCodeUploadReturn` is 40 bytes"
);
const _: () = assert!(
    align_of::<CodeUploadReturn>() == 8,
    "`BittensorMetalNodeSubtensorPalletContractsPrimitivesCodeUploadReturn` is aligned to 8"
);

impl CodeUploadReturn {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 40;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (code_hash, rest) = h256::H256::decode(rest)?;
        let (deposit, rest) = TaoBalance::decode(rest)?;
        Ok((Self { code_hash, deposit }, rest))
    }
}
