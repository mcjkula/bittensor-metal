//! `BLAKE2b` of RFC 7693, unkeyed, with any digest of whole words up to 64 bytes.

use core::fmt;

use bittensor_timing::DataIndependentTiming;
use zeroize::Zeroize;

use crate::hash::block::{self, Pending};
use crate::hash::sha2;
use crate::{cast, wipe};

/// Bytes of a `BLAKE2b` block.
pub const BLOCK_BYTES: usize = 128;

/// Bytes of the longest `BLAKE2b` digest.
pub const MAX_DIGEST_BYTES: usize = 64;

/// Words of a block, and of the working vector.
const WORDS: usize = block::WRAPPED_WORDS;

/// Message indices per half-round (four column mixes or four diagonal mixes).
#[cfg(not(target_pointer_width = "64"))]
const HALF_ROUND_INDICES: usize = WORDS / 2;

/// Words of the chaining value.
const CHAINING_WORDS: usize = 8;

/// Bytes of one word.
const WORD_BYTES: usize = size_of::<u64>();

/// The parameter block of an unkeyed hash with a fanout and a depth of one, without its
/// digest length.
const PARAMETERS: u64 = 0x0101_0000;

/// Words of the working vector that one G mixes.
const MIX_WORDS: usize = 4;

/// Message words that one G takes.
const MIX_MESSAGE_WORDS: usize = 2;

/// The rotations of the mixing function G.
const MIX_ROTATIONS: [u32; MIX_WORDS] = [32, 24, 16, 63];

/// The ten unique message schedules; rounds 10 and 11 repeat rows 0 and 1.
#[cfg(not(target_pointer_width = "64"))]
const SIGMA: [[u8; WORDS]; 10] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
    [14, 10, 4, 8, 9, 15, 13, 6, 1, 12, 0, 2, 11, 7, 5, 3],
    [11, 8, 12, 0, 5, 2, 15, 13, 10, 14, 3, 6, 7, 1, 9, 4],
    [7, 9, 3, 1, 13, 12, 11, 14, 2, 6, 5, 10, 4, 0, 15, 8],
    [9, 0, 5, 7, 2, 4, 10, 15, 14, 1, 11, 12, 6, 8, 3, 13],
    [2, 12, 6, 10, 0, 11, 8, 3, 4, 13, 7, 5, 15, 14, 1, 9],
    [12, 5, 1, 15, 14, 13, 4, 10, 0, 7, 6, 3, 9, 2, 8, 11],
    [13, 11, 7, 14, 12, 1, 3, 9, 5, 0, 15, 4, 8, 6, 2, 10],
    [6, 15, 14, 9, 11, 3, 0, 8, 12, 2, 13, 7, 1, 4, 10, 5],
    [10, 2, 8, 4, 7, 6, 1, 5, 15, 11, 9, 14, 3, 12, 13, 0],
];

/// Non-generic `BLAKE2b` state shared by every digest length.
struct Blake2bCore {
    /// The chaining value and the bytes compressed into it.
    chain: Chain,
    /// Input not yet compressed; the last block of the message stays here until it ends.
    pending: Pending<BLOCK_BYTES>,
}

/// The `BLAKE2b` state of a message being hashed to `BYTES` bytes; `finalize` wipes it.
pub struct Blake2b<const BYTES: usize> {
    /// Length-independent state.
    core: Blake2bCore,
}

/// What every compression updates: the chaining value and the count of bytes compressed.
// reason: one reference to both lets a compression take its four arguments in registers: on
// Cortex-M33 the frame that absorbs blocks takes 32 bytes of stack, against 72 with the counter
// passed by value, and the KAT link 424 fewer bytes of code.
struct Chain {
    /// The chaining value.
    state: [u64; CHAINING_WORDS],
    /// Bytes compressed so far, modulo 2^128.
    counter: u128,
}

/// Whether a block is the last of its message, which RFC 7693 flags in the working vector.
#[derive(Clone, Copy)]
enum Finalization {
    /// A block that more input follows.
    Inner,
    /// The last block.
    Last,
}

impl Finalization {
    /// The finalization flag word: every bit set for the last block.
    const fn flag(self) -> u64 {
        match self {
            Self::Inner => 0,
            Self::Last => u64::MAX,
        }
    }
}

/// Whether compression wipes its temporary message and working buffers before returning.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Scrub {
    /// Wipe temporary buffers for secret input.
    Wipe,
    /// Leave temporary buffers unwiped for public input.
    Keep,
}

