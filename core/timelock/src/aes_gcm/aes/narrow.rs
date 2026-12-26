//! 32-bit two-block bitsliced AES-256 (`BearSSL` `aes_ct`).

use core::mem;

use zeroize::Zeroize as _;

use crate::aes_gcm::aes::{self, KeyWordKind};

/// Blocks that the 32-bit circuit encrypts at once.
const LANES: usize = 2;

/// Bits of a half word: the second rotation of 32-bit `MixColumns`.
const HALF_WORD_BITS: u32 = 16;

/// Even bits mask for 32-bit `ortho`.
const EVEN_BITS: u32 = 0x5555_5555;
/// Odd bits mask.
const ODD_BITS: u32 = 0xAAAA_AAAA;
/// Low bit pairs mask.
const LOW_PAIRS: u32 = 0x3333_3333;
/// High bit pairs mask.
const HIGH_PAIRS: u32 = 0xCCCC_CCCC;
/// Low nibbles mask.
const LOW_NIBBLES: u32 = 0x0F0F_0F0F;
/// High nibbles mask.
const HIGH_NIBBLES: u32 = 0xF0F0_F0F0;

/// Row 0 mask for 32-bit `ShiftRows`.
const ROW_0: u32 = 0x0000_00FF;
/// Row 1 down mask.
const ROW_1_DOWN: u32 = 0x0000_FC00;
/// Row 1 up mask.
const ROW_1_UP: u32 = 0x0000_0300;
/// Row 2 down mask.
const ROW_2_DOWN: u32 = 0x00F0_0000;
/// Row 2 up mask.
const ROW_2_UP: u32 = 0x000F_0000;
/// Row 3 down mask.
const ROW_3_DOWN: u32 = 0xC000_0000;
/// Row 3 up mask.
const ROW_3_UP: u32 = 0x3F00_0000;

/// The rotation of row 1 by one column of two bits.
const SHIFT_ONE_COLUMN: u32 = 2;
/// The rotation of row 2 by two columns of two bits.
const SHIFT_TWO_COLUMNS: u32 = 4;
/// The rotation of row 3 by three columns of two bits.
const SHIFT_THREE_COLUMNS: u32 = 6;

/// The round keys of one AES-256 key and the bitsliced state of two blocks.
pub(crate) struct Aes256 {
    /// The round keys, each compressed to four words of interleaved bits.
    round_keys: [[u32; aes::ROUND_KEY_WORDS]; aes::ROUND_KEYS],
    /// The bitsliced state of two blocks.
    state: [u32; aes::STATE_WORDS],
}

impl Aes256 {
    /// The zero value, to be written in its place.
    pub(crate) const EMPTY: Self = Self {
        round_keys: [[0; aes::ROUND_KEY_WORDS]; aes::ROUND_KEYS],
        state: [0; aes::STATE_WORDS],
    };

    /// Writes the two encrypted blocks of `self.state` into `first` and `second`.
    pub(crate) fn write_pair(
        &self,
        first: &mut [u8; aes::BLOCK_BYTES],
        second: &mut [u8; aes::BLOCK_BYTES],
    ) {
        let (pairs, _) = self.state.as_chunks::<LANES>();
        let (first_words, _) = first.as_chunks_mut::<{ aes::WORD_BYTES }>();
        let (second_words, _) = second.as_chunks_mut::<{ aes::WORD_BYTES }>();
        // reason: `pairs` holds 4 pairs and each block holds 4 words.
        for ((&[even, odd], first_word), second_word) in
            pairs.iter().zip(first_words).zip(second_words)
        {
            *first_word = even.to_le_bytes();
            *second_word = odd.to_le_bytes();
        }
    }

    /// XORs `input` with up to two encrypted blocks from `self.state` into `output`.
    pub(crate) fn xor_keystream(&self, input: &[u8], output: &mut [u8]) {
        let (pairs, _) = self.state.as_chunks::<LANES>();
        let first = pairs.iter().map(|&[even, _]| even);
        let second = pairs.iter().map(|&[_, odd]| odd);
        let keystream = first.chain(second).flat_map(u32::to_le_bytes);
        // reason: `output` and `input` have equal length <= 32 bytes.
        for ((byte, input_byte), key_byte) in output.iter_mut().zip(input).zip(keystream) {
            *byte = input_byte ^ key_byte;
        }
    }

    /// Wipes the round keys and the state.
    pub(crate) fn wipe(&mut self) {
        wipe_words(self.round_keys.as_flattened_mut());
        wipe_words(&mut self.state);
    }

