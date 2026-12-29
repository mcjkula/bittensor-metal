//! Reading one key's value from a storage proof: the descent from the state root through the
//! proof nodes.

use core::marker::PhantomData;

use crate::trie::nibble::Nibbles;
use crate::trie::node::{self, Node, NodeHandle, ValuePlan};
use crate::trie::{Lookup, TrieError};

/// Sized adapter turning any `&L` (`L: Lookup + ?Sized`) into `&dyn Lookup`.
struct BorrowedLookup<'nodes, 'bytes, L: ?Sized> {
    /// Borrowed node lookup implementation.
    nodes: &'nodes L,
    /// Ties the borrowed proof bytes lifetime to the adapter.
    bytes: PhantomData<&'bytes [u8]>,
}

impl<'bytes, L: Lookup<'bytes> + ?Sized> Lookup<'bytes> for BorrowedLookup<'_, 'bytes, L> {
    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    fn lookup(&self, expected: &[u8; node::HASH_BYTES]) -> Result<&'bytes [u8], TrieError> {
        self.nodes.lookup(expected)
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    fn lookup_from(
        &self,
        expected: &[u8; node::HASH_BYTES],
        hint: &mut usize,
    ) -> Result<&'bytes [u8], TrieError> {
        self.nodes.lookup_from(expected, hint)
    }
}

/// Where the descent goes from one node.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Descent<'bytes> {
    /// The key ends at this value.
    Found(ValuePlan<'bytes>),
    /// The trie does not hold the key.
    Absent,
    /// The key continues in a child.
    Child {
        /// The child.
        handle: NodeHandle<'bytes>,
        /// Key nibbles consumed once in the child.
        offset: usize,
    },
}

// laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
/// Reads the value of `key` from a storage proof against `state_root`: `Some` with the value the
/// proof holds, `None` when the proof shows the key absent. The value borrows the proof nodes.
pub fn proof_nodes<'bytes, L: Lookup<'bytes> + ?Sized>(
    state_root: &[u8; node::HASH_BYTES],
    key: &[u8],
    nodes: &L,
) -> Result<Option<&'bytes [u8]>, TrieError> {
    let borrowed = BorrowedLookup { nodes, bytes: PhantomData };
    proof_nodes_dyn(state_root, key, &borrowed)
}

/// Shared non-generic storage proof verification over `&dyn Lookup`.
// reason: collapses per-Lookup monomorphizations of `proof_nodes` (522 bytes on Cortex-M33) into 1 symbol.
#[inline(never)]
fn proof_nodes_dyn<'bytes>(
    state_root: &[u8; node::HASH_BYTES],
    key: &[u8],
    nodes: &dyn Lookup<'bytes>,
) -> Result<Option<&'bytes [u8]>, TrieError> {
    let key = Nibbles::of_key(key)?;
    if *state_root == node::EMPTY_TRIE_ROOT {
        return Ok(None);
    }
    let mut hint: usize = 0;
    let mut encoded = nodes.lookup_from(state_root, &mut hint)?;
    let mut offset: usize = 0;
    for _ in 0..=key.len() {
        match descend(&key, offset, &node::decode(encoded)?)? {
            Descent::Found(value) => return resolve_value(value, nodes, &mut hint).map(Some),
            Descent::Absent => return Ok(None),
            Descent::Child { handle, offset: next } => {
                encoded = resolve_node_handle(handle, nodes, &mut hint)?;
                offset = next;
            }
        }
    }
    Err(TrieError::Malformed)
}

