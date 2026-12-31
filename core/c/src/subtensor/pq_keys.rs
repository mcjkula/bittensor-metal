//! Subtensor `v607` `pallet-pq-keys` C API exports.
//!
//! Covers commitments, deterministic key and seed derivation, migrated transaction payloads, P-384
//! rolling and transition prehashes, binding payloads ([`bind`]), and `SubtensorSignature`
//! (`3..=8`) signed v4 extrinsic encoding ([`extrinsic`]). Link-isolated from every classical
//! closure (`0 B` PQ/P-384 retained when unreferenced).

use core::ptr::NonNull;

use bittensor_crypto::p384;
use bittensor_runtime::message::Payload;
use bittensor_subtensor::pq_keys::{self, KeyAlg};

use crate::admission;
use crate::crypto::account_ids::AccountId32;
use crate::crypto::ecdsa::H256;
use crate::crypto::mldsa::MlDsa65Seed;
use crate::crypto::mldsa44::MlDsa44Seed;
use crate::crypto::p384::{P384Prehash, P384PrivateKey};
use crate::crypto::slhdsa::SlhDsaShake128sSeed;
use crate::crypto::sr25519::Sr25519MiniSecret;
use crate::range::{Extent, Separated};
use crate::slice::{MutSlice, Slice};
use crate::status::Status;

pub mod bind;
pub mod extrinsic;
#[cfg(test)]
mod tests;

/// Mirror of `BtKeyCommitment` (`alg: u8` + `hash: BtH256`, `33` bytes, alignment `1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct CKeyCommitment {
    /// `BtKeyAlg` SCALE discriminant (`0=P384Rolling, 1=MlDsa65, 2=SlhDsaShake128s, 3=MlDsa44`).
    pub alg: u8,
    /// `BLAKE2b-256(KEY_COMMITMENT_DOMAIN || [alg.protocol_byte()] || public_key)`.
    pub hash: H256,
}

/// Mirror of `BtSubtensorMigratedPayload` (`call`, `extension`, `implicit`, `account`).
///
/// Pointer-aligned slices come first and `AccountId32` (`32` bytes) comes last so the struct has
/// zero internal or trailing padding on both 32-bit and 64-bit targets.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct SubtensorMigratedPayload {
    /// SCALE-encoded call bytes.
    pub call: Slice,
    /// SCALE-encoded transaction extension bytes.
    pub extension: Slice,
    /// SCALE-encoded implicit extension bytes.
    pub implicit: Slice,
    /// Permanent 32-byte account identifier matching `MultiAddress::Id`.
    pub account: AccountId32,
}

const _: () = assert!(
    size_of::<CKeyCommitment>() == 33
        && align_of::<CKeyCommitment>() == 1
        && size_of::<SubtensorMigratedPayload>() == 3 * size_of::<Slice>() + 32,
    "pq_keys C carriers have zero padding on every target ABI",
);

/// Computes `pallet-pq-keys::key_commitment(alg, public_key)` into `*output_commitment`.
///
/// # Safety
///
/// `public_key` lends readable bytes; `output_commitment`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_pq_keys_commitment(
    alg: u8,
    public_key: Slice,
    output_commitment: Option<NonNull<CKeyCommitment>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { commitment(alg, public_key, output_commitment) })
}

/// Derives the 32-byte ML-DSA-65 seed `xi` from a 32-byte Substrate `*mini_secret`.
///
/// # Safety
///
/// `mini_secret`, when not null, is readable; `output_seed`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_pq_keys_derive_mldsa65_seed(
    mini_secret: Option<NonNull<Sr25519MiniSecret>>,
    output_seed: Option<NonNull<MlDsa65Seed>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { derive_mldsa65_seed(mini_secret, output_seed) })
}

/// Derives the 32-byte ML-DSA-44 seed `xi` from a 32-byte Substrate `*mini_secret`.
///
/// # Safety
///
/// `mini_secret`, when not null, is readable; `output_seed`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_pq_keys_derive_mldsa44_seed(
    mini_secret: Option<NonNull<Sr25519MiniSecret>>,
    output_seed: Option<NonNull<MlDsa44Seed>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { derive_mldsa44_seed(mini_secret, output_seed) })
}

/// Derives the 48-byte `SLH-DSA-SHAKE-128s` seed from a 32-byte Substrate `*mini_secret`.
///
/// # Safety
///
/// `mini_secret`, when not null, is readable; `output_seed`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_pq_keys_derive_slhdsa_seed(
    mini_secret: Option<NonNull<Sr25519MiniSecret>>,
    output_seed: Option<NonNull<SlhDsaShake128sSeed>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { derive_slhdsa_seed(mini_secret, output_seed) })
}

