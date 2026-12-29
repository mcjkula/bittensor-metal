//! The sender of a signed transaction: canonical EIP-155 legacy, or typed 0x01, 0x02 and 0x04,
//! with low-S signatures.

use core::error::Error;
use core::fmt;

use bittensor_crypto::hash::keccak::{self, Keccak256};
use bittensor_crypto::secp256k1::ecdsa::{self, RecoverError};
use bittensor_crypto::secp256k1::scalar::{self, Scalar};
use bittensor_crypto::wipe::SecretBytes;
use zeroize::Zeroizing;

use crate::rlp::{self, DecodeError, Item};
use crate::transaction::field::{self, Field};
use crate::transaction::item::{self, AccessListError, AuthorizationListError, FieldError};
use crate::{h160, transaction};

/// The smallest v of an EIP-155 signature: chain id 1 and recovery id 0.
const MIN_EIP155_V: u128 = 37;

/// The first byte of a legacy transaction: the prefix of an RLP list.
const LEGACY_FIRST_BYTE: u8 = 0xC0;

/// The integer fields before the destination of a legacy transaction: nonce, gas price and gas
/// limit.
const LEGACY_HEAD_INTEGERS: usize = 3;

/// The integer fields after the chain id of an EIP-2930 transaction: nonce, gas price and gas
/// limit.
const EIP2930_HEAD_INTEGERS: usize = 3;

/// The integer fields after the chain id of an EIP-1559 or EIP-7702 transaction: nonce, two
/// fees and gas limit.
const FEE_MARKET_HEAD_INTEGERS: usize = 4;

/// The two empty strings that close a legacy signing payload.
const LEGACY_HASH_TAIL: [u8; 2] = [0x80, 0x80];

/// Reasons a signed transaction names no sender.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoverSenderError {
    /// The access list is rejected; the inner error says why.
    InvalidAccessList(AccessListError),
    /// The authorization list is rejected; the inner error says why.
    InvalidAuthorizationList(AuthorizationListError),
    /// r or s is not below the group order; the inner error says why.
    InvalidScalar(scalar::DecodeError),
    /// s exceeds half the group order, or the signature recovers no public key.
    InvalidSignature,
    /// The encoding is not canonical RLP; the inner error says why.
    MalformedRlp(DecodeError),
    /// The RLP does not hold the fields of a signed transaction, or its legacy v names no
    /// EIP-155 chain id that fits a `u64`.
    MalformedTransaction,
    /// The first byte names no supported transaction type.
    UnsupportedTransactionType,
}

impl From<AccessListError> for RecoverSenderError {
    fn from(source: AccessListError) -> Self {
        Self::InvalidAccessList(source)
    }
}

impl From<AuthorizationListError> for RecoverSenderError {
    fn from(source: AuthorizationListError) -> Self {
        Self::InvalidAuthorizationList(source)
    }
}

impl From<scalar::DecodeError> for RecoverSenderError {
    // laws: unverified -- wraps foreign bittensor_crypto scalar decode error
    fn from(source: scalar::DecodeError) -> Self {
        Self::InvalidScalar(source)
    }
}

impl From<DecodeError> for RecoverSenderError {
    fn from(source: DecodeError) -> Self {
        Self::MalformedRlp(source)
    }
}

impl fmt::Display for RecoverSenderError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidAccessList(_) => "signed transaction access list is invalid",
            Self::InvalidAuthorizationList(_) => "signed transaction authorization list is invalid",
            Self::InvalidScalar(_) => "signed transaction signature scalar is invalid",
            Self::InvalidSignature => {
                "signed transaction signature is non-canonical or recovers no sender"
            }
            Self::MalformedRlp(_) => "signed transaction RLP framing is invalid",
            Self::MalformedTransaction => "signed transaction fields or EIP-155 v are invalid",
            Self::UnsupportedTransactionType => "signed transaction type byte is unsupported",
        })
    }
}

