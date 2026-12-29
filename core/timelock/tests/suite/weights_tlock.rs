//! The weights payload against `vectors::foreign::WEIGHTS_TLOCK_PAYLOAD` and
//! `WEIGHTS_TLOCK_DECODE`, legacy and mismatched payload conformance cases, and
//! payloads drawn from `SplitMix64`.

use core::iter;

use bittensor_scale::sequence;
use bittensor_timelock::weights_tlock::{self, DecodeError, EncodeError, LengthError, Payload};
use bittensor_weights::{Uid, Weight};
use testing::SplitMix64;
use vectors::foreign;
use vectors::table::{Row, Table};

/// The legacy form of the `current` row of `WEIGHTS_TLOCK_PAYLOAD`: its uids, weights and version
/// key without the hotkey.
const LEGACY_CURRENT: [u8; 22] = [
    0x0C, 0x01, 0x00, 0x01, 0x01, 0xFF, 0xFF, 0x0C, 0x00, 0x00, 0x00, 0x80, 0xFF, 0xFF, 0x08, 0x07,
    0x06, 0x05, 0x04, 0x03, 0x02, 0x01,
];

/// The `current` row of `WEIGHTS_TLOCK_PAYLOAD`.
struct Vector {
    /// The hotkey.
    hotkey: [u8; 32],
    /// The uids.
    uids: Vec<Uid>,
    /// The weights.
    values: Vec<Weight>,
    /// The version key.
    version_key: u64,
    /// The encoding.
    scale: Vec<u8>,
}

/// What [`draw_input`] does to a drawn payload.
#[derive(Debug, Clone, Copy)]
enum Mutation {
    /// Cuts it at a drawn position.
    Cut,
    /// Appends a drawn byte.
    Extend,
    /// Changes the byte at a drawn position.
    Flip,
    /// Leaves it whole.
    Keep,
}

/// The row of `table` whose id is `id`.
fn row(table: Table, id: &str) -> Row {
    table
        .rows()
        .find(|row| row.get("id").expect("the table has ids").as_str() == id)
        .expect("the row exists")
}

/// The bytes of the hex cell `field` of `row`.
fn bytes(row: &Row, field: &str) -> Vec<u8> {
    let cell = row.get(field).expect("the table has the field");
    let mut output = vec![0; cell.byte_len()];
    cell.parse_bytes_into(&mut output).expect("the cell holds hex bytes");
    output
}

/// The `u16` values of the list cell `field` of `row`.
fn list(row: &Row, field: &str) -> Vec<u16> {
    row.get(field)
        .expect("the table has the field")
        .items()
        .map(|item| u16::try_from(item.parse_unsigned().expect("an integer")).expect("a u16"))
        .collect()
}

/// The `current` row of `WEIGHTS_TLOCK_PAYLOAD`.
fn current() -> Vector {
    let current = row(foreign::WEIGHTS_TLOCK_PAYLOAD, "current");
    let version_key = current.get("version_key").expect("a version key").parse_unsigned();
    Vector {
        hotkey: current.get("hotkey").expect("a hotkey").parse_bytes().expect("32 bytes"),
        uids: list(&current, "uids").into_iter().map(|value| Uid { value }).collect(),
        values: list(&current, "values").into_iter().map(|value| Weight { value }).collect(),
        version_key: u64::try_from(version_key.expect("an integer")).expect("a u64"),
        scale: bytes(&current, "scale"),
    }
}

#[test]
fn the_current_vector_encodes_to_its_bytes() {
    let Vector { hotkey, uids, values, version_key, scale } = current();
    assert_eq!(weights_tlock::byte_len(uids.len(), values.len()), Ok(scale.len()));
    let mut encoded = [0_u8; 64];
    let written = weights_tlock::encode_into(&hotkey, &uids, &values, version_key, &mut encoded);
    assert_eq!(written, Ok(scale.len()));
    assert_eq!(encoded[..scale.len()], scale[..]);
}

