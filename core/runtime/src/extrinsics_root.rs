//! Zero-allocation Substrate `extrinsics_root` computation and verification.
//!
//! Computes the exact ordered BLAKE2b-256 Patricia trie root over `SCALE::Compact(index as u32)`
//! keys for both `StateVersion::V0` (all values inline) and `StateVersion::V1` (values of at
//! least 33 bytes stored as `HashedValueLeaf`). Uses O(1) bit-masked key counting across the four
//! SCALE compact modes and a streaming 31-byte/BLAKE2b node sink, requiring zero heap allocation
//! and zero caller workspace.

use core::error::Error;
use core::fmt;

use bittensor_crypto::hash;
use bittensor_crypto::hash::blake2b::Blake2b;
use bittensor_metadata::trie::node;
use bittensor_scale::compact;

/// Bytes of an extrinsics trie root (`BLAKE2b-256`).
pub const HASH_BYTES: usize = node::HASH_BYTES;

/// Root of the empty ordered trie (`BLAKE2b-256(&[0x00])`).
pub const EMPTY_TRIE_ROOT: [u8; HASH_BYTES] = node::EMPTY_TRIE_ROOT;

/// Smallest value length stored by hash in `StateVersion::V1` (`sp-trie` threshold = 33).
const V1_VALUE_NODE_THRESHOLD: usize = 33;

/// Largest child node encoding embedded inline in its parent (`< 32` bytes).
const MAX_INLINE_NODE_BYTES: usize = 31;

/// Maximum nibble length of a `SCALE::Compact(u32)` key (`5` bytes = `10` nibbles).
const MAX_KEY_NIBBLES: usize = 10;

/// Header prefix byte for a leaf with an inline value (`0b01_xxxxxx`).
const LEAF_INLINE_PREFIX: u8 = 0x40;

/// Header prefix byte for a leaf with a hashed value (`0b001_xxxxx`).
const LEAF_HASHED_PREFIX: u8 = 0x20;

/// Header prefix byte for a branch without a value (`0b10_xxxxxx`).
const BRANCH_NO_VALUE_PREFIX: u8 = 0x80;

/// SCALE compact encoding of `32` (`32 << 2 = 0x80`), prefixing a hashed child handle.
const COMPACT_32: u8 = 0x80;

/// Number of children per base-16 trie branch.
const RADIX: u8 = 16;

/// Substrate trie state version selecting inline vs hashed leaf values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StateVersion {
    /// Substrate V0 extrinsics trie (selected by Substrate for `system_version` `0` and `1`,
    /// including Subtensor): every extrinsic value is encoded inline in its leaf.
    V0,
    /// Substrate V1 extrinsics trie (selected by Substrate for `system_version >= 2`): values of
    /// `>= 33` bytes are stored as `HashedValueLeaf` (`BLAKE2b-256(value)`).
    V1,
}

/// Why `extrinsics_root` computation fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtrinsicsRootError {
    /// The caller's [`Extrinsics`] source failed to return an in-range extrinsic.
    MissingExtrinsic,
    /// Extrinsic count exceeds `u32::MAX`.
    TooManyExtrinsics,
}

impl fmt::Display for ExtrinsicsRootError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::MissingExtrinsic => "extrinsic source returned no bytes for an in-range index",
            Self::TooManyExtrinsics => "extrinsic count exceeds u32::MAX",
        })
    }
}

impl Error for ExtrinsicsRootError {}

/// Ordered sequence of SCALE-encoded block extrinsics.
pub trait Extrinsics<'bytes> {
    /// Returns the number of extrinsics in the block.
    fn count(&self) -> usize;

    /// Returns the SCALE-encoded extrinsic at `index`.
    fn extrinsic(&self, index: usize) -> Option<&'bytes [u8]>;
}

impl<'bytes> Extrinsics<'bytes> for [&'bytes [u8]] {
    fn count(&self) -> usize {
        self.len()
    }

    fn extrinsic(&self, index: usize) -> Option<&'bytes [u8]> {
        self.get(index).copied()
    }
}

/// Sized adapter turning any `&E` (`E: Extrinsics + ?Sized`) into `&dyn Extrinsics`.
struct BorrowedExtrinsics<'list, 'bytes, E: ?Sized> {
    /// Borrowed extrinsic source.
    list: &'list E,
    /// Ties the lifetime of the extrinsic byte slices.
    bytes: core::marker::PhantomData<&'bytes [u8]>,
}

