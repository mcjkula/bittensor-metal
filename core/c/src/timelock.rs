//! The timelock exports: drand quicknet rounds and pulses, timelock encryption and decryption,
//! and the weights payload, with the mirrors of the header's timelock carriers.

use core::fmt;
use core::ptr::NonNull;

use crypto::hash::sha2;
use timelock::aes_gcm;
use timelock::bls12_381::field::{self, InverseError};
use timelock::bls12_381::group::{self, g2};
use timelock::ibe::{self, CiphertextLenError, DecryptError, EncryptError};
use timelock::quicknet::{self, RoundTimeError, VerifyError};

use crate::admission;
use crate::status::Status;

pub mod encryption;
pub mod scratch;
pub mod weights;

/// A drand public key, a compressed G2 point (`BittensorMetalDrandPublicKey`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct DrandPublicKey {
    /// The compressed point.
    pub bytes: [u8; g2::COMPRESSED_BYTES],
}

/// A drand signature, a compressed G1 point (`BittensorMetalDrandSignature`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct DrandSignature {
    /// The compressed point.
    pub bytes: [u8; field::FP_BYTES],
}

/// The randomness of a drand pulse (`BittensorMetalDrandRandomness`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct DrandRandomness {
    /// The SHA-256 digest of the signature.
    pub bytes: [u8; sha2::SHA256_DIGEST_BYTES],
}

/// One drand Quicknet pulse (`BittensorMetalDrandPulse`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct DrandPulse {
    /// The compressed G2 beacon public key.
    pub public_key: DrandPublicKey,
    /// The compressed G1 signature of `round`.
    pub signature: DrandSignature,
    /// The beacon round.
    pub round: u64,
    /// The SHA-256 digest of `signature`.
    pub randomness: DrandRandomness,
}

/// The secrets of one timelock encryption (`BittensorMetalTimelockEncryptionEntropy`).
#[repr(C)]
pub struct EncryptionEntropy {
    /// The `FullIdent` scalar, little-endian.
    pub scalar_le: [u8; field::FR_BYTES],
    /// The AES-256 key.
    pub aes_key: [u8; aes_gcm::KEY_BYTES],
    /// The AES-GCM nonce.
    pub nonce: [u8; aes_gcm::NONCE_BYTES],
}

impl fmt::Debug for EncryptionEntropy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EncryptionEntropy(<redacted>)")
    }
}

const _: () = assert!(
    size_of::<DrandPublicKey>() == g2::COMPRESSED_BYTES
        && size_of::<DrandSignature>() == field::FP_BYTES
        && size_of::<DrandRandomness>() == sha2::SHA256_DIGEST_BYTES
        && size_of::<DrandPulse>()
            == g2::COMPRESSED_BYTES
                + field::FP_BYTES
                + size_of::<u64>()
                + sha2::SHA256_DIGEST_BYTES
        && align_of::<DrandPulse>() == align_of::<u64>()
        && size_of::<EncryptionEntropy>()
            == field::FR_BYTES + aes_gcm::KEY_BYTES + aes_gcm::NONCE_BYTES
        && align_of::<DrandPublicKey>() == 1
        && align_of::<DrandSignature>() == 1
        && align_of::<DrandRandomness>() == 1
        && align_of::<EncryptionEntropy>() == 1,
    "timelock carrier layouts"
);

/// Returns the timelock encryption scratch size in bytes.
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-size getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_timelock_scratch_len() -> usize {
    scratch::SCRATCH_BYTES
}

/// Returns the timelock encryption scratch alignment in bytes.
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-alignment getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_timelock_scratch_align() -> usize {
    scratch::SCRATCH_ALIGNMENT
}

/// Returns the timelock decryption scratch size in bytes.
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-size getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_timelock_decrypt_scratch_len() -> usize {
    scratch::DECRYPT_SCRATCH_BYTES
}

