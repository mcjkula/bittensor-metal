//! The binary captures: their lengths, and the magic and version of each
//! metadata capture.

use vectors::{metadata, metadata_proof};

#[test]
fn metadata_captures_begin_with_the_magic_and_their_version() {
    assert_eq!(metadata::POLKADOT_ASSET_HUB_V16.first_chunk::<5>(), Some(b"meta\x10"));
    assert_eq!(metadata::ROCOCO_V15.first_chunk::<5>(), Some(b"meta\x0f"));
    assert_eq!(metadata::SUBTENSOR_LARGE_EXTENSIONS.first_chunk::<5>(), Some(b"meta\x10"));
    assert_eq!(metadata::SUBTENSOR_SPEC419_V15.first_chunk::<5>(), Some(b"meta\x0f"));
    assert_eq!(metadata::SUBTENSOR_SPEC432.first_chunk::<5>(), Some(b"meta\x10"));
    assert_eq!(metadata::SUBTENSOR_SPEC452_V15.first_chunk::<5>(), Some(b"meta\x0f"));
}

#[test]
fn captures_hold_the_bytes_of_their_files() {
    assert_eq!(metadata::POLKADOT_ASSET_HUB_V16.len(), 692_042);
    assert_eq!(metadata::ROCOCO_V15.len(), 456_151);
    assert_eq!(metadata::SUBTENSOR_LARGE_EXTENSIONS.len(), 416_481);
    assert_eq!(metadata::SUBTENSOR_SPEC419_V15.len(), 343_128);
    assert_eq!(metadata::SUBTENSOR_SPEC432.len(), 337_180);
    assert_eq!(metadata::SUBTENSOR_SPEC452_V15.len(), 376_760);
    assert_eq!(metadata_proof::POLKADOT_API_SUBTENSOR.len(), 5689);
}
