//! The constant `Contracts::Schedule`.

use crate::registry::pallet_contracts::schedule::Schedule;
use crate::registry::pallet_contracts::schedule::instruction_weights::InstructionWeights;
use crate::registry::pallet_contracts::schedule::limits::Limits;

/// The value of the constant `Contracts::Schedule`, decoded from the metadata.
pub const VALUE: Schedule = Schedule {
    limits: Limits {
        event_topics: 4,
        memory_pages: 16,
        subject_len: 32,
        payload_len: 16_384,
        runtime_memory: 1_073_741_824,
        validator_runtime_memory: 2_147_483_648,
        event_ref_time: 60_000,
    },
    instruction_weights: InstructionWeights { base: 1259 },
};
