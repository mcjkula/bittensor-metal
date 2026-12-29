//! Keccak-f\[1600\] and the sponges built on it: legacy Keccak-256, SHA3-256, SHA3-512, SHAKE128
//! and SHAKE256.

use core::{fmt, mem};

use bittensor_timing::DataIndependentTiming;
use zeroize::Zeroize;

use crate::hash::block::Pending;
use crate::wipe;

mod permute32;
mod permute64;

/// Whether permutations wipe the 64-bit round-23 scratch state before returning.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Scrub {
    /// Wipe scratch for secret sponge state.
    Wipe,
    /// Skip scratch wipe for public sponge state.
    Keep,
}

/// Runs Keccak-f\[1600\] for secret sponge state, wiping 64-bit permutation scratch.
pub(crate) fn permute_secret(lanes: &mut [u64; LANES]) {
    if cfg!(target_pointer_width = "32") {
        permute32::permute(lanes);
    } else {
        permute64::permute_secret(lanes);
    }
}

/// Runs Keccak-f\[1600\] for public sponge state without wiping permutation scratch.
pub(crate) fn permute_public(lanes: &mut [u64; LANES]) {
    if cfg!(target_pointer_width = "32") {
        permute32::permute(lanes);
    } else {
        permute64::permute(lanes);
    }
}

/// Runs Keccak-f\[1600\] through the target-appropriate lane representation.
fn permute(lanes: &mut [u64; LANES], scrub: Scrub) {
    match scrub {
        Scrub::Wipe => permute_secret(lanes),
        Scrub::Keep => permute_public(lanes),
    }
}

/// Lanes of the Keccak-f\[1600\] state.
pub const LANES: usize = 25;

/// Rate in bytes of Keccak-256, SHA3-256 and SHAKE256.
pub const RATE_256: usize = 136;

/// Rate in bytes of SHA3-512.
pub const RATE_512: usize = 72;

/// Rate in bytes of SHAKE128.
pub const RATE_SHAKE128: usize = 168;

/// Bytes of a 256-bit digest.
pub const DIGEST_256_BYTES: usize = 32;

/// Bytes of a 512-bit digest.
pub const DIGEST_512_BYTES: usize = 64;

/// The domain byte of legacy Keccak, which predates FIPS 202.
pub const KECCAK_SUFFIX: u8 = 0x01;

/// The domain byte of the FIPS 202 hash functions.
pub const SHA3_SUFFIX: u8 = 0x06;

/// The domain byte of the FIPS 202 extendable-output functions.
const SHAKE_SUFFIX: u8 = 0x1F;

/// The last bit of the Keccak padding, set in the last byte of the rate block.
const KECCAK_FINAL_BIT: u8 = 0x80;

/// Lanes in one row of the state.
const ROW_LANES: usize = 5;

/// Bytes of one lane.
const LANE_BYTES: usize = size_of::<u64>();

/// The iota constant of each of the 24 rounds.
const ROUND_CONSTANTS: [u64; 24] = [
    0x0000_0000_0000_0001,
    0x0000_0000_0000_8082,
    0x8000_0000_0000_808A,
    0x8000_0000_8000_8000,
    0x0000_0000_0000_808B,
    0x0000_0000_8000_0001,
    0x8000_0000_8000_8081,
    0x8000_0000_0000_8009,
    0x0000_0000_0000_008A,
    0x0000_0000_0000_0088,
    0x0000_0000_8000_8009,
    0x0000_0000_8000_000A,
    0x0000_0000_8000_808B,
    0x8000_0000_0000_008B,
    0x8000_0000_0000_8089,
    0x8000_0000_0000_8003,
    0x8000_0000_0000_8002,
    0x8000_0000_0000_0080,
    0x0000_0000_0000_800A,
    0x8000_0000_8000_000A,
    0x8000_0000_8000_8081,
    0x8000_0000_0000_8080,
    0x0000_0000_8000_0001,
    0x8000_0000_8000_8008,
];

