//! The `ChaCha20` block function and keystream of RFC 8439, and `HChaCha20` of the `XChaCha` draft.

use zeroize::Zeroizing;

/// Bytes of a key.
pub(crate) const KEY_BYTES: usize = 32;

/// Bytes of the `HChaCha20` nonce: the first 16 bytes of an `XChaCha20` nonce.
pub(crate) const HCHACHA_NONCE_BYTES: usize = 16;

/// Bytes of the `ChaCha20` nonce after the zero word: the last 8 bytes of an `XChaCha20` nonce.
pub(crate) const NONCE_BYTES: usize = 8;

/// Bytes of one keystream block.
pub(crate) const BLOCK_BYTES: usize = 64;

/// Words of the state.
const WORDS: usize = 16;

/// Bytes of one word.
const WORD_BYTES: usize = 4;

/// Words of the state after the constants and the key: the counter and nonce words.
const TAIL_WORDS: usize = 4;

/// Rounds of the block function, as pairs of a column round and a diagonal round.
const DOUBLE_ROUNDS: usize = 10;

/// The constant "expand 32-byte k" as four little-endian words.
const SIGMA: [u32; LINE_WORDS] = [0x6170_7865, 0x3320_646E, 0x7962_2D32, 0x6B20_6574];

/// Words of one column or diagonal of the state.
const LINE_WORDS: usize = 4;

/// The rotations of the quarter round.
const ROTATIONS: [u32; LINE_WORDS] = [16, 12, 8, 7];

/// Blocks interleaved per vectorized pass on 64-bit targets.
#[cfg(target_pointer_width = "64")]
const LANES: usize = 4;

/// Writes `HChaCha20` of `key` and `nonce` into `output`: the first and last rows of the state after
/// the rounds, with no addition of the input.
pub(crate) fn hchacha20(
    key: &[u8; KEY_BYTES],
    nonce: [u8; HCHACHA_NONCE_BYTES],
    output: &mut [u8; KEY_BYTES],
) {
    let mut state = Zeroizing::new([0_u32; WORDS]);
    initialize(&mut state, key, words(&nonce));
    rounds(&mut state);
    let [h0, h1, h2, h3, _, _, _, _, _, _, _, _, t0, t1, t2, t3] = &*state;
    let (slots, _) = output.as_chunks_mut::<WORD_BYTES>();
    // reason: a key holds eight words, the first and last rows of the state.
    for (slot, word) in slots.iter_mut().zip([h0, h1, h2, h3, t0, t1, t2, t3]) {
        *slot = word.to_le_bytes();
    }
}

/// Writes into `output` the exclusive or of `input` with the keystream of `key` and `nonce` from
/// block `counter` on. The caller passes two slices of the same length, at most
/// `64 * (2^32 - counter)` bytes.
pub(crate) fn xor_stream(
    input: &[u8],
    key: &[u8; KEY_BYTES],
    nonce: [u8; NONCE_BYTES],
    counter: u32,
    output: &mut [u8],
) {
    let [first, second] = words(&nonce);
    let mut initial = Zeroizing::new([0_u32; WORDS]);
    initialize(&mut initial, key, [counter, 0, first, second]);
    let (input_blocks, input_tail) = input.as_chunks::<BLOCK_BYTES>();
    let (output_blocks, output_tail) = output.as_chunks_mut::<BLOCK_BYTES>();
    let (input_blocks, output_blocks) = xor_quads(&mut initial, input_blocks, output_blocks);

    let mut state = Zeroizing::new([0_u32; WORDS]);
    // reason: the caller passes two slices of the same length, so both have as many full blocks.
    for (output_block, input_block) in output_blocks.iter_mut().zip(input_blocks) {
        *state = *initial;
        rounds(&mut state);
        xor_block_words(&state, &initial, input_block, output_block);
        // reason: the caller bounds the length to the blocks from `counter` to the last counter,
        // so only the counter after the last block wraps, and it is never used.
        let [.., block_counter, _, _, _] = &mut *initial;
        *block_counter = block_counter.wrapping_add(1);
    }
    if !output_tail.is_empty() {
        *state = *initial;
        rounds(&mut state);
        let mut keystream = Zeroizing::new([0_u8; BLOCK_BYTES]);
        write_block(&state, &initial, &mut keystream);
        // reason: `output_tail` and `input_tail` have equal length `< BLOCK_BYTES`.
        for ((byte, input_byte), key_byte) in
            output_tail.iter_mut().zip(input_tail).zip(keystream.iter())
        {
            *byte = input_byte ^ key_byte;
        }
    }
}

