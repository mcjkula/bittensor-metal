//! The canonical RLP of an EIP-2930 access list: one entry per address, each with the storage
//! keys counted for it.

use core::error::Error;
use core::fmt;

use crate::h160;
use crate::rlp::{self, MeasureError};
use crate::writer::Writer;

/// Bytes of a storage key.
pub const STORAGE_KEY_BYTES: usize = 32;

/// The RLP prefix of a 20-byte string.
const ADDRESS_PREFIX: u8 = 0x94;

/// The RLP prefix of a 32-byte string.
const STORAGE_KEY_PREFIX: u8 = 0xA0;

/// Bytes of an encoded address: its prefix and its bytes.
const ENCODED_ADDRESS_BYTES: usize = 1 + h160::ADDRESS_BYTES;

/// Bytes of an encoded storage key: its prefix and its bytes.
const ENCODED_STORAGE_KEY_BYTES: usize = 1 + STORAGE_KEY_BYTES;

/// Reasons an access list is not measured.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeasureListError {
    /// The counts do not name one count per address, or do not add up to the storage keys.
    CountMismatch,
    /// The encoding is longer than a `usize`.
    LengthOverflow,
}

impl fmt::Display for MeasureListError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::CountMismatch => "access list storage key counts do not match addresses or keys",
            Self::LengthOverflow => "access list RLP encoding length exceeds usize",
        })
    }
}

impl Error for MeasureListError {}

/// Reasons an access list is not encoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// The counts do not name one count per address, or do not add up to the storage keys.
    CountMismatch,
    /// The encoding is longer than a `usize`.
    LengthOverflow,
    /// The output is shorter than the encoding; nothing is written.
    OutputTooSmall {
        /// Bytes of the encoding.
        required: usize,
    },
}

impl fmt::Display for EncodeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::CountMismatch => {
                f.write_str("access list storage key counts do not match addresses or keys")
            }
            Self::LengthOverflow => f.write_str("access list RLP encoding length exceeds usize"),
            Self::OutputTooSmall { required } => {
                write!(f, "output buffer is smaller than the {required}-byte access list encoding")
            }
        }
    }
}

impl Error for EncodeError {}

/// The payload and encoded lengths of an access list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Layout {
    /// Bytes of the payload of the outer list.
    payload_len: usize,
    /// Bytes of the whole encoding.
    encoded_len: usize,
}

// laws: unverified -- iterates arbitrary storage key count slice via core::slice
/// Bytes of the encoding of the access list of `addresses`, each with the next
/// `storage_key_counts` keys of `storage_keys`.
pub fn byte_len(
    addresses: &[[u8; h160::ADDRESS_BYTES]],
    storage_keys: &[[u8; STORAGE_KEY_BYTES]],
    storage_key_counts: &[usize],
) -> Result<usize, MeasureListError> {
    Ok(measure(addresses, storage_keys, storage_key_counts)?.encoded_len)
}

// laws: unverified -- iterates input slices and splits mutable output slice
/// Writes at the front of `output` the access list of `addresses`, each with the next
/// `storage_key_counts` keys of `storage_keys`, and returns the bytes written.
pub fn encode(
    addresses: &[[u8; h160::ADDRESS_BYTES]],
    storage_keys: &[[u8; STORAGE_KEY_BYTES]],
    storage_key_counts: &[usize],
    output: &mut [u8],
) -> Result<usize, EncodeError> {
    let layout =
        measure(addresses, storage_keys, storage_key_counts).map_err(|failure| match failure {
            MeasureListError::CountMismatch => EncodeError::CountMismatch,
            MeasureListError::LengthOverflow => EncodeError::LengthOverflow,
        })?;
    let required = layout.encoded_len;
    let (encoded, _) =
        output.split_at_mut_checked(required).ok_or(EncodeError::OutputTooSmall { required })?;
    // `measure` sized the output for these inputs, so the write fits; the error keeps the path
    // panic-free where the optimizer cannot see that.
    write(layout.payload_len, addresses, storage_keys, storage_key_counts, encoded)
        .ok_or(EncodeError::OutputTooSmall { required })?;
    Ok(required)
}

/// Writes the outer list and every entry at the front of `output`, or returns `None` when a
/// length overflows or a write does not fit.
fn write(
    payload_len: usize,
    addresses: &[[u8; h160::ADDRESS_BYTES]],
    storage_keys: &[[u8; STORAGE_KEY_BYTES]],
    storage_key_counts: &[usize],
    output: &mut [u8],
) -> Option<()> {
    let mut writer = Writer::new(output);
    writer.put(rlp::list_prefix(payload_len).as_bytes()).ok()?;
    let mut keys = storage_keys.iter();
    // reason: `measure` returns CountMismatch unless there is one count per address.
    for (key_count, address) in storage_key_counts.iter().zip(addresses) {
        let keys_payload = key_count.checked_mul(ENCODED_STORAGE_KEY_BYTES)?;
        let keys_prefix = rlp::list_prefix(keys_payload);
        let entry_payload =
            keys_payload.checked_add(keys_prefix.len())?.checked_add(ENCODED_ADDRESS_BYTES)?;
        writer.put(rlp::list_prefix(entry_payload).as_bytes()).ok()?;
        writer.put(&[ADDRESS_PREFIX]).ok()?;
        writer.put(address).ok()?;
        writer.put(keys_prefix.as_bytes()).ok()?;
        // reason: `measure` returns CountMismatch unless the counts add up to the keys.
        for key in keys.by_ref().take(*key_count) {
            writer.put(&[STORAGE_KEY_PREFIX]).ok()?;
            writer.put(key).ok()?;
        }
    }
    Some(())
}

