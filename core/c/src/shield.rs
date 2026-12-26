//! The Shield exports: ML-KEM-768 keys, the sealing and unsealing of a ciphertext, and the Shield
//! transaction that seals a signing transaction into an outer `MevShield::submit_encrypted`.
//!
//! A Shield transaction holds its signing transaction in caller workspace: the handle, then the
//! outer extension bounds, then the temporary bytes that hold the state proof's index during
//! init and the outer call, the inner extrinsic and the extension staging afterwards. The handle
//! holds its own address, the signing transaction's address and integers; each call rebuilds the
//! outer proof parts from the signing transaction's proof transaction and the recorded bounds.

use core::fmt;
use core::ptr::NonNull;

use shield::aead;
use shield::ciphertext::{self, EncryptError, UnshieldError};
use shield::kem::{self, DecapsulationKeyError, EncapsulationKeyError};

use crate::admission;
use crate::crypto::account_ids::AccountId32;
use crate::range::{Extent, Separated};
use crate::slice::{MutSlice, Scratch, Slice, SliceSlice};
use crate::status::Status;

pub mod bind;
pub mod bounds;
pub mod cursor;
mod handle;
pub mod seal;
pub mod view;

/// Bytes of the scratch every Shield operation takes.
pub const SHIELD_SCRATCH_BYTES: usize = 3200;

/// Alignment of the scratch.
pub const SHIELD_SCRATCH_ALIGNMENT: usize = 2;

/// Alignment of a Shield transaction's workspace.
pub const SHIELD_TRANSACTION_WORKSPACE_ALIGNMENT: usize = align_of::<u64>();

const _: () = assert!(
    size_of::<ciphertext::Scratch>() == SHIELD_SCRATCH_BYTES
        && align_of::<ciphertext::Scratch>() == SHIELD_SCRATCH_ALIGNMENT,
    "the scratch is SHIELD_SCRATCH_BYTES at its alignment",
);

/// The header's `BittensorMetalShieldEncapsulationKey`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct ShieldEncapsulationKey {
    /// The encoded key.
    pub bytes: [u8; kem::ENCAPSULATION_KEY_BYTES],
}

/// The header's `BittensorMetalShieldDecapsulationKey`.
#[repr(C)]
pub struct ShieldDecapsulationKey {
    /// The encoded key.
    pub bytes: [u8; kem::DECAPSULATION_KEY_BYTES],
}

/// The header's `BittensorMetalShieldKeygenSeed`.
#[repr(C)]
pub struct ShieldKeygenSeed {
    /// The key seed.
    pub key_seed: [u8; kem::SEED_BYTES],
    /// The implicit rejection seed.
    pub rejection_seed: [u8; kem::SEED_BYTES],
}

/// The header's `BittensorMetalShieldEncryptSeed`.
#[repr(C)]
pub struct ShieldEncryptSeed {
    /// The encapsulation randomness.
    pub encapsulation_seed: [u8; kem::SEED_BYTES],
    /// The `XChaCha20-Poly1305` nonce.
    pub nonce: [u8; aead::NONCE_BYTES],
}

/// The header's `BittensorMetalShieldOuterTransactionInput`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct ShieldOuterTransactionInput {
    /// The outer extension values.
    pub extension: Slice,
    /// The outer implicit values.
    pub implicit: Slice,
    /// The header the outer era starts at.
    pub encoded_header: Slice,
    /// The proof nodes of `MevShield::NextKey`, `NextKeyExpiresAt` and
    /// `System::LastRuntimeUpgrade`.
    pub state_proof_nodes: SliceSlice,
    /// The outer signer.
    pub account: AccountId32,
}

/// The header's `BittensorMetalShieldTransactionMeasurement`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct ShieldTransactionMeasurement {
    /// Bytes of workspace the transaction takes.
    pub workspace: usize,
    /// The longest outer signed extrinsic.
    pub final_extrinsic_max: usize,
}

/// The header's `BittensorMetalShieldTransaction`, which C knows only by its address.
#[derive(Debug)]
#[repr(C)]
pub struct ShieldTransaction {
    /// No byte C may read.
    opaque: [u8; 0],
}

