//! STROBE-128 v1.0.2, the duplex construction under Merlin transcripts, reduced to the operations
//! Merlin uses: metadata and associated data, keying and pseudorandom output.
//!
//! Spec: the STROBE paper. The sponge is Keccak-f\[1600\] at 128-bit security in native 64-bit
//! lanes, whose rate leaves two bytes for the padding, and the state may hold secret key material,
//! so the container wipes it on drop.

use core::fmt;

use zeroize::Zeroize;

use crate::hash::keccak;
use crate::wipe;

/// Bytes of one Keccak lane.
const LANE_BYTES: usize = 8;

/// Bytes of the state an operation reads or writes before it permutes: the Keccak rate for
/// 128-bit security less the two padding bytes.
const RATE: u8 = 166;

/// The byte of the state that the padding of each permutation marks: the second byte after the
/// rate (byte 167 = lane 20, byte 7).
const PADDING_LANE: usize = 20;

/// Padding bit `0x80` shifted into byte 7 of lane 20 (`0x80 << 56`).
const PADDING_LANE_MASK: u64 = 0x8000_0000_0000_0000;

/// The domain bit set behind the operation's data at each permutation.
const DOMAIN_BIT: u8 = 0x04;

/// The operation reads input.
const FLAG_I: u8 = 1;

/// The operation involves the application.
const FLAG_A: u8 = 2;

/// The operation uses the cipher.
const FLAG_C: u8 = 4;

/// The operation is metadata.
const FLAG_M: u8 = 16;

/// The operation keys the state.
const FLAG_K: u8 = 32;

/// The initial three lanes encoding the 18-byte cSHAKE-style STROBE v1.0.2 header:
/// `[1, 168, 1, 0, 1, 96, b'S', b'T', b'R', b'O', b'B', b'E', b'v', b'1', b'.', b'0', b'.', b'2']`.
const HEADER_LANES: [u64; 3] = [
    u64::from_le_bytes([1, RATE + 2, 1, 0, 1, 96, b'S', b'T']),
    u64::from_le_bytes(*b"ROBEv1.0"),
    u64::from_le_bytes([b'.', b'2', 0, 0, 0, 0, 0, 0]),
];

/// Whether an operation's data begins a new operation or continues the one before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Segment {
    /// The data begins a new operation.
    Start,
    /// The data continues the operation before it.
    More,
}

/// A STROBE-128 state in native Keccak lanes. The state may hold key material; it is wiped on drop.
#[clippy::has_significant_drop]
pub(crate) struct Strobe {
    /// The Keccak-f\[1600\] lanes, updated directly without byte-array copies.
    lanes: [u64; keccak::LANES],
    /// The next byte of the state an operation reads or writes, below [`RATE`].
    position: u8,
    /// One more than the position at which the current operation began.
    position_begin: u8,
}

impl Strobe {
    /// A state that holds nothing yet, to be started in its place.
    pub(crate) const EMPTY: Self =
        Self { lanes: [0; keccak::LANES], position: 0, position_begin: 0 };

    /// Initializes STROBE v1.0.2 in place and absorbs `customization` as the first metadata.
    pub(crate) fn start(&mut self, customization: &[u8]) {
        self.lanes = [0; keccak::LANES];
        let [l0, l1, l2, ..] = &mut self.lanes;
        let [h0, h1, h2] = HEADER_LANES;
        *l0 = h0;
        *l1 = h1;
        *l2 = h2;
        self.position = 0;
        self.position_begin = 0;
        self.permute();
        self.meta_ad(customization, Segment::Start);
    }

    /// Copies `source` into this state, in place.
    pub(crate) const fn assign(&mut self, source: &Self) {
        self.lanes = source.lanes;
        self.position = source.position;
        self.position_begin = source.position_begin;
    }

    /// Absorbs metadata, as a new operation or as the continuation `segment` names.
    pub(crate) fn meta_ad(&mut self, data: &[u8], segment: Segment) {
        if segment == Segment::Start {
            self.begin_op(FLAG_M | FLAG_A);
        }
        self.absorb(data);
    }

    /// Absorbs associated data.
    pub(crate) fn ad(&mut self, data: &[u8]) {
        self.begin_op(FLAG_A);
        self.absorb(data);
    }

    /// Overwrites the state with key material under the keyed flags.
    pub(crate) fn key(&mut self, data: &[u8]) {
        self.begin_op(FLAG_A | FLAG_C);
        self.overwrite(data);
    }

    /// Squeezes pseudorandom bytes into `output`, erasing each state byte it reads.
    pub(crate) fn prf(&mut self, output: &mut [u8]) {
        self.begin_op(FLAG_I | FLAG_A | FLAG_C);
        self.squeeze(output);
    }

