//! Bit-sequence vectors of `bit_sequences.json`: encoded `BitVec` values and
//! the patches that turn the V15 and V16 Subtensor metadata into metadata
//! with bit-sequence types.

use crate::table::Table;

/// Metadata patch sets that metadata admission rejects, with the failure each produces.
pub static INVALID_METADATA: Table =
    Table::from_text(include_str!("../bit_sequences.invalid_metadata.tsv"));

/// Byte patches of [`INVALID_METADATA`], by the index of their set.
pub static INVALID_METADATA_PATCHES: Table =
    Table::from_text(include_str!("../bit_sequences.invalid_metadata.patches.tsv"));

/// Metadata patch sets that declare a bit-sequence type of each store and order.
pub static METADATA: Table = Table::from_text(include_str!("../bit_sequences.metadata.tsv"));

/// Byte patches of [`METADATA`], by the index of their set.
pub static METADATA_PATCHES: Table =
    Table::from_text(include_str!("../bit_sequences.metadata.patches.tsv"));

/// Versions of the crates that produced the bit-sequence vectors.
pub static PROVENANCE: Table = Table::from_text(include_str!("../bit_sequences.provenance.tsv"));

/// Bit sequences of each store and order with their SCALE encoding.
pub static VECTORS: Table = Table::from_text(include_str!("../bit_sequences.vectors.tsv"));
