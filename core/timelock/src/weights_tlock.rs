//! The weights payload that a commit-reveal commit timelocks: Subtensor's `WeightsTlockPayload`,
//! the SCALE encoding of the hotkey bytes, the uids, the weights and the version key.
//!
//! Decoding also reads `LegacyWeightsTlockPayload`, the same payload without the hotkey. A payload
//! is read in the current form when it reads whole in that form with at least
//! [`ss58::ACCOUNT_ID_BYTES`] hotkey bytes, and in the legacy form otherwise.

use core::error::Error;
use core::fmt;

use bittensor_crypto::ss58;
use bittensor_scale::primitive;
use bittensor_scale::sequence::{self, Elements, SequenceError};
use bittensor_weights::{Uid, Weight};

/// Reasons a weights payload of the given counts has no encoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LengthError {
    /// There are not as many weights as uids (Subtensor's `WeightVecNotEqualSize`).
    CountMismatch {
        /// Number of uids.
        uids: usize,
        /// Number of weights.
        values: usize,
    },
    /// A count exceeds `u32::MAX`, or the encoding exceeds the address space.
    TooLong,
}

impl fmt::Display for LengthError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::CountMismatch { uids, values } => {
                write!(f, "weights payload uid count {uids} does not match weight count {values}")
            }
            Self::TooLong => f.write_str("weights payload length exceeds the encodable bound"),
        }
    }
}

impl Error for LengthError {}

/// Reasons [`encode_into`] writes nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// The counts have no encoding; the inner error says why.
    InvalidLength(LengthError),
    /// The output holds fewer bytes than the encoding.
    OutputTooSmall {
        /// Bytes in the encoding.
        required: usize,
    },
}

impl From<LengthError> for EncodeError {
    fn from(source: LengthError) -> Self {
        Self::InvalidLength(source)
    }
}

impl fmt::Display for EncodeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InvalidLength(_) => f.write_str("weights payload length is invalid"),
            Self::OutputTooSmall { required } => {
                write!(f, "weights payload output buffer requires {required} bytes")
            }
        }
    }
}

impl Error for EncodeError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidLength(source) => Some(source),
            Self::OutputTooSmall { required: _ } => None,
        }
    }
}

/// Reasons [`decode`] rejects its input. Every variant but `OutputTooSmall` and a current payload's
/// `UnexpectedTrailingBytes` describes the input read in the legacy form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// The uids are not a SCALE sequence of `u16`; the inner error says why.
    MalformedUids(SequenceError),
    /// The weights are not a SCALE sequence of `u16`; the inner error says why.
    MalformedValues(SequenceError),
    /// An output holds fewer elements than the payload; nothing is written.
    OutputTooSmall {
        /// Number of uids in the payload.
        uid_count: usize,
        /// Number of weights in the payload.
        value_count: usize,
    },
    /// The input ends inside the version key.
    UnexpectedEnd,
    /// Bytes follow the version key.
    UnexpectedTrailingBytes,
}

impl fmt::Display for DecodeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::MalformedUids(_) => f.write_str("weights payload uid sequence is invalid"),
            Self::MalformedValues(_) => f.write_str("weights payload weight sequence is invalid"),
            Self::OutputTooSmall { uid_count, value_count } => write!(
                f,
                "weights payload output buffers require {uid_count} uids and {value_count} weights"
            ),
            Self::UnexpectedEnd => f.write_str("weights payload ended inside version key"),
            Self::UnexpectedTrailingBytes => {
                f.write_str("weights payload has trailing bytes after version key")
            }
        }
    }
}

impl Error for DecodeError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::MalformedUids(source) | Self::MalformedValues(source) => Some(source),
            Self::OutputTooSmall { uid_count: _, value_count: _ }
            | Self::UnexpectedEnd
            | Self::UnexpectedTrailingBytes => None,
        }
    }
}

/// A decoded weights payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Payload<'input, 'output> {
    /// The first [`ss58::ACCOUNT_ID_BYTES`] hotkey bytes of a current payload, borrowed from the
    /// input; `None` for a legacy payload.
    pub hotkey: Option<&'input [u8; ss58::ACCOUNT_ID_BYTES]>,
    /// The uids, the written front of the uid output.
    pub uids: &'output [Uid],
    /// The weights, the written front of the weight output.
    pub values: &'output [Weight],
    /// The version key.
    pub version_key: u64,
}