/// Streaming legacy Keccak-256, the hash of Ethereum; `finalize` wipes the state.
pub type Keccak256 = KeccakDigest<RATE_256, KECCAK_SUFFIX, DIGEST_256_BYTES>;

/// Streaming FIPS 202 SHA3-256; `finalize` wipes the state.
pub type Sha3_256 = KeccakDigest<RATE_256, SHA3_SUFFIX, DIGEST_256_BYTES>;

/// Streaming FIPS 202 SHA3-512; `finalize` wipes the state.
pub type Sha3_512 = KeccakDigest<RATE_512, SHA3_SUFFIX, DIGEST_512_BYTES>;

/// SHAKE128; `reader` wipes the absorbing state and hands the sponge to a reader.
pub type Shake128 = KeccakXof<RATE_SHAKE128>;

/// SHAKE256; `reader` wipes the absorbing state and hands the sponge to a reader.
pub type Shake256 = KeccakXof<RATE_256>;

/// The absorbing half of a Keccak sponge whose rate is `RATE` bytes.
pub(crate) struct Keccak<const RATE: usize> {
    /// The permutation state.
    lanes: [u64; LANES],
    /// Input that does not yet fill a block of the rate.
    pending: Pending<RATE>,
}

/// A Keccak hash with a fixed digest of `BYTES` bytes and the domain suffix `SUFFIX`.
pub struct KeccakDigest<const RATE: usize, const SUFFIX: u8, const BYTES: usize> {
    /// The sponge.
    state: Keccak<RATE>,
}

/// A Keccak extendable-output function before its output is read.
pub struct KeccakXof<const RATE: usize> {
    /// The sponge.
    state: Keccak<RATE>,
}

/// The finished sponge of an extendable-output function, read in any number of pieces.
pub struct KeccakReader<const RATE: usize> {
    /// The permutation state.
    lanes: [u64; LANES],
    /// Bytes of the current block already read.
    offset: usize,
}

impl<const RATE: usize> Keccak<RATE> {
    /// The sponge that has absorbed nothing.
    pub(crate) const EMPTY: Self = {
        assert!(
            RATE.is_multiple_of(LANE_BYTES) && RATE < LANES * LANE_BYTES,
            "a Keccak rate is whole lanes below the state width"
        );
        Self { lanes: [0; LANES], pending: Pending::EMPTY }
    };

    /// Absorbs `input`.
    fn update(&mut self, input: &[u8], scrub: Scrub) {
        let (bytes, len) = self.pending.parts_mut();
        absorb_bytes(bytes, len, &mut self.lanes, input, scrub);
    }

    /// Pads the message with `suffix` and absorbs the last block through one rate-independent
    /// helper.
    fn pad(&mut self, suffix: u8, scrub: Scrub) {
        let (bytes, len) = self.pending.parts_mut();
        pad_and_permute(bytes, len, &mut self.lanes, suffix, scrub);
    }
}

impl<const RATE: usize> Zeroize for Keccak<RATE> {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::u64s(&mut self.lanes);
        self.pending.zeroize();
    }
}

impl<const RATE: usize> fmt::Debug for Keccak<RATE> {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Keccak(<redacted>)")
    }
}

impl<const RATE: usize, const SUFFIX: u8, const BYTES: usize> KeccakDigest<RATE, SUFFIX, BYTES> {
    /// The hash of no input yet.
    pub const EMPTY: Self = {
        assert!(
            BYTES.is_multiple_of(LANE_BYTES) && BYTES <= RATE,
            "a Keccak digest is whole lanes within one block"
        );
        Self { state: Keccak::EMPTY }
    };

    /// Writes the digest of `input`.
    // reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
    // of the timing mode.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    pub fn hash(input: &[u8], output: &mut [u8; BYTES]) {
        let _timing_guard = DataIndependentTiming::enable();
        Self::hash_in_timing(input, output);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Writes the digest of public `input` without enabling DIT or wiping state.
    pub fn hash_public(input: &[u8], output: &mut [u8; BYTES]) {
        let mut digest = Self::EMPTY;
        digest.state.update(input, Scrub::Keep);
        digest.finalize_public(output);
    }