#[test]
fn the_current_vector_decodes_to_its_fields() {
    let Vector { hotkey, uids, values, version_key, scale } = current();
    let mut decoded_uids = [Uid { value: 0 }; 3];
    let mut decoded_values = [Weight { value: 0 }; 3];
    let decoded = weights_tlock::decode(&scale, &mut decoded_uids, &mut decoded_values);
    let expected = Payload { hotkey: Some(&hotkey), uids: &uids, values: &values, version_key };
    assert_eq!(decoded, Ok(expected));
}

#[test]
fn the_legacy_form_of_the_current_vector_decodes_without_a_hotkey() {
    let Vector { hotkey: _, uids, values, version_key, scale: _ } = current();
    let mut decoded_uids = [Uid { value: 0 }; 3];
    let mut decoded_values = [Weight { value: 0 }; 3];
    let decoded = weights_tlock::decode(&LEGACY_CURRENT, &mut decoded_uids, &mut decoded_values);
    let expected = Payload { hotkey: None, uids: &uids, values: &values, version_key };
    assert_eq!(decoded, Ok(expected));
}

#[test]
fn mismatched_vectors_encode_nothing() {
    let uids = [Uid { value: 1 }, Uid { value: 257 }];
    let values = [Weight { value: 3 }];
    let mut encoded = [0xA5_u8; 64];
    assert_eq!(
        weights_tlock::encode_into(
            &[0xAA; 32],
            &uids,
            &values,
            0x0102_0304_0506_0708,
            &mut encoded
        ),
        Err(EncodeError::InvalidLength(LengthError::CountMismatch { uids: 2, values: 1 }))
    );
    assert_eq!(encoded, [0xA5; 64]);
}

#[test]
fn the_current_vector_with_a_trailing_byte_is_rejected() {
    let trailing = bytes(&row(foreign::WEIGHTS_TLOCK_DECODE, "current_trailing_byte"), "scale");
    let mut uids = [Uid { value: 0xA5A5 }; 3];
    let mut values = [Weight { value: 0xB6B6 }; 3];
    assert_eq!(
        weights_tlock::decode(&trailing, &mut uids, &mut values),
        Err(DecodeError::UnexpectedTrailingBytes)
    );
    assert_eq!(uids, [Uid { value: 0xA5A5 }; 3]);
    assert_eq!(values, [Weight { value: 0xB6B6 }; 3]);
}

#[test]
fn a_32_uid_legacy_payload_decodes_as_legacy_while_current_trailing_bytes_still_fail() {
    let expected_uids: [Uid; 32] =
        core::array::from_fn(|index| Uid { value: u16::try_from(index).expect("32 fits u16") });
    let expected_values = [Weight { value: 1 }; 32];
    let mut legacy = Vec::new();
    let mut scratch = [0_u8; 72];
    let uids_len = sequence::encode_into(expected_uids.iter().map(|uid| uid.value), &mut scratch)
        .expect("fits");
    legacy.extend_from_slice(&scratch[..uids_len]);
    let values_len =
        sequence::encode_into(expected_values.iter().map(|weight| weight.value), &mut scratch)
            .expect("fits");
    legacy.extend_from_slice(&scratch[..values_len]);
    legacy.extend_from_slice(&0_u64.to_le_bytes());

    let mut decoded_uids = [Uid { value: 0xA5A5 }; 32];
    let mut decoded_values = [Weight { value: 0xB6B6 }; 32];
    let decoded = weights_tlock::decode(&legacy, &mut decoded_uids, &mut decoded_values)
        .expect("the 32-uid legacy payload reads");
    assert_eq!(
        decoded,
        Payload { hotkey: None, uids: &expected_uids, values: &expected_values, version_key: 0 }
    );

    let Vector { hotkey: _, uids: _, values: _, version_key: _, scale } = current();
    let mut with_trailing = scale;
    with_trailing.push(0x00);
    let mut out_uids = [Uid { value: 0xA5A5 }; 3];
    let mut out_values = [Weight { value: 0xB6B6 }; 3];
    assert_eq!(
        weights_tlock::decode(&with_trailing, &mut out_uids, &mut out_values),
        Err(DecodeError::UnexpectedTrailingBytes)
    );
    assert_eq!(out_uids, [Uid { value: 0xA5A5 }; 3]);
    assert_eq!(out_values, [Weight { value: 0xB6B6 }; 3]);
}

