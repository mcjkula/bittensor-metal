//! Aligned caller buffers, slot arenas, and signers shared by reached-check admission tests.

use core::ptr::{self, NonNull};

use bittensor_c::crypto::account_ids::AccountId32;
use bittensor_c::crypto::ed25519::Ed25519Signature;
use bittensor_c::slice::{MutSlice, Scratch, Slice};
use bittensor_crypto::ed25519;
use vectors::table::Row;

use crate::support::{self, Block};

/// Bytes kept after a bound handle's workspace so any overlapped argument stays in bounds.
pub(crate) const HEADROOM: usize = 4_096;

/// Number of `u64` words in one [`Block`].
const BLOCK_WORDS: usize = support::BLOCK / size_of::<u64>();

/// One 64-byte-aligned backing with a fixed heap address for the lifetime of a test.
#[derive(Debug)]
pub(crate) struct Room {
    /// The blocks of the backing.
    blocks: Vec<Block>,
    /// Logical byte length of the region.
    len: usize,
}

/// A contiguous array of 64-byte-aligned slots of equal stride, initialized with [`MARKER`].
#[derive(Debug)]
pub(crate) struct Slots {
    /// The backing blocks.
    blocks: Vec<Block>,
    /// Bytes per slot, a multiple of [`BLOCK`].
    stride: usize,
    /// Number of slots.
    count: usize,
}

/// The three signature schemes accepted by the signing and Shield C exports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Scheme {
    /// Ed25519.
    Ed25519,
    /// Sr25519.
    Sr25519,
    /// Recoverable secp256k1 ECDSA.
    Ecdsa,
}

/// A deterministic Ed25519 signer for live admission frames.
pub(crate) struct Ed25519Signer {
    /// Deterministic seed.
    seed: ed25519::Seed,
}

/// Owned trie proof nodes parsed from a vector table row.
#[derive(Debug)]
pub(crate) struct NodeList {
    /// Owned bytes of each proof node.
    nodes: Vec<Vec<u8>>,
}

/// Snapshots `block_count` aligned [`Block`]s starting at `base` as `u64` words without creating a
/// shared reference over the allocation.
///
/// # Safety
///
/// `base` must point to `block_count` initialized, 64-byte-aligned [`Block`]s.
unsafe fn snapshot_words(base: *const Block, block_count: usize) -> Vec<u64> {
    let words = base.cast::<u64>();
    let total = block_count.checked_mul(BLOCK_WORDS).unwrap();
    let mut copy = Vec::with_capacity(total);
    for index in 0..total {
        let word = words.wrapping_add(index);
        // SAFETY: `index < total`, and `base` points to `block_count` initialized 64-byte blocks.
        let value = unsafe { word.read() };
        copy.push(value);
    }
    copy
}

/// Asserts that `block_count` blocks at `base` still match `before`, comparing one `u64` at a time
/// without allocating or creating a shared reference over the allocation.
///
/// # Safety
///
/// `base` must point to `block_count` initialized, 64-byte-aligned [`Block`]s.
#[track_caller]
unsafe fn assert_words_unchanged(
    base: *const Block,
    block_count: usize,
    before: &[u64],
    label: &str,
    context: &str,
) {
    let words = base.cast::<u64>();
    let total = block_count.checked_mul(BLOCK_WORDS).unwrap();
    assert_eq!(before.len(), total);
    for (index, &expected) in before.iter().enumerate() {
        let word = words.wrapping_add(index);
        // SAFETY: `index < total`, and `base` points to `block_count` initialized 64-byte blocks.
        let actual = unsafe { word.read() };
        assert_eq!(actual, expected, "{label} modified at word {index} during {context}");
    }
}

impl Room {
    /// Allocates a backing of at least `capacity` bytes filled with `byte` and logical length `len`.
    pub(crate) fn with_capacity(len: usize, capacity: usize, byte: u8) -> Self {
        let total = len.max(capacity).max(support::BLOCK);
        let blocks = vec![Block { bytes: [byte; support::BLOCK] }; total.div_ceil(support::BLOCK)];
        Self { blocks, len }
    }

