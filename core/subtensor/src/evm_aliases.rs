//! State-binding contract for `HashedAccounts::EvmAliases`: storage-key encoding, decoded value
//! validation, legacy versus alias EVM account resolution, and state-proof verification.
//!
//! Keeps `core/evm` independent of Subtensor storage policy: `evm::h160::to_account_id` retains
//! the pure Frontier `blake2_256(b"evm:" || address)` mapping, while this module resolves whether
//! an EVM `H160` address is permanently bound in `HashedAccounts::EvmAliases` against a caller's
//! state root.

use core::error::Error;
use core::fmt;

use bittensor_crypto::hash;
use bittensor_metadata::storage;
use bittensor_metadata::trie::{Lookup, TrieError, node, verify};

/// Bytes of an EVM `H160` address.
pub const ADDRESS_BYTES: usize = 20;

/// Bytes of a Substrate `AccountId32`.
pub const ACCOUNT_ID_BYTES: usize = hash::BLAKE2_256_BYTES;

/// Bytes of a `HashedAccounts::EvmAliases` storage key: the 32-byte pallet and entry prefix,
/// the 16-byte `Blake2_128` digest of the address, and the 20-byte address.
pub const STORAGE_KEY_BYTES: usize = storage::PREFIX_BYTES + hash::BLAKE2_128_BYTES + ADDRESS_BYTES;

/// The pallet name of the alias storage map.
const PALLET_NAME: &[u8] = b"HashedAccounts";

/// The storage entry name of the alias storage map.
const ENTRY_NAME: &[u8] = b"EvmAliases";

/// The Frontier prefix hashed ahead of an unprotected EVM address.
const LEGACY_PREFIX: [u8; 4] = *b"evm:";

/// Bytes of the legacy Frontier preimage: `b"evm:"` and the 20-byte address.
const LEGACY_PREIMAGE_BYTES: usize = LEGACY_PREFIX.len() + ADDRESS_BYTES;

/// The hashed pallet and entry prefix of `HashedAccounts::EvmAliases`.
static EVM_ALIASES_PREFIX: [u8; storage::PREFIX_BYTES] =
    storage::hashed_key_prefix(PALLET_NAME, ENTRY_NAME);

/// Why a `HashedAccounts::EvmAliases` entry or proof fails validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AliasError {
    /// The decoded owner's first 20 bytes do not match the queried EVM address.
    AliasMismatch,
    /// The encoded storage value is not a 32-byte `AccountId32`.
    InvalidValue,
    /// The storage proof does not verify against the state root.
    Proof(TrieError),
    /// The EVM address is all zeros, which Subtensor forbids for alias bindings.
    ZeroAddress,
}

impl From<TrieError> for AliasError {
    // laws: unverified -- wraps foreign bittensor_metadata trie error type
    fn from(source: TrieError) -> Self {
        Self::Proof(source)
    }
}

impl fmt::Display for AliasError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::AliasMismatch => "decoded account prefix does not match the EVM address",
            Self::InvalidValue => "encoded alias storage value is not a 32-byte account",
            Self::Proof(_) => "alias storage proof verification failed",
            Self::ZeroAddress => "all-zero EVM address cannot bind an alias",
        })
    }
}

impl Error for AliasError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Proof(source) => Some(source),
            Self::AliasMismatch | Self::InvalidValue | Self::ZeroAddress => None,
        }
    }
}

/// How an EVM `H160` address resolves to a native `AccountId32` under
/// `HashedAccounts::EvmAliases`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EvmAccountBinding {
    /// Permanently bound in `HashedAccounts::EvmAliases` to this full 32-byte native account;
    /// legacy Ethereum ECDSA authorization is disabled and native origin checks require an exact
    /// 32-byte match.
    Bound([u8; ACCOUNT_ID_BYTES]),
    /// Absent from `HashedAccounts::EvmAliases`; resolves to the legacy Frontier
    /// `blake2_256(b"evm:" || address)` backing account and permits legacy Ethereum ECDSA
    /// authorization.
    Legacy([u8; ACCOUNT_ID_BYTES]),
}

impl EvmAccountBinding {
    /// Returns the active native balance account for this EVM address.
    #[must_use]
    pub const fn account_id(&self) -> &[u8; ACCOUNT_ID_BYTES] {
        match self {
            Self::Bound(owner) | Self::Legacy(owner) => owner,
        }
    }

    /// Returns whether legacy Ethereum ECDSA authorization is permitted for this EVM address.
    #[must_use]
    pub const fn is_ethereum_authority_allowed(&self) -> bool {
        match self {
            Self::Bound(_) => false,
            Self::Legacy(_) => true,
        }
    }

