//! Universal laws for Quicknet round arithmetic, AES-GCM and timelock ciphertext length bounds,
//! error conversions, and pure constant accessors.

use bittensor_timelock::aes_gcm::{self, MessageLengthError};
use bittensor_timelock::bls12_381::field::{self, InverseError};
use bittensor_timelock::bls12_381::group::{self, g2};
use bittensor_timelock::bls12_381::jacobian::CanonicalScalar;
use bittensor_timelock::ibe::{
    self, CiphertextError, CiphertextLenError, DecryptError, EncryptError,
};
use bittensor_timelock::quicknet::{self, RoundTimeError, VerifyError};
use bittensor_timelock::weights_tlock::{EncodeError, LengthError};

/// Maximum AES-GCM message length as `usize` on 64-bit targets (`16 * 2^32 - 32`).
#[cfg(target_pointer_width = "64")]
const MAX_GCM_MESSAGE_USIZE: usize = 16 * (1_usize << 32_u32) - 32;

/// Static zero `CanonicalScalar` so laws observe `expose_secret` without invoking `Drop`.
static ZERO_CANONICAL_SCALAR: CanonicalScalar = CanonicalScalar::ZERO;

/// Static G2 generator subgroup point so laws observe `point` through a non-folded call.
static G2_GENERATOR: g2::SubgroupPoint = g2::SubgroupPoint::GENERATOR;

/// `quicknet::round_at` clamps every timestamp at or before genesis to round 1 and maps `u64::MAX`.
pub fn quicknet_round_at_clamps_pre_genesis_times(unix_seconds: u64) {
    if unix_seconds <= quicknet::GENESIS_TIME {
        assert_eq!(quicknet::round_at(unix_seconds), 1);
    }
    assert_eq!(quicknet::round_at(u64::MAX), 6_148_914_690_672_249_417);
}

/// `quicknet::round_at` returns the first round published at or after every timestamp within `u16` seconds of genesis.
pub fn quicknet_round_at_finds_first_round_after_genesis(offset: u16) {
    let unix_seconds = quicknet::GENESIS_TIME + u64::from(offset) + 1;
    let round = quicknet::round_at(unix_seconds);
    assert!(round >= 2);
    let published = quicknet::GENESIS_TIME + (round - 1) * quicknet::PERIOD;
    assert_eq!(quicknet::round_time(round), Ok(published));
    assert!(published >= unix_seconds);
    assert!(published - unix_seconds < quicknet::PERIOD);
}

/// `quicknet::round_time` partitions zero, valid timestamps, and overflow across all `u64` rounds.
pub fn quicknet_round_time_partitions_zero_valid_and_overflow(round: u64) {
    match quicknet::round_time(round) {
        Err(RoundTimeError::InvalidRound) => assert_eq!(round, 0),
        Err(RoundTimeError::Overflow) => {
            assert!(round > 1);
            let checked = round
                .wrapping_sub(1)
                .checked_mul(quicknet::PERIOD)
                .and_then(|elapsed| quicknet::GENESIS_TIME.checked_add(elapsed));
            assert!(checked.is_none());
        }
        Ok(time) => {
            assert!(round >= 1);
            assert!(time >= quicknet::GENESIS_TIME);
            assert_eq!(time - quicknet::GENESIS_TIME, (round - 1) * quicknet::PERIOD);
        }
    }
}

/// `quicknet::round_at` is a left inverse of `quicknet::round_time` on every `u16` round.
pub fn quicknet_round_at_inverts_round_time(round: u16) {
    if round > 0 {
        let round = u64::from(round);
        let expected_time = quicknet::GENESIS_TIME + (round - 1) * quicknet::PERIOD;
        assert_eq!(quicknet::round_time(round), Ok(expected_time));
        assert_eq!(quicknet::round_at(expected_time), round);
    }
}

/// `aes_gcm::validate_message_length` accepts lengths up to `MAX_MESSAGE_BYTES` and rejects larger ones.
pub fn aes_gcm_validate_message_length_enforces_counter_limit(len: usize) {
    #[cfg(target_pointer_width = "64")]
    {
        if len <= MAX_GCM_MESSAGE_USIZE {
            assert_eq!(aes_gcm::validate_message_length(len), Ok(len));
        } else {
            assert_eq!(
                aes_gcm::validate_message_length(len),
                Err(MessageLengthError::MessageTooLong)
            );
        }
    }
    #[cfg(not(target_pointer_width = "64"))]
    assert_eq!(aes_gcm::validate_message_length(len), Ok(len));
}

/// `ibe::ciphertext_len` adds `OVERHEAD_BYTES` when in range and reports overflow before length limits.
pub fn ibe_ciphertext_len_adds_overhead_within_bounds(plaintext_len: usize) {
    if plaintext_len > usize::MAX - ibe::OVERHEAD_BYTES {
        assert_eq!(ibe::ciphertext_len(plaintext_len), Err(CiphertextLenError::LengthOverflow));
        return;
    }
    #[cfg(target_pointer_width = "64")]
    if plaintext_len > MAX_GCM_MESSAGE_USIZE {
        assert_eq!(ibe::ciphertext_len(plaintext_len), Err(CiphertextLenError::MessageTooLong));
        return;
    }
    assert_eq!(ibe::ciphertext_len(plaintext_len), Ok(plaintext_len + ibe::OVERHEAD_BYTES));
}

/// Single-variant error `From` impls across `quicknet`, `ibe`, and `weights_tlock` preserve their inner error.
pub fn error_from_impls_preserve_inner(
    group_err: group::DecodeError,
    inverse_err: InverseError,
    ciphertext_err: CiphertextError,
    verify_err: VerifyError,
    length_err: LengthError,
) {
    assert_eq!(VerifyError::from(group_err), VerifyError::Decode(group_err));
    assert_eq!(VerifyError::from(inverse_err), VerifyError::Pairing(inverse_err));
    assert_eq!(EncryptError::from(inverse_err), EncryptError::Pairing(inverse_err));
    assert_eq!(EncryptError::from(group_err), EncryptError::PublicKey(group_err));
    assert_eq!(CiphertextError::from(group_err), CiphertextError::Point(group_err));
    assert_eq!(DecryptError::from(ciphertext_err), DecryptError::Ciphertext(ciphertext_err));
    assert_eq!(DecryptError::from(inverse_err), DecryptError::Pairing(inverse_err));
    assert_eq!(DecryptError::from(verify_err), DecryptError::Pulse(verify_err));
    assert_eq!(EncodeError::from(length_err), EncodeError::InvalidLength(length_err));
}

/// Static zero `CanonicalScalar` and G2 generator subgroup point accessors hold.
pub fn static_canonical_scalar_and_g2_generator_accessors_hold() {
    assert_eq!(*ZERO_CANONICAL_SCALAR.expose_secret(), [0_u8; field::FR_BYTES]);
    assert!(!G2_GENERATOR.point().infinity);
}
