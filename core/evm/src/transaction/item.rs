//! The RLP items of a transaction: integer, address and y-parity fields, access lists and
//! EIP-7702 authorization lists.

use core::error::Error;
use core::fmt;

use crate::h160;
use crate::rlp::{self, DecodeError, Item};
use crate::transaction::field;

/// Bytes of a storage key of an access list.
const STORAGE_KEY_BYTES: usize = 32;

/// Bytes of the widest chain id: a `u64`.
const MAX_CHAIN_ID_BYTES: usize = size_of::<u64>();

/// Reasons one item is not the field a transaction requires.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FieldError {
    /// The item is a list, an integer with a leading zero or over 32 bytes, an address of
    /// another length, or a y parity other than empty or 1.
    MalformedField,
}

/// Reasons an access list is rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessListError {
    /// The list is canonical RLP, and not a list of [address, list of storage keys] entries.
    InvalidAccessList,
    /// The bytes are not canonical RLP; the inner error says why.
    MalformedRlp(DecodeError),
}

impl From<DecodeError> for AccessListError {
    fn from(source: DecodeError) -> Self {
        Self::MalformedRlp(source)
    }
}

impl fmt::Display for AccessListError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidAccessList => {
                "access list does not match address and storage key structure"
            }
            Self::MalformedRlp(_) => "access list RLP framing is invalid",
        })
    }
}

impl Error for AccessListError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidAccessList => None,
            Self::MalformedRlp(source) => Some(source),
        }
    }
}

/// Reasons an EIP-7702 authorization list is rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthorizationListError {
    /// The list is canonical RLP, and empty, longer than 255 entries, or holds an entry that is
    /// not [chain id, address, nonce, y parity, r, s].
    InvalidAuthorizationList,
    /// The bytes are not canonical RLP; the inner error says why.
    MalformedRlp(DecodeError),
}

impl From<DecodeError> for AuthorizationListError {
    fn from(source: DecodeError) -> Self {
        Self::MalformedRlp(source)
    }
}

impl fmt::Display for AuthorizationListError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidAuthorizationList => {
                "authorization list is empty, exceeds 255 entries, or has an invalid entry"
            }
            Self::MalformedRlp(_) => "authorization list RLP framing is invalid",
        })
    }
}

impl Error for AuthorizationListError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidAuthorizationList => None,
            Self::MalformedRlp(source) => Some(source),
        }
    }
}

/// The canonical RLP of an access list whose entries are [address, list of storage keys].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct AccessList<'input> {
    /// The encoding.
    encoded: &'input [u8],
}

impl<'input> AccessList<'input> {
    /// The encoding.
    pub(crate) const fn as_bytes(self) -> &'input [u8] {
        self.encoded
    }
}

/// The canonical RLP of 1 to 255 EIP-7702 authorizations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct AuthorizationList<'input> {
    /// The encoding.
    encoded: &'input [u8],
}

impl<'input> AuthorizationList<'input> {
    /// The encoding.
    pub(crate) const fn as_bytes(self) -> &'input [u8] {
        self.encoded
    }
}

/// The bytes of a byte-string item.
pub(crate) const fn bytes<'input>(item: &Item<'input>) -> Result<&'input [u8], FieldError> {
    match *item {
        Item::Bytes(payload) => Ok(payload),
        Item::List(_) => Err(FieldError::MalformedField),
    }
}

/// The bytes of a canonical integer: at most 32, with no leading zero.
pub(crate) fn integer_bytes<'input>(item: &Item<'input>) -> Result<&'input [u8], FieldError> {
    let payload = bytes(item)?;
    if payload.len() > field::MAX_FIELD_BYTES || payload.first() == Some(&0) {
        return Err(FieldError::MalformedField);
    }
    Ok(payload)
}

/// The 32 big-endian bytes of a canonical integer.
pub(crate) fn big_endian(item: &Item<'_>) -> Result<[u8; field::MAX_FIELD_BYTES], FieldError> {
    let payload = integer_bytes(item)?;
    let mut padded = [0_u8; field::MAX_FIELD_BYTES];
    // reason: the payload holds at most MAX_FIELD_BYTES bytes, so it fills the tail of `padded`.
    for (slot, byte) in padded.iter_mut().rev().zip(payload.iter().rev()) {
        *slot = *byte;
    }
    Ok(padded)
}