/// Finalization and wipe selection packed into one small value so `compress` keeps its four
/// arguments in registers on Cortex-M33.
#[derive(Clone, Copy)]
struct CompressMode {
    /// Whether this block is the last of the message.
    finalization: Finalization,
    /// Whether temporary compression buffers are wiped on exit.
    scrub: Scrub,
}

impl Blake2bCore {
    /// Constructs the initial state for a `len`-byte digest at compile time.
    const fn initial_const(len: usize) -> Self {
        let [first, s1, s2, s3, s4, s5, s6, s7] = sha2::SHA512_INITIAL;
        let parameter = first ^ PARAMETERS ^ cast::widen_usize_to_u64(len);
        Self {
            chain: Chain { state: [parameter, s1, s2, s3, s4, s5, s6, s7], counter: 0 },
            pending: Pending::EMPTY,
        }
    }

    /// Absorbs `input` into the state.
    // reason: one non-generic out-of-line body serves every digest length (16, 32, 64).
    #[inline(never)]
    fn update(&mut self, input: &[u8], scrub: Scrub) {
        let chain = &mut self.chain;
        self.pending.absorb_holding_last(input, |block| compress_inner(block, chain, scrub));
    }

    /// Compresses the final block and writes `output.len()` bytes without wiping `self`.
    // reason: one non-generic out-of-line body serves every digest length (16, 32, 64).
    #[inline(never)]
    fn finalize_raw(&mut self, scrub: Scrub, output: &mut [u8]) {
        let added = self.pending.input().len();
        compress(
            self.pending.zero_padded(),
            added,
            CompressMode { finalization: Finalization::Last, scrub },
            &mut self.chain,
        );
        let (words, tail) = output.as_chunks_mut::<WORD_BYTES>();
        // reason: the digest is at most the chaining value (asserted by the caller), so its
        // words bound the copy.
        for (word, value) in words.iter_mut().zip(&self.chain.state) {
            *word = value.to_le_bytes();
        }
        if !tail.is_empty()
            && let Some(&extra) = self.chain.state.get(words.len())
        {
            // reason: `tail` is fewer than `WORD_BYTES` bytes, bounded by `extra.to_le_bytes()`.
            for (slot, byte) in tail.iter_mut().zip(extra.to_le_bytes()) {
                *slot = byte;
            }
        }
    }

    /// Compresses the final block, writes `output`, and wipes `self`.
    fn finalize_and_wipe(&mut self, output: &mut [u8]) {
        self.finalize_raw(Scrub::Wipe, output);
        self.zeroize();
    }
}

impl Zeroize for Blake2bCore {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::u64s(&mut self.chain.state);
        self.chain.counter.zeroize();
        self.pending.zeroize();
    }
}

impl<const BYTES: usize> Blake2b<BYTES> {
    /// The hash of no input yet.
    pub const EMPTY: Self = {
        assert!(
            BYTES != 0 && BYTES <= MAX_DIGEST_BYTES && BYTES.is_multiple_of(WORD_BYTES),
            "a `BLAKE2b` digest is whole words of at most 64 bytes"
        );
        Self { core: Blake2bCore::initial_const(BYTES) }
    };

