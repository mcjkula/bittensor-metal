//! 64-bit four-block bitsliced AES-256 (`BearSSL` `aes_ct64`).

use core::mem;

use zeroize::{Zeroize as _, Zeroizing};

use crate::aes_gcm::aes::{self, KeyWordKind};
use crate::cast;

/// Bits per row in a 64-bit bit plane (4 columns x 4 blocks).
const ROW_BITS: u32 = 16;

/// Bits of two rows in a 64-bit bit plane.
const TWO_ROW_BITS: u32 = 32;

/// The first row of a 64-bit bit plane, which `ShiftRows` keeps.
const ROW_0: u64 = 0x0000_0000_0000_FFFF;
/// The part of the second row that `ShiftRows` moves down.
const ROW_1_DOWN: u64 = 0x0000_0000_FFF0_0000;
/// The part of the second row that `ShiftRows` moves up.
const ROW_1_UP: u64 = 0x0000_0000_000F_0000;
/// The part of the third row that `ShiftRows` moves down.
const ROW_2_DOWN: u64 = 0x0000_FF00_0000_0000;
/// The part of the third row that `ShiftRows` moves up.
const ROW_2_UP: u64 = 0x0000_00FF_0000_0000;
/// The part of the fourth row that `ShiftRows` moves down.
const ROW_3_DOWN: u64 = 0xF000_0000_0000_0000;
/// The part of the fourth row that `ShiftRows` moves up.
const ROW_3_UP: u64 = 0x0FFF_0000_0000_0000;

/// The rotation of the second row by one column of four bits.
const SHIFT_ONE_COLUMN: u32 = 4;
/// The rotation of the third row by two columns of four bits.
const SHIFT_TWO_COLUMNS: u32 = 8;
/// The rotation of the fourth row by three columns of four bits.
const SHIFT_THREE_COLUMNS: u32 = 12;

/// Low bit-pairs mask for `ortho`.
const LOW_PAIRS: u64 = 0x3333_3333_3333_3333;
/// High bit-pairs mask for `ortho`.
const HIGH_PAIRS: u64 = 0xCCCC_CCCC_CCCC_CCCC;
/// Low nibbles mask for `ortho`.
const LOW_NIBBLES: u64 = 0x0F0F_0F0F_0F0F_0F0F;
/// High nibbles mask for `ortho`.
const HIGH_NIBBLES: u64 = 0xF0F0_F0F0_F0F0_F0F0;
/// Low bytes mask for `ortho`.
const LOW_BYTES: u64 = 0x00FF_00FF_00FF_00FF;
/// High bytes mask for `ortho`.
const HIGH_BYTES: u64 = 0xFF00_FF00_FF00_FF00;

/// The round keys of one AES-256 key and the bitsliced state of four blocks.
pub(crate) struct Aes256 {
    /// The 15 bitsliced round keys, broadcast across all four block lanes.
    round_keys: [[u64; aes::STATE_WORDS]; aes::ROUND_KEYS],
    /// The bitsliced state of four blocks.
    state: [u64; aes::STATE_WORDS],
}

impl Aes256 {
    /// The zero value, to be written in its place.
    pub(crate) const EMPTY: Self =
        Self { round_keys: [[0; aes::STATE_WORDS]; aes::ROUND_KEYS], state: [0; aes::STATE_WORDS] };

    /// Writes the first two encrypted blocks of `self.state` into `first` and `second`.
    pub(crate) fn write_pair(
        &self,
        first: &mut [u8; aes::BLOCK_BYTES],
        second: &mut [u8; aes::BLOCK_BYTES],
    ) {
        let (pairs, _) = self.state.as_chunks::<2>();
        let (first_words, _) = first.as_chunks_mut::<{ aes::WORD_BYTES }>();
        let (second_words, _) = second.as_chunks_mut::<{ aes::WORD_BYTES }>();
        // reason: `pairs` has 4 column pairs, matching 4 words per block.
        for ((&[low_pair, _], first_word), second_word) in
            pairs.iter().zip(first_words).zip(second_words)
        {
            let (w0, w1) = deinterleave(low_pair);
            *first_word = w0.to_le_bytes();
            *second_word = w1.to_le_bytes();
        }
    }