impl<'bytes, E: Extrinsics<'bytes> + ?Sized> Extrinsics<'bytes>
    for BorrowedExtrinsics<'_, 'bytes, E>
{
    fn count(&self) -> usize {
        self.list.count()
    }

    fn extrinsic(&self, index: usize) -> Option<&'bytes [u8]> {
        self.list.extrinsic(index)
    }
}

// laws: unverified -- generic unsized Extrinsics parameter outside SMT subset
/// Computes Substrate's ordered `extrinsics_root` over `extrinsics` under `version`.
pub fn compute<'bytes, E: Extrinsics<'bytes> + ?Sized>(
    extrinsics: &E,
    version: StateVersion,
) -> Result<[u8; HASH_BYTES], ExtrinsicsRootError> {
    let borrowed = BorrowedExtrinsics { list: extrinsics, bytes: core::marker::PhantomData };
    compute_dyn(&borrowed, version)
}

// laws: unverified -- generic unsized Extrinsics parameter outside SMT subset
/// Verifies that `extrinsics` hash to `expected_root` under `version`.
pub fn verify<'bytes, E: Extrinsics<'bytes> + ?Sized>(
    expected_root: &[u8; HASH_BYTES],
    extrinsics: &E,
    version: StateVersion,
) -> Result<bool, ExtrinsicsRootError> {
    let computed = compute(extrinsics, version)?;
    Ok(computed == *expected_root)
}

/// Maximum recursion depth for building the ordered trie (`MAX_KEY_NIBBLES + 1`).
const MAX_TRIE_DEPTH: u8 = 11;

/// Remaining recursion depth of [`build_node`].
#[derive(Clone, Copy)]
struct Depth {
    /// Remaining recursive levels allowed.
    remaining: u8,
}

impl Depth {
    /// Starting depth at the trie root.
    const ROOT: Self = Self { remaining: MAX_TRIE_DEPTH };

    /// Consumes one level, returning `None` when the depth limit is exhausted.
    const fn descend(self) -> Option<Self> {
        match self.remaining.checked_sub(1) {
            Some(remaining) => Some(Self { remaining }),
            None => None,
        }
    }
}

/// Non-generic `extrinsics_root` entry point over `&dyn Extrinsics`.
fn compute_dyn(
    extrinsics: &dyn Extrinsics<'_>,
    version: StateVersion,
) -> Result<[u8; HASH_BYTES], ExtrinsicsRootError> {
    let count_usize = extrinsics.count();
    if count_usize == 0 {
        return Ok(EMPTY_TRIE_ROOT);
    }
    let count_u32 =
        u32::try_from(count_usize).map_err(|_err| ExtrinsicsRootError::TooManyExtrinsics)?;
    let count_u64 = u64::from(count_u32);
    let mut prefix = [0_u8; MAX_KEY_NIBBLES];
    let node = build_node(
        &mut prefix,
        0,
        count_u64,
        extrinsics,
        version,
        NodePosition::Root,
        Depth::ROOT,
    )?;
    Ok(match node {
        EncodedNode::Hashed(root) => root,
        EncodedNode::Inline { bytes, len } => {
            let mut root = [0_u8; HASH_BYTES];
            hash::blake2_256_public(bytes.get(..len).unwrap_or(&[]), &mut root);
            root
        }
    })
}

/// Whether a node being built is the trie root (always hashed) or a child (inline if `<= 31` B).
#[derive(Clone, Copy, PartialEq, Eq)]
enum NodePosition {
    /// Root node of the trie.
    Root,
    /// Non-root child node of a branch.
    Child,
}

/// Result of encoding one trie node: inline (`<= 31` bytes) or its BLAKE2b-256 hash.
enum EncodedNode {
    /// Node encoding shorter than 32 bytes.
    Inline {
        /// Encoded node bytes in `bytes[..len]`.
        bytes: [u8; MAX_INLINE_NODE_BYTES],
        /// Exact byte length (`<= 31`).
        len: usize,
    },
    /// BLAKE2b-256 hash of a node encoding of at least 32 bytes (or of the root node).
    Hashed([u8; HASH_BYTES]),
}

/// Active output mode of [`NodeSink`].
#[derive(Clone, Copy, PartialEq, Eq)]
enum SinkMode {
    /// Buffering fewer than 32 bytes inline.
    Small,
    /// Streaming directly into `Blake2b<32>`.
    Hashing,
}