/// Processes full 4-block chunks in parallel lanes on 64-bit targets, returning the remaining
/// single blocks.
#[cfg(target_pointer_width = "64")]
fn xor_quads<'input, 'output>(
    initial: &mut [u32; WORDS],
    input_blocks: &'input [[u8; BLOCK_BYTES]],
    output_blocks: &'output mut [[u8; BLOCK_BYTES]],
) -> (&'input [[u8; BLOCK_BYTES]], &'output mut [[u8; BLOCK_BYTES]]) {
    let (in_quads, in_rem) = input_blocks.as_chunks::<LANES>();
    let (out_quads, out_rem) = output_blocks.as_chunks_mut::<LANES>();
    if !in_quads.is_empty() {
        let mut state4 = Zeroizing::new([[0_u32; LANES]; WORDS]);
        // reason: `input` and `output` have equal length, so both have as many 4-block chunks.
        for (out_quad, in_quad) in out_quads.iter_mut().zip(in_quads) {
            xor_four_blocks(initial, &mut state4, in_quad, out_quad);
            // reason: caller bounds length to the counter range.
            let [.., block_counter, _, _, _] = initial;
            *block_counter = block_counter.wrapping_add(4);
        }
    }
    (in_rem, out_rem)
}

/// Leaves all full blocks for the single-block loop on targets narrower than 64 bits.
#[cfg(not(target_pointer_width = "64"))]
fn xor_quads<'input, 'output>(
    _initial: &mut [u32; WORDS],
    input_blocks: &'input [[u8; BLOCK_BYTES]],
    output_blocks: &'output mut [[u8; BLOCK_BYTES]],
) -> (&'input [[u8; BLOCK_BYTES]], &'output mut [[u8; BLOCK_BYTES]]) {
    (input_blocks, output_blocks)
}

/// Processes four consecutive blocks interleaved in `[u32; 4]` lanes for SIMD auto-vectorization.
#[cfg(target_pointer_width = "64")]
fn xor_four_blocks(
    initial: &[u32; WORDS],
    state: &mut [[u32; LANES]; WORDS],
    input: &[[u8; BLOCK_BYTES]; LANES],
    output: &mut [[u8; BLOCK_BYTES]; LANES],
) {
    // reason: both arrays hold `WORDS` elements by their type.
    for (lanes, &word) in state.iter_mut().zip(initial) {
        *lanes = [word; LANES];
    }
    let [.., base, _, _, _] = *initial;
    // reason: caller bounds length so counters for active blocks never wrap past `u32::MAX`.
    let [.., initial_counters, _, _, _] = state;
    *initial_counters = [base, base.wrapping_add(1), base.wrapping_add(2), base.wrapping_add(3)];
    rounds_4(state);
    // reason: both arrays hold `WORDS` elements by their type.
    for (lanes, &word) in state.iter_mut().zip(initial) {
        for lane in lanes {
            *lane = lane.wrapping_add(word);
        }
    }
    let [.., final_counters, _, _, _] = state;
    // reason: both arrays hold `LANES` elements by their type.
    for (lane, offset) in final_counters.iter_mut().zip([0_u32, 1, 2, 3]) {
        *lane = lane.wrapping_add(offset);
    }
    let [in0, in1, in2, in3] = input;
    let [out0, out1, out2, out3] = output;
    xor_lane_words(state, |&[word, _, _, _]| word, in0, out0);
    xor_lane_words(state, |&[_, word, _, _]| word, in1, out1);
    xor_lane_words(state, |&[_, _, word, _]| word, in2, out2);
    xor_lane_words(state, |&[_, _, _, word]| word, in3, out3);
}

/// XORs one lane of `state` word-wise from `input` into `output`.
#[cfg(target_pointer_width = "64")]
fn xor_lane_words<F: FnMut(&[u32; LANES]) -> u32>(
    state: &[[u32; LANES]; WORDS],
    mut lane: F,
    input: &[u8; BLOCK_BYTES],
    output: &mut [u8; BLOCK_BYTES],
) {
    let (in_words, _) = input.as_chunks::<WORD_BYTES>();
    let (out_words, _) = output.as_chunks_mut::<WORD_BYTES>();
    // reason: `WORDS`, `in_words`, and `out_words` all hold 16 words by their types.
    for ((slot, in_word), lanes) in out_words.iter_mut().zip(in_words).zip(state) {
        *slot = (u32::from_le_bytes(*in_word) ^ lane(lanes)).to_le_bytes();
    }
}

