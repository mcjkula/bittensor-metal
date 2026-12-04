//! The type `pallet_subtensor.rpc_info.subnet_info.HyperparamValue`.

use runtime_interface::registry::pallet_subtensor::rpc_info::subnet_info::hyperparam::Hyperparam;
use runtime_interface::registry::substrate_fixed::fixed_i64::FixedI64;
use runtime_interface::registry::substrate_fixed::fixed_u128::FixedU128;
use runtime_interface::sequence::compact::frame_system_last_runtime_upgrade_spec_version::FrameSystemLastRuntimeUpgradeSpecVersion;
use runtime_interface::sequence::compact::pallet_contracts_wasm_code_deposit::PalletContractsWasmCodeDeposit;
use runtime_interface::sequence::compact::pallet_subtensor_rpc_info_neuron_info_neuron_uid::PalletSubtensorRpcInfoNeuronInfoNeuronUid;
use runtime_interface::sequence::compact::sp_weights_weight_v2_weight_ref_time::SpWeightsWeightV2WeightRefTime;

/// The fixed C fields of the `Bool` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Bool {
    /// The `value` field of this event.
    pub value: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 15],
}

const _: () =
    assert!(size_of::<Bool>() == 16 && align_of::<Bool>() == 1, "the initialized payload");

/// The fixed C fields of the `U16` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct U16 {
    /// The `value` field of this event.
    pub value: PalletSubtensorRpcInfoNeuronInfoNeuronUid,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 14],
}

const _: () = assert!(size_of::<U16>() == 16 && align_of::<U16>() == 2, "the initialized payload");

/// The fixed C fields of the `U32` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct U32 {
    /// The `value` field of this event.
    pub value: FrameSystemLastRuntimeUpgradeSpecVersion,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 12],
}

const _: () = assert!(size_of::<U32>() == 16 && align_of::<U32>() == 4, "the initialized payload");

/// The fixed C fields of the `U64` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct U64 {
    /// The `value` field of this event.
    pub value: SpWeightsWeightV2WeightRefTime,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 8],
}

const _: () = assert!(size_of::<U64>() == 16 && align_of::<U64>() == 8, "the initialized payload");

/// The fixed C fields of the `U128` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct U128 {
    /// The `value` field of this event.
    pub value: [u8; 16],
}

const _: () =
    assert!(size_of::<U128>() == 16 && align_of::<U128>() == 1, "the initialized payload");

/// The fixed C fields of the `TaoBalance` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct TaoBalance {
    /// The `value` field of this event.
    pub value: PalletContractsWasmCodeDeposit,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 8],
}

const _: () = assert!(
    size_of::<TaoBalance>() == 16 && align_of::<TaoBalance>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `I32F32` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct I32F32 {
    /// The `value` field of this event.
    pub value: FixedI64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 8],
}

const _: () =
    assert!(size_of::<I32F32>() == 16 && align_of::<I32F32>() == 8, "the initialized payload");

/// The fixed C fields of the `U64F64` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct U64F64 {
    /// The `value` field of this event.
    pub value: FixedU128,
}

const _: () =
    assert!(size_of::<U64F64>() == 16 && align_of::<U64F64>() == 1, "the initialized payload");

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Bool` payload.
    pub bool: Bool,
    /// The `U16` payload.
    pub u16: U16,
    /// The `U32` payload.
    pub u32: U32,
    /// The `U64` payload.
    pub u64: U64,
    /// The `U128` payload.
    pub u128: U128,
    /// The `TaoBalance` payload.
    pub tao_balance: TaoBalance,
    /// The `I32F32` payload.
    pub i32_f32: I32F32,
    /// The `U64F64` payload.
    pub u64_f64: U64F64,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 16],
}

const _: () = assert!(
    size_of::<Payload>() == 16 && align_of::<Payload>() == 8,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct HyperparamRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; 7],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<HyperparamRecord>() == 24
        && align_of::<HyperparamRecord>() == 8
        && core::mem::offset_of!(HyperparamRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<Hyperparam> for HyperparamRecord {
    fn from(event: Hyperparam) -> Self {
        let (kind, value) = match event {
            Hyperparam::Bool { value } => (0, Payload { bool: Bool { value, padding: [0; 15] } }),
            Hyperparam::U16 { value } => (1, Payload { u16: U16 { value, padding: [0; 14] } }),
            Hyperparam::U32 { value } => (2, Payload { u32: U32 { value, padding: [0; 12] } }),
            Hyperparam::U64 { value } => (3, Payload { u64: U64 { value, padding: [0; 8] } }),
            Hyperparam::U128 { value } => (4, Payload { u128: U128 { value } }),
            Hyperparam::TaoBalance { value } => {
                (5, Payload { tao_balance: TaoBalance { value, padding: [0; 8] } })
            }
            Hyperparam::I32F32 { value } => {
                (6, Payload { i32_f32: I32F32 { value, padding: [0; 8] } })
            }
            Hyperparam::U64F64 { value } => (7, Payload { u64_f64: U64F64 { value } }),
        };
        Self { kind, padding: [0; 7], value }
    }
}
