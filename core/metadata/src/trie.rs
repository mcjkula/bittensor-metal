//! Storage read proofs of a base-16 Patricia trie, layout V1 (`LayoutV1`).
//!
//! A node is hashed with BLAKE2b-256; a child shorter than a hash is stored inline and a longer
//! one by the hash of its encoding. Verification reads the value of one key from the proof nodes
//! against a state root: it builds no trie and changes nothing.

use core::error::Error;
use core::fmt;
use core::marker::PhantomData;

pub mod nibble;
pub mod node;
pub mod verify;

/// Workspace bytes per indexed node: one 32-byte hash.
const INDEX_ENTRY_BYTES: usize = node::HASH_BYTES;

/// The alignment of a hash index in a workspace.
pub const INDEX_ALIGNMENT: usize = align_of::<[u8; node::HASH_BYTES]>();

/// Substrate default child-storage key prefix (`:child_storage:default:`).
pub const DEFAULT_CHILD_STORAGE_KEY_PREFIX: &[u8] = b":child_storage:default:";

/// Why a storage proof does not verify.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrieError {
    /// A proof node is not readable as bytes.
    InvalidProofNodeLengths,
    /// A proof node is not a `LayoutV1` node.
    Malformed,
    /// A nibble count overflows a `usize`.
    Overflow,
    /// A node or value the descent reaches is not among the proof nodes.
    ProofNodeMissing,
}

impl fmt::Display for TrieError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidProofNodeLengths => "proof node is not readable as bytes",
            Self::Malformed => "trie proof node is malformed",
            Self::Overflow => "trie nibble count overflows",
            Self::ProofNodeMissing => "trie proof node is missing",
        })
    }
}

impl Error for TrieError {}

/// Why a proof index cannot be built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexError {
    /// The workspace is smaller than [`index_workspace_len`].
    InsufficientWorkspace,
    /// A proof node is not readable as bytes.
    InvalidProofNodeLengths,
    /// The workspace size overflows a `usize`.
    Overflow,
}

impl fmt::Display for IndexError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InsufficientWorkspace => "proof index workspace is too small",
            Self::InvalidProofNodeLengths => "proof node is not readable as bytes",
            Self::Overflow => "proof index workspace size overflows",
        })
    }
}

impl Error for IndexError {}

/// Why a multi-key storage proof verification fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatchError {
    /// The output slice length does not match the number of keys.
    OutputLengthMismatch,
    /// Proof verification failed for the root or one of the keys.
    Trie(TrieError),
}

impl From<TrieError> for BatchError {
    fn from(source: TrieError) -> Self {
        Self::Trie(source)
    }
}

impl fmt::Display for BatchError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::OutputLengthMismatch => {
                f.write_str("output slice length does not match key count")
            }
            Self::Trie(source) => source.fmt(f),
        }
    }
}

impl Error for BatchError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::OutputLengthMismatch => None,
            Self::Trie(source) => Some(source),
        }
    }
}

/// Storage keys to verify in one batch against a trie proof.
pub trait StorageKeys<'keys> {
    /// Returns the number of keys.
    fn count(&self) -> usize;

    /// Returns the key at `index`.
    fn key(&self, index: usize) -> Result<&'keys [u8], TrieError>;
}

impl<'keys> StorageKeys<'keys> for [&'keys [u8]] {
    fn count(&self) -> usize {
        self.len()
    }

    fn key(&self, index: usize) -> Result<&'keys [u8], TrieError> {
        self.get(index).copied().ok_or(TrieError::InvalidProofNodeLengths)
    }
}

/// The encoded nodes of a storage proof, in any order.
pub trait ProofNodes<'bytes> {
    /// Returns the number of nodes.
    fn count(&self) -> usize;

    /// Returns the node at `index`.
    fn node(&self, index: usize) -> Result<&'bytes [u8], TrieError>;
}

/// Finds a proof node by its hash.
pub trait Lookup<'bytes> {
    /// Returns the node whose hash is `expected`.
    fn lookup(&self, expected: &[u8; node::HASH_BYTES]) -> Result<&'bytes [u8], TrieError>;

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Returns the node whose hash is `expected`, scanning cyclically from `*hint` and updating
    /// `*hint` to the next slot after a match.
    fn lookup_from(
        &self,
        expected: &[u8; node::HASH_BYTES],
        hint: &mut usize,
    ) -> Result<&'bytes [u8], TrieError> {
        let _: &mut usize = hint;
        self.lookup(expected)
    }
}

/// Proof nodes with their hashes computed once, for proofs read more than once.
#[derive(Debug)]
pub struct ProofIndex<'nodes, 'bytes, N: ?Sized> {
    /// The proof nodes.
    nodes: &'nodes N,
    /// The hash of each node, at the node's position.
    hashes: &'nodes [[u8; node::HASH_BYTES]],
    /// Ties the index to the lifetime of the node bytes.
    bytes: PhantomData<&'bytes [u8]>,
}

impl<'bytes> ProofNodes<'bytes> for [&'bytes [u8]] {
    fn count(&self) -> usize {
        self.len()
    }

    fn node(&self, index: usize) -> Result<&'bytes [u8], TrieError> {
        self.get(index).copied().ok_or(TrieError::InvalidProofNodeLengths)
    }
}