// laws: unverified -- derives Debug and Clone over foreign SCALE sequence iterators
/// A payload read from its input, before its elements are written anywhere.
#[derive(Debug, Clone)]
struct PayloadView<'input> {
    /// The first [`ss58::ACCOUNT_ID_BYTES`] hotkey bytes; `None` in the legacy form, and in the
    /// current form when there are fewer hotkey bytes.
    hotkey: Option<&'input [u8; ss58::ACCOUNT_ID_BYTES]>,
    /// The uids.
    uids: Elements<'input, u16>,
    /// The weights.
    values: Elements<'input, u16>,
    /// The version key.
    version_key: u64,
}

// laws: unverified -- delegates sequence byte length calculation to foreign bittensor_scale crate
/// Number of bytes in the encoding of a payload of `uid_count` uids and `value_count` weights.
pub fn byte_len(uid_count: usize, value_count: usize) -> Result<usize, LengthError> {
    if uid_count != value_count {
        return Err(LengthError::CountMismatch { uids: uid_count, values: value_count });
    }
    let Ok(hotkey) = sequence::byte_len::<u8>(ss58::ACCOUNT_ID_BYTES) else {
        return Err(LengthError::TooLong);
    };
    let Ok(elements) = sequence::byte_len::<u16>(uid_count) else {
        return Err(LengthError::TooLong);
    };
    hotkey
        .checked_add(elements)
        .and_then(|len| len.checked_add(elements))
        .and_then(|len| len.checked_add(size_of::<u64>()))
        .ok_or(LengthError::TooLong)
}

// laws: unverified -- encodes foreign Uid and Weight slices via bittensor_scale
/// Encodes the payload of `hotkey`, `uids`, `values` and `version_key` at the front of `output`,
/// and returns the number of bytes written.
///
/// Every check runs before the first write, so a failure writes nothing.
pub fn encode_into(
    hotkey: &[u8; ss58::ACCOUNT_ID_BYTES],
    uids: &[Uid],
    values: &[Weight],
    version_key: u64,
    output: &mut [u8],
) -> Result<usize, EncodeError> {
    let required = byte_len(uids.len(), values.len())?;
    let Some((target, _)) = output.split_at_mut_checked(required) else {
        return Err(EncodeError::OutputTooSmall { required });
    };
    let Some(written) = write_payload(hotkey, uids, values, version_key, target) else {
        return Err(EncodeError::OutputTooSmall { required });
    };
    Ok(written)
}

/// Writes the payload at the front of `output`, and returns the number of bytes written; `None`
/// when `output` is shorter than the encoding, which [`encode_into`] has excluded.
fn write_payload(
    hotkey: &[u8; ss58::ACCOUNT_ID_BYTES],
    uids: &[Uid],
    values: &[Weight],
    version_key: u64,
    output: &mut [u8],
) -> Option<usize> {
    let hotkey_len = sequence::encode_bytes_into(hotkey, output).ok()?;
    let (_, rest) = output.split_at_mut_checked(hotkey_len)?;
    let uids_len = sequence::encode_into(uids.iter().map(|uid| uid.value), rest).ok()?;
    let (_, rest) = rest.split_at_mut_checked(uids_len)?;
    let values_len = sequence::encode_into(values.iter().map(|weight| weight.value), rest).ok()?;
    let (_, rest) = rest.split_at_mut_checked(values_len)?;
    let version_key_len = primitive::encode_into(version_key, rest).ok()?;
    hotkey_len.checked_add(uids_len)?.checked_add(values_len)?.checked_add(version_key_len)
}

// laws: unverified -- decodes foreign Uid and Weight slices via bittensor_scale
/// Decodes the weights payload that is the whole of `input`, writing its uids to the front of
/// `uids` and its weights to the front of `values`.
///
/// The payload's hotkey borrows from `input`, and its uids and weights from the outputs. A
/// failure writes nothing.
pub fn decode<'input, 'output>(
    input: &'input [u8],
    uids: &'output mut [Uid],
    values: &'output mut [Weight],
) -> Result<Payload<'input, 'output>, DecodeError> {
    let view = decode_view(input)?;
    let uid_count = view.uids.len();
    let value_count = view.values.len();
    let (Some((uids, _)), Some((values, _))) =
        (uids.split_at_mut_checked(uid_count), values.split_at_mut_checked(value_count))
    else {
        return Err(DecodeError::OutputTooSmall { uid_count, value_count });
    };
    // reason: `uids` was cut to the number of decoded uids.
    for (uid, value) in uids.iter_mut().zip(view.uids) {
        *uid = Uid { value };
    }
    // reason: `values` was cut to the number of decoded weights.
    for (weight, value) in values.iter_mut().zip(view.values) {
        *weight = Weight { value };
    }
    Ok(Payload { hotkey: view.hotkey, uids, values, version_key: view.version_key })
}