/// The lengths of the access list, checking every count first.
fn measure(
    addresses: &[[u8; h160::ADDRESS_BYTES]],
    storage_keys: &[[u8; STORAGE_KEY_BYTES]],
    storage_key_counts: &[usize],
) -> Result<Layout, MeasureListError> {
    if storage_key_counts.len() != addresses.len() {
        return Err(MeasureListError::CountMismatch);
    }
    let mut consumed_keys: usize = 0;
    let mut payload_len: usize = 0;
    for key_count in storage_key_counts {
        consumed_keys =
            consumed_keys.checked_add(*key_count).ok_or(MeasureListError::LengthOverflow)?;
        let keys_payload = key_count
            .checked_mul(ENCODED_STORAGE_KEY_BYTES)
            .ok_or(MeasureListError::LengthOverflow)?;
        let keys_len = rlp::encoded_list_len(keys_payload).map_err(overflow)?;
        let entry_payload =
            keys_len.checked_add(ENCODED_ADDRESS_BYTES).ok_or(MeasureListError::LengthOverflow)?;
        let entry_len = rlp::encoded_list_len(entry_payload).map_err(overflow)?;
        payload_len = payload_len.checked_add(entry_len).ok_or(MeasureListError::LengthOverflow)?;
    }
    if consumed_keys != storage_keys.len() {
        return Err(MeasureListError::CountMismatch);
    }
    let encoded_len = rlp::encoded_list_len(payload_len).map_err(overflow)?;
    Ok(Layout { payload_len, encoded_len })
}

/// The access-list error of an RLP length that does not fit a `usize`.
const fn overflow(failure: MeasureError) -> MeasureListError {
    match failure {
        MeasureError::LengthOverflow => MeasureListError::LengthOverflow,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_prefixes_are_those_of_short_strings_of_the_lengths() {
        assert_eq!(rlp::bytes_prefix(&[0; h160::ADDRESS_BYTES]).as_bytes(), [ADDRESS_PREFIX]);
        assert_eq!(rlp::bytes_prefix(&[0; STORAGE_KEY_BYTES]).as_bytes(), [STORAGE_KEY_PREFIX]);
    }

    #[test]
    fn the_empty_access_list_is_the_empty_rlp_list() {
        let mut empty = [0xA5_u8; 1];
        assert_eq!(encode(&[], &[], &[], &mut empty), Ok(1));
        assert_eq!(empty, [0xC0]);
    }

    #[test]
    fn one_address_with_one_key_is_a_long_list() {
        let mut encoded = [0xA5_u8; 58];
        assert_eq!(encode(&[[1; 20]], &[[2; 32]], &[1], &mut encoded), Ok(58));
        assert_eq!(encoded[..4], [0xF8, 0x38, 0xF7, 0x94]);
        assert_eq!(encoded[4..24], [1; 20]);
        assert_eq!(encoded[24..26], [0xE1, 0xA0]);
        assert_eq!(encoded[26..], [2; 32]);
        assert_eq!(byte_len(&[[1; 20]], &[[2; 32]], &[1]), Ok(58));
    }

    #[test]
    fn a_short_output_reports_the_length_and_keeps_its_bytes() {
        let mut short = [0xA5_u8; 57];
        assert_eq!(
            encode(&[[1; 20]], &[[2; 32]], &[1], &mut short),
            Err(EncodeError::OutputTooSmall { required: 58 })
        );
        assert_eq!(short, [0xA5; 57]);
    }

    #[test]
    fn counts_must_match_the_addresses_and_the_keys() {
        let mut output = [0xA5_u8; 64];
        assert_eq!(encode(&[[1; 20]], &[], &[], &mut output), Err(EncodeError::CountMismatch));
        assert_eq!(
            encode(&[[1; 20]], &[[2; 32]], &[2], &mut output),
            Err(EncodeError::CountMismatch)
        );
        assert_eq!(
            encode(&[[1; 20]], &[[2; 32]], &[0], &mut output),
            Err(EncodeError::CountMismatch)
        );
        assert_eq!(output, [0xA5; 64]);
        assert_eq!(byte_len(&[], &[], &[0]), Err(MeasureListError::CountMismatch));
    }

    #[test]
    fn counts_that_overflow_the_length_are_rejected() {
        let mut output = [0xA5_u8; 8];
        assert_eq!(
            encode(&[[1; 20]], &[], &[usize::MAX], &mut output),
            Err(EncodeError::LengthOverflow)
        );
        assert_eq!(
            byte_len(&[[1; 20], [1; 20]], &[], &[usize::MAX, 1]),
            Err(MeasureListError::LengthOverflow)
        );
        assert_eq!(
            byte_len(&[[1; 20]], &[], &[usize::MAX / ENCODED_STORAGE_KEY_BYTES]),
            Err(MeasureListError::LengthOverflow)
        );
    }
}