    /// XORs `input` with up to four encrypted blocks from `self.state` into `output`.
    pub(crate) fn xor_keystream(&self, input: &[u8], output: &mut [u8]) {
        if let (Some(in_batch), Some(out_batch)) = (
            input.as_array::<{ aes::BATCH_BYTES }>(),
            output.as_mut_array::<{ aes::BATCH_BYTES }>(),
        ) {
            xor_full_batch(&self.state, in_batch, out_batch);
            return;
        }
        let mut keystream = Zeroizing::new([0_u8; aes::BATCH_BYTES]);
        let (blocks, _) = keystream.as_chunks_mut::<{ aes::BLOCK_BYTES }>();
        let [b0, b1, b2, b3] = blocks else { return };
        let (pairs, _) = self.state.as_chunks::<2>();
        let (w0s, _) = b0.as_chunks_mut::<{ aes::WORD_BYTES }>();
        let (w1s, _) = b1.as_chunks_mut::<{ aes::WORD_BYTES }>();
        let (w2s, _) = b2.as_chunks_mut::<{ aes::WORD_BYTES }>();
        let (w3s, _) = b3.as_chunks_mut::<{ aes::WORD_BYTES }>();
        // reason: `pairs` has 4 column pairs matching the 4 words of each of the 4 blocks.
        for ((((&[p01, p23], w0), w1), w2), w3) in pairs.iter().zip(w0s).zip(w1s).zip(w2s).zip(w3s)
        {
            let (k0, k1) = deinterleave(p01);
            let (k2, k3) = deinterleave(p23);
            *w0 = k0.to_le_bytes();
            *w1 = k1.to_le_bytes();
            *w2 = k2.to_le_bytes();
            *w3 = k3.to_le_bytes();
        }
        let (in_words, in_tail) = input.as_chunks::<8>();
        let (out_words, out_tail) = output.as_chunks_mut::<8>();
        let (ks_words, _) = keystream.as_chunks::<8>();
        // reason: `output` and `input` have equal length < 64, so their 8-byte prefixes align.
        for ((out_word, in_word), ks_word) in out_words.iter_mut().zip(in_words).zip(ks_words) {
            let xored = u64::from_le_bytes(*in_word) ^ u64::from_le_bytes(*ks_word);
            *out_word = xored.to_le_bytes();
        }
        let offset = in_words.len().wrapping_mul(8);
        if let Some(ks_tail) = keystream.get(offset..) {
            // reason: `out_tail` and `in_tail` have equal length <= `ks_tail.len()`.
            for ((out_byte, in_byte), ks_byte) in out_tail.iter_mut().zip(in_tail).zip(ks_tail) {
                *out_byte = in_byte ^ ks_byte;
            }
        }
    }

    /// Wipes the round keys and the state.
    pub(crate) fn wipe(&mut self) {
        wipe_words(self.round_keys.as_flattened_mut());
        wipe_words(&mut self.state);
    }

