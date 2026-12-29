//! `HashedAccounts` storage-key encoding, record decoding, and state-proof verification for
//! retained signing transactions.
//!
//! Spec: `pallets/hashed-accounts` (`HashedAccounts::Accounts` 74-byte `AccountRecord` and
//! `HashedAccounts::MlDsaAccounts` 138-byte `MlDsaAccountRecord`, both keyed by
//! `Blake2_128Concat(AccountId32)`).

use core::error::Error;
use core::fmt;

use bittensor_crypto::{hash, ss58};
use bittensor_metadata::storage;
use bittensor_metadata::trie::{Lookup, TrieError, node, verify};

use crate::authorization::RotationMode;
use crate::authorization::hashed::{self, DescriptorError};
use crate::authorization::pq_descriptor::{self, PqAuthority, PqDescriptor, PqDescriptorError};

/// Pallet name of the `HashedAccounts` storage maps.
pub const HASHED_ACCOUNTS_PALLET: &[u8] = b"HashedAccounts";

/// Storage entry name of the Hashed v1 rotating account map.
pub const ACCOUNTS_ENTRY: &[u8] = b"Accounts";

/// Storage entry name of the rotating post-quantum account map (ML-DSA-65 and Falcon).
pub const MLDSA_ACCOUNTS_ENTRY: &[u8] = b"MlDsaAccounts";

/// Bytes of a `HashedAccounts::{Accounts, MlDsaAccounts}` storage key:
/// `twox_128(pallet)(16) || twox_128(entry)(16) || blake2_128(account)(16) || account(32)`.
pub const ACCOUNT_STORAGE_KEY_BYTES: usize =
    storage::PREFIX_BYTES + hash::BLAKE2_128_BYTES + ss58::ACCOUNT_ID_BYTES;

/// Bytes of an encoded `HashedAccounts::Accounts` value (`AccountRecord`):
/// `descriptor(34) || generation(8) || commitment(32)`.
pub const HASHED_ACCOUNT_RECORD_BYTES: usize =
    hashed::DESCRIPTOR_BYTES + size_of::<u64>() + hashed::COMMITMENT_BYTES;

/// Bytes of an encoded `HashedAccounts::MlDsaAccounts` value (`MlDsaAccountRecord`):
/// `descriptor(66) || generation(8) || commitment(64)`.
pub const PQ_ACCOUNT_RECORD_BYTES: usize =
    pq_descriptor::DESCRIPTOR_BYTES + size_of::<u64>() + pq_descriptor::COMMITMENT_BYTES;

const _: () = assert!(
    ACCOUNT_STORAGE_KEY_BYTES == 80
        && HASHED_ACCOUNT_RECORD_BYTES == 74
        && PQ_ACCOUNT_RECORD_BYTES == 138,
    "HashedAccounts storage key and record sizes match Subtensor Release 499"
);

/// Hashed pallet and entry prefix of `HashedAccounts::Accounts`.
static ACCOUNTS_PREFIX: [u8; storage::PREFIX_BYTES] =
    storage::hashed_key_prefix(HASHED_ACCOUNTS_PALLET, ACCOUNTS_ENTRY);

/// Hashed pallet and entry prefix of `HashedAccounts::MlDsaAccounts`.
static MLDSA_ACCOUNTS_PREFIX: [u8; storage::PREFIX_BYTES] =
    storage::hashed_key_prefix(HASHED_ACCOUNTS_PALLET, MLDSA_ACCOUNTS_ENTRY);

/// Why an authorization authority or `HashedAccounts` state proof fails validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthorityError {
    /// The descriptor's derived account id does not match the transaction's signer account.
    AccountMismatch,
    /// A generation-zero record's active commitment does not match its descriptor's initial
    /// commitment.
    CommitmentMismatch,
    /// The active generation reached `u64::MAX` and cannot rotate further.
    GenerationOverflow,
    /// The stored Hashed v1 descriptor failed decoding or validation.
    InvalidHashedDescriptor(DescriptorError),
    /// The stored post-quantum descriptor failed decoding or validation.
    InvalidPqDescriptor(PqDescriptorError),
    /// The trie storage proof did not verify against the header's state root.
    InvalidProof(TrieError),
    /// The encoded storage record has the wrong byte length or a zero active commitment.
    InvalidValue,
    /// A required `HashedAccounts` entry is absent from the verified state proof.
    MissingAccount,
    /// Storage-proof-backed authority requires a mortal transaction with an authenticated header.
    MissingMortalHeader,
    /// Stateless verification was requested for a rotating profile, or a rotating storage entry
    /// carried a fixed profile.
    UnsupportedProfile,
}