    /// [`KeccakDigest::hash`] for a caller that holds the timing mode.
    pub(crate) fn hash_in_timing(input: &[u8], output: &mut [u8; BYTES]) {
        let mut digest = Self::EMPTY;
        digest.state.update(input, Scrub::Wipe);
        digest.finalize_in_timing(output);
    }

    /// Absorbs `input`; nothing of it is kept borrowed.
    // reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
    // of the timing mode.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    pub fn update(&mut self, input: &[u8]) {
        let _timing_guard = DataIndependentTiming::enable();
        self.state.update(input, Scrub::Wipe);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Absorbs public `input` without changing processor timing mode.
    pub fn update_public(&mut self, input: &[u8]) {
        self.state.update(input, Scrub::Keep);
    }

    /// Writes the digest and wipes the state.
    // reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
    // of the timing mode.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    pub fn finalize(&mut self, output: &mut [u8; BYTES]) {
        let _timing_guard = DataIndependentTiming::enable();
        self.finalize_in_timing(output);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Writes the digest of public input without changing processor timing mode or wiping.
    pub fn finalize_public(&mut self, output: &mut [u8; BYTES]) {
        let (bytes, len) = self.state.pending.parts_mut();
        finalize_slice(bytes, len, &mut self.state.lanes, SUFFIX, Scrub::Keep, output);
    }

    /// [`KeccakDigest::finalize`] for a caller that holds the timing mode.
    fn finalize_in_timing(&mut self, output: &mut [u8; BYTES]) {
        let (bytes, len) = self.state.pending.parts_mut();
        finalize_slice(bytes, len, &mut self.state.lanes, SUFFIX, Scrub::Wipe, output);
        self.state.zeroize();
    }
}

impl<const RATE: usize, const SUFFIX: u8, const BYTES: usize> Default
    for KeccakDigest<RATE, SUFFIX, BYTES>
{
    fn default() -> Self {
        Self::EMPTY
    }
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Writes the Keccak-256 digest of public `input` without enabling DIT or wiping state.
pub fn keccak256_public(input: &[u8], output: &mut [u8; DIGEST_256_BYTES]) {
    Keccak256::hash_public(input, output);
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Writes the FIPS 202 SHA3-256 digest of public `input` without enabling DIT or wiping state.
pub fn sha3_256_public(input: &[u8], output: &mut [u8; DIGEST_256_BYTES]) {
    Sha3_256::hash_public(input, output);
}

impl<const RATE: usize, const SUFFIX: u8, const BYTES: usize> Zeroize
    for KeccakDigest<RATE, SUFFIX, BYTES>
{
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        self.state.zeroize();
    }
}

impl<const RATE: usize, const SUFFIX: u8, const BYTES: usize> fmt::Debug
    for KeccakDigest<RATE, SUFFIX, BYTES>
{
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("KeccakDigest(<redacted>)")
    }
}

impl<const RATE: usize> KeccakXof<RATE> {
    /// The function of no input yet.
    pub const EMPTY: Self = Self { state: Keccak::EMPTY };

    /// Absorbs `input`; nothing of it is kept borrowed.
    // reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
    // of the timing mode.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    pub fn update(&mut self, input: &[u8]) {
        let _timing_guard = DataIndependentTiming::enable();
        self.state.update(input, Scrub::Wipe);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Absorbs public `input` without changing processor timing mode or wiping scratch.
    pub fn update_public(&mut self, input: &[u8]) {
        self.state.update(input, Scrub::Keep);
    }

