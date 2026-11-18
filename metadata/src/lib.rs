//! The pinned Subtensor metadata fixture and its identity: the bytes of
//! `subtensor.scale`, the runtime versions they describe, and their RFC-0078
//! metadata digest.

#![no_std]
#![forbid(unsafe_code)]

/// Bytes of a BLAKE2b-256 digest.
const DIGEST_BYTES: usize = 32;

/// The RFC-0078 metadata digest of [`METADATA`] at [`SPEC_VERSION`].
pub const DIGEST: [u8; DIGEST_BYTES] = [
    0xDC, 0xEF, 0x2E, 0x36, 0x8F, 0x98, 0x5B, 0x65, 0xAE, 0xDD, 0x84, 0x3A, 0xA5, 0xE2, 0xFB, 0x9F,
    0xC3, 0x5A, 0xC4, 0xFD, 0x76, 0x7B, 0x8E, 0xED, 0xD8, 0x1D, 0x09, 0xD1, 0x47, 0x5E, 0x71, 0x3F,
];

/// The runtime spec version of [`METADATA`].
pub const SPEC_VERSION: u32 = 499;

/// The transaction version of the runtime of [`METADATA`].
pub const TRANSACTION_VERSION: u32 = 2;

/// The Metadata V16 bytes of `subtensor.scale`, with no envelope.
pub static METADATA: &[u8] = include_bytes!("../subtensor.scale");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_begins_with_the_magic_and_version_16() {
        assert_eq!(METADATA.first_chunk::<5>(), Some(b"meta\x10"));
    }

    #[test]
    fn metadata_holds_the_pinned_number_of_bytes() {
        assert_eq!(METADATA.len(), 463_315);
    }
}