    /// Allocates a backing for an address-bound handle workspace with [`HEADROOM`] bytes after it.
    pub(crate) fn bound_workspace(workspace_len: usize) -> Self {
        let capacity = workspace_len.checked_add(HEADROOM).unwrap();
        Self::with_capacity(workspace_len, capacity, 0)
    }

    /// Allocates a backing holding a copy of `bytes`.
    pub(crate) fn copy_of(bytes: &[u8]) -> Self {
        let room = Self::with_capacity(bytes.len(), bytes.len(), 0);
        room.copy_from(bytes);
        room
    }

    /// The first byte of the backing, keeping raw heap provenance without creating a shared slice.
    pub(crate) const fn start(&self) -> *mut u8 {
        self.blocks.as_ptr().cast_mut().cast()
    }

    /// The backing as a non-null pointer to `T`.
    pub(crate) fn handle<T>(&self) -> Option<NonNull<T>> {
        NonNull::new(self.start().cast())
    }

    /// The logical bytes as a read-only [`Slice`].
    pub(crate) const fn slice(&self) -> Slice {
        Slice { ptr: self.start().cast_const(), len: self.len }
    }

    /// The logical bytes as a writable [`MutSlice`].
    pub(crate) const fn mut_slice(&self) -> MutSlice {
        MutSlice { ptr: self.start(), len: self.len }
    }

    /// The logical bytes as a writable [`Scratch`].
    pub(crate) const fn scratch(&self) -> Scratch {
        Scratch { ptr: self.start(), len: self.len }
    }

    /// Copies `bytes` to the start of the backing.
    pub(crate) fn copy_from(&self, bytes: &[u8]) {
        assert!(bytes.len() <= self.blocks.len().checked_mul(support::BLOCK).unwrap());
        // SAFETY: `bytes` fits within this backing and is disjoint from the heap allocation.
        unsafe { ptr::copy_nonoverlapping(bytes.as_ptr(), self.start(), bytes.len()) };
    }

    /// Snapshots every word of the backing without creating a shared reference over the allocation.
    pub(crate) fn snapshot(&self) -> Vec<u64> {
        // SAFETY: `self.blocks` holds `self.blocks.len()` initialized 64-byte-aligned blocks.
        unsafe { snapshot_words(self.blocks.as_ptr(), self.blocks.len()) }
    }

    /// Asserts that every word of this backing matches `before`.
    #[track_caller]
    pub(crate) fn assert_unchanged(&self, before: &[u64], context: &str) {
        // SAFETY: `self.blocks` holds `self.blocks.len()` initialized 64-byte-aligned blocks.
        unsafe {
            assert_words_unchanged(
                self.blocks.as_ptr(),
                self.blocks.len(),
                before,
                "bound workspace",
                context,
            );
        }
    }
}

impl Slots {
    /// Allocates `count` slots, each at least `min_stride` bytes and filled with [`MARKER`].
    pub(crate) fn new(count: usize, min_stride: usize) -> Self {
        let stride = min_stride.max(support::BLOCK).next_multiple_of(support::BLOCK);
        let blocks_per_slot = stride / support::BLOCK;
        let total = count.checked_mul(blocks_per_slot).unwrap();
        let blocks = vec![Block { bytes: [support::MARKER; support::BLOCK] }; total];
        Self { blocks, stride, count }
    }

    /// Returns the raw start pointer of `slot`.
    pub(crate) fn ptr(&self, slot: usize) -> *mut u8 {
        assert!(slot < self.count);
        let offset = slot.checked_mul(self.stride).unwrap();
        self.blocks.as_ptr().cast_mut().cast::<u8>().wrapping_add(offset)
    }

    /// Returns the start pointer of `slot` as `Option<NonNull<T>>`.
    pub(crate) fn at<T>(&self, slot: usize) -> Option<NonNull<T>> {
        NonNull::new(self.ptr(slot).cast())
    }

    /// Copies `bytes` into the start of `slot`.
    pub(crate) fn put_bytes(&self, slot: usize, bytes: &[u8]) {
        assert!(bytes.len() <= self.stride);
        // SAFETY: `slot` fits `bytes` and is disjoint from the source slice.
        unsafe { ptr::copy_nonoverlapping(bytes.as_ptr(), self.ptr(slot), bytes.len()) };
    }