/// Streaming sink that buffers up to 31 bytes inline and spills into `Blake2b<32>` at byte 32.
struct NodeSink {
    /// Whether bytes are still buffered in `bytes[..len]` or streaming into `hasher`.
    mode: SinkMode,
    /// Inline buffer used while `mode == SinkMode::Small`.
    bytes: [u8; MAX_INLINE_NODE_BYTES],
    /// Valid byte count in `bytes` while `mode == SinkMode::Small`.
    len: usize,
    /// Streaming BLAKE2b-256 hasher used once `mode == SinkMode::Hashing`.
    hasher: Blake2b<HASH_BYTES>,
}

impl NodeSink {
    /// Creates an empty sink; root nodes hash directly regardless of length.
    const fn new(position: NodePosition) -> Self {
        let mode = match position {
            NodePosition::Root => SinkMode::Hashing,
            NodePosition::Child => SinkMode::Small,
        };
        Self { mode, bytes: [0_u8; MAX_INLINE_NODE_BYTES], len: 0, hasher: Blake2b::EMPTY }
    }

    /// Appends `data` to the node encoding, spilling from `Small` to `Hashing` at byte 32.
    fn write(&mut self, data: &[u8]) {
        if self.mode == SinkMode::Hashing {
            self.hasher.update_public(data);
            return;
        }
        let next_len = self.len.saturating_add(data.len());
        if next_len <= MAX_INLINE_NODE_BYTES {
            if let Some(slot) = self.bytes.get_mut(self.len..next_len) {
                // reason: `slot` spans `next_len - self.len == data.len()`, so both slices match.
                for (destination, &source) in slot.iter_mut().zip(data) {
                    *destination = source;
                }
            }
            self.len = next_len;
        } else {
            self.hasher.update_public(self.bytes.get(..self.len).unwrap_or(&[]));
            self.hasher.update_public(data);
            self.mode = SinkMode::Hashing;
        }
    }

    /// Appends one byte.
    fn write_byte(&mut self, byte: u8) {
        self.write(&[byte]);
    }

    /// Appends packed `LayoutV1` partial key nibbles (odd leading nibble in low half of byte 0).
    fn write_partial_nibbles(&mut self, nibbles: &[u8]) {
        let rest = if nibbles.len().is_multiple_of(2) {
            nibbles
        } else if let Some((&first, tail)) = nibbles.split_first() {
            self.write_byte(first);
            tail
        } else {
            &[]
        };
        let (pairs, _) = rest.as_chunks::<2>();
        for &[high, low] in pairs {
            self.write_byte(high.wrapping_shl(4_u32) | low);
        }
    }

    /// Appends a child handle (`Compact(len) || inline_bytes` or `Compact(32) || hash`).
    fn write_child(&mut self, child: &EncodedNode) {
        match *child {
            EncodedNode::Inline { bytes, len } => {
                let compact_len = u8::try_from(len).unwrap_or(0).wrapping_shl(2_u32);
                self.write_byte(compact_len);
                self.write(bytes.get(..len).unwrap_or(&[]));
            }
            EncodedNode::Hashed(digest) => {
                self.write_byte(COMPACT_32);
                self.write(&digest);
            }
        }
    }

    /// Finalizes the node into inline bytes or its BLAKE2b-256 hash.
    fn finish(mut self) -> EncodedNode {
        match self.mode {
            SinkMode::Small => EncodedNode::Inline { bytes: self.bytes, len: self.len },
            SinkMode::Hashing => {
                let mut digest = [0_u8; HASH_BYTES];
                self.hasher.finalize_public(&mut digest);
                EncodedNode::Hashed(digest)
            }
        }
    }
}

/// Bit constraints imposed on index `i: u32` by a nibble prefix in one SCALE compact mode.
#[derive(Clone, Copy)]
struct ModeConstraint {
    /// Bit mask of constrained bits of `i`.
    mask: u32,
    /// Required values of the constrained bits of `i` (`(expected & !mask) == 0`).
    expected: u32,
}

/// Bit width of a `u32` extrinsic index.
const INDEX_BITS: u32 = 32;

/// Maximum bytes of a `SCALE::Compact(u32)` encoding.
const MAX_COMPACT_U32_BYTES: usize = 5;

/// SCALE compact big-integer mode tag (`0b11`).
const MODE_BIG_INTEGER: u8 = 3;

/// One `SCALE::Compact(u32)` encoding mode and its half-open index range.
#[derive(Clone, Copy)]
struct CompactMode {
    /// Two-bit SCALE compact mode tag (`0..=3`).
    tag: u8,
    /// First index encoded in this mode (inclusive).
    start: u64,
    /// End of this mode's index range (exclusive).
    end_exclusive: u64,
}

