//! BLAKE3, unkeyed, with the 32-byte root output.

use core::fmt;

use bittensor_timing::DataIndependentTiming;
use zeroize::{Zeroize, Zeroizing};

use crate::hash::block;
use crate::{cast, wipe};

/// Bytes of the digest.
pub const DIGEST_BYTES: usize = 32;

/// Bytes of a chunk, the leaf of the tree.
pub const CHUNK_BYTES: usize = 1024;

/// Bytes of a block, the input of one compression.
const BLOCK_BYTES: usize = 64;

/// Blocks in one full chunk.
const BLOCKS_PER_CHUNK: usize = CHUNK_BYTES / BLOCK_BYTES;

/// Words of a block, and of the compression state.
const WORDS: usize = block::WRAPPED_WORDS;

/// Words of a chaining value.
const CHAINING_WORDS: usize = 8;

/// Bytes of one word.
const WORD_BYTES: usize = size_of::<u32>();

/// The binary logarithm of [`CHUNK_BYTES`]: the levels of the tree that one chunk spans.
const CHUNK_LEVELS: usize = 10;

/// Bits of an input length on this target.
const LENGTH_BITS: usize = cast::widen_u32_to_usize(usize::BITS);

/// Chaining values a one-shot hash stacks: one per level above the chunks of the longest input.
const MAX_ONE_SHOT_LEVELS: usize = LENGTH_BITS - CHUNK_LEVELS;

/// Chaining values a streaming state stacks: one per level above the chunks of 2^64 bytes.
const MAX_STREAM_LEVELS: usize = cast::widen_u32_to_usize(u64::BITS) - CHUNK_LEVELS;

/// Flag of the first block of a chunk.
const CHUNK_START: u32 = 1;

/// Flag of the last block of a chunk.
const CHUNK_END: u32 = 2;

/// Flag of a parent node.
const PARENT: u32 = 4;

/// Flag of the root node.
const ROOT: u32 = 8;

/// No flag.
const NO_FLAGS: u32 = 0;

/// Words of the state that one G mixes.
const MIX_WORDS: usize = 4;

/// Message words that one G takes.
const MIX_MESSAGE_WORDS: usize = 2;

/// The rotations of the mixing function G.
const MIX_ROTATIONS: [u32; MIX_WORDS] = [16, 12, 8, 7];

/// Number of chunks hashed in parallel in the 4-way SIMD-friendly path on 64-bit targets.
const PARALLEL_CHUNKS: usize = 4;

/// The initialization vector, which is that of SHA-256.
const IV: [u32; CHAINING_WORDS] = [
    0x6A09_E667,
    0xBB67_AE85,
    0x3C6E_F372,
    0xA54F_F53A,
    0x510E_527F,
    0x9B05_688C,
    0x1F83_D9AB,
    0x5BE0_CD19,
];

/// Whether compression wipes its temporary block, node, and working state before returning.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Scrub {
    /// Wipe temporary buffers for secret input.
    Wipe,
    /// Leave temporary buffers unwiped for public input.
    Keep,
}

/// Incremental accumulator for the single active 1024-byte chunk, holding one 64-byte block buffer.
struct ChunkHasher {
    /// Current chaining value within this chunk.
    chaining: [u32; CHAINING_WORDS],
    /// 0-based index of this chunk in the message.
    chunk_counter: u64,
    /// Pending bytes of the current 64-byte block.
    block: [u8; BLOCK_BYTES],
    /// Number of valid bytes in `block`, in `0..=BLOCK_BYTES`.
    block_len: u8,
    /// Number of 64-byte blocks already compressed into `chaining`, in `0..BLOCKS_PER_CHUNK`.
    blocks_compressed: u8,
}

impl ChunkHasher {
    /// Empty chunk 0 accumulator.
    const EMPTY: Self = Self {
        chaining: IV,
        chunk_counter: 0,
        block: [0; BLOCK_BYTES],
        block_len: 0,
        blocks_compressed: 0,
    };

    /// Constructs a fresh chunk accumulator for `chunk_counter`.
    const fn new(chunk_counter: u64) -> Self {
        Self {
            chaining: IV,
            chunk_counter,
            block: [0; BLOCK_BYTES],
            block_len: 0,
            blocks_compressed: 0,
        }
    }

    /// Total bytes currently absorbed into this chunk.
    fn len(&self) -> usize {
        usize::from(self.blocks_compressed)
            .wrapping_mul(BLOCK_BYTES)
            .wrapping_add(usize::from(self.block_len))
    }

    /// Domain flag for the next block compressed in this chunk.
    const fn start_flag(&self) -> u32 {
        if self.blocks_compressed == 0 { CHUNK_START } else { NO_FLAGS }
    }