    /// Returns whether native origin `who` is authorized to act as `address` under Subtensor's
    /// `EnsureAddressTruncatedNonZero` rule.
    #[must_use]
    pub fn authorizes_native_origin(
        &self,
        address: &[u8; ADDRESS_BYTES],
        who: &[u8; ACCOUNT_ID_BYTES],
    ) -> bool {
        if is_zero_address(address) || evm_alias(who) != *address {
            return false;
        }
        match self {
            Self::Bound(owner) => who == owner,
            Self::Legacy(_) => true,
        }
    }
}

/// Returns whether `address` is the all-zero `H160` address.
#[must_use]
pub const fn is_zero_address(address: &[u8; ADDRESS_BYTES]) -> bool {
    let &[b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, b17, b18, b19] =
        address;
    (b0 | b1
        | b2
        | b3
        | b4
        | b5
        | b6
        | b7
        | b8
        | b9
        | b10
        | b11
        | b12
        | b13
        | b14
        | b15
        | b16
        | b17
        | b18
        | b19)
        == 0
}

/// Returns the truncated 20-byte EVM alias of `account`: its first 20 bytes.
#[must_use]
pub const fn evm_alias(account: &[u8; ACCOUNT_ID_BYTES]) -> [u8; ADDRESS_BYTES] {
    let &[
        b0,
        b1,
        b2,
        b3,
        b4,
        b5,
        b6,
        b7,
        b8,
        b9,
        b10,
        b11,
        b12,
        b13,
        b14,
        b15,
        b16,
        b17,
        b18,
        b19,
        ..,
    ] = account;
    [b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, b17, b18, b19]
}

/// Returns the truncated 20-byte EVM alias of `account`, rejecting an all-zero alias.
pub const fn try_evm_alias(
    account: &[u8; ACCOUNT_ID_BYTES],
) -> Result<[u8; ADDRESS_BYTES], AliasError> {
    let alias = evm_alias(account);
    if is_zero_address(&alias) {
        return Err(AliasError::ZeroAddress);
    }
    Ok(alias)
}

// laws: unverified -- hashes Frontier preimage through foreign bittensor_crypto BLAKE2b
/// Returns the legacy Frontier backing account of `address`: `blake2_256(b"evm:" || address)`.
#[must_use]
pub fn legacy_account_id(address: &[u8; ADDRESS_BYTES]) -> [u8; ACCOUNT_ID_BYTES] {
    let mut preimage = [0_u8; LEGACY_PREIMAGE_BYTES];
    // reason: `LEGACY_PREFIX` (4 B) and `address` (20 B) sum to `LEGACY_PREIMAGE_BYTES` (24 B).
    for (slot, byte) in preimage.iter_mut().zip(LEGACY_PREFIX.iter().chain(address)) {
        *slot = *byte;
    }
    let mut digest = [0_u8; ACCOUNT_ID_BYTES];
    hash::blake2_256_public(&preimage, &mut digest);
    digest
}

// laws: unverified -- hashes storage key through foreign bittensor_crypto BLAKE2b
/// Returns the 68-byte `Blake2_128Concat` storage key for `HashedAccounts::EvmAliases(address)`.
#[must_use]
pub fn storage_key(address: &[u8; ADDRESS_BYTES]) -> [u8; STORAGE_KEY_BYTES] {
    let mut key = [0_u8; STORAGE_KEY_BYTES];
    let mut digest = [0_u8; hash::BLAKE2_128_BYTES];
    hash::blake2_128_public(address, &mut digest);
    // reason: `EVM_ALIASES_PREFIX` (32 B), `digest` (16 B), and `address` (20 B) sum to
    // `STORAGE_KEY_BYTES` (68 B).
    for (slot, byte) in key.iter_mut().zip(EVM_ALIASES_PREFIX.iter().chain(&digest).chain(address))
    {
        *slot = *byte;
    }
    key
}