/// Appends a SCALE sequence of `count` drawn `u16` values to `input`.
fn push_sequence(random: &mut SplitMix64, count: usize, input: &mut Vec<u8>) {
    let values: Vec<u16> =
        iter::repeat_with(|| *random.choose(&[0, 1, 0x00FF, 0xFFFF]).expect("a value"))
            .take(count)
            .collect();
    let mut encoded = [0_u8; 16];
    let written = sequence::encode_into(values.into_iter(), &mut encoded).expect("fits");
    input.extend_from_slice(&encoded[..written]);
}

/// The low byte of the next drawn number.
fn draw_byte(random: &mut SplitMix64) -> u8 {
    let [byte, ..] = random.draw().to_le_bytes();
    byte
}

/// A payload drawn in the current or the legacy form, with a hotkey of 0, 1, 31, 32 or 33 bytes
/// and up to 3 uids and weights in either number, then cut, extended or changed in one byte.
fn draw_input(random: &mut SplitMix64) -> Vec<u8> {
    let mut input = Vec::new();
    if *random.choose(&[false, true]).expect("a form") {
        let hotkey_len = *random.choose(&[0_usize, 1, 31, 32, 33]).expect("a length");
        let hotkey: Vec<u8> = iter::repeat_with(|| draw_byte(random)).take(hotkey_len).collect();
        let mut encoded = [0_u8; 34];
        let written = sequence::encode_bytes_into(&hotkey, &mut encoded).expect("fits");
        input.extend_from_slice(&encoded[..written]);
    }
    let uid_count = *random.choose(&[0_usize, 1, 2, 3]).expect("a count");
    push_sequence(random, uid_count, &mut input);
    let value_count = *random.choose(&[0_usize, 1, 2, 3]).expect("a count");
    push_sequence(random, value_count, &mut input);
    input.extend_from_slice(&random.draw().to_le_bytes());
    let positions: Vec<usize> = (0..input.len()).collect();
    let position = *random.choose(&positions).expect("a position");
    match *random
        .choose(&[Mutation::Cut, Mutation::Extend, Mutation::Flip, Mutation::Keep])
        .expect("a mutation")
    {
        Mutation::Cut => input.truncate(position),
        Mutation::Extend => input.push(draw_byte(random)),
        Mutation::Flip => input[position] ^= draw_byte(random) | 1,
        Mutation::Keep => {}
    }
    input
}

/// The encoding of `payload` with `hotkey` as its whole hotkey bytes, or with none for the legacy
/// form.
fn reencode(hotkey: Option<&[u8]>, payload: &Payload<'_, '_>) -> Vec<u8> {
    let mut output = Vec::new();
    let mut scratch = [0_u8; 40];
    if let Some(hotkey) = hotkey {
        let hotkey_len = sequence::encode_bytes_into(hotkey, &mut scratch).expect("fits");
        output.extend_from_slice(&scratch[..hotkey_len]);
    }
    let uids = payload.uids.iter().map(|uid| uid.value);
    let uids_len = sequence::encode_into(uids, &mut scratch).expect("fits");
    output.extend_from_slice(&scratch[..uids_len]);
    let values = payload.values.iter().map(|weight| weight.value);
    let values_len = sequence::encode_into(values, &mut scratch).expect("fits");
    output.extend_from_slice(&scratch[..values_len]);
    output.extend_from_slice(&payload.version_key.to_le_bytes());
    output
}

