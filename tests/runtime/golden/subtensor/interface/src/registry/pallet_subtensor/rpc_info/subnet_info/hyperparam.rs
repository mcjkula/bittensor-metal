//! The type `pallet_subtensor.rpc_info.subnet_info.HyperparamValue`.

use scale::compact;

use crate::fixed::{self, DecodeError};
use crate::registry::substrate_fixed::fixed_i64::FixedI64;
use crate::registry::substrate_fixed::fixed_u128::FixedU128;
use crate::sequence::compact::frame_system_last_runtime_upgrade_spec_version::FrameSystemLastRuntimeUpgradeSpecVersion;
use crate::sequence::compact::pallet_contracts_wasm_code_deposit::PalletContractsWasmCodeDeposit;
use crate::sequence::compact::pallet_subtensor_rpc_info_neuron_info_neuron_uid::PalletSubtensorRpcInfoNeuronInfoNeuronUid;
use crate::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;

/// The SCALE variants of `pallet_subtensor.rpc_info.subnet_info.HyperparamValue`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hyperparam {
    /// The upstream `Bool` variant.
    Bool {
        /// The `value` field of this event.
        value: u8,
    },
    /// The upstream `U16` variant.
    U16 {
        /// The `value` field of this event.
        value: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    },
    /// The upstream `U32` variant.
    U32 {
        /// The `value` field of this event.
        value: FrameSystemLastRuntimeUpgradeSpecVersion,
    },
    /// The upstream `U64` variant.
    U64 {
        /// The `value` field of this event.
        value: SpWeightsWeightV2WeightRefTime,
    },
    /// The upstream `U128` variant.
    U128 {
        /// The `value` field of this event.
        value: [u8; 16],
    },
    /// The upstream `TaoBalance` variant.
    TaoBalance {
        /// The `value` field of this event.
        value: PalletContractsWasmCodeDeposit,
    },
    /// The upstream `I32F32` variant.
    I32F32 {
        /// The `value` field of this event.
        value: FixedI64,
    },
    /// The upstream `U64F64` variant.
    U64F64 {
        /// The `value` field of this event.
        value: FixedU128,
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(Hyperparam, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => {
            let (value, rest) = fixed::boolean(rest)?;
            Ok((Hyperparam::Bool { value }, rest))
        }
        1 => {
            let (value, rest) = PalletSubtensorRpcInfoNeuronInfoNeuronUid::decode(rest)?;
            Ok((Hyperparam::U16 { value }, rest))
        }
        2 => {
            let (value, rest) = FrameSystemLastRuntimeUpgradeSpecVersion::decode(rest)?;
            Ok((Hyperparam::U32 { value }, rest))
        }
        3 => {
            let (value, rest) = SpWeightsWeightV2WeightRefTime::decode(rest)?;
            Ok((Hyperparam::U64 { value }, rest))
        }
        4 => {
            let (value, rest) = compact::decode::<u128>(rest)
                .map_err(DecodeError::Compact)
                .map(|(value, rest)| (value.to_le_bytes(), rest))?;
            Ok((Hyperparam::U128 { value }, rest))
        }
        5 => {
            let (value, rest) = PalletContractsWasmCodeDeposit::decode(rest)?;
            Ok((Hyperparam::TaoBalance { value }, rest))
        }
        6 => {
            let (value, rest) = FixedI64::decode(rest)?;
            Ok((Hyperparam::I32F32 { value }, rest))
        }
        7 => {
            let (value, rest) = FixedU128::decode(rest)?;
            Ok((Hyperparam::U64F64 { value }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}
