//! Metadata proof vectors of `metadata_proof_vectors.zon`,
//! `metadata_proof_expectations.zon`, `proof_occurrences.zon` and
//! `polkadot_api_subtensor_proof.bin`.

use crate::metadata;
use crate::table::{Cell, Row, Table};

/// Separates the offset, the removed length and the inserted bytes of a metadata patch.
const PATCH_SEPARATOR: char = ':';

/// The proof of a call against the pinned metadata, by size and SHA-256.
pub static CURRENT: Table = Table::from_text(include_str!("../metadata_proof_vectors.current.tsv"));

/// Extension, implicit and chain facts of the external Ledger proof.
pub static EXPECTATION_EXTERNAL: Table =
    Table::from_text(include_str!("../metadata_proof_expectations.external.tsv"));

/// Metadata digests of the bit-sequence metadata of [`crate::bit_sequence::METADATA`].
pub static EXPECTATION_METADATA: Table =
    Table::from_text(include_str!("../metadata_proof_expectations.metadata.tsv"));

/// Revisions of the producers of the proof expectations.
pub static EXPECTATION_PRODUCER: Table =
    Table::from_text(include_str!("../metadata_proof_expectations.producer.tsv"));

/// A call, its proof and the metadata digest from merkleized-metadata.
pub static EXTERNAL: Table =
    Table::from_text(include_str!("../metadata_proof_vectors.external.tsv"));

/// Proofs that decoding rejects.
pub static MALFORMED_PROOFS: Table =
    Table::from_text(include_str!("../metadata_proof_vectors.tsv"));

/// Calls whose proofs hold an empty sequence, with their encoding recipes and proof fingerprints.
pub static OCCURRENCE_CENSUS: Table =
    Table::from_text(include_str!("../proof_occurrences.census.tsv"));

/// Proofs of a call with an empty sequence against V15 and V16 metadata.
pub static OCCURRENCE_CLOSURE: Table =
    Table::from_text(include_str!("../proof_occurrences.closure.tsv"));

/// A proof of a sequence of the largest `u32` length of unit values.
pub static OCCURRENCE_ZERO_SIZED: Table =
    Table::from_text(include_str!("../proof_occurrences.zero_sized.tsv"));

/// The spec 419 proof, digest, signing message and extrinsic of Polkadot API.
pub static POLKADOT_API_SUBTENSOR: &[u8] = include_bytes!("../polkadot_api_subtensor_proof.bin");

/// A proof of the parts of an extrinsic with `CheckMetadataHash` enabled.
pub static TRANSACTION: Table =
    Table::from_text(include_str!("../metadata_proof_vectors.transaction.tsv"));

/// Proofs and proof values the generator writes, with their inputs, recorded so that a test which
/// needs a valid proof only as an input reads it instead of generating it.
pub static RECORDED: Table =
    Table::from_text(include_str!("../metadata_proof_vectors.recorded.tsv"));

/// The inputs of a proof or a proof value of [`RECORDED`].
#[derive(Debug, Clone, Copy)]
pub struct ProofInput<'input> {
    /// The metadata the proof is over.
    pub metadata: &'input [u8],
    /// The root type of a proof value; `None` for a transaction proof.
    pub root: Option<u32>,
    /// The encoded value of a proof value, or the call of a transaction proof.
    pub value: &'input [u8],
    /// The explicit extension values of a transaction proof.
    pub extension: &'input [u8],
    /// The implicit extension values of a transaction proof.
    pub implicit: &'input [u8],
    /// The `MevShield` call a Shield transaction proof also covers.
    pub outer: Option<OuterCall<'input>>,
    /// The decimals of the native token.
    pub decimals: u8,
    /// The symbol of the native token.
    pub token_symbol: &'input [u8],
}

/// The second call of a Shield transaction proof.
#[derive(Debug, Clone, Copy)]
pub struct OuterCall<'input> {
    /// The pallet and call indices.
    pub call: [u8; 2],
    /// Its explicit extension values.
    pub extension: &'input [u8],
    /// Its implicit extension values.
    pub implicit: &'input [u8],
}

/// The metadata a row of [`RECORDED`] names in its `base` cell.
pub fn base(name: &str) -> Option<&'static [u8]> {
    match name {
        "pinned" => Some(subtensor_metadata::METADATA),
        "large_extensions" => Some(metadata::SUBTENSOR_LARGE_EXTENSIONS),
        "spec419_v15" => Some(metadata::SUBTENSOR_SPEC419_V15),
        "spec452_v15" => Some(metadata::SUBTENSOR_SPEC452_V15),
        "spec452_v16" => Some(metadata::SUBTENSOR_SPEC452_V16),
        _ => None,
    }
}

/// The row of [`RECORDED`] whose inputs are `input`.
pub fn recorded(input: &ProofInput<'_>) -> Option<Row> {
    RECORDED.rows().find(|row| matches(row, input).unwrap_or(false))
}

/// Whether `row` records `input`, or `None` when a cell is missing or malformed.
fn matches(row: &Row, input: &ProofInput<'_>) -> Option<bool> {
    let kind = if input.root.is_some() { "value" } else { "transaction" };
    let root = row.get("root")?;
    let same_root = match input.root {
        Some(id) => root.parse_unsigned().ok()? == u128::from(id),
        None => root.is_null(),
    };
    let same_outer = match input.outer {
        Some(outer) => {
            row.get("outer_call")?.holds(&outer.call)
                && row.get("outer_extension")?.holds(outer.extension)
                && row.get("outer_implicit")?.holds(outer.implicit)
        }
        None => row.get("outer_call")?.is_null(),
    };
    let same_kind = row.get("kind")?.as_str() == kind && same_root;
    let same_parts = row.get("value")?.holds(input.value)
        && row.get("extension")?.holds(input.extension)
        && row.get("implicit")?.holds(input.implicit);
    let same_token = row.get("decimals")?.parse_unsigned().ok()? == u128::from(input.decimals)
        && row.get("token_symbol")?.holds(input.token_symbol);
    let same_values = same_kind && same_parts && same_outer;
    Some(same_values && same_token && spliced(row, input.metadata)?)
}

/// Whether `metadata` is the base metadata of `row` with each of its patches applied: a patch
/// `at:removed:inserted` replaces `removed` bytes of the base from offset `at` with the hex bytes
/// `inserted`, and the patches are in the order of their offsets.
fn spliced(row: &Row, metadata: &[u8]) -> Option<bool> {
    let mut base = base(row.get("base")?.as_str())?;
    let mut changed = metadata;
    let mut offset: usize = 0;
    for patch in row.get("patches")?.items() {
        let mut fields = patch.as_str().split(PATCH_SEPARATOR);
        let at = usize::try_from(Cell::from_text(fields.next()?).parse_unsigned().ok()?).ok()?;
        let removed =
            usize::try_from(Cell::from_text(fields.next()?).parse_unsigned().ok()?).ok()?;
        let inserted = Cell::from_text(fields.next()?);
        let (kept, rest) = base.split_at_checked(at.checked_sub(offset)?)?;
        base = rest.get(removed..)?;
        offset = at.checked_add(removed)?;
        let Some((changed_kept, changed_rest)) = changed.split_at_checked(kept.len()) else {
            return Some(false);
        };
        let Some((changed_inserted, changed_after)) =
            changed_rest.split_at_checked(inserted.byte_len())
        else {
            return Some(false);
        };
        if changed_kept != kept || !inserted.holds(changed_inserted) {
            return Some(false);
        }
        changed = changed_after;
    }
    Some(changed == base)
}
