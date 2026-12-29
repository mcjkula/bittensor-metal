//! Trait conformance for public error types and standard non-secret value carriers.

use core::error::Error;
use core::fmt::Display;
use core::hash::Hash;

use bittensor_crypto::secp256k1::ecdsa::RecoverError;
use bittensor_crypto::secp256k1::scalar;
use bittensor_crypto::{ed25519, sr25519};
use bittensor_metadata::decode::QueryError;
use bittensor_metadata::proof::ProofError;
use bittensor_metadata::registry::wire::ViewError;
use bittensor_metadata::schema::SchemaError;
use bittensor_metadata::value::WalkError;
use bittensor_runtime::cursor::static_decoder::Extension;
use bittensor_runtime::cursor::{CursorError, ExtrinsicCursor, Part, PartKind};
use bittensor_runtime::encoding::{
    EncodingError, GenesisError, SignedEncoding, TagError, VariantError,
};
use bittensor_runtime::era::{Birth, BirthError, DecodeError, Era, MortalEra};
use bittensor_runtime::extensions::{self, Encoded, IdentifiedExtension};
use bittensor_runtime::extrinsic::SigningScheme;
use bittensor_runtime::message::{
    ExtensionValues, FeedError, MessageError, Payload, PayloadError, SignedExtensions,
    SignedExtensionsError, TransactionMessageError,
};
use bittensor_runtime::sign::{SignError, VerifyError};
use bittensor_runtime::signed::in_place::{InPlaceError, Placed};
use bittensor_runtime::signed::{
    self, Address, AddressSigner, BareError, MultiSignature, PartsError, Signer, WriteError,
};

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

/// Asserts that `T` implements the standard copyable non-secret value traits.
fn check_value<T: Copy + Eq + Ord + Hash>() {}

/// Asserts that `T` implements `Clone + Eq + Hash`.
fn check_hash_value<T: Clone + Eq + Hash>() {}

#[test]
fn era_encoding_extensions_and_cursor_errors_implement_display_error_and_from() {
    check_leaf_error(&BirthError::InvalidEra);
    check_leaf_error(&BirthError::MissingPeriod);
    check_leaf_error(&DecodeError::InvalidEra);
    check_leaf_error(&DecodeError::UnexpectedEnd);

    check_wrapping_error(&VariantError::from(SchemaError::MetadataMismatch));
    check_wrapping_error(&VariantError::from(QueryError::Malformed));
    check_wrapping_error(&VariantError::from(ViewError::Malformed));
    check_leaf_error(&VariantError::MetadataMismatch);
    check_leaf_error(&VariantError::MissingVariant);
    check_leaf_error(&VariantError::NestingTooDeep);

    check_wrapping_error(&EncodingError::from(SchemaError::MetadataMismatch));
    check_wrapping_error(&EncodingError::from(VariantError::MissingVariant));

    check_wrapping_error(&TagError::from(QueryError::Malformed));
    check_wrapping_error(&TagError::from(VariantError::MissingVariant));

    check_wrapping_error(&GenesisError::from(ProofError::IncompleteProof));
    check_wrapping_error(&GenesisError::from(SchemaError::MetadataMismatch));
    check_leaf_error(&GenesisError::MetadataMismatch);
    check_leaf_error(&GenesisError::MissingExtension);

    check_wrapping_error(&extensions::EncodeError::from(ViewError::Malformed));
    check_wrapping_error(&extensions::EncodeError::from(WalkError::InvalidField));
    check_leaf_error(&extensions::EncodeError::OutputTooSmall(Encoded {
        extension: 8,
        implicit: 73,
    }));
    check_leaf_error(&extensions::EncodeError::TooLarge);
    check_leaf_error(&extensions::EncodeError::UnknownTransactionExtension);
    check_leaf_error(&extensions::EncodeError::UnsupportedExtrinsicVersion);

    check_leaf_error(&CursorError::InvalidCursor);
    check_wrapping_error(&CursorError::from(ViewError::Malformed));
    check_wrapping_error(&CursorError::from(QueryError::Malformed));
    check_wrapping_error(&CursorError::from(ProofError::IncompleteProof));
    check_wrapping_error(&CursorError::from(WalkError::InvalidField));
    check_leaf_error(&CursorError::MalformedExtrinsic);
    check_leaf_error(&CursorError::UnsupportedExtrinsicVersion);
}

