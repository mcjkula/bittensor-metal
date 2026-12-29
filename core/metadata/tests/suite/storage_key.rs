//! Storage keys over the pinned metadata with entries added: truncations, short output and
//! zero-sized parts.

use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::decode::pallet::StorageHasher;
use bittensor_metadata::encoder::EncodeError;
use bittensor_metadata::encoder::cursor::EncoderCursor;
use bittensor_metadata::registry::{Primitive, TypeDef};
use bittensor_metadata::storage::{self, Extent, KeyDecodeError, KeyParts};
use bittensor_metadata::value::Scalar;
use bittensor_scale::compact;

use crate::builder::{self, WireField};

/// Wire index of `Identity`.
const IDENTITY: u8 = 6;

/// Wire index of `Blake2_128Concat`.
const CONCAT: u8 = 2;

/// Wire index of `Twox64Concat`.
const TWOX_CONCAT: u8 = 5;

/// A part that encodes to nothing.
const NONE: &[u8] = &[];

/// A part that is the byte 7.
const SEVEN: &[u8] = &[7];

/// The entries the zero-sized-part test adds.
const ROWS: [KeyRow<'static>; 18] = [
    row(b"ZzUnitIdentity", &[IDENTITY], KeyType::Added(0), &[NONE], Outcome::Decodes),
    row(b"ZzUnitBlake", &[CONCAT], KeyType::Added(0), &[NONE], Outcome::Decodes),
    row(b"ZzUnitTwox", &[TWOX_CONCAT], KeyType::Added(0), &[NONE], Outcome::Decodes),
    row(b"ZzUnitByte", &[CONCAT, IDENTITY], KeyType::Added(1), &[NONE, SEVEN], Outcome::Decodes),
    row(
        b"ZzUnitByteTwox",
        &[TWOX_CONCAT, IDENTITY],
        KeyType::Added(1),
        &[NONE, SEVEN],
        Outcome::Decodes,
    ),
    row(
        b"ZzUnitThenBlake",
        &[IDENTITY, CONCAT],
        KeyType::Added(1),
        &[NONE, SEVEN],
        Outcome::Decodes,
    ),
    row(b"ZzUnitPair", &[IDENTITY, IDENTITY], KeyType::Added(2), &[NONE, NONE], Outcome::Decodes),
    row(b"ZzComposite", &[CONCAT, IDENTITY], KeyType::Added(3), &[NONE, SEVEN], Outcome::Decodes),
    row(
        b"ZzMismatch",
        &[IDENTITY, IDENTITY],
        KeyType::Added(4),
        &[NONE, SEVEN],
        Outcome::Malformed,
    ),
    row(
        b"ZzMismatchComposite",
        &[IDENTITY, IDENTITY],
        KeyType::Added(5),
        &[NONE, SEVEN],
        Outcome::Malformed,
    ),
    row(b"ZzOpaqueUnit", &[0], KeyType::Added(0), &[NONE], Outcome::Opaque),
    row(b"ZzByteBlake128", &[0], KeyType::Byte, &[SEVEN], Outcome::Opaque),
    row(b"ZzByteBlake256", &[1], KeyType::Byte, &[SEVEN], Outcome::Opaque),
    row(b"ZzByteBlakeConcat", &[CONCAT], KeyType::Byte, &[SEVEN], Outcome::Decodes),
    row(b"ZzByteTwox128", &[3], KeyType::Byte, &[SEVEN], Outcome::Opaque),
    row(b"ZzByteTwox256", &[4], KeyType::Byte, &[SEVEN], Outcome::Opaque),
    row(b"ZzByteTwoxConcat", &[TWOX_CONCAT], KeyType::Byte, &[SEVEN], Outcome::Decodes),
    row(b"ZzByteIdentity", &[IDENTITY], KeyType::Byte, &[SEVEN], Outcome::Decodes),
];

/// The key type of an added entry.
#[derive(Debug, Clone, Copy)]
enum KeyType {
    /// The added type at this offset from the first.
    Added(u32),
    /// The registry's `u8`.
    Byte,
}

