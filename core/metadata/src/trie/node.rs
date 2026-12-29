//! `LayoutV1` trie nodes: empty, leaf and nibbled branch, with inline or hashed values.

use bittensor_crypto::hash;
use bittensor_scale::compact;

use crate::registry::wire;
use crate::trie::TrieError;
use crate::trie::nibble::{self, Nibbles};

/// Bytes of a node or value hash.
pub const HASH_BYTES: usize = 32;

/// State root of the empty `LayoutV1` trie: `blake2_256(&[0x00])`.
pub const EMPTY_TRIE_ROOT: [u8; HASH_BYTES] = [
    0x03, 0x17, 0x0A, 0x2E, 0x75, 0x97, 0xB7, 0xB7, 0xE3, 0xD8, 0x4C, 0x05, 0x39, 0x1D, 0x13, 0x9A,
    0x62, 0xB1, 0x57, 0xE7, 0x87, 0x86, 0xD8, 0xC0, 0x82, 0xF2, 0x9D, 0xCF, 0x4C, 0x11, 0x13, 0x14,
];

/// Largest inline value; a longer value is stored by hash.
const MAX_INLINE_VALUE_BYTES: usize = 32;

/// Number of children of a branch: one per nibble.
const CHILDREN: u32 = 16;

/// Bytes of the bitmap that marks a branch's children.
const BITMAP_BYTES: usize = 2;

/// Shift that leaves the two-bit kind of a header byte.
const KIND_SHIFT: u8 = 6;

/// Header kind of a leaf with an inline value.
const LEAF: u8 = 1;

/// Header kind of a branch without a value.
const BRANCH: u8 = 2;

/// Header kind of a branch with an inline value.
const BRANCH_WITH_VALUE: u8 = 3;

/// Bits of the two-bit header kinds.
const KIND_BITS: u8 = 2;

/// Bits of the header prefix of a leaf with a hashed value.
const HASHED_LEAF_BITS: u8 = 3;

/// Mask of the header prefix of a leaf with a hashed value.
const HASHED_LEAF_MASK: u8 = 0xE0;

/// Header prefix of a leaf with a hashed value.
const HASHED_LEAF: u8 = 0x20;

/// Bits of the header prefix of a branch with a hashed value.
const HASHED_BRANCH_BITS: u8 = 4;

/// Mask of the header prefix of a branch with a hashed value.
const HASHED_BRANCH_MASK: u8 = 0xF0;

/// Header prefix of a branch with a hashed value.
const HASHED_BRANCH: u8 = 0x10;

/// The value of a leaf or branch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValuePlan<'bytes> {
    /// The value itself.
    Inline(&'bytes [u8]),
    /// The hash of the value, stored in another proof node.
    Node(&'bytes [u8; HASH_BYTES]),
}

/// A reference to a child node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeHandle<'bytes> {
    /// The hash of the child, stored in another proof node.
    Hash(&'bytes [u8; HASH_BYTES]),
    /// The child's encoding, shorter than a hash.
    Inline(&'bytes [u8]),
}

/// The children of a branch: the bitmap that marks them and their encoded handles, which
/// [`decode`] has read once in full.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Children<'bytes> {
    /// Bit `n` marks a child at nibble `n`.
    bitmap: u16,
    /// The handles of the marked children, in nibble order.
    encoded: &'bytes [u8],
}

/// One decoded trie node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node<'bytes> {
    /// The empty trie.
    Empty,
    /// A leaf: the rest of its key and its value.
    Leaf {
        /// Partial key.
        partial: Nibbles<'bytes>,
        /// Value.
        value: ValuePlan<'bytes>,
    },
    /// A branch: the shared part of its children's keys, an optional value and its children.
    NibbledBranch {
        /// Partial key.
        partial: Nibbles<'bytes>,
        /// Value, when the branch holds one.
        value: Option<ValuePlan<'bytes>>,
        /// Children.
        children: Children<'bytes>,
    },
}

/// What a node header announces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Header {
    /// The empty trie.
    Empty,
    /// A leaf.
    Leaf {
        /// Partial-key nibbles.
        nibble_count: usize,
        /// Where the value is.
        storage: Storage,
    },
    /// A branch.
    Branch {
        /// Partial-key nibbles.
        nibble_count: usize,
        /// Where the value is, when there is one.
        storage: Option<Storage>,
    },
}

/// How a node stores its value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Storage {
    /// In the node.
    Inline,
    /// By hash.
    Hashed,
}