/// The bytes of a chain id: a canonical integer of at most 8 bytes.
pub(crate) fn chain_id<'input>(item: &Item<'input>) -> Result<&'input [u8], FieldError> {
    let payload = integer_bytes(item)?;
    if payload.len() > MAX_CHAIN_ID_BYTES {
        return Err(FieldError::MalformedField);
    }
    Ok(payload)
}

/// The y parity of a canonical integer that is 0 or 1.
pub(crate) fn y_parity(item: &Item<'_>) -> Result<u8, FieldError> {
    match integer_bytes(item)? {
        [] => Ok(0),
        [1] => Ok(1),
        _ => Err(FieldError::MalformedField),
    }
}

/// The destination of an address field: absent for a contract creation, else 20 bytes.
pub(crate) fn address(item: &Item<'_>) -> Result<Option<[u8; h160::ADDRESS_BYTES]>, FieldError> {
    let payload = bytes(item)?;
    if payload.is_empty() {
        return Ok(None);
    }
    match <[u8; h160::ADDRESS_BYTES]>::try_from(payload) {
        Ok(destination) => Ok(Some(destination)),
        Err(_) => Err(FieldError::MalformedField),
    }
}

/// The canonical RLP of the empty access list.
const EMPTY_ACCESS_LIST: &[u8] = &[0xC0];

/// Validates the already-extracted payload `entries` of an access list and returns the validated
/// slice.
pub(crate) fn validate_access_list_entries(
    entries: &[u8],
) -> Result<AccessList<'_>, AccessListError> {
    let mut rest = entries;
    // Bound: each step consumes at least one byte of the list payload.
    while !rest.is_empty() {
        let (entry, later) = rlp::decode_item(rest)?;
        let _: &[u8] = access_list_entry(&entry)?;
        rest = later;
    }
    Ok(AccessList { encoded: entries })
}

/// The access list `encoded`: one canonical RLP list of entries, each [20-byte address, list of
/// 32-byte storage keys].
pub(crate) fn access_list(encoded: &[u8]) -> Result<AccessList<'_>, AccessListError> {
    let Item::List(entries) = rlp::decode(encoded)? else {
        return Err(AccessListError::InvalidAccessList);
    };
    let _: AccessList<'_> = validate_access_list_entries(entries)?;
    Ok(AccessList { encoded })
}

/// As [`access_list`], treating an empty slice as the canonical empty access list (`0xC0`).
pub(crate) fn access_list_or_empty(encoded: &[u8]) -> Result<AccessList<'_>, AccessListError> {
    if encoded.is_empty() {
        return Ok(AccessList { encoded: EMPTY_ACCESS_LIST });
    }
    access_list(encoded)
}

/// Validates the already-extracted payload `entries` of an EIP-7702 authorization list (1 to 255
/// entries) and returns the validated list.
pub(crate) fn validate_authorization_list_entries(
    entries: &[u8],
) -> Result<AuthorizationList<'_>, AuthorizationListError> {
    if entries.is_empty() {
        return Err(AuthorizationListError::InvalidAuthorizationList);
    }
    let mut rest = entries;
    let mut count: u8 = 0;
    // Bound: each step consumes at least one byte of the list payload.
    while !rest.is_empty() {
        let (entry, later) = rlp::decode_item(rest)?;
        // The pinned Frontier contract takes at most 255 authorizations: exactly the counts a
        // u8 holds.
        let Some(next) = count.checked_add(1) else {
            return Err(AuthorizationListError::InvalidAuthorizationList);
        };
        count = next;
        let _: &[u8] = authorization(&entry)?;
        rest = later;
    }
    Ok(AuthorizationList { encoded: entries })
}

/// The authorization list `encoded`: one canonical RLP list of 1 to 255 authorizations, each
/// [chain id, address, nonce, y parity, r, s].
pub(crate) fn authorization_list(
    encoded: &[u8],
) -> Result<AuthorizationList<'_>, AuthorizationListError> {
    let decoded = rlp::decode(encoded)?;
    let Item::List(entries) = decoded else {
        return Err(AuthorizationListError::InvalidAuthorizationList);
    };
    let _: AuthorizationList<'_> = validate_authorization_list_entries(entries)?;
    Ok(AuthorizationList { encoded })
}