/// The header's `BittensorMetalShieldEncryptedTransaction`, which C knows only by its address.
#[derive(Debug)]
#[repr(C)]
pub struct ShieldEncryptedTransaction {
    /// No byte C may read.
    opaque: [u8; 0],
}

const _: () = assert!(
    size_of::<ShieldEncapsulationKey>() == 1184
        && size_of::<ShieldDecapsulationKey>() == 2400
        && size_of::<ShieldKeygenSeed>() == 64
        && size_of::<ShieldEncryptSeed>() == 56
        && size_of::<ShieldOuterTransactionInput>()
            == 3 * size_of::<Slice>() + size_of::<SliceSlice>() + 32
        && size_of::<ShieldTransactionMeasurement>() == 2 * size_of::<usize>()
        && size_of::<ShieldTransaction>() == 0
        && size_of::<ShieldEncryptedTransaction>() == 0,
    "the Shield carriers have the header's layout",
);

impl fmt::Debug for ShieldDecapsulationKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ShieldDecapsulationKey(<redacted>)")
    }
}

impl fmt::Debug for ShieldKeygenSeed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ShieldKeygenSeed(<redacted>)")
    }
}

impl fmt::Debug for ShieldEncryptSeed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ShieldEncryptSeed(<redacted>)")
    }
}

/// Returns the Shield scratch size in bytes.
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-size getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_shield_scratch_len() -> usize {
    SHIELD_SCRATCH_BYTES
}

/// Returns the Shield scratch alignment in bytes.
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-alignment getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_shield_scratch_align() -> usize {
    SHIELD_SCRATCH_ALIGNMENT
}

/// Returns the Shield transaction workspace alignment in bytes.
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-alignment getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_shield_transaction_workspace_align() -> usize {
    SHIELD_TRANSACTION_WORKSPACE_ALIGNMENT
}

/// Returns the maximum Shield carrier ciphertext size in bytes (`32,768`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-size getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_shield_ciphertext_max_bytes() -> usize {
    ciphertext::MAX_CIPHERTEXT_BYTES
}

/// Returns the maximum Shield encrypted call ciphertext size in bytes (`8,192`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-size getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_shield_call_max_bytes() -> usize {
    ciphertext::MAX_CALL_BYTES
}

/// Writes to `out_required` the bytes of the ciphertext of a `plaintext_length`-byte message.
///
/// # Safety
///
/// `out_required`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_ciphertext_size(
    plaintext_length: usize,
    out_required: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantee passes on unchanged.
    Status::from_result(unsafe { ciphertext_size(plaintext_length, out_required) })
}

/// [`bittensor_metal_shield_ciphertext_size`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_ciphertext_size`].
unsafe fn ciphertext_size(
    plaintext_length: usize,
    out_required: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let output = admission::admitted(out_required)?;
    let required =
        ciphertext::encoded_len(plaintext_length).map_err(|_unsized| Status::InvalidArgument)?;
    // SAFETY: the pointer is admitted, and the caller guarantees the write.
    unsafe { admission::put(output, required) };
    Ok(())
}

/// Writes an ML-KEM-768 key pair from `*seed`, with `scratch` as working memory, which is wiped.
///
/// # Safety
///
/// `seed`, when not null, is valid for a read; the scratch, when its pointer is not null, for
/// writes of its length; the outputs, when not null, for writes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_keygen(
    seed: Option<NonNull<ShieldKeygenSeed>>,
    scratch: Scratch,
    out_encapsulation_key: Option<NonNull<ShieldEncapsulationKey>>,
    out_decapsulation_key: Option<NonNull<ShieldDecapsulationKey>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        keygen(seed, scratch, out_encapsulation_key, out_decapsulation_key)
    })
}