impl From<DescriptorError> for AuthorityError {
    fn from(source: DescriptorError) -> Self {
        Self::InvalidHashedDescriptor(source)
    }
}

impl From<PqDescriptorError> for AuthorityError {
    fn from(source: PqDescriptorError) -> Self {
        Self::InvalidPqDescriptor(source)
    }
}

impl From<TrieError> for AuthorityError {
    // laws: unverified -- wraps foreign bittensor_metadata trie error type
    fn from(source: TrieError) -> Self {
        Self::InvalidProof(source)
    }
}

impl fmt::Display for AuthorityError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::AccountMismatch => {
                "descriptor account identifier does not match transaction signer"
            }
            Self::CommitmentMismatch => {
                "generation zero active commitment disagrees with initial commitment"
            }
            Self::GenerationOverflow => "authority generation reached u64::MAX and cannot rotate",
            Self::InvalidHashedDescriptor(_) => "stored Hashed v1 descriptor is invalid",
            Self::InvalidPqDescriptor(_) => "stored post-quantum descriptor is invalid",
            Self::InvalidProof(_) => "HashedAccounts storage proof verification failed",
            Self::InvalidValue => "encoded HashedAccounts record is malformed",
            Self::MissingAccount => "required HashedAccounts entry is absent from state proof",
            Self::MissingMortalHeader => {
                "storage-proof authority requires an authenticated mortal header"
            }
            Self::UnsupportedProfile => "authority profile disagrees with requested rotation mode",
        })
    }
}

impl Error for AuthorityError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidHashedDescriptor(source) => Some(source),
            Self::InvalidPqDescriptor(source) => Some(source),
            Self::InvalidProof(source) => Some(source),
            Self::AccountMismatch
            | Self::CommitmentMismatch
            | Self::GenerationOverflow
            | Self::InvalidValue
            | Self::MissingAccount
            | Self::MissingMortalHeader
            | Self::UnsupportedProfile => None,
        }
    }
}

// laws: unverified -- derived Clone holds foreign bittensor_metadata Lookup trait object
/// Authority source for a Hashed v1 (`sr25519` or `Ed25519`) terminal encoder.
#[derive(Clone, Copy)]
pub enum HashedAuthority<'source, 'bytes> {
    /// Independently trusted Hashed v1 authority state supplied by the caller.
    Trusted(&'source hashed::Authority),
    /// `HashedAccounts::Accounts` trie proof node slices verified against the mortal header state
    /// root.
    StorageProof(&'source [&'bytes [u8]]),
    /// Pre-indexed `HashedAccounts::Accounts` trie proof lookup (such as a [`bittensor_metadata::trie::ProofIndex`])
    /// verified against the mortal header state root.
    IndexedProof(&'source dyn Lookup<'bytes>),
}

impl fmt::Debug for HashedAuthority<'_, '_> {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Trusted(authority) => f.debug_tuple("Trusted").field(authority).finish(),
            Self::StorageProof(nodes) => f.debug_tuple("StorageProof").field(&nodes.len()).finish(),
            Self::IndexedProof(_) => f.write_str("IndexedProof(<lookup>)"),
        }
    }
}

