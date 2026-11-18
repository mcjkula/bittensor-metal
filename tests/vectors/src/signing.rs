//! A finalized FINNEY header and the signing inputs of a transaction at it,
//! of `header_transaction.zon`.

use crate::table::Table;

/// The header, its digest and roots, the extension and implicit, and the state proof of the last runtime upgrade.
pub static TRANSACTION: Table = Table::from_text(include_str!("../header_transaction.tsv"));

/// RFC-0078 proofs whose `CheckMetadataHash` `Mode` or `Option` variant labels swap indices.
pub static RFC0078_MODES: Table = Table::from_text(include_str!("../rfc0078_modes.tsv"));