    /// Absorbs `input` (at most `CHUNK_BYTES - self.len()` bytes) into this chunk.
    fn update(&mut self, mut input: &[u8], scrub: Scrub) {
        // Bound: each pass consumes at least one byte from `input` into the active block until `input` is empty.
        while !input.is_empty() {
            if usize::from(self.block_len) == BLOCK_BYTES {
                let mut block_words = words(&self.block);
                self.chaining = compress(
                    &self.chaining,
                    &block_words,
                    self.chunk_counter,
                    cast::truncate_usize_to_u32(BLOCK_BYTES),
                    self.start_flag(),
                    scrub,
                );
                if scrub == Scrub::Wipe {
                    wipe::u32s(&mut block_words);
                }
                self.blocks_compressed = self.blocks_compressed.wrapping_add(1);
                self.block_len = 0;
            }
            let filled = usize::from(self.block_len);
            let want = BLOCK_BYTES.saturating_sub(filled);
            let take = want.min(input.len());
            let Some((head, tail)) = input.split_at_checked(take) else { return };
            if let Some(target) = self.block.get_mut(filled..filled.saturating_add(take)) {
                // reason: `target` and `head` both have length `take`.
                for (slot, byte) in target.iter_mut().zip(head) {
                    *slot = *byte;
                }
            }
            self.block_len = self.block_len.wrapping_add(low_byte_len(take));
            input = tail;
        }
    }

    /// Produces the final [`Node`] representing this chunk.
    fn output(&self, scrub: Scrub) -> Node {
        let mut padded = self.block;
        for byte in padded.iter_mut().skip(usize::from(self.block_len)) {
            *byte = 0;
        }
        let block = words(&padded);
        if scrub == Scrub::Wipe {
            wipe::bytes(&mut padded);
        }
        Node {
            chaining: self.chaining,
            block,
            counter: self.chunk_counter,
            block_len: u32::from(self.block_len),
            flags: self.start_flag() | CHUNK_END,
        }
    }
}

impl Zeroize for ChunkHasher {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::u32s(&mut self.chaining);
        self.chunk_counter.zeroize();
        wipe::bytes(&mut self.block);
        self.block_len.zeroize();
        self.blocks_compressed.zeroize();
    }
}

/// The BLAKE3 state of a message whose length fits a `u64`; `finalize` wipes it.
pub struct Blake3 {
    /// Incremental accumulator for the current chunk (64-byte block buffer).
    chunk: ChunkHasher,
    /// The chaining values of the completed subtrees.
    stack: ChainStack<[[u32; CHAINING_WORDS]; MAX_STREAM_LEVELS]>,
}

/// The chaining values of completed subtrees, largest first, in `values` of any depth.
struct ChainStack<V: ?Sized> {
    /// Number of chaining values.
    len: usize,
    /// The chaining values; those at `len` and above hold none.
    values: V,
}

/// A node of the tree before its last compression, which yields either its chaining value or
/// the root output.
struct Node {
    /// The input chaining value.
    chaining: [u32; CHAINING_WORDS],
    /// The block, as words.
    block: [u32; WORDS],
    /// The chunk counter.
    counter: u64,
    /// Bytes of input in the block.
    block_len: u32,
    /// The domain flags.
    flags: u32,
}

impl Blake3 {
    /// The hash of no input yet.
    pub const EMPTY: Self = Self { chunk: ChunkHasher::EMPTY, stack: ChainStack::EMPTY };

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Writes the root hash of public input without changing processor timing mode or wiping.
    pub fn finalize_public(&self, digest: &mut [u8; DIGEST_BYTES]) {
        self.finalize_raw(digest, Scrub::Keep);
    }

    /// Absorbs `input`; nothing of it is kept borrowed.
    // reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
    // of the timing mode.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    pub fn update(&mut self, input: &[u8]) {
        let _timing_guard = DataIndependentTiming::enable();
        self.update_core(input, Scrub::Wipe);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Absorbs public `input` without changing processor timing mode.
    pub fn update_public(&mut self, input: &[u8]) {
        self.update_core(input, Scrub::Keep);
    }

    /// Writes the root hash and wipes the state.
    // reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
    // of the timing mode.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    pub fn finalize(&mut self, digest: &mut [u8; DIGEST_BYTES]) {
        let _timing_guard = DataIndependentTiming::enable();
        self.finalize_raw(digest, Scrub::Wipe);
        self.zeroize();
    }

    /// Core streaming absorption shared by secret and public entrypoints.
    fn update_core(&mut self, mut input: &[u8], scrub: Scrub) {
        let stack: &mut ChainStack<[[u32; CHAINING_WORDS]]> = &mut self.stack;
        // Bound: each pass consumes at least one byte from `input` into a chunk until `input` is empty.
        while !input.is_empty() {
            if self.chunk.len() == CHUNK_BYTES {
                let mut node = self.chunk.output(scrub);
                let mut cv = node.chaining_value(scrub);
                let next_counter = self.chunk.chunk_counter.wrapping_add(1);
                stack.push_cv(cv, next_counter, scrub);
                if scrub == Scrub::Wipe {
                    node.zeroize();
                    wipe::u32s(&mut cv);
                    self.chunk.zeroize();
                }
                self.chunk = ChunkHasher::new(next_counter);
            }
            if cfg!(target_pointer_width = "64")
                && self.chunk.len() == 0
                && input.len() > PARALLEL_CHUNKS * CHUNK_BYTES
            {
                input = absorb_parallel_chunks(stack, &mut self.chunk.chunk_counter, input, scrub);
            } else if self.chunk.len() == 0 && input.len() > CHUNK_BYTES {
                let Some((head, tail)) = input.split_at_checked(CHUNK_BYTES) else { return };
                if let Some(chunk) = head.first_chunk::<CHUNK_BYTES>() {
                    stack.push_chunk(chunk, &mut self.chunk.chunk_counter, scrub);
                }
                input = tail;
            } else {
                let want = CHUNK_BYTES.saturating_sub(self.chunk.len());
                let take = want.min(input.len());
                let Some((head, tail)) = input.split_at_checked(take) else { return };
                self.chunk.update(head, scrub);
                input = tail;
            }
        }
    }

    /// Writes the root hash without wiping `self`.
    fn finalize_raw(&self, digest: &mut [u8; DIGEST_BYTES], scrub: Scrub) {
        let stack: &ChainStack<[[u32; CHAINING_WORDS]]> = &self.stack;
        stack.root_from_node(self.chunk.output(scrub), digest, scrub);
    }
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Writes the 32-byte BLAKE3 digest of public `input` without enabling DIT or wiping state.
pub fn hash_public(input: &[u8], digest: &mut [u8; DIGEST_BYTES]) {
    hash_core(input, digest);
}

