//! The type `pallet_scheduler::RetryConfig`.

use runtime_interface::registry::pallet_scheduler::retry_config::RetryConfig;

/// The fixed C representation of `pallet_scheduler::RetryConfig` with initialized padding.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct RetryConfigRecord {
    /// The C field `total_retries` of this record.
    pub total_retries: u8,
    /// The C field `remaining` of this record.
    pub remaining: u8,
    /// The initialized bytes of this C layout gap.
    pub padding_before_period: [u8; 2],
    /// The C field `period` of this record.
    pub period: u32,
}

const _: () = assert!(
    size_of::<RetryConfigRecord>() == 8 && align_of::<RetryConfigRecord>() == 4,
    "every output byte is initialized"
);

impl From<RetryConfig> for RetryConfigRecord {
    fn from(value: RetryConfig) -> Self {
        Self {
            total_retries: value.total_retries,
            remaining: value.remaining,
            padding_before_period: [0; 2],
            period: value.period,
        }
    }
}