/// [`bittensor_metal_shield_keygen`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_keygen`].
unsafe fn keygen(
    seed: Option<NonNull<ShieldKeygenSeed>>,
    scratch: Scratch,
    out_encapsulation_key: Option<NonNull<ShieldEncapsulationKey>>,
    out_decapsulation_key: Option<NonNull<ShieldDecapsulationKey>>,
) -> Result<(), Status> {
    let lent = admission::admitted(seed)?;
    let mut encapsulation_key = admission::admitted(out_encapsulation_key)?;
    let mut decapsulation_key = admission::admitted(out_decapsulation_key)?;
    let mut working = admit_kem_scratch(scratch)?;
    let _: Separated = admission::separate(
        [
            scratch.extent(),
            Extent::pointee(Some(encapsulation_key)),
            Extent::pointee(Some(decapsulation_key)),
        ],
        [Extent::pointee(Some(lent))],
    )?;
    // SAFETY: the pointer is admitted and separated from every output; the carrier needs no
    // alignment.
    let ShieldKeygenSeed { key_seed, rejection_seed } = unsafe { lent.as_ref() };
    // SAFETY: the ML-KEM scratch is admitted at its alignment and separated from every other
    // buffer; zeroing initializes only `kem::Scratch`, leaving trailing scratch bytes untouched.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: the ML-KEM scratch is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    // SAFETY: the outputs are admitted, separated from each other and from the seed and scratch,
    // and `kem::keygen` is infallible.
    unsafe { encapsulation_key.as_ptr().write_bytes(0, 1) };
    // SAFETY: as above.
    unsafe { decapsulation_key.as_ptr().write_bytes(0, 1) };
    // SAFETY: the outputs are now initialized and exclusively lent.
    let public = unsafe { encapsulation_key.as_mut() };
    // SAFETY: as above.
    let secret = unsafe { decapsulation_key.as_mut() };
    kem::keygen(key_seed, rejection_seed, working, &mut public.bytes, &mut secret.bytes);
    Ok(())
}

/// Checks that `*encapsulation_key` is canonical, with `scratch` as working memory, which is
/// wiped.
///
/// # Safety
///
/// `encapsulation_key`, when not null, is valid for a read; the scratch, when its pointer is not
/// null, for writes of its length.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_encapsulation_key_validate(
    encapsulation_key: Option<NonNull<ShieldEncapsulationKey>>,
    scratch: Scratch,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { encapsulation_key_validate(encapsulation_key, scratch) })
}

/// [`bittensor_metal_shield_encapsulation_key_validate`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_encapsulation_key_validate`].
unsafe fn encapsulation_key_validate(
    encapsulation_key: Option<NonNull<ShieldEncapsulationKey>>,
    scratch: Scratch,
) -> Result<(), Status> {
    let key = admission::admitted(encapsulation_key)?;
    let mut working = admit_kem_scratch(scratch)?;
    let _: Separated = admission::separate([scratch.extent()], [Extent::pointee(Some(key))])?;
    // SAFETY: the pointer is admitted and separated from the scratch; the carrier needs no
    // alignment.
    let key = unsafe { key.as_ref() };
    // SAFETY: the ML-KEM scratch is admitted at its alignment and separated from the key; zeroing
    // initializes only `kem::Scratch`.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: the ML-KEM scratch is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    kem::validate_encapsulation_key(&key.bytes, working).map_err(encapsulation_key_status)
}

/// Checks that `*decapsulation_key` is valid, with `scratch` as working memory, which is wiped.
///
/// # Safety
///
/// `decapsulation_key`, when not null, is valid for a read; the scratch, when its pointer is not
/// null, for writes of its length.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_decapsulation_key_validate(
    decapsulation_key: Option<NonNull<ShieldDecapsulationKey>>,
    scratch: Scratch,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { decapsulation_key_validate(decapsulation_key, scratch) })
}

/// [`bittensor_metal_shield_decapsulation_key_validate`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_decapsulation_key_validate`].
unsafe fn decapsulation_key_validate(
    decapsulation_key: Option<NonNull<ShieldDecapsulationKey>>,
    scratch: Scratch,
) -> Result<(), Status> {
    let key = admission::admitted(decapsulation_key)?;
    let mut working = admit_kem_scratch(scratch)?;
    let _: Separated = admission::separate([scratch.extent()], [Extent::pointee(Some(key))])?;
    // SAFETY: the pointer is admitted and separated from the scratch; the carrier needs no
    // alignment.
    let key = unsafe { key.as_ref() };
    // SAFETY: the ML-KEM scratch is admitted at its alignment and separated from the key; zeroing
    // initializes only `kem::Scratch`.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: the ML-KEM scratch is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    kem::validate_decapsulation_key(&key.bytes, working).map_err(decapsulation_key_status)
}