impl Error for RecoverSenderError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidAccessList(source) => Some(source),
            Self::InvalidAuthorizationList(source) => Some(source),
            Self::InvalidScalar(source) => Some(source),
            Self::MalformedRlp(source) => Some(source),
            Self::InvalidSignature
            | Self::MalformedTransaction
            | Self::UnsupportedTransactionType => None,
        }
    }
}

/// The signature of a decoded transaction.
#[derive(Debug)]
struct Parsed {
    /// r.
    r_scalar: Scalar,
    /// s, at most half the group order.
    s_scalar: Scalar,
    /// The parity of y.
    recovery_id: u8,
}

// laws: unverified -- splits signed transaction slice and recovers sender via bittensor_crypto
/// The address that signed `signed_transaction`.
pub fn recover(signed_transaction: &[u8]) -> Result<[u8; h160::ADDRESS_BYTES], RecoverSenderError> {
    let Some((&first, rest)) = signed_transaction.split_first() else {
        return Err(RecoverSenderError::MalformedTransaction);
    };
    let mut signing_hash = Zeroizing::new(SecretBytes::<{ keccak::DIGEST_256_BYTES }>::ZERO);
    let parsed = match first {
        transaction::EIP2930_TYPE | transaction::EIP1559_TYPE | transaction::EIP7702_TYPE => {
            typed(first, rest, signing_hash.expose_secret_mut())?
        }
        LEGACY_FIRST_BYTE..=u8::MAX => {
            legacy(signed_transaction, signing_hash.expose_secret_mut())?
        }
        _ => return Err(RecoverSenderError::UnsupportedTransactionType),
    };
    let public_key = ecdsa::recover(
        signing_hash.expose_secret(),
        &parsed.r_scalar,
        &parsed.s_scalar,
        parsed.recovery_id,
    )
    .map_err(|RecoverError::InvalidSignature| RecoverSenderError::InvalidSignature)?;
    let public_key = Zeroizing::new(public_key);
    Ok(h160::from_affine(&public_key))
}

