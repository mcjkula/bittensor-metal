//! The decoded result of `System::BlockWeights`.

use crate::registry::frame_system::limits::block_weights::BlockWeights;
use crate::registry::frame_system::limits::weights_per_class::WeightsPerClass;
use crate::registry::sp_weights::weight_v2::weight::Weight;
use crate::results::frame_system_limits_block_weights_per_class::FrameSystemLimitsBlockWeightsPerClass;

/// The admitted metadata value of `System::BlockWeights`.
pub const VALUE: BlockWeights = BlockWeights {
    base_block: Weight { ref_time: 431_614_000, proof_size: 0 },
    max_block: Weight { ref_time: 4_000_000_000_000, proof_size: 18_446_744_073_709_551_615 },
    per_class: FrameSystemLimitsBlockWeightsPerClass {
        normal: WeightsPerClass {
            base_extrinsic: Weight { ref_time: 108_157_000, proof_size: 0 },
            max_extrinsic: Some(Weight {
                ref_time: 2_599_891_843_000,
                proof_size: 11_990_383_647_911_208_550,
            }),
            max_total: Some(Weight {
                ref_time: 3_000_000_000_000,
                proof_size: 13_835_058_055_282_163_711,
            }),
            reserved: Some(Weight { ref_time: 0, proof_size: 0 }),
        },
        operational: WeightsPerClass {
            base_extrinsic: Weight { ref_time: 108_157_000, proof_size: 0 },
            max_extrinsic: Some(Weight {
                ref_time: 3_599_891_843_000,
                proof_size: 16_602_069_666_338_596_454,
            }),
            max_total: Some(Weight {
                ref_time: 4_000_000_000_000,
                proof_size: 18_446_744_073_709_551_615,
            }),
            reserved: Some(Weight {
                ref_time: 1_000_000_000_000,
                proof_size: 4_611_686_018_427_387_904,
            }),
        },
        mandatory: WeightsPerClass {
            base_extrinsic: Weight { ref_time: 108_157_000, proof_size: 0 },
            max_extrinsic: None,
            max_total: None,
            reserved: None,
        },
    },
};
