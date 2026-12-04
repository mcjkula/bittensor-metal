//! The type `pallet_drand.types.BeaconConfiguration`.

use runtime_interface::registry::pallet_drand::beacon_configuration::BeaconConfiguration;

use crate::registry::pallet_drand::metadata::MetadataRecord;
use crate::sequence::Cursor;

/// The fixed C fields of the `BeaconConfigurationRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct BeaconConfigurationRecord {
    /// The `public_key` field of this event.
    pub public_key: Cursor<16>,
    /// The `period` field of this event.
    pub period: u32,
    /// The `genesis_time` field of this event.
    pub genesis_time: u32,
    /// The `hash` field of this event.
    pub hash: Cursor<16>,
    /// The `group_hash` field of this event.
    pub group_hash: Cursor<16>,
    /// The `scheme_id` field of this event.
    pub scheme_id: Cursor<16>,
    /// The `metadata` field of this event.
    pub metadata: MetadataRecord,
}

const _: () = assert!(
    size_of::<BeaconConfigurationRecord>() == if size_of::<usize>() == 4 { 108 } else { 208 }
        && align_of::<BeaconConfigurationRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<BeaconConfiguration<'_>> for BeaconConfigurationRecord {
    fn from(decoded: BeaconConfiguration<'_>) -> Self {
        let BeaconConfiguration {
            public_key,
            period,
            genesis_time,
            hash,
            group_hash,
            scheme_id,
            metadata,
        } = decoded;
        Self {
            public_key: Cursor::<16>::start_counted(&public_key.remaining()),
            period,
            genesis_time,
            hash: Cursor::<16>::start_counted(&hash.remaining()),
            group_hash: Cursor::<16>::start_counted(&group_hash.remaining()),
            scheme_id: Cursor::<16>::start_counted(&scheme_id.remaining()),
            metadata: MetadataRecord::from(metadata),
        }
    }
}