    /// Expands `key` into the 15 bitsliced round keys.
    pub(crate) fn initialize(&mut self, key: &[u8; aes::KEY_BYTES]) {
        let mut raw = [0_u32; aes::ROUND_KEYS * aes::ROUND_KEY_WORDS];
        let (key_words, _) = key.as_chunks::<{ aes::WORD_BYTES }>();
        // reason: `key_words` has `KEY_WORDS = 8` elements, fitting the front of `raw`.
        for (word, bytes) in raw.iter_mut().zip(key_words) {
            *word = u32::from_le_bytes(*bytes);
        }
        let mut round_constant = aes::FIRST_ROUND_CONSTANT;
        let mut rest: &mut [u32] = &mut raw;
        // Bound: each pass consumes up to `KEY_WORDS` words, stopping after 52 derived words.
        'expand: while !rest.is_empty() {
            for kind in aes::KEY_WORD_KINDS {
                let Some((earlier, after)) = mem::take(&mut rest).split_first_mut() else {
                    break 'expand;
                };
                let Some([.., last, target]) = after.first_chunk_mut::<{ aes::KEY_WORDS }>() else {
                    break 'expand;
                };
                match kind {
                    KeyWordKind::Plain => *target = *earlier ^ *last,
                    KeyWordKind::RotateSubstitute => {
                        let sub = sub_word(last.rotate_right(aes::BYTE_BITS), &mut self.state);
                        *target = *earlier ^ sub ^ u32::from(round_constant);
                        round_constant <<= 1_u32;
                    }
                    KeyWordKind::Substitute => {
                        let sub = sub_word(*last, &mut self.state);
                        *target = *earlier ^ sub;
                    }
                }
                rest = after;
            }
        }
        let (raw_keys, _) = raw.as_chunks::<{ aes::ROUND_KEY_WORDS }>();
        // reason: `raw_keys` and `self.round_keys` both hold `ROUND_KEYS = 15` round keys.
        for (round_key, &[w0, w1, w2, w3]) in self.round_keys.iter_mut().zip(raw_keys) {
            let p0 = duplicate_bits(w0);
            let p1 = duplicate_bits(w1);
            let p2 = duplicate_bits(w2);
            let p3 = duplicate_bits(w3);
            *round_key = [p0, p0, p1, p1, p2, p2, p3, p3];
            ortho(round_key);
        }
        raw.zeroize();
    }

    /// Encrypts four blocks into `self.state`.
    pub(crate) fn encrypt_batch(&mut self, blocks: &[[u8; aes::BLOCK_BYTES]; aes::BATCH_BLOCKS]) {
        load_quad(blocks, &mut self.state);
        self.encrypt_state();
    }

    /// Encrypts two blocks into the first two lanes of `self.state`.
    pub(crate) fn encrypt_pair(
        &mut self,
        first: [u8; aes::BLOCK_BYTES],
        second: [u8; aes::BLOCK_BYTES],
    ) {
        self.encrypt_batch(&[first, second, [0; aes::BLOCK_BYTES], [0; aes::BLOCK_BYTES]]);
    }

    /// Runs the fourteen AES-256 rounds over `self.state`.
    // reason: keeps the 14-round AES-256 body compiled once rather than duplicated per caller.
    #[inline(never)]
    fn encrypt_state(&mut self) {
        let Self { round_keys, state } = self;
        let [first, middle @ .., last] = round_keys;
        ortho(state);
        add_round_key(first, state);
        for round_key in middle {
            sbox(state);
            shift_rows(state);
            mix_columns(state);
            add_round_key(round_key, state);
        }
        sbox(state);
        shift_rows(state);
        add_round_key(last, state);
        ortho(state);
    }
}

/// Wipes `words` with `Zeroize`.
// reason: 1 out-of-line wipe avoids unrolling stores at every call site.
#[inline(never)]
fn wipe_words(words: &mut [u64]) {
    words.zeroize();
}