/// Returns the timelock decryption scratch alignment in bytes.
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-alignment getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_timelock_decrypt_scratch_align() -> usize {
    scratch::SCRATCH_ALIGNMENT
}

/// Returns the timelock pulse verification scratch size in bytes.
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-size getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_timelock_pulse_scratch_len() -> usize {
    scratch::PULSE_SCRATCH_BYTES
}

/// Returns the timelock pulse verification scratch alignment in bytes.
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-alignment getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_timelock_pulse_scratch_align() -> usize {
    scratch::SCRATCH_ALIGNMENT
}

/// Writes to `output_round` the first quicknet round published at or after `unix_seconds`.
///
/// # Safety
///
/// `output_round`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_timelock_round_derive(
    unix_seconds: u64,
    output_round: Option<NonNull<u64>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { round_derive(unix_seconds, output_round) })
}

/// [`bittensor_metal_timelock_round_derive`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_timelock_round_derive`].
unsafe fn round_derive(
    unix_seconds: u64,
    output_round: Option<NonNull<u64>>,
) -> Result<(), Status> {
    let output = admission::admitted(output_round)?;
    // SAFETY: the pointer is admitted, and the caller guarantees it is valid for a write.
    unsafe { admission::put(output, quicknet::round_at(unix_seconds)) };
    Ok(())
}

/// Writes to `out_unix_seconds` the time at which the quicknet round `round` is published.
///
/// # Safety
///
/// `out_unix_seconds`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_timelock_round_time_derive(
    round: u64,
    out_unix_seconds: Option<NonNull<u64>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { round_time_derive(round, out_unix_seconds) })
}

/// [`bittensor_metal_timelock_round_time_derive`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_timelock_round_time_derive`].
unsafe fn round_time_derive(
    round: u64,
    out_unix_seconds: Option<NonNull<u64>>,
) -> Result<(), Status> {
    let output = admission::admitted(out_unix_seconds)?;
    let unix_seconds = quicknet::round_time(round).map_err(|failure| match failure {
        RoundTimeError::InvalidRound => Status::TimelockInvalidRound,
        RoundTimeError::Overflow => Status::TimelockArithmeticFailed,
    })?;
    // SAFETY: the pointer is admitted, and the caller guarantees it is valid for a write.
    unsafe { admission::put(output, unix_seconds) };
    Ok(())
}

/// Writes to `out_required` the length of the ciphertext of a message of `plaintext_length` bytes.
///
/// # Safety
///
/// `out_required`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_timelock_ciphertext_size(
    plaintext_length: usize,
    out_required: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { ciphertext_size(plaintext_length, out_required) })
}

/// [`bittensor_metal_timelock_ciphertext_size`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_timelock_ciphertext_size`].
unsafe fn ciphertext_size(
    plaintext_length: usize,
    out_required: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let output = admission::admitted(out_required)?;
    let len = ibe::ciphertext_len(plaintext_length).map_err(|failure| match failure {
        CiphertextLenError::LengthOverflow | CiphertextLenError::MessageTooLong => {
            Status::InvalidArgument
        }
    })?;
    // SAFETY: the pointer is admitted, and the caller guarantees it is valid for a write.
    unsafe { admission::put(output, len) };
    Ok(())
}

/// The status for a point that does not decode.
const fn decode_status(failure: group::DecodeError) -> Status {
    match failure {
        group::DecodeError::InvalidLength
        | group::DecodeError::MissingCompression
        | group::DecodeError::InvalidInfinity
        | group::DecodeError::NonCanonical
        | group::DecodeError::NoSquareRoot
        | group::DecodeError::NotInSubgroup => Status::TimelockMalformed,
    }
}

/// The status for an inversion that meets zero.
const fn inverse_status(failure: InverseError) -> Status {
    match failure {
        InverseError::NotInvertible => Status::TimelockArithmeticFailed,
    }
}