/// The item at the front of `rest` and the bytes after it, or `None` when `rest` is empty.
fn next(rest: &[u8]) -> Result<Option<(Item<'_>, &[u8])>, DecodeError> {
    if rest.is_empty() {
        return Ok(None);
    }
    rlp::decode_item(rest).map(Some)
}

/// Whether `item` is a byte string of exactly `len` bytes.
const fn is_bytes_of(item: &Item<'_>, len: usize) -> bool {
    match *item {
        Item::Bytes(payload) => payload.len() == len,
        Item::List(_) => false,
    }
}

/// Checks one access-list entry (`[20-byte address, list of 32-byte storage keys]`) and returns
/// its encoded fields slice.
fn access_list_entry<'entry>(entry: &Item<'entry>) -> Result<&'entry [u8], AccessListError> {
    let invalid = AccessListError::InvalidAccessList;
    let Item::List(fields) = *entry else { return Err(invalid) };
    let Some((address_item, rest)) = next(fields)? else { return Err(invalid) };
    if !is_bytes_of(&address_item, h160::ADDRESS_BYTES) {
        return Err(invalid);
    }
    let Some((keys_item, rest)) = next(rest)? else { return Err(invalid) };
    let Item::List(mut keys) = keys_item else { return Err(invalid) };
    if next(rest)?.is_some() {
        return Err(invalid);
    }
    // Bound: each step consumes at least one byte of the key list.
    while !keys.is_empty() {
        let (key, later) = rlp::decode_item(keys)?;
        if !is_bytes_of(&key, STORAGE_KEY_BYTES) {
            return Err(invalid);
        }
        keys = later;
    }
    Ok(fields)
}

/// The next field of an authorization: a missing field and a malformed one are distinct.
fn authorization_field(rest: &[u8]) -> Result<(Item<'_>, &[u8]), AuthorizationListError> {
    match next(rest) {
        Ok(Some(found)) => Ok(found),
        Ok(None) => Err(AuthorizationListError::InvalidAuthorizationList),
        Err(failure) => Err(AuthorizationListError::MalformedRlp(failure)),
    }
}