/// XORs a full four-block batch directly from the bitsliced state into `output` without a
/// keystream stack buffer.
fn xor_full_batch(
    state: &[u64; aes::STATE_WORDS],
    input: &[u8; aes::BATCH_BYTES],
    output: &mut [u8; aes::BATCH_BYTES],
) {
    let [ib0, ib1, ib2, ib3] = input.as_chunks::<{ aes::BLOCK_BYTES }>().0 else { return };
    let [ob0, ob1, ob2, ob3] = output.as_chunks_mut::<{ aes::BLOCK_BYTES }>().0 else { return };
    let (pairs, _) = state.as_chunks::<2>();
    let (iw0, _) = ib0.as_chunks::<{ aes::WORD_BYTES }>();
    let (iw1, _) = ib1.as_chunks::<{ aes::WORD_BYTES }>();
    let (iw2, _) = ib2.as_chunks::<{ aes::WORD_BYTES }>();
    let (iw3, _) = ib3.as_chunks::<{ aes::WORD_BYTES }>();
    let (ow0, _) = ob0.as_chunks_mut::<{ aes::WORD_BYTES }>();
    let (ow1, _) = ob1.as_chunks_mut::<{ aes::WORD_BYTES }>();
    let (ow2, _) = ob2.as_chunks_mut::<{ aes::WORD_BYTES }>();
    let (ow3, _) = ob3.as_chunks_mut::<{ aes::WORD_BYTES }>();
    // reason: `ow0` and `iw0` both hold 4 column words of block 0.
    let lane0 = ow0.iter_mut().zip(iw0);
    // reason: `ow1` and `iw1` both hold 4 column words of block 1.
    let lane1 = ow1.iter_mut().zip(iw1);
    // reason: `ow2` and `iw2` both hold 4 column words of block 2.
    let lane2 = ow2.iter_mut().zip(iw2);
    // reason: `ow3` and `iw3` both hold 4 column words of block 3.
    let lane3 = ow3.iter_mut().zip(iw3);
    // reason: `pairs` has 4 column pairs matching the 4 words of each of the 4 blocks.
    for ((((&[p01, p23], (o0, i0)), (o1, i1)), (o2, i2)), (o3, i3)) in
        pairs.iter().zip(lane0).zip(lane1).zip(lane2).zip(lane3)
    {
        let (k0, k1) = deinterleave(p01);
        let (k2, k3) = deinterleave(p23);
        *o0 = (u32::from_le_bytes(*i0) ^ k0).to_le_bytes();
        *o1 = (u32::from_le_bytes(*i1) ^ k1).to_le_bytes();
        *o2 = (u32::from_le_bytes(*i2) ^ k2).to_le_bytes();
        *o3 = (u32::from_le_bytes(*i3) ^ k3).to_le_bytes();
    }
}

/// Applies the AES S-box to each byte of `word` via `sbox`.
fn sub_word(word: u32, state: &mut [u64; aes::STATE_WORDS]) -> u32 {
    let interleaved = duplicate_bits(word);
    state.fill(interleaved);
    ortho(state);
    sbox(state);
    ortho(state);
    let [first, ..] = *state;
    compact_bits(first)
}

/// Spreads the 32 bits of `value` into the even bit positions `0, 2, ..., 62`.
fn spread_bits(value: u32) -> u64 {
    let mut wide = u64::from(value);
    wide = (wide | (wide << 16_u32)) & 0x0000_FFFF_0000_FFFF;
    wide = (wide | (wide << 8_u32)) & 0x00FF_00FF_00FF_00FF;
    wide = (wide | (wide << 4_u32)) & 0x0F0F_0F0F_0F0F_0F0F;
    wide = (wide | (wide << 2_u32)) & 0x3333_3333_3333_3333;
    (wide | (wide << 1_u32)) & 0x5555_5555_5555_5555
}

/// Places each bit of `value` at both its even and odd interleaved positions.
fn duplicate_bits(value: u32) -> u64 {
    let spread = spread_bits(value);
    spread | (spread << 1_u32)
}

/// Interleaves `even` into even bit positions and `odd` into odd bit positions.
fn interleave(even: u32, odd: u32) -> u64 {
    spread_bits(even) | (spread_bits(odd) << 1_u32)
}

/// Extracts the even bit positions `0, 2, ..., 62` into a 32-bit word.
fn compact_bits(value: u64) -> u32 {
    let mut wide = value & 0x5555_5555_5555_5555;
    wide = (wide | (wide >> 1_u32)) & 0x3333_3333_3333_3333;
    wide = (wide | (wide >> 2_u32)) & 0x0F0F_0F0F_0F0F_0F0F;
    wide = (wide | (wide >> 4_u32)) & 0x00FF_00FF_00FF_00FF;
    wide = (wide | (wide >> 8_u32)) & 0x0000_FFFF_0000_FFFF;
    cast::truncate_u64_to_u32(wide | (wide >> 16_u32))
}

/// Deinterleaves even and odd bit positions into `(even, odd)`.
fn deinterleave(value: u64) -> (u32, u32) {
    (compact_bits(value), compact_bits(value >> 1_u32))
}

