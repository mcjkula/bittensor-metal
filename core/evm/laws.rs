//! Universal laws for EVM quantity conversions, RLP prefix sizing, and error conversions.

use bittensor_evm::rlp::{self, DecodeError, MeasureError};
use bittensor_evm::transaction::item::{AccessListError, AuthorizationListError};
use bittensor_evm::transaction::sender::RecoverSenderError;
use bittensor_evm::transaction::{self, HashError, SignError, SignedEncodeError};

/// `u256_from_u64` writes little-endian bytes zero-extended to 32 bytes and agrees with
/// `u256_from_u128`.
pub fn u256_from_u64_zero_extends_little_endian_bytes(value: u64) {
    let wide = transaction::u256_from_u64(value);
    let [
        b0,
        b1,
        b2,
        b3,
        b4,
        b5,
        b6,
        b7,
        b8,
        b9,
        b10,
        b11,
        b12,
        b13,
        b14,
        b15,
        b16,
        b17,
        b18,
        b19,
        b20,
        b21,
        b22,
        b23,
        b24,
        b25,
        b26,
        b27,
        b28,
        b29,
        b30,
        b31,
    ] = wide;
    assert_eq!([b0, b1, b2, b3, b4, b5, b6, b7], value.to_le_bytes());
    assert_eq!(
        [
            b8, b9, b10, b11, b12, b13, b14, b15, b16, b17, b18, b19, b20, b21, b22, b23, b24, b25,
            b26, b27, b28, b29, b30, b31,
        ],
        [0_u8; 24]
    );
    assert_eq!(wide, transaction::u256_from_u128(u128::from(value)));
}

/// `u256_from_u128` writes little-endian bytes zero-extended to 32 bytes.
pub fn u256_from_u128_zero_extends_little_endian_bytes(value: u128) {
    let wide = transaction::u256_from_u128(value);
    let [
        b0,
        b1,
        b2,
        b3,
        b4,
        b5,
        b6,
        b7,
        b8,
        b9,
        b10,
        b11,
        b12,
        b13,
        b14,
        b15,
        b16,
        b17,
        b18,
        b19,
        b20,
        b21,
        b22,
        b23,
        b24,
        b25,
        b26,
        b27,
        b28,
        b29,
        b30,
        b31,
    ] = wide;
    assert_eq!(
        [b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15],
        value.to_le_bytes()
    );
    assert_eq!(
        [b16, b17, b18, b19, b20, b21, b22, b23, b24, b25, b26, b27, b28, b29, b30, b31],
        [0_u8; 16]
    );
}

/// `rlp::list_prefix` and `rlp::encoded_list_len` agree across every payload length and bound.
pub fn rlp_list_prefix_and_encoded_list_len_match_for_all_lengths(payload_len: usize) {
    let prefix = rlp::list_prefix(payload_len);
    let prefix_len = prefix.len();
    assert!(!prefix.is_empty());
    assert!((1..=rlp::MAX_PREFIX_BYTES).contains(&prefix_len));
    if payload_len <= 55 {
        assert_eq!(prefix_len, 1);
    } else {
        assert!((2..=rlp::MAX_PREFIX_BYTES).contains(&prefix_len));
    }
    match payload_len.checked_add(prefix_len) {
        Some(total) => assert_eq!(rlp::encoded_list_len(payload_len), Ok(total)),
        None => assert_eq!(rlp::encoded_list_len(payload_len), Err(MeasureError::LengthOverflow)),
    }
}

/// `rlp::bytes_prefix` and `rlp::encoded_bytes_len` partition single bytes and agree on all slices.
pub fn rlp_bytes_prefix_and_encoded_bytes_len_match_all_slices(byte: u8, payload: &[u8]) {
    let single_prefix = rlp::bytes_prefix(&[byte]);
    if byte <= 0x7F {
        assert!(single_prefix.is_empty());
        assert_eq!(single_prefix.len(), 0);
        assert_eq!(rlp::encoded_bytes_len(&[byte]), Ok(1));
    } else {
        assert!(!single_prefix.is_empty());
        assert_eq!(single_prefix.len(), 1);
        assert_eq!(rlp::encoded_bytes_len(&[byte]), Ok(2));
    }
    let prefix = rlp::bytes_prefix(payload);
    assert!(prefix.len() <= rlp::MAX_PREFIX_BYTES);
    assert_eq!(prefix.is_empty(), prefix.len() == 0);
    assert_eq!(
        rlp::encoded_bytes_len(payload),
        payload.len().checked_add(prefix.len()).ok_or(MeasureError::LengthOverflow)
    );
}

/// Error `From` impls across RLP list validation, transaction hashing, and signing preserve their
/// inner errors.
pub fn error_from_impls_preserve_inner(
    rlp_err: DecodeError,
    access_err: AccessListError,
    auth_err: AuthorizationListError,
    hash_err: HashError,
) {
    assert_eq!(AccessListError::from(rlp_err), AccessListError::MalformedRlp(rlp_err));
    assert_eq!(
        AuthorizationListError::from(rlp_err),
        AuthorizationListError::MalformedRlp(rlp_err)
    );
    assert_eq!(HashError::from(access_err), HashError::InvalidAccessList(access_err));
    assert_eq!(HashError::from(auth_err), HashError::InvalidAuthorizationList(auth_err));
    assert_eq!(SignError::from(hash_err), SignError::InvalidTransaction(hash_err));
}

/// Error `From` impls into signed-transaction encoding and sender recovery preserve their inner
/// errors.
pub fn signed_transaction_error_from_impls_preserve_inner(
    rlp_err: DecodeError,
    access_err: AccessListError,
    auth_err: AuthorizationListError,
    hash_err: HashError,
) {
    assert_eq!(SignedEncodeError::from(hash_err), SignedEncodeError::InvalidTransaction(hash_err));
    assert_eq!(
        RecoverSenderError::from(access_err),
        RecoverSenderError::InvalidAccessList(access_err)
    );
    assert_eq!(
        RecoverSenderError::from(auth_err),
        RecoverSenderError::InvalidAuthorizationList(auth_err)
    );
    assert_eq!(RecoverSenderError::from(rlp_err), RecoverSenderError::MalformedRlp(rlp_err));
}
