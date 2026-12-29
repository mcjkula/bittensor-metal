//! A storage proof of one leaf with an empty key and an inline value of at most 32 bytes returns
//! that value, by the scanning and the indexed lookups.

#![no_main]

use fuzz::Input;
use bittensor_metadata::trie::node;
use bittensor_metadata::trie::{ProofIndex, index_workspace_len, verify};
use bittensor_scale::sequence;

/// Bytes of an inline value at most.
const MAX_VALUE_BYTES: usize = 32;

/// The header of a leaf with no partial key.
const LEAF: u8 = 0x40;

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let value = Input::new(input).slice(MAX_VALUE_BYTES);
    let mut encoded = [0_u8; 2 + MAX_VALUE_BYTES];
    encoded[0] = LEAF;
    let written = sequence::encode_bytes_into(value, &mut encoded[1..]).expect("the value fits");
    let leaf = &encoded[..1 + written];
    let root = node::hash(leaf);
    let nodes = [leaf];
    assert_eq!(verify::proof_nodes(&root, &[], &nodes[..]), Ok(Some(value)));
    let mut workspace = vec![0_u8; index_workspace_len(1).expect("one node fits")];
    let index = ProofIndex::try_new(&nodes[..], &mut workspace).expect("the workspace fits the node");
    assert_eq!(verify::proof_nodes(&root, &[], &index), Ok(Some(value)));
});
