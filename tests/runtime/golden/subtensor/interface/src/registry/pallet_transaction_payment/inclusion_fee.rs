//! The type `pallet_transaction_payment::types::InclusionFee`.

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The layout of `pallet_transaction_payment::types::InclusionFee`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct InclusionFee {
    /// The field `base_fee`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub base_fee: TaoBalance,
    /// The field `len_fee`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub len_fee: TaoBalance,
    /// The field `adjusted_weight_fee`, of type
    /// `subtensor_runtime_common::currency::TaoBalance`.
    pub adjusted_weight_fee: TaoBalance,
}

const _: () = assert!(
    size_of::<InclusionFee>() == 24,
    "`BittensorMetalNodeSubtensorPalletTransactionPaymentTypesInclusionFee` is 24 bytes"
);
const _: () = assert!(
    align_of::<InclusionFee>() == 8,
    "`BittensorMetalNodeSubtensorPalletTransactionPaymentTypesInclusionFee` is aligned to 8"
);

impl InclusionFee {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 24;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (base_fee, rest) = TaoBalance::decode(rest)?;
        let (len_fee, rest) = TaoBalance::decode(rest)?;
        let (adjusted_weight_fee, rest) = TaoBalance::decode(rest)?;
        Ok((Self { base_fee, len_fee, adjusted_weight_fee }, rest))
    }
}

/// Decodes the SCALE option at the start of the input.
pub(crate) fn read_optional(input: &[u8]) -> Result<(Option<InclusionFee>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => Ok((None, rest)),
        1 => {
            let (value, rest) = InclusionFee::decode(rest)?;
            Ok((Some(value), rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
