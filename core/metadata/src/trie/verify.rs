//! Reading one key's value from a storage proof: the descent from the state root through the
//! proof nodes.

use core::marker::PhantomData;

use crate::trie::nibble::KeyNibbles;
use crate::trie::node::{self, Node, NodeHandle, ValuePlan};
use crate::trie::{self, BatchError, Lookup, StorageKeys, TrieError};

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
    proof_nodes_dyn(state_root, &KeyNibbles::of_key(key)?, &borrowed)
}

// laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
/// Resolves the 32-byte root of the default child trie `child_storage_key` from `nodes`.
///
/// Looks up `:child_storage:default:` concatenated with `child_storage_key` without allocating.
/// Returns `Ok(None)` when the child trie is absent and `Err(TrieError::Malformed)` when the
/// authenticated value is not 32 bytes.
pub fn child_root<'bytes, L: Lookup<'bytes> + ?Sized>(
    state_root: &[u8; node::HASH_BYTES],
    child_storage_key: &[u8],
    nodes: &L,
) -> Result<Option<[u8; node::HASH_BYTES]>, TrieError> {
    let borrowed = BorrowedLookup { nodes, bytes: PhantomData };
    child_root_dyn(state_root, child_storage_key, &borrowed)
}

// laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
/// Reads the value of `key` inside the default child trie `child_storage_key` from `nodes`
/// against `state_root`: `Some` with the authenticated value, `None` when either the child trie
/// or `key` is absent.
pub fn child_proof_nodes<'bytes, L: Lookup<'bytes> + ?Sized>(
    state_root: &[u8; node::HASH_BYTES],
    child_storage_key: &[u8],
    key: &[u8],
    nodes: &L,
) -> Result<Option<&'bytes [u8]>, TrieError> {
    let borrowed = BorrowedLookup { nodes, bytes: PhantomData };
    let Some(root) = child_root_dyn(state_root, child_storage_key, &borrowed)? else {
        return Ok(None);
    };
    proof_nodes_dyn(&root, &KeyNibbles::of_key(key)?, &borrowed)
}

// laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
/// Reads the values of every key in `keys` from `nodes` against `state_root` into `output`.
///
/// Clears `output` to `None` on proof error and leaves `output` untouched on length mismatch.
pub fn proof_nodes_many<
    'keys,
    'bytes,
    K: StorageKeys<'keys> + ?Sized,
    L: Lookup<'bytes> + ?Sized,