/// Decodes a legacy transaction and writes its EIP-155 signing hash to `signing_hash`.
fn legacy(
    encoded: &[u8],
    signing_hash: &mut [u8; keccak::DIGEST_256_BYTES],
) -> Result<Parsed, RecoverSenderError> {
    let payload = root_list(encoded)?;
    let mut rest = payload;
    // reason: the nonce, the gas price and the gas limit are LEGACY_HEAD_INTEGERS fields.
    for _ in 0..LEGACY_HEAD_INTEGERS {
        rest = field(rest, item::integer_bytes)?;
    }
    rest = field(rest, item::address)?;
    rest = field(rest, item::integer_bytes)?;
    rest = field(rest, item::bytes)?;
    let unsigned_fields = consumed(payload, rest)?;
    let (v_item, rest) = required(rest)?;
    let v_bytes = item::integer_bytes(&v_item).map_err(malformed)?;
    let (r_item, rest) = required(rest)?;
    let r_scalar = scalar_of(&r_item)?;
    let (s_item, rest) = required(rest)?;
    let s_scalar = low_s(&s_item)?;
    let v_value = small_integer(v_bytes);
    if !rest.is_empty() || v_value.is_some_and(|value| value < MIN_EIP155_V) {
        // The rest is decoded first, so a malformed trailing item reports its RLP error.
        let _: Option<(Item<'_>, &[u8])> = next_item(rest)?;
        return Err(RecoverSenderError::MalformedTransaction);
    }
    let Some(eip155) = v_value.and_then(|value| value.checked_sub(transaction::EIP155_V_OFFSET))
    else {
        return Err(RecoverSenderError::MalformedTransaction);
    };
    let recovery_id = u8::from(eip155 & 1 == 1);
    let Ok(chain_id) = u64::try_from(eip155 >> 1_u32) else {
        return Err(RecoverSenderError::MalformedTransaction);
    };
    let mut chain_encoded = [0_u8; field::MAX_ENCODED_FIELD_BYTES];
    let chain = Field::Integer(chain_id).encode(&mut chain_encoded);
    // The fields lie in the input, so the sum never overflows; it is checked all the same, and
    // an overflow reads as a malformed transaction.
    let payload_len = unsigned_fields
        .len()
        .checked_add(chain.len())
        .and_then(|len| len.checked_add(LEGACY_HASH_TAIL.len()))
        .ok_or(RecoverSenderError::MalformedTransaction)?;
    if r_scalar.is_zero() || s_scalar.is_zero() {
        return Err(RecoverSenderError::InvalidSignature);
    }
    let mut keccak = Keccak256::EMPTY;
    keccak.update_public(rlp::list_prefix(payload_len).as_bytes());
    keccak.update_public(unsigned_fields);
    keccak.update_public(chain);
    keccak.update_public(&LEGACY_HASH_TAIL);
    keccak.finalize_public(signing_hash);
    Ok(Parsed { r_scalar, s_scalar, recovery_id })
}

/// Decodes a typed transaction of `transaction_type` and writes its signing hash to
/// `signing_hash`.
fn typed(
    transaction_type: u8,
    encoded: &[u8],
    signing_hash: &mut [u8; keccak::DIGEST_256_BYTES],
) -> Result<Parsed, RecoverSenderError> {
    let payload = root_list(encoded)?;
    let (chain_item, mut rest) = required(payload)?;
    let chain_bytes = item::chain_id(&chain_item).map_err(malformed)?;
    if chain_bytes.is_empty() {
        return Err(RecoverSenderError::MalformedTransaction);
    }
    let integers = if transaction_type == transaction::EIP2930_TYPE {
        EIP2930_HEAD_INTEGERS
    } else {
        FEE_MARKET_HEAD_INTEGERS
    };
    // reason: the head integers are at most FEE_MARKET_HEAD_INTEGERS fields.
    for _ in 0..integers {
        rest = field(rest, item::integer_bytes)?;
    }
    rest = field(rest, item::address)?;
    rest = field(rest, item::integer_bytes)?;
    rest = field(rest, item::bytes)?;
    let (access_entries, after_access) = list_payload(rest)?;
    rest = after_access;
    let mut authorization_entries: Option<&[u8]> = None;
    if transaction_type == transaction::EIP7702_TYPE {
        let (entries, after_authorizations) = list_payload(rest)?;
        authorization_entries = Some(entries);
        rest = after_authorizations;
    }
    let unsigned_fields = consumed(payload, rest)?;
    let (parity_item, rest) = required(rest)?;
    let recovery_id = item::y_parity(&parity_item).map_err(malformed)?;
    let (r_item, rest) = required(rest)?;
    let r_scalar = scalar_of(&r_item)?;
    let (s_item, rest) = required(rest)?;
    let s_scalar = low_s(&s_item)?;
    if next_item(rest)?.is_some() {
        return Err(RecoverSenderError::MalformedTransaction);
    }
    let _: item::AccessList<'_> = item::validate_access_list_entries(access_entries)?;
    if let Some(entries) = authorization_entries {
        let _: item::AuthorizationList<'_> = item::validate_authorization_list_entries(entries)?;
    }
    if r_scalar.is_zero() || s_scalar.is_zero() {
        return Err(RecoverSenderError::InvalidSignature);
    }
    let mut keccak = Keccak256::EMPTY;
    keccak.update_public(&[transaction_type]);
    keccak.update_public(rlp::list_prefix(unsigned_fields.len()).as_bytes());
    keccak.update_public(unsigned_fields);
    keccak.finalize_public(signing_hash);
    Ok(Parsed { r_scalar, s_scalar, recovery_id })
}

/// The payload of the one list `encoded` holds.
fn root_list(encoded: &[u8]) -> Result<&[u8], RecoverSenderError> {
    match rlp::decode(encoded)? {
        Item::List(payload) => Ok(payload),
        Item::Bytes(_) => Err(RecoverSenderError::MalformedTransaction),
    }
}

/// The item at the front of `rest` and the bytes after it, or `None` when `rest` is empty.
fn next_item(rest: &[u8]) -> Result<Option<(Item<'_>, &[u8])>, RecoverSenderError> {
    if rest.is_empty() {
        return Ok(None);
    }
    Ok(Some(rlp::decode_item(rest)?))
}

/// The item at the front of `rest` and the bytes after it.
fn required(rest: &[u8]) -> Result<(Item<'_>, &[u8]), RecoverSenderError> {
    next_item(rest)?.ok_or(RecoverSenderError::MalformedTransaction)
}

/// Checks the item at the front of `rest` with `check`, and returns the bytes after it.
fn field<'input, T>(
    rest: &'input [u8],
    check: fn(&Item<'input>) -> Result<T, FieldError>,
) -> Result<&'input [u8], RecoverSenderError> {
    let (item, after) = required(rest)?;
    let _: T = check(&item).map_err(malformed)?;
    Ok(after)
}

