//! The type `pallet_subtensor::pallet::PrometheusInfo`.

use runtime_interface::registry::pallet_subtensor::pallet::prometheus::Prometheus;

/// The fixed C representation of `pallet_subtensor::pallet::PrometheusInfo` with initialized
/// padding.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct PrometheusRecord {
    /// The C field `block` of this record.
    pub block: u64,
    /// The C field `version` of this record.
    pub version: u32,
    /// The C field `ip` of this record.
    pub ip: [u8; 16],
    /// The C field `port` of this record.
    pub port: u16,
    /// The C field `ip_type` of this record.
    pub ip_type: u8,
    /// The initialized bytes of this C layout gap.
    pub tail_padding: [u8; 1],
}

const _: () = assert!(
    size_of::<PrometheusRecord>() == 32 && align_of::<PrometheusRecord>() == 8,
    "every output byte is initialized"
);

impl From<Prometheus> for PrometheusRecord {
    fn from(value: Prometheus) -> Self {
        Self {
            block: value.block,
            version: value.version,
            ip: value.ip,
            port: value.port,
            ip_type: value.ip_type,
            tail_padding: [0; 1],
        }
    }
}