/// Twenty rounds across four interleaved blocks in `[u32; 4]` lanes.
#[cfg(target_pointer_width = "64")]
fn rounds_4(state: &mut [[u32; LANES]; WORDS]) {
    let [v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15] = state;
    for _ in 0..DOUBLE_ROUNDS {
        quarter_round_4([&mut *v0, &mut *v4, &mut *v8, &mut *v12]);
        quarter_round_4([&mut *v1, &mut *v5, &mut *v9, &mut *v13]);
        quarter_round_4([&mut *v2, &mut *v6, &mut *v10, &mut *v14]);
        quarter_round_4([&mut *v3, &mut *v7, &mut *v11, &mut *v15]);
        quarter_round_4([&mut *v0, &mut *v5, &mut *v10, &mut *v15]);
        quarter_round_4([&mut *v1, &mut *v6, &mut *v11, &mut *v12]);
        quarter_round_4([&mut *v2, &mut *v7, &mut *v8, &mut *v13]);
        quarter_round_4([&mut *v3, &mut *v4, &mut *v9, &mut *v14]);
    }
}

/// Quarter round across four lanes using array-backed lane loops (PERF-11).
#[cfg(target_pointer_width = "64")]
fn quarter_round_4(line: [&mut [u32; LANES]; LINE_WORDS]) {
    let [va, vb, vc, vd] = line;
    let [r1, r2, r3, r4] = ROTATIONS;
    // reason: all four lane arrays hold `LANES` elements by their type.
    for (((la, lb), lc), ld) in
        va.iter_mut().zip(vb.iter_mut()).zip(vc.iter_mut()).zip(vd.iter_mut())
    {
        *la = la.wrapping_add(*lb);
        *ld = (*ld ^ *la).rotate_left(r1);
        *lc = lc.wrapping_add(*ld);
        *lb = (*lb ^ *lc).rotate_left(r2);
        *la = la.wrapping_add(*lb);
        *ld = (*ld ^ *la).rotate_left(r3);
        *lc = lc.wrapping_add(*ld);
        *lb = (*lb ^ *lc).rotate_left(r4);
    }
}

/// Adds `state` and `initial` and XORs word-wise directly from `input` into `output`.
fn xor_block_words(
    state: &[u32; WORDS],
    initial: &[u32; WORDS],
    input: &[u8; BLOCK_BYTES],
    output: &mut [u8; BLOCK_BYTES],
) {
    let (in_words, _) = input.as_chunks::<WORD_BYTES>();
    let (out_words, _) = output.as_chunks_mut::<WORD_BYTES>();
    // reason: all four arrays hold 16 words by their type.
    for (((slot, in_word), word), init_word) in
        out_words.iter_mut().zip(in_words).zip(state).zip(initial)
    {
        let key_word = word.wrapping_add(*init_word);
        *slot = (u32::from_le_bytes(*in_word) ^ key_word).to_le_bytes();
    }
}

/// Writes `state + initial` as little-endian bytes into `output`.
fn write_block(state: &[u32; WORDS], initial: &[u32; WORDS], output: &mut [u8; BLOCK_BYTES]) {
    let (slots, _) = output.as_chunks_mut::<WORD_BYTES>();
    // reason: a block holds sixteen words, as both states do.
    for ((slot, word), input) in slots.iter_mut().zip(state.iter()).zip(initial.iter()) {
        *slot = word.wrapping_add(*input).to_le_bytes();
    }
}

/// Writes into `state` the constants, the words of `key`, and `tail`.
fn initialize(state: &mut [u32; WORDS], key: &[u8; KEY_BYTES], tail: [u32; TAIL_WORDS]) {
    let (key_words, _) = key.as_chunks::<WORD_BYTES>();
    let input =
        SIGMA.into_iter().chain(key_words.iter().map(|word| u32::from_le_bytes(*word))).chain(tail);
    // reason: four constants, eight key words and four tail words fill the sixteen words.
    for (slot, word) in state.iter_mut().zip(input) {
        *slot = word;
    }
}

/// The twenty rounds: a column round and a diagonal round, ten times.
fn rounds(state: &mut [u32; WORDS]) {
    let [v0, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15] = state;
    for _ in 0..DOUBLE_ROUNDS {
        quarter_round([&mut *v0, &mut *v4, &mut *v8, &mut *v12]);
        quarter_round([&mut *v1, &mut *v5, &mut *v9, &mut *v13]);
        quarter_round([&mut *v2, &mut *v6, &mut *v10, &mut *v14]);
        quarter_round([&mut *v3, &mut *v7, &mut *v11, &mut *v15]);
        quarter_round([&mut *v0, &mut *v5, &mut *v10, &mut *v15]);
        quarter_round([&mut *v1, &mut *v6, &mut *v11, &mut *v12]);
        quarter_round([&mut *v2, &mut *v7, &mut *v8, &mut *v13]);
        quarter_round([&mut *v3, &mut *v4, &mut *v9, &mut *v14]);
    }
}

