//! AES-256 bitsliced encryption: 64-bit 4-block (`aes_ct64`) on 64-bit targets and compact
//! 32-bit 2-block (`aes_ct`) on 32-bit targets.
//!
//! The bitsliced AES circuit is derived from `BearSSL` `aes_ct` / `aes_ct64`, under this notice:
//!
//! ```text
//! The bitsliced AES circuit is derived from BearSSL aes_ct / aes_ct64.
//! Copyright (c) 2016 Thomas Pornin <pornin@bolet.org>
//!
//! Permission is hereby granted, free of charge, to any person obtaining a copy
//! of this software and associated documentation files (the "Software"), to deal
//! in the Software without restriction, including without limitation the rights
//! to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
//! copies of the Software, and to permit persons to whom the Software is
//! furnished to do so, subject to the following conditions:
//!
//! The above copyright notice and this permission notice shall be included in all
//! copies or substantial portions of the Software.
//!
//! THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
//! IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
//! FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
//! AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
//! LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
//! OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
//! SOFTWARE.
//! ```

#[cfg(not(target_pointer_width = "64"))]
mod narrow;
#[cfg(target_pointer_width = "64")]
mod wide;

#[cfg(not(target_pointer_width = "64"))]
pub(crate) use narrow::Aes256;
#[cfg(target_pointer_width = "64")]
pub(crate) use wide::Aes256;

/// Bytes of a key.
pub(crate) const KEY_BYTES: usize = 32;

/// Bytes of a block.
pub(crate) const BLOCK_BYTES: usize = 16;

/// Blocks encrypted per circuit invocation (4 on 64-bit).
#[cfg(target_pointer_width = "64")]
pub(crate) const BATCH_BLOCKS: usize = 4;

/// Blocks encrypted per circuit invocation (2 on 32-bit).
#[cfg(not(target_pointer_width = "64"))]
pub(crate) const BATCH_BLOCKS: usize = 2;

/// Blocks encrypted per circuit invocation as a counter increment.
#[cfg(target_pointer_width = "64")]
pub(crate) const BLOCKS_PER_BATCH: u32 = 4;

/// Blocks encrypted per circuit invocation as a counter increment.
#[cfg(not(target_pointer_width = "64"))]
pub(crate) const BLOCKS_PER_BATCH: u32 = 2;

/// Bytes of keystream produced per circuit invocation.
pub(crate) const BATCH_BYTES: usize = BATCH_BLOCKS * BLOCK_BYTES;

/// Bytes of one AES column word.
const WORD_BYTES: usize = 4;

/// Words of an AES-256 key.
const KEY_WORDS: usize = KEY_BYTES / WORD_BYTES;

/// Words of one AES block / round key.
const ROUND_KEY_WORDS: usize = BLOCK_BYTES / WORD_BYTES;

/// Round keys of AES-256: one before the first round and one after each of the 14 rounds.
const ROUND_KEYS: usize = 15;

/// Bit planes of the bitsliced state.
const STATE_WORDS: usize = 8;

/// The round constant of the first substituted and rotated key word.
const FIRST_ROUND_CONSTANT: u8 = 1;

/// Bits of a byte: the rotation of a key word and of 32-bit `MixColumns`.
const BYTE_BITS: u32 = 8;

/// The kind of each key word by its position in a group of eight.
const KEY_WORD_KINDS: [KeyWordKind; KEY_WORDS] = [
    KeyWordKind::RotateSubstitute,
    KeyWordKind::Plain,
    KeyWordKind::Plain,
    KeyWordKind::Plain,
    KeyWordKind::Substitute,
    KeyWordKind::Plain,
    KeyWordKind::Plain,
    KeyWordKind::Plain,
];

/// What the key schedule does to the word before a key word.
#[derive(Debug, Clone, Copy)]
enum KeyWordKind {
    /// Nothing: the key word is the exclusive or of the two earlier words.
    Plain,
    /// Rotation by a byte, `SubWord` and the round constant.
    RotateSubstitute,
    /// `SubWord` alone.
    Substitute,
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec;
    use core::array;

    use super::*;
    use crate::aes_gcm::{self, OpenError, Scratch, SealError};

    #[cfg(target_pointer_width = "64")]
    const MARK: u64 = 0xA5A5_A5A5_A5A5_A5A5;

    #[cfg(not(target_pointer_width = "64"))]
    const MARK: u32 = 0xA5A5_A5A5;

    /// A scratch whose every word holds [`MARK`].
    #[cfg(target_pointer_width = "64")]
    fn marked_scratch() -> Scratch {
        Scratch { aes: wide::tests::filled(MARK) }
    }

    /// A scratch whose every word holds [`MARK`].
    #[cfg(not(target_pointer_width = "64"))]
    fn marked_scratch() -> Scratch {
        Scratch { aes: narrow::tests::filled(MARK) }
    }

    /// Returns whether every word of `aes` equals `expected`.
    #[cfg(target_pointer_width = "64")]
    fn all_words_eq(aes: &Aes256, expected: u64) -> bool {
        wide::tests::all_words_eq(aes, expected)
    }