impl<'bytes> Children<'bytes> {
    // laws: unverified -- decodes compact integer via foreign bittensor_scale function
    /// Returns the child at `nibble`, or `None` when the branch has none there.
    pub fn child(&self, nibble: u8) -> Result<Option<NodeHandle<'bytes>>, TrieError> {
        let target = u32::from(nibble);
        if target >= CHILDREN {
            return Err(TrieError::Malformed);
        }
        if !marked(self.bitmap, target) {
            return Ok(None);
        }
        let preceding = (self.bitmap & 1_u16.wrapping_shl(target).saturating_sub(1)).count_ones();
        let mut rest = self.encoded;
        for _ in 0..preceding {
            (_, rest) = decode_node_handle(rest)?;
        }
        let (handle, _) = decode_node_handle(rest)?;
        Ok(Some(handle))
    }
}

// laws: unverified -- splits input byte slice prefix via core::slice::split_first
/// Decodes a node. Partial keys, inline values and hashes borrow `encoded`.
// reason: saves 16 bytes of peak stack on `bt_metadata_storage_proof_verify` by
// keeping node-decoding locals off `proof_nodes_dyn`'s frame during `lookup_from` on Cortex-M33.
#[inline(never)]
pub fn decode(encoded: &[u8]) -> Result<Node<'_>, TrieError> {
    let (header, rest) = decode_header(encoded)?;
    let (node, rest) = match header {
        Header::Empty => (Node::Empty, rest),
        Header::Leaf { nibble_count, storage } => {
            let (partial, rest) = decode_partial(rest, nibble_count)?;
            let (value, rest) = decode_value(rest, storage)?;
            (Node::Leaf { partial, value }, rest)
        }
        Header::Branch { nibble_count, storage } => decode_branch(rest, nibble_count, storage)?,
    };
    if !rest.is_empty() {
        return Err(TrieError::Malformed);
    }
    Ok(node)
}

// laws: unverified -- hashes bytes via foreign bittensor_crypto BLAKE2b-256 function
/// Returns the hash that references `encoded`.
pub fn hash(encoded: &[u8]) -> [u8; HASH_BYTES] {
    let mut output = [0_u8; HASH_BYTES];
    hash_into(encoded, &mut output);
    output
}

/// Writes the hash that references `encoded` into `output`.
pub(crate) fn hash_into(encoded: &[u8], output: &mut [u8; HASH_BYTES]) {
    hash::blake2_256_public(encoded, output);
}

/// Returns whether `bitmap` marks a child at `index`.
fn marked(bitmap: u16, index: u32) -> bool {
    bitmap.checked_shr(index).is_some_and(|bits| bits & 1 == 1)
}

/// Decodes the partial key, bitmap, value and children of a branch.
fn decode_branch(
    input: &[u8],
    nibble_count: usize,
    storage: Option<Storage>,
) -> Result<(Node<'_>, &[u8]), TrieError> {
    let (partial, rest) = decode_partial(input, nibble_count)?;
    let (bitmap, rest) = rest.split_first_chunk::<BITMAP_BYTES>().ok_or(TrieError::Malformed)?;
    let bitmap = u16::from_le_bytes(*bitmap);
    if bitmap == 0 {
        return Err(TrieError::Malformed);
    }
    let (value, encoded) = match storage {
        None => (None, rest),
        Some(storage) => {
            let (value, after) = decode_value(rest, storage)?;
            (Some(value), after)
        }
    };
    let mut unread = encoded;
    for _ in 0..bitmap.count_ones() {
        let (_, after) = decode_node_handle(unread)?;
        unread = after;
    }
    let children_len = wire::consumed(encoded, unread);
    let (children, after_children) = take(encoded, children_len)?;
    let children = Children { bitmap, encoded: children };
    Ok((Node::NibbledBranch { partial, value, children }, after_children))
}

/// Decodes a node header.
fn decode_header(input: &[u8]) -> Result<(Header, &[u8]), TrieError> {
    let (&first, rest) = input.split_first().ok_or(TrieError::Malformed)?;
    if first == 0 {
        return Ok((Header::Empty, rest));
    }
    match first.checked_shr(u32::from(KIND_SHIFT)).ok_or(TrieError::Malformed)? {
        LEAF => {
            let (nibble_count, rest) = decode_size(rest, first, KIND_BITS)?;
            Ok((Header::Leaf { nibble_count, storage: Storage::Inline }, rest))
        }
        BRANCH => {
            let (nibble_count, rest) = decode_size(rest, first, KIND_BITS)?;
            Ok((Header::Branch { nibble_count, storage: None }, rest))
        }
        BRANCH_WITH_VALUE => {
            let (nibble_count, rest) = decode_size(rest, first, KIND_BITS)?;
            Ok((Header::Branch { nibble_count, storage: Some(Storage::Inline) }, rest))
        }
        _ if first & HASHED_LEAF_MASK == HASHED_LEAF => {
            let (nibble_count, rest) = decode_size(rest, first, HASHED_LEAF_BITS)?;
            Ok((Header::Leaf { nibble_count, storage: Storage::Hashed }, rest))
        }
        _ if first & HASHED_BRANCH_MASK == HASHED_BRANCH => {
            let (nibble_count, rest) = decode_size(rest, first, HASHED_BRANCH_BITS)?;
            Ok((Header::Branch { nibble_count, storage: Some(Storage::Hashed) }, rest))
        }
        _ => Err(TrieError::Malformed),
    }
}