/// Loads four 16-byte blocks into the 64-bit interleaved state.
fn load_quad(
    blocks: &[[u8; aes::BLOCK_BYTES]; aes::BATCH_BLOCKS],
    state: &mut [u64; aes::STATE_WORDS],
) {
    let [b0, b1, b2, b3] = blocks;
    let (w0s, _) = b0.as_chunks::<{ aes::WORD_BYTES }>();
    let (w1s, _) = b1.as_chunks::<{ aes::WORD_BYTES }>();
    let (w2s, _) = b2.as_chunks::<{ aes::WORD_BYTES }>();
    let (w3s, _) = b3.as_chunks::<{ aes::WORD_BYTES }>();
    let (pairs, _) = state.as_chunks_mut::<2>();
    // reason: each block holds 4 column words, filling 4 pairs of interleaved state words.
    for ((((pair, w0), w1), w2), w3) in pairs.iter_mut().zip(w0s).zip(w1s).zip(w2s).zip(w3s) {
        pair[0] = interleave(u32::from_le_bytes(*w0), u32::from_le_bytes(*w1));
        pair[1] = interleave(u32::from_le_bytes(*w2), u32::from_le_bytes(*w3));
    }
}

/// Exchanges the `high` bits of `low_word` with the `low` bits of `high_word`, `SHIFT` apart.
fn swap_n<const SHIFT: u32>(low: u64, high: u64, low_word: &mut u64, high_word: &mut u64) {
    let first = *low_word;
    let second = *high_word;
    *low_word = (first & low) | ((second & low) << SHIFT);
    *high_word = ((first & high) >> SHIFT) | (second & high);
}

/// Self-inverse transposition between interleaved bytes and 64-bit bit planes.
fn ortho(state: &mut [u64; aes::STATE_WORDS]) {
    let [q0, q1, q2, q3, q4, q5, q6, q7] = state;
    swap_n::<2>(LOW_PAIRS, HIGH_PAIRS, q0, q1);
    swap_n::<2>(LOW_PAIRS, HIGH_PAIRS, q2, q3);
    swap_n::<2>(LOW_PAIRS, HIGH_PAIRS, q4, q5);
    swap_n::<2>(LOW_PAIRS, HIGH_PAIRS, q6, q7);
    swap_n::<4>(LOW_NIBBLES, HIGH_NIBBLES, q0, q2);
    swap_n::<4>(LOW_NIBBLES, HIGH_NIBBLES, q1, q3);
    swap_n::<4>(LOW_NIBBLES, HIGH_NIBBLES, q4, q6);
    swap_n::<4>(LOW_NIBBLES, HIGH_NIBBLES, q5, q7);
    swap_n::<8>(LOW_BYTES, HIGH_BYTES, q0, q4);
    swap_n::<8>(LOW_BYTES, HIGH_BYTES, q1, q5);
    swap_n::<8>(LOW_BYTES, HIGH_BYTES, q2, q6);
    swap_n::<8>(LOW_BYTES, HIGH_BYTES, q3, q7);
}

/// XORs the bitsliced round key into `state`.
fn add_round_key(round_key: &[u64; aes::STATE_WORDS], state: &mut [u64; aes::STATE_WORDS]) {
    // reason: both arrays hold `STATE_WORDS = 8` bit planes.
    for (word, key) in state.iter_mut().zip(round_key) {
        *word ^= key;
    }
}

/// `ShiftRows` across all four blocks in each 64-bit bit plane.
fn shift_rows(state: &mut [u64; aes::STATE_WORDS]) {
    for word in state {
        let plane = *word;
        *word = (plane & ROW_0)
            | ((plane & ROW_1_DOWN) >> SHIFT_ONE_COLUMN)
            | ((plane & ROW_1_UP) << SHIFT_THREE_COLUMNS)
            | ((plane & ROW_2_DOWN) >> SHIFT_TWO_COLUMNS)
            | ((plane & ROW_2_UP) << SHIFT_TWO_COLUMNS)
            | ((plane & ROW_3_DOWN) >> SHIFT_THREE_COLUMNS)
            | ((plane & ROW_3_UP) << SHIFT_ONE_COLUMN);
    }
}