/// Derives the deterministic P-384 rolling private key at `index` from `seed`.
///
/// # Safety
///
/// `seed` lends readable bytes; `output_private_key`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_pq_keys_derive_p384_scalar(
    seed: Slice,
    index: u32,
    output_private_key: Option<NonNull<P384PrivateKey>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { derive_p384_scalar(seed, index, output_private_key) })
}

/// Writes the `v607` migrated transaction payload `(MIGRATED_TX_DOMAIN, account, call, extension,
/// implicit)` into `output`.
///
/// # Safety
///
/// `payload`, when not null, is readable along with its slices; `output` describes writable bytes;
/// `output_written`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_pq_keys_migrated_payload_encode(
    payload: Option<NonNull<SubtensorMigratedPayload>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { migrated_payload_encode(payload, output, output_written) })
}

/// Computes the 48-byte SHA-384 prehash for `SubtensorSignature::P384Rolling`.
///
/// # Safety
///
/// `payload` and `next_hash`, when not null, are readable; `output_prehash`, when not null, is
/// writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_pq_keys_p384_rolling_prehash(
    payload: Option<NonNull<SubtensorMigratedPayload>>,
    next_hash: Option<NonNull<H256>>,
    output_prehash: Option<NonNull<P384Prehash>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { p384_rolling_prehash(payload, next_hash, output_prehash) })
}

/// Computes the 48-byte SHA-384 prehash for `SubtensorSignature::P384RollingTransition`.
///
/// # Safety
///
/// `payload` and `next_hash`, when not null, are readable; `output_prehash`, when not null, is
/// writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_pq_keys_p384_transition_prehash(
    payload: Option<NonNull<SubtensorMigratedPayload>>,
    next_alg: u8,
    next_hash: Option<NonNull<H256>>,
    output_prehash: Option<NonNull<P384Prehash>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        p384_transition_prehash(payload, next_alg, next_hash, output_prehash)
    })
}

/// [`bt_subtensor_pq_keys_commitment`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_pq_keys_commitment`].
unsafe fn commitment(
    alg: u8,
    public_key: Slice,
    output_commitment: Option<NonNull<CKeyCommitment>>,
) -> Result<(), Status> {
    let alg = KeyAlg::parse_scale_index(alg).ok_or(Status::InvalidArgument)?;
    let output_commitment = admission::admitted(output_commitment)?;
    // SAFETY: the caller lends `public_key` readable for the call.
    let public_bytes = unsafe { admission::input(public_key) }?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output_commitment))], [public_key.extent()])?;
    let computed = pq_keys::key_commitment(alg, public_bytes);
    // SAFETY: `output_commitment` is admitted and separated from `public_key`.
    unsafe {
        admission::put(
            output_commitment,
            CKeyCommitment { alg: computed.alg.scale_index(), hash: H256 { bytes: computed.hash } },
        );
    }
    Ok(())
}

/// [`bt_subtensor_pq_keys_derive_mldsa65_seed`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_pq_keys_derive_mldsa65_seed`].
unsafe fn derive_mldsa65_seed(
    mini_secret: Option<NonNull<Sr25519MiniSecret>>,
    output_seed: Option<NonNull<MlDsa65Seed>>,
) -> Result<(), Status> {
    let mini_secret = admission::admitted(mini_secret)?;
    let mut output_seed = admission::admitted(output_seed)?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output_seed))],
        [Extent::pointee(Some(mini_secret))],
    )?;
    // SAFETY: `mini_secret` is admitted and separated from output; alignment is 1.
    let Sr25519MiniSecret { bytes } = unsafe { mini_secret.as_ref() };
    // SAFETY: `output_seed` is admitted, separated, alignment 1, and derivation is infallible.
    unsafe { output_seed.as_ptr().write_bytes(0, 1) };
    // SAFETY: `output_seed` is initialized and exclusively lent.
    let target = unsafe { output_seed.as_mut() };
    pq_keys::derive_ml_dsa_65_seed(bytes, &mut target.bytes);
    Ok(())
}

/// [`bt_subtensor_pq_keys_derive_mldsa44_seed`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_pq_keys_derive_mldsa44_seed`].
unsafe fn derive_mldsa44_seed(
    mini_secret: Option<NonNull<Sr25519MiniSecret>>,
    output_seed: Option<NonNull<MlDsa44Seed>>,
) -> Result<(), Status> {
    let mini_secret = admission::admitted(mini_secret)?;
    let mut output_seed = admission::admitted(output_seed)?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output_seed))],
        [Extent::pointee(Some(mini_secret))],
    )?;
    // SAFETY: `mini_secret` is admitted and separated from output; alignment is 1.
    let Sr25519MiniSecret { bytes } = unsafe { mini_secret.as_ref() };
    // SAFETY: `output_seed` is admitted, separated, alignment 1, and derivation is infallible.
    unsafe { output_seed.as_ptr().write_bytes(0, 1) };
    // SAFETY: `output_seed` is initialized and exclusively lent.
    let target = unsafe { output_seed.as_mut() };
    pq_keys::derive_ml_dsa_44_seed(bytes, &mut target.bytes);
    Ok(())
}

