//! Every row of the secp256k1 tables of `vectors::evm` that an address or a signed transaction
//! reads, and of the Subtensor address fixture.

use bittensor_crypto::secp256k1::PrivateKey;
use bittensor_crypto::secp256k1::group::UncompressedDecodeError;
use bittensor_crypto::secp256k1::scalar::Scalar;
use bittensor_evm::h160;
use bittensor_evm::transaction::{self, Legacy, SignedEncodeError, Transaction};
use vectors::regression;

use crate::support;

/// The private key of the 32 bytes `bytes`.
fn private_key(bytes: &[u8; 32]) -> PrivateKey {
    let mut key = PrivateKey::ZERO;
    key.fill(bytes);
    key
}

#[test]
fn h160_rows_derive_addresses_and_account_ids() {
    assert_eq!(vectors::evm::H160.rows().count(), 3);
    for row in vectors::evm::H160.rows() {
        let address = support::array::<20>(&row, "h160");
        assert_eq!(
            h160::try_from_public_key(&support::array(&row, "uncompressed_public_key")),
            Ok(address)
        );
        assert_eq!(h160::to_account_id(&address), support::array::<32>(&row, "account_id"));
    }
}

#[test]
fn ecdsa_rows_derive_the_address_from_either_key() {
    assert_eq!(vectors::evm::ECDSA.rows().count(), 3);
    for row in vectors::evm::ECDSA.rows() {
        let address = support::array::<20>(&row, "h160");
        let key = private_key(&support::array(&row, "private_key"));
        assert_eq!(h160::try_from_private_key(&key), Ok(address));
        assert_eq!(
            h160::try_from_public_key(&support::array(&row, "uncompressed_public_key")),
            Ok(address)
        );
    }
}

#[test]
fn group_rows_derive_one_address_from_the_scalar_and_from_the_point() {
    assert_eq!(vectors::evm::GROUP.rows().count(), 5);
    for row in vectors::evm::GROUP.rows() {
        let key = private_key(&support::array(&row, "scalar"));
        let from_point = h160::try_from_public_key(&support::array(&row, "uncompressed"));
        assert_eq!(h160::try_from_private_key(&key).ok(), from_point.ok());
    }
}

#[test]
fn rfc6979_rows_hold_nonces_that_are_private_keys() {
    assert_eq!(vectors::evm::RFC6979.rows().count(), 3);
    for row in vectors::evm::RFC6979.rows() {
        let nonce = private_key(&support::array(&row, "nonce"));
        assert!(h160::try_from_private_key(&nonce).is_ok(), "a nonce lies in [1, n - 1]");
        let key = private_key(&support::array(&row, "private_key"));
        assert!(h160::try_from_private_key(&key).is_ok(), "a signing key lies in [1, n - 1]");
    }
}

#[test]
fn field_rows_are_canonical_coordinates() {
    assert_eq!(vectors::evm::FIELD.rows().count(), 3);
    for row in vectors::evm::FIELD.rows() {
        let mut public_key = [4_u8; 65];
        support::put(&support::array::<32>(&row, "a"), &mut public_key[1..33]);
        support::put(&support::array::<32>(&row, "b"), &mut public_key[33..]);
        let decoded = h160::try_from_public_key(&public_key);
        assert_ne!(decoded, Err(UncompressedDecodeError::NonCanonical));
        assert_ne!(decoded, Err(UncompressedDecodeError::InvalidPrefix));
    }
}

#[test]
fn scalar_rows_attach_as_s_exactly_in_their_low_form() {
    let data = [];
    let transaction = Transaction::Legacy(Legacy {
        chain_id: 1,
        nonce_le: support::quantity(0),
        gas_price_le: support::quantity(1),
        gas_limit_le: support::quantity(21_000),
        to: None,
        value_le: support::quantity(0),
        data: &data,
    });
    assert_eq!(vectors::evm::SCALAR.rows().count(), 3);
    for row in vectors::evm::SCALAR.rows() {
        let low = support::array::<32>(&row, "low_s_a");
        for s_bytes in [support::array::<32>(&row, "a"), support::array::<32>(&row, "negate_a")] {
            let mut signature = [0_u8; 65];
            signature[31] = 1;
            support::put(&s_bytes, &mut signature[32..64]);
            let mut output = [0_u8; 256];
            let attached = transaction::signed_encode(&transaction, &signature, &mut output);
            let is_low = Scalar::decode(&s_bytes).unwrap().is_low_s();
            assert_eq!(is_low, s_bytes == low);
            if is_low {
                assert!(attached.is_ok(), "a low s attaches");
            } else {
                assert_eq!(attached, Err(SignedEncodeError::InvalidSignature));
            }
        }
    }
}

#[test]
fn evm_address_rows_match_the_subtensor_fixture() {
    assert_eq!(regression::EVM_ADDRESS.rows().count(), 1);
    for row in regression::EVM_ADDRESS.rows() {
        let mut public_key = [4_u8; 65];
        support::put(&support::array::<64>(&row, "public_key"), &mut public_key[1..]);
        assert_eq!(h160::try_from_public_key(&public_key), Ok(support::array(&row, "expected")));
    }
}