    /// Finishes the input and returns the reader of the output. The absorbing state is wiped;
    /// the reader holds the sponge until its owner wipes it.
    // reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
    // of the timing mode.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    #[must_use]
    pub fn reader(&mut self) -> KeccakReader<RATE> {
        let _timing_guard = DataIndependentTiming::enable();
        self.state.pad(SHAKE_SUFFIX, Scrub::Wipe);
        let reader = KeccakReader { lanes: self.state.lanes, offset: 0 };
        self.state.zeroize();
        reader
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Finishes public input and returns a reader without changing processor timing mode or
    /// wiping state.
    #[must_use]
    pub fn reader_public(&mut self) -> KeccakReader<RATE> {
        self.state.pad(SHAKE_SUFFIX, Scrub::Keep);
        KeccakReader { lanes: self.state.lanes, offset: 0 }
    }
}

impl<const RATE: usize> Zeroize for KeccakXof<RATE> {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        self.state.zeroize();
    }
}

impl<const RATE: usize> fmt::Debug for KeccakXof<RATE> {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("KeccakXof(<redacted>)")
    }
}

impl<const RATE: usize> KeccakReader<RATE> {
    /// Fills `output` with the next bytes of the output.
    // reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
    // of the timing mode.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    pub fn squeeze(&mut self, output: &mut [u8]) {
        let _timing_guard = DataIndependentTiming::enable();
        self.squeeze_in_timing(output);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Fills `output` from a public sponge without changing processor timing mode or wiping
    /// scratch.
    pub fn squeeze_public(&mut self, output: &mut [u8]) {
        squeeze_core(&mut self.lanes, &mut self.offset, RATE, Scrub::Keep, output);
    }

    /// Reads the next big-endian `u16` directly from a public sponge without an intermediate block
    /// buffer; requires `self.offset` to be even.
    pub(crate) fn squeeze_u16_be_public(&mut self) -> u16 {
        if self.offset >= RATE {
            permute(&mut self.lanes, Scrub::Keep);
            self.offset = 0;
        }
        let lane = self.lanes.get(self.offset / LANE_BYTES).copied().unwrap_or(0);
        let shift = u32::try_from((self.offset % LANE_BYTES).wrapping_mul(8)).unwrap_or(0);
        self.offset = self.offset.wrapping_add(2);
        let [hi, lo, ..] = lane.wrapping_shr(shift).to_le_bytes();
        u16::from_be_bytes([hi, lo])
    }

    /// [`KeccakReader::squeeze`] for a caller that holds the timing mode.
    fn squeeze_in_timing(&mut self, output: &mut [u8]) {
        squeeze_core(&mut self.lanes, &mut self.offset, RATE, Scrub::Wipe, output);
    }
}

impl<const RATE: usize> Zeroize for KeccakReader<RATE> {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::u64s(&mut self.lanes);
        self.offset.zeroize();
    }
}

impl<const RATE: usize> fmt::Debug for KeccakReader<RATE> {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("KeccakReader(<redacted>)")
    }
}

/// Pads `pending[..*len]` with `suffix`, absorbs the final block, and resets `*len` to 0.
// reason: one non-generic out-of-line body serves all 3 Keccak rates (72, 136, 168).
#[inline(never)]
fn pad_and_permute(
    pending: &mut [u8],
    len: &mut usize,
    lanes: &mut [u64; LANES],
    suffix: u8,
    scrub: Scrub,
) {
    let mut free = pending.iter_mut().skip(*len);
    if let Some(first) = free.next() {
        *first = suffix;
    }
    for byte in free {
        *byte = 0;
    }
    if let Some(last) = pending.last_mut() {
        *last |= KECCAK_FINAL_BIT;
    }
    *len = 0;
    absorb_block_slice(pending, lanes, scrub);
}

/// Pads, permutes, and writes whole-lane digest bytes directly into `output`.
// reason: one non-generic out-of-line body serves all 3 Keccak rates (72, 136, 168).
#[inline(never)]
fn finalize_slice(
    pending: &mut [u8],
    len: &mut usize,
    lanes: &mut [u64; LANES],
    suffix: u8,
    scrub: Scrub,
    output: &mut [u8],
) {
    pad_and_permute(pending, len, lanes, suffix, scrub);
    let (words, _) = output.as_chunks_mut::<LANE_BYTES>();
    // reason: every Keccak digest is whole lanes within one rate block.
    for (word, lane) in words.iter_mut().zip(lanes.iter()) {
        *word = lane.to_le_bytes();
    }
}

