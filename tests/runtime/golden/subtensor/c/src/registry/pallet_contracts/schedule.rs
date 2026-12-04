//! The type `pallet_contracts::schedule::Schedule`.

use runtime_interface::registry::pallet_contracts::schedule::Schedule;
use runtime_interface::registry::pallet_contracts::schedule::instruction_weights::InstructionWeights;
use runtime_interface::registry::pallet_contracts::schedule::limits::Limits;

/// The fixed C representation of `pallet_contracts::schedule::Schedule` with initialized
/// padding.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ScheduleRecord {
    /// The C field `limits` of this record.
    pub limits: Limits,
    /// The C field `instruction_weights` of this record.
    pub instruction_weights: InstructionWeights,
    /// The initialized bytes of this C layout gap.
    pub tail_padding: [u8; 4],
}

const _: () = assert!(
    size_of::<ScheduleRecord>() == 40 && align_of::<ScheduleRecord>() == 8,
    "every output byte is initialized"
);

impl From<Schedule> for ScheduleRecord {
    fn from(value: Schedule) -> Self {
        Self {
            limits: value.limits,
            instruction_weights: value.instruction_weights,
            tail_padding: [0; 4],
        }
    }
}
