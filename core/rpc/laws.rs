//! Universal laws for RPC hex conversions, JSON reader state, `btauth/1` scheme invariants,
//! storage-slice adapters, and error conversions.

use bittensor_rpc::btauth::{
    self, DecodedHeaders, HeadersPlan, PayloadPlan, SchemeError, Signature, SignatureScheme,
    SignedHeadersPlan,
};
use bittensor_rpc::json::hex;
use bittensor_rpc::json::reader::{DecodedString, ParseError, Reader, Token, UnescapeError};
use bittensor_rpc::request::StorageKeys;
use bittensor_rpc::response::ResponseError;
use bittensor_rpc::response::results::BytesDecodeError;
use bittensor_rpc::response::sequences::{
    BlockDecodeError, SequenceDecodeError, StorageChange, StorageChangeDecodeError, StorageChanges,
};

/// `hex::digit` partitions every byte into its nibble value or `None`.
pub fn hex_digit_partitions_all_bytes(byte: u8) {
    match hex::digit(byte) {
        Some(nibble) => {
            assert!(nibble < 16);
            if byte.is_ascii_digit() {
                assert_eq!(nibble, byte - b'0');
            } else if (b'a'..=b'f').contains(&byte) {
                assert_eq!(nibble, byte - b'a' + 10);
            } else {
                assert!((b'A'..=b'F').contains(&byte));
                assert_eq!(nibble, byte - b'A' + 10);
            }
        }
        None => {
            assert!(!byte.is_ascii_digit());
            assert!(!(b'a'..=b'f').contains(&byte));
            assert!(!(b'A'..=b'F').contains(&byte));
        }
    }
}

/// `hex::lowercase` maps every 4-bit nibble to its lowercase ASCII hex digit, inverting
/// `hex::digit`.
pub fn hex_lowercase_round_trips_through_digit(nibble: u8) {
    if nibble < 16 {
        let character = hex::lowercase(nibble);
        assert_eq!(hex::digit(character), Some(nibble));
        if nibble < 10 {
            assert_eq!(character, b'0' + nibble);
        } else {
            assert_eq!(character, b'a' + (nibble - 10));
        }
    }
}

/// `hex::encoded_len` doubles lengths within `usize::MAX / 2` and returns `None` on overflow.
pub fn hex_encoded_len_matches_checked_double(length: usize) {
    assert_eq!(hex::encoded_len(length), length.checked_mul(2));
}

/// A fresh JSON `Reader` starts at zero offset and zero nesting depth.
pub fn reader_new_starts_at_zero(input: &[u8]) {
    let reader = Reader::new(input);
    assert_eq!(reader.value_start(), 0);
    assert_eq!(reader.depth(), 0);
}

/// `Token::key_or_end` extracts object keys, ends on `EndObject`, and rejects all other tokens.
pub fn token_key_or_end_partitions_tokens(token: Token<'_>) {
    match token {
        Token::EndObject => assert!(matches!(token.key_or_end(), Ok(None))),
        Token::Key(key) => {
            assert!(
                token
                    .key_or_end()
                    .is_ok_and(|value| value.is_some_and(|extracted| extracted.len() == key.len()))
            );
        }
        Token::BeginObject
        | Token::BeginArray
        | Token::EndArray
        | Token::String(_)
        | Token::Number(_)
        | Token::Boolean(_)
        | Token::Null => assert!(matches!(token.key_or_end(), Err(ParseError::Malformed))),
    }
}

/// `UnescapeError::into_parse` always maps to `ParseError::Malformed`.
pub fn unescape_error_maps_to_malformed(error: UnescapeError) {
    assert_eq!(error.into_parse(), ParseError::Malformed);
}