/// The status for a pulse that does not verify.
const fn verify_status(failure: VerifyError) -> Status {
    match failure {
        VerifyError::InvalidRound => Status::TimelockInvalidRound,
        VerifyError::Decode(decode) => decode_status(decode),
        VerifyError::InfinityPublicKey => Status::TimelockMalformed,
        VerifyError::InfinitySignature
        | VerifyError::RandomnessMismatch
        | VerifyError::PairingMismatch => Status::TimelockVerificationFailed,
        VerifyError::Pairing(inverse) => inverse_status(inverse),
    }
}

/// The status for a message that is not encrypted; the required length of a short output is
/// written separately.
const fn encrypt_status(failure: EncryptError) -> Status {
    match failure {
        EncryptError::LengthOverflow
        | EncryptError::MessageTooLong
        | EncryptError::InvalidAesKey => Status::InvalidArgument,
        EncryptError::OutputTooSmall { required: _ } => Status::OutputTooSmall,
        EncryptError::InvalidRound => Status::TimelockInvalidRound,
        EncryptError::PublicKey(decode) => decode_status(decode),
        EncryptError::InfinityPublicKey => Status::TimelockMalformed,
        EncryptError::InvalidScalar => Status::TimelockInvalidScalar,
        EncryptError::Pairing(inverse) => inverse_status(inverse),
    }
}