/// Decodes a nibble count whose first bits share the header byte `first` with a prefix of
/// `prefix_bits` bits; a count that fills those bits continues in the bytes that follow.
fn decode_size(input: &[u8], first: u8, prefix_bits: u8) -> Result<(usize, &[u8]), TrieError> {
    let maximum = u8::MAX.checked_shr(u32::from(prefix_bits)).ok_or(TrieError::Malformed)?;
    let in_header = first & maximum;
    if in_header < maximum {
        return Ok((usize::from(in_header), input));
    }
    let mut result = usize::from(maximum);
    let mut rest = input;
    // Bound: consumes 1 byte from `rest` per pass until a byte < 255 or end of `rest`.
    loop {
        let (&next, after) = rest.split_first().ok_or(TrieError::Malformed)?;
        rest = after;
        result = result.checked_add(usize::from(next)).ok_or(TrieError::Overflow)?;
        if next < u8::MAX {
            return Ok((result, rest));
        }
    }
}

/// Decodes a partial key of `nibble_count` nibbles.
fn decode_partial(input: &[u8], nibble_count: usize) -> Result<(Nibbles<'_>, &[u8]), TrieError> {
    let (encoded, rest) = take(input, nibble::byte_count(nibble_count))?;
    Ok((Nibbles::partial(encoded, nibble_count)?, rest))
}

/// Decodes a value stored as `storage` says.
fn decode_value(input: &[u8], storage: Storage) -> Result<(ValuePlan<'_>, &[u8]), TrieError> {
    match storage {
        Storage::Hashed => {
            let (hash, rest) = take_hash(input)?;
            Ok((ValuePlan::Node(hash), rest))
        }
        Storage::Inline => {
            let (length, rest) = compact_length(input)?;
            if length > MAX_INLINE_VALUE_BYTES {
                return Err(TrieError::Malformed);
            }
            let (value, rest) = take(rest, length)?;
            Ok((ValuePlan::Inline(value), rest))
        }
    }
}

/// Decodes a child reference: a hash when it is hash-sized, otherwise the child itself.
fn decode_node_handle(input: &[u8]) -> Result<(NodeHandle<'_>, &[u8]), TrieError> {
    let (length, rest) = compact_length(input)?;
    if length == 0 || length > HASH_BYTES {
        return Err(TrieError::Malformed);
    }
    if length == HASH_BYTES {
        let (hash, rest) = take_hash(rest)?;
        return Ok((NodeHandle::Hash(hash), rest));
    }
    let (encoded, rest) = take(rest, length)?;
    Ok((NodeHandle::Inline(encoded), rest))
}

/// Decodes a compact `u32` length; the codec's reason is dropped because every failure is a
/// malformed node.
fn compact_length(input: &[u8]) -> Result<(usize, &[u8]), TrieError> {
    let Ok((length, rest)) = compact::decode::<u32>(input) else {
        return Err(TrieError::Malformed);
    };
    let Ok(length) = usize::try_from(length) else { return Err(TrieError::Malformed) };
    Ok((length, rest))
}

/// Splits `count` bytes off the front of `input`.
fn take(input: &[u8], count: usize) -> Result<(&[u8], &[u8]), TrieError> {
    input.split_at_checked(count).ok_or(TrieError::Malformed)
}