#[test]
fn drawn_payloads_decode_to_their_encoding_or_fail_unwritten() {
    let mut random = SplitMix64::new(0x7E16_4775_0000_0001);
    let mut current_reads = 0_u32;
    let mut legacy_reads = 0_u32;
    for _ in 0..20_000_u32 {
        let input = draw_input(&mut random);
        let uid_capacity = *random.choose(&[0_usize, 1, 2, 3]).expect("a capacity");
        let value_capacity = *random.choose(&[0_usize, 1, 2, 3]).expect("a capacity");
        let mut uids = vec![Uid { value: 0xA5A5 }; uid_capacity];
        let mut values = vec![Weight { value: 0xB6B6 }; value_capacity];
        let result = weights_tlock::decode(&input, &mut uids, &mut values);
        match result {
            Ok(payload) => {
                let full_hotkey = match payload.hotkey {
                    Some(hotkey) => {
                        let (full, _) = sequence::decode_bytes(&input).expect("a current payload");
                        assert_eq!(full.first_chunk(), Some(hotkey), "input {input:02x?}");
                        current_reads += 1;
                        Some(full)
                    }
                    None => {
                        legacy_reads += 1;
                        None
                    }
                };
                assert_eq!(reencode(full_hotkey, &payload), input, "input {input:02x?}");
                let (uid_count, value_count) = (payload.uids.len(), payload.values.len());
                assert!(
                    uids[uid_count..].iter().all(|uid| uid.value == 0xA5A5),
                    "input {input:02x?}"
                );
                assert!(
                    values[value_count..].iter().all(|weight| weight.value == 0xB6B6),
                    "input {input:02x?}"
                );
            }
            Err(failure) => {
                if let DecodeError::OutputTooSmall { uid_count, value_count } = failure {
                    assert!(
                        uid_count > uid_capacity || value_count > value_capacity,
                        "input {input:02x?}"
                    );
                }
                assert!(uids.iter().all(|uid| uid.value == 0xA5A5), "input {input:02x?}");
                assert!(values.iter().all(|weight| weight.value == 0xB6B6), "input {input:02x?}");
            }
        }
    }
    assert!(current_reads > 500 && legacy_reads > 500, "{current_reads} {legacy_reads}");
}

#[test]
fn drawn_current_payloads_round_trip() {
    let mut random = SplitMix64::new(0x7E16_4775_0000_0002);
    for _ in 0..2_000_u32 {
        let mut hotkey = [0_u8; 32];
        for chunk in hotkey.as_chunks_mut::<8>().0 {
            *chunk = random.draw().to_le_bytes();
        }
        let count = *random.choose(&[0_usize, 1, 2, 3]).expect("a count");
        let uids: Vec<Uid> = iter::repeat_with(|| Uid { value: u16::from(draw_byte(&mut random)) })
            .take(count)
            .collect();
        let values: Vec<Weight> = iter::repeat_with(|| Weight {
            value: u16::from_le_bytes([draw_byte(&mut random), draw_byte(&mut random)]),
        })
        .take(count)
        .collect();
        let version_key = random.draw();
        let mut encoded = [0_u8; 64];
        let written =
            weights_tlock::encode_into(&hotkey, &uids, &values, version_key, &mut encoded);
        let written = written.expect("the payload fits");
        assert_eq!(weights_tlock::byte_len(count, count), Ok(written));
        let mut decoded_uids = [Uid { value: 0 }; 3];
        let mut decoded_values = [Weight { value: 0 }; 3];
        let decoded =
            weights_tlock::decode(&encoded[..written], &mut decoded_uids, &mut decoded_values);
        let expected = Payload { hotkey: Some(&hotkey), uids: &uids, values: &values, version_key };
        assert_eq!(decoded, Ok(expected), "hotkey {hotkey:02x?}");
    }
}