    /// Expands `key` into the 15 compressed round keys.
    pub(crate) fn initialize(&mut self, key: &[u8; aes::KEY_BYTES]) {
        let Self { round_keys, state } = self;
        let [first, second, ..] = round_keys;
        let (key_words, _) = key.as_chunks::<{ aes::WORD_BYTES }>();
        // reason: a key holds eight words, matching the first two round keys.
        for (word, bytes) in first.iter_mut().chain(second.iter_mut()).zip(key_words) {
            *word = u32::from_le_bytes(*bytes);
        }
        let mut round_constant = aes::FIRST_ROUND_CONSTANT;
        let mut rest: &mut [u32] = round_keys.as_flattened_mut();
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
                        state.fill(last.rotate_right(aes::BYTE_BITS));
                        ortho(state);
                        sbox(state);
                        ortho(state);
                        let [substituted, ..] = *state;
                        *target = *earlier ^ substituted ^ u32::from(round_constant);
                        round_constant <<= 1_u32;
                    }
                    KeyWordKind::Substitute => {
                        state.fill(*last);
                        ortho(state);
                        sbox(state);
                        ortho(state);
                        let [substituted, ..] = *state;
                        *target = *earlier ^ substituted;
                    }
                }
                rest = after;
            }
        }
        for round_key in round_keys {
            let (pairs, _) = state.as_chunks_mut::<LANES>();
            // reason: `pairs` and `round_key` both hold 4 words.
            for (pair, word) in pairs.iter_mut().zip(*round_key) {
                *pair = [word, word];
            }
            ortho(state);
            let (transposed, _) = state.as_chunks::<LANES>();
            // reason: `transposed` and `round_key` both hold 4 words.
            for (word, &[even, odd]) in round_key.iter_mut().zip(transposed) {
                *word = (even & EVEN_BITS) | (odd & ODD_BITS);
            }
        }
    }

    /// Encrypts two blocks into `self.state`.
    pub(crate) fn encrypt_batch(&mut self, blocks: &[[u8; aes::BLOCK_BYTES]; aes::BATCH_BLOCKS]) {
        let [first, second] = *blocks;
        self.encrypt_pair(first, second);
    }

    /// Encrypts two blocks into `self.state`.
    pub(crate) fn encrypt_pair(
        &mut self,
        first: [u8; aes::BLOCK_BYTES],
        second: [u8; aes::BLOCK_BYTES],
    ) {
        load_pair(first, second, &mut self.state);
        self.encrypt_state();
    }

    /// Runs the fourteen AES-256 rounds over `self.state`.
    // reason: keeps the 14-round AES-256 body compiled once on M33 to save flash.
    #[inline(never)]
    fn encrypt_state(&mut self) {
        let Self { round_keys, state } = self;
        let [first, middle @ .., last] = round_keys;
        ortho(state);
        add_round_key(*first, state);
        for round_key in middle {
            sbox(state);
            shift_rows(state);
            mix_columns(state);
            add_round_key(*round_key, state);
        }
        sbox(state);
        shift_rows(state);
        add_round_key(*last, state);
        ortho(state);
    }
}

/// Wipes `words` with `Zeroize`.
// reason: 1 out-of-line wipe avoids unrolling stores at every caller on Cortex-M33.
#[inline(never)]
fn wipe_words(words: &mut [u32]) {
    words.zeroize();
}

/// Loads two 16-byte blocks into the 32-bit interleaved state.
fn load_pair(
    first: [u8; aes::BLOCK_BYTES],
    second: [u8; aes::BLOCK_BYTES],
    state: &mut [u32; aes::STATE_WORDS],
) {
    let (pairs, _) = state.as_chunks_mut::<LANES>();
    let (first_words, _) = first.as_chunks::<{ aes::WORD_BYTES }>();
    let (second_words, _) = second.as_chunks::<{ aes::WORD_BYTES }>();
    // reason: `pairs` holds 4 pairs and each block holds 4 words.
    for ((pair, first_word), second_word) in pairs.iter_mut().zip(first_words).zip(second_words) {
        *pair = [u32::from_le_bytes(*first_word), u32::from_le_bytes(*second_word)];
    }
}

/// XORs a compressed round key into `state`.
fn add_round_key(round_key: [u32; aes::ROUND_KEY_WORDS], state: &mut [u32; aes::STATE_WORDS]) {
    let (pairs, _) = state.as_chunks_mut::<LANES>();
    // reason: `pairs` holds 4 pairs matching the 4 round-key words.
    for ([even_word, odd_word], compressed) in pairs.iter_mut().zip(round_key) {
        let even = compressed & EVEN_BITS;
        let odd = compressed & ODD_BITS;
        *even_word ^= even | (even << 1_u32);
        *odd_word ^= odd | (odd >> 1_u32);
    }
}

/// Exchanges the `high` bits of `low_word` with the `low` bits of `high_word`, `SHIFT` apart.
fn swap_n<const SHIFT: u32>(low: u32, high: u32, low_word: &mut u32, high_word: &mut u32) {
    let first = *low_word;
    let second = *high_word;
    *low_word = (first & low) | ((second & low) << SHIFT);
    *high_word = ((first & high) >> SHIFT) | (second & high);
}