impl Default for Blake3 {
    fn default() -> Self {
        Self::EMPTY
    }
}

impl Zeroize for Blake3 {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        self.chunk.zeroize();
        self.stack.zeroize();
    }
}

impl fmt::Debug for Blake3 {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Blake3(<redacted>)")
    }
}

impl<const LEVELS: usize> ChainStack<[[u32; CHAINING_WORDS]; LEVELS]> {
    /// No subtree.
    const EMPTY: Self = Self { len: 0, values: [[0; CHAINING_WORDS]; LEVELS] };
}

// reason: one body for the stacks of every depth (GEN-10); with one copy per depth the
// Cortex-M33 metadata module link held 198,975 bytes, with one 197,923.
impl ChainStack<[[u32; CHAINING_WORDS]]> {
    /// Pushes a completed chunk chaining value whose 1-based chunk count is `total_chunks`,
    /// merging every pair of equal subtrees it completes.
    fn push_cv(&mut self, mut chaining: [u32; CHAINING_WORDS], total_chunks: u64, scrub: Scrub) {
        for _ in 0..total_chunks.trailing_zeros() {
            let Some(mut left) = self.pop() else { break };
            let mut parent = Node::parent(&left, &chaining);
            chaining = parent.chaining_value(scrub);
            if scrub == Scrub::Wipe {
                wipe::u32s(&mut left);
                parent.zeroize();
            }
        }
        if let Some(slot) = self.values.get_mut(self.len) {
            *slot = chaining;
            self.len = self.len.wrapping_add(1);
        }
        if scrub == Scrub::Wipe {
            wipe::u32s(&mut chaining);
        }
    }

    /// Adds the chunk numbered `chunk_count`, merging every pair of equal subtrees it completes.
    fn push_chunk(&mut self, chunk: &[u8; CHUNK_BYTES], chunk_count: &mut u64, scrub: Scrub) {
        let mut cv = chunk_chaining_value(chunk, *chunk_count, scrub);
        *chunk_count = chunk_count.wrapping_add(1);
        self.push_cv(cv, *chunk_count, scrub);
        if scrub == Scrub::Wipe {
            wipe::u32s(&mut cv);
        }
    }

    /// Writes the root hash of the subtrees and `last_node`.
    fn root_from_node(&self, mut node: Node, digest: &mut [u8; DIGEST_BYTES], scrub: Scrub) {
        for left in self.values.iter().take(self.len).rev() {
            let mut chaining = node.chaining_value(scrub);
            node = Node::parent(left, &chaining);
            if scrub == Scrub::Wipe {
                wipe::u32s(&mut chaining);
            }
        }
        node.root_hash(digest, scrub);
        if scrub == Scrub::Wipe {
            node.zeroize();
        }
    }

    /// Takes the newest chaining value off the stack.
    fn pop(&mut self) -> Option<[u32; CHAINING_WORDS]> {
        self.len = self.len.checked_sub(1)?;
        self.values.get(self.len).copied()
    }
}

impl<const LEVELS: usize> Zeroize for ChainStack<[[u32; CHAINING_WORDS]; LEVELS]> {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn zeroize(&mut self) {
        wipe::u32s(self.values.as_flattened_mut());
        self.len.zeroize();
    }
}

impl<V: ?Sized> fmt::Debug for ChainStack<V> {
    // laws: unverified -- writes text through a trait object for unsized state
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ChainStack(<redacted>)")
    }
}

