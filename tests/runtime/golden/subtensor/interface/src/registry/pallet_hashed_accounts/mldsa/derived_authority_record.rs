//! The type `pallet_hashed_accounts.mldsa.DerivedAuthorityRecord`.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_hashed_accounts::mldsa::derived_descriptor::{self, DerivedDescriptor};
use crate::sequence::subtensor_module_staking_hotkeys::Cursor;

/// The decoded fields of `pallet_hashed_accounts.mldsa.DerivedAuthorityRecord`.
#[derive(Debug, Clone, Copy)]
pub struct DerivedAuthorityRecord<'input> {
    /// The `descriptor` field of this event.
    pub descriptor: DerivedDescriptor<'input>,
    /// The `pq_dependencies` field of this event.
    pub pq_dependencies: Cursor<'input>,
    /// The `depth` field of this event.
    pub depth: u8,
    /// The `nodes` field of this event.
    pub nodes: u32,
}

impl<'input> DerivedAuthorityRecord<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (descriptor, rest) = derived_descriptor::read(rest)?;
        let (pq_dependencies, rest) = Cursor::read_event(rest)?;
        let (depth, rest) = fixed::scalar::<u8>(rest)?;
        let (nodes, rest) = fixed::scalar::<u32>(rest)?;
        Ok((Self { descriptor, pq_dependencies, depth, nodes }, rest))
    }
}
