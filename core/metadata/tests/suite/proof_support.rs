//! Fixtures the proof rows share: synthetic metadata with named types, generated proofs and the
//! vectors' hex cells.

use bittensor_metadata::decode::census;
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::proof::generate::{Generator, TransactionParts};
use bittensor_metadata::proof::merkle;
use bittensor_metadata::proof::value::ProofValueCursor;
use bittensor_metadata::registry::TypeId;
use vectors::table::{Cell, Row};

use crate::builder;

/// Decimals of TAO.
pub(crate) const TAO_DECIMALS: u8 = 9;

/// The token symbol of TAO.
pub(crate) const TAO: &[u8] = b"TAO";

/// A generated proof and the metadata digest.
pub(crate) struct Generated {
    /// The proof, or the envelope of a value proof.
    pub proof: Vec<u8>,
    /// The metadata digest.
    pub digest: [u8; 32],
    /// Scratch bytes the generation needed.
    pub scratch: usize,
}

/// Returns the bytes of a hex cell.
pub(crate) fn bytes(cell: Cell) -> Vec<u8> {
    let mut output = vec![0_u8; cell.byte_len()];
    cell.parse_bytes_into(&mut output).unwrap();
    output
}

/// Returns the hex cell `field` of `row`.
pub(crate) fn field(row: &Row, field: &str) -> Vec<u8> {
    bytes(row.get(field).unwrap())
}

/// Returns the 32 bytes of lowercase hex `text`.
pub(crate) fn hex32(text: &str) -> [u8; 32] {
    let (pairs, odd) = text.as_bytes().as_chunks::<2>();
    assert_eq!(odd, &[]);
    let digits: Vec<u8> = pairs
        .iter()
        .map(|pair| u8::from_str_radix(str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect();
    <[u8; 32]>::try_from(digits).unwrap()
}

/// Returns `left + right`.
pub(crate) fn sum(left: usize, right: usize) -> usize {
    left.checked_add(right).unwrap()
}

/// Returns `left - right`.
pub(crate) fn difference(left: usize, right: usize) -> usize {
    left.checked_sub(right).unwrap()
}

/// Returns the workspace `bytes` opens in.
pub(crate) fn workspace(bytes: &[u8]) -> Vec<u8> {
    vec![0_u8; census::workspace_len(bytes).unwrap()]
}

/// Opens `bytes` in `work`.
pub(crate) fn open<'metadata>(
    bytes: &'metadata [u8],
    work: &'metadata mut [u8],
) -> Metadata<'metadata> {
    Metadata::init(bytes, work).unwrap()
}

/// Returns the number of types of the pinned registry.
pub(crate) fn type_count() -> u32 {
    builder::registry_extent(subtensor_metadata::METADATA).type_count
}

/// Returns the id `offset` past the pinned registry's last type.
pub(crate) fn added(offset: usize) -> u32 {
    type_count().checked_add(u32::try_from(offset).unwrap()).unwrap()
}

/// Returns the type id `offset` past the pinned registry's last type.
pub(crate) fn added_id(offset: usize) -> TypeId {
    TypeId::new(added(offset))
}

/// Returns `prefix` followed by the compact encoding of every id of `ids`.
pub(crate) fn definition(prefix: &[u8], ids: &[u32]) -> Vec<u8> {
    let mut output = Vec::from(prefix);
    for &id in ids {
        builder::push_compact(u128::from(id), &mut output);
    }
    output
}

/// Returns an array definition of `len` elements of `element`.
pub(crate) fn array(len: u32, element: u32) -> Vec<u8> {
    let mut output = vec![3_u8];
    output.extend_from_slice(&len.to_le_bytes());
    builder::push_compact(u128::from(element), &mut output);
    output
}

/// Returns the pinned metadata with `definitions` added after its last type, each with the path
/// `ZeroGraph<index>`; with `extension_root`, the first transaction extension's type becomes the
/// added type of that index.
pub(crate) fn with_named_types(definitions: &[Vec<u8>], extension_root: Option<usize>) -> Vec<u8> {
    let extent = builder::registry_extent(subtensor_metadata::METADATA);
    let count = extent.type_count;
    let mut output = Vec::from(&subtensor_metadata::METADATA[..builder::HEADER_BYTES]);
    let total = count.checked_add(u32::try_from(definitions.len()).unwrap()).unwrap();
    builder::push_compact(u128::from(total), &mut output);
    output.extend_from_slice(&subtensor_metadata::METADATA[extent.types_at..extent.pallets_at]);
    for (index, definition) in definitions.iter().enumerate() {
        let name = format!("ZeroGraph{index}");
        output.extend(builder::portable_type(added(index), &[name.as_bytes()], definition));
    }
    output.extend_from_slice(&subtensor_metadata::METADATA[extent.pallets_at..]);
    if let Some(index) = extension_root {
        let mut work = workspace(subtensor_metadata::METADATA);
        let source = open(subtensor_metadata::METADATA, &mut work);
        let mut extensions = source.transaction_extension_cursor().unwrap();
        let first = extensions.next(&source).unwrap().unwrap();
        let identifier_end = sum(
            builder::offset_of(subtensor_metadata::METADATA, first.identifier),
            first.identifier.len(),
        );
        let shifted =
            difference(sum(identifier_end, output.len()), subtensor_metadata::METADATA.len());
        builder::replace_compact_at(first.ty.get(), added(index), shifted, &mut output);
    }
    output
}

/// Writes the proof `generator` measured, with exactly the scratch and output it reports.
pub(crate) fn write(generator: &Generator<'_, '_>) -> Generated {
    let scratch = generator.scratch_len();
    let mut scratch_bytes = vec![0_u8; scratch];
    let mut proof = vec![0_u8; generator.output_len().unwrap()];
    let written = generator.write(&mut scratch_bytes, &mut proof).unwrap();
    assert_eq!(written.len, proof.len());
    Generated { proof, digest: written.digest, scratch }
}

/// Generates the envelope of the value `encoded` of `root`.
pub(crate) fn value_proof(metadata: &Metadata<'_>, root: TypeId, encoded: &[u8]) -> Generated {
    let info = merkle::digest_info(metadata, TAO_DECIMALS, TAO);
    write(&Generator::value(metadata, root, encoded, &info).unwrap())
}

/// Generates the proof of a transaction's parts.
pub(crate) fn transaction_proof(
    metadata: &Metadata<'_>,
    parts: &TransactionParts<'_>,
) -> Generated {
    let info = merkle::digest_info(metadata, TAO_DECIMALS, TAO);
    write(&Generator::transaction(metadata, parts, None, &info).unwrap())
}

/// Returns the metadata digest of `metadata`.
pub(crate) fn metadata_hash(metadata: &Metadata<'_>) -> [u8; 32] {
    let measured = merkle::measure_tree(metadata).unwrap();
    let mut scratch = vec![0_u8; measured.scratch];
    merkle::metadata_hash(metadata, TAO_DECIMALS, TAO, &mut scratch).unwrap()
}

/// Returns the workspace a value proof of `envelope` needs.
pub(crate) fn value_workspace(envelope: &[u8]) -> Vec<u8> {
    vec![0_u8; ProofValueCursor::scratch_len(envelope).unwrap()]
}

/// Returns `implicit` with its last 32 bytes, the `CheckMetadataHash` digest, set to `digest`.
pub(crate) fn with_digest(implicit: &[u8], digest: &[u8; 32]) -> Vec<u8> {
    let start = difference(implicit.len(), digest.len());
    let mut output = Vec::from(&implicit[..start]);
    output.extend_from_slice(digest);
    output
}