/// Reads `input` in the current form, and in the legacy form when the current form does not
/// read whole or has too few hotkey bytes.
fn decode_view(input: &[u8]) -> Result<PayloadView<'_>, DecodeError> {
    if let Some((view, rest)) = decode_current(input) {
        if rest.is_empty() {
            return Ok(view);
        }
        if let Ok(legacy) = decode_legacy(input) {
            return Ok(legacy);
        }
        return Err(DecodeError::UnexpectedTrailingBytes);
    }
    decode_legacy(input)
}

/// Reads the current form from the front of `input`, and returns it with the rest; `None` when
/// the input does not begin with a current payload whose hotkey has at least
/// [`ss58::ACCOUNT_ID_BYTES`] bytes. Why it does not is dropped: the legacy form is read next, and
/// its failure is the one reported.
fn decode_current(input: &[u8]) -> Option<(PayloadView<'_>, &[u8])> {
    let (hotkey, rest) = sequence::decode_bytes(input).ok()?;
    let hotkey = hotkey.first_chunk()?;
    let (uids, rest) = sequence::decode::<u16>(rest).ok()?;
    let (values, rest) = sequence::decode::<u16>(rest).ok()?;
    let (version_key, rest) = primitive::decode::<u64>(rest).ok()?;
    Some((PayloadView { hotkey: Some(hotkey), uids, values, version_key }, rest))
}

/// Reads the legacy form, without a hotkey, as the whole of `input`.
fn decode_legacy(input: &[u8]) -> Result<PayloadView<'_>, DecodeError> {
    let (uids, rest) = sequence::decode::<u16>(input).map_err(DecodeError::MalformedUids)?;
    let (values, rest) = sequence::decode::<u16>(rest).map_err(DecodeError::MalformedValues)?;
    let Ok((version_key, rest)) = primitive::decode::<u64>(rest) else {
        return Err(DecodeError::UnexpectedEnd);
    };
    if !rest.is_empty() {
        return Err(DecodeError::UnexpectedTrailingBytes);
    }
    Ok(PayloadView { hotkey: None, uids, values, version_key })
}

#[cfg(test)]
mod tests {
    use bittensor_scale::compact::CompactError;

    use super::*;

    /// A current payload of 2 uids and 2 weights under the hotkey of 32 bytes of 1, and its
    /// length.
    fn encoded_pair() -> ([u8; 64], usize) {
        let mut encoded = [0_u8; 64];
        let uids = [Uid { value: 4 }, Uid { value: 5 }];
        let values = [Weight { value: 6 }, Weight { value: 7 }];
        let written = encode_into(&[1; ss58::ACCOUNT_ID_BYTES], &uids, &values, 7, &mut encoded);
        (encoded, written.expect("the payload fits"))
    }

    #[test]
    fn a_legacy_sequence_longer_than_its_bytes_is_an_unexpected_end() {
        for encoded in [&[0x04][..], &[0x04, 0xAA], &[0x08, 0xAA, 0xBB, 0xCC]] {
            let mut uids = [Uid { value: 0xA5A5 }; 2];
            let mut values = [Weight { value: 0xB6B6 }; 2];
            assert_eq!(
                decode(encoded, &mut uids, &mut values),
                Err(DecodeError::MalformedUids(SequenceError::UnexpectedEnd)),
                "encoded {encoded:02x?}"
            );
        }
    }

    #[test]
    fn mismatched_vectors_write_nothing() {
        let uids = [Uid { value: 4 }, Uid { value: 5 }];
        let values = [Weight { value: 6 }];
        let mut encoded = [0xAA_u8; 32];
        assert_eq!(
            encode_into(&[1; ss58::ACCOUNT_ID_BYTES], &uids, &values, 7, &mut encoded),
            Err(EncodeError::InvalidLength(LengthError::CountMismatch { uids: 2, values: 1 }))
        );
        assert_eq!(encoded, [0xAA; 32]);
    }

    #[test]
    fn an_ambiguous_legacy_payload_is_told_by_its_hotkey_length() {
        let legacy = [0x04, 0x00, 0x00, 0x00, 0x08, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01];
        let mut uids = [Uid { value: 0xA5A5 }];
        let mut values = [Weight { value: 0xB6B6 }];
        let decoded = decode(&legacy, &mut uids, &mut values).expect("the legacy payload reads");
        assert_eq!(decoded.hotkey, None);
        assert_eq!(decoded.uids, [Uid { value: 0 }]);
        assert_eq!(decoded.values, []);
        assert_eq!(decoded.version_key, 0x0102_0304_0506_0708);
    }

