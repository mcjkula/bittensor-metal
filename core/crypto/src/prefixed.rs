//! The SCALE length prefix that Substrate hashes in front of a sequence.

use bittensor_scale::compact;

use crate::hash::blake2b::Blake2b;

/// Maximum bytes of a compact SCALE encoding of a `u32`: 1 length tag plus 4 little-endian bytes.
const MAX_U32_COMPACT_BYTES: usize = 5;

/// Encodes `len` as compact SCALE into a 5-byte buffer and returns `(buffer, written)`.
fn encode_u32_length(len: u32) -> ([u8; MAX_U32_COMPACT_BYTES], usize) {
    let mut prefix = [0_u8; MAX_U32_COMPACT_BYTES];
    // reason: every `u32` compact encoding is at most 5 bytes, so `encode_into` never fails here.
    let written = compact::encode_into(u128::from(len), &mut prefix).unwrap_or(0);
    (prefix, written)
}

/// Absorbs into `hash` the compact SCALE encoding of `len` for a caller holding the timing mode.
pub(crate) fn absorb_u32_in_timing<const BYTES: usize>(len: u32, hash: &mut Blake2b<BYTES>) {
    let (prefix, written) = encode_u32_length(len);
    if let Some((bytes, _)) = prefix.split_at_checked(written) {
        hash.update_in_timing(bytes);
    }
}

/// Absorbs into `hash` the compact SCALE encoding of public `len` without enabling DIT or wiping.
pub(crate) fn absorb_u32_public<const BYTES: usize>(len: u32, hash: &mut Blake2b<BYTES>) {
    let (prefix, written) = encode_u32_length(len);
    if let Some((bytes, _)) = prefix.split_at_checked(written) {
        hash.update_public(bytes);
    }
}