/// Validates a decoded `HashedAccounts::EvmAliases` value for `address`, requiring a non-zero
/// address, an exact 32-byte `AccountId32`, and a matching 20-byte prefix.
pub const fn decode_owner(
    address: &[u8; ADDRESS_BYTES],
    encoded: &[u8],
) -> Result<[u8; ACCOUNT_ID_BYTES], AliasError> {
    if is_zero_address(address) {
        return Err(AliasError::ZeroAddress);
    }
    let &[
        b0,
        b1,
        b2,
        b3,
        b4,
        b5,
        b6,
        b7,
        b8,
        b9,
        b10,
        b11,
        b12,
        b13,
        b14,
        b15,
        b16,
        b17,
        b18,
        b19,
        b20,
        b21,
        b22,
        b23,
        b24,
        b25,
        b26,
        b27,
        b28,
        b29,
        b30,
        b31,
    ] = encoded
    else {
        return Err(AliasError::InvalidValue);
    };
    let owner = [
        b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15, b16, b17, b18, b19,
        b20, b21, b22, b23, b24, b25, b26, b27, b28, b29, b30, b31,
    ];
    let &[a0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19] =
        address;
    let diff = (b0 ^ a0)
        | (b1 ^ a1)
        | (b2 ^ a2)
        | (b3 ^ a3)
        | (b4 ^ a4)
        | (b5 ^ a5)
        | (b6 ^ a6)
        | (b7 ^ a7)
        | (b8 ^ a8)
        | (b9 ^ a9)
        | (b10 ^ a10)
        | (b11 ^ a11)
        | (b12 ^ a12)
        | (b13 ^ a13)
        | (b14 ^ a14)
        | (b15 ^ a15)
        | (b16 ^ a16)
        | (b17 ^ a17)
        | (b18 ^ a18)
        | (b19 ^ a19);
    if diff != 0 {
        return Err(AliasError::AliasMismatch);
    }
    Ok(owner)
}

// laws: unverified -- resolves absent alias via foreign bittensor_crypto legacy hash
/// Resolves `address` from an optional raw `HashedAccounts::EvmAliases` storage value.
pub fn resolve_from_storage(
    address: &[u8; ADDRESS_BYTES],
    encoded: Option<&[u8]>,
) -> Result<EvmAccountBinding, AliasError> {
    match encoded {
        Some(bytes) => Ok(EvmAccountBinding::Bound(decode_owner(address, bytes)?)),
        None => Ok(EvmAccountBinding::Legacy(legacy_account_id(address))),
    }
}