#[test]
fn message_signed_and_sign_errors_implement_display_error_and_from() {
    check_leaf_error(&MessageError::OutputTooSmall { required: 32 });
    check_leaf_error(&FeedError::TooLarge);
    check_leaf_error(&TransactionMessageError::OutputTooSmall { required: 32 });
    check_leaf_error(&TransactionMessageError::TooLarge);

    check_wrapping_error(&SignedExtensionsError::from(ViewError::Malformed));
    check_wrapping_error(&SignedExtensionsError::from(QueryError::Malformed));
    check_wrapping_error(&SignedExtensionsError::from(WalkError::InvalidField));
    check_leaf_error(&SignedExtensionsError::SpecVersionMismatch);
    check_leaf_error(&SignedExtensionsError::TransactionVersionMismatch);
    check_leaf_error(&SignedExtensionsError::UnexpectedTrailingBytes);
    check_leaf_error(&SignedExtensionsError::UnsupportedExtrinsicVersion);

    check_wrapping_error(&PayloadError::from(WalkError::InvalidField));
    check_wrapping_error(&PayloadError::from(SignedExtensionsError::SpecVersionMismatch));
    check_leaf_error(&PayloadError::OutputTooSmall { required: 64 });
    check_leaf_error(&PayloadError::TooLarge);

    check_leaf_error(&PartsError::OutputTooSmall { required: 120 });
    check_leaf_error(&PartsError::TooLarge);
    check_leaf_error(&WriteError::OutputTooSmall { required: 120 });

    check_wrapping_error(&BareError::from(WalkError::InvalidField));
    check_wrapping_error(&BareError::from(QueryError::Malformed));
    check_leaf_error(&BareError::OutputTooSmall { required: 48 });
    check_leaf_error(&BareError::TooLarge);
    check_leaf_error(&BareError::UnsupportedExtrinsicVersion);

    check_wrapping_error(&signed::EncodeError::InvalidAddressTag(TagError::InvalidVariant(
        VariantError::MissingVariant,
    )));
    check_wrapping_error(&signed::EncodeError::from(WalkError::InvalidField));
    check_wrapping_error(&signed::EncodeError::InvalidSignatureTag(TagError::InvalidVariant(
        VariantError::MissingVariant,
    )));
    check_wrapping_error(&signed::EncodeError::from(SignedExtensionsError::SpecVersionMismatch));
    check_leaf_error(&signed::EncodeError::OutputTooSmall { required: 120 });
    check_leaf_error(&signed::EncodeError::TooLarge);

    check_leaf_error(&InPlaceError::OutputTooSmall { required: 120 });
    check_leaf_error(&InPlaceError::OutsideOutput);
    check_leaf_error(&InPlaceError::StagingMismatch);
    check_leaf_error(&InPlaceError::TooLarge);

    check_wrapping_error(&SignError::<ed25519::SignError>::InvalidAddressTag(
        TagError::InvalidVariant(VariantError::MissingVariant),
    ));
    check_wrapping_error(&SignError::<ed25519::SignError>::from(WalkError::InvalidField));
    check_wrapping_error(&SignError::<ed25519::SignError>::InvalidSignatureTag(
        TagError::InvalidVariant(VariantError::MissingVariant),
    ));
    check_wrapping_error(&SignError::<ed25519::SignError>::from(
        SignedExtensionsError::SpecVersionMismatch,
    ));
    check_leaf_error(&SignError::<ed25519::SignError>::OutputTooSmall { required: 120 });
    check_wrapping_error(&SignError::Sign(ed25519::SignError::UnexpectedIdentity));
    check_leaf_error(&SignError::<ed25519::SignError>::TooLarge);

    check_wrapping_error(&VerifyError::from(RecoverError::InvalidSignature));
    check_wrapping_error(&VerifyError::from(ed25519::VerifyError::NonCanonical));
    check_wrapping_error(&VerifyError::from(scalar::DecodeError::NonCanonical));
    check_wrapping_error(&VerifyError::from(sr25519::VerifyError::MissingMarker));
}

#[test]
fn non_secret_public_value_types_implement_standard_value_traits() {
    check_value::<SigningScheme>();
    check_value::<Era>();
    check_value::<MortalEra>();
    check_value::<Birth>();
    check_value::<SignedEncoding>();
    check_value::<IdentifiedExtension<'static>>();
    check_value::<Encoded>();
    check_value::<PartKind<'static>>();
    check_value::<Part<'static>>();
    check_value::<ExtrinsicCursor>();
    check_value::<Extension>();
    check_value::<Payload<'static>>();
    check_value::<SignedExtensions<'static>>();
    check_value::<ExtensionValues<'static>>();
    check_value::<MultiSignature<'static>>();
    check_value::<Address<'static>>();
    check_value::<AddressSigner<'static>>();
    check_value::<Signer<'static>>();
    check_hash_value::<Placed<'static>>();
}