/// Seals `plaintext` to `*encapsulation_key` under `*seed` into `out`, and writes its length to
/// `out_written`, or the length it needs when `out` is too short.
///
/// # Safety
///
/// `encapsulation_key` and `seed`, when not null, are valid for reads; the slices for their
/// lengths; `out_written`, when not null, for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_encrypt(
    encapsulation_key: Option<NonNull<ShieldEncapsulationKey>>,
    plaintext: Slice,
    seed: Option<NonNull<ShieldEncryptSeed>>,
    scratch: Scratch,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        encrypt(encapsulation_key, plaintext, seed, scratch, output, out_written)
    })
}

/// [`bittensor_metal_shield_encrypt`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_encrypt`].
unsafe fn encrypt(
    encapsulation_key: Option<NonNull<ShieldEncapsulationKey>>,
    plaintext: Slice,
    seed: Option<NonNull<ShieldEncryptSeed>>,
    scratch: Scratch,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let key = admission::admitted(encapsulation_key)?;
    let seed = admission::admitted(seed)?;
    let written = admission::admitted(out_written)?;
    let mut working = admit_scratch(scratch)?;
    // SAFETY: the caller guarantees the plaintext is readable.
    let message = unsafe { admission::input(plaintext) }?;
    let separated = admission::separate(
        [scratch.extent(), output.extent(), Extent::pointee(Some(written))],
        [Extent::pointee(Some(key)), plaintext.extent(), Extent::pointee(Some(seed))],
    )?;
    let required =
        ciphertext::encoded_len(message.len()).map_err(|_size| Status::InvalidArgument)?;
    if output.len < required {
        // SAFETY: the pointer is admitted and separated, and the caller guarantees the write.
        unsafe { admission::put(written, required) };
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: the pointers are admitted and separated from every output; the carriers need no
    // alignment.
    let key = unsafe { key.as_ref() };
    // SAFETY: as above.
    let seed = unsafe { seed.as_ref() };
    // SAFETY: the scratch is admitted at its alignment and separated from every other buffer;
    // zeroing it initializes caller scratch before forming `&mut`.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: the scratch is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    kem::validate_encapsulation_key(&key.bytes, working.kem()).map_err(encapsulation_key_status)?;
    // SAFETY: the output is separated from every buffer of the call and holds `required` bytes;
    // the key has been validated so `encrypt` cannot fail with `InvalidKey` and clobber `output`.
    let sealed = unsafe { admission::output_zeroed(output, required, separated) }?;
    let len = match ciphertext::encrypt(
        &key.bytes,
        message,
        &seed.encapsulation_seed,
        &seed.nonce,
        working,
        sealed,
    ) {
        Ok(len) => len,
        Err(EncryptError::OutputTooSmall { required: needed }) => {
            // SAFETY: the pointer is admitted and separated, and the caller guarantees the write.
            unsafe { admission::put(written, needed) };
            return Err(Status::OutputTooSmall);
        }
        Err(EncryptError::InvalidSize(_)) => return Err(Status::InvalidArgument),
        Err(EncryptError::InvalidKey(failure)) => return Err(encapsulation_key_status(failure)),
    };
    // SAFETY: as above.
    unsafe { admission::put(written, len) };
    Ok(())
}

/// Unseals `encoded_ciphertext` with `*decapsulation_key` into `out`, and writes the message's
/// length to `out_written`, or the length it needs when `out` is too short.
///
/// # Safety
///
/// `decapsulation_key`, when not null, is valid for a read; the slices for their lengths;
/// `out_written`, when not null, for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_unshield(
    decapsulation_key: Option<NonNull<ShieldDecapsulationKey>>,
    encoded_ciphertext: Slice,
    scratch: Scratch,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        unshield(decapsulation_key, encoded_ciphertext, scratch, output, out_written)
    })
}