    /// Returns whether every word of `aes` equals `expected`.
    #[cfg(not(target_pointer_width = "64"))]
    fn all_words_eq(aes: &Aes256, expected: u32) -> bool {
        narrow::tests::all_words_eq(aes, expected)
    }

    /// Applies the bitsliced S-box to a batch of input blocks into `output`.
    #[cfg(target_pointer_width = "64")]
    fn apply_sbox_batch(
        aes: &mut Aes256,
        blocks: &[[u8; BLOCK_BYTES]; BATCH_BLOCKS],
        output: &mut [u8; BATCH_BYTES],
    ) {
        wide::tests::apply_sbox_batch(aes, blocks, output);
    }

    /// Applies the bitsliced S-box to a batch of input blocks into `output`.
    #[cfg(not(target_pointer_width = "64"))]
    fn apply_sbox_batch(
        aes: &mut Aes256,
        blocks: &[[u8; BLOCK_BYTES]; BATCH_BLOCKS],
        output: &mut [u8; BATCH_BYTES],
    ) {
        narrow::tests::apply_sbox_batch(aes, blocks, output);
    }

    #[test]
    fn the_circuit_implements_the_fips_197_sbox() {
        let expected: [u8; 256] = [
            0x63, 0x7C, 0x77, 0x7B, 0xF2, 0x6B, 0x6F, 0xC5, 0x30, 0x01, 0x67, 0x2B, 0xFE, 0xD7,
            0xAB, 0x76, 0xCA, 0x82, 0xC9, 0x7D, 0xFA, 0x59, 0x47, 0xF0, 0xAD, 0xD4, 0xA2, 0xAF,
            0x9C, 0xA4, 0x72, 0xC0, 0xB7, 0xFD, 0x93, 0x26, 0x36, 0x3F, 0xF7, 0xCC, 0x34, 0xA5,
            0xE5, 0xF1, 0x71, 0xD8, 0x31, 0x15, 0x04, 0xC7, 0x23, 0xC3, 0x18, 0x96, 0x05, 0x9A,
            0x07, 0x12, 0x80, 0xE2, 0xEB, 0x27, 0xB2, 0x75, 0x09, 0x83, 0x2C, 0x1A, 0x1B, 0x6E,
            0x5A, 0xA0, 0x52, 0x3B, 0xD6, 0xB3, 0x29, 0xE3, 0x2F, 0x84, 0x53, 0xD1, 0x00, 0xED,
            0x20, 0xFC, 0xB1, 0x5B, 0x6A, 0xCB, 0xBE, 0x39, 0x4A, 0x4C, 0x58, 0xCF, 0xD0, 0xEF,
            0xAA, 0xFB, 0x43, 0x4D, 0x33, 0x85, 0x45, 0xF9, 0x02, 0x7F, 0x50, 0x3C, 0x9F, 0xA8,
            0x51, 0xA3, 0x40, 0x8F, 0x92, 0x9D, 0x38, 0xF5, 0xBC, 0xB6, 0xDA, 0x21, 0x10, 0xFF,
            0xF3, 0xD2, 0xCD, 0x0C, 0x13, 0xEC, 0x5F, 0x97, 0x44, 0x17, 0xC4, 0xA7, 0x7E, 0x3D,
            0x64, 0x5D, 0x19, 0x73, 0x60, 0x81, 0x4F, 0xDC, 0x22, 0x2A, 0x90, 0x88, 0x46, 0xEE,
            0xB8, 0x14, 0xDE, 0x5E, 0x0B, 0xDB, 0xE0, 0x32, 0x3A, 0x0A, 0x49, 0x06, 0x24, 0x5C,
            0xC2, 0xD3, 0xAC, 0x62, 0x91, 0x95, 0xE4, 0x79, 0xE7, 0xC8, 0x37, 0x6D, 0x8D, 0xD5,
            0x4E, 0xA9, 0x6C, 0x56, 0xF4, 0xEA, 0x65, 0x7A, 0xAE, 0x08, 0xBA, 0x78, 0x25, 0x2E,
            0x1C, 0xA6, 0xB4, 0xC6, 0xE8, 0xDD, 0x74, 0x1F, 0x4B, 0xBD, 0x8B, 0x8A, 0x70, 0x3E,
            0xB5, 0x66, 0x48, 0x03, 0xF6, 0x0E, 0x61, 0x35, 0x57, 0xB9, 0x86, 0xC1, 0x1D, 0x9E,
            0xE1, 0xF8, 0x98, 0x11, 0x69, 0xD9, 0x8E, 0x94, 0x9B, 0x1E, 0x87, 0xE9, 0xCE, 0x55,
            0x28, 0xDF, 0x8C, 0xA1, 0x89, 0x0D, 0xBF, 0xE6, 0x42, 0x68, 0x41, 0x99, 0x2D, 0x0F,
            0xB0, 0x54, 0xBB, 0x16,
        ];
        let mut actual = [0_u8; 256];
        let mut aes = Aes256::EMPTY;
        let (batches, _) = actual.as_chunks_mut::<BATCH_BYTES>();
        for (batch, out_chunk) in batches.iter_mut().enumerate() {
            let input_blocks: [[u8; BLOCK_BYTES]; BATCH_BLOCKS] = array::from_fn(|lane| {
                array::from_fn(|index| {
                    u8::try_from(batch * BATCH_BYTES + lane * BLOCK_BYTES + index).unwrap()
                })
            });
            apply_sbox_batch(&mut aes, &input_blocks, out_chunk);
        }
        assert_eq!(actual, expected);
    }