/// Splits a hash off the front of `input`.
fn take_hash(input: &[u8]) -> Result<(&[u8; HASH_BYTES], &[u8]), TrieError> {
    let (hash, rest) = input.split_first_chunk::<HASH_BYTES>().ok_or(TrieError::Malformed)?;
    Ok((hash, rest))
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use super::*;

    /// Returns `prefix` followed by `count` copies of `byte`.
    fn with_run(prefix: &[u8], byte: u8, count: usize) -> Vec<u8> {
        let mut output = Vec::from(prefix);
        output.resize(prefix.len().checked_add(count).unwrap(), byte);
        output
    }

    #[test]
    fn layout_v1_decodes_leaves_and_nibbled_branches() {
        let leaf_encoding = [0x42_u8, 0xAB, 0x04, b'x'];
        let Node::Leaf { partial, value } = decode(&leaf_encoding).unwrap() else { panic!() };
        assert_eq!(partial.len(), 2);
        assert_eq!(partial.at(0), Ok(10));
        assert_eq!(value, ValuePlan::Inline(b"x"));

        let mut branch_encoding = Vec::from([0x80_u8, 0x01, 0x00, 0x10]);
        branch_encoding.extend_from_slice(&leaf_encoding);
        let Node::NibbledBranch { partial: _, value: branch_value, children } =
            decode(&branch_encoding).unwrap()
        else {
            panic!()
        };
        assert_eq!(branch_value, None);
        assert_eq!(children.child(0), Ok(Some(NodeHandle::Inline(&leaf_encoding))));
        for nibble in 1..16 {
            assert_eq!(children.child(nibble), Ok(None));
        }
        assert_eq!(children.child(16), Err(TrieError::Malformed));
    }

    #[test]
    fn layout_v1_decodes_hashed_values_and_child_references() {
        let expected_hash = [0xA5_u8; 32];
        let leaf_encoding = with_run(&[0x20], 0xA5, 32);
        let Node::Leaf { partial: _, value: leaf_value } = decode(&leaf_encoding).unwrap() else {
            panic!()
        };
        assert_eq!(leaf_value, ValuePlan::Node(&expected_hash));

        let branch_encoding = with_run(&[0xC1, 0x0A, 0x02, 0x00, 0x04, b'v', 0x80], 0xA5, 32);
        let Node::NibbledBranch { partial: _, value: branch_value, children } =
            decode(&branch_encoding).unwrap()
        else {
            panic!()
        };
        assert_eq!(branch_value, Some(ValuePlan::Inline(b"v")));
        assert_eq!(children.child(1), Ok(Some(NodeHandle::Hash(&expected_hash))));
    }

    #[test]
    fn layout_v1_enforces_the_hashed_value_threshold() {
        let inline_32 = with_run(&[0x40, 0x80], 0xA5, 32);
        let Node::Leaf { partial: _, value: ValuePlan::Inline(value) } =
            decode(&inline_32).unwrap()
        else {
            panic!()
        };
        assert_eq!(value.len(), 32);
        let inline_33 = with_run(&[0x40, 0x84], 0xA5, 33);
        assert_eq!(decode(&inline_33), Err(TrieError::Malformed));
    }

    #[test]
    fn layout_v1_node_structure_fails_closed() {
        let malformed: [&[u8]; 7] = [
            &[],
            &[0x01],
            &[0x80, 0, 0],
            &[0x41, 0xF1, 0],
            &[0x40, 0x04, b'x', 0],
            &[0x00, 0x00],
            &[0x80, 0x01, 0x00, 0x10, 0x42, 0xAB, 0x04, b'x', 0],
        ];
        for encoded in malformed {
            assert_eq!(decode(encoded), Err(TrieError::Malformed));
        }
    }

    #[test]
    fn representative_layout_v1_proof_node_rejects_every_truncation() {
        let encoded = with_run(&[0xC1, 0x0A, 0x02, 0x00, 0x04, b'v', 0x80], 0xA5, 32);
        let _: Node<'_> = decode(&encoded).unwrap();
        for length in 0..encoded.len() {
            assert_eq!(decode(&encoded[..length]), Err(TrieError::Malformed));
        }
    }

    #[test]
    fn layout_v1_extended_nibble_counts_accumulate_every_size_byte() {
        assert_eq!(decode_size(&[255, 7], 0x7F, 2), Ok((325, &[][..])));
        assert_eq!(decode_size(&[255, 255, 7], 0x7F, 2), Ok((580, &[][..])));
    }

    #[test]
    fn layout_v1_partial_keys_preserve_upstream_sizes_beyond_u16() {
        for nibbles in [65_535_usize, 65_536] {
            let header_len = 258_usize;
            let partial_len = nibble::byte_count(nibbles);
            let mut encoded = with_run(&[0x7F], 0xFF, 256);
            let last = nibbles - 62 - 256 * 255 - 1;
            encoded.push(u8::try_from(last).unwrap());
            encoded.resize(header_len + partial_len + 1, 0);
            let Node::Leaf { partial, value } = decode(&encoded).unwrap() else { panic!() };
            assert_eq!(partial.len(), nibbles);
            assert_eq!(value, ValuePlan::Inline(&[]));
            assert_eq!(partial.bytes(), &encoded[header_len..header_len + partial_len]);
            assert_eq!(decode(&encoded[..encoded.len() - 1]), Err(TrieError::Malformed));
            if nibbles % 2 != 0 {
                encoded[header_len] = 0x10;
                assert_eq!(decode(&encoded), Err(TrieError::Malformed));
            }
        }
    }

    #[test]
    fn empty_trie_root_matches_blake2_256_of_empty_node_and_zero_handle_is_rejected() {
        assert_eq!(EMPTY_TRIE_ROOT, hash(&[0x00]));
        assert_eq!(decode_node_handle(&[0x00]), Err(TrieError::Malformed));
        // Branch with 1 marked child whose handle has compact length 0.
        assert_eq!(decode(&[0x80, 0x01, 0x00, 0x00]), Err(TrieError::Malformed));
    }
}
