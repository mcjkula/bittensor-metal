//! A decoded metadata as integers, which memory the caller owns may hold between calls.

use crate::decode::census::{self, WorkspaceCounts};
use crate::decode::encoding::ByteSliceRef;
use crate::decode::header::Version;
use crate::decode::{self, QueryError};
use crate::registry::TypeId;

/// Bytes of the integers of an [`Opened`] after its words: four `u32`, a `u16` and two `u8`.
const NARROW_BYTES: usize = 4 * size_of::<u32>() + size_of::<u16>() + 2 * size_of::<u8>();

/// Bytes after the narrow integers up to the alignment of an [`Opened`], kept zero so a copy
/// writes no indeterminate byte to the memory a caller owns.
pub const OPENED_TAIL: usize =
    (size_of::<usize>() - NARROW_BYTES % size_of::<usize>()) % size_of::<usize>();

/// A decoded metadata as integers: the counts of its workspace tables and the configuration its
/// bytes declare.
///
/// [`Metadata::reopen`](crate::decode::open::Metadata::reopen) rebuilds the metadata from it over the same bytes and tables. Every bit
/// pattern is a value, so memory the caller owns may hold it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Opened {
    /// The counts of the workspace tables.
    pub counts: WorkspaceCounts,
    /// Offset of the extrinsic metadata.
    pub extrinsic_offset: usize,
    /// Offset of the runtime APIs.
    pub runtime_apis_offset: usize,
    /// Where the runtime's name is in the bytes.
    pub spec_name: ByteSliceRef,
    /// The runtime's version.
    pub spec_version: u32,
    /// The transaction format version.
    pub transaction_version: u32,
    /// The outer call type.
    pub call_ty: TypeId,
    /// Number of transaction extensions a signed v4 extrinsic encodes, when declared.
    pub extension_count: u32,
    /// The SS58 address prefix.
    pub ss58_prefix: u16,
    /// Whether the metadata declares extensions for extrinsic version 4: one or zero.
    pub extensions_declared: u8,
    /// The metadata version byte: 15 or 16.
    pub version: u8,
    /// Zero bytes up to the alignment.
    pub tail: [u8; OPENED_TAIL],
}

const _: () = assert!(
    size_of::<Opened>()
        == size_of::<WorkspaceCounts>()
            + 2 * size_of::<usize>()
            + size_of::<ByteSliceRef>()
            + NARROW_BYTES
            + OPENED_TAIL,
    "an opened metadata has no implicit padding",
);

impl Opened {
    // laws: unverified -- iterates workspace table sizing array via array::IntoIter
    /// Returns the bytes of the workspace tables from their word-aligned start.
    pub fn table_bytes(&self) -> Result<usize, QueryError> {
        census::aligned_workspace_bytes(&self.counts).map_err(decode::undecodable)
    }

    /// Returns the metadata version.
    pub(crate) const fn version(&self) -> Result<Version, QueryError> {
        match self.version {
            15 => Ok(Version::V15),
            16 => Ok(Version::V16),
            _ => Err(QueryError::Malformed),
        }
    }

    /// Returns the number of extensions a signed v4 extrinsic encodes, if declared.
    pub(crate) const fn declared_extension_count(&self) -> Result<Option<u32>, QueryError> {
        match self.extensions_declared {
            0 => Ok(None),
            1 => Ok(Some(self.extension_count)),
            _ => Err(QueryError::Malformed),
        }
    }
}