>(
    state_root: &[u8; node::HASH_BYTES],
    keys: &K,
    nodes: &L,
    output: &mut [Option<&'bytes [u8]>],
) -> Result<(), BatchError> {
    let count = keys.count();
    if output.len() != count {
        return Err(BatchError::OutputLengthMismatch);
    }
    let borrowed = BorrowedLookup { nodes, bytes: PhantomData };
    for (index, slot) in output.iter_mut().enumerate() {
        let verified = match keys.key(index) {
            Ok(key) => match KeyNibbles::of_key(key) {
                Ok(nibbles) => proof_nodes_dyn(state_root, &nibbles, &borrowed),
                Err(failure) => Err(failure),
            },
            Err(failure) => Err(failure),
        };
        match verified {
            Ok(value) => *slot = value,
            Err(failure) => {
                output.fill(None);
                return Err(BatchError::Trie(failure));
            }
        }
    }
    Ok(())
}

// laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
/// Resolves the default child trie `child_storage_key` once and reads every key in `keys`.
///
/// Returns `Ok(false)` (filling `output` with `None`) when the child trie itself is absent, and
/// `Ok(true)` when the child trie exists and every key verified.
pub fn child_proof_nodes_many<
    'keys,
    'bytes,
    K: StorageKeys<'keys> + ?Sized,
    L: Lookup<'bytes> + ?Sized,
>(
    state_root: &[u8; node::HASH_BYTES],
    child_storage_key: &[u8],
    keys: &K,
    nodes: &L,
    output: &mut [Option<&'bytes [u8]>],
) -> Result<bool, BatchError> {
    if output.len() != keys.count() {
        return Err(BatchError::OutputLengthMismatch);
    }
    let borrowed = BorrowedLookup { nodes, bytes: PhantomData };
    let Some(root) = child_root_dyn(state_root, child_storage_key, &borrowed)? else {
        output.fill(None);
        return Ok(false);
    };
    proof_nodes_many(&root, keys, nodes, output)?;
    Ok(true)
}

/// Resolves a default child-trie root over `&dyn Lookup`.
fn child_root_dyn(
    state_root: &[u8; node::HASH_BYTES],
    child_storage_key: &[u8],
    nodes: &dyn Lookup<'_>,
) -> Result<Option<[u8; node::HASH_BYTES]>, TrieError> {
    let key = KeyNibbles::of_prefixed(trie::DEFAULT_CHILD_STORAGE_KEY_PREFIX, child_storage_key)?;
    let Some(raw_root) = proof_nodes_dyn(state_root, &key, nodes)? else { return Ok(None) };
    let root = <[u8; node::HASH_BYTES]>::try_from(raw_root).map_err(|_err| TrieError::Malformed)?;
    Ok(Some(root))
}

/// Shared non-generic storage proof verification over `&dyn Lookup`.
// reason: collapses per-Lookup monomorphizations of `proof_nodes` (522 bytes on Cortex-M33) into 1 symbol.
#[inline(never)]
fn proof_nodes_dyn<'bytes>(
    state_root: &[u8; node::HASH_BYTES],
    key: &KeyNibbles<'_>,
    nodes: &dyn Lookup<'bytes>,
) -> Result<Option<&'bytes [u8]>, TrieError> {
    if *state_root == node::EMPTY_TRIE_ROOT {
        return Ok(None);
    }
    let mut hint: usize = 0;
    let mut encoded = nodes.lookup_from(state_root, &mut hint)?;
    let mut offset: usize = 0;
    for _ in 0..=key.len() {
        match descend(key, offset, &node::decode(encoded)?)? {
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
    key: &KeyNibbles<'_>,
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
        assert_eq!(child_root(&node::EMPTY_TRIE_ROOT, b"child", &empty[..]), Ok(None));
    }

    /// Encodes a `LayoutV1` inline leaf node for `key` (even nibbles) and `value` (`<= 63` bytes).
    fn encode_inline_leaf(key: &[u8], value: &[u8]) -> Vec<u8> {
        let nibbles = key.len() * 2;
        let mut encoded = Vec::new();
        if nibbles < 63 {
            encoded.push(0x40 | u8::try_from(nibbles).unwrap());
        } else {
            encoded.push(0x40 | 63);
            let mut remaining = nibbles - 63;
            while remaining >= 255 {
                encoded.push(255);
                remaining -= 255;
            }
            encoded.push(u8::try_from(remaining).unwrap());
        }
        encoded.extend_from_slice(key);
        encoded.push(u8::try_from(value.len() << 2_u32).unwrap());
        encoded.extend_from_slice(value);
        encoded
    }

    #[test]
    fn child_trie_and_multi_key_proofs_verify_and_reject_malformed_roots() {
        // Child trie holding two keys under one root branch: `[0x00] -> b"v0"` and `[0x10] -> b"v1"`.
        let child_leaf_0 = [0x41_u8, 0x00, 0x08, b'v', b'0'];
        let child_leaf_1 = [0x41_u8, 0x00, 0x08, b'v', b'1'];
        let mut child_root_node = Vec::from([0x80_u8, 0x03, 0x00]);
        child_root_node.push(u8::try_from(child_leaf_0.len() << 2_u32).unwrap());
        child_root_node.extend_from_slice(&child_leaf_0);
        child_root_node.push(u8::try_from(child_leaf_1.len() << 2_u32).unwrap());
        child_root_node.extend_from_slice(&child_leaf_1);
        let child_trie_root = node::hash(&child_root_node);

        // Main trie leaf whose key is `:child_storage:default:sub` (straddling prefix and suffix!).
        let child_key = b"sub";
        let full_key = joined(trie::DEFAULT_CHILD_STORAGE_KEY_PREFIX, child_key);
        let main_leaf = encode_inline_leaf(&full_key, &child_trie_root);
        let main_root = node::hash(&main_leaf);

        let all_nodes: [&[u8]; 2] = [&main_leaf, &child_root_node];
        let mut workspace = alloc::vec![0_u8; trie::index_workspace_len(all_nodes.len()).unwrap()];
        let index = trie::ProofIndex::try_new(&all_nodes[..], &mut workspace).unwrap();

        assert_eq!(child_root(&main_root, child_key, &index), Ok(Some(child_trie_root)));
        assert_eq!(child_root(&main_root, b"other", &index), Ok(None));
        assert_eq!(child_proof_nodes(&main_root, child_key, &[0x00], &index), Ok(Some(&b"v0"[..])));
        assert_eq!(child_proof_nodes(&main_root, child_key, &[0x10], &index), Ok(Some(&b"v1"[..])));
        assert_eq!(child_proof_nodes(&main_root, child_key, &[0x20], &index), Ok(None));
        assert_eq!(child_proof_nodes(&main_root, b"other", &[0x00], &index), Ok(None));

        let keys: [&[u8]; 3] = [&[0x00], &[0x20], &[0x10]];
        let mut results: [Option<&[u8]>; 3] = [None; 3];
        assert_eq!(
            child_proof_nodes_many(&main_root, child_key, &keys[..], &index, &mut results),
            Ok(true)
        );
        assert_eq!(results, [Some(&b"v0"[..]), None, Some(&b"v1"[..])]);

        // Absent child trie clears output and returns Ok(false).
        assert_eq!(
            child_proof_nodes_many(&main_root, b"absent", &keys[..], &index, &mut results),
            Ok(false)
        );
        assert_eq!(results, [None, None, None]);

        // Length mismatch leaves output untouched.
        let mut short_out: [Option<&[u8]>; 2] = [Some(b"keep"), None];
        assert_eq!(
            proof_nodes_many(&child_trie_root, &keys[..], &index, &mut short_out),
            Err(BatchError::OutputLengthMismatch)
        );
        assert_eq!(short_out, [Some(&b"keep"[..]), None]);

        // Direct multi-key lookup over child root.
        assert_eq!(proof_nodes_many(&child_trie_root, &keys[..], &index, &mut results), Ok(()));
        assert_eq!(results, [Some(&b"v0"[..]), None, Some(&b"v1"[..])]);

        // Non-32-byte child root value is rejected as Malformed.
        let bad_main = encode_inline_leaf(&full_key, &[0xAA_u8; 31]);
        let bad_nodes: [&[u8]; 1] = [&bad_main];
        assert_eq!(
            child_root(&node::hash(&bad_main), child_key, &bad_nodes[..]),
            Err(TrieError::Malformed)
        );
    }
}