impl<'bytes> Lookup<'bytes> for [&'bytes [u8]] {
    // laws: unverified -- hashes bytes via foreign bittensor_crypto BLAKE2b-256 function
    fn lookup(&self, expected: &[u8; node::HASH_BYTES]) -> Result<&'bytes [u8], TrieError> {
        scan(self, expected)
    }

    // laws: unverified -- hashes bytes via foreign bittensor_crypto BLAKE2b-256 function
    fn lookup_from(
        &self,
        expected: &[u8; node::HASH_BYTES],
        hint: &mut usize,
    ) -> Result<&'bytes [u8], TrieError> {
        scan_from(self, expected, hint)
    }
}

impl<'nodes, 'bytes, N: ProofNodes<'bytes> + ?Sized> ProofIndex<'nodes, 'bytes, N> {
    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Hashes every node of `nodes` into `workspace`.
    pub fn try_new(nodes: &'nodes N, workspace: &'nodes mut [u8]) -> Result<Self, IndexError> {
        let count = nodes.count();
        let required = index_workspace_len(count).ok_or(IndexError::Overflow)?;
        let Some(workspace) = workspace.get_mut(..required) else {
            return Err(IndexError::InsufficientWorkspace);
        };
        let (hashes, _) = workspace.as_chunks_mut::<{ node::HASH_BYTES }>();
        for (index, hash) in hashes.iter_mut().enumerate() {
            let Ok(encoded) = nodes.node(index) else {
                return Err(IndexError::InvalidProofNodeLengths);
            };
            node::hash_into(encoded, hash);
        }
        Ok(Self { nodes, hashes, bytes: PhantomData })
    }
}

impl<'bytes, N: ProofNodes<'bytes> + ?Sized> Lookup<'bytes> for ProofIndex<'_, 'bytes, N> {
    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    fn lookup(&self, expected: &[u8; node::HASH_BYTES]) -> Result<&'bytes [u8], TrieError> {
        let mut hint: usize = 0;
        self.lookup_from(expected, &mut hint)
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    fn lookup_from(
        &self,
        expected: &[u8; node::HASH_BYTES],
        hint: &mut usize,
    ) -> Result<&'bytes [u8], TrieError> {
        let count = self.hashes.len();
        let start = if *hint < count { *hint } else { 0 };
        let (head, tail) =
            self.hashes.split_at_checked(start).ok_or(TrieError::ProofNodeMissing)?;
        let found = match tail.iter().position(|hash| hash == expected) {
            Some(offset) => Some(start.saturating_add(offset)),
            None => head.iter().position(|hash| hash == expected),
        };
        let Some(index) = found else { return Err(TrieError::ProofNodeMissing) };
        let next = index.saturating_add(1);
        *hint = if next < count { next } else { 0 };
        self.nodes.node(index)
    }
}

// laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
/// Returns the node of `nodes` whose hash is `expected`, hashing each in turn.
pub fn scan<'bytes, N: ProofNodes<'bytes> + ?Sized>(
    nodes: &N,
    expected: &[u8; node::HASH_BYTES],
) -> Result<&'bytes [u8], TrieError> {
    let mut hint: usize = 0;
    scan_from(nodes, expected, &mut hint)
}

// laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
/// Returns the node of `nodes` whose hash is `expected`, scanning cyclically from `*hint` and
/// advancing `*hint` past the matched index.
pub fn scan_from<'bytes, N: ProofNodes<'bytes> + ?Sized>(
    nodes: &N,
    expected: &[u8; node::HASH_BYTES],
    hint: &mut usize,
) -> Result<&'bytes [u8], TrieError> {
    let count = nodes.count();
    if count == 0 {
        return Err(TrieError::ProofNodeMissing);
    }
    let start = if *hint < count { *hint } else { 0 };
    for index in (start..count).chain(0..start) {
        let encoded = nodes.node(index)?;
        if node::hash(encoded) == *expected {
            let next = index.saturating_add(1);
            *hint = if next < count { next } else { 0 };
            return Ok(encoded);
        }
    }
    Err(TrieError::ProofNodeMissing)
}

/// Returns the workspace bytes [`ProofIndex::try_new`] needs for `count` nodes, or `None` when the
/// size overflows a `usize`.
#[must_use]
pub const fn index_workspace_len(count: usize) -> Option<usize> {
    count.checked_mul(INDEX_ENTRY_BYTES)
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
    fn a_proof_index_needs_one_hash_per_node_and_finds_the_same_values() {
        let leaf = [0x41_u8, 0x00, 0x04, b'x'];
        let root = joined(&[0x80, 0x01, 0x00, 0x80], &node::hash(&leaf));
        let nodes: [&[u8]; 2] = [&root, &leaf];
        let required = 2 * node::HASH_BYTES;
        assert_eq!(index_workspace_len(2), Some(required));
        assert_eq!(index_workspace_len(usize::MAX), None);
        let mut short = alloc::vec![0_u8; required - 1];
        let refused = ProofIndex::try_new(&nodes[..], &mut short).unwrap_err();
        assert_eq!(refused, IndexError::InsufficientWorkspace);
        let mut workspace = alloc::vec![0_u8; required];
        let index = ProofIndex::try_new(&nodes[..], &mut workspace).unwrap();
        let root_hash = node::hash(&root);
        assert_eq!(verify::proof_nodes(&root_hash, &[0x00], &index), Ok(Some(&b"x"[..])));
        assert_eq!(verify::proof_nodes(&root_hash, &[0x10], &index), Ok(None));
        assert_eq!(
            verify::proof_nodes(&[0_u8; 32], &[0x00], &index),
            Err(TrieError::ProofNodeMissing)
        );
    }
}