impl Node {
    /// The node of a chunk numbered `counter`: every block of `input` but the last is compressed
    /// into the chaining value, and the last block waits.
    fn chunk(input: &[u8], counter: u64, scrub: Scrub) -> Self {
        let mut chaining = IV;
        let (blocks, last) = block::split_last::<BLOCK_BYTES>(input);
        let mut block_words = [0_u32; WORDS];
        let mut index: usize = 0;
        for full in blocks {
            let flags = if index == 0 { CHUNK_START } else { NO_FLAGS };
            load_words(full, &mut block_words);
            chaining = compress(
                &chaining,
                &block_words,
                counter,
                cast::truncate_usize_to_u32(BLOCK_BYTES),
                flags,
                scrub,
            );
            index = index.wrapping_add(1);
        }
        if scrub == Scrub::Wipe && !blocks.is_empty() {
            wipe::u32s(&mut block_words);
        }
        let mut padded = [0_u8; BLOCK_BYTES];
        // reason: the last block is at most one block long, so it bounds the copy.
        for (slot, byte) in padded.iter_mut().zip(last) {
            *slot = *byte;
        }
        let last_words = words(&padded);
        if scrub == Scrub::Wipe {
            wipe::bytes(&mut padded);
        }
        let start = if blocks.is_empty() { CHUNK_START } else { NO_FLAGS };
        Self {
            chaining,
            block: last_words,
            counter,
            block_len: cast::truncate_usize_to_u32(last.len()),
            flags: CHUNK_END | start,
        }
    }

    /// The node of a parent of two subtrees.
    const fn parent(left: &[u32; CHAINING_WORDS], right: &[u32; CHAINING_WORDS]) -> Self {
        let [l0, l1, l2, l3, l4, l5, l6, l7] = *left;
        let [r0, r1, r2, r3, r4, r5, r6, r7] = *right;
        Self {
            chaining: IV,
            block: [l0, l1, l2, l3, l4, l5, l6, l7, r0, r1, r2, r3, r4, r5, r6, r7],
            counter: 0,
            block_len: cast::truncate_usize_to_u32(BLOCK_BYTES),
            flags: PARENT,
        }
    }

    /// The chaining value the node passes to its parent.
    fn chaining_value(&self, scrub: Scrub) -> [u32; CHAINING_WORDS] {
        compress(&self.chaining, &self.block, self.counter, self.block_len, self.flags, scrub)
    }

    /// Writes the root output of the node.
    fn root_hash(&self, digest: &mut [u8; DIGEST_BYTES], scrub: Scrub) {
        let mut output =
            compress(&self.chaining, &self.block, 0, self.block_len, self.flags | ROOT, scrub);
        let (chunks, _) = digest.as_chunks_mut::<WORD_BYTES>();
        // reason: the digest holds one word per word of the output, by their types.
        for (chunk, word) in chunks.iter_mut().zip(output) {
            *chunk = word.to_le_bytes();
        }
        if scrub == Scrub::Wipe {
            wipe::u32s(&mut output);
        }
    }
}

impl Zeroize for Node {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::u32s(&mut self.chaining);
        wipe::u32s(&mut self.block);
        self.counter.zeroize();
        self.block_len.zeroize();
        self.flags.zeroize();
    }
}

/// Absorbs aligned groups of [`PARALLEL_CHUNKS`] full chunks, leaving at least one trailing byte.
fn absorb_parallel_chunks<'input>(
    stack: &mut ChainStack<[[u32; CHAINING_WORDS]]>,
    chunk_counter: &mut u64,
    mut input: &'input [u8],
    scrub: Scrub,
) -> &'input [u8] {
    let mut counter = *chunk_counter;
    // Bound: each pass consumes `PARALLEL_CHUNKS * CHUNK_BYTES` bytes from `input` while strictly more remain.
    while input.len() > PARALLEL_CHUNKS * CHUNK_BYTES {
        let Some((four_bytes, rest)) = input.split_at_checked(PARALLEL_CHUNKS * CHUNK_BYTES) else {
            break;
        };
        let (chunks, _) = four_bytes.as_chunks::<CHUNK_BYTES>();
        if let Some(quad) = chunks.first_chunk::<PARALLEL_CHUNKS>() {
            let mut cvs = compress_4_chunks(quad, counter, scrub);
            for cv in cvs {
                counter = counter.wrapping_add(1);
                stack.push_cv(cv, counter, scrub);
            }
            if scrub == Scrub::Wipe {
                wipe::u32s(cvs.as_flattened_mut());
            }
        }
        input = rest;
    }
    *chunk_counter = counter;
    input
}

/// Computes the chaining value of one full 1024-byte chunk.
fn chunk_chaining_value(
    chunk: &[u8; CHUNK_BYTES],
    counter: u64,
    scrub: Scrub,
) -> [u32; CHAINING_WORDS] {
    let mut chaining = IV;
    let (blocks, _) = chunk.as_chunks::<BLOCK_BYTES>();
    let mut block_words = [0_u32; WORDS];
    let mut index: usize = 0;
    for full in blocks {
        let flags = if index == 0 {
            CHUNK_START
        } else if index == BLOCKS_PER_CHUNK - 1 {
            CHUNK_END
        } else {
            NO_FLAGS
        };
        load_words(full, &mut block_words);
        chaining = compress(
            &chaining,
            &block_words,
            counter,
            cast::truncate_usize_to_u32(BLOCK_BYTES),
            flags,
            scrub,
        );
        index = index.wrapping_add(1);
    }
    if scrub == Scrub::Wipe {
        wipe::u32s(&mut block_words);
    }
    chaining
}