/// Copies `full_lanes` whole little-endian lanes starting at `lane_start` into `head`.
fn copy_lanes(lanes: &[u64; LANES], lane_start: usize, full_lanes: usize, head: &mut [u8]) {
    let (words, _) = head.as_chunks_mut::<LANE_BYTES>();
    if let Some(source) = lanes.get(lane_start..lane_start.wrapping_add(full_lanes)) {
        // reason: `words` and `source` both hold `full_lanes` 64-bit lanes.
        for (word, lane) in words.iter_mut().zip(source) {
            *word = lane.to_le_bytes();
        }
    }
}

/// Squeezes XOF bytes directly from `lanes` into `output` without a rate-sized stack buffer.
// reason: one non-generic out-of-line body serves both XOF rates (136 and 168 bytes).
#[inline(never)]
fn squeeze_core(
    lanes: &mut [u64; LANES],
    offset: &mut usize,
    rate: usize,
    scrub: Scrub,
    output: &mut [u8],
) {
    let mut rest = output;
    // Bound: each iteration advances `rest` by at least one byte.
    while !rest.is_empty() {
        if *offset == rate {
            permute(lanes, scrub);
            *offset = 0;
        }
        let avail_in_block = rate.saturating_sub(*offset);
        if (*offset & 7) == 0 && rest.len() >= LANE_BYTES && avail_in_block >= LANE_BYTES {
            let full_lanes = avail_in_block.min(rest.len()) >> 3_u32;
            let byte_count = full_lanes << 3_u32;
            let Some((head, later)) = mem::take(&mut rest).split_at_mut_checked(byte_count) else {
                return;
            };
            copy_lanes(lanes, *offset >> 3_u32, full_lanes, head);
            *offset = offset.wrapping_add(byte_count);
            rest = later;
        } else {
            let lane_idx = *offset >> 3_u32;
            let byte_idx = *offset & 7;
            let lane_bytes = lanes.get(lane_idx).copied().unwrap_or(0).to_le_bytes();
            let unread = lane_bytes.get(byte_idx..).unwrap_or(&[]);
            let take = unread.len().min(avail_in_block).min(rest.len());
            let Some((now, later)) = mem::take(&mut rest).split_at_mut_checked(take) else {
                return;
            };
            // reason: `now` is bounded by `unread.len()`, so every byte of `now` is filled.
            for (slot, byte) in now.iter_mut().zip(unread) {
                *slot = *byte;
            }
            *offset = offset.checked_add(take).unwrap_or(rate);
            rest = later;
        }
    }
}

/// Applies Keccak-f\[1600\] to `state` in place; the state may hold secret sponge material and
/// stays the caller's.
// reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
// of the timing mode.
// laws: unverified -- runs under bittensor_timing data-independent timing barrier
#[inline(never)]
pub fn f1600(state: &mut [u64; LANES]) {
    let _timing_guard = DataIndependentTiming::enable();
    permute_secret(state);
}

/// Absorbs `input` into a Keccak sponge whose rate is `pending.len()`, completing any partial
/// block and permuting each full block in turn.
// reason: one non-generic out-of-line function serves every Keccak rate (72, 136, 168) across
// `crypto`, `shield`, and other crates instead of duplicating monomorphized `Pending::absorb`.
#[inline(never)]
fn absorb_bytes(
    pending: &mut [u8],
    len: &mut usize,
    lanes: &mut [u64; LANES],
    input: &[u8],
    scrub: Scrub,
) {
    let rate = pending.len();
    let mut rest = input;
    if *len != 0 {
        let free = pending.get_mut(*len..).unwrap_or(&mut []);
        let (head, tail) = rest.split_at_checked(free.len()).unwrap_or((rest, &[]));
        // reason: `head` is at most as long as `free`, so the copy takes all of it.
        for (slot, byte) in free.iter_mut().zip(head) {
            *slot = *byte;
        }
        *len = len.checked_add(head.len()).unwrap_or(rate);
        rest = tail;
        if *len != rate {
            return;
        }
        absorb_block_slice(pending, lanes, scrub);
        *len = 0;
    }
    // Bound: every pass splits off one whole rate-sized block from `rest`, and `rate` is nonzero.
    while let Some((block, tail)) = rest.split_at_checked(rate) {
        absorb_block_slice(block, lanes, scrub);
        rest = tail;
    }
    // reason: `rest` is shorter than `pending`, so the copy takes all of it.
    for (slot, byte) in pending.iter_mut().zip(rest) {
        *slot = *byte;
    }
    *len = rest.len();
}