/// `MixColumns` across all four blocks in the 64-bit bit planes.
fn mix_columns(state: &mut [u64; aes::STATE_WORDS]) {
    let [q0, q1, q2, q3, q4, q5, q6, q7] = *state;
    let r0 = q0.rotate_right(ROW_BITS);
    let r1 = q1.rotate_right(ROW_BITS);
    let r2 = q2.rotate_right(ROW_BITS);
    let r3 = q3.rotate_right(ROW_BITS);
    let r4 = q4.rotate_right(ROW_BITS);
    let r5 = q5.rotate_right(ROW_BITS);
    let r6 = q6.rotate_right(ROW_BITS);
    let r7 = q7.rotate_right(ROW_BITS);
    *state = [
        q7 ^ r7 ^ r0 ^ (q0 ^ r0).rotate_right(TWO_ROW_BITS),
        q0 ^ r0 ^ q7 ^ r7 ^ r1 ^ (q1 ^ r1).rotate_right(TWO_ROW_BITS),
        q1 ^ r1 ^ r2 ^ (q2 ^ r2).rotate_right(TWO_ROW_BITS),
        q2 ^ r2 ^ q7 ^ r7 ^ r3 ^ (q3 ^ r3).rotate_right(TWO_ROW_BITS),
        q3 ^ r3 ^ q7 ^ r7 ^ r4 ^ (q4 ^ r4).rotate_right(TWO_ROW_BITS),
        q4 ^ r4 ^ r5 ^ (q5 ^ r5).rotate_right(TWO_ROW_BITS),
        q5 ^ r5 ^ r6 ^ (q6 ^ r6).rotate_right(TWO_ROW_BITS),
        q6 ^ r6 ^ r7 ^ (q7 ^ r7).rotate_right(TWO_ROW_BITS),
    ];
}