/// Returns where the descent for `key`, `offset` nibbles in, goes from `node`.
fn descend<'bytes>(
    key: &Nibbles<'_>,
    offset: usize,
    node: &Node<'bytes>,
) -> Result<Descent<'bytes>, TrieError> {
    match *node {
        Node::Empty => Ok(Descent::Absent),
        Node::Leaf { partial, value } => {
            let rest = key.len().checked_sub(offset).ok_or(TrieError::Malformed)?;
            if partial.len() != rest || !key.matches_at(offset, &partial)? {
                return Ok(Descent::Absent);
            }
            Ok(Descent::Found(value))
        }
        Node::NibbledBranch { partial, value, children } => {
            if !key.matches_at(offset, &partial)? {
                return Ok(Descent::Absent);
            }
            let branch_end = offset.checked_add(partial.len()).ok_or(TrieError::Malformed)?;
            if branch_end == key.len() {
                return Ok(match value {
                    Some(found) => Descent::Found(found),
                    None => Descent::Absent,
                });
            }
            let child = children.child(key.at(branch_end)?)?;
            let next = branch_end.checked_add(1).ok_or(TrieError::Malformed)?;
            Ok(match child {
                Some(handle) => Descent::Child { handle, offset: next },
                None => Descent::Absent,
            })
        }
    }
}

/// Returns the bytes of a value, looking a hashed value up among the proof nodes.
fn resolve_value<'bytes, L: Lookup<'bytes> + ?Sized>(
    value: ValuePlan<'bytes>,
    nodes: &L,
    hint: &mut usize,
) -> Result<&'bytes [u8], TrieError> {
    match value {
        ValuePlan::Inline(bytes) => Ok(bytes),
        ValuePlan::Node(hash) => nodes.lookup_from(hash, hint),
    }
}

/// Returns the encoding of a child, looking a hashed child up among the proof nodes.
fn resolve_node_handle<'bytes, L: Lookup<'bytes> + ?Sized>(
    handle: NodeHandle<'bytes>,
    nodes: &L,
    hint: &mut usize,
) -> Result<&'bytes [u8], TrieError> {
    match handle {
        NodeHandle::Inline(bytes) => Ok(bytes),
        NodeHandle::Hash(hash) => nodes.lookup_from(hash, hint),
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use super::*;

    /// Returns `prefix` followed by `suffix`.
    fn joined(prefix: &[u8], suffix: &[u8]) -> Vec<u8> {
        let mut output = Vec::from(prefix);
        output.extend_from_slice(suffix);
        output
    }

    #[test]
    fn storage_proof_descent_includes_the_terminal_node() {
        let leaf = [0x40_u8, 0x04, b'x'];
        let inner_branch = joined(&[0x80, 0x01, 0x00, 0x0C], &leaf);
        let root = joined(&[0x80, 0x01, 0x00, 0x1C], &inner_branch);
        let nodes: [&[u8]; 1] = [&root];
        assert_eq!(proof_nodes(&node::hash(&root), &[0x00], &nodes[..]), Ok(Some(&b"x"[..])));
    }

    #[test]
    fn truncated_non_inclusion_proof_fails_instead_of_returning_absent() {
        let leaf = [0x40_u8, 0x04, b'x'];
        let root = joined(&[0x80, 0x01, 0x00, 0x80], &node::hash(&leaf));
        let truncated: [&[u8]; 1] = [&root];
        let root_hash = node::hash(&root);
        assert_eq!(
            proof_nodes(&root_hash, &[0x00], &truncated[..]),
            Err(TrieError::ProofNodeMissing)
        );

        let absent_root = [0x80_u8, 0x02, 0x00, 0x04, 0x00];
        let complete: [&[u8]; 1] = [&absent_root];
        let absent_hash = node::hash(&absent_root);
        assert_eq!(proof_nodes(&absent_hash, &[0x00], &complete[..]), Ok(None));
    }

    #[test]
    fn empty_trie_root_returns_absent_with_no_proof_nodes() {
        let empty: [&[u8]; 0] = [];
        assert_eq!(proof_nodes(&node::EMPTY_TRIE_ROOT, b"any_key", &empty[..]), Ok(None));
        assert_eq!(proof_nodes(&node::EMPTY_TRIE_ROOT, &[], &empty[..]), Ok(None));
    }
}