/// Writes the BLAKE3 digest of `input` under the caller's timing mode, wiping secret temporaries.
pub(crate) fn hash_in_timing(input: &[u8], digest: &mut [u8; DIGEST_BYTES]) {
    if input.len() <= CHUNK_BYTES {
        let mut node = Node::chunk(input, 0, Scrub::Wipe);
        node.root_hash(digest, Scrub::Wipe);
        node.zeroize();
        return;
    }
    hash_multi_chunk_in_timing(input, digest);
}

/// Writes the BLAKE3 digest of public `input` without wiping.
fn hash_core(input: &[u8], digest: &mut [u8; DIGEST_BYTES]) {
    if input.len() <= CHUNK_BYTES {
        Node::chunk(input, 0, Scrub::Keep).root_hash(digest, Scrub::Keep);
        return;
    }
    hash_multi_chunk_public(input, digest);
}

/// Multi-chunk one-shot BLAKE3 path for secret input.
// reason: keeps the 1,736-byte (64-bit) / 708-byte (32-bit) `ChainStack` frame off the
// single-chunk fast path so inputs `<= 1,024` bytes allocate, zero, and wipe no subtree stack.
#[inline(never)]
fn hash_multi_chunk_in_timing(input: &[u8], digest: &mut [u8; DIGEST_BYTES]) {
    let mut storage =
        Zeroizing::new(ChainStack::<[[u32; CHAINING_WORDS]; MAX_ONE_SHOT_LEVELS]>::EMPTY);
    hash_with_stack(&mut *storage, input, digest, Scrub::Wipe);
}

/// Multi-chunk one-shot BLAKE3 path for public input.
// reason: keeps the 1,736-byte (64-bit) / 708-byte (32-bit) `ChainStack` frame off the
// single-chunk fast path so inputs `<= 1,024` bytes allocate and zero no subtree stack.
#[inline(never)]
fn hash_multi_chunk_public(input: &[u8], digest: &mut [u8; DIGEST_BYTES]) {
    let mut storage = ChainStack::<[[u32; CHAINING_WORDS]; MAX_ONE_SHOT_LEVELS]>::EMPTY;
    hash_with_stack(&mut storage, input, digest, Scrub::Keep);
}

/// Core one-shot tree hashing using `stack`.
fn hash_with_stack(
    stack: &mut ChainStack<[[u32; CHAINING_WORDS]]>,
    input: &[u8],
    digest: &mut [u8; DIGEST_BYTES],
    scrub: Scrub,
) {
    let mut chunk_count: u64 = 0;
    let (chunks, last) = block::split_last::<CHUNK_BYTES>(input);
    let remaining = if cfg!(target_pointer_width = "64") {
        let (quads, rest_chunks) = chunks.as_chunks::<PARALLEL_CHUNKS>();
        for quad in quads {
            let mut cvs = compress_4_chunks(quad, chunk_count, scrub);
            for cv in cvs {
                chunk_count = chunk_count.wrapping_add(1);
                stack.push_cv(cv, chunk_count, scrub);
            }
            if scrub == Scrub::Wipe {
                wipe::u32s(cvs.as_flattened_mut());
            }
        }
        rest_chunks
    } else {
        chunks
    };
    for chunk in remaining {
        stack.push_chunk(chunk, &mut chunk_count, scrub);
    }
    stack.root_from_node(Node::chunk(last, chunk_count, scrub), digest, scrub);
}

/// Low byte of a length bounded by [`BLOCK_BYTES`].
const fn low_byte_len(len: usize) -> u8 {
    let [low, ..] = len.to_le_bytes();
    low
}

/// Loads the little-endian 32-bit words of `block` into `output`.
fn load_words(block: &[u8; BLOCK_BYTES], output: &mut [u32; WORDS]) {
    let (chunks, _) = block.as_chunks::<WORD_BYTES>();
    // reason: a block holds `WORDS` words, by the types of both sides.
    for (word, chunk) in output.iter_mut().zip(chunks) {
        *word = u32::from_le_bytes(*chunk);
    }
}

/// The words of a block, least significant byte first.
fn words(block: &[u8; BLOCK_BYTES]) -> [u32; WORDS] {
    let mut output = [0_u32; WORDS];
    load_words(block, &mut output);
    output
}