    #[test]
    fn encryption_matches_the_fips_197_aes_256_example() {
        let key: [u8; KEY_BYTES] = array::from_fn(|index| u8::try_from(index).unwrap());
        let plaintext = array::from_fn(|index| u8::try_from(index * 0x11).unwrap());
        let expected = [
            0x8E, 0xA2, 0xB7, 0xCA, 0x51, 0x67, 0x45, 0xBF, 0xEA, 0xFC, 0x49, 0x90, 0x4B, 0x49,
            0x60, 0x89,
        ];
        let mut aes = Aes256::EMPTY;
        aes.initialize(&key);
        aes.encrypt_pair(plaintext, [0; BLOCK_BYTES]);
        let mut first = [0_u8; BLOCK_BYTES];
        let mut second = [0_u8; BLOCK_BYTES];
        aes.write_pair(&mut first, &mut second);
        assert_eq!(first, expected);
        let batch_in = [plaintext; BATCH_BLOCKS];
        aes.encrypt_batch(&batch_in);
        let mut batch_out = [0_u8; BATCH_BYTES];
        aes.xor_keystream(&[0; BATCH_BYTES], &mut batch_out);
        let (chunks, _) = batch_out.as_chunks::<BLOCK_BYTES>();
        for chunk in chunks {
            assert_eq!(chunk, &expected);
        }
    }

    #[test]
    fn seal_and_open_wipe_the_scratch_on_success_and_on_a_rejected_tag() {
        let key = [0x11; KEY_BYTES];
        let nonce = [0x22; aes_gcm::NONCE_BYTES];
        let plaintext = [0x33; 137];
        let mut ciphertext = [0_u8; 137];
        let mut scratch = marked_scratch();
        let tag = aes_gcm::seal(&plaintext, nonce, &key, &mut scratch, &mut ciphertext).unwrap();
        assert!(all_words_eq(&scratch.aes, 0));

        let mut recovered = [0_u8; 137];
        scratch = marked_scratch();
        aes_gcm::open(&ciphertext, tag, nonce, &key, &mut scratch, &mut recovered).unwrap();
        assert_eq!(recovered, plaintext);
        assert!(all_words_eq(&scratch.aes, 0));

        let mut changed = tag;
        changed[0] ^= 1;
        scratch = marked_scratch();
        assert_eq!(
            aes_gcm::open(&ciphertext, changed, nonce, &key, &mut scratch, &mut recovered),
            Err(OpenError::TagMismatch)
        );
        assert!(all_words_eq(&scratch.aes, 0));
    }

    #[test]
    fn a_message_above_the_limit_leaves_the_scratch_untouched() {
        let Ok(len) = usize::try_from(aes_gcm::MAX_MESSAGE_BYTES + 1) else { return };
        let oversized = vec![0_u8; len];
        let mut scratch = marked_scratch();
        assert_eq!(
            aes_gcm::seal(
                &oversized,
                [0; aes_gcm::NONCE_BYTES],
                &[0; KEY_BYTES],
                &mut scratch,
                &mut []
            ),
            Err(SealError::MessageTooLong)
        );
        assert!(all_words_eq(&scratch.aes, MARK));
        assert_eq!(
            aes_gcm::open(
                &oversized,
                [0; aes_gcm::TAG_BYTES],
                [0; aes_gcm::NONCE_BYTES],
                &[0; KEY_BYTES],
                &mut scratch,
                &mut []
            ),
            Err(OpenError::MessageTooLong)
        );
        assert!(all_words_eq(&scratch.aes, MARK));
    }

    #[test]
    fn a_length_mismatch_leaves_the_scratch_untouched() {
        let mut scratch = marked_scratch();
        assert_eq!(
            aes_gcm::seal(
                &[0; 17],
                [0; aes_gcm::NONCE_BYTES],
                &[0; KEY_BYTES],
                &mut scratch,
                &mut [0; 16]
            ),
            Err(SealError::LengthMismatch { plaintext: 17, ciphertext: 16 })
        );
        assert!(all_words_eq(&scratch.aes, MARK));
        assert_eq!(
            aes_gcm::open(
                &[0; 16],
                [0; aes_gcm::TAG_BYTES],
                [0; aes_gcm::NONCE_BYTES],
                &[0; KEY_BYTES],
                &mut scratch,
                &mut [0; 17]
            ),
            Err(OpenError::LengthMismatch { ciphertext: 16, plaintext: 17 })
        );
        assert!(all_words_eq(&scratch.aes, MARK));
    }

    #[test]
    fn wipe_zeroes_every_word() {
        let mut scratch = marked_scratch();
        scratch.wipe();
        assert!(all_words_eq(&scratch.aes, 0));
    }
}
