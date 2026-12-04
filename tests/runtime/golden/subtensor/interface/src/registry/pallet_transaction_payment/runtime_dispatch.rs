//! The type `RuntimeDispatch`.

use crate::fixed::DecodeError;
use crate::registry::frame_support::dispatch::dispatch_class::DispatchClass;
use crate::registry::sp_weights::weight_v2::weight::Weight;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The decoded `RuntimeDispatch`.
#[derive(Debug, Clone, Copy)]
pub struct RuntimeDispatch {
    /// The decoded `weight` field.
    pub weight: Weight,
    /// The decoded `class` field.
    pub class: DispatchClass,
    /// The decoded `partial_fee` field.
    pub partial_fee: TaoBalance,
}

impl RuntimeDispatch {
    /// Reads all fields from the start of the SCALE encoding.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (decoded_weight, rest) = Weight::read(rest)?;
        let (decoded_class, rest) = DispatchClass::read(rest)?;
        let (decoded_partial_fee, rest) = TaoBalance::decode(rest)?;
        Ok((
            Self { weight: decoded_weight, class: decoded_class, partial_fee: decoded_partial_fee },
            rest,
        ))
    }
}