/// What a key of an added entry does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
    /// It encodes and decodes back to its parts.
    Decodes,
    /// It encodes, but a hasher keeps no part, so it does not decode.
    Opaque,
    /// The entry's key type disagrees with its hashers, so neither works.
    Malformed,
}

/// One added `System` map.
#[derive(Debug, Clone, Copy)]
struct KeyRow<'row> {
    /// The entry's name.
    name: &'row [u8],
    /// Its hashers, by wire index.
    hashers: &'row [u8],
    /// Its key type.
    key_ty: KeyType,
    /// The encoded parts of the key under test.
    parts: &'row [&'row [u8]],
    /// What its key does.
    outcome: Outcome,
}

/// One added entry.
const fn row<'row>(
    name: &'row [u8],
    hashers: &'row [u8],
    key_ty: KeyType,
    parts: &'row [&'row [u8]],
    outcome: Outcome,
) -> KeyRow<'row> {
    KeyRow { name, hashers, key_ty, parts, outcome }
}

/// Returns the key of `System::Account` for the account of 32 bytes 7 and its length.
fn account_key(metadata: &Metadata<'_>) -> ([u8; 128], usize) {
    let mut key = [0xA5_u8; 128];
    let mut encoder =
        EncoderCursor::init_storage_key(metadata, b"System", b"Account", key.len()).unwrap();
    let _: usize = encoder.push_encoded(&[7; 32], &mut key).unwrap();
    let len = encoder.finalize(&mut key).unwrap();
    (key, len)
}

/// Decodes `key` as a key of `System::Account`.
fn decode_account(
    metadata: &Metadata<'_>,
    key: &[u8],
    decoded: &mut [u8; 32],
    lengths: &mut [usize; 1],
) -> Result<Extent, KeyDecodeError> {
    let mut parts = KeyParts { bytes: decoded, lengths };
    storage::decode_key(metadata, b"System", b"Account", key, &mut parts)
}

/// Decodes `key` as a key of the added entry `name`.
fn decode_row(
    metadata: &Metadata<'_>,
    name: &[u8],
    key: &[u8],
    decoded: &mut [u8; 4],
    lengths: &mut [usize; 2],
) -> Result<Extent, KeyDecodeError> {
    let mut parts = KeyParts { bytes: decoded, lengths };
    storage::decode_key(metadata, b"System", name, key, &mut parts)
}

/// Pushes step `step` of the account of 32 bytes 7: its composite, its array, then each byte.
fn push_account_step(
    encoder: &mut EncoderCursor<'_>,
    step: usize,
    output: &mut [u8],
) -> Result<usize, EncodeError> {
    match step {
        0 => encoder.push_composite(output),
        1 => encoder.push_array(output),
        _ => encoder.push_primitive(&Scalar::U8(7), output),
    }
}

/// Returns the pinned metadata with the six key types and the entries of [`ROWS`] added.
fn with_rows(base: &Metadata<'_>, byte: u32) -> Vec<u8> {
    let unit = base.type_count();
    let added = builder::with_added_types(
        &[
            builder::tuple(&[]),
            builder::tuple(&[unit, byte]),
            builder::tuple(&[unit, unit]),
            builder::composite(&[WireField::unnamed(unit), WireField::unnamed(byte)]),
            builder::tuple(&[unit, byte, unit]),
            builder::composite(&[
                WireField::unnamed(unit),
                WireField::unnamed(byte),
                WireField::unnamed(unit),
            ]),
        ],
        None,
    );
    let account = base.storage_entry_by_name(b"System", b"Account").unwrap().unwrap();
    let grown = added.len().checked_sub(subtensor_metadata::METADATA.len()).unwrap();
    let prefix_end = builder::offset_of(subtensor_metadata::METADATA, account.prefix)
        .checked_add(account.prefix.len());
    let count_at = prefix_end.unwrap().checked_add(grown).unwrap();
    let (original_count, rest) = compact::decode::<u32>(&added[count_at..]).unwrap();
    let entries_at = builder::offset_of(&added, rest);
    let mut bytes = Vec::from(&added[..count_at]);
    let added_count = u32::try_from(ROWS.len()).unwrap();
    builder::push_compact(u128::from(original_count.checked_add(added_count).unwrap()), &mut bytes);
    for entry in ROWS {
        let key_ty = match entry.key_ty {
            KeyType::Added(offset) => unit.checked_add(offset).unwrap(),
            KeyType::Byte => byte,
        };
        builder::push_bytes(entry.name, &mut bytes);
        bytes.extend_from_slice(&[0, 1]);
        builder::push_bytes(entry.hashers, &mut bytes);
        builder::push_compact(u128::from(key_ty), &mut bytes);
        builder::push_compact(u128::from(byte), &mut bytes);
        bytes.extend_from_slice(&[0, 0, 0]);
    }
    bytes.extend_from_slice(&added[entries_at..]);
    bytes
}

