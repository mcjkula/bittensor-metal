//! The type a fixed SCALE tuple.

use crate::fixed::DecodeError;
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use crate::registry::subtensor_runtime_common::currency::gamma_balance::GammaBalance;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// Consecutive fixed SCALE values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Tuple {
    /// The tuple field at index 0.
    pub field_0: AlphaBalance,
    /// The tuple field at index 1.
    pub field_1: TaoBalance,
    /// The tuple field at index 2.
    pub field_2: GammaBalance,
}

const _: () =
    assert!(size_of::<Tuple>() == 24 && align_of::<Tuple>() == 8, "consecutive C tuple fields");

impl Tuple {
    /// Reads the tuple at the start of the input.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (field_0, rest) = AlphaBalance::decode(rest)?;
        let (field_1, rest) = TaoBalance::decode(rest)?;
        let (field_2, rest) = GammaBalance::decode(rest)?;
        Ok((Self { field_0, field_1, field_2 }, rest))
    }
}
