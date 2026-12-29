//! Storage proofs verified against the FINNEY read proof and the trie layout V1 vectors.

#[expect(
    clippy::disallowed_types,
    reason = "the lookup counts the hashes it computes through `&self`"
)]
use core::cell::Cell;

use bittensor_metadata::trie::node::{self, Node, ValuePlan};
use bittensor_metadata::trie::{self, Lookup, ProofIndex, TrieError, verify};
use vectors::state_proof;
use vectors::table::{self, Row};

/// Bytes of a node header that encodes a leaf partial key past 62 nibbles in 256 extra bytes.
const LONG_HEADER_BYTES: usize = 258;

/// Proof nodes that count every hash a lookup computes.
#[expect(
    clippy::disallowed_types,
    reason = "the lookup counts the hashes it computes through `&self`"
)]
struct CountingNodes<'nodes> {
    /// The nodes.
    nodes: &'nodes [&'nodes [u8]],
    /// Hashes computed.
    hashes: Cell<usize>,
}

impl<'nodes> Lookup<'nodes> for CountingNodes<'nodes> {
    fn lookup(&self, expected: &[u8; 32]) -> Result<&'nodes [u8], TrieError> {
        for &encoded in self.nodes {
            self.hashes.set(self.hashes.get().checked_add(1).unwrap());
            if node::hash(encoded) == *expected {
                return Ok(encoded);
            }
        }
        Err(TrieError::ProofNodeMissing)
    }
}

/// Returns the bytes of a hex cell.
fn bytes(cell: table::Cell) -> Vec<u8> {
    let mut output = vec![0_u8; cell.byte_len()];
    cell.parse_bytes_into(&mut output).unwrap();
    output
}

/// Returns the hex cell `field` of `row`.
fn field(row: &Row, field: &str) -> Vec<u8> {
    bytes(row.get(field).unwrap())
}

/// Returns the proof nodes of `row`.
fn proof_nodes(row: &Row) -> Vec<Vec<u8>> {
    row.get("proof_nodes").unwrap().items().map(bytes).collect()
}

/// Returns the unsigned cell `field` of `row` as a `usize`.
fn index(row: &Row, field: &str) -> usize {
    usize::try_from(row.get(field).unwrap().parse_unsigned().unwrap()).unwrap()
}

#[test]
#[expect(
    clippy::disallowed_types,
    reason = "the lookup counts the hashes it computes through `&self`"
)]
fn the_finney_storage_proof_authenticates_found_and_absent_values() {
    let row = state_proof::READ_PROOF.rows().next().unwrap();
    let state_root: [u8; 32] = row.get("state_root").unwrap().parse_bytes().unwrap();
    let (key, expected) = (field(&row, "storage_key"), field(&row, "expected_value"));
    let absent_key = field(&row, "absent_key");
    let mut owned = proof_nodes(&row);
    let nodes: Vec<&[u8]> = owned.iter().map(Vec::as_slice).collect();
    let counting = CountingNodes { nodes: &nodes, hashes: Cell::new(0) };
    assert_eq!(verify::proof_nodes(&state_root, &key, &counting), Ok(Some(expected.as_slice())));
    assert_eq!(counting.hashes.get(), 10);
    assert_eq!(verify::proof_nodes(&state_root, &absent_key, &nodes[..]), Ok(None));
    let mut workspace = vec![0_u8; trie::index_workspace_len(nodes.len()).unwrap()];
    let indexed = ProofIndex::try_new(&nodes[..], &mut workspace).unwrap();
    assert_eq!(verify::proof_nodes(&state_root, &key, &indexed), Ok(Some(expected.as_slice())));
    assert_eq!(verify::proof_nodes(&state_root, &absent_key, &indexed), Ok(None));
    let reversed: Vec<&[u8]> = nodes.iter().rev().copied().collect();
    assert_eq!(
        verify::proof_nodes(&state_root, &key, &reversed[..]),
        Ok(Some(expected.as_slice()))
    );
    let mut duplicated = nodes.clone();
    duplicated.push(nodes[0]);
    assert_eq!(
        verify::proof_nodes(&state_root, &key, &duplicated[..]),
        Ok(Some(expected.as_slice()))
    );
    for missing in 0..nodes.len() {
        let fewer: Vec<&[u8]> = nodes
            .iter()
            .enumerate()
            .filter(|&(index, _)| index != missing)
            .map(|(_, &node)| node)
            .collect();
        assert_eq!(
            verify::proof_nodes(&state_root, &key, &fewer[..]),
            Err(TrieError::ProofNodeMissing)
        );
    }
    let tamper = state_proof::TAMPERED.rows().next().unwrap();
    let xor = u8::try_from(index(&tamper, "xor")).unwrap();
    owned[index(&tamper, "node_index")][index(&tamper, "byte_index")] ^= xor;
    let tampered: Vec<&[u8]> = owned.iter().map(Vec::as_slice).collect();
    assert_eq!(
        verify::proof_nodes(&state_root, &key, &tampered[..]),
        Err(TrieError::ProofNodeMissing)
    );
}

#[test]
fn layout_v1_read_proofs_authenticate_inline_hashed_and_absent_values() {
    let mut checked = 0_usize;
    for row in state_proof::LAYOUT_V1.rows() {
        let state_root: [u8; 32] = row.get("state_root").unwrap().parse_bytes().unwrap();
        let key = field(&row, "key");
        let owned = proof_nodes(&row);
        let nodes: Vec<&[u8]> = owned.iter().map(Vec::as_slice).collect();
        let value = row.get("value").unwrap();
        let expected = if value.is_null() { None } else { Some(bytes(value)) };
        let verified = verify::proof_nodes(&state_root, &key, &nodes[..]).unwrap();
        assert_eq!(verified, expected.as_deref(), "{}", row.get("id").unwrap().as_str());
        checked += 1;
    }
    assert_eq!(checked, 3);
}

#[test]
fn layout_v1_partial_keys_preserve_upstream_sizes_beyond_u16() {
    for nibbles in [65_535_usize, 65_536] {
        let partial_len = nibbles.div_ceil(2);
        let mut encoded = vec![0_u8; LONG_HEADER_BYTES + partial_len + 1];
        encoded[0] = 0x7F;
        encoded[1..257].fill(0xFF);
        encoded[257] = u8::try_from(nibbles - 62 - 256 * 255 - 1).unwrap();
        let Ok(Node::Leaf { partial, value: ValuePlan::Inline(value) }) = node::decode(&encoded)
        else {
            panic!("a leaf of {nibbles} nibbles does not decode");
        };
        assert_eq!(partial.len(), nibbles);
        assert_eq!(value, &[][..]);
        assert_eq!(partial.bytes(), &encoded[LONG_HEADER_BYTES..LONG_HEADER_BYTES + partial_len]);
        assert_eq!(node::decode(&encoded[..encoded.len() - 1]), Err(TrieError::Malformed));
        if nibbles % 2 != 0 {
            encoded[LONG_HEADER_BYTES] = 0x10;
            assert_eq!(node::decode(&encoded), Err(TrieError::Malformed));
        }
    }
}