/// Returns the key of `entry` for its parts, written by the hashing functions alone.
fn expected_key(entry: &KeyRow<'_>) -> ([u8; 128], usize) {
    let mut expected = [0_u8; 128];
    let mut len = storage::write_hashed_key_prefix(b"System", entry.name, &mut expected).unwrap();
    // reason: every row lists one part per hasher.
    for (&index, part) in entry.hashers.iter().zip(entry.parts) {
        let hasher = StorageHasher::try_from_index(index).unwrap();
        let written = storage::write_hashed_key(part, hasher, &mut expected[len..]).unwrap();
        len = len.checked_add(written).unwrap();
    }
    (expected, len)
}

/// Requires the malformed entry `entry` to refuse both its key and an encoder.
fn check_malformed(metadata: &Metadata<'_>, entry: &KeyRow<'_>, key: &[u8]) {
    let mut decoded = [0xA5_u8; 4];
    let mut lengths = [0xA5_usize; 2];
    let failure = decode_row(metadata, entry.name, key, &mut decoded, &mut lengths);
    assert_eq!(failure, Err(KeyDecodeError::Malformed));
    assert_eq!((decoded, lengths), ([0xA5; 4], [0xA5; 2]));
    let init = EncoderCursor::init_storage_key(metadata, b"System", entry.name, 128);
    assert_eq!(init.err(), Some(EncodeError::Malformed));
}

/// Returns the most output any step of encoding `entry`'s key measures.
fn measured_peak(metadata: &Metadata<'_>, entry: &KeyRow<'_>) -> usize {
    let mut measurement =
        EncoderCursor::init_storage_key(metadata, b"System", entry.name, 0).unwrap();
    let mut peak = 0;
    for part in entry.parts {
        peak = peak.max(measurement.push_encoded(part, &mut []).unwrap());
    }
    peak.max(measurement.finalize(&mut []).unwrap())
}

/// Encodes `entry`'s key into `capacity` bytes and returns whether a push did not fit; such a
/// push leaves the encoder and output unchanged, and a key that fits is `key`.
fn short_at(metadata: &Metadata<'_>, entry: &KeyRow<'_>, capacity: usize, key: &[u8]) -> bool {
    let mut output = [0xA5_u8; 128];
    let mut encoder =
        EncoderCursor::init_storage_key(metadata, b"System", entry.name, capacity).unwrap();
    for part in entry.parts {
        let before = encoder;
        let output_before = output;
        match encoder.push_encoded(part, &mut output[..capacity]) {
            Ok(written) => assert!(written <= capacity),
            Err(EncodeError::OutputTooSmall { required }) => {
                assert!(required > capacity);
                assert_eq!(encoder, before);
                assert_eq!(output, output_before);
                return true;
            }
            Err(unexpected) => panic!("unexpected storage key encode error: {unexpected}"),
        }
    }
    assert_eq!(encoder.finalize(&mut output[..capacity]), Ok(key.len()));
    assert_eq!(&output[..key.len()], key);
    false
}