/// The status for a ciphertext that is not decrypted; the required length of a short output is
/// written separately.
const fn decrypt_status(failure: DecryptError) -> Status {
    match failure {
        DecryptError::Ciphertext(_) => Status::TimelockMalformed,
        DecryptError::OutputTooSmall { required: _ } => Status::OutputTooSmall,
        DecryptError::Pulse(verify) => verify_status(verify),
        DecryptError::Pairing(inverse) => inverse_status(inverse),
        DecryptError::FullIdentMismatch => Status::TimelockFullIdentMismatch,
        DecryptError::TagMismatch => Status::TimelockAuthenticationFailed,
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::{format, vec};
    use core::mem;

    use timelock::bls12_381::group::DecodeError;
    use timelock::ibe::CiphertextError;
    use timelock::ibe::memory::{DecryptMemory as _, EncryptMemory as _};

    use super::*;
    use crate::slice::Scratch;
    use crate::timelock::scratch::{self, LentEncryptScratch, LentPhases};

    /// The quicknet genesis time, `BITTENSOR_METAL_TIMELOCK_QUICKNET_GENESIS_TIME`.
    const GENESIS: u64 = 1_692_803_367;
    const UNTOUCHED: u64 = 0xA5A5;

    fn round_of(unix_seconds: u64) -> (Status, u64) {
        let mut output = UNTOUCHED;
        // SAFETY: the output is valid for a write.
        let status = unsafe {
            bittensor_metal_timelock_round_derive(unix_seconds, Some(NonNull::from(&mut output)))
        };
        (status, output)
    }

    fn time_of(round: u64) -> (Status, u64) {
        let mut output = UNTOUCHED;
        // SAFETY: the output is valid for a write.
        let status = unsafe {
            bittensor_metal_timelock_round_time_derive(round, Some(NonNull::from(&mut output)))
        };
        (status, output)
    }

    fn size_of_ciphertext(len: usize) -> (Status, usize) {
        let mut output = 0xA5A5_usize;
        // SAFETY: the output is valid for a write.
        let status = unsafe {
            bittensor_metal_timelock_ciphertext_size(len, Some(NonNull::from(&mut output)))
        };
        (status, output)
    }

    #[test]
    fn scratch_sizes_and_alignments_are_the_header_constants() {
        assert_eq!(bittensor_metal_timelock_scratch_len(), scratch::SCRATCH_BYTES);
        assert_eq!(bittensor_metal_timelock_decrypt_scratch_len(), scratch::DECRYPT_SCRATCH_BYTES);
        assert_eq!(bittensor_metal_timelock_pulse_scratch_len(), scratch::PULSE_SCRATCH_BYTES);
        assert_eq!(bittensor_metal_timelock_scratch_align(), scratch::SCRATCH_ALIGNMENT);
        assert_eq!(bittensor_metal_timelock_decrypt_scratch_align(), scratch::SCRATCH_ALIGNMENT);
        assert_eq!(bittensor_metal_timelock_pulse_scratch_align(), scratch::SCRATCH_ALIGNMENT);
    }

    #[test]
    fn rounds_and_round_times_around_genesis() {
        assert_eq!(round_of(0), (Status::Ok, 1));
        assert_eq!(round_of(GENESIS - 1), (Status::Ok, 1));
        assert_eq!(round_of(GENESIS), (Status::Ok, 1));
        assert_eq!(round_of(GENESIS + 1), (Status::Ok, 2));
        assert_eq!(round_of(GENESIS + 2997), (Status::Ok, 1000));
        assert_eq!(time_of(1), (Status::Ok, GENESIS));
        assert_eq!(time_of(2), (Status::Ok, GENESIS + 3));
        assert_eq!(time_of(1000), (Status::Ok, GENESIS + 2997));
        assert_eq!(time_of(0), (Status::TimelockInvalidRound, UNTOUCHED));
        assert_eq!(time_of(u64::MAX), (Status::TimelockArithmeticFailed, UNTOUCHED));
    }

    #[test]
    fn rounds_reject_a_null_output() {
        // SAFETY: a null output is rejected before any write.
        let round = unsafe { bittensor_metal_timelock_round_derive(GENESIS, None) };
        // SAFETY: as above.
        let time = unsafe { bittensor_metal_timelock_round_time_derive(1, None) };
        // SAFETY: as above.
        let size = unsafe { bittensor_metal_timelock_ciphertext_size(2, None) };
        assert_eq!([round, time, size], [Status::InvalidArgument; 3]);
    }

    #[test]
    fn ciphertext_sizes_are_exact_and_bounded() {
        assert_eq!(size_of_ciphertext(0), (Status::Ok, 244));
        assert_eq!(size_of_ciphertext(2), (Status::Ok, 246));
        assert_eq!(size_of_ciphertext(usize::MAX), (Status::InvalidArgument, 0xA5A5));
        assert_eq!(size_of_ciphertext(usize::MAX - 243), (Status::InvalidArgument, 0xA5A5));
    }

    #[test]
    fn every_point_decode_failure_is_malformed() {
        for failure in [
            DecodeError::InvalidLength,
            DecodeError::MissingCompression,
            DecodeError::InvalidInfinity,
            DecodeError::NonCanonical,
            DecodeError::NoSquareRoot,
            DecodeError::NotInSubgroup,
        ] {
            assert_eq!(decode_status(failure), Status::TimelockMalformed);
        }
    }

    #[test]
    fn every_pulse_failure_maps_to_expected_status() {
        let pairs = [
            (VerifyError::InvalidRound, Status::TimelockInvalidRound),
            (VerifyError::Decode(DecodeError::NoSquareRoot), Status::TimelockMalformed),
            (VerifyError::InfinityPublicKey, Status::TimelockMalformed),
            (VerifyError::InfinitySignature, Status::TimelockVerificationFailed),
            (VerifyError::RandomnessMismatch, Status::TimelockVerificationFailed),
            (VerifyError::PairingMismatch, Status::TimelockVerificationFailed),
            (VerifyError::Pairing(InverseError::NotInvertible), Status::TimelockArithmeticFailed),
        ];
        for (failure, expected) in pairs {
            assert_eq!(verify_status(failure), expected);
        }
    }

    #[test]
    fn every_encryption_failure_maps_to_expected_status() {
        let pairs = [
            (EncryptError::LengthOverflow, Status::InvalidArgument),
            (EncryptError::MessageTooLong, Status::InvalidArgument),
            (EncryptError::InvalidAesKey, Status::InvalidArgument),
            (EncryptError::OutputTooSmall { required: 3 }, Status::OutputTooSmall),
            (EncryptError::InvalidRound, Status::TimelockInvalidRound),
            (EncryptError::PublicKey(DecodeError::NotInSubgroup), Status::TimelockMalformed),
            (EncryptError::InfinityPublicKey, Status::TimelockMalformed),
            (EncryptError::InvalidScalar, Status::TimelockInvalidScalar),
            (EncryptError::Pairing(InverseError::NotInvertible), Status::TimelockArithmeticFailed),
        ];
        for (failure, expected) in pairs {
            assert_eq!(encrypt_status(failure), expected);
        }
    }

    #[test]
    fn every_decryption_failure_maps_to_expected_status() {
        let ciphertext = [
            CiphertextError::UnexpectedEnd,
            CiphertextError::LengthOverflow,
            CiphertextError::Point(DecodeError::InvalidInfinity),
            CiphertextError::InvalidVLength,
            CiphertextError::InvalidWLength,
            CiphertextError::TagMissing,
            CiphertextError::InvalidNonceLength,
            CiphertextError::MessageTooLong,
            CiphertextError::UnsupportedCipherSuite,
        ];
        for failure in ciphertext {
            assert_eq!(
                decrypt_status(DecryptError::Ciphertext(failure)),
                Status::TimelockMalformed
            );
        }
        let pairs = [
            (DecryptError::OutputTooSmall { required: 3 }, Status::OutputTooSmall),
            (
                DecryptError::Pulse(VerifyError::RandomnessMismatch),
                Status::TimelockVerificationFailed,
            ),
            (DecryptError::Pairing(InverseError::NotInvertible), Status::TimelockArithmeticFailed),
            (DecryptError::FullIdentMismatch, Status::TimelockFullIdentMismatch),
            (DecryptError::TagMismatch, Status::TimelockAuthenticationFailed),
        ];
        for (failure, expected) in pairs {
            assert_eq!(decrypt_status(failure), expected);
        }
    }

    #[test]
    fn encryption_entropy_redacts_debug_output() {
        let entropy =
            EncryptionEntropy { scalar_le: [0x11; 32], aes_key: [0x22; 32], nonce: [0x33; 12] };
        assert_eq!(format!("{entropy:?}"), "EncryptionEntropy(<redacted>)");
    }

    #[test]
    #[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
    fn timelock_scratch_accepts_uninit_buffers() {
        let separated = admission::separate([], []).unwrap();
        let mut raw_enc = vec![mem::MaybeUninit::<u64>::uninit(); scratch::SCRATCH_BYTES / 8];
        let enc_scratch = Scratch { ptr: raw_enc.as_mut_ptr().cast(), len: scratch::SCRATCH_BYTES };
        let enc_start =
            enc_scratch.admit::<{ scratch::SCRATCH_BYTES }>(scratch::SCRATCH_ALIGNMENT).unwrap();
        // SAFETY: `raw_enc` is aligned, sized for `SCRATCH_BYTES`, and exclusively lent.
        let mut lent_enc = unsafe { LentEncryptScratch::new(enc_start, separated) };
        let _ = lent_enc.reduction();
        let _ = lent_enc.scalar_and_projective();
        let _ = lent_enc.encoded();

        let mut raw_dec =
            vec![mem::MaybeUninit::<u64>::uninit(); scratch::DECRYPT_SCRATCH_BYTES / 8];
        let dec_scratch =
            Scratch { ptr: raw_dec.as_mut_ptr().cast(), len: scratch::DECRYPT_SCRATCH_BYTES };
        let dec_start = dec_scratch
            .admit::<{ scratch::DECRYPT_SCRATCH_BYTES }>(scratch::SCRATCH_ALIGNMENT)
            .unwrap();
        // SAFETY: `raw_dec` is aligned, sized for `DECRYPT_SCRATCH_BYTES`, and exclusively lent.
        let mut lent_dec = unsafe { LentPhases::new(dec_start, separated) };
        let _ = lent_dec.scalar();
        let _ = lent_dec.pairing();
        let _ = lent_dec.aes_gcm();
    }
}