/// Self-inverse transposition between bytes and 32-bit bit planes.
fn ortho(state: &mut [u32; aes::STATE_WORDS]) {
    let [q0, q1, q2, q3, q4, q5, q6, q7] = state;
    swap_n::<1>(EVEN_BITS, ODD_BITS, q0, q1);
    swap_n::<1>(EVEN_BITS, ODD_BITS, q2, q3);
    swap_n::<1>(EVEN_BITS, ODD_BITS, q4, q5);
    swap_n::<1>(EVEN_BITS, ODD_BITS, q6, q7);
    swap_n::<2>(LOW_PAIRS, HIGH_PAIRS, q0, q2);
    swap_n::<2>(LOW_PAIRS, HIGH_PAIRS, q1, q3);
    swap_n::<2>(LOW_PAIRS, HIGH_PAIRS, q4, q6);
    swap_n::<2>(LOW_PAIRS, HIGH_PAIRS, q5, q7);
    swap_n::<4>(LOW_NIBBLES, HIGH_NIBBLES, q0, q4);
    swap_n::<4>(LOW_NIBBLES, HIGH_NIBBLES, q1, q5);
    swap_n::<4>(LOW_NIBBLES, HIGH_NIBBLES, q2, q6);
    swap_n::<4>(LOW_NIBBLES, HIGH_NIBBLES, q3, q7);
}

/// `ShiftRows` on every 32-bit bit plane.
fn shift_rows(state: &mut [u32; aes::STATE_WORDS]) {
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

/// `MixColumns` on the 32-bit bit planes.
fn mix_columns(state: &mut [u32; aes::STATE_WORDS]) {
    let [q0, q1, q2, q3, q4, q5, q6, q7] = *state;
    let r0 = q0.rotate_right(aes::BYTE_BITS);
    let r1 = q1.rotate_right(aes::BYTE_BITS);
    let r2 = q2.rotate_right(aes::BYTE_BITS);
    let r3 = q3.rotate_right(aes::BYTE_BITS);
    let r4 = q4.rotate_right(aes::BYTE_BITS);
    let r5 = q5.rotate_right(aes::BYTE_BITS);
    let r6 = q6.rotate_right(aes::BYTE_BITS);
    let r7 = q7.rotate_right(aes::BYTE_BITS);
    *state = [
        q7 ^ r7 ^ r0 ^ (q0 ^ r0).rotate_right(HALF_WORD_BITS),
        q0 ^ r0 ^ q7 ^ r7 ^ r1 ^ (q1 ^ r1).rotate_right(HALF_WORD_BITS),
        q1 ^ r1 ^ r2 ^ (q2 ^ r2).rotate_right(HALF_WORD_BITS),
        q2 ^ r2 ^ q7 ^ r7 ^ r3 ^ (q3 ^ r3).rotate_right(HALF_WORD_BITS),
        q3 ^ r3 ^ q7 ^ r7 ^ r4 ^ (q4 ^ r4).rotate_right(HALF_WORD_BITS),
        q4 ^ r4 ^ r5 ^ (q5 ^ r5).rotate_right(HALF_WORD_BITS),
        q5 ^ r5 ^ r6 ^ (q6 ^ r6).rotate_right(HALF_WORD_BITS),
        q6 ^ r6 ^ r7 ^ (q7 ^ r7).rotate_right(HALF_WORD_BITS),
    ];
}

/// Boyar-Peralta bitsliced AES S-box over 32 parallel bytes in `[u32; 8]`.
// reason: kept out of line so key schedule and round loop share 1 S-box body on M33.
#[inline(never)]
#[expect(clippy::too_many_lines, reason = "straight-line 113-gate Boyar-Peralta S-box circuit")]
fn sbox(state: &mut [u32; aes::STATE_WORDS]) {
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
    pub(crate) const fn filled(mark: u32) -> Aes256 {
        Aes256 {
            round_keys: [[mark; aes::ROUND_KEY_WORDS]; aes::ROUND_KEYS],
            state: [mark; aes::STATE_WORDS],
        }
    }

    /// Returns whether every word of `aes` equals `expected`.
    pub(crate) fn all_words_eq(aes: &Aes256, expected: u32) -> bool {
        aes.round_keys.as_flattened().iter().chain(&aes.state).all(|word| *word == expected)
    }

    /// Applies the bitsliced S-box to a batch of two input blocks into `output`.
    pub(crate) fn apply_sbox_batch(
        aes: &mut Aes256,
        blocks: &[[u8; aes::BLOCK_BYTES]; aes::BATCH_BLOCKS],
        output: &mut [u8; aes::BATCH_BYTES],
    ) {
        let [first, second] = *blocks;
        load_pair(first, second, &mut aes.state);
        ortho(&mut aes.state);
        sbox(&mut aes.state);
        ortho(&mut aes.state);
        aes.xor_keystream(&[0; aes::BATCH_BYTES], output);
    }
}