/// The compression function, returning the XOR of the two halves of the state with all 7 rounds
/// statically unrolled.
fn compress(
    chaining: &[u32; CHAINING_WORDS],
    message: &[u32; WORDS],
    counter: u64,
    block_len: u32,
    flags: u32,
    scrub: Scrub,
) -> [u32; CHAINING_WORDS] {
    let [c0, c1, c2, c3, c4, c5, c6, c7] = *chaining;
    let [i0, i1, i2, i3, ..] = IV;
    let mut state = [
        c0,
        c1,
        c2,
        c3,
        c4,
        c5,
        c6,
        c7,
        i0,
        i1,
        i2,
        i3,
        cast::truncate_u64_to_u32(counter),
        cast::truncate_u64_to_u32(counter >> u32::BITS),
        block_len,
        flags,
    ];
    let [m0, m1, m2, m3, m4, m5, m6, m7, m8, m9, m10, m11, m12, m13, m14, m15] = *message;
    round_words(
        &[m0, m1, m2, m3, m4, m5, m6, m7, m8, m9, m10, m11, m12, m13, m14, m15],
        &mut state,
    );
    round_words(
        &[m2, m6, m3, m10, m7, m0, m4, m13, m1, m11, m12, m5, m9, m14, m15, m8],
        &mut state,
    );
    round_words(
        &[m3, m4, m10, m12, m13, m2, m7, m14, m6, m5, m9, m0, m11, m15, m8, m1],
        &mut state,
    );
    round_words(
        &[m10, m7, m12, m9, m14, m3, m13, m15, m4, m0, m11, m2, m5, m8, m1, m6],
        &mut state,
    );
    round_words(
        &[m12, m13, m9, m11, m15, m10, m14, m8, m7, m2, m5, m3, m0, m1, m6, m4],
        &mut state,
    );
    round_words(
        &[m9, m14, m11, m5, m8, m12, m15, m1, m13, m3, m0, m10, m2, m6, m4, m7],
        &mut state,
    );
    round_words(
        &[m11, m15, m5, m0, m1, m9, m8, m6, m14, m10, m2, m12, m3, m4, m7, m13],
        &mut state,
    );
    let [a0, a1, a2, a3, a4, a5, a6, a7, b0, b1, b2, b3, b4, b5, b6, b7] = state;
    let output = [a0 ^ b0, a1 ^ b1, a2 ^ b2, a3 ^ b3, a4 ^ b4, a5 ^ b5, a6 ^ b6, a7 ^ b7];
    if scrub == Scrub::Wipe {
        wipe::u32s(&mut state);
    }
    output
}

/// One round: G over the four columns, then over the four diagonals.
const fn round_words(message: &[u32; WORDS], state: &mut [u32; WORDS]) {
    let [m0, m1, m2, m3, m4, m5, m6, m7, m8, m9, m10, m11, m12, m13, m14, m15] = *message;
    let [v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15] = state;
    mix([&mut *v0, &mut *v4, &mut *v8, &mut *v12], [m0, m1]);
    mix([&mut *v1, &mut *v5, &mut *v9, &mut *v13], [m2, m3]);
    mix([&mut *v2, &mut *v6, &mut *v10, &mut *v14], [m4, m5]);
    mix([&mut *v3, &mut *v7, &mut *v11, &mut *v15], [m6, m7]);
    mix([v0, v5, v10, v15], [m8, m9]);
    mix([v1, v6, v11, v12], [m10, m11]);
    mix([v2, v7, v8, v13], [m12, m13]);
    mix([v3, v4, v9, v14], [m14, m15]);
}

/// The mixing function G over a column or diagonal of the state and two message words.
const fn mix(line: [&mut u32; MIX_WORDS], message: [u32; MIX_MESSAGE_WORDS]) {
    let [va, vb, vc, vd] = line;
    let [mx, my] = message;
    let [r1, r2, r3, r4] = MIX_ROTATIONS;
    *va = va.wrapping_add(*vb).wrapping_add(mx);
    *vd = (*vd ^ *va).rotate_right(r1);
    *vc = vc.wrapping_add(*vd);
    *vb = (*vb ^ *vc).rotate_right(r2);
    *va = va.wrapping_add(*vb).wrapping_add(my);
    *vd = (*vd ^ *va).rotate_right(r3);
    *vc = vc.wrapping_add(*vd);
    *vb = (*vb ^ *vc).rotate_right(r4);
}

/// 4-way SIMD-friendly BLAKE3 compression over four full 1024-byte chunks on 64-bit targets.
fn compress_4_chunks(
    chunks: &[[u8; CHUNK_BYTES]; PARALLEL_CHUNKS],
    base_counter: u64,
    scrub: Scrub,
) -> [[u32; CHAINING_WORDS]; PARALLEL_CHUNKS] {
    let [ch0, ch1, ch2, ch3] = chunks;
    let (blocks0, _) = ch0.as_chunks::<BLOCK_BYTES>();
    let (blocks1, _) = ch1.as_chunks::<BLOCK_BYTES>();
    let (blocks2, _) = ch2.as_chunks::<BLOCK_BYTES>();
    let (blocks3, _) = ch3.as_chunks::<BLOCK_BYTES>();
    let mut cv = IV.map(|word| [word; PARALLEL_CHUNKS]);
    let mut message = [[0_u32; PARALLEL_CHUNKS]; WORDS];
    let counters = [
        base_counter,
        base_counter.wrapping_add(1),
        base_counter.wrapping_add(2),
        base_counter.wrapping_add(3),
    ];
    let t_low = counters.map(cast::truncate_u64_to_u32);
    let t_high = counters.map(|counter| cast::truncate_u64_to_u32(counter >> u32::BITS));
    let mut block_index: usize = 0;
    // reason: all four chunks hold `BLOCKS_PER_CHUNK` blocks of `BLOCK_BYTES` bytes.
    for (((b0, b1), b2), b3) in blocks0.iter().zip(blocks1).zip(blocks2).zip(blocks3) {
        transpose_blocks_into(b0, b1, b2, b3, &mut message);
        let flag = if block_index == 0 {
            CHUNK_START
        } else if block_index == BLOCKS_PER_CHUNK - 1 {
            CHUNK_END
        } else {
            NO_FLAGS
        };
        cv = compress_4x_block(&cv, &message, t_low, t_high, flag, scrub);
        block_index = block_index.wrapping_add(1);
    }
    let [v0, v1, v2, v3, v4, v5, v6, v7] = cv;
    let output = [
        [v0[0], v1[0], v2[0], v3[0], v4[0], v5[0], v6[0], v7[0]],
        [v0[1], v1[1], v2[1], v3[1], v4[1], v5[1], v6[1], v7[1]],
        [v0[2], v1[2], v2[2], v3[2], v4[2], v5[2], v6[2], v7[2]],
        [v0[3], v1[3], v2[3], v3[3], v4[3], v5[3], v6[3], v7[3]],
    ];
    if scrub == Scrub::Wipe {
        wipe::u32s(message.as_flattened_mut());
        wipe::u32s(cv.as_flattened_mut());
    }
    output
}

