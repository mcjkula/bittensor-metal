//! The type `pallet_contracts::schedule::Limits`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

/// The layout of `pallet_contracts::schedule::Limits`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Limits {
    /// The field `event_topics`, of type `u32`.
    pub event_topics: u32,
    /// The field `memory_pages`, of type `u32`.
    pub memory_pages: u32,
    /// The field `subject_len`, of type `u32`.
    pub subject_len: u32,
    /// The field `payload_len`, of type `u32`.
    pub payload_len: u32,
    /// The field `runtime_memory`, of type `u32`.
    pub runtime_memory: u32,
    /// The field `validator_runtime_memory`, of type `u32`.
    pub validator_runtime_memory: u32,
    /// The field `event_ref_time`, of type `u64`.
    pub event_ref_time: u64,
}

const _: () = assert!(
    size_of::<Limits>() == 32,
    "`BittensorMetalNodeSubtensorPalletContractsScheduleLimits` is 32 bytes"
);
const _: () = assert!(
    align_of::<Limits>() == 8,
    "`BittensorMetalNodeSubtensorPalletContractsScheduleLimits` is aligned to 8"
);

impl Limits {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 32;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into<'output>(
        &self,
        output: &'output mut [u8],
    ) -> Result<&'output mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        let (event_topics_wire, after_event_topics) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *event_topics_wire = self.event_topics.to_wire();
        rest = after_event_topics;
        let (memory_pages_wire, after_memory_pages) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *memory_pages_wire = self.memory_pages.to_wire();
        rest = after_memory_pages;
        let (subject_len_wire, after_subject_len) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *subject_len_wire = self.subject_len.to_wire();
        rest = after_subject_len;
        let (payload_len_wire, after_payload_len) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *payload_len_wire = self.payload_len.to_wire();
        rest = after_payload_len;
        let (runtime_memory_wire, after_runtime_memory) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *runtime_memory_wire = self.runtime_memory.to_wire();
        rest = after_runtime_memory;
        let (validator_runtime_memory_wire, after_validator_runtime_memory) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *validator_runtime_memory_wire = self.validator_runtime_memory.to_wire();
        rest = after_validator_runtime_memory;
        let (event_ref_time_wire, after_event_ref_time) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *event_ref_time_wire = self.event_ref_time.to_wire();
        rest = after_event_ref_time;
        Ok(rest)
    }
}
