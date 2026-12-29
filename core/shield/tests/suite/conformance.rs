//! Trait conformance for public error types, secret-wiping types, and non-secret value carriers.

use core::error::Error;
use core::fmt::Display;
use core::hash::Hash;

use bittensor_metadata::decode::QueryError;
use bittensor_metadata::proof::ProofError;
use bittensor_metadata::schema::SchemaError;
use bittensor_metadata::trie::TrieError;
use bittensor_runtime::encoding::{EncodingError, GenesisError};
use bittensor_shield::aead;
use bittensor_shield::ciphertext::{self, SizeError};
use bittensor_shield::kem::{self, DecapsulationKeyError, EncapsulationKeyError};
use bittensor_shield::proof::CallInputError;
use bittensor_shield::transaction::{
    AccountAuthority, AuthorizationMode, BindError, Binding, Bounds, BoundsError, BoundsInput,
    CallEncoding, HashedAuthority, NonceError, PostQuantumAuthority, SealError, SuccessorAuthority,
    SuccessorAuthorityError, TransactionAuthority, ValidatedSuccessor,
};
use bittensor_subtensor::signing_transaction::{HeaderError, MortalityError};
use bittensor_subtensor::storage_value::LookupError;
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
fn all_public_error_enums_implement_display_error_and_from() {
    check_leaf_error(&aead::EncryptError::LengthMismatch { plaintext: 3, ciphertext: 4 });
    check_leaf_error(&aead::EncryptError::MessageTooLong);
    check_leaf_error(&aead::DecryptError::LengthMismatch { ciphertext: 3, plaintext: 2 });
    check_leaf_error(&aead::DecryptError::MessageTooLong);
    check_leaf_error(&aead::DecryptError::TagMismatch);

    check_leaf_error(&EncapsulationKeyError::NonCanonical);
    check_leaf_error(&DecapsulationKeyError::HashMismatch);
    check_leaf_error(&DecapsulationKeyError::NonCanonical);
    check_leaf_error(&DecapsulationKeyError::NonCanonicalEncapsulationKey);

    check_leaf_error(&SizeError::LengthOverflow);
    check_leaf_error(&SizeError::MessageTooLong);
    check_wrapping_error(&ciphertext::EncryptError::from(EncapsulationKeyError::NonCanonical));
    check_wrapping_error(&ciphertext::EncryptError::from(SizeError::MessageTooLong));
    check_leaf_error(&ciphertext::EncryptError::OutputTooSmall { required: 1200 });
    check_leaf_error(&ciphertext::UnshieldError::CiphertextTooShort);
    check_leaf_error(&ciphertext::UnshieldError::InvalidKemLength);
    check_wrapping_error(&ciphertext::UnshieldError::from(DecapsulationKeyError::HashMismatch));
    check_leaf_error(&ciphertext::UnshieldError::KeyHashMismatch);
    check_leaf_error(&ciphertext::UnshieldError::MessageTooLong);
    check_leaf_error(&ciphertext::UnshieldError::OutputTooSmall { required: 64 });
    check_leaf_error(&ciphertext::UnshieldError::TagMismatch);

    check_wrapping_error(&CallInputError::MalformedCall(QueryError::Malformed));
    check_wrapping_error(&CallInputError::MalformedExtrinsic(QueryError::UnknownType));
    check_wrapping_error(&CallInputError::from(SchemaError::MetadataMismatch));
    check_wrapping_error(&CallInputError::from(EncodingError::InvalidPath(SchemaError::Malformed)));

    check_leaf_error(&SuccessorAuthorityError::CommitmentMismatch);
    check_leaf_error(&SuccessorAuthorityError::FixedCommitmentChanged);
    check_leaf_error(&SuccessorAuthorityError::GenerationMismatch);
    check_leaf_error(&SuccessorAuthorityError::GenerationOverflow);
    check_leaf_error(&SuccessorAuthorityError::NonZeroFixedGeneration);
    check_leaf_error(&SuccessorAuthorityError::NonceMismatch);
    check_leaf_error(&SuccessorAuthorityError::NonceOverflow);
    check_leaf_error(&SuccessorAuthorityError::ProfileMismatch);
    check_leaf_error(&SuccessorAuthorityError::UnchangedCommitment);
    check_leaf_error(&SuccessorAuthorityError::ZeroCommitment);

    check_leaf_error(&BoundsError::TooLarge);

    check_wrapping_error(&NonceError::from(ProofError::Malformed));
    check_wrapping_error(&NonceError::from(SchemaError::MetadataMismatch));
    check_leaf_error(&NonceError::MetadataMismatch);

    check_leaf_error(&BindError::GenesisHashMismatch);
    check_wrapping_error(&BindError::from(SchemaError::MetadataMismatch));
    check_wrapping_error(&BindError::from(GenesisError::MetadataMismatch));
    check_wrapping_error(&BindError::from(HeaderError::Malformed));
    check_leaf_error(&BindError::InvalidKey);
    check_wrapping_error(&BindError::from(MortalityError::MetadataMismatch));
    check_wrapping_error(&BindError::from(NonceError::MetadataMismatch));
    check_wrapping_error(&BindError::from(LookupError::Absent));
    check_wrapping_error(&BindError::from(LookupError::Proof(TrieError::ProofNodeMissing)));
    check_leaf_error(&BindError::KeyExpired);
    check_leaf_error(&BindError::Malformed);
    check_leaf_error(&BindError::MetadataMismatch);
    check_leaf_error(&BindError::NonceMismatch);
    check_leaf_error(&BindError::ValidityMismatch);

    check_leaf_error(&SealError::InvalidKey);
    check_leaf_error(&SealError::TooLarge);
}

#[test]
fn all_secret_and_scratch_types_zeroize_on_drop_and_redact_debug() {
    check_secret::<kem::DecapsulationKey>();
    check_secret::<kem::Scratch>();
    check_secret::<ciphertext::Scratch>();
    assert_eq!(format!("{:?}", kem::DecapsulationKey::EMPTY), "DecapsulationKey(<redacted>)");
    assert_eq!(format!("{:?}", kem::Scratch::EMPTY), "Scratch(<redacted>)");
    assert_eq!(format!("{:?}", ciphertext::Scratch::EMPTY), "Scratch(<redacted>)");
}

#[test]
fn non_secret_public_value_types_implement_standard_value_traits() {
    check_value::<CallEncoding>();
    check_value::<Bounds>();
    check_value::<AuthorizationMode>();
    check_value::<BoundsInput>();
    check_value::<HashedAuthority<'static>>();
    check_value::<PostQuantumAuthority<'static>>();
    check_value::<AccountAuthority<'static>>();
    check_value::<TransactionAuthority<'static>>();
    check_value::<SuccessorAuthority<'static>>();
    check_value::<ValidatedSuccessor>();
    check_value::<Binding<'static>>();
}