/// Transposes four 64-byte blocks directly into sixteen 4-lane message vectors.
fn transpose_blocks_into(
    b0: &[u8; BLOCK_BYTES],
    b1: &[u8; BLOCK_BYTES],
    b2: &[u8; BLOCK_BYTES],
    b3: &[u8; BLOCK_BYTES],
    message: &mut [[u32; PARALLEL_CHUNKS]; WORDS],
) {
    let (c0, _) = b0.as_chunks::<WORD_BYTES>();
    let (c1, _) = b1.as_chunks::<WORD_BYTES>();
    let (c2, _) = b2.as_chunks::<WORD_BYTES>();
    let (c3, _) = b3.as_chunks::<WORD_BYTES>();
    // reason: all four blocks hold `WORDS` 4-byte little-endian words.
    for (slot, (((x0, x1), x2), x3)) in message.iter_mut().zip(c0.iter().zip(c1).zip(c2).zip(c3)) {
        *slot = [
            u32::from_le_bytes(*x0),
            u32::from_le_bytes(*x1),
            u32::from_le_bytes(*x2),
            u32::from_le_bytes(*x3),
        ];
    }
}

/// Runs all 7 rounds of 4-way BLAKE3 compression on one transposed block.
fn compress_4x_block(
    cv: &[[u32; PARALLEL_CHUNKS]; CHAINING_WORDS],
    message: &[[u32; PARALLEL_CHUNKS]; WORDS],
    t_low: [u32; PARALLEL_CHUNKS],
    t_high: [u32; PARALLEL_CHUNKS],
    flag: u32,
    scrub: Scrub,
) -> [[u32; PARALLEL_CHUNKS]; CHAINING_WORDS] {
    let [i0, i1, i2, i3, ..] = IV;
    let block_len_vec = [cast::truncate_usize_to_u32(BLOCK_BYTES); PARALLEL_CHUNKS];
    let mut state = [
        cv[0],
        cv[1],
        cv[2],
        cv[3],
        cv[4],
        cv[5],
        cv[6],
        cv[7],
        [i0; PARALLEL_CHUNKS],
        [i1; PARALLEL_CHUNKS],
        [i2; PARALLEL_CHUNKS],
        [i3; PARALLEL_CHUNKS],
        t_low,
        t_high,
        block_len_vec,
        [flag; PARALLEL_CHUNKS],
    ];
    let [m0, m1, m2, m3, m4, m5, m6, m7, m8, m9, m10, m11, m12, m13, m14, m15] = *message;
    round_4x(&[m0, m1, m2, m3, m4, m5, m6, m7, m8, m9, m10, m11, m12, m13, m14, m15], &mut state);
    round_4x(&[m2, m6, m3, m10, m7, m0, m4, m13, m1, m11, m12, m5, m9, m14, m15, m8], &mut state);
    round_4x(&[m3, m4, m10, m12, m13, m2, m7, m14, m6, m5, m9, m0, m11, m15, m8, m1], &mut state);
    round_4x(&[m10, m7, m12, m9, m14, m3, m13, m15, m4, m0, m11, m2, m5, m8, m1, m6], &mut state);
    round_4x(&[m12, m13, m9, m11, m15, m10, m14, m8, m7, m2, m5, m3, m0, m1, m6, m4], &mut state);
    round_4x(&[m9, m14, m11, m5, m8, m12, m15, m1, m13, m3, m0, m10, m2, m6, m4, m7], &mut state);
    round_4x(&[m11, m15, m5, m0, m1, m9, m8, m6, m14, m10, m2, m12, m3, m4, m7, m13], &mut state);
    let [a0, a1, a2, a3, a4, a5, a6, a7, s0, s1, s2, s3, s4, s5, s6, s7] = state;
    let output = [
        xor4(a0, s0),
        xor4(a1, s1),
        xor4(a2, s2),
        xor4(a3, s3),
        xor4(a4, s4),
        xor4(a5, s5),
        xor4(a6, s6),
        xor4(a7, s7),
    ];
    if scrub == Scrub::Wipe {
        wipe::u32s(state.as_flattened_mut());
    }
    output
}