/// XORs one rate-sized block into the leading lanes and permutes.
// reason: one non-generic out-of-line loop shared across all 3 Keccak rates (72, 136, 168);
// `permute` sits in tail position so it adds no stack depth during the permutation.
#[inline(never)]
fn absorb_block_slice(block: &[u8], lanes: &mut [u64; LANES], scrub: Scrub) {
    let (words, _) = block.as_chunks::<LANE_BYTES>();
    // reason: the rate is below the state width, so its words are fewer than the lanes and bound
    // the loop.
    for (lane, word) in lanes.iter_mut().zip(words) {
        *lane ^= u64::from_le_bytes(*word);
    }
    permute(lanes, scrub);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rho rotation of the lane that pi moves to each lane.
    const RHO_OFFSETS: [u32; LANES] = [
        0, 44, 43, 21, 14, 28, 20, 3, 45, 61, 1, 6, 25, 8, 18, 27, 36, 10, 15, 56, 62, 55, 39, 41,
        2,
    ];

    /// The lane that pi moves to each lane: lane `x + 5 * y` moves to
    /// `y + 5 * ((2 * x + 3 * y) mod 5)`.
    const PI_SOURCES: [usize; LANES] =
        [0, 6, 12, 18, 24, 3, 9, 10, 16, 22, 1, 7, 13, 19, 20, 4, 5, 11, 17, 23, 2, 8, 14, 15, 21];

    /// Rho and pi: lane `x + 5 * y` of `state` moves to lane `y + 5 * ((2 * x + 3 * y) mod 5)` of
    /// `lanes`, rotated by the offset of its destination in `RHO_OFFSETS`.
    const fn rho_pi(state: &[u64; LANES], lanes: &mut [u64; LANES]) {
        let [s0, s1, s2, s3, s4, s5, s6, s7, s8, s9, s10, s11, s12, high_lanes @ ..] = *state;
        let [s13, s14, s15, s16, s17, s18, s19, s20, s21, s22, s23, s24] = high_lanes;
        let [r0, r1, r2, r3, r4, r5, r6, r7, r8, r9, r10, r11, r12, high_offsets @ ..] =
            RHO_OFFSETS;
        let [r13, r14, r15, r16, r17, r18, r19, r20, r21, r22, r23, r24] = high_offsets;
        *lanes = [
            s0.rotate_left(r0),
            s6.rotate_left(r1),
            s12.rotate_left(r2),
            s18.rotate_left(r3),
            s24.rotate_left(r4),
            s3.rotate_left(r5),
            s9.rotate_left(r6),
            s10.rotate_left(r7),
            s16.rotate_left(r8),
            s22.rotate_left(r9),
            s1.rotate_left(r10),
            s7.rotate_left(r11),
            s13.rotate_left(r12),
            s19.rotate_left(r13),
            s20.rotate_left(r14),
            s4.rotate_left(r15),
            s5.rotate_left(r16),
            s11.rotate_left(r17),
            s17.rotate_left(r18),
            s23.rotate_left(r19),
            s2.rotate_left(r20),
            s8.rotate_left(r21),
            s14.rotate_left(r22),
            s15.rotate_left(r23),
            s21.rotate_left(r24),
        ];
    }

    #[test]
    fn rho_pi_moves_each_lane_to_its_pi_destination_with_its_rho_rotation() {
        let mut state = [0_u64; LANES];
        let mut value = 0x0123_4567_89AB_CDEF_u64;
        for lane in &mut state {
            value = value.rotate_left(7) ^ 0x9E37_79B9_7F4A_7C15;
            *lane = value;
        }
        let mut lanes = [0; LANES];
        rho_pi(&state, &mut lanes);
        // reason: the lanes and both tables have one entry per lane, by their types.
        for ((lane, source), offset) in lanes.iter().zip(PI_SOURCES).zip(RHO_OFFSETS) {
            assert_eq!(*lane, state[source].rotate_left(offset), "source {source}");
        }
    }

    #[test]
    fn the_permutation_of_the_zero_state_matches_the_keccak_team_kat() {
        let mut state = [0; LANES];
        f1600(&mut state);
        assert_eq!(
            state,
            [
                0xF125_8F79_40E1_DDE7,
                0x84D5_CCF9_33C0_478A,
                0xD598_261E_A65A_A9EE,
                0xBD15_4730_6F80_494D,
                0x8B28_4E05_6253_D057,
                0xFF97_A42D_7F8E_6FD4,
                0x90FE_E5A0_A446_47C4,
                0x8C5B_DA0C_D619_2E76,
                0xAD30_A6F7_1B19_059C,
                0x3093_5AB7_D08F_FC64,
                0xEB5A_A93F_2317_D635,
                0xA9A6_E626_0D71_2103,
                0x81A5_7C16_DBCF_555F,
                0x43B8_31CD_0347_C826,
                0x01F2_2F1A_11A5_569F,
                0x05E5_635A_21D9_AE61,
                0x64BE_FEF2_8CC9_70F2,
                0x6136_7095_7BC4_6611,
                0xB87C_5A55_4FD0_0ECB,
                0x8C3E_E88A_1CCF_32C8,
                0x940C_7922_AE3A_2614,
                0x1841_F924_A2C5_09E4,
                0x16F5_3526_E704_65C2,
                0x75F6_44E9_7F30_A13B,
                0xEAF1_FF7B_5CEC_A249,
            ]
        );
    }

    #[test]
    fn finalize_wipes_the_state() {
        let mut state = Keccak256::EMPTY;
        state.update(b"secret");
        state.finalize(&mut [0; DIGEST_256_BYTES]);
        assert_eq!(state.state.lanes, [0; LANES]);
        assert_eq!(state.state.pending.input(), []);
    }

    #[test]
    fn a_reader_takes_the_sponge_and_wipes_it() {
        let mut xof = Shake128::EMPTY;
        xof.update(b"secret");
        let mut reader = xof.reader();
        assert_eq!(xof.state.lanes, [0; LANES]);
        assert_eq!(xof.state.pending.input(), []);
        let mut whole = [0; 3 * RATE_SHAKE128 + 7];
        let mut again = Shake128::EMPTY;
        again.update(b"secret");
        again.reader().squeeze(&mut whole);
        let mut pieces = [0; 3 * RATE_SHAKE128 + 7];
        let (first, rest) = pieces.split_at_mut_checked(1).expect("the split is inside");
        let (second, third) =
            rest.split_at_mut_checked(RATE_SHAKE128).expect("the split is inside");
        reader.squeeze(first);
        reader.squeeze(second);
        reader.squeeze(third);
        assert_eq!(pieces, whole);
        reader.zeroize();
        assert_eq!(reader.lanes, [0; LANES]);
        assert_eq!(reader.offset, 0);

        let mut public_xof = Shake128::EMPTY;
        public_xof.update_public(b"sec");
        public_xof.update_public(b"ret");
        let mut public_reader = public_xof.reader_public();
        let mut public_out = [0_u8; 3 * RATE_SHAKE128 + 7];
        public_reader.squeeze_public(&mut public_out[..3]);
        public_reader.squeeze_public(&mut public_out[3..19]);
        public_reader.squeeze_public(&mut public_out[19..24]);
        public_reader.squeeze_public(&mut public_out[24..]);
        assert_eq!(public_out, whole);
    }
}
