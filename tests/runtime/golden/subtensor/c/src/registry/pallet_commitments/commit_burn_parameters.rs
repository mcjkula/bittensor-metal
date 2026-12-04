//! The type `pallet_commitments::CommitBurnParameters`.

use runtime_interface::registry::pallet_commitments::commit_burn_parameters::CommitBurnParameters;
use runtime_interface::registry::substrate_fixed::fixed_u128::FixedU128;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The fixed C representation of `pallet_commitments::CommitBurnParameters` with initialized
/// padding.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct CommitBurnParametersRecord {
    /// The C field `enabled` of this record.
    pub enabled: u8,
    /// The initialized bytes of this C layout gap.
    pub padding_before_burn: [u8; 7],
    /// The C field `burn` of this record.
    pub burn: TaoBalance,
    /// The C field `min_burn` of this record.
    pub min_burn: TaoBalance,
    /// The C field `max_burn` of this record.
    pub max_burn: TaoBalance,
    /// The C field `half_life` of this record.
    pub half_life: u16,
    /// The C field `increase_mult` of this record.
    pub increase_mult: FixedU128,
    /// The initialized bytes of this C layout gap.
    pub padding_before_last_update_block: [u8; 6],
    /// The C field `last_update_block` of this record.
    pub last_update_block: u64,
}

const _: () = assert!(
    size_of::<CommitBurnParametersRecord>() == 64 && align_of::<CommitBurnParametersRecord>() == 8,
    "every output byte is initialized"
);

impl From<CommitBurnParameters> for CommitBurnParametersRecord {
    fn from(value: CommitBurnParameters) -> Self {
        Self {
            enabled: value.enabled,
            padding_before_burn: [0; 7],
            burn: value.burn,
            min_burn: value.min_burn,
            max_burn: value.max_burn,
            half_life: value.half_life,
            increase_mult: value.increase_mult,
            padding_before_last_update_block: [0; 6],
            last_update_block: value.last_update_block,
        }
    }
}

/// The C representation of an optional `pallet_commitments::CommitBurnParameters`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OptionalCommitBurnParameters {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the aligned payload.
    pub padding: [u8; 7],
    /// The payload bytes, all zero for tag zero.
    pub value: CommitBurnParametersRecord,
}

const _: () = assert!(
    size_of::<OptionalCommitBurnParameters>() == 72
        && align_of::<OptionalCommitBurnParameters>() == 8,
    "the tag and its aligned payload"
);

impl From<Option<CommitBurnParameters>> for OptionalCommitBurnParameters {
    fn from(value: Option<CommitBurnParameters>) -> Self {
        let (kind, value) = match value {
            Some(value) => (1, value),
            None => (
                0,
                CommitBurnParameters {
                    enabled: 0,
                    burn: TaoBalance { value: 0 },
                    min_burn: TaoBalance { value: 0 },
                    max_burn: TaoBalance { value: 0 },
                    half_life: 0,
                    increase_mult: FixedU128 { bits: [0; 16] },
                    last_update_block: 0,
                },
            ),
        };
        Self { kind, padding: [0; 7], value: CommitBurnParametersRecord::from(value) }
    }
}
