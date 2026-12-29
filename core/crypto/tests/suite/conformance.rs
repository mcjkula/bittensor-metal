//! Trait conformance for public error types, secret-wiping types, and non-secret value carriers.

use core::error::Error;
use core::fmt::Display;
use core::hash::Hash;

use bittensor_crypto::account_ids::{
    EcdsaAccountError, Location, MultisigError, SafeAccountError, SafeMultisigError,
};
use bittensor_crypto::bip39::{EntropyError, MnemonicError, PrefixError, WordError, WordRange};
use bittensor_crypto::curve25519::ristretto::RistrettoDecodeError;
use bittensor_crypto::curve25519::scalar::CanonicalScalar;
use bittensor_crypto::hash::hkdf::{HkdfError, HkdfSha256, HkdfSha512};
use bittensor_crypto::merlin::{LengthError, Transcript};
use bittensor_crypto::secp256k1::{self, ecdsa, group, scalar};
use bittensor_crypto::suri::{
    HardPathError, Junction, JunctionError, PathError, SeedUriError, UriError,
};
use bittensor_crypto::wipe::SecretBytes;
use bittensor_crypto::{ed25519, falcon, mldsa, sr25519, ss58};
use zeroize::{Zeroize, ZeroizeOnDrop};

/// Checks `Display` formatting rules and verifies `Error::source()` is absent for `error`.
fn check_leaf_error<E: Error + Display>(error: &E) {
    let text = format!("{error}");
    assert!(!text.is_empty(), "empty Display output");
    assert!(!text.ends_with('.'), "trailing period in Display: {text}");
    assert!(error.source().is_none(), "unexpected source for {text}");
}

/// Checks `Display` formatting rules and verifies `Error::source()` is present for `error`.
fn check_wrapping_error<E: Error + Display>(error: &E) {
    let text = format!("{error}");
    assert!(!text.is_empty(), "empty Display output");
    assert!(!text.ends_with('.'), "trailing period in Display: {text}");
    assert!(error.source().is_some(), "missing source for {text}");
}

/// Asserts that `T` implements `Zeroize`, `ZeroizeOnDrop`, and runs a destructor on drop.
fn check_secret<T: Zeroize + ZeroizeOnDrop>() {
    assert!(core::mem::needs_drop::<T>());
}

/// Asserts that `T` implements the standard non-secret value traits.
fn check_value<T: Copy + Eq + Ord + Hash>() {}

#[test]
fn encoding_and_derivation_error_enums_implement_display_and_error() {
    check_leaf_error(&EcdsaAccountError::InvalidPrefix);
    check_leaf_error(&SafeAccountError::DerivationExhausted);
    check_leaf_error(&SafeMultisigError::DerivationExhausted);
    check_leaf_error(&SafeMultisigError::DuplicateSignatory);
    check_leaf_error(&SafeMultisigError::SignatoriesOutOfOrder);
    check_leaf_error(&SafeMultisigError::ThresholdTooHigh);
    check_leaf_error(&SafeMultisigError::TooFewSignatories);
    check_leaf_error(&SafeMultisigError::TooManySignatories);
    check_leaf_error(&SafeMultisigError::ZeroThreshold);
    check_leaf_error(&MultisigError::DuplicateSignatory);
    check_leaf_error(&MultisigError::SignatoriesOutOfOrder);
    check_leaf_error(&MultisigError::TooManySignatories);
    check_leaf_error(&MnemonicError::ChecksumMismatch);
    check_leaf_error(&MnemonicError::InvalidWordCount);
    check_leaf_error(&MnemonicError::TooLong);
    check_leaf_error(&MnemonicError::TooManyWords);
    check_leaf_error(&MnemonicError::UnknownWord);
    check_leaf_error(&EntropyError::InvalidLength);
    check_leaf_error(&EntropyError::OutputTooSmall { required: 96 });
    check_leaf_error(&WordError::InvalidIndex);
    check_leaf_error(&PrefixError::InvalidCharacter);
    check_leaf_error(&HkdfError::OutputTooLong);
    check_leaf_error(&LengthError::TooLong);
    check_leaf_error(&ss58::EncodeError::InvalidPrefix);
    check_leaf_error(&ss58::EncodeError::OutputTooSmall { required: 48 });
    check_leaf_error(&ss58::DecodeError::InvalidAddress);
    check_leaf_error(&ss58::DecodeError::InvalidPrefix);
    check_leaf_error(&JunctionError::TooLong);
    check_leaf_error(&PathError::MalformedJunction);
    check_leaf_error(&PathError::TooLong);
    check_leaf_error(&PathError::UnexpectedIdentity);
    check_leaf_error(&HardPathError::MalformedJunction);
    check_leaf_error(&HardPathError::TooLong);
    check_leaf_error(&HardPathError::UnexpectedSoftJunction);
    check_leaf_error(&UriError::InvalidHex);
    check_wrapping_error(&UriError::from(MnemonicError::UnknownWord));
    check_leaf_error(&UriError::InvalidPassword);
    check_wrapping_error(&UriError::from(PathError::MalformedJunction));
    check_leaf_error(&UriError::MissingPhrase);
    check_wrapping_error(&SeedUriError::from(HardPathError::UnexpectedSoftJunction));
    check_wrapping_error(&SeedUriError::from(UriError::MissingPhrase));
}

