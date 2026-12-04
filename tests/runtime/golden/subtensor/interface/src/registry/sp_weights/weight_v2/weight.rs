//! The type `sp_weights.weight_v2.Weight`.

use crate::fixed::DecodeError;
use crate::input::{self, Encode, EncodeError, Lend};
use crate::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;

/// The input of `sp_weights.weight_v2.Weight`.
#[derive(Debug, Clone, Copy)]
pub struct Weight {
    /// The field `ref_time`, of type `Compact<u64>`.
    pub ref_time: u64,
    /// The field `proof_size`, of type `Compact<u64>`.
    pub proof_size: u64,
}

impl Encode for Weight {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, input::compact_len(u128::from(self.ref_time)))?;
        size = input::add(size, input::compact_len(u128::from(self.proof_size)))?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = input::write_compact(u128::from(self.ref_time), rest)?;
        rest = input::write_compact(u128::from(self.proof_size), rest)?;
        Ok(rest)
    }
}

impl Weight {
    /// Reads the compact fields in order.
    pub(crate) fn read(encoded: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = encoded;
        let (ref_time, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        let (proof_size, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
        Ok((Self { ref_time: ref_time.value, proof_size: proof_size.value }, rest))
    }
}