/// The four `SCALE::Compact(u32)` encoding modes with their inclusive-exclusive index ranges.
const MODES: [CompactMode; 4] = [
    CompactMode { tag: 0, start: 0, end_exclusive: 64 },
    CompactMode { tag: 1, start: 64, end_exclusive: 16_384 },
    CompactMode { tag: 2, start: 16_384, end_exclusive: 1_073_741_824 },
    CompactMode { tag: MODE_BIG_INTEGER, start: 1_073_741_824, end_exclusive: 1_u64 << INDEX_BITS },
];

/// Returns the bit constraints on `i: u32` imposed by `prefix` for SCALE compact mode 3.
fn big_integer_constraint(prefix: &[u8]) -> Option<ModeConstraint> {
    let mut mask: u32 = 0;
    let mut expected: u32 = 0;
    let mut position: usize = 0;
    for &nibble in prefix {
        let nibble_word = u32::from(nibble);
        match position {
            0 if nibble == 0 => {}
            1 if nibble == MODE_BIG_INTEGER => {}
            2..=9 => {
                let byte_index = u32::try_from(position.saturating_sub(2) / 2).ok()?;
                let nibble_offset = if position.is_multiple_of(2) { 4_u32 } else { 0_u32 };
                let shift = byte_index.saturating_mul(8_u32).saturating_add(nibble_offset);
                mask |= 0x0F_u32.checked_shl(shift)?;
                expected |= nibble_word.checked_shl(shift)?;
            }
            _ => return None,
        }
        position = position.saturating_add(1);
    }
    Some(ModeConstraint { mask, expected })
}

/// Returns the bit constraints on `i: u32` imposed by `prefix` for SCALE compact modes `0..=2`.
fn inline_mode_constraint(mode: u8, prefix: &[u8]) -> Option<ModeConstraint> {
    let max_len = match mode {
        0 => 2,
        1 => 4,
        _ => 8,
    };
    if prefix.len() > max_len {
        return None;
    }
    let mut mask: u32 = 0;
    let mut expected: u32 = 0;
    let mut position: usize = 0;
    for &nibble in prefix {
        let nibble_word = u32::from(nibble);
        match position {
            0 => {
                mask |= 0x0F_u32 << 2_u32;
                expected |= nibble_word << 2_u32;
            }
            1 if (nibble & 0x03) == mode => {
                mask |= 0x03_u32;
                expected |= nibble_word >> 2_u32;
            }
            2..=7 => {
                let byte_index = u32::try_from(position / 2).ok()?;
                let nibble_offset = if position.is_multiple_of(2) { 4_u32 } else { 0_u32 };
                let shift = byte_index
                    .saturating_mul(8_u32)
                    .saturating_sub(2_u32)
                    .saturating_add(nibble_offset);
                mask |= 0x0F_u32.checked_shl(shift)?;
                expected |= nibble_word.checked_shl(shift)?;
            }
            _ => return None,
        }
        position = position.saturating_add(1);
    }
    Some(ModeConstraint { mask, expected })
}

/// Returns the bit constraints on `i: u32` imposed by `prefix` for SCALE compact `mode`, or
/// `None` if `prefix` cannot match any key in `mode`.
fn mode_constraint(mode: u8, prefix: &[u8]) -> Option<ModeConstraint> {
    if mode == MODE_BIG_INTEGER {
        big_integer_constraint(prefix)
    } else {
        inline_mode_constraint(mode, prefix)
    }
}

/// Counts integers `x in 0..limit` (`limit <= 2^32`) satisfying `(x & mask) == expected`.
fn count_matching_below(limit: u64, mask: u32, expected: u32) -> u64 {
    if limit == 0 {
        return 0;
    }
    if limit >= (1_u64 << INDEX_BITS) {
        return 1_u64.wrapping_shl((!mask).count_ones());
    }
    let limit_u32 = u32::try_from(limit).unwrap_or(u32::MAX);
    let mut total: u64 = 0;
    for bit in (0_u32..INDEX_BITS).rev() {
        let limit_bit = limit_u32.wrapping_shr(bit) & 1_u32;
        let masked = mask.wrapping_shr(bit) & 1_u32;
        let expected_bit = expected.wrapping_shr(bit) & 1_u32;
        if limit_bit == 1_u32 {
            if masked == 0_u32 || expected_bit == 0_u32 {
                let lower_mask = 1_u32.wrapping_shl(bit).wrapping_sub(1_u32);
                let free_below = ((!mask) & lower_mask).count_ones();
                total = total.saturating_add(1_u64.wrapping_shl(free_below));
            }
            if masked == 1_u32 && expected_bit == 0_u32 {
                return total;
            }
        } else if masked == 1_u32 && expected_bit == 1_u32 {
            return total;
        }
    }
    total
}

