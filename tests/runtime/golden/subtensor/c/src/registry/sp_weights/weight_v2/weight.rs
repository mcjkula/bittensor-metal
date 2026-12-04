//! The type `sp_weights.weight_v2.Weight`.

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_weights::weight_v2::weight;

use crate::input::Mirror;

/// The C layout of the input of `sp_weights.weight_v2.Weight`
/// (`BittensorMetalNodeSubtensorSpWeightsWeightV2Weight`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Weight {
    /// The field `ref_time`, of type `Compact<u64>`.
    ref_time: u64,
    /// The field `proof_size`, of type `Compact<u64>`.
    proof_size: u64,
}

const _: () = assert!(
    size_of::<Weight>() == 16,
    "`BittensorMetalNodeSubtensorSpWeightsWeightV2Weight` is 16 bytes"
);
const _: () = assert!(
    align_of::<Weight>() == 8,
    "`BittensorMetalNodeSubtensorSpWeightsWeightV2Weight` is aligned to 8"
);

impl Mirror for Weight {
    type Native<'call> = weight::Weight;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let ref_time = self.ref_time;
        let proof_size = self.proof_size;
        Ok(weight::Weight { ref_time, proof_size })
    }
}
