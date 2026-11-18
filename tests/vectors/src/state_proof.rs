//! Storage read proofs of `state_proof_vectors.zon`.

use crate::table::Table;

/// Read proofs of trie layout V1 for an inline, a hashed and an absent value.
pub static LAYOUT_V1: Table =
    Table::from_text(include_str!("../state_proof_vectors.layout_v1.tsv"));

/// A read proof of `System.Number` at a FINNEY block, with a key it proves absent.
pub static READ_PROOF: Table = Table::from_text(include_str!("../state_proof_vectors.tsv"));

/// The byte of [`READ_PROOF`] whose change the verification rejects.
pub static TAMPERED: Table = Table::from_text(include_str!("../state_proof_vectors.tampered.tsv"));