/// Returns the smallest `x: u32 >= lo` satisfying `(x & mask) == expected`.
fn min_matching_at_least(lo: u32, mask: u32, expected: u32) -> Option<u32> {
    let mut last_bump: Option<u32> = None;
    for bit in (0_u32..INDEX_BITS).rev() {
        let lo_bit = lo.wrapping_shr(bit) & 1_u32;
        let masked = mask.wrapping_shr(bit) & 1_u32;
        let expected_bit = expected.wrapping_shr(bit) & 1_u32;
        if masked == 0_u32 {
            if lo_bit == 0_u32 {
                last_bump = Some(bit);
            }
            continue;
        }
        if expected_bit == lo_bit {
            continue;
        }
        if expected_bit == 1_u32 {
            let bit_mask = 1_u32.wrapping_shl(bit);
            let lower_mask = bit_mask.wrapping_sub(1_u32);
            let upper_mask = !lower_mask & !bit_mask;
            return Some((lo & upper_mask) | bit_mask | (expected & lower_mask));
        }
        let bump = last_bump?;
        let bump_mask = 1_u32.wrapping_shl(bump);
        let lower_mask = bump_mask.wrapping_sub(1_u32);
        let upper_mask = !lower_mask & !bump_mask;
        return Some((lo & upper_mask) | bump_mask | (expected & lower_mask));
    }
    Some(lo)
}

/// Counts keys in `0..count` whose `SCALE::Compact(i)` nibbles start with `prefix`, returning
/// `(matching_count, unique_index_when_one)`.
fn count_prefix(prefix: &[u8], count: u64) -> (u64, Option<u32>) {
    let mut total: u64 = 0;
    let mut single: Option<u32> = None;
    for mode in MODES {
        if count <= mode.start {
            break;
        }
        let Some(constraint) = mode_constraint(mode.tag, prefix) else { continue };
        let hi = count.min(mode.end_exclusive);
        let in_mode = count_matching_below(hi, constraint.mask, constraint.expected)
            .saturating_sub(count_matching_below(mode.start, constraint.mask, constraint.expected));
        if in_mode == 0 {
            continue;
        }
        if in_mode == 1 && total == 0 {
            let start_u32 = u32::try_from(mode.start).unwrap_or(0);
            single = min_matching_at_least(start_u32, constraint.mask, constraint.expected);
        } else {
            single = None;
        }
        total = total.saturating_add(in_mode);
    }
    (total, single)
}

/// Encodes `SCALE::Compact(index)` into nibbles, returning `(nibbles, nibble_len)`.
fn compact_key_nibbles(index: u32) -> ([u8; MAX_KEY_NIBBLES], usize) {
    let mut bytes = [0_u8; MAX_COMPACT_U32_BYTES];
    let byte_len = compact::encode_into(u128::from(index), &mut bytes).unwrap_or(0);
    let mut nibbles = [0_u8; MAX_KEY_NIBBLES];
    let mut base: usize = 0;
    for &byte in bytes.get(..byte_len).unwrap_or(&[]) {
        if let Some(high) = nibbles.get_mut(base) {
            *high = byte >> 4_u32;
        }
        if let Some(low) = nibbles.get_mut(base.saturating_add(1)) {
            *low = byte & 0x0F;
        }
        base = base.saturating_add(2);
    }
    (nibbles, base)
}

/// Encodes one leaf node for extrinsic `index` starting at nibble `depth`.
fn encode_leaf(
    index: u32,
    depth: usize,
    extrinsics: &dyn Extrinsics<'_>,
    version: StateVersion,
    position: NodePosition,
) -> Result<EncodedNode, ExtrinsicsRootError> {
    let index_usize =
        usize::try_from(index).map_err(|_err| ExtrinsicsRootError::TooManyExtrinsics)?;
    let value = extrinsics.extrinsic(index_usize).ok_or(ExtrinsicsRootError::MissingExtrinsic)?;
    let (full_nibbles, full_len) = compact_key_nibbles(index);
    let partial = full_nibbles.get(depth..full_len).unwrap_or(&[]);
    let partial_len = u8::try_from(partial.len()).unwrap_or(0);
    let mut sink = NodeSink::new(position);
    if version == StateVersion::V1 && value.len() >= V1_VALUE_NODE_THRESHOLD {
        sink.write_byte(LEAF_HASHED_PREFIX | partial_len);
        sink.write_partial_nibbles(partial);
        let mut value_hash = [0_u8; HASH_BYTES];
        hash::blake2_256_public(value, &mut value_hash);
        sink.write(&value_hash);
    } else {
        sink.write_byte(LEAF_INLINE_PREFIX | partial_len);
        sink.write_partial_nibbles(partial);
        let value_len_u32 =
            u32::try_from(value.len()).map_err(|_err| ExtrinsicsRootError::TooManyExtrinsics)?;
        let mut length_bytes = [0_u8; MAX_COMPACT_U32_BYTES];
        let encoded_len =
            compact::encode_into(u128::from(value_len_u32), &mut length_bytes).unwrap_or(0);
        sink.write(length_bytes.get(..encoded_len).unwrap_or(&[]));
        sink.write(value);
    }
    Ok(sink.finish())
}