// laws: unverified -- derived Clone holds foreign bittensor_metadata Lookup trait object
/// Authority source for a post-quantum (ML-DSA-65, Falcon-512, or Falcon-1024) terminal encoder.
#[derive(Clone, Copy)]
pub enum PqAuthorityInput<'source, 'bytes> {
    /// Stateless fixed-key post-quantum profile (`5`, `7`, or `9`), self-authenticated off-curve
    /// with no on-chain registration record.
    StatelessFixed,
    /// Independently trusted post-quantum authority state supplied by the caller.
    Trusted(&'source PqAuthority),
    /// `HashedAccounts::MlDsaAccounts` trie proof node slices verified against the mortal header
    /// state root (`Some` for rotating profiles, `None` for fixed profiles).
    StorageProof(&'source [&'bytes [u8]]),
    /// Pre-indexed `HashedAccounts::MlDsaAccounts` trie proof lookup (such as a [`bittensor_metadata::trie::ProofIndex`])
    /// verified against the mortal header state root.
    IndexedProof(&'source dyn Lookup<'bytes>),
}

impl fmt::Debug for PqAuthorityInput<'_, '_> {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StatelessFixed => f.write_str("StatelessFixed"),
            Self::Trusted(authority) => f.debug_tuple("Trusted").field(authority).finish(),
            Self::StorageProof(nodes) => f.debug_tuple("StorageProof").field(&nodes.len()).finish(),
            Self::IndexedProof(_) => f.write_str("IndexedProof(<lookup>)"),
        }
    }
}

// laws: unverified -- hashes storage key through foreign bittensor_crypto BLAKE2b
/// Returns the 80-byte `Blake2_128Concat` storage key for `HashedAccounts::Accounts(account)`.
#[must_use]
pub fn hashed_account_storage_key(
    account: &[u8; ss58::ACCOUNT_ID_BYTES],
) -> [u8; ACCOUNT_STORAGE_KEY_BYTES] {
    account_storage_key(&ACCOUNTS_PREFIX, account)
}

// laws: unverified -- hashes storage key through foreign bittensor_crypto BLAKE2b
/// Returns the 80-byte `Blake2_128Concat` storage key for
/// `HashedAccounts::MlDsaAccounts(account)`.
#[must_use]
pub fn pq_account_storage_key(
    account: &[u8; ss58::ACCOUNT_ID_BYTES],
) -> [u8; ACCOUNT_STORAGE_KEY_BYTES] {
    account_storage_key(&MLDSA_ACCOUNTS_PREFIX, account)
}

// laws: unverified -- splits fixed slices via split_first_chunk and hashes account id
/// Decodes and validates a 74-byte `HashedAccounts::Accounts` `AccountRecord` for `account`.
pub fn decode_hashed_account_record(
    account: &[u8; ss58::ACCOUNT_ID_BYTES],
    encoded: &[u8],
) -> Result<hashed::Authority, AuthorityError> {
    let Some((descriptor_bytes, rest)) =
        encoded.split_first_chunk::<{ hashed::DESCRIPTOR_BYTES }>()
    else {
        return Err(AuthorityError::InvalidValue);
    };
    let Some((generation_bytes, rest)) = rest.split_first_chunk::<{ size_of::<u64>() }>() else {
        return Err(AuthorityError::InvalidValue);
    };
    let Some((commitment, trailing)) = rest.split_first_chunk::<{ hashed::COMMITMENT_BYTES }>()
    else {
        return Err(AuthorityError::InvalidValue);
    };
    if !trailing.is_empty() {
        return Err(AuthorityError::InvalidValue);
    }
    let descriptor = hashed::Descriptor::decode(descriptor_bytes)
        .map_err(AuthorityError::InvalidHashedDescriptor)?;
    if descriptor.account_id() != *account {
        return Err(AuthorityError::AccountMismatch);
    }
    let generation = u64::from_le_bytes(*generation_bytes);
    if generation == u64::MAX {
        return Err(AuthorityError::GenerationOverflow);
    }
    if *commitment == [0_u8; hashed::COMMITMENT_BYTES] {
        return Err(AuthorityError::InvalidValue);
    }
    if generation == 0 && commitment != descriptor.initial_commitment() {
        return Err(AuthorityError::CommitmentMismatch);
    }
    Ok(hashed::Authority { descriptor, generation, expected_commitment: *commitment })
}