/// Checks one authorization (`[chain id, address, nonce, y parity, r, s]`) and returns its
/// encoded fields slice.
fn authorization<'entry>(entry: &Item<'entry>) -> Result<&'entry [u8], AuthorizationListError> {
    let invalid = AuthorizationListError::InvalidAuthorizationList;
    let Item::List(fields) = *entry else { return Err(invalid) };
    let (chain_item, rest) = authorization_field(fields)?;
    let _: &[u8] = chain_id(&chain_item).map_err(|FieldError::MalformedField| invalid)?;
    let (address_item, rest) = authorization_field(rest)?;
    if !is_bytes_of(&address_item, h160::ADDRESS_BYTES) {
        return Err(invalid);
    }
    let (nonce_item, rest) = authorization_field(rest)?;
    let _: &[u8] = integer_bytes(&nonce_item).map_err(|FieldError::MalformedField| invalid)?;
    let (parity_item, rest) = authorization_field(rest)?;
    let _: u8 = y_parity(&parity_item).map_err(|FieldError::MalformedField| invalid)?;
    let (r_item, rest) = authorization_field(rest)?;
    let _: &[u8] = integer_bytes(&r_item).map_err(|FieldError::MalformedField| invalid)?;
    let (s_item, rest) = authorization_field(rest)?;
    let _: &[u8] = integer_bytes(&s_item).map_err(|FieldError::MalformedField| invalid)?;
    if next(rest)?.is_some() {
        return Err(invalid);
    }
    Ok(fields)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests;

    /// One access-list entry with the address 0x11.. and the key 0x22...
    fn valid_access_list() -> [u8; 58] {
        tests::hex(concat!(
            "f838f794",
            "1111111111111111111111111111111111111111",
            "e1a0",
            "2222222222222222222222222222222222222222222222222222222222222222"
        ))
    }

    #[test]
    fn access_list_enforces_address_and_storage_key_structure() {
        let valid = valid_access_list();
        assert_eq!(access_list(&valid).map(AccessList::as_bytes), Ok(&valid[..]));
        assert_eq!(access_list(&[0xC1, 0x80]), Err(AccessListError::InvalidAccessList));
        let mut wrong_address = valid;
        wrong_address[3] = 0x93;
        assert_eq!(access_list(&wrong_address), Err(AccessListError::InvalidAccessList));
        let mut wrong_key = valid;
        wrong_key[25] = 0x9F;
        assert_eq!(access_list(&wrong_key), Err(AccessListError::InvalidAccessList));
        let mut extra_field = valid;
        extra_field[24] = 0xC0;
        assert_eq!(access_list(&extra_field), Err(AccessListError::InvalidAccessList));
    }

    #[test]
    fn access_list_reports_malformed_rlp() {
        assert_eq!(
            access_list(&[0x81, 0x00]),
            Err(AccessListError::MalformedRlp(DecodeError::Malformed))
        );
        assert_eq!(access_list(&[0x80]), Err(AccessListError::InvalidAccessList));
    }

    #[test]
    fn authorization_list_takes_authorization_signatures_as_opaque_integers() {
        assert_eq!(
            authorization_list(&[0xC0]),
            Err(AuthorizationListError::InvalidAuthorizationList)
        );
        let empty_signature: [u8; 28] =
            tests::hex("dbda0194111111111111111111111111111111111111111180808080");
        assert_eq!(
            authorization_list(&empty_signature).map(AuthorizationList::as_bytes),
            Ok(&empty_signature[..])
        );
        let order_s: [u8; 62] = tests::hex(
            "f83cf83a019411111111111111111111111111111111111111118080a0fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd036414101",
        );
        assert_eq!(authorization_list(&order_s).map(AuthorizationList::as_bytes), Ok(&order_s[..]));
        let order_r: [u8; 62] = tests::hex(
            "f83cf83a01941111111111111111111111111111111111111111808001a0fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141",
        );
        assert_eq!(authorization_list(&order_r).map(AuthorizationList::as_bytes), Ok(&order_r[..]));
    }

    #[test]
    fn authorization_list_reports_malformed_rlp_and_bad_entries() {
        assert_eq!(
            authorization_list(&[0xC2, 0x81, 0x00]),
            Err(AuthorizationListError::MalformedRlp(DecodeError::Malformed))
        );
        let mut bad_parity: [u8; 28] =
            tests::hex("dbda0194111111111111111111111111111111111111111180808080");
        bad_parity[25] = 0x02;
        assert_eq!(
            authorization_list(&bad_parity),
            Err(AuthorizationListError::InvalidAuthorizationList)
        );
    }

    #[test]
    fn integer_fields_reject_leading_zeros_width_and_lists() {
        let maximum = [0xFF_u8; 32];
        let maximum_item = Item::Bytes(&maximum);
        assert_eq!(big_endian(&maximum_item), Ok(maximum));
        for item in
            [Item::Bytes(&[0]), Item::Bytes(&[0, 1]), Item::Bytes(&[1; 33]), Item::List(&[])]
        {
            assert_eq!(integer_bytes(&item), Err(FieldError::MalformedField));
            assert_eq!(big_endian(&item), Err(FieldError::MalformedField));
        }
        let padded: [u8; 32] =
            tests::hex("0000000000000000000000000000000000000000000000000000000000000100");
        assert_eq!(big_endian(&Item::Bytes(&[1, 0])), Ok(padded));
    }

    #[test]
    fn chain_ids_hold_at_most_eight_bytes_and_parities_are_empty_or_one() {
        assert_eq!(chain_id(&Item::Bytes(&[0xFF; 8])), Ok(&[0xFF; 8][..]));
        assert_eq!(chain_id(&Item::Bytes(&[0xFF; 9])), Err(FieldError::MalformedField));
        assert_eq!(y_parity(&Item::Bytes(&[])), Ok(0));
        assert_eq!(y_parity(&Item::Bytes(&[1])), Ok(1));
        assert_eq!(y_parity(&Item::Bytes(&[2])), Err(FieldError::MalformedField));
        assert_eq!(address(&Item::Bytes(&[])), Ok(None));
        assert_eq!(address(&Item::Bytes(&[1; 20])), Ok(Some([1; 20])));
        assert_eq!(address(&Item::Bytes(&[1; 19])), Err(FieldError::MalformedField));
    }
}
