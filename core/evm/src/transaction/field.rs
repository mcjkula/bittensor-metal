//! One RLP byte-string field of a transaction: an integer as its minimal big-endian bytes, or
//! an address.

use core::slice;

use crate::h160;

/// Bytes of the widest field: a 256-bit integer.
pub(crate) const MAX_FIELD_BYTES: usize = 32;

/// Bytes of the widest encoded field: a short-string prefix and 32 bytes.
pub(crate) const MAX_ENCODED_FIELD_BYTES: usize = MAX_FIELD_BYTES + 1;

/// The RLP prefix of the empty string; a short string of n bytes has this plus n.
const EMPTY_BYTES: u8 = 0x80;

/// Largest single byte that is its own RLP encoding.
const MAX_SINGLE_BYTE: u8 = 0x7F;

/// One field, borrowed where its value lies and encoded only where it is hashed, measured or
/// written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Field<'value> {
    /// A 256-bit little-endian integer.
    Quantity(&'value [u8; MAX_FIELD_BYTES]),
    /// A 64-bit integer.
    Integer(u64),
    /// An address, or `None` for the empty destination of a contract creation.
    Address(Option<&'value [u8; h160::ADDRESS_BYTES]>),
    /// A big-endian integer of at most [`MAX_FIELD_BYTES`] bytes.
    BigEndian(&'value [u8]),
}

impl Field<'_> {
    /// Writes the field's RLP encoding into the tail of `encoded` and returns that tail.
    pub(crate) fn encode<'encoded>(
        &self,
        encoded: &'encoded mut [u8; MAX_ENCODED_FIELD_BYTES],
    ) -> &'encoded [u8] {
        let [_, payload @ ..] = encoded;
        let start = match *self {
            Self::Quantity(value_le) => match value_le.iter().rposition(|&byte| byte != 0) {
                Some(top) => {
                    let significant_len = top.saturating_add(1);
                    let significant_le = value_le.get(..significant_len).unwrap_or(&[]);
                    // reason: `significant_le` holds at most `MAX_FIELD_BYTES` bytes, written
                    // least-significant first into the tail of `payload`.
                    for (slot, &byte) in payload.iter_mut().rev().zip(significant_le) {
                        *slot = byte;
                    }
                    MAX_FIELD_BYTES.saturating_sub(significant_len)
                }
                None => MAX_FIELD_BYTES,
            },
            Self::Integer(0) | Self::Address(None) => MAX_FIELD_BYTES,
            Self::Integer(value) => {
                let bytes = value.to_be_bytes();
                let skip = usize::try_from(value.leading_zeros() / u8::BITS).unwrap_or(0);
                let significant = bytes.get(skip..).unwrap_or(&[]);
                right_align(significant, payload);
                MAX_FIELD_BYTES.saturating_sub(significant.len())
            }
            Self::Address(Some(address)) => {
                right_align(address, payload);
                MAX_FIELD_BYTES - h160::ADDRESS_BYTES
            }
            Self::BigEndian(value) => {
                let tail = value.get(value.len().saturating_sub(MAX_FIELD_BYTES)..).unwrap_or(&[]);
                match tail.iter().position(|&byte| byte != 0) {
                    Some(first_nz) => {
                        let significant = tail.get(first_nz..).unwrap_or(&[]);
                        right_align(significant, payload);
                        MAX_FIELD_BYTES.saturating_sub(significant.len())
                    }
                    None => MAX_FIELD_BYTES,
                }
            }
        };
        let [.., last] = payload;
        if start == MAX_FIELD_BYTES - 1 && *last <= MAX_SINGLE_BYTE {
            let [.., single] = encoded;
            return slice::from_ref(single);
        }
        let Some(item) = encoded.get_mut(start..) else { return &[] };
        if let [prefix, significant @ ..] = item
            && let Ok(len) = u8::try_from(significant.len())
        {
            // reason: at most MAX_FIELD_BYTES bytes follow the prefix, and the empty-string
            // prefix has no bit below 0x40, so the bits add as the sum.
            *prefix = EMPTY_BYTES | len;
        }
        item
    }

    /// Bytes of the field's RLP encoding.
    pub(crate) fn encoded_len(&self) -> usize {
        match *self {
            Self::Quantity(value_le) => {
                let Some(top) = value_le.iter().rposition(|&byte| byte != 0) else { return 1 };
                let [low, ..] = *value_le;
                if top == 0 && low <= MAX_SINGLE_BYTE {
                    return 1;
                }
                top.saturating_add(2)
            }
            Self::Integer(value) => {
                if value <= u64::from(MAX_SINGLE_BYTE) {
                    return 1;
                }
                let sig = usize::try_from(value.bit_width().div_ceil(u8::BITS))
                    .unwrap_or(size_of::<u64>());
                sig.saturating_add(1)
            }
            Self::Address(Some(_)) => 1_usize.saturating_add(h160::ADDRESS_BYTES),
            Self::Address(None) => 1,
            Self::BigEndian(value) => {
                let tail = value.get(value.len().saturating_sub(MAX_FIELD_BYTES)..).unwrap_or(&[]);
                let Some(first_nz) = tail.iter().position(|&byte| byte != 0) else { return 1 };
                let significant = tail.get(first_nz..).unwrap_or(&[]);
                if let [byte] = significant
                    && *byte <= MAX_SINGLE_BYTE
                {
                    return 1;
                }
                significant.len().saturating_add(1)
            }
        }
    }
}

