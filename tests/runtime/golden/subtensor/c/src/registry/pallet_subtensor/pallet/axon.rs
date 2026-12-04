//! The type `pallet_subtensor::pallet::AxonInfo`.

use runtime_interface::registry::pallet_subtensor::pallet::axon::Axon;

/// The fixed C representation of `pallet_subtensor::pallet::AxonInfo` with initialized padding.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct AxonRecord {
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
    /// The C field `protocol` of this record.
    pub protocol: u8,
    /// The C field `placeholder1` of this record.
    pub placeholder1: u8,
    /// The C field `placeholder2` of this record.
    pub placeholder2: u8,
    /// The initialized bytes of this C layout gap.
    pub tail_padding: [u8; 6],
}

const _: () = assert!(
    size_of::<AxonRecord>() == 40 && align_of::<AxonRecord>() == 8,
    "every output byte is initialized"
);

impl From<Axon> for AxonRecord {
    fn from(value: Axon) -> Self {
        Self {
            block: value.block,
            version: value.version,
            ip: value.ip,
            port: value.port,
            ip_type: value.ip_type,
            protocol: value.protocol,
            placeholder1: value.placeholder1,
            placeholder2: value.placeholder2,
            tail_padding: [0; 6],
        }
    }
}