/// [`bittensor_metal_shield_unshield`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_unshield`].
unsafe fn unshield(
    decapsulation_key: Option<NonNull<ShieldDecapsulationKey>>,
    encoded_ciphertext: Slice,
    scratch: Scratch,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let key = admission::admitted(decapsulation_key)?;
    let written = admission::admitted(out_written)?;
    let mut working = admit_scratch(scratch)?;
    // SAFETY: the caller guarantees the ciphertext is readable.
    let encoded = unsafe { admission::input(encoded_ciphertext) }?;
    let separated = admission::separate(
        [scratch.extent(), output.extent(), Extent::pointee(Some(written))],
        [Extent::pointee(Some(key)), encoded_ciphertext.extent()],
    )?;
    if encoded.len() < ciphertext::OVERHEAD_BYTES {
        return Err(Status::ShieldCiphertextMalformed);
    }
    if encoded.len() > ciphertext::MAX_CIPHERTEXT_BYTES {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: the pointer is admitted and separated from every output; the carrier needs no
    // alignment.
    let key = unsafe { key.as_ref() };
    // SAFETY: the scratch is admitted at its alignment and separated from every other buffer;
    // zeroing it initializes caller scratch before forming `&mut`.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: the scratch is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    let len = match ciphertext::unshield_with(
        &key.bytes,
        encoded,
        output.len,
        |needed| {
            if output.len < needed {
                return None;
            }
            // SAFETY: `output` is separated from every buffer of the call, holds `needed` bytes,
            // and authentication has already succeeded; zeroing initializes caller memory before
            // forming `&mut [u8]`.
            unsafe { admission::output_zeroed(output, needed, separated) }.ok()
        },
        working,
    ) {
        Ok(len) => len,
        Err(UnshieldError::OutputTooSmall { required }) => {
            // SAFETY: the pointer is admitted and separated, and the caller guarantees the write.
            unsafe { admission::put(written, required) };
            return Err(Status::OutputTooSmall);
        }
        Err(failure) => return Err(unshield_status(failure)),
    };
    // SAFETY: as above.
    unsafe { admission::put(written, len) };
    Ok(())
}

/// Admits the scratch buffer of a Shield operation.
fn admit_scratch(scratch: Scratch) -> Result<NonNull<ciphertext::Scratch>, Status> {
    let bytes = scratch.admit::<SHIELD_SCRATCH_BYTES>(SHIELD_SCRATCH_ALIGNMENT)?;
    Ok(bytes.cast())
}

/// Admits the full Shield scratch buffer and narrows it to the leading `kem::Scratch`.
fn admit_kem_scratch(scratch: Scratch) -> Result<NonNull<kem::Scratch>, Status> {
    const {
        assert!(
            size_of::<kem::Scratch>() <= SHIELD_SCRATCH_BYTES
                && align_of::<kem::Scratch>() <= SHIELD_SCRATCH_ALIGNMENT,
            "kem::Scratch fits at the start of ciphertext::Scratch",
        );
    }
    Ok(admit_scratch(scratch)?.cast())
}

/// The status of a rejected encapsulation key.
const fn encapsulation_key_status(failure: EncapsulationKeyError) -> Status {
    match failure {
        EncapsulationKeyError::NonCanonical => Status::ShieldInvalidKey,
    }
}

/// The status of a rejected decapsulation key.
const fn decapsulation_key_status(failure: DecapsulationKeyError) -> Status {
    match failure {
        DecapsulationKeyError::HashMismatch
        | DecapsulationKeyError::NonCanonical
        | DecapsulationKeyError::NonCanonicalEncapsulationKey => Status::ShieldInvalidKey,
    }
}

/// The status of a failed unsealing.
const fn unshield_status(failure: UnshieldError) -> Status {
    match failure {
        UnshieldError::InvalidKey(_) => Status::ShieldInvalidKey,
        UnshieldError::CiphertextTooShort | UnshieldError::InvalidKemLength => {
            Status::ShieldCiphertextMalformed
        }
        UnshieldError::TagMismatch => Status::ShieldAuthenticationFailed,
        UnshieldError::MessageTooLong => Status::InvalidArgument,
        UnshieldError::KeyHashMismatch => Status::ShieldKeyHashMismatch,
        UnshieldError::OutputTooSmall { required: _ } => Status::OutputTooSmall,
    }
}

#[cfg(test)]
mod tests;
