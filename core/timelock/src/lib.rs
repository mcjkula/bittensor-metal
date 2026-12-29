//! Drand timelock encryption over BLS12-381 with AES-GCM.

#![no_std]
#![forbid(unsafe_code)]

pub mod aes_gcm;
pub mod bls12_381;
mod cast;
pub mod ibe;
pub mod quicknet;
pub mod weights_tlock;
mod wipe;

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::format;
    use core::cmp::Ordering;
    use core::error::Error;
    use core::hash::{Hash, Hasher};
    use core::mem;

    use bittensor_scale::compact::CompactError;
    use bittensor_scale::sequence::SequenceError;
    use bittensor_weights::{Uid, Weight};
    use zeroize::{Zeroize, ZeroizeOnDrop};

    use crate::aes_gcm::{self, MessageLengthError, OpenError, SealError};
    use crate::bls12_381::field::{
        self, Fp, FpReductionScratch, FrReductionScratch, FromLimbsError, InverseError,
        ReduceError, SqrtError,
    };
    use crate::bls12_381::fp2::{self, Fp2};
    use crate::bls12_381::group::{self, g2};
    use crate::bls12_381::jacobian::{CanonicalScalar, ScalarScratch};
    use crate::bls12_381::{fp6, fp12, pairing};
    use crate::ibe::memory::EncodedHeader;
    use crate::ibe::{
        self, CiphertextError, CiphertextLenError, DecryptError, EncryptError, Pulse,
    };
    use crate::quicknet::{RoundError, RoundTimeError, VerifyError};
    use crate::weights_tlock::{self, EncodeError, LengthError, Payload};

    /// Asserts that `error` formats as a non-empty clause without a trailing period or `"error:"`
    /// prefix.
    fn assert_display(error: &dyn Error) {
        let message = format!("{error}");
        assert_ne!(message, "");
        assert!(!message.ends_with('.'), "trailing period in `{message}`");
        assert!(!message.starts_with("error:"), "redundant prefix in `{message}`");
    }

    /// Asserts that a leaf error has a valid display message and no error source.
    fn assert_leaf_error(error: &dyn Error) {
        assert_display(error);
        assert!(error.source().is_none(), "unexpected source for `{error}`");
    }

    /// Asserts that a wrapping error has a valid display message and exposes its inner source.
    fn assert_wrapped_error(error: &dyn Error) {
        assert_display(error);
        assert!(error.source().is_some(), "missing source for `{error}`");
    }

    /// Compile-time check that `T` implements `Zeroize`, `ZeroizeOnDrop`, and runs `Drop`.
    fn assert_zeroize_on_drop<T: Zeroize + ZeroizeOnDrop>() {
        assert!(mem::needs_drop::<T>());
    }

    /// Minimal FNV-1a hasher to exercise `Hash` in `#![no_std]` tests.
    struct TestHasher(u64);

    impl Hasher for TestHasher {
        fn finish(&self) -> u64 {
            self.0
        }

        fn write(&mut self, bytes: &[u8]) {
            for &byte in bytes {
                self.0 ^= u64::from(byte);
                self.0 = self.0.wrapping_mul(0x0100_0000_01B3);
            }
        }
    }

    fn hash_of<T: Hash>(value: &T) -> u64 {
        let mut hasher = TestHasher(0xCBF2_9CE4_8422_2325);
        value.hash(&mut hasher);
        hasher.finish()
    }

    #[test]
    fn aes_gcm_and_bls_errors_implement_display_and_error() {
        assert_leaf_error(&MessageLengthError::MessageTooLong);
        assert_leaf_error(&SealError::LengthMismatch { plaintext: 4, ciphertext: 2 });
        assert_leaf_error(&SealError::MessageTooLong);
        assert_leaf_error(&OpenError::LengthMismatch { ciphertext: 4, plaintext: 2 });
        assert_leaf_error(&OpenError::MessageTooLong);
        assert_leaf_error(&OpenError::TagMismatch);
        assert_leaf_error(&field::DecodeError::InvalidLength);
        assert_leaf_error(&field::DecodeError::NonCanonical);
        assert_leaf_error(&FromLimbsError::NonCanonical);
        assert_leaf_error(&ReduceError::TooLong);
        assert_leaf_error(&InverseError::NotInvertible);
        assert_leaf_error(&SqrtError::NoSquareRoot);
        for failure in [
            group::DecodeError::InvalidInfinity,
            group::DecodeError::InvalidLength,
            group::DecodeError::MissingCompression,
            group::DecodeError::NoSquareRoot,
            group::DecodeError::NonCanonical,
            group::DecodeError::NotInSubgroup,
        ] {
            assert_leaf_error(&failure);
        }
    }

    #[test]
    fn quicknet_ibe_and_weights_errors_implement_display_source_and_from() {
        assert_leaf_error(&RoundError::InvalidRound);
        assert_leaf_error(&RoundTimeError::InvalidRound);
        assert_leaf_error(&RoundTimeError::Overflow);
        assert_wrapped_error(&VerifyError::from(group::DecodeError::InvalidLength));
        assert_wrapped_error(&VerifyError::from(InverseError::NotInvertible));
        assert_leaf_error(&VerifyError::InfinityPublicKey);
        assert_leaf_error(&VerifyError::InfinitySignature);
        assert_leaf_error(&VerifyError::InvalidRound);
        assert_leaf_error(&VerifyError::PairingMismatch);
        assert_leaf_error(&VerifyError::RandomnessMismatch);

        assert_leaf_error(&CiphertextLenError::LengthOverflow);
        assert_leaf_error(&CiphertextLenError::MessageTooLong);
        assert_wrapped_error(&EncryptError::from(InverseError::NotInvertible));
        assert_wrapped_error(&EncryptError::from(group::DecodeError::NonCanonical));
        assert_leaf_error(&EncryptError::OutputTooSmall { required: 244 });
        assert_wrapped_error(&CiphertextError::from(group::DecodeError::NotInSubgroup));
        assert_leaf_error(&CiphertextError::UnsupportedCipherSuite);
        assert_wrapped_error(&DecryptError::from(CiphertextError::TagMissing));
        assert_wrapped_error(&DecryptError::from(InverseError::NotInvertible));
        assert_wrapped_error(&DecryptError::from(VerifyError::InvalidRound));
        assert_leaf_error(&DecryptError::OutputTooSmall { required: 12 });
        assert_leaf_error(&DecryptError::FullIdentMismatch);
        assert_leaf_error(&DecryptError::TagMismatch);

        let sequence_failure = SequenceError::MalformedLength(CompactError::UnexpectedEnd);
        assert_leaf_error(&LengthError::CountMismatch { uids: 1, values: 2 });
        assert_leaf_error(&LengthError::TooLong);
        assert_wrapped_error(&EncodeError::from(LengthError::TooLong));
        assert_leaf_error(&EncodeError::OutputTooSmall { required: 64 });
        assert_wrapped_error(&weights_tlock::DecodeError::MalformedUids(sequence_failure));
        assert_wrapped_error(&weights_tlock::DecodeError::MalformedValues(sequence_failure));
        assert_leaf_error(&weights_tlock::DecodeError::OutputTooSmall {
            uid_count: 1,
            value_count: 2,
        });
        assert_leaf_error(&weights_tlock::DecodeError::UnexpectedEnd);
        assert_leaf_error(&weights_tlock::DecodeError::UnexpectedTrailingBytes);
    }

    #[test]
    fn all_secret_and_scratch_types_zeroize_on_drop() {
        assert_zeroize_on_drop::<aes_gcm::Scratch>();
        assert_zeroize_on_drop::<ibe::Scratch>();
        assert_zeroize_on_drop::<ibe::DecryptScratch>();
        assert_zeroize_on_drop::<EncodedHeader>();
        assert_zeroize_on_drop::<FpReductionScratch>();
        assert_zeroize_on_drop::<FrReductionScratch>();
        assert_zeroize_on_drop::<field::SecretScratch>();
        assert_zeroize_on_drop::<fp2::SecretScratch>();
        assert_zeroize_on_drop::<fp6::SecretScratch>();
        assert_zeroize_on_drop::<fp12::SecretScratch>();
        assert_zeroize_on_drop::<CanonicalScalar>();
        assert_zeroize_on_drop::<ScalarScratch<Fp>>();
        assert_zeroize_on_drop::<ScalarScratch<Fp2>>();
        assert_zeroize_on_drop::<pairing::SecretScratch>();
    }

    #[test]
    fn public_value_carriers_implement_ord_and_hash() {
        let key = [0_u8; g2::COMPRESSED_BYTES];
        let signature = [0_u8; field::FP_BYTES];
        let randomness = [0_u8; 32];
        let first = Pulse {
            public_key: &key,
            signature_bytes: &signature,
            round: 1,
            randomness: &randomness,
        };
        let second = Pulse {
            public_key: &key,
            signature_bytes: &signature,
            round: 2,
            randomness: &randomness,
        };
        assert_eq!(first.cmp(&second), Ordering::Less);
        assert_eq!(hash_of(&first), hash_of(&first));

        let uids = [Uid::new(1)];
        let values = [Weight::new(2)];
        let low = Payload { hotkey: None, uids: &uids, values: &values, version_key: 1 };
        let high = Payload { hotkey: None, uids: &uids, values: &values, version_key: 2 };
        assert_eq!(low.cmp(&high), Ordering::Less);
        assert_eq!(hash_of(&low), hash_of(&low));
    }
}
