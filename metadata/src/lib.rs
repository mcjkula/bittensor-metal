//! The pinned Subtensor metadata fixture and its identity: the bytes of
//! `subtensor.scale`, the runtime versions they describe, and their RFC-0078
//! metadata digest.

#![no_std]
#![forbid(unsafe_code)]

/// Bytes of a BLAKE2b-256 digest.
const DIGEST_BYTES: usize = 32;

/// The RFC-0078 metadata digest of [`METADATA`] at [`SPEC_VERSION`].
pub const DIGEST: [u8; DIGEST_BYTES] = [
    0x91, 0x60, 0x27, 0x19, 0x7B, 0xBC, 0x20, 0x40, 0xC9, 0xC7, 0x23, 0xA2, 0xEA, 0xC6, 0x51, 0xE4,
    0x89, 0x9D, 0x59, 0xA8, 0x86, 0x0F, 0x5F, 0x99, 0x65, 0x9A, 0x68, 0x71, 0xA3, 0xCA, 0xD7, 0x52,
];

/// The runtime spec version of [`METADATA`].
pub const SPEC_VERSION: u32 = 607;

/// The transaction version of the runtime of [`METADATA`].
pub const TRANSACTION_VERSION: u32 = 3;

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
        assert_eq!(METADATA.len(), 542_765);
    }
}
