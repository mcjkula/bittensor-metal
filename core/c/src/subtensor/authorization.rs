//! The Subtensor Release 499 authorization carrier mirrors and link-isolated submodules.
//!
//! Classical Hashed v1, receiving addresses, `BTHMSG01` envelopes, ML-DSA-65, Falcon-512, and
//! Falcon-1024 live in separate submodules so linking any classical export retains zero
//! post-quantum code.

use core::fmt;
use core::ptr::NonNull;

use bittensor_subtensor::authorization::pq_descriptor::{self, PqDescriptorError};
use bittensor_subtensor::authorization::{self, DerivedSeed, MasterSeed};

use crate::crypto::account_ids::AccountId32;
use crate::crypto::mldsa::MlDsa65Randomness;
use crate::runtime::RuntimeTransaction;
use crate::status::Status;

pub mod falcon;
pub mod hashed;
pub mod message;
pub mod mldsa;
pub mod receiving;
#[cfg(test)]
mod tests;

/// A secret 32-byte master recovery seed (`BtSubtensorMasterSeed`).
#[repr(C)]
pub struct SubtensorMasterSeed {
    /// Secret 32-byte master seed.
    pub bytes: [u8; authorization::MASTER_SEED_BYTES],
}

impl fmt::Debug for SubtensorMasterSeed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SubtensorMasterSeed(<redacted>)")
    }
}

/// A secret 32-byte per-generation derived seed (`BtSubtensorDerivedSeed`).
#[repr(C)]
pub struct SubtensorDerivedSeed {
    /// Secret 32-byte derived seed.
    pub bytes: [u8; authorization::MASTER_SEED_BYTES],
}

impl fmt::Debug for SubtensorDerivedSeed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SubtensorDerivedSeed(<redacted>)")
    }
}

/// Secret 32-byte Falcon hedging randomness (`BtSubtensorFalconRandomness`).
#[repr(C)]
pub struct FalconRandomness {
    /// Secret 32-byte hedging randomness.
    pub bytes: [u8; authorization::falcon::RANDOMNESS_BYTES],
}

impl fmt::Debug for FalconRandomness {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FalconRandomness(<redacted>)")
    }
}

/// A 32-byte Hashed v1 public-key commitment (`BtSubtensorHashedCommitment`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct HashedCommitment {
    /// Commitment bytes.
    pub bytes: [u8; authorization::hashed::COMMITMENT_BYTES],
}

/// A 34-byte encoded Hashed v1 account descriptor (`BtSubtensorHashedDescriptor`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct HashedDescriptor {
    /// `version(1) || scheme(1) || initial_commitment(32)`.
    pub bytes: [u8; authorization::hashed::DESCRIPTOR_BYTES],
}

/// A 106-byte encoded Hashed v1 `SignerAddress` (`BtSubtensorHashedSignerAddress`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct HashedSignerAddress {
    /// `MultiAddress::Raw` payload bytes.
    pub bytes: [u8; authorization::hashed::SIGNER_ADDRESS_BYTES],
}

/// A 138-byte `BTHMSG01` Hashed v1 message envelope (`BtSubtensorHashedMessageEnvelope`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct HashedMessageEnvelope {
    /// `b"BTHMSG01" || descriptor(34) || pk(32) || sig(64)`.
    pub bytes: [u8; authorization::message::ENVELOPE_BYTES],
}

/// A 64-byte post-quantum public-key commitment (`BtSubtensorPqCommitment`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct PqCommitment {
    /// SHAKE256 64-byte commitment.
    pub bytes: [u8; pq_descriptor::COMMITMENT_BYTES],
}

/// A 66-byte encoded post-quantum account descriptor (`BtSubtensorPqDescriptor`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct PqDescriptor {
    /// `version(1) || algorithm(1) || initial_commitment(64)`.
    pub bytes: [u8; pq_descriptor::DESCRIPTOR_BYTES],
}

/// A 5,367-byte encoded ML-DSA-65 `SignerAddress` (`BtSubtensorMlDsa65SignerAddress`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct MlDsa65SignerAddress {
    /// `Header(2058) || signature(3309)`.
    pub bytes: [u8; authorization::mldsa::SIGNER_ADDRESS_BYTES],
}