/// Requires `key`, a key of `entry`, to decode back to its parts, and `trailed`, the key with a
/// byte after it, to be refused.
fn check_decodes(metadata: &Metadata<'_>, entry: &KeyRow<'_>, key: &[u8], trailed: &[u8]) {
    let mut decoded = [0xA5_u8; 4];
    let mut lengths = [0xA5_usize; 2];
    let extent = decode_row(metadata, entry.name, key, &mut decoded, &mut lengths).unwrap();
    assert_eq!(extent.count, entry.parts.len());
    let mut offset = 0_usize;
    // reason: the decoder wrote one length per part, and the rest are unused.
    for (&length, part) in lengths.iter().zip(entry.parts) {
        assert_eq!(length, part.len());
        let end = offset.checked_add(part.len()).unwrap();
        assert_eq!(&decoded[offset..end], *part);
        offset = end;
    }
    assert_eq!(extent.bytes, offset);
    assert!(decoded[offset..].iter().all(|&untouched| untouched == 0xA5));
    let trailing = decode_row(metadata, entry.name, trailed, &mut decoded, &mut lengths);
    assert_eq!(trailing, Err(KeyDecodeError::MalformedStorageKey));
}

#[test]
fn recoverable_storage_key_truncations_retain_typed_bounds_and_atomic_output() {
    let mut work = builder::workspace(subtensor_metadata::METADATA);
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    let selected = metadata.storage_entry_by_name(b"System", b"Account").unwrap().unwrap();
    let (mut key, key_len) = account_key(&metadata);
    assert_eq!(key_len, 80);
    let mut decoded = [0xA5_u8; 32];
    let mut lengths = [0xA5_usize];
    for len in 0..key_len {
        assert_eq!(
            decode_account(&metadata, &key[..len], &mut decoded, &mut lengths),
            Err(KeyDecodeError::MalformedStorageKey)
        );
        assert_eq!((decoded, lengths), ([0xA5; 32], [0xA5]));
    }
    let mut empty_key = [0_u8; 48];
    let prefix_len =
        storage::write_hashed_key_prefix(selected.prefix, selected.entry.name, &mut empty_key)
            .unwrap();
    let hasher = StorageHasher::Blake2_128Concat;
    assert_eq!(storage::write_hashed_key(&[], hasher, &mut empty_key[prefix_len..]), Some(16));
    assert_eq!(
        decode_account(&metadata, &empty_key, &mut decoded, &mut lengths),
        Err(KeyDecodeError::MalformedStorageKey)
    );
    assert_eq!(
        decode_account(&metadata, &key[..=key_len], &mut decoded, &mut lengths),
        Err(KeyDecodeError::MalformedStorageKey)
    );
    key[32] ^= 1;
    assert_eq!(
        decode_account(&metadata, &key[..key_len], &mut decoded, &mut lengths),
        Err(KeyDecodeError::MalformedStorageKey)
    );
    assert_eq!((decoded, lengths), ([0xA5; 32], [0xA5]));
    key[32] ^= 1;
    let measured = storage::measure_key(&metadata, b"System", b"Account", &key[..key_len]);
    assert_eq!(measured, Ok(Extent { count: 1, bytes: 32 }));
    let mut short_bytes = [0xA5_u8; 31];
    let mut short_lengths = [0xA5_usize; 1];
    assert_eq!(
        storage::decode_key(
            &metadata,
            b"System",
            b"Account",
            &key[..key_len],
            &mut KeyParts { bytes: &mut short_bytes, lengths: &mut short_lengths },
        ),
        Err(KeyDecodeError::OutputTooSmall { required: Extent { count: 1, bytes: 32 } })
    );
    assert_eq!((short_bytes, short_lengths), ([0xA5; 31], [0xA5]));
    assert_eq!(
        storage::decode_key(
            &metadata,
            b"System",
            b"Account",
            &key[..key_len],
            &mut KeyParts { bytes: &mut decoded, lengths: &mut [] },
        ),
        Err(KeyDecodeError::OutputTooSmall { required: Extent { count: 1, bytes: 32 } })
    );
    assert_eq!(decoded, [0xA5; 32]);
    let extent = decode_account(&metadata, &key[..key_len], &mut decoded, &mut lengths).unwrap();
    assert_eq!((extent.count, extent.bytes), (1, 32));
    assert_eq!((decoded, lengths), ([7; 32], [32]));
}

