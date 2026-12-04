//! The type `FeeDetails`.

use crate::fixed::DecodeError;
use crate::registry::pallet_transaction_payment::inclusion_fee::{self, InclusionFee};
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The decoded `FeeDetails`.
#[derive(Debug, Clone, Copy)]
pub struct FeeDetails {
    /// The decoded `inclusion_fee` field.
    pub inclusion_fee: Option<InclusionFee>,
    /// The decoded `tip` field.
    pub tip: TaoBalance,
}

impl FeeDetails {
    /// Reads all fields from the start of the SCALE encoding.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (decoded_inclusion_fee, rest) = inclusion_fee::read_optional(rest)?;
        let (decoded_tip, rest) = TaoBalance::decode(rest)?;
        Ok((Self { inclusion_fee: decoded_inclusion_fee, tip: decoded_tip }, rest))
    }
}