/// A 1,669-byte encoded Falcon-512 `SignerAddress` (`BtSubtensorFalcon512SignerAddress`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Falcon512SignerAddress {
    /// `Header(1003) || signature(666)`.
    pub bytes: [u8; authorization::falcon::SIGNER_ADDRESS_BYTES_512],
}

/// A 3,179-byte encoded Falcon-1024 `SignerAddress` (`BtSubtensorFalcon1024SignerAddress`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Falcon1024SignerAddress {
    /// `Header(1899) || signature(1280)`.
    pub bytes: [u8; authorization::falcon::SIGNER_ADDRESS_BYTES_1024],
}

/// Caller-supplied authority fields for Hashed v1 signing
/// (`BtSubtensorHashedSigningAuthority`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct HashedSigningAuthority {
    /// Active signing generation (`< u64::MAX`).
    pub generation: u64,
    /// Permanent 32-byte account identifier.
    pub account: AccountId32,
    /// Commitment for `generation + 1`.
    pub next_commitment: HashedCommitment,
}

/// Independently trusted Hashed v1 authority state (`BtSubtensorHashedVerifyAuthority`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct HashedVerifyAuthority {
    /// Active signing generation.
    pub generation: u64,
    /// Encoded 34-byte Hashed v1 descriptor.
    pub descriptor: HashedDescriptor,
    /// Expected 32-byte key commitment at `generation`.
    pub expected_commitment: HashedCommitment,
}

/// Independently trusted post-quantum authority state (`BtSubtensorPqAuthority`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct PqAuthority {
    /// Active signing generation (`0` for fixed profiles).
    pub generation: u64,
    /// Encoded 66-byte post-quantum descriptor.
    pub descriptor: PqDescriptor,
    /// Expected 64-byte key commitment at `generation`.
    pub expected_commitment: PqCommitment,
}

/// Signing request inputs for ML-DSA-65, Falcon-512, and Falcon-1024 authorization proofs
/// (`BtSubtensorPqSignRequest`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct PqSignRequest {
    /// Signing generation (`0` for fixed profiles).
    pub generation: u64,
    /// Complete unshortened transaction slices (`call`, `extension`, `implicit`).
    pub transaction: RuntimeTransaction,
    /// Permanent 32-byte account identifier.
    pub account: AccountId32,
    /// Next 64-byte commitment.
    pub next_commitment: PqCommitment,
    /// Profile wire algorithm tag (`4..=9`).
    pub profile: u8,
}

/// Key-rotation parameters and hedging randomness for retained-handle ML-DSA-65 signing
/// (`BtSubtensorMlDsa65SigningInput`).
#[repr(C)]
pub struct MlDsa65SigningInput {
    /// Active signing generation (`0` for fixed profile `5`).
    pub generation: u64,
    /// Next 64-byte key commitment (or current commitment for fixed profile `5`).
    pub next_commitment: PqCommitment,
    /// Secret 32-byte hedging randomness (all zeros for deterministic signing).
    pub randomness: MlDsa65Randomness,
}

impl fmt::Debug for MlDsa65SigningInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MlDsa65SigningInput(<redacted>)")
    }
}

/// Alignment of [`PqSignRequest`].
const PQ_SIGN_REQUEST_ALIGN: usize =
    if align_of::<u64>() > align_of::<usize>() { align_of::<u64>() } else { align_of::<usize>() };

