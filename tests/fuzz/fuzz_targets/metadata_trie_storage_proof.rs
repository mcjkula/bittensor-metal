//! Storage proofs over any nodes and key, against the hash of the first node as the state root:
//! totality, and the scanning and the indexed lookups agree.
//!
//! The input is the first node, the key of at most 32 bytes and up to fifteen further nodes,
//! each a slice; an empty further node is left out.

#![no_main]

use fuzz::Input;
use bittensor_metadata::trie::node::{self, HASH_BYTES};
use bittensor_metadata::trie::{ProofIndex, index_workspace_len, verify};

/// Nodes a proof holds at most.
const MAX_NODES: usize = 16;

/// Bytes of a key at most.
const MAX_KEY_BYTES: usize = 32;

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let mut input = Input::new(input);
    let first = input.slice(usize::MAX);
    let key = input.slice(MAX_KEY_BYTES);
    let mut nodes = vec![first];
    while nodes.len() < MAX_NODES && !input.rest().is_empty() {
        let next = input.slice(usize::MAX);
        if !next.is_empty() {
            nodes.push(next);
        }
    }
    let root: [u8; HASH_BYTES] = node::hash(first);
    let scanned = verify::proof_nodes(&root, key, &nodes[..]);
    let mut workspace = vec![0_u8; index_workspace_len(nodes.len()).expect("sixteen nodes fit")];
    let index = ProofIndex::try_new(&nodes[..], &mut workspace).expect("the workspace fits the nodes");
    assert_eq!(scanned, verify::proof_nodes(&root, key, &index));
});