/// `SignatureScheme::parse_crypto_type` and `crypto_type` round-trip all supported schemes and
/// partition post-quantum (`7..=12`) from unknown codes.
pub fn btauth_scheme_crypto_type_round_trips_and_partitions(scheme: SignatureScheme, code: u8) {
    assert_eq!(SignatureScheme::parse_crypto_type(scheme.crypto_type()), Ok(scheme));
    match SignatureScheme::parse_crypto_type(code) {
        Ok(parsed) => assert_eq!(parsed.crypto_type(), code),
        Err(SchemeError::UnsupportedPostQuantum) => assert!((7..=12).contains(&code)),
        Err(SchemeError::UnknownScheme) => {
            assert!(!matches!(code, 0 | 1 | 4 | 6 | 7..=12));
        }
    }
}

/// `SignatureScheme` predicates and signature lengths agree across classical and hashed schemes.
pub fn btauth_scheme_metadata_stays_consistent(scheme: SignatureScheme) {
    if scheme.is_hashed() {
        assert_eq!(scheme.signature_len(), btauth::HASHED_SIGNATURE_BYTES);
        assert!(scheme.emits_crypto_header());
    } else {
        assert_eq!(scheme.signature_len(), btauth::SIGNATURE_BYTES);
        assert_eq!(scheme.emits_crypto_header(), scheme != SignatureScheme::Sr25519);
    }
}

/// `DecodedString::new` preserves the borrowed raw slice length.
pub fn decoded_string_new_preserves_raw_slice(raw: &[u8]) {
    let decoded = DecodedString::new(raw);
    assert_eq!(decoded.raw().len(), raw.len());
}

/// `Signature::as_bytes` matches `Signature::scheme().signature_len()`, and `DecodedHeaders`
/// reports its signature's scheme.
pub fn btauth_signature_length_and_decoded_scheme_match(
    signature: Signature<'_>,
    headers: &DecodedHeaders<'_, '_>,
) {
    assert_eq!(signature.as_bytes().len(), signature.scheme().signature_len());
    assert_eq!(headers.scheme(), headers.signature.scheme());
}

/// `PayloadPlan`, `HeadersPlan`, and `SignedHeadersPlan` report `is_empty` iff `len == 0`.
pub fn btauth_plan_is_empty_matches_zero_len(
    payload_plan: PayloadPlan<'_, '_>,
    headers_plan: HeadersPlan<'_, '_>,
    signed_plan: SignedHeadersPlan<'_, '_>,
) {
    assert_eq!(payload_plan.is_empty(), payload_plan.len() == 0);
    assert_eq!(headers_plan.is_empty(), headers_plan.len() == 0);
    assert_eq!(signed_plan.is_empty(), signed_plan.len() == 0);
}

/// `StorageKeys` for `&[&[u8]]` reports slice length and checks index bounds.
pub fn storage_keys_slice_reports_count_and_bounds(keys: &[&[u8]], index: usize) {
    assert_eq!(StorageKeys::count(&keys), keys.len());
    assert_eq!(StorageKeys::key(&keys, index).is_some(), index < keys.len());
}

/// `StorageChanges` for `[StorageChange]` reports slice length and writes in-bounds slots.
pub fn storage_changes_slice_sets_in_bounds_slot(
    mut slots: [StorageChange; 2],
    change: StorageChange,
    index: usize,
) {
    assert_eq!(StorageChanges::len(&slots[..]), 2);
    StorageChanges::set(&mut slots[..], index, &change);
    if index == 0 {
        assert_eq!(slots[0], change);
    } else if index == 1 {
        assert_eq!(slots[1], change);
    }
}

/// Intra-crate error `From` impls across `response` preserve their inner `ParseError`.
pub fn rpc_error_from_impls_preserve_inner(parse_err: ParseError) {
    assert_eq!(ResponseError::from(parse_err), ResponseError::MalformedJson(parse_err));
    assert_eq!(BytesDecodeError::from(parse_err), BytesDecodeError::MalformedJson(parse_err));
    assert_eq!(SequenceDecodeError::from(parse_err), SequenceDecodeError::MalformedJson(parse_err));
    assert_eq!(BlockDecodeError::from(parse_err), BlockDecodeError::MalformedJson(parse_err));
    assert_eq!(
        StorageChangeDecodeError::from(parse_err),
        StorageChangeDecodeError::MalformedJson(parse_err)
    );
}
