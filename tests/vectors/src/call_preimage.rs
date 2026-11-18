//! Call preimage vectors of `call_preimages.zon`: one preimage, its hash,
//! the calls that refer to it and a call that nests two of them.

use crate::table::Table;

/// The preimage, its call hash and the nested call with the kinds of its relations.
pub static PREIMAGE: Table = Table::from_text(include_str!("../call_preimages.tsv"));

/// Calls that refer to the preimage, by relation kind.
pub static ROOTS: Table = Table::from_text(include_str!("../call_preimages.roots.tsv"));