/// The payload of the list at the front of `rest`, and the bytes after it.
fn list_payload(rest: &[u8]) -> Result<(&[u8], &[u8]), RecoverSenderError> {
    let (item, after) = required(rest)?;
    let Item::List(entries) = item else { return Err(RecoverSenderError::MalformedTransaction) };
    Ok((entries, after))
}

/// The bytes of `whole` before its suffix `rest`; a `rest` longer than `whole` reads as a
/// malformed transaction.
fn consumed<'input>(whole: &'input [u8], rest: &[u8]) -> Result<&'input [u8], RecoverSenderError> {
    whole
        .len()
        .checked_sub(rest.len())
        .and_then(|used| whole.get(..used))
        .ok_or(RecoverSenderError::MalformedTransaction)
}

/// The scalar of a canonical integer item.
fn scalar_of(item: &Item<'_>) -> Result<Scalar, RecoverSenderError> {
    let bytes = item::big_endian(item).map_err(malformed)?;
    Ok(Scalar::decode(&bytes)?)
}

/// The scalar of a canonical integer item that is at most half the group order.
fn low_s(item: &Item<'_>) -> Result<Scalar, RecoverSenderError> {
    let s_scalar = scalar_of(item)?;
    if !s_scalar.is_low_s() {
        return Err(RecoverSenderError::InvalidSignature);
    }
    Ok(s_scalar)
}

/// The value of the canonical big-endian bytes `bytes` when it fits a `u128`.
fn small_integer(bytes: &[u8]) -> Option<u128> {
    if bytes.len() > size_of::<u128>() {
        return None;
    }
    let mut value: u128 = 0;
    for &byte in bytes {
        value = (value << u8::BITS) | u128::from(byte);
    }
    Some(value)
}

/// The transaction error of an item that is not the field a transaction requires.
const fn malformed(failure: FieldError) -> RecoverSenderError {
    match failure {
        FieldError::MalformedField => RecoverSenderError::MalformedTransaction,
    }
}

#[cfg(test)]
mod tests {
    use bittensor_crypto::secp256k1::PrivateKey;

    use super::*;
    use crate::transaction::{Eip7702, Transaction};

    #[test]
    fn scalar_of_reads_canonical_integers_and_rejects_the_group_order() {
        let mut expected = [0_u8; field::MAX_FIELD_BYTES];
        expected[31] = 0x80;
        assert_eq!(scalar_of(&Item::Bytes(&[0x80])).map(|value| value.encode()), Ok(expected));
        let maximum = [0xFF_u8; field::MAX_FIELD_BYTES];
        assert_eq!(
            scalar_of(&Item::Bytes(&maximum)).map(|value| value.encode()),
            Err(RecoverSenderError::InvalidScalar(scalar::DecodeError::NonCanonical))
        );
        assert_eq!(
            scalar_of(&Item::Bytes(&[0, 1])).map(|value| value.encode()),
            Err(RecoverSenderError::MalformedTransaction)
        );
    }