/// Copies `value` into the end of `payload`; the bytes before it are left as they are.
fn right_align(value: &[u8], payload: &mut [u8; MAX_FIELD_BYTES]) {
    // reason: the copy pairs bytes from the end and stops at the shorter of the two.
    for (slot, byte) in payload.iter_mut().rev().zip(value.iter().rev()) {
        *slot = *byte;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether `field` encodes as `expected`, and measures as long.
    fn encodes_as(field: &Field<'_>, expected: &[u8]) -> bool {
        let mut encoded = [0xA5; MAX_ENCODED_FIELD_BYTES];
        field.encode(&mut encoded) == expected && field.encoded_len() == expected.len()
    }

    #[test]
    fn integers_drop_their_leading_zeros() {
        assert!(encodes_as(&Field::Integer(0), &[0x80]));
        assert!(encodes_as(&Field::Integer(1), &[1]));
        assert!(encodes_as(&Field::Integer(0x7F), &[0x7F]));
        assert!(encodes_as(&Field::Integer(0x80), &[0x81, 0x80]));
        assert!(encodes_as(&Field::Integer(0x0100), &[0x82, 1, 0]));
        assert!(encodes_as(
            &Field::Integer(u64::MAX),
            &[0x88, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]
        ));
        let mut value_le = [0_u8; MAX_FIELD_BYTES];
        value_le[0] = 0x34;
        value_le[1] = 0x12;
        assert!(encodes_as(&Field::Quantity(&value_le), &[0x82, 0x12, 0x34]));
        let mut all = [0xFF_u8; MAX_ENCODED_FIELD_BYTES];
        all[0] = 0xA0;
        assert!(encodes_as(&Field::Quantity(&[0xFF; MAX_FIELD_BYTES]), &all));
        assert!(encodes_as(&Field::Quantity(&[0; MAX_FIELD_BYTES]), &[0x80]));
        assert!(encodes_as(&Field::BigEndian(&[0, 0, 0x81]), &[0x81, 0x81]));
        assert!(encodes_as(&Field::BigEndian(&[0, 0, 1]), &[1]));
        assert!(encodes_as(&Field::BigEndian(&[0; 9]), &[0x80]));
    }

    #[test]
    fn addresses_keep_every_byte_and_creation_is_empty() {
        let mut address = [0_u8; h160::ADDRESS_BYTES];
        address[h160::ADDRESS_BYTES - 1] = 7;
        let mut expected = [0_u8; 1 + h160::ADDRESS_BYTES];
        expected[0] = 0x94;
        expected[h160::ADDRESS_BYTES] = 7;
        assert!(encodes_as(&Field::Address(Some(&address)), &expected));
        assert!(encodes_as(&Field::Address(None), &[0x80]));
    }
}