    /// Writes `value` at the start of `slot`.
    pub(crate) fn put_value<T>(&self, slot: usize, value: T) {
        assert!(size_of::<T>() <= self.stride);
        assert!(align_of::<T>() <= support::BLOCK);
        // SAFETY: `slot` is aligned to `BLOCK` and holds at least `size_of::<T>()` bytes.
        unsafe { self.ptr(slot).cast::<T>().write(value) };
    }

    /// Writes `values` contiguously at the start of `slot`.
    pub(crate) fn put_slice<T: Copy>(&self, slot: usize, values: &[T]) {
        let bytes = size_of_val(values);
        assert!(bytes <= self.stride);
        assert!(align_of::<T>() <= support::BLOCK);
        // SAFETY: `slot` is aligned to `BLOCK`, fits `values`, and is disjoint from `values`.
        unsafe { ptr::copy_nonoverlapping(values.as_ptr(), self.ptr(slot).cast(), values.len()) };
    }

    /// Reads a `Copy` value of type `T` from the start of `slot`.
    pub(crate) fn read_value<T: Copy>(&self, slot: usize) -> T {
        assert!(size_of::<T>() <= self.stride);
        assert!(align_of::<T>() <= support::BLOCK);
        // SAFETY: `slot` is aligned to `BLOCK` and holds an initialized `T`.
        unsafe { self.ptr(slot).cast::<T>().read() }
    }

    /// Fills every byte of `slot` with `byte`.
    pub(crate) fn fill_slot(&self, slot: usize, byte: u8) {
        // SAFETY: `slot` lies inside the allocation for `self.stride` bytes.
        unsafe { self.ptr(slot).write_bytes(byte, self.stride) };
    }

    /// Snapshots every word in the arena without creating a shared reference over the allocation.
    pub(crate) fn snapshot(&self) -> Vec<u64> {
        // SAFETY: `self.blocks` holds `self.blocks.len()` initialized 64-byte-aligned blocks.
        unsafe { snapshot_words(self.blocks.as_ptr(), self.blocks.len()) }
    }

    /// Asserts that every slot matches `before`.
    #[track_caller]
    pub(crate) fn assert_unchanged(&self, before: &[u64], context: &str) {
        // SAFETY: `self.blocks` holds `self.blocks.len()` initialized 64-byte-aligned blocks.
        unsafe {
            assert_words_unchanged(
                self.blocks.as_ptr(),
                self.blocks.len(),
                before,
                "slot memory",
                context,
            );
        }
    }
}

impl Ed25519Signer {
    /// Builds a deterministic Ed25519 signer from `secret_byte`.
    pub(crate) fn from_byte(secret_byte: u8) -> Self {
        let mut seed = ed25519::Seed::ZERO;
        seed.fill(&[secret_byte; 32]);
        Self { seed }
    }

    /// Returns the Substrate `AccountId32` of this signer.
    pub(crate) fn account(&self) -> AccountId32 {
        AccountId32 { bytes: self.seed.public_key().bytes }
    }

    /// Signs `message` with Ed25519.
    pub(crate) fn sign(&self, message: &[u8]) -> Ed25519Signature {
        Ed25519Signature { bytes: self.seed.sign(message).unwrap().bytes }
    }
}

impl NodeList {
    /// Parses the hex list cell `name` of `row` into owned proof nodes.
    pub(crate) fn from_row(row: &Row, name: &str) -> Self {
        let mut nodes = Vec::new();
        for item in row.get(name).unwrap().items() {
            let mut bytes = vec![0_u8; item.byte_len()];
            item.parse_bytes_into(&mut bytes).unwrap();
            nodes.push(bytes);
        }
        Self { nodes }
    }

    /// Builds [`Slice`] descriptors pointing at each owned node.
    pub(crate) fn descriptors(&self) -> Vec<Slice> {
        self.nodes.iter().map(|node| Slice { ptr: node.as_ptr(), len: node.len() }).collect()
    }
}
