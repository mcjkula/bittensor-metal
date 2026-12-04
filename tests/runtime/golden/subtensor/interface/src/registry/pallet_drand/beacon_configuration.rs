//! The type `pallet_drand.types.BeaconConfiguration`.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_drand::metadata::Metadata;
use crate::sequence::system_extrinsic_data::Cursor;

/// The decoded fields of `pallet_drand.types.BeaconConfiguration`.
#[derive(Debug, Clone, Copy)]
pub struct BeaconConfiguration<'input> {
    /// The `public_key` field of this event.
    pub public_key: Cursor<'input>,
    /// The `period` field of this event.
    pub period: u32,
    /// The `genesis_time` field of this event.
    pub genesis_time: u32,
    /// The `hash` field of this event.
    pub hash: Cursor<'input>,
    /// The `group_hash` field of this event.
    pub group_hash: Cursor<'input>,
    /// The `scheme_id` field of this event.
    pub scheme_id: Cursor<'input>,
    /// The `metadata` field of this event.
    pub metadata: Metadata<'input>,
}

impl<'input> BeaconConfiguration<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (public_key, rest) = Cursor::read_event(rest)?;
        let (period, rest) = fixed::scalar::<u32>(rest)?;
        let (genesis_time, rest) = fixed::scalar::<u32>(rest)?;
        let (hash, rest) = Cursor::read_event(rest)?;
        let (group_hash, rest) = Cursor::read_event(rest)?;
        let (scheme_id, rest) = Cursor::read_event(rest)?;
        let (metadata, rest) = Metadata::read(rest)?;
        Ok((Self { public_key, period, genesis_time, hash, group_hash, scheme_id, metadata }, rest))
    }
}