/// [`bt_subtensor_pq_keys_derive_slhdsa_seed`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_pq_keys_derive_slhdsa_seed`].
unsafe fn derive_slhdsa_seed(
    mini_secret: Option<NonNull<Sr25519MiniSecret>>,
    output_seed: Option<NonNull<SlhDsaShake128sSeed>>,
) -> Result<(), Status> {
    let mini_secret = admission::admitted(mini_secret)?;
    let mut output_seed = admission::admitted(output_seed)?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output_seed))],
        [Extent::pointee(Some(mini_secret))],
    )?;
    // SAFETY: `mini_secret` is admitted and separated from output; alignment is 1.
    let Sr25519MiniSecret { bytes } = unsafe { mini_secret.as_ref() };
    // SAFETY: `output_seed` is admitted, separated, alignment 1, and derivation is infallible.
    unsafe { output_seed.as_ptr().write_bytes(0, 1) };
    // SAFETY: `output_seed` is initialized and exclusively lent.
    let target = unsafe { output_seed.as_mut() };
    pq_keys::derive_slh_dsa_shake_128s_seed(bytes, &mut target.bytes);
    Ok(())
}

/// [`bt_subtensor_pq_keys_derive_p384_scalar`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_pq_keys_derive_p384_scalar`].
unsafe fn derive_p384_scalar(
    seed: Slice,
    index: u32,
    output_private_key: Option<NonNull<P384PrivateKey>>,
) -> Result<(), Status> {
    let mut output_private_key = admission::admitted(output_private_key)?;
    // SAFETY: the caller lends `seed` readable for the call.
    let seed_bytes = unsafe { admission::input(seed) }?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output_private_key))], [seed.extent()])?;
    let mut key = p384::PrivateKey::ZERO;
    if !pq_keys::derive_p384_scalar(seed_bytes, index, &mut key) {
        return Err(Status::CryptoMalformed);
    }
    // SAFETY: `output_private_key` is admitted, separated, alignment 1, and infallible from here.
    unsafe { output_private_key.as_ptr().write_bytes(0, 1) };
    // SAFETY: `output_private_key` is initialized and exclusively lent.
    let target = unsafe { output_private_key.as_mut() };
    // reason: both arrays have fixed length `p384::PRIVATE_KEY_BYTES`.
    for (slot, &byte) in target.bytes.iter_mut().zip(key.expose_secret().iter()) {
        *slot = byte;
    }
    Ok(())
}

/// [`bt_subtensor_pq_keys_migrated_payload_encode`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_pq_keys_migrated_payload_encode`].
unsafe fn migrated_payload_encode(
    payload: Option<NonNull<SubtensorMigratedPayload>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let payload_ptr = admission::admitted_struct(payload)?;
    let output_written = admission::admitted_struct(output_written)?;
    // SAFETY: `payload_ptr` is admitted, aligned, and readable for the call.
    let carrier = unsafe { payload_ptr.as_ref() };
    // SAFETY: the caller lends each slice readable for the call.
    let call_bytes = unsafe { admission::input(carrier.call) }?;
    // SAFETY: as above.
    let extension_bytes = unsafe { admission::input(carrier.extension) }?;
    // SAFETY: as above.
    let implicit_bytes = unsafe { admission::input(carrier.implicit) }?;
    let separated = admission::separate(
        [output.extent(), Extent::pointee(Some(output_written))],
        [
            Extent::pointee(Some(payload_ptr)),
            carrier.call.extent(),
            carrier.extension.extent(),
            carrier.implicit.extent(),
        ],
    )?;
    let parsed = Payload { call: call_bytes, extension: extension_bytes, implicit: implicit_bytes };
    let required = pq_keys::migrated_payload_len(&parsed).ok_or(Status::InvalidArgument)?;
    // SAFETY: `output_written` is admitted and separated from every input.
    unsafe { admission::put(output_written, required) };
    if output.len < required {
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: `output` has at least `required` writable bytes separated from all inputs.
    let target = unsafe { admission::output_zeroed(output, required, separated) }?;
    let written = pq_keys::write_migrated_payload(&carrier.account.bytes, &parsed, target)
        .map_err(|_buffer_error| Status::OutputTooSmall)?;
    // SAFETY: `output_written` is admitted and separated.
    unsafe { admission::put(output_written, written) };
    Ok(())
}

/// [`bt_subtensor_pq_keys_p384_rolling_prehash`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_pq_keys_p384_rolling_prehash`].
unsafe fn p384_rolling_prehash(
    payload: Option<NonNull<SubtensorMigratedPayload>>,
    next_hash: Option<NonNull<H256>>,
    output_prehash: Option<NonNull<P384Prehash>>,
) -> Result<(), Status> {
    let payload_ptr = admission::admitted_struct(payload)?;
    let next_hash = admission::admitted(next_hash)?;
    let output_prehash = admission::admitted(output_prehash)?;
    // SAFETY: `payload_ptr` is admitted, aligned, and readable for the call.
    let carrier = unsafe { payload_ptr.as_ref() };
    // SAFETY: the caller lends each slice readable for the call.
    let call_bytes = unsafe { admission::input(carrier.call) }?;
    // SAFETY: as above.
    let extension_bytes = unsafe { admission::input(carrier.extension) }?;
    // SAFETY: as above.
    let implicit_bytes = unsafe { admission::input(carrier.implicit) }?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output_prehash))],
        [
            Extent::pointee(Some(payload_ptr)),
            carrier.call.extent(),
            carrier.extension.extent(),
            carrier.implicit.extent(),
            Extent::pointee(Some(next_hash)),
        ],
    )?;
    // SAFETY: `next_hash` is admitted and separated; alignment is 1.
    let H256 { bytes: next_bytes } = unsafe { next_hash.as_ref() };
    let parsed = Payload { call: call_bytes, extension: extension_bytes, implicit: implicit_bytes };
    let mut digest = [0_u8; p384::PREHASH_BYTES];
    pq_keys::sign::p384_rolling_prehash(&carrier.account.bytes, &parsed, next_bytes, &mut digest);
    // SAFETY: `output_prehash` is admitted and separated from every input.
    unsafe { admission::put(output_prehash, P384Prehash { bytes: digest }) };
    Ok(())
}

