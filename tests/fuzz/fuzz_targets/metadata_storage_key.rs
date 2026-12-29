//! Storage keys over any input, decoded against a storage entry of the pinned metadata that the
//! first byte picks: totality, and the parts the extent names are written when the output holds
//! them.

#![no_main]

use bittensor_metadata::storage::{KeyParts, decode_key, measure_key};

/// The entries a key is decoded against: a plain value, a map of one hasher and a double map.
const ENTRIES: [(&[u8], &[u8]); 4] = [
    (b"System", b"Number"),
    (b"System", b"Account"),
    (b"System", b"BlockHash"),
    (b"SubtensorModule", b"Uids"),
];

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let Some((&choice, key)) = input.split_first() else { return };
    let (pallet, entry) = ENTRIES[usize::from(choice) % ENTRIES.len()];
    let metadata = fuzz::pinned_metadata();
    let Ok(extent) = measure_key(metadata, pallet, entry, key) else { return };
    let mut bytes = vec![0_u8; extent.bytes];
    let mut lengths = vec![0_usize; extent.count];
    let mut parts = KeyParts { bytes: &mut bytes, lengths: &mut lengths };
    assert_eq!(decode_key(metadata, pallet, entry, key, &mut parts), Ok(extent));
});