    #[test]
    fn a_short_legacy_payload_that_leaves_trailing_bytes_as_current_decodes_as_legacy() {
        // Current-form parsing would read 0x08 as a 2-byte (<32B) hotkey, 0x00 as 0 uids,
        // 0x00 as 0 weights, and 8 bytes as version_key, leaving 5 trailing bytes.
        let legacy =
            [0x08, 0x00, 0x00, 0x00, 0x00, 0x08, 0x01, 0x00, 0x02, 0x00, 7, 0, 0, 0, 0, 0, 0, 0];
        let mut uids = [Uid { value: 0xA5A5 }; 2];
        let mut values = [Weight { value: 0xB6B6 }; 2];
        let decoded = decode(&legacy, &mut uids, &mut values).expect("the legacy payload reads");
        assert_eq!(decoded.hotkey, None);
        assert_eq!(decoded.uids, [Uid { value: 0 }, Uid { value: 0 }]);
        assert_eq!(decoded.values, [Weight { value: 1 }, Weight { value: 2 }]);
        assert_eq!(decoded.version_key, 7);

        // Also cover a 1-uid legacy payload whose uid bytes parse as a 1-byte hotkey + 0 uids.
        let one_uid =
            [0x04, 0x00, 0x00, 0x0C, 0x01, 0x00, 0x02, 0x00, 0x03, 0x00, 9, 0, 0, 0, 0, 0, 0, 0];
        let mut single_uid = [Uid { value: 0xA5A5 }];
        let mut three_values = [Weight { value: 0xB6B6 }; 3];
        let one_uid_decoded = decode(&one_uid, &mut single_uid, &mut three_values)
            .expect("the single-uid legacy payload reads");
        assert_eq!(one_uid_decoded.hotkey, None);
        assert_eq!(one_uid_decoded.uids, [Uid { value: 0 }]);
        assert_eq!(
            one_uid_decoded.values,
            [Weight { value: 1 }, Weight { value: 2 }, Weight { value: 3 }]
        );
        assert_eq!(one_uid_decoded.version_key, 9);
    }

    #[test]
    fn a_hotkey_needs_the_bytes_of_an_account_id_and_keeps_the_first_of_more() {
        let hotkey = [0x5A_u8; 33];
        for hotkey_len in [31, 32, 33] {
            let mut encoded = [0_u8; 64];
            let prefix = sequence::encode_bytes_into(&hotkey[..hotkey_len], &mut encoded).unwrap();
            let tail = encoded[prefix..].first_chunk_mut().unwrap();
            *tail = [0x00, 0x00, 7, 0, 0, 0, 0, 0, 0, 0];
            let input = &encoded[..prefix + 10];
            let result = decode_view(input).map(|view| view.hotkey);
            if hotkey_len < ss58::ACCOUNT_ID_BYTES {
                assert_eq!(
                    result,
                    Err(DecodeError::MalformedUids(SequenceError::UnexpectedEnd)),
                    "hotkey_len {hotkey_len}"
                );
            } else {
                assert_eq!(result, Ok(hotkey.first_chunk()), "hotkey_len {hotkey_len}");
            }
        }
    }

    #[test]
    fn too_small_outputs_report_both_counts_and_stay_unwritten() {
        let (encoded, written) = encoded_pair();
        let mut uids = [Uid { value: 0xA5A5 }];
        let mut values = [Weight { value: 0xB6B6 }];
        assert_eq!(
            decode(&encoded[..written], &mut uids, &mut values),
            Err(DecodeError::OutputTooSmall { uid_count: 2, value_count: 2 })
        );
        assert_eq!(uids, [Uid { value: 0xA5A5 }]);
        assert_eq!(values, [Weight { value: 0xB6B6 }]);
    }

    #[test]
    fn a_current_payload_with_a_trailing_byte_is_rejected_unwritten() {
        let (encoded, written) = encoded_pair();
        let mut uids = [Uid { value: 0xA5A5 }; 2];
        let mut values = [Weight { value: 0xB6B6 }; 2];
        assert_eq!(
            decode(&encoded[..=written], &mut uids, &mut values),
            Err(DecodeError::UnexpectedTrailingBytes)
        );
        assert_eq!(uids, [Uid { value: 0xA5A5 }; 2]);
        assert_eq!(values, [Weight { value: 0xB6B6 }; 2]);
    }