/// [`bt_subtensor_pq_keys_p384_transition_prehash`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_pq_keys_p384_transition_prehash`].
unsafe fn p384_transition_prehash(
    payload: Option<NonNull<SubtensorMigratedPayload>>,
    next_alg: u8,
    next_hash: Option<NonNull<H256>>,
    output_prehash: Option<NonNull<P384Prehash>>,
) -> Result<(), Status> {
    let alg = KeyAlg::parse_scale_index(next_alg).ok_or(Status::InvalidArgument)?;
    let payload_ptr = admission::admitted_struct(payload)?;
    let next_hash = admission::admitted(next_hash)?;
    let output_prehash = admission::admitted(output_prehash)?;
    // SAFETY: `payload_ptr` is admitted, aligned, and readable for the call.
    let carrier = unsafe { payload_ptr.as_ref() };
    // SAFETY: the caller lends each slice readable for the call.
    let call_bytes = unsafe { admission::input(carrier.call) }?;
    // SAFETY: as above.
    let extension_bytes = unsafe { admission::input(carrier.extension) }?;
    // SAFETY: as above.
    let implicit_bytes = unsafe { admission::input(carrier.implicit) }?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output_prehash))],
        [
            Extent::pointee(Some(payload_ptr)),
            carrier.call.extent(),
            carrier.extension.extent(),
            carrier.implicit.extent(),
            Extent::pointee(Some(next_hash)),
        ],
    )?;
    // SAFETY: `next_hash` is admitted and separated; alignment is 1.
    let H256 { bytes: next_bytes } = unsafe { next_hash.as_ref() };
    let parsed = Payload { call: call_bytes, extension: extension_bytes, implicit: implicit_bytes };
    let mut digest = [0_u8; p384::PREHASH_BYTES];
    pq_keys::sign::p384_transition_prehash(
        &carrier.account.bytes,
        &parsed,
        alg.protocol_byte(),
        next_bytes,
        &mut digest,
    );
    // SAFETY: `output_prehash` is admitted and separated from every input.
    unsafe { admission::put(output_prehash, P384Prehash { bytes: digest }) };
    Ok(())
}

/// Writes `bytes` into `output` after publishing `bytes.len()` to `output_written`.
///
/// # Safety
///
/// `output` and `output_written` are admitted, writable, and separated from every input.
pub(crate) unsafe fn write_checked(
    output: MutSlice,
    output_written: NonNull<usize>,
    bytes: &[u8],
    separated: Separated,
) -> Result<(), Status> {
    // SAFETY: `output_written` is admitted and separated.
    unsafe { admission::put(output_written, bytes.len()) };
    if output.len < bytes.len() {
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: `output` has at least `bytes.len()` writable bytes separated from `bytes`.
    let target = unsafe { admission::output_zeroed(output, bytes.len(), separated) }?;
    // reason: `target` was admitted with exact length `bytes.len()`.
    for (slot, &byte) in target.iter_mut().zip(bytes.iter()) {
        *slot = byte;
    }
    Ok(())
}
