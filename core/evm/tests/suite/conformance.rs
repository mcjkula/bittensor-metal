//! Trait conformance for public error types, value carriers, and quantity helpers.

use core::error::Error;
use core::fmt::Display;
use core::hash::Hash;

use bittensor_crypto::secp256k1::ecdsa::RecoverError;
use bittensor_crypto::secp256k1::scalar;
use bittensor_evm::access_list::{EncodeError, MeasureListError};
use bittensor_evm::association::RecoverAddressError;
use bittensor_evm::rlp::{DecodeError, Item, MeasureError, Prefix};
use bittensor_evm::transaction::item::{AccessListError, AuthorizationListError};
use bittensor_evm::transaction::sender::RecoverSenderError;
use bittensor_evm::transaction::{
    self, Eip1559, Eip2930, Eip7702, HashError, Legacy, SignError, SignedEncodeError, Transaction,
};

/// Const-evaluated 64-bit gas limit quantity.
const CONST_U64: [u8; transaction::QUANTITY_BYTES] = transaction::u256_from_u64(21_000);

/// Const-evaluated 128-bit wei quantity.
const CONST_U128: [u8; transaction::QUANTITY_BYTES] =
    transaction::u256_from_u128(1_000_000_000_000_000_000);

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

/// Asserts that `T` implements the standard non-secret value traits.
fn check_value<T: Copy + Eq + Ord + Hash>() {}

#[test]
fn evm_error_enums_implement_display_error_and_from() {
    check_leaf_error(&MeasureListError::CountMismatch);
    check_leaf_error(&MeasureListError::LengthOverflow);
    check_leaf_error(&EncodeError::CountMismatch);
    check_leaf_error(&EncodeError::LengthOverflow);
    check_leaf_error(&EncodeError::OutputTooSmall { required: 58 });

    check_wrapping_error(&RecoverAddressError::from(scalar::DecodeError::NonCanonical));
    check_wrapping_error(&RecoverAddressError::from(RecoverError::InvalidSignature));

    check_leaf_error(&DecodeError::LengthOverflow);
    check_leaf_error(&DecodeError::Malformed);
    check_leaf_error(&MeasureError::LengthOverflow);

    check_leaf_error(&AccessListError::InvalidAccessList);
    check_wrapping_error(&AccessListError::from(DecodeError::Malformed));

    check_leaf_error(&AuthorizationListError::InvalidAuthorizationList);
    check_wrapping_error(&AuthorizationListError::from(DecodeError::LengthOverflow));

    check_wrapping_error(&HashError::from(AccessListError::InvalidAccessList));
    check_wrapping_error(&HashError::from(AuthorizationListError::InvalidAuthorizationList));
    check_leaf_error(&HashError::InvalidChainId);
    check_leaf_error(&HashError::LengthOverflow);

    check_leaf_error(&SignError::InvalidChainId);
    check_leaf_error(&SignError::InvalidPrivateKey);
    check_wrapping_error(&SignError::from(HashError::InvalidChainId));
    check_leaf_error(&SignError::LengthOverflow);
    check_leaf_error(&SignError::OutputTooSmall { required: 120 });

    check_leaf_error(&SignedEncodeError::InvalidChainId);
    check_wrapping_error(&SignedEncodeError::from(scalar::DecodeError::NonCanonical));
    check_leaf_error(&SignedEncodeError::InvalidSignature);
    check_wrapping_error(&SignedEncodeError::from(HashError::LengthOverflow));
    check_leaf_error(&SignedEncodeError::LengthOverflow);
    check_leaf_error(&SignedEncodeError::OutputTooSmall { required: 120 });

    check_wrapping_error(&RecoverSenderError::from(AccessListError::InvalidAccessList));
    check_wrapping_error(&RecoverSenderError::from(
        AuthorizationListError::InvalidAuthorizationList,
    ));
    check_wrapping_error(&RecoverSenderError::from(scalar::DecodeError::NonCanonical));
    check_leaf_error(&RecoverSenderError::InvalidSignature);
    check_wrapping_error(&RecoverSenderError::from(DecodeError::Malformed));
    check_leaf_error(&RecoverSenderError::MalformedTransaction);
    check_leaf_error(&RecoverSenderError::UnsupportedTransactionType);
}

#[test]
fn non_secret_public_value_types_implement_standard_value_traits() {
    check_value::<Item<'static>>();
    check_value::<Prefix>();
    check_value::<Legacy<'static>>();
    check_value::<Eip2930<'static>>();
    check_value::<Eip1559<'static>>();
    check_value::<Eip7702<'static>>();
    check_value::<Transaction<'static>>();
}

#[test]
fn u256_quantity_helpers_match_big_endian_conversion() {
    assert_eq!(transaction::u256_from_be(&21_000_u64.to_be_bytes()), Some(CONST_U64));
    assert_eq!(
        transaction::u256_from_be(&1_000_000_000_000_000_000_u128.to_be_bytes()),
        Some(CONST_U128)
    );
    assert_eq!(transaction::u256_from_u64(0), [0_u8; transaction::QUANTITY_BYTES]);
    assert_eq!(
        transaction::u256_from_be(&u64::MAX.to_be_bytes()),
        Some(transaction::u256_from_u64(u64::MAX))
    );
    assert_eq!(
        transaction::u256_from_be(&u128::MAX.to_be_bytes()),
        Some(transaction::u256_from_u128(u128::MAX))
    );
    assert_eq!(transaction::u256_from_be(&[1_u8; transaction::QUANTITY_BYTES + 1]), None);
}