    #[test]
    fn integer_fields_keep_canonical_byte_boundaries() {
        let rows: [(u64, &[u8]); 7] = [
            (0, &[0x80]),
            (1, &[1]),
            (0x7F, &[0x7F]),
            (0x80, &[0x81, 0x80]),
            (0xFF, &[0x81, 0xFF]),
            (0x100, &[0x82, 1, 0]),
            (u64::MAX, &[0x88, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]),
        ];
        for (value, expected) in rows {
            let field = Field::Integer(value);
            let mut encoded = [0_u8; field::MAX_ENCODED_FIELD_BYTES];
            assert_eq!(field.encode(&mut encoded), expected);
            assert_eq!(field.encoded_len(), expected.len());
            let item = rlp::decode(expected).unwrap();
            let mut big = [0_u8; field::MAX_FIELD_BYTES];
            // reason: the last 8 of 32 bytes take the 8 bytes of a u64.
            for (slot, byte) in big[24..].iter_mut().zip(value.to_be_bytes()) {
                *slot = byte;
            }
            assert_eq!(item::big_endian(&item), Ok(big));
            assert_eq!(scalar_of(&item).map(|scalar| scalar.encode()), Ok(big));
        }
        let mut maximum = [0xFF_u8; 33];
        maximum[0] = 0xA0;
        let maximum_item = rlp::decode(&maximum).unwrap();
        assert_eq!(item::big_endian(&maximum_item), Ok([0xFF; field::MAX_FIELD_BYTES]));
        assert_eq!(
            scalar_of(&maximum_item).map(|scalar| scalar.encode()),
            Err(RecoverSenderError::InvalidScalar(scalar::DecodeError::NonCanonical))
        );
        let mut too_wide = [1_u8; 34];
        too_wide[0] = 0xA1;
        let malformed: [&[u8]; 4] = [&[0], &[0x82, 0, 1], &too_wide, &[0xC0]];
        for encoded in malformed {
            let item = rlp::decode(encoded).unwrap();
            assert_eq!(item::big_endian(&item), Err(FieldError::MalformedField));
            assert_eq!(
                scalar_of(&item).map(|scalar| scalar.encode()),
                Err(RecoverSenderError::MalformedTransaction)
            );
        }
    }

    #[test]
    fn small_integer_holds_values_below_two_to_the_128() {
        assert_eq!(small_integer(&[]), Some(0));
        assert_eq!(small_integer(&[0xFF; 16]), Some(u128::MAX));
        let mut overflow = [0_u8; 17];
        overflow[0] = 1;
        assert_eq!(small_integer(&overflow), None);
    }

    #[test]
    fn zero_signature_scalars_preserve_precedence_and_fail_as_invalid_signature() {
        // Valid typed 0x02 transaction with r = 0 (0x80) and s = 1 (0x01): InvalidSignature.
        let zero_r = [
            transaction::EIP1559_TYPE,
            0xCC,
            0x01,
            0x80,
            0x80,
            0x80,
            0x80,
            0x80,
            0x80,
            0x80,
            0xC0,
            0x80,
            0x80,
            0x01,
        ];
        assert_eq!(recover(&zero_r), Err(RecoverSenderError::InvalidSignature));

        // Same with an invalid access list entry: InvalidAccessList still precedes zero r.
        let zero_r_bad_access = [
            transaction::EIP1559_TYPE,
            0xCD,
            0x01,
            0x80,
            0x80,
            0x80,
            0x80,
            0x80,
            0x80,
            0x80,
            0xC1,
            0x80,
            0x80,
            0x80,
            0x01,
        ];
        assert_eq!(
            recover(&zero_r_bad_access),
            Err(RecoverSenderError::InvalidAccessList(AccessListError::InvalidAccessList))
        );

        // Legacy with v = 37, r = 1, s = 0: InvalidSignature; with v = 36, MalformedTransaction.
        let legacy_zero_s = [0xC9, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x25, 0x01, 0x80];
        assert_eq!(recover(&legacy_zero_s), Err(RecoverSenderError::InvalidSignature));
        let legacy_bad_v_zero_s = [0xC9, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x24, 0x01, 0x80];
        assert_eq!(recover(&legacy_bad_v_zero_s), Err(RecoverSenderError::MalformedTransaction));
    }