// laws: unverified -- splits fixed slices via split_first_chunk and hashes account id
/// Decodes and validates a 138-byte `HashedAccounts::MlDsaAccounts` `MlDsaAccountRecord` for
/// `account`.
pub fn decode_pq_account_record(
    account: &[u8; ss58::ACCOUNT_ID_BYTES],
    encoded: &[u8],
) -> Result<PqAuthority, AuthorityError> {
    let Some((descriptor_bytes, rest)) =
        encoded.split_first_chunk::<{ pq_descriptor::DESCRIPTOR_BYTES }>()
    else {
        return Err(AuthorityError::InvalidValue);
    };
    let Some((generation_bytes, rest)) = rest.split_first_chunk::<{ size_of::<u64>() }>() else {
        return Err(AuthorityError::InvalidValue);
    };
    let Some((commitment, trailing)) =
        rest.split_first_chunk::<{ pq_descriptor::COMMITMENT_BYTES }>()
    else {
        return Err(AuthorityError::InvalidValue);
    };
    if !trailing.is_empty() {
        return Err(AuthorityError::InvalidValue);
    }
    let descriptor =
        PqDescriptor::decode(descriptor_bytes).map_err(AuthorityError::InvalidPqDescriptor)?;
    if !descriptor.profile().is_rotating() {
        return Err(AuthorityError::UnsupportedProfile);
    }
    if descriptor.account_id() != *account {
        return Err(AuthorityError::AccountMismatch);
    }
    let generation = u64::from_le_bytes(*generation_bytes);
    if generation == u64::MAX {
        return Err(AuthorityError::GenerationOverflow);
    }
    if *commitment == [0_u8; pq_descriptor::COMMITMENT_BYTES] {
        return Err(AuthorityError::InvalidValue);
    }
    if generation == 0 && commitment != descriptor.initial_commitment() {
        return Err(AuthorityError::CommitmentMismatch);
    }
    Ok(PqAuthority { descriptor, generation, expected_commitment: *commitment })
}

// laws: unverified -- verifies trie proof via generic unsized Lookup parameter
/// Verifies a `HashedAccounts::Accounts(account)` storage proof against `state_root` and returns
/// the authenticated Hashed v1 authority state.
pub fn verify_hashed_account_proof<'bytes, L: Lookup<'bytes> + ?Sized>(
    state_root: &[u8; node::HASH_BYTES],
    account: &[u8; ss58::ACCOUNT_ID_BYTES],
    nodes: &L,
) -> Result<hashed::Authority, AuthorityError> {
    let key = hashed_account_storage_key(account);
    let encoded = verify::proof_nodes(state_root, &key, nodes)
        .map_err(AuthorityError::InvalidProof)?
        .ok_or(AuthorityError::MissingAccount)?;
    decode_hashed_account_record(account, encoded)
}

// laws: unverified -- verifies trie proof via generic unsized Lookup parameter
/// Verifies a `HashedAccounts::MlDsaAccounts(account)` storage proof against `state_root`.
///
/// Returns `Ok(Some(authority))` when a rotating post-quantum registration record is proven
/// present, or `Ok(None)` when the trie proof proves no rotating record exists (valid for fixed
/// post-quantum profiles `5`, `7`, and `9`).
pub fn verify_pq_account_proof<'bytes, L: Lookup<'bytes> + ?Sized>(
    state_root: &[u8; node::HASH_BYTES],
    account: &[u8; ss58::ACCOUNT_ID_BYTES],
    nodes: &L,
) -> Result<Option<PqAuthority>, AuthorityError> {
    let key = pq_account_storage_key(account);
    let Some(encoded) =
        verify::proof_nodes(state_root, &key, nodes).map_err(AuthorityError::InvalidProof)?
    else {
        return Ok(None);
    };
    decode_pq_account_record(account, encoded).map(Some)
}

/// Why resolving a post-quantum authority failed before signature verification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PqResolveError {
    /// Authority resolution or state-proof verification failed.
    Authority(AuthorityError),
    /// Fixed proof rejected because a rotating on-chain record exists for this account.
    ProfileMismatch,
}