/// Lane-wise wrapping add of two 4-lane vectors.
const fn add4(
    left: [u32; PARALLEL_CHUNKS],
    right: [u32; PARALLEL_CHUNKS],
) -> [u32; PARALLEL_CHUNKS] {
    [
        left[0].wrapping_add(right[0]),
        left[1].wrapping_add(right[1]),
        left[2].wrapping_add(right[2]),
        left[3].wrapping_add(right[3]),
    ]
}

/// Lane-wise XOR of two 4-lane vectors.
const fn xor4(
    left: [u32; PARALLEL_CHUNKS],
    right: [u32; PARALLEL_CHUNKS],
) -> [u32; PARALLEL_CHUNKS] {
    [left[0] ^ right[0], left[1] ^ right[1], left[2] ^ right[2], left[3] ^ right[3]]
}

/// Lane-wise right rotation of a 4-lane vector.
const fn rotr4(value: [u32; PARALLEL_CHUNKS], shift: u32) -> [u32; PARALLEL_CHUNKS] {
    [
        value[0].rotate_right(shift),
        value[1].rotate_right(shift),
        value[2].rotate_right(shift),
        value[3].rotate_right(shift),
    ]
}

/// One 4-way BLAKE3 round over columns then diagonals.
const fn round_4x(
    message: &[[u32; PARALLEL_CHUNKS]; WORDS],
    state: &mut [[u32; PARALLEL_CHUNKS]; WORDS],
) {
    let [m0, m1, m2, m3, m4, m5, m6, m7, m8, m9, m10, m11, m12, m13, m14, m15] = *message;
    let [v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15] = state;
    mix_4x([&mut *v0, &mut *v4, &mut *v8, &mut *v12], &[m0, m1]);
    mix_4x([&mut *v1, &mut *v5, &mut *v9, &mut *v13], &[m2, m3]);
    mix_4x([&mut *v2, &mut *v6, &mut *v10, &mut *v14], &[m4, m5]);
    mix_4x([&mut *v3, &mut *v7, &mut *v11, &mut *v15], &[m6, m7]);
    mix_4x([v0, v5, v10, v15], &[m8, m9]);
    mix_4x([v1, v6, v11, v12], &[m10, m11]);
    mix_4x([v2, v7, v8, v13], &[m12, m13]);
    mix_4x([v3, v4, v9, v14], &[m14, m15]);
}

/// 4-way mixing function G.
const fn mix_4x(
    line: [&mut [u32; PARALLEL_CHUNKS]; MIX_WORDS],
    message: &[[u32; PARALLEL_CHUNKS]; MIX_MESSAGE_WORDS],
) {
    let [va, vb, vc, vd] = line;
    let [mx, my] = *message;
    let [r1, r2, r3, r4] = MIX_ROTATIONS;
    *va = add4(add4(*va, *vb), mx);
    *vd = rotr4(xor4(*vd, *va), r1);
    *vc = add4(*vc, *vd);
    *vb = rotr4(xor4(*vb, *vc), r2);
    *va = add4(add4(*va, *vb), my);
    *vd = rotr4(xor4(*vd, *va), r3);
    *vc = add4(*vc, *vd);
    *vb = rotr4(xor4(*vb, *vc), r4);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finalize_wipes_the_state() {
        let mut state = Blake3::EMPTY;
        let input = [0x5A; 3000];
        state.update(&input);
        let mut digest = [0; DIGEST_BYTES];
        state.finalize(&mut digest);
        assert_eq!(state.chunk.chaining, [0; CHAINING_WORDS]);
        assert_eq!(state.chunk.block, [0; BLOCK_BYTES]);
        assert_eq!(state.chunk.block_len, 0);
        assert_eq!(state.chunk.blocks_compressed, 0);
        assert_eq!(state.chunk.chunk_counter, 0);
        assert_eq!(state.stack.values, [[0; CHAINING_WORDS]; MAX_STREAM_LEVELS]);
        assert_eq!(state.stack.len, 0);
    }

    #[test]
    fn the_stream_stacks_one_value_per_level_of_a_complete_subtree() {
        let input = [0; CHUNK_BYTES * 7 + 1];
        let mut state = Blake3::EMPTY;
        state.update(&input);
        assert_eq!(state.chunk.chunk_counter, 7);
        assert_eq!(state.stack.len, 3);
    }

    #[test]
    fn parallel_four_chunk_path_matches_streaming_and_public_one_shot() {
        let mut input = [0_u8; CHUNK_BYTES * 9 + 137];
        for (index, byte) in input.iter_mut().enumerate() {
            *byte = index.wrapping_mul(37).to_le_bytes()[0];
        }
        let mut one_shot = [0_u8; DIGEST_BYTES];
        hash_public(&input, &mut one_shot);
        let mut secret = [0_u8; DIGEST_BYTES];
        hash_in_timing(&input, &mut secret);
        assert_eq!(one_shot, secret);
        let mut stream = Blake3::EMPTY;
        let (pieces, tail) = input.as_chunks::<113>();
        for piece in pieces {
            stream.update(piece);
        }
        stream.update(tail);
        let mut streamed = [0_u8; DIGEST_BYTES];
        stream.finalize(&mut streamed);
        assert_eq!(streamed, one_shot);
    }
}