    /// Writes the digest of the concatenated `parts` and wipes the state.
    // reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
    // of the timing mode.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    pub fn hash_parts(parts: &[&[u8]], output: &mut [u8; BYTES]) {
        let _timing_guard = DataIndependentTiming::enable();
        let mut state = Self::EMPTY;
        for part in parts {
            state.core.update(part, Scrub::Wipe);
        }
        state.core.finalize_and_wipe(output);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Writes the digest of public `input` without enabling DIT or wiping state.
    pub fn hash_public(input: &[u8], output: &mut [u8; BYTES]) {
        let mut state = Self::EMPTY;
        state.core.update(input, Scrub::Keep);
        state.core.finalize_raw(Scrub::Keep, output);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Writes the digest of public `parts` without enabling DIT or wiping state.
    pub fn hash_parts_public(parts: &[&[u8]], output: &mut [u8; BYTES]) {
        let mut state = Self::EMPTY;
        for part in parts {
            state.core.update(part, Scrub::Keep);
        }
        state.core.finalize_raw(Scrub::Keep, output);
    }

    /// Writes the leading `output.len()` bytes of the `BYTES`-byte digest of public `parts`
    /// without enabling DIT or wiping state.
    pub(crate) fn hash_parts_prefix_public(parts: &[&[u8]], output: &mut [u8]) {
        let mut state = Self::EMPTY;
        for part in parts {
            state.core.update(part, Scrub::Keep);
        }
        state.core.finalize_raw(Scrub::Keep, output);
    }

    /// Absorbs `input`; nothing of it is kept borrowed.
    // reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
    // of the timing mode.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    pub fn update(&mut self, input: &[u8]) {
        let _timing_guard = DataIndependentTiming::enable();
        self.core.update(input, Scrub::Wipe);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Absorbs public `input` without changing processor timing mode.
    pub fn update_public(&mut self, input: &[u8]) {
        self.core.update(input, Scrub::Keep);
    }

    /// Writes the digest and wipes the state.
    // reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
    // of the timing mode.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    pub fn finalize(&mut self, output: &mut [u8; BYTES]) {
        let _timing_guard = DataIndependentTiming::enable();
        self.core.finalize_and_wipe(output);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Writes the digest of public input without changing processor timing mode or wiping.
    pub fn finalize_public(&mut self, output: &mut [u8; BYTES]) {
        self.core.finalize_raw(Scrub::Keep, output);
    }

    /// [`Blake2b::update`] for a caller that holds the timing mode.
    pub(crate) fn update_in_timing(&mut self, input: &[u8]) {
        self.core.update(input, Scrub::Wipe);
    }

    /// [`Blake2b::finalize`] for a caller that holds the timing mode.
    pub(crate) fn finalize_in_timing(&mut self, output: &mut [u8; BYTES]) {
        self.core.finalize_and_wipe(output);
    }
}

impl<const BYTES: usize> Default for Blake2b<BYTES> {
    fn default() -> Self {
        Self::EMPTY
    }
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Writes the `BYTES`-byte `BLAKE2b` digest of public `input` without enabling DIT or wiping state.
pub fn hash_public<const BYTES: usize>(input: &[u8], output: &mut [u8; BYTES]) {
    Blake2b::<BYTES>::hash_public(input, output);
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Writes the `BYTES`-byte `BLAKE2b` digest of public `parts` without enabling DIT or wiping state.
pub fn hash_parts_public<const BYTES: usize>(parts: &[&[u8]], output: &mut [u8; BYTES]) {
    Blake2b::<BYTES>::hash_parts_public(parts, output);
}

impl<const BYTES: usize> Zeroize for Blake2b<BYTES> {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        self.core.zeroize();
    }
}

impl<const BYTES: usize> fmt::Debug for Blake2b<BYTES> {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Blake2b(<redacted>)")
    }
}

/// Compresses a whole block that more input follows.
fn compress_inner(block: &[u8; BLOCK_BYTES], chain: &mut Chain, scrub: Scrub) {
    compress(block, BLOCK_BYTES, CompressMode { finalization: Finalization::Inner, scrub }, chain);
}

/// Compresses one block, which brings `added` bytes of the message, into the chaining value of
/// `chain`, after counting them; `mode` selects finalization and temporary-buffer wiping.
#[cfg(target_pointer_width = "64")]
fn compress(block: &[u8; BLOCK_BYTES], added: usize, mode: CompressMode, chain: &mut Chain) {
    let mut message = [0_u64; WORDS];
    let (chunks, _) = block.as_chunks::<WORD_BYTES>();
    // reason: a block holds `WORDS` little-endian 64-bit words.
    for (slot, chunk) in message.iter_mut().zip(chunks) {
        *slot = u64::from_le_bytes(*chunk);
    }
    let mut work = initial_work(added, mode.finalization, chain);
    rounds(&message, &mut work);
    fold_work(&work, chain);
    if mode.scrub == Scrub::Wipe {
        wipe::u64s(&mut message);
        wipe::u64s(&mut work);
    }
}

/// Compresses one block directly from `block` without staging a 128-byte `message` copy on
/// 32-bit targets.
#[cfg(not(target_pointer_width = "64"))]
fn compress(block: &[u8; BLOCK_BYTES], added: usize, mode: CompressMode, chain: &mut Chain) {
    let (chunks, _) = block.as_chunks::<WORD_BYTES>();
    let Some(words) = chunks.first_chunk::<WORDS>() else { return };
    chain.counter = chain.counter.wrapping_add(cast::widen_usize_to_u128(added));
    let [h0, h1, h2, h3, h4, h5, h6, h7] = chain.state;
    let [i0, i1, i2, i3, i4, i5, i6, i7] = sha2::SHA512_INITIAL;
    let mut work = [
        h0,
        h1,
        h2,
        h3,
        h4,
        h5,
        h6,
        h7,
        i0,
        i1,
        i2,
        i3,
        i4 ^ cast::truncate_u128_to_u64(chain.counter),
        i5 ^ cast::truncate_u128_to_u64(chain.counter >> u64::BITS),
        i6 ^ mode.finalization.flag(),
        i7,
    ];
    rounds(words, &mut work);
    fold_work(&work, chain);
    if mode.scrub == Scrub::Wipe {
        wipe::u64s(&mut work);
    }
}

/// Counts `added` bytes into `chain` and returns the initial 16-word working vector.
#[cfg(target_pointer_width = "64")]
fn initial_work(added: usize, finalization: Finalization, chain: &mut Chain) -> [u64; WORDS] {
    chain.counter = chain.counter.wrapping_add(cast::widen_usize_to_u128(added));
    let [h0, h1, h2, h3, h4, h5, h6, h7] = chain.state;
    let [i0, i1, i2, i3, i4, i5, i6, i7] = sha2::SHA512_INITIAL;
    [
        h0,
        h1,
        h2,
        h3,
        h4,
        h5,
        h6,
        h7,
        i0,
        i1,
        i2,
        i3,
        i4 ^ cast::truncate_u128_to_u64(chain.counter),
        i5 ^ cast::truncate_u128_to_u64(chain.counter >> u64::BITS),
        i6 ^ finalization.flag(),
        i7,
    ]
}

/// Folds both halves of `work` back into `chain.state`.
fn fold_work(work: &[u64; WORDS], chain: &mut Chain) {
    let initial_half = work.iter().skip(CHAINING_WORDS);
    // reason: the chaining value takes the first half of the working vector and the second half,
    // eight words each.
    for ((word, chaining_word), initial_word) in
        chain.state.iter_mut().zip(work.iter()).zip(initial_half)
    {
        *word ^= chaining_word ^ initial_word;
    }
}

/// Runs all twelve `BLAKE2b` rounds with statically unrolled message schedules on 64-bit targets.
#[cfg(target_pointer_width = "64")]
const fn rounds(message: &[u64; WORDS], work: &mut [u64; WORDS]) {
    let [m0, m1, m2, m3, m4, m5, m6, m7, m8, m9, m10, m11, m12, m13, m14, m15] = *message;
    round_words(&[m0, m1, m2, m3, m4, m5, m6, m7, m8, m9, m10, m11, m12, m13, m14, m15], work);
    round_words(&[m14, m10, m4, m8, m9, m15, m13, m6, m1, m12, m0, m2, m11, m7, m5, m3], work);
    round_words(&[m11, m8, m12, m0, m5, m2, m15, m13, m10, m14, m3, m6, m7, m1, m9, m4], work);
    round_words(&[m7, m9, m3, m1, m13, m12, m11, m14, m2, m6, m5, m10, m4, m0, m15, m8], work);
    round_words(&[m9, m0, m5, m7, m2, m4, m10, m15, m14, m1, m11, m12, m6, m8, m3, m13], work);
    round_words(&[m2, m12, m6, m10, m0, m11, m8, m3, m4, m13, m7, m5, m15, m14, m1, m9], work);
    round_words(&[m12, m5, m1, m15, m14, m13, m4, m10, m0, m7, m6, m3, m9, m2, m8, m11], work);
    round_words(&[m13, m11, m7, m14, m12, m1, m3, m9, m5, m0, m15, m4, m8, m6, m2, m10], work);
    round_words(&[m6, m15, m14, m9, m11, m3, m0, m8, m12, m2, m13, m7, m1, m4, m10, m5], work);
    round_words(&[m10, m2, m8, m4, m7, m6, m1, m5, m15, m11, m9, m14, m3, m12, m13, m0], work);
    round_words(&[m0, m1, m2, m3, m4, m5, m6, m7, m8, m9, m10, m11, m12, m13, m14, m15], work);
    round_words(&[m14, m10, m4, m8, m9, m15, m13, m6, m1, m12, m0, m2, m11, m7, m5, m3], work);
}

/// Runs all twelve `BLAKE2b` rounds through the compact schedule table on 32-bit targets.
#[cfg(not(target_pointer_width = "64"))]
fn rounds(words: &[[u8; WORD_BYTES]; WORDS], work: &mut [u64; WORDS]) {
    for schedule in SIGMA.iter().chain(SIGMA.iter().take(2)) {
        let (&[columns, diagonals], _) = schedule.as_chunks::<HALF_ROUND_INDICES>() else { return };
        mix_columns(words, &columns, work);
        mix_diagonals(words, &diagonals, work);
    }
}

/// Runs the four column G mixes of one round on 32-bit targets.
#[cfg(not(target_pointer_width = "64"))]
// reason: stack-frame barrier splitting column and diagonal halves on Cortex-M33 (`compress`
// drops from 400 to 256 bytes).
#[inline(never)]
fn mix_columns(
    words: &[[u8; WORD_BYTES]; WORDS],
    half: &[u8; HALF_ROUND_INDICES],
    work: &mut [u64; WORDS],
) {
    let [v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15] = work;
    let (&[p0, p1, p2, p3], _) = half.as_chunks::<MIX_MESSAGE_WORDS>() else { return };
    mix([v0, v4, v8, v12], scheduled_pair(words, p0));
    mix([v1, v5, v9, v13], scheduled_pair(words, p1));
    mix([v2, v6, v10, v14], scheduled_pair(words, p2));
    mix([v3, v7, v11, v15], scheduled_pair(words, p3));
}

/// Runs the four diagonal G mixes of one round on 32-bit targets.
#[cfg(not(target_pointer_width = "64"))]
// reason: stack-frame barrier splitting column and diagonal halves on Cortex-M33 (`compress`
// drops from 400 to 256 bytes).
#[inline(never)]
fn mix_diagonals(
    words: &[[u8; WORD_BYTES]; WORDS],
    half: &[u8; HALF_ROUND_INDICES],
    work: &mut [u64; WORDS],
) {
    let [v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15] = work;
    let (&[p0, p1, p2, p3], _) = half.as_chunks::<MIX_MESSAGE_WORDS>() else { return };
    mix([v0, v5, v10, v15], scheduled_pair(words, p0));
    mix([v1, v6, v11, v12], scheduled_pair(words, p1));
    mix([v2, v7, v8, v13], scheduled_pair(words, p2));
    mix([v3, v4, v9, v14], scheduled_pair(words, p3));
}

/// Reads two scheduled little-endian message words directly from `words`.
#[cfg(not(target_pointer_width = "64"))]
fn scheduled_pair(words: &[[u8; WORD_BYTES]; WORDS], pair: [u8; MIX_MESSAGE_WORDS]) -> [u64; 2] {
    let [first, second] = pair;
    [
        u64::from_le_bytes(block::wrapped(words, usize::from(first))),
        u64::from_le_bytes(block::wrapped(words, usize::from(second))),
    ]
}

/// One round: G over the four columns, then over the four diagonals.
#[cfg(target_pointer_width = "64")]
const fn round_words(message: &[u64; WORDS], work: &mut [u64; WORDS]) {
    let [m0, m1, m2, m3, m4, m5, m6, m7, m8, m9, m10, m11, m12, m13, m14, m15] = *message;
    let [v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15] = work;
    mix([&mut *v0, &mut *v4, &mut *v8, &mut *v12], [m0, m1]);
    mix([&mut *v1, &mut *v5, &mut *v9, &mut *v13], [m2, m3]);
    mix([&mut *v2, &mut *v6, &mut *v10, &mut *v14], [m4, m5]);
    mix([&mut *v3, &mut *v7, &mut *v11, &mut *v15], [m6, m7]);
    mix([v0, v5, v10, v15], [m8, m9]);
    mix([v1, v6, v11, v12], [m10, m11]);
    mix([v2, v7, v8, v13], [m12, m13]);
    mix([v3, v4, v9, v14], [m14, m15]);
}

/// The mixing function G over a column or diagonal of the working vector and two message
/// words.
const fn mix(line: [&mut u64; MIX_WORDS], message: [u64; MIX_MESSAGE_WORDS]) {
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

#[cfg(test)]
mod tests {
    use core::array;

    use super::*;

    #[test]
    fn finalize_wipes_the_state() {
        let mut state = Blake2b::<32>::EMPTY;
        state.update(b"secret");
        let mut digest = [0; 32];
        state.finalize(&mut digest);
        assert_eq!(state.core.chain.state, [0; CHAINING_WORDS]);
        assert_eq!(state.core.chain.counter, 0);
        assert_eq!(state.core.pending.input(), []);
    }

    #[test]
    fn streaming_matches_one_shot_at_every_split() {
        let input: [u8; 300] = array::from_fn(|index| index.to_le_bytes()[0]);
        let mut expected = [0; 64];
        let mut whole = Blake2b::<64>::EMPTY;
        whole.update(&input);
        whole.finalize(&mut expected);
        let mut public_digest = [0; 64];
        hash_public(&input, &mut public_digest);
        assert_eq!(public_digest, expected);
        for split in 0..=input.len() {
            let (head, tail) = input.split_at_checked(split).expect("the split is inside");
            let mut state = Blake2b::<64>::EMPTY;
            state.update(head);
            state.update(tail);
            let mut digest = [0; 64];
            state.finalize(&mut digest);
            assert_eq!(digest, expected, "split at {split}");
        }
    }
}