    #[test]
    fn a_legacy_payload_writes_only_the_front_of_the_outputs() {
        let legacy = [4, 4, 0, 4, 6, 0, 7, 0, 0, 0, 0, 0, 0, 0];
        let mut uids = [Uid { value: 0xA5A5 }; 8];
        let mut values = [Weight { value: 0xB6B6 }];
        let decoded = decode(&legacy, &mut uids, &mut values).expect("the legacy payload reads");
        assert_eq!(decoded.hotkey, None);
        assert_eq!(decoded.uids, [Uid { value: 4 }]);
        assert_eq!(decoded.values, [Weight { value: 6 }]);
        assert_eq!(decoded.version_key, 7);
        assert_eq!(uids[1..], [Uid { value: 0xA5A5 }; 7]);
    }

    #[test]
    fn a_short_output_is_rejected_unwritten_with_the_required_length() {
        let uids = [Uid { value: 4 }, Uid { value: 5 }];
        let values = [Weight { value: 6 }, Weight { value: 7 }];
        let required = byte_len(2, 2).unwrap();
        assert_eq!(required, 33 + 5 + 5 + 8);
        let mut short = [0xA5_u8; 64];
        assert_eq!(
            encode_into(
                &[1; ss58::ACCOUNT_ID_BYTES],
                &uids,
                &values,
                7,
                &mut short[..required - 1]
            ),
            Err(EncodeError::OutputTooSmall { required })
        );
        assert_eq!(short, [0xA5; 64]);
        assert_eq!(
            encode_into(&[1; ss58::ACCOUNT_ID_BYTES], &uids, &values, 7, &mut short[..required]),
            Ok(required)
        );
    }

    #[test]
    fn counts_outside_the_scale_collection_width_are_too_long() {
        assert_eq!(byte_len(usize::MAX, usize::MAX), Err(LengthError::TooLong));
        assert_eq!(
            byte_len(0, usize::MAX),
            Err(LengthError::CountMismatch { uids: 0, values: usize::MAX })
        );
        let Ok(too_many) = usize::try_from(u64::from(u32::MAX) + 1) else { return };
        assert_eq!(byte_len(too_many, too_many), Err(LengthError::TooLong));
        assert_eq!(
            byte_len(0, too_many),
            Err(LengthError::CountMismatch { uids: 0, values: too_many })
        );
        assert_eq!(byte_len(too_many - 1, too_many - 1), Ok(33 + 2 * (5 + 2 * (too_many - 1)) + 8));
    }

    #[test]
    fn large_missing_vectors_are_rejected_without_writing() {
        for count in [0x7FFF_FFED_u32, 0x7FFF_FFF0, 0x7FFF_FFFF, 0x8000_0000, u32::MAX] {
            let mut encoded = [0xA5_u8; 38];
            encoded[0] = 0x80;
            encoded[33] = 3;
            *encoded[34..].first_chunk_mut().unwrap() = count.to_le_bytes();
            let mut uids = [Uid { value: 0xA5A5 }];
            let mut values = [Weight { value: 0xB6B6 }];
            assert_eq!(
                decode(&encoded, &mut uids, &mut values),
                Err(DecodeError::MalformedUids(SequenceError::UnexpectedEnd)),
                "count {count:#x}"
            );
            assert_eq!(uids, [Uid { value: 0xA5A5 }], "count {count:#x}");
            assert_eq!(values, [Weight { value: 0xB6B6 }], "count {count:#x}");
        }
    }

    #[test]
    fn an_empty_input_has_no_uid_length() {
        assert_eq!(
            decode(&[], &mut [], &mut []),
            Err(DecodeError::MalformedUids(SequenceError::MalformedLength(
                CompactError::UnexpectedEnd
            )))
        );
    }

    #[test]
    fn a_legacy_payload_without_a_weight_length_is_malformed_values() {
        assert_eq!(
            decode(&[0x00], &mut [], &mut []),
            Err(DecodeError::MalformedValues(SequenceError::MalformedLength(
                CompactError::UnexpectedEnd
            )))
        );
    }

    #[test]
    fn a_legacy_payload_cut_inside_the_version_key_is_an_unexpected_end() {
        assert_eq!(
            decode(&[0x00, 0x00, 1, 2, 3], &mut [], &mut []),
            Err(DecodeError::UnexpectedEnd)
        );
    }

    #[test]
    fn a_legacy_payload_with_a_trailing_byte_is_rejected() {
        let legacy = [0x00, 0x00, 1, 2, 3, 4, 5, 6, 7, 8, 9];
        assert_eq!(decode(&legacy, &mut [], &mut []), Err(DecodeError::UnexpectedTrailingBytes));
    }
}