/// Recursively builds the ordered trie node at `prefix[..prefix_len]`, bounded by `depth`.
fn build_node(
    prefix: &mut [u8; MAX_KEY_NIBBLES],
    prefix_len: usize,
    count: u64,
    extrinsics: &dyn Extrinsics<'_>,
    version: StateVersion,
    position: NodePosition,
    depth: Depth,
) -> Result<EncodedNode, ExtrinsicsRootError> {
    let below = depth.descend().ok_or(ExtrinsicsRootError::TooManyExtrinsics)?;
    let (_, single) = count_prefix(prefix.get(..prefix_len).unwrap_or(&[]), count);
    if let Some(index) = single {
        return encode_leaf(index, prefix_len, extrinsics, version, position);
    }
    let mut partial_end = prefix_len;
    let mut bitmap: u16 = 0;
    // Bound: `partial_end` strictly increases and never exceeds `MAX_KEY_NIBBLES - 1` (`9`).
    while partial_end < MAX_KEY_NIBBLES {
        let mut mask: u16 = 0;
        let mut only_child: u8 = 0;
        for nibble in 0..RADIX {
            if let Some(slot) = prefix.get_mut(partial_end) {
                *slot = nibble;
            }
            let (child_count, _) = count_prefix(prefix.get(..=partial_end).unwrap_or(&[]), count);
            if child_count != 0 {
                mask |= 1_u16.wrapping_shl(u32::from(nibble));
                only_child = nibble;
            }
        }
        if mask.is_power_of_two() {
            if let Some(slot) = prefix.get_mut(partial_end) {
                *slot = only_child;
            }
            partial_end = partial_end.saturating_add(1);
        } else {
            bitmap = mask;
            break;
        }
    }

    let mut sink = NodeSink::new(position);
    let partial = prefix.get(prefix_len..partial_end).unwrap_or(&[]);
    let partial_len = u8::try_from(partial.len()).unwrap_or(0);
    sink.write_byte(BRANCH_NO_VALUE_PREFIX | partial_len);
    sink.write_partial_nibbles(partial);
    sink.write(&bitmap.to_le_bytes());

    let child_prefix_len = partial_end.saturating_add(1);
    for nibble in 0..RADIX {
        if (bitmap & 1_u16.wrapping_shl(u32::from(nibble))) == 0 {
            continue;
        }
        if let Some(slot) = prefix.get_mut(partial_end) {
            *slot = nibble;
        }
        let child = build_node(
            prefix,
            child_prefix_len,
            count,
            extrinsics,
            version,
            NodePosition::Child,
            below,
        )?;
        sink.write_child(&child);
    }
    Ok(sink.finish())
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use super::*;

    #[test]
    fn empty_extrinsics_returns_empty_trie_root() {
        let empty: [&[u8]; 0] = [];
        assert_eq!(compute(&empty[..], StateVersion::V0), Ok(EMPTY_TRIE_ROOT));
        assert_eq!(compute(&empty[..], StateVersion::V1), Ok(EMPTY_TRIE_ROOT));
        assert_eq!(verify(&EMPTY_TRIE_ROOT, &empty[..], StateVersion::V1), Ok(true));
        assert_eq!(verify(&[0_u8; 32], &empty[..], StateVersion::V1), Ok(false));
    }

    #[test]
    fn single_short_and_long_extrinsic_match_exact_leaf_hash() {
        // Key `Compact(0) = [0x00]` -> 2 nibbles `[0, 0]`, value `b"abc"` (3 bytes -> inline leaf).
        let short: [&[u8]; 1] = [b"abc"];
        let mut expected_short = [0_u8; HASH_BYTES];
        hash::blake2_256_public(&[0x42, 0x00, 0x0C, b'a', b'b', b'c'], &mut expected_short);
        assert_eq!(compute(&short[..], StateVersion::V0), Ok(expected_short));
        assert_eq!(compute(&short[..], StateVersion::V1), Ok(expected_short));

        // 33-byte value: inline in V0, hashed in V1 (`0x22 || 0x00 || blake2_256(val)`).
        let long_val = [0x7A_u8; 33];
        let long: [&[u8]; 1] = [&long_val];
        let mut v0_leaf = Vec::from([0x42_u8, 0x00, 0x84]);
        v0_leaf.extend_from_slice(&long_val);
        let mut expected_v0 = [0_u8; HASH_BYTES];
        hash::blake2_256_public(&v0_leaf, &mut expected_v0);
        assert_eq!(compute(&long[..], StateVersion::V0), Ok(expected_v0));

        let mut val_hash = [0_u8; HASH_BYTES];
        hash::blake2_256_public(&long_val, &mut val_hash);
        let mut v1_leaf = Vec::from([0x22_u8, 0x00]);
        v1_leaf.extend_from_slice(&val_hash);
        let mut expected_v1 = [0_u8; HASH_BYTES];
        hash::blake2_256_public(&v1_leaf, &mut expected_v1);
        assert_eq!(compute(&long[..], StateVersion::V1), Ok(expected_v1));
        assert_ne!(expected_v0, expected_v1);
    }

    #[test]
    fn bit_masked_prefix_counts_match_brute_force_across_compact_mode_boundaries() {
        for count in [1_u64, 2, 16, 63, 64, 65, 128, 300] {
            let keys: Vec<([u8; MAX_KEY_NIBBLES], usize)> =
                (0..u32::try_from(count).unwrap()).map(compact_key_nibbles).collect();
            for depth in 0..=4_usize {
                for (nibbles, len) in keys.iter().step_by(7) {
                    if depth > *len {
                        continue;
                    }
                    let prefix = &nibbles[..depth];
                    let expected: Vec<u32> = keys
                        .iter()
                        .enumerate()
                        .filter(|(_, (key_nibbles, key_len))| {
                            *key_len >= depth && &key_nibbles[..depth] == prefix
                        })
                        .map(|(index, _)| u32::try_from(index).unwrap())
                        .collect();
                    let (got_count, got_single) = count_prefix(prefix, count);
                    assert_eq!(got_count, u64::try_from(expected.len()).unwrap());
                    let expected_single =
                        if expected.len() == 1 { Some(expected[0]) } else { None };
                    assert_eq!(got_single, expected_single);
                }
            }
        }
    }

    #[test]
    fn mode3_high_compact_boundary_counting_works_without_scanning() {
        let count = 1_073_741_826_u64; // 2^30 + 2: two Mode-3 keys (`2^30` and `2^30 + 1`)
        let (mode3_count, single) = count_prefix(&[0, 3], count);
        assert_eq!(mode3_count, 2);
        assert_eq!(single, None);
        // `2^30 = 0x4000_0000` -> bytes `[0x03, 0x00, 0x00, 0x00, 0x40]` -> nibbles `[0,3,0,0,0,0,0,0,4,0]`
        let (one_count, one_index) = count_prefix(&[0, 3, 0, 0, 0, 0, 0, 0, 4, 0], count);
        assert_eq!(one_count, 1);
        assert_eq!(one_index, Some(1_073_741_824));
        let (next_count, next_index) = count_prefix(&[0, 3, 0, 1], count);
        assert_eq!(next_count, 1);
        assert_eq!(next_index, Some(1_073_741_825));
    }

    /// Independent naive ordered Patricia trie builder over sorted `(nibbles, value)` pairs.
    fn reference_node(
        items: &[(Vec<u8>, Vec<u8>)],
        depth: usize,
        version: StateVersion,
    ) -> Vec<u8> {
        if items.is_empty() {
            return alloc::vec![0];
        }
        if items.len() == 1 {
            let (key, value) = &items[0];
            let partial = &key[depth..];
            let mut encoded = Vec::new();
            let hashed = version == StateVersion::V1 && value.len() >= V1_VALUE_NODE_THRESHOLD;
            encoded.push(
                (if hashed { LEAF_HASHED_PREFIX } else { LEAF_INLINE_PREFIX })
                    | u8::try_from(partial.len()).unwrap(),
            );
            let rest = if partial.len().is_multiple_of(2) {
                partial
            } else {
                encoded.push(partial[0]);
                &partial[1..]
            };
            for &[high, low] in rest.as_chunks::<2>().0 {
                encoded.push((high << 4_u32) | low);
            }
            if hashed {
                let mut digest = [0_u8; HASH_BYTES];
                hash::blake2_256_public(value, &mut digest);
                encoded.extend_from_slice(&digest);
            } else {
                let mut length_bytes = [0_u8; MAX_COMPACT_U32_BYTES];
                let len = compact::encode_into(
                    u128::from(u32::try_from(value.len()).unwrap()),
                    &mut length_bytes,
                )
                .unwrap();
                encoded.extend_from_slice(&length_bytes[..len]);
                encoded.extend_from_slice(value);
            }
            return encoded;
        }
        let mut shared = depth;
        while items.iter().all(|(key, _)| key.len() > shared && key[shared] == items[0].0[shared]) {
            shared += 1;
        }
        let partial = &items[0].0[depth..shared];
        let mut bitmap: u16 = 0;
        let mut buckets: [Vec<(Vec<u8>, Vec<u8>)>; 16] = core::array::from_fn(|_| Vec::new());
        for (key, value) in items {
            let nibble = key[shared];
            bitmap |= 1_u16 << u32::from(nibble);
            buckets[usize::from(nibble)].push((key.clone(), value.clone()));
        }
        let mut encoded = Vec::new();
        encoded.push(BRANCH_NO_VALUE_PREFIX | u8::try_from(partial.len()).unwrap());
        let rest = if partial.len().is_multiple_of(2) {
            partial
        } else {
            encoded.push(partial[0]);
            &partial[1..]
        };
        for &[high, low] in rest.as_chunks::<2>().0 {
            encoded.push((high << 4_u32) | low);
        }
        encoded.extend_from_slice(&bitmap.to_le_bytes());
        for bucket in &buckets {
            if bucket.is_empty() {
                continue;
            }
            let child_bytes = reference_node(bucket, shared + 1, version);
            if child_bytes.len() <= MAX_INLINE_NODE_BYTES {
                encoded.push(u8::try_from(child_bytes.len()).unwrap() << 2_u32);
                encoded.extend_from_slice(&child_bytes);
            } else {
                let mut digest = [0_u8; HASH_BYTES];
                hash::blake2_256_public(&child_bytes, &mut digest);
                encoded.push(COMPACT_32);
                encoded.extend_from_slice(&digest);
            }
        }
        encoded
    }

    #[test]
    fn ordered_extrinsics_root_matches_reference_trie_across_sizes_and_versions() {
        for count in [0_usize, 1, 2, 3, 15, 16, 17, 63, 64, 65, 128, 300] {
            let payloads: Vec<Vec<u8>> = (0..count)
                .map(|index| {
                    let len = match index % 5 {
                        0 => 0,
                        1 => 1,
                        2 => 32,
                        3 => 33,
                        _ => 80,
                    };
                    alloc::vec![u8::try_from(index & 0xFF).unwrap(); len]
                })
                .collect();
            let slices: Vec<&[u8]> = payloads.iter().map(Vec::as_slice).collect();
            let pairs: Vec<(Vec<u8>, Vec<u8>)> = payloads
                .iter()
                .enumerate()
                .map(|(index, body)| {
                    let (nibbles, len) = compact_key_nibbles(u32::try_from(index).unwrap());
                    (Vec::from(&nibbles[..len]), body.clone())
                })
                .collect();
            for version in [StateVersion::V0, StateVersion::V1] {
                let root_bytes = reference_node(&pairs, 0, version);
                let mut expected = [0_u8; HASH_BYTES];
                hash::blake2_256_public(&root_bytes, &mut expected);
                assert_eq!(
                    compute(slices.as_slice(), version),
                    Ok(expected),
                    "count={count} version={version:?}"
                );
                assert_eq!(verify(&expected, slices.as_slice(), version), Ok(true));
            }
        }
    }

    #[cfg(target_pointer_width = "64")]
    struct Oversized;

    #[cfg(target_pointer_width = "64")]
    impl Extrinsics<'_> for Oversized {
        fn count(&self) -> usize {
            (u32::MAX as usize).saturating_add(1)
        }

        fn extrinsic(&self, _index: usize) -> Option<&'static [u8]> {
            None
        }
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn extrinsics_root_rejects_count_above_u32_max() {
        assert_eq!(
            compute(&Oversized, StateVersion::V0),
            Err(ExtrinsicsRootError::TooManyExtrinsics)
        );
    }
}