/// The quarter round over one column or diagonal of the state.
const fn quarter_round(line: [&mut u32; LINE_WORDS]) {
    let [va, vb, vc, vd] = line;
    let [r1, r2, r3, r4] = ROTATIONS;
    *va = va.wrapping_add(*vb);
    *vd = (*vd ^ *va).rotate_left(r1);
    *vc = vc.wrapping_add(*vd);
    *vb = (*vb ^ *vc).rotate_left(r2);
    *va = va.wrapping_add(*vb);
    *vd = (*vd ^ *va).rotate_left(r3);
    *vc = vc.wrapping_add(*vd);
    *vb = (*vb ^ *vc).rotate_left(r4);
}

/// The little-endian words of `bytes`.
fn words<const BYTES: usize, const COUNT: usize>(bytes: &[u8; BYTES]) -> [u32; COUNT] {
    const { assert!(BYTES == COUNT * WORD_BYTES, "the bytes hold whole words") };
    let mut words = [0_u32; COUNT];
    let (chunks, _) = bytes.as_chunks::<WORD_BYTES>();
    // reason: `BYTES` bytes hold `COUNT` words, asserted above.
    for (word, chunk) in words.iter_mut().zip(chunks) {
        *word = u32::from_le_bytes(*chunk);
    }
    words
}

#[cfg(test)]
mod tests {
    use core::array;

    use super::*;

    /// Computes one standalone `ChaCha20` block for test verification.
    fn block(key: &[u8; KEY_BYTES], tail: [u32; TAIL_WORDS], output: &mut [u8; BLOCK_BYTES]) {
        let mut initial = [0_u32; WORDS];
        initialize(&mut initial, key, tail);
        let mut state = initial;
        rounds(&mut state);
        write_block(&state, &initial, output);
    }

    #[test]
    fn block_matches_rfc_8439_section_2_3_2() {
        let key: [u8; KEY_BYTES] = array::from_fn(|index| u8::try_from(index).unwrap());
        let mut output = [0_u8; BLOCK_BYTES];
        block(&key, [1, 0x0900_0000, 0x4A00_0000, 0], &mut output);
        let expected = [
            0x10, 0xF1, 0xE7, 0xE4, 0xD1, 0x3B, 0x59, 0x15, 0x50, 0x0F, 0xDD, 0x1F, 0xA3, 0x20,
            0x71, 0xC4, 0xC7, 0xD1, 0xF4, 0xC7, 0x33, 0xC0, 0x68, 0x03, 0x04, 0x22, 0xAA, 0x9A,
            0xC3, 0xD4, 0x6C, 0x4E, 0xD2, 0x82, 0x64, 0x46, 0x07, 0x9F, 0xAA, 0x09, 0x14, 0xC2,
            0xD7, 0x05, 0xD9, 0x8B, 0x02, 0xA2, 0xB5, 0x12, 0x9C, 0xD1, 0xDE, 0x16, 0x4E, 0xB9,
            0xCB, 0xD0, 0x83, 0xE8, 0xA2, 0x50, 0x3C, 0x4E,
        ];
        assert_eq!(output, expected);
    }

    #[test]
    fn the_stream_continues_the_counter_across_blocks() {
        let key = [0x3C_u8; KEY_BYTES];
        let nonce = [0x57_u8; NONCE_BYTES];
        let input = [0_u8; BLOCK_BYTES * 6 + 1];
        let mut output = [0_u8; BLOCK_BYTES * 6 + 1];
        xor_stream(&input, &key, nonce, 7, &mut output);
        let [first, second] = words(&nonce);
        let (blocks, tail) = output.as_chunks::<BLOCK_BYTES>();
        let mut expected = [0_u8; BLOCK_BYTES];
        // reason: the output holds six full blocks, of counters 7 through 12.
        for (counter, actual) in (7..13).zip(blocks) {
            block(&key, [counter, 0, first, second], &mut expected);
            assert_eq!(*actual, expected, "counter {counter}");
        }
        block(&key, [13, 0, first, second], &mut expected);
        assert_eq!(tail, &expected[..1]);
    }
}