#[test]
fn curve_and_signature_error_enums_implement_display_and_error() {
    check_leaf_error(&RistrettoDecodeError::InvalidEncoding);
    check_leaf_error(&RistrettoDecodeError::NonCanonical);
    check_leaf_error(&ed25519::SignError::UnexpectedIdentity);
    check_leaf_error(&ed25519::VerifyError::InvalidCommitment);
    check_leaf_error(&ed25519::VerifyError::InvalidPublicKey);
    check_leaf_error(&ed25519::VerifyError::NonCanonical);
    check_leaf_error(&sr25519::KeypairError::NonCanonical);
    check_leaf_error(&sr25519::KeypairError::PublicKeyMismatch);
    check_wrapping_error(&sr25519::SignError::from(LengthError::TooLong));
    check_leaf_error(&sr25519::SignError::UnexpectedIdentity);
    check_wrapping_error(&sr25519::VerifyError::from(RistrettoDecodeError::InvalidEncoding));
    check_wrapping_error(&sr25519::VerifyError::from(LengthError::TooLong));
    check_leaf_error(&sr25519::VerifyError::MissingMarker);
    check_leaf_error(&sr25519::VerifyError::NonCanonical);
    check_leaf_error(&sr25519::SoftDeriveError::UnexpectedIdentity);
    check_leaf_error(&group::CompressedDecodeError::InvalidPrefix);
    check_leaf_error(&group::CompressedDecodeError::MissingSquareRoot);
    check_leaf_error(&group::CompressedDecodeError::NonCanonical);
    check_leaf_error(&group::UncompressedDecodeError::InvalidPoint);
    check_leaf_error(&group::UncompressedDecodeError::InvalidPrefix);
    check_leaf_error(&group::UncompressedDecodeError::NonCanonical);
    check_leaf_error(&scalar::DecodeError::NonCanonical);
    check_leaf_error(&scalar::PrivateKeyError::InvalidPrivateKey);
    check_leaf_error(&ecdsa::SignError::InvalidPrivateKey);
    check_leaf_error(&ecdsa::RecoverError::InvalidSignature);
    check_wrapping_error(&ecdsa::VerifyError::from(group::CompressedDecodeError::NonCanonical));
    check_leaf_error(&ecdsa::VerifyError::InvalidSignature);
    check_leaf_error(&ecdsa::VerifyError::NonCanonical);
    check_leaf_error(&mldsa::ContextError::TooLong);
    check_leaf_error(&mldsa::KeyDecodeError::InvalidSecretCoefficient);
    check_leaf_error(&mldsa::SignError::ContextTooLong);
    check_leaf_error(&mldsa::SignError::InvalidSecretKey);
    check_leaf_error(&mldsa::SignError::RejectionLimitExceeded);
    check_leaf_error(&falcon::VerifyError::InvalidPublicKey);
    check_leaf_error(&falcon::VerifyError::InvalidSignature);
    check_leaf_error(&falcon::VerifyError::NormExceeded);
    check_leaf_error(&falcon::SignError::AttemptLimitExceeded);
    check_leaf_error(&falcon::SignError::InvalidSecretKey);
    check_leaf_error(&falcon::SignError::SelfCheckMismatch);
    check_leaf_error(&falcon::KeygenError::AttemptLimitExceeded);
    check_leaf_error(&falcon::SecretKeyError::InvalidEncoding);
}

#[test]
fn all_secret_and_secret_scratch_types_zeroize_on_drop() {
    check_secret::<SecretBytes<32>>();
    check_secret::<ed25519::Seed>();
    check_secret::<sr25519::Keypair>();
    check_secret::<secp256k1::PrivateKey>();
    check_secret::<scalar::Scalar>();
    check_secret::<CanonicalScalar>();
    check_secret::<HkdfSha256>();
    check_secret::<HkdfSha512>();
    check_secret::<Transcript>();
    check_secret::<mldsa::SigningKey>();
    check_secret::<mldsa::KeygenScratch>();
    check_secret::<mldsa::SignScratch>();
    check_secret::<falcon::SecretKey512>();
    check_secret::<falcon::SecretKey1024>();
    check_secret::<falcon::KeygenScratch512>();
    check_secret::<falcon::KeygenScratch1024>();
    check_secret::<falcon::SignScratch512>();
    check_secret::<falcon::SignScratch1024>();
}

#[test]
fn non_secret_public_value_types_implement_standard_value_traits() {
    check_value::<Location>();
    check_value::<ss58::Decoded>();
    check_value::<WordRange>();
    check_value::<Junction>();
    check_value::<ed25519::PublicKey>();
    check_value::<ed25519::Signature>();
    check_value::<ed25519::SigningOutput>();
    check_value::<sr25519::PublicKey>();
    check_value::<sr25519::Signature>();
    check_value::<sr25519::SignInput<'static>>();
    check_value::<mldsa::VerifyingKey>();
}