#[test]
fn typed_storage_key_pushes_report_short_output_before_publication() {
    let mut work = builder::workspace(subtensor_metadata::METADATA);
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
    let (expected, key_len) = account_key(&metadata);
    let steps = 2 + 32;
    let mut measurement =
        EncoderCursor::init_storage_key(&metadata, b"System", b"Account", 0).unwrap();
    let mut peak = 0;
    for step in 0..steps {
        peak = peak.max(push_account_step(&mut measurement, step, &mut []).unwrap());
    }
    assert_eq!(measurement.finalize(&mut []), Ok(key_len));
    for capacity in [1, peak - 1, expected.len()] {
        let mut key = [0xA5_u8; 128];
        let mut encoder =
            EncoderCursor::init_storage_key(&metadata, b"System", b"Account", capacity).unwrap();
        let mut short = false;
        for step in 0..steps {
            let before = encoder;
            let key_before = key;
            match push_account_step(&mut encoder, step, &mut key[..capacity]) {
                Ok(written) => assert!(written <= capacity),
                Err(EncodeError::OutputTooSmall { required }) => {
                    assert!(required > capacity);
                    assert_eq!(encoder, before);
                    assert_eq!(key, key_before);
                    short = true;
                    break;
                }
                Err(unexpected) => panic!("unexpected storage key push error: {unexpected}"),
            }
        }
        assert_eq!(short, capacity < peak);
        if !short {
            let len = encoder.finalize(&mut key[..capacity]).unwrap();
            assert_eq!(&key[..len], &expected[..key_len]);
        }
    }
    let bare_measure = EncoderCursor::init_storage_key(&metadata, b"System", b"Number", 0).unwrap();
    assert_eq!(bare_measure.finalize(&mut []), Ok(storage::PREFIX_BYTES));
    let mut bare_short = [0xA5_u8; storage::PREFIX_BYTES - 1];
    let bare_encoder =
        EncoderCursor::init_storage_key(&metadata, b"System", b"Number", bare_short.len()).unwrap();
    assert_eq!(
        bare_encoder.finalize(&mut bare_short),
        Err(EncodeError::OutputTooSmall { required: storage::PREFIX_BYTES })
    );
    assert_eq!(bare_short, [0xA5; storage::PREFIX_BYTES - 1]);
}

#[test]
fn recoverable_storage_keys_admit_zero_sized_final_and_nonfinal_parts() {
    let mut base_work = builder::workspace(subtensor_metadata::METADATA);
    let base = Metadata::init(subtensor_metadata::METADATA, &mut base_work).unwrap();
    let byte = (0..base.type_count())
        .map(builder::id)
        .find(|&ty| base.resolve_definition(ty) == Ok(TypeDef::Primitive(Primitive::U8)))
        .unwrap()
        .get();
    let bytes = with_rows(&base, byte);
    let mut work = builder::workspace(&bytes);
    let metadata = Metadata::init(&bytes, &mut work).unwrap();
    for entry in ROWS {
        let (expected, expected_len) = expected_key(&entry);
        if entry.outcome == Outcome::Malformed {
            check_malformed(&metadata, &entry, &expected[..expected_len]);
            continue;
        }
        let mut key = [0xA5_u8; 128];
        let mut encoder =
            EncoderCursor::init_storage_key(&metadata, b"System", entry.name, key.len()).unwrap();
        for part in entry.parts {
            let _: usize = encoder.push_encoded(part, &mut key).unwrap();
        }
        let key_len = encoder.finalize(&mut key).unwrap();
        assert_eq!(&key[..key_len], &expected[..expected_len]);
        let peak = measured_peak(&metadata, &entry);
        assert!(short_at(&metadata, &entry, peak - 1, &key[..key_len]));
        assert!(!short_at(&metadata, &entry, peak, &key[..key_len]));
        if entry.outcome == Outcome::Opaque {
            let mut decoded = [0xA5_u8; 4];
            let mut lengths = [0xA5_usize; 2];
            let written = &key[..key_len];
            let opaque = decode_row(&metadata, entry.name, written, &mut decoded, &mut lengths);
            assert_eq!(opaque, Err(KeyDecodeError::OpaqueStorageKey));
            continue;
        }
        check_decodes(&metadata, &entry, &key[..key_len], &key[..=key_len]);
    }
}