    /// Applies Keccak-f\[1600\] to the lane state in place.
    fn permute(&mut self) {
        keccak::f1600(&mut self.lanes);
    }

    /// XORs `byte` into state byte `position`.
    fn xor_byte(&mut self, position: usize, byte: u8) {
        let lane_idx = position >> 3_u32;
        let shift = u32::from(low_three_bits(position)) << 3_u32;
        if let Some(lane) = self.lanes.get_mut(lane_idx) {
            *lane ^= u64::from(byte).wrapping_shl(shift);
        }
    }

    /// Overwrites state byte `position` with `byte`.
    fn write_byte(&mut self, position: usize, byte: u8) {
        let lane_idx = position >> 3_u32;
        let shift = u32::from(low_three_bits(position)) << 3_u32;
        if let Some(lane) = self.lanes.get_mut(lane_idx) {
            *lane = (*lane & !0xFF_u64.wrapping_shl(shift)) | u64::from(byte).wrapping_shl(shift);
        }
    }

    /// Reads state byte `position` and clears it to zero.
    fn take_byte(&mut self, position: usize) -> u8 {
        let lane_idx = position >> 3_u32;
        let shift = u32::from(low_three_bits(position)) << 3_u32;
        let Some(lane) = self.lanes.get_mut(lane_idx) else { return 0 };
        let [byte, ..] = lane.wrapping_shr(shift).to_le_bytes();
        *lane &= !0xFF_u64.wrapping_shl(shift);
        byte
    }

    /// XORs aligned 8-byte `chunks` into lanes starting at `lane_start`.
    fn absorb_lanes(&mut self, lane_start: usize, chunks: &[[u8; LANE_BYTES]]) {
        if let Some(target) = self.lanes.get_mut(lane_start..lane_start.wrapping_add(chunks.len()))
        {
            // reason: `target` and `chunks` both hold `chunks.len()` 64-bit words.
            for (lane, chunk) in target.iter_mut().zip(chunks) {
                *lane ^= u64::from_le_bytes(*chunk);
            }
        }
    }

    /// Overwrites lanes starting at `lane_start` with aligned 8-byte `chunks`.
    fn overwrite_lanes(&mut self, lane_start: usize, chunks: &[[u8; LANE_BYTES]]) {
        if let Some(target) = self.lanes.get_mut(lane_start..lane_start.wrapping_add(chunks.len()))
        {
            // reason: `target` and `chunks` both hold `chunks.len()` 64-bit words.
            for (lane, chunk) in target.iter_mut().zip(chunks) {
                *lane = u64::from_le_bytes(*chunk);
            }
        }
    }

    /// Squeezes lanes starting at `lane_start` into aligned 8-byte `chunks`, zeroing each lane.
    fn squeeze_lanes(&mut self, lane_start: usize, chunks: &mut [[u8; LANE_BYTES]]) {
        if let Some(source) = self.lanes.get_mut(lane_start..lane_start.wrapping_add(chunks.len()))
        {
            // reason: `source` and `chunks` both hold `chunks.len()` 64-bit words.
            for (lane, chunk) in source.iter_mut().zip(chunks) {
                *chunk = lane.to_le_bytes();
                *lane = 0;
            }
        }
    }

    /// Ends the current block: marks the operation start, the domain and the padding, permutes,
    /// and starts the next block at its first byte.
    fn run_f(&mut self) {
        let position = usize::from(self.position);
        let begin = self.position_begin;
        self.xor_byte(position, begin);
        self.xor_byte(position.wrapping_add(1), DOMAIN_BIT);
        if let Some(padding) = self.lanes.get_mut(PADDING_LANE) {
            *padding ^= PADDING_LANE_MASK;
        }
        self.permute();
        self.position = 0;
        self.position_begin = 0;
    }

    /// Moves to the next byte, and ends the block when the rate is full.
    fn advance(&mut self) {
        // reason: the position is below the rate, 166, so the sum never saturates.
        self.position = self.position.saturating_add(1);
        if self.position == RATE {
            self.run_f();
        }
    }

    /// XORs `data` into the state, using 8-byte lane chunks when aligned.
    fn absorb(&mut self, mut data: &[u8]) {
        // Bound: each pass consumes at least one byte from `data` until `data` is empty.
        while !data.is_empty() {
            let position = usize::from(self.position);
            let avail = usize::from(RATE.saturating_sub(self.position));
            if (position & 7) == 0 && avail >= LANE_BYTES && data.len() >= LANE_BYTES {
                let full_lanes = (avail.min(data.len())) >> 3_u32;
                let byte_count = full_lanes << 3_u32;
                let Some((head, tail)) = data.split_at_checked(byte_count) else { return };
                let (chunks, _) = head.as_chunks::<LANE_BYTES>();
                self.absorb_lanes(position >> 3_u32, chunks);
                self.position = self.position.wrapping_add(low_byte_usize(byte_count));
                if self.position == RATE {
                    self.run_f();
                }
                data = tail;
            } else {
                let Some((&byte, tail)) = data.split_first() else { return };
                self.xor_byte(position, byte);
                self.advance();
                data = tail;
            }
        }
    }

