//! A plain storage value of the runtime, read from a storage proof against a state root.

use core::error::Error;
use core::fmt;

use bittensor_metadata::storage;
use bittensor_metadata::trie::{Lookup, TrieError, node, verify};

/// Why a storage value cannot be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LookupError {
    /// The proof shows the value absent.
    Absent,
    /// The proof does not verify against the state root.
    Proof(TrieError),
}

impl From<TrieError> for LookupError {
    // laws: unverified -- wraps foreign bittensor_metadata trie error type
    fn from(source: TrieError) -> Self {
        Self::Proof(source)
    }
}

impl fmt::Display for LookupError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::Absent => "storage value is absent from the state proof",
            Self::Proof(_) => "storage proof verification failed",
        })
    }
}

impl Error for LookupError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Absent => None,
            Self::Proof(source) => Some(source),
        }
    }
}

// laws: unverified -- computes hashed storage prefix via foreign bittensor_metadata
/// Returns the key of the plain storage value `entry` of the pallet `pallet`: the hashed pallet
/// prefix and the hashed entry name.
#[must_use]
pub const fn hashed_key(pallet: &[u8], entry: &[u8]) -> [u8; storage::PREFIX_BYTES] {
    storage::hashed_key_prefix(pallet, entry)
}

// laws: unverified -- verifies trie proof via generic unsized Lookup parameter
/// Returns the encoded value at `key` that the proof `nodes` holds under `state_root`.
pub fn lookup<'bytes, L: Lookup<'bytes> + ?Sized>(
    state_root: &[u8; node::HASH_BYTES],
    key: &[u8; storage::PREFIX_BYTES],
    nodes: &L,
) -> Result<&'bytes [u8], LookupError> {
    match verify::proof_nodes(state_root, key, nodes) {
        Ok(Some(value)) => Ok(value),
        Ok(None) => Err(LookupError::Absent),
        Err(failure) => Err(LookupError::Proof(failure)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `twox_128("System") ++ twox_128("LastRuntimeUpgrade")`, as Substrate documents it.
    const LAST_RUNTIME_UPGRADE: [u8; storage::PREFIX_BYTES] = [
        0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58, 0xCE,
        0xF7, 0xF9, 0xCC, 0xE9, 0xC8, 0x88, 0x46, 0x9B, 0xB1, 0xA0, 0xDC, 0xEA, 0xA1, 0x29, 0x67,
        0x2E, 0xF8,
    ];

    #[test]
    fn the_last_runtime_upgrade_key_is_substrates() {
        assert_eq!(hashed_key(b"System", b"LastRuntimeUpgrade"), LAST_RUNTIME_UPGRADE);
    }

    #[test]
    fn an_empty_proof_misses_the_root() {
        let nodes: [&[u8]; 0] = [];
        let found = lookup(&[0; node::HASH_BYTES], &LAST_RUNTIME_UPGRADE, nodes.as_slice());
        assert_eq!(found, Err(LookupError::Proof(TrieError::ProofNodeMissing)));
    }
}