    #[test]
    fn recover_rejects_empty_truncated_and_unsupported_input() {
        assert_eq!(recover(&[]), Err(RecoverSenderError::MalformedTransaction));
        assert_eq!(recover(&[0x01]), Err(RecoverSenderError::MalformedRlp(DecodeError::Malformed)));
        assert_eq!(recover(&[0x02, 0xC0]), Err(RecoverSenderError::MalformedTransaction));
        assert_eq!(recover(&[0x03]), Err(RecoverSenderError::UnsupportedTransactionType));
        assert_eq!(recover(&[0x01, 0x80]), Err(RecoverSenderError::MalformedTransaction));
    }

    #[test]
    fn typed_recover_rejects_zero_chain_id_while_permitting_eip7702_wildcard_auth_chain_id() {
        // Construct a syntactically well-formed typed 0x02 transaction with chain_id = 0 (0x80):
        // [0x80 (chain_id=0), 0x80 (nonce), 0x80 (tip), 0x80 (fee), 0x80 (gas), 0x80 (to),
        //  0x80 (value), 0x80 (data), 0xC0 (access_list), 0x80 (y_parity), 0x01 (r), 0x01 (s)]
        let zero_chain_1559 = [
            transaction::EIP1559_TYPE,
            0xCC,
            0x80,
            0x80,
            0x80,
            0x80,
            0x80,
            0x80,
            0x80,
            0x80,
            0xC0,
            0x80,
            0x01,
            0x01,
        ];
        assert_eq!(recover(&zero_chain_1559), Err(RecoverSenderError::MalformedTransaction));

        // Same for typed 0x01 (EIP-2930) with chain_id = 0.
        let zero_chain_2930 = [
            transaction::EIP2930_TYPE,
            0xCB,
            0x80,
            0x80,
            0x80,
            0x80,
            0x80,
            0x80,
            0x80,
            0xC0,
            0x80,
            0x01,
            0x01,
        ];
        assert_eq!(recover(&zero_chain_2930), Err(RecoverSenderError::MalformedTransaction));

        // Sign a real EIP-7702 transaction with chain_id = 1 and an authorization item whose
        // chain_id is 0 (wildcard): sender recovery must succeed and match the signer's H160.
        let wildcard_auth_list = [
            0xDB_u8, 0xDA, 0x80, 0x94, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0x80, 0x80, 0x01, 0x01,
        ];
        let zero = [0_u8; transaction::QUANTITY_BYTES];
        let tx = Transaction::Eip7702(Eip7702 {
            chain_id: 1,
            nonce_le: zero,
            max_priority_fee_per_gas_le: zero,
            max_fee_per_gas_le: zero,
            gas_limit_le: zero,
            to: Some([0x11_u8; h160::ADDRESS_BYTES]),
            value_le: zero,
            data: &[],
            access_list_rlp: &[0xC0],
            authorization_list_rlp: &wildcard_auth_list,
        });
        let mut key_bytes = [0_u8; 32];
        key_bytes[31] = 1;
        let mut key = PrivateKey::ZERO;
        key.fill(&key_bytes);
        let expected_sender = h160::try_from_private_key(&key).unwrap();
        let mut signed = [0_u8; 256];
        let written = transaction::sign(&tx, &key, &mut signed).unwrap();
        assert_eq!(recover(&signed[..written]), Ok(expected_sender));
    }
}