// laws: unverified -- verifies trie proof via generic unsized Lookup parameter
/// Verifies a storage proof of `HashedAccounts::EvmAliases(address)` against `state_root` and
/// returns whether `address` is permanently bound or uses the legacy Frontier mapping.
pub fn verify_binding<'bytes, L: Lookup<'bytes> + ?Sized>(
    state_root: &[u8; node::HASH_BYTES],
    address: &[u8; ADDRESS_BYTES],
    nodes: &L,
) -> Result<EvmAccountBinding, AliasError> {
    let key = storage_key(address);
    let encoded = verify::proof_nodes(state_root, &key, nodes).map_err(AliasError::Proof)?;
    resolve_from_storage(address, encoded)
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use bittensor_scale::compact;

    use super::*;

    /// Leaf header byte for a `LayoutV1` inline leaf whose nibble count exceeds 62.
    const LEAF_LONG_HEADER: u8 = 0x7F;

    /// Remaining nibble count above 63 for a 68-byte (`136`-nibble) storage key.
    const KEY_EXTRA_NIBBLES: u8 = 73;

    /// Encodes a single-leaf `LayoutV1` trie node holding `key` and inline `value`.
    fn encode_inline_leaf(key: &[u8; STORAGE_KEY_BYTES], value: &[u8]) -> Vec<u8> {
        let mut leaf = Vec::with_capacity(2 + STORAGE_KEY_BYTES + 1 + value.len());
        leaf.push(LEAF_LONG_HEADER);
        leaf.push(KEY_EXTRA_NIBBLES);
        leaf.extend_from_slice(key);
        let mut len_buf = [0_u8; compact::MAX_ENCODED_BYTES];
        let len_bytes =
            compact::encode_into(u128::try_from(value.len()).unwrap(), &mut len_buf).unwrap();
        leaf.extend_from_slice(&len_buf[..len_bytes]);
        leaf.extend_from_slice(value);
        leaf
    }

    #[test]
    fn storage_key_matches_twox128_and_blake2_128_concat() {
        let address = [0x11_u8; ADDRESS_BYTES];
        let key = storage_key(&address);
        let mut pallet = [0_u8; hash::TWOX_128_BYTES];
        let mut entry = [0_u8; hash::TWOX_128_BYTES];
        let mut addr_hash = [0_u8; hash::BLAKE2_128_BYTES];
        hash::twox_128(b"HashedAccounts", &mut pallet);
        hash::twox_128(b"EvmAliases", &mut entry);
        hash::blake2_128_public(&address, &mut addr_hash);
        assert_eq!(&key[0..16], &pallet);
        assert_eq!(&key[16..32], &entry);
        assert_eq!(&key[32..48], &addr_hash);
        assert_eq!(&key[48..68], &address);
    }

    #[test]
    fn bound_and_legacy_proofs_resolve_distinct_accounts_and_origin_rules() {
        let owner = [0x11_u8; ACCOUNT_ID_BYTES];
        let address = try_evm_alias(&owner).unwrap();
        let mut sibling_prefix = owner;
        sibling_prefix[31] ^= 1;

        // Present proof: resolves to permanent bound owner, disables Ethereum ECDSA authority,
        // and requires exact 32-byte match for native origin checks.
        let key = storage_key(&address);
        let leaf = encode_inline_leaf(&key, &owner);
        let root = node::hash(&leaf);
        let nodes = [leaf.as_slice()];
        let bound = verify_binding(&root, &address, nodes.as_slice()).unwrap();
        assert_eq!(bound, EvmAccountBinding::Bound(owner));
        assert_eq!(bound.account_id(), &owner);
        assert!(!bound.is_ethereum_authority_allowed());
        assert!(bound.authorizes_native_origin(&address, &owner));
        assert!(!bound.authorizes_native_origin(&address, &sibling_prefix));
        let other_address = [0x99_u8; ADDRESS_BYTES];
        assert!(!bound.authorizes_native_origin(&other_address, &owner));
        assert!(!bound.authorizes_native_origin(&[0_u8; ADDRESS_BYTES], &owner));
        assert_ne!(bound.account_id(), &legacy_account_id(&address));

        // Absent proof (empty trie): falls back to legacy Frontier `blake2_256(b"evm:" || h160)`,
        // allows Ethereum ECDSA authority, and accepts any account matching the 20-byte prefix.
        let empty = [0_u8];
        let empty_root = node::hash(&empty);
        let empty_nodes = [empty.as_slice()];
        let legacy = verify_binding(&empty_root, &address, empty_nodes.as_slice()).unwrap();
        let expected_legacy = legacy_account_id(&address);
        assert_eq!(legacy, EvmAccountBinding::Legacy(expected_legacy));
        assert_eq!(legacy.account_id(), &expected_legacy);
        assert!(legacy.is_ethereum_authority_allowed());
        assert!(legacy.authorizes_native_origin(&address, &owner));
        assert!(legacy.authorizes_native_origin(&address, &sibling_prefix));

        // Zero address is always rejected for alias derivation, decoded binding, and native origin.
        let zero_addr = [0_u8; ADDRESS_BYTES];
        let mut zero_prefix_account = [0_u8; ACCOUNT_ID_BYTES];
        zero_prefix_account[31] = 0x80;
        assert_eq!(try_evm_alias(&zero_prefix_account), Err(AliasError::ZeroAddress));
        assert_eq!(decode_owner(&zero_addr, &zero_prefix_account), Err(AliasError::ZeroAddress));
        assert!(!legacy.authorizes_native_origin(&zero_addr, &zero_prefix_account));
    }

    #[test]
    fn malformed_or_mismatched_alias_entries_and_bad_proofs_fail_closed() {
        let address = [0x22_u8; ADDRESS_BYTES];
        let key = storage_key(&address);

        // Wrong length (31 bytes).
        let short_leaf = encode_inline_leaf(&key, &[0x22_u8; 31]);
        let short_root = node::hash(&short_leaf);
        let short_nodes = [short_leaf.as_slice()];
        assert_eq!(
            verify_binding(&short_root, &address, short_nodes.as_slice()),
            Err(AliasError::InvalidValue)
        );

        // Mismatched 20-byte prefix.
        let wrong_owner = [0x33_u8; ACCOUNT_ID_BYTES];
        let mismatch_leaf = encode_inline_leaf(&key, &wrong_owner);
        let mismatch_root = node::hash(&mismatch_leaf);
        let mismatch_nodes = [mismatch_leaf.as_slice()];
        assert_eq!(
            verify_binding(&mismatch_root, &address, mismatch_nodes.as_slice()),
            Err(AliasError::AliasMismatch)
        );

        // Missing proof root fails with Proof(TrieError::ProofNodeMissing).
        let missing_nodes: [&[u8]; 0] = [];
        assert_eq!(
            verify_binding(&[0_u8; node::HASH_BYTES], &address, missing_nodes.as_slice()),
            Err(AliasError::Proof(TrieError::ProofNodeMissing))
        );
    }
}