/// Boyar-Peralta bitsliced AES S-box over 64 parallel bytes in `[u64; 8]`.
#[expect(clippy::too_many_lines, reason = "straight-line 113-gate Boyar-Peralta S-box circuit")]
fn sbox(state: &mut [u64; aes::STATE_WORDS]) {
    let [x7, x6, x5, x4, x3, x2, x1, x0] = *state;
    let y14 = x3 ^ x5;
    let y13 = x0 ^ x6;
    let y9 = x0 ^ x3;
    let y8 = x0 ^ x5;
    let t0 = x1 ^ x2;
    let y1 = t0 ^ x7;
    let y4 = y1 ^ x3;
    let y12 = y13 ^ y14;
    let y2 = y1 ^ x0;
    let y5 = y1 ^ x6;
    let y3 = y5 ^ y8;
    let t1 = x4 ^ y12;
    let y15 = t1 ^ x5;
    let y20 = t1 ^ x1;
    let y6 = y15 ^ x7;
    let y10 = y15 ^ t0;
    let y11 = y20 ^ y9;
    let y7 = x7 ^ y11;
    let y17 = y10 ^ y11;
    let y19 = y10 ^ y8;
    let y16 = t0 ^ y11;
    let y21 = y13 ^ y16;
    let y18 = x0 ^ y16;

    let t2 = y12 & y15;
    let t3 = y3 & y6;
    let t4 = t3 ^ t2;
    let t5 = y4 & x7;
    let t6 = t5 ^ t2;
    let t7 = y13 & y16;
    let t8 = y5 & y1;
    let t9 = t8 ^ t7;
    let t10 = y2 & y7;
    let t11 = t10 ^ t7;
    let t12 = y9 & y11;
    let t13 = y14 & y17;
    let t14 = t13 ^ t12;
    let t15 = y8 & y10;
    let t16 = t15 ^ t12;
    let t17 = t4 ^ t14;
    let t18 = t6 ^ t16;
    let t19 = t9 ^ t14;
    let t20 = t11 ^ t16;
    let t21 = t17 ^ y20;
    let t22 = t18 ^ y19;
    let t23 = t19 ^ y21;
    let t24 = t20 ^ y18;
    let t25 = t21 ^ t22;
    let t26 = t21 & t23;
    let t27 = t24 ^ t26;
    let t28 = t25 & t27;
    let t29 = t28 ^ t22;
    let t30 = t23 ^ t24;
    let t31 = t22 ^ t26;
    let t32 = t31 & t30;
    let t33 = t32 ^ t24;
    let t34 = t23 ^ t33;
    let t35 = t27 ^ t33;
    let t36 = t24 & t35;
    let t37 = t36 ^ t34;
    let t38 = t27 ^ t36;
    let t39 = t29 & t38;
    let t40 = t25 ^ t39;
    let t41 = t40 ^ t37;
    let t42 = t29 ^ t33;
    let t43 = t29 ^ t40;
    let t44 = t33 ^ t37;
    let t45 = t42 ^ t41;

    let z0 = t44 & y15;
    let z1 = t37 & y6;
    let z2 = t33 & x7;
    let z3 = t43 & y16;
    let z4 = t40 & y1;
    let z5 = t29 & y7;
    let z6 = t42 & y11;
    let z7 = t45 & y17;
    let z8 = t41 & y10;
    let z9 = t44 & y12;
    let z10 = t37 & y3;
    let z11 = t33 & y4;
    let z12 = t43 & y13;
    let z13 = t40 & y5;
    let z14 = t29 & y2;
    let z15 = t42 & y9;
    let z16 = t45 & y14;
    let z17 = t41 & y8;

    let t46 = z15 ^ z16;
    let t47 = z10 ^ z11;
    let t48 = z5 ^ z13;
    let t49 = z9 ^ z10;
    let t50 = z2 ^ z12;
    let t51 = z2 ^ z5;
    let t52 = z7 ^ z8;
    let t53 = z0 ^ z3;
    let t54 = z6 ^ z7;
    let t55 = z16 ^ z17;
    let t56 = z12 ^ t48;
    let t57 = t50 ^ t53;
    let t58 = z4 ^ t46;
    let t59 = z3 ^ t54;
    let t60 = t46 ^ t57;
    let t61 = z14 ^ t57;
    let t62 = t52 ^ t58;
    let t63 = t49 ^ t58;
    let t64 = z4 ^ t59;
    let t65 = t61 ^ t62;
    let t66 = z1 ^ t63;
    let s0 = t59 ^ t63;
    let s6 = t56 ^ !t62;
    let s7 = t48 ^ !t60;
    let t67 = t64 ^ t65;
    let s3 = t53 ^ t66;
    let s4 = t51 ^ t66;
    let s5 = t47 ^ t65;
    let s1 = t64 ^ !s3;
    let s2 = t55 ^ !t67;

    *state = [s7, s6, s5, s4, s3, s2, s1, s0];
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Returns a state filled with `mark` for wipe tests.
    pub(crate) const fn filled(mark: u64) -> Aes256 {
        Aes256 {
            round_keys: [[mark; aes::STATE_WORDS]; aes::ROUND_KEYS],
            state: [mark; aes::STATE_WORDS],
        }
    }

    /// Returns whether every word of `aes` equals `expected`.
    pub(crate) fn all_words_eq(aes: &Aes256, expected: u64) -> bool {
        aes.round_keys.as_flattened().iter().chain(&aes.state).all(|word| *word == expected)
    }

    /// Applies the bitsliced S-box to a batch of four input blocks into `output`.
    pub(crate) fn apply_sbox_batch(
        aes: &mut Aes256,
        blocks: &[[u8; aes::BLOCK_BYTES]; aes::BATCH_BLOCKS],
        output: &mut [u8; aes::BATCH_BYTES],
    ) {
        load_quad(blocks, &mut aes.state);
        ortho(&mut aes.state);
        sbox(&mut aes.state);
        ortho(&mut aes.state);
        aes.xor_keystream(&[0; aes::BATCH_BYTES], output);
    }
}