/// Resolves a caller-trusted or storage-proof-backed Hashed v1 authority against `account` and an
/// optional mortal `state_root`.
pub(crate) fn resolve_hashed(
    authority: &HashedAuthority<'_, '_>,
    account: &[u8; ss58::ACCOUNT_ID_BYTES],
    state_root: Option<&[u8; node::HASH_BYTES]>,
) -> Result<hashed::Authority, AuthorityError> {
    match *authority {
        HashedAuthority::Trusted(trusted) => {
            if trusted.descriptor.account_id() != *account {
                return Err(AuthorityError::AccountMismatch);
            }
            Ok(*trusted)
        }
        HashedAuthority::StorageProof(nodes) => {
            let root = state_root.ok_or(AuthorityError::MissingMortalHeader)?;
            verify_hashed_account_proof(root, account, nodes)
        }
        HashedAuthority::IndexedProof(nodes) => {
            let root = state_root.ok_or(AuthorityError::MissingMortalHeader)?;
            verify_hashed_account_proof(root, account, nodes)
        }
    }
}

/// Resolves a post-quantum `authority` for a proof of `mode` against `account` and an optional
/// mortal `state_root`.
///
/// Returns `Ok(Some(authority))` for a rotating or caller-trusted authority, or `Ok(None)` for a
/// stateless fixed-key proof.
pub(crate) fn resolve_pq(
    authority: &PqAuthorityInput<'_, '_>,
    mode: RotationMode,
    account: &[u8; ss58::ACCOUNT_ID_BYTES],
    state_root: Option<&[u8; node::HASH_BYTES]>,
) -> Result<Option<PqAuthority>, PqResolveError> {
    let stored = match *authority {
        PqAuthorityInput::StatelessFixed => {
            return match mode {
                RotationMode::Fixed => Ok(None),
                RotationMode::Rotating => {
                    Err(PqResolveError::Authority(AuthorityError::UnsupportedProfile))
                }
            };
        }
        PqAuthorityInput::Trusted(trusted) => {
            if trusted.descriptor.account_id() != *account {
                return Err(PqResolveError::Authority(AuthorityError::AccountMismatch));
            }
            return Ok(Some(*trusted));
        }
        PqAuthorityInput::StorageProof(nodes) => {
            let root =
                state_root.ok_or(PqResolveError::Authority(AuthorityError::MissingMortalHeader))?;
            verify_pq_account_proof(root, account, nodes).map_err(PqResolveError::Authority)?
        }
        PqAuthorityInput::IndexedProof(nodes) => {
            let root =
                state_root.ok_or(PqResolveError::Authority(AuthorityError::MissingMortalHeader))?;
            verify_pq_account_proof(root, account, nodes).map_err(PqResolveError::Authority)?
        }
    };
    match (mode, stored) {
        (RotationMode::Rotating, Some(resolved)) => Ok(Some(resolved)),
        (RotationMode::Rotating, None) => {
            Err(PqResolveError::Authority(AuthorityError::MissingAccount))
        }
        (RotationMode::Fixed, None) => Ok(None),
        (RotationMode::Fixed, Some(_)) => Err(PqResolveError::ProfileMismatch),
    }
}

/// Builds an 80-byte `Blake2_128Concat` storage key from a 32-byte pallet-entry `prefix` and a
/// 32-byte `account`.
fn account_storage_key(
    prefix: &[u8; storage::PREFIX_BYTES],
    account: &[u8; ss58::ACCOUNT_ID_BYTES],
) -> [u8; ACCOUNT_STORAGE_KEY_BYTES] {
    let mut key = [0_u8; ACCOUNT_STORAGE_KEY_BYTES];
    let mut digest = [0_u8; hash::BLAKE2_128_BYTES];
    hash::blake2_128_public(account, &mut digest);
    // reason: `prefix` (32 B), `digest` (16 B), and `account` (32 B) sum to 80 B.
    for (slot, byte) in key.iter_mut().zip(prefix.iter().chain(&digest).chain(account)) {
        *slot = *byte;
    }
    key
}