const _: () = assert!(
    size_of::<SubtensorMasterSeed>() == authorization::MASTER_SEED_BYTES
        && size_of::<SubtensorDerivedSeed>() == authorization::MASTER_SEED_BYTES
        && size_of::<MasterSeed>() == size_of::<SubtensorMasterSeed>()
        && size_of::<DerivedSeed>() == size_of::<SubtensorDerivedSeed>()
        && size_of::<FalconRandomness>() == authorization::falcon::RANDOMNESS_BYTES
        && size_of::<HashedCommitment>() == authorization::hashed::COMMITMENT_BYTES
        && size_of::<HashedDescriptor>() == authorization::hashed::DESCRIPTOR_BYTES
        && size_of::<HashedSignerAddress>() == authorization::hashed::SIGNER_ADDRESS_BYTES
        && size_of::<HashedMessageEnvelope>() == authorization::message::ENVELOPE_BYTES
        && size_of::<PqCommitment>() == pq_descriptor::COMMITMENT_BYTES
        && size_of::<PqDescriptor>() == pq_descriptor::DESCRIPTOR_BYTES
        && size_of::<MlDsa65SignerAddress>() == authorization::mldsa::SIGNER_ADDRESS_BYTES
        && size_of::<Falcon512SignerAddress>() == authorization::falcon::SIGNER_ADDRESS_BYTES_512
        && size_of::<Falcon1024SignerAddress>() == authorization::falcon::SIGNER_ADDRESS_BYTES_1024
        && size_of::<HashedSigningAuthority>() == 72
        && size_of::<HashedVerifyAuthority>()
            == (8_usize + 34 + 32).next_multiple_of(align_of::<u64>())
        && size_of::<PqAuthority>() == (8_usize + 66 + 64).next_multiple_of(align_of::<u64>())
        && size_of::<PqSignRequest>()
            == (size_of::<u64>() + size_of::<RuntimeTransaction>() + 32 + 64 + 1)
                .next_multiple_of(PQ_SIGN_REQUEST_ALIGN)
        && size_of::<MlDsa65SigningInput>() == 104
        && align_of::<SubtensorMasterSeed>() == 1
        && align_of::<SubtensorDerivedSeed>() == 1
        && align_of::<HashedSigningAuthority>() == align_of::<u64>()
        && align_of::<HashedVerifyAuthority>() == align_of::<u64>()
        && align_of::<PqAuthority>() == align_of::<u64>()
        && align_of::<PqSignRequest>() == PQ_SIGN_REQUEST_ALIGN
        && align_of::<MlDsa65SigningInput>() == align_of::<u64>(),
    "Subtensor authorization carrier layouts match C ABI",
);

/// Borrows a caller's master seed in place as [`MasterSeed`].
///
/// # Safety
///
/// `pointer` is admitted, readable for `'call`, and separated from every writable buffer.
pub(crate) const unsafe fn lent_master<'call>(
    pointer: NonNull<SubtensorMasterSeed>,
) -> &'call MasterSeed {
    // SAFETY: `MasterSeed` is `#[repr(transparent)]` over `[u8; 32]` (asserted above).
    unsafe { pointer.cast::<MasterSeed>().as_ref() }
}

/// Borrows a caller's derived seed in place as [`DerivedSeed`].
///
/// # Safety
///
/// `pointer` is admitted, readable for `'call`, and separated from every writable buffer.
pub(crate) const unsafe fn lent_derived<'call>(
    pointer: NonNull<SubtensorDerivedSeed>,
) -> &'call DerivedSeed {
    // SAFETY: `DerivedSeed` is `#[repr(transparent)]` over `[u8; 32]` (asserted above).
    unsafe { pointer.cast::<DerivedSeed>().as_ref() }
}

/// Maps post-quantum descriptor errors to C API statuses.
pub(crate) const fn pq_descriptor_status(failure: PqDescriptorError) -> Status {
    match failure {
        PqDescriptorError::InvalidLength
        | PqDescriptorError::LegacyPublicKeyAccount
        | PqDescriptorError::UnsupportedProfile
        | PqDescriptorError::UnsupportedVersion
        | PqDescriptorError::ZeroCommitment => Status::CryptoMalformed,
    }
}

/// Decodes a C [`PqAuthority`] into a validated Rust [`pq_descriptor::PqAuthority`].
pub(crate) fn decode_pq_authority(raw: &PqAuthority) -> Result<pq_descriptor::PqAuthority, Status> {
    let descriptor =
        pq_descriptor::PqDescriptor::decode(&raw.descriptor.bytes).map_err(pq_descriptor_status)?;
    Ok(pq_descriptor::PqAuthority {
        descriptor,
        generation: raw.generation,
        expected_commitment: raw.expected_commitment.bytes,
    })
}