    /// Writes `data` over the state, using 8-byte lane chunks when aligned.
    fn overwrite(&mut self, mut data: &[u8]) {
        // Bound: each pass consumes at least one byte from `data` until `data` is empty.
        while !data.is_empty() {
            let position = usize::from(self.position);
            let avail = usize::from(RATE.saturating_sub(self.position));
            if (position & 7) == 0 && avail >= LANE_BYTES && data.len() >= LANE_BYTES {
                let full_lanes = (avail.min(data.len())) >> 3_u32;
                let byte_count = full_lanes << 3_u32;
                let Some((head, tail)) = data.split_at_checked(byte_count) else { return };
                let (chunks, _) = head.as_chunks::<LANE_BYTES>();
                self.overwrite_lanes(position >> 3_u32, chunks);
                self.position = self.position.wrapping_add(low_byte_usize(byte_count));
                if self.position == RATE {
                    self.run_f();
                }
                data = tail;
            } else {
                let Some((&byte, tail)) = data.split_first() else { return };
                self.write_byte(position, byte);
                self.advance();
                data = tail;
            }
        }
    }

    /// Reads state bytes into `output`, zeroing each one read, using 8-byte lane chunks when
    /// aligned.
    fn squeeze(&mut self, mut output: &mut [u8]) {
        // Bound: each pass writes at least one byte to `output` until `output` is empty.
        while !output.is_empty() {
            let position = usize::from(self.position);
            let avail = usize::from(RATE.saturating_sub(self.position));
            if (position & 7) == 0 && avail >= LANE_BYTES && output.len() >= LANE_BYTES {
                let full_lanes = (avail.min(output.len())) >> 3_u32;
                let byte_count = full_lanes << 3_u32;
                let Some((head, tail)) =
                    core::mem::take(&mut output).split_at_mut_checked(byte_count)
                else {
                    return;
                };
                let (chunks, _) = head.as_chunks_mut::<LANE_BYTES>();
                self.squeeze_lanes(position >> 3_u32, chunks);
                self.position = self.position.wrapping_add(low_byte_usize(byte_count));
                if self.position == RATE {
                    self.run_f();
                }
                output = tail;
            } else {
                let Some((slot, tail)) = core::mem::take(&mut output).split_first_mut() else {
                    return;
                };
                *slot = self.take_byte(position);
                self.advance();
                output = tail;
            }
        }
    }

    /// Begins an operation with `flags`: absorbs the previous operation start and the flags, and
    /// ends the block for a cipher or key operation that does not start one.
    fn begin_op(&mut self, flags: u8) {
        let previous_begin = self.position_begin;
        // reason: the position is below the rate, 166, so the sum never saturates.
        self.position_begin = self.position.saturating_add(1);
        self.absorb(&[previous_begin, flags]);
        if (flags & (FLAG_C | FLAG_K)) != 0 && self.position != 0 {
            self.run_f();
        }
    }
}

/// Low three bits of `position` (byte index within a 64-bit lane).
const fn low_three_bits(position: usize) -> u8 {
    low_byte_usize(position) & 7
}

/// Low byte of `value`.
const fn low_byte_usize(value: usize) -> u8 {
    let [low, ..] = value.to_le_bytes();
    low
}

impl Zeroize for Strobe {
    fn zeroize(&mut self) {
        wipe::u64s(&mut self.lanes);
        self.position.zeroize();
        self.position_begin.zeroize();
    }
}

impl Drop for Strobe {
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl fmt::Debug for Strobe {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Strobe(<redacted>)")
    }
}

#[cfg(test)]
mod tests {
    use core::mem::needs_drop;

    use super::*;

    #[test]
    fn zeroize_erases_the_complete_strobe_state() {
        assert!(needs_drop::<Strobe>());
        let mut strobe = Strobe {
            lanes: [0xA5A5_A5A5_A5A5_A5A5; keccak::LANES],
            position: 0xA5,
            position_begin: 0xA5,
        };
        strobe.zeroize();
        assert_eq!(strobe.lanes, [0; keccak::LANES]);
        assert_eq!(strobe.position, 0);
        assert_eq!(strobe.position_begin, 0);
    }
}
