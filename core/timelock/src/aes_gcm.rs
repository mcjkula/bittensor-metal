//! AES-256-GCM of NIST SP 800-38D with a 96-bit nonce and no associated data: the encryption of
//! the timelock payload.
//!
//! The bitsliced AES circuit is derived from `BearSSL` `aes_ct`, under this notice:
//!
//! ```text
//! The bitsliced AES circuit is derived from BearSSL aes_ct.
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

use core::error::Error;
use core::fmt;

use bittensor_crypto::wipe::SecretBytes;
use bittensor_timing::DataIndependentTiming;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::aes_gcm::aes::Aes256;
use crate::aes_gcm::ghash::Ghash;
use crate::cast;

mod aes;
mod ghash;

/// Bytes of a key.
pub const KEY_BYTES: usize = aes::KEY_BYTES;

/// Bytes of a nonce.
pub const NONCE_BYTES: usize = 12;

/// Bytes of a tag.
pub const TAG_BYTES: usize = aes::BLOCK_BYTES;

/// The longest message: one block for each value of the 32-bit counter from 2 to 2^32 - 1, the
/// block of counter 1 masking the tag.
pub const MAX_MESSAGE_BYTES: u64 = 16 * (1 << 32) - 32;

const _: () = assert!(
    NONCE_BYTES + COUNTER_BYTES == aes::BLOCK_BYTES,
    "a counter block is the nonce and a 32-bit counter"
);

/// Bytes of the counter at the end of a counter block.
const COUNTER_BYTES: usize = 4;

/// The counter of the block that masks the tag.
const TAG_COUNTER: u32 = 1;

/// The counter of the first block of the message.
const FIRST_MESSAGE_COUNTER: u32 = 2;

/// Words of stack below [`seal`]'s and [`open`]'s frames that [`bittensor_timing::wipe_stack`] clears once
/// the scratch is wiped, covering the dead frames of key setup, counter mode, and GHASH.
const STACK_WORDS: usize = 256;

/// Working memory of [`seal`] and [`open`]: the round keys and the state of the circuit.
///
/// Both functions wipe it before they return, on success and on failure.
#[clippy::has_significant_drop]
pub struct Scratch {
    /// The round keys and the state of the circuit.
    aes: Aes256,
}

impl Scratch {
    /// The empty scratch.
    pub const EMPTY: Self = Self { aes: Aes256::EMPTY };

    /// Wipes every word.
    fn wipe(&mut self) {
        self.aes.wipe();
    }
}

impl Zeroize for Scratch {
    // laws: unverified -- wipes AES-256 scratch words through foreign zeroize crate
    fn zeroize(&mut self) {
        self.wipe();
    }
}

impl Drop for Scratch {
    // laws: unverified -- wipes AES-256 scratch words on drop via zeroize
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for Scratch {}

impl fmt::Debug for Scratch {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Scratch(<redacted>)")
    }
}

/// Why a message length is rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageLengthError {
    /// The message is longer than [`MAX_MESSAGE_BYTES`].
    MessageTooLong,
}

impl fmt::Display for MessageLengthError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::MessageTooLong => "AES-GCM message length exceeds the 32-bit counter limit",
        })
    }
}

impl Error for MessageLengthError {}

/// Why a message is not sealed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SealError {
    /// The ciphertext buffer is not as long as the plaintext.
    LengthMismatch {
        /// Bytes of the plaintext.
        plaintext: usize,
        /// Bytes of the ciphertext buffer.
        ciphertext: usize,
    },
    /// The plaintext is longer than [`MAX_MESSAGE_BYTES`].
    MessageTooLong,
}

impl fmt::Display for SealError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::LengthMismatch { plaintext, ciphertext } => write!(
                f,
                "AES-GCM ciphertext buffer of {ciphertext} bytes does not match plaintext of {plaintext} bytes"
            ),
            Self::MessageTooLong => {
                f.write_str("AES-GCM plaintext length exceeds the 32-bit counter limit")
            }
        }
    }
}

impl Error for SealError {}

/// Why a ciphertext is not opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenError {
    /// The plaintext buffer is not as long as the ciphertext.
    LengthMismatch {
        /// Bytes of the ciphertext.
        ciphertext: usize,
        /// Bytes of the plaintext buffer.
        plaintext: usize,
    },
    /// The ciphertext is longer than [`MAX_MESSAGE_BYTES`].
    MessageTooLong,
    /// The tag does not authenticate the ciphertext under the key and nonce.
    TagMismatch,
}

impl fmt::Display for OpenError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::LengthMismatch { ciphertext, plaintext } => write!(
                f,
                "AES-GCM plaintext buffer of {plaintext} bytes does not match ciphertext of {ciphertext} bytes"
            ),
            Self::MessageTooLong => {
                f.write_str("AES-GCM ciphertext length exceeds the 32-bit counter limit")
            }
            Self::TagMismatch => {
                f.write_str("AES-GCM authentication tag does not match ciphertext")
            }
        }
    }
}

impl Error for OpenError {}

/// Returns `len` when a message of `len` bytes fits the counter of GCM.
pub const fn validate_message_length(len: usize) -> Result<usize, MessageLengthError> {
    if exceeds_counter(len) {
        return Err(MessageLengthError::MessageTooLong);
    }
    Ok(len)
}

// laws: unverified -- runs bitsliced AES-GCM under bittensor_timing data-independent timing barrier
/// Encrypts `plaintext` under `key` and `nonce` into `output`, which is as long, and returns
/// the tag.
///
/// `scratch` is wiped before the function returns. On failure nothing is written and `scratch`
/// is untouched.
// reason: barrier so that no secret arithmetic of the caller moves past the
// restoring of the timing mode.
#[inline(never)]
pub fn seal(
    plaintext: &[u8],
    nonce: [u8; NONCE_BYTES],
    key: &[u8; KEY_BYTES],
    scratch: &mut Scratch,
    output: &mut [u8],
) -> Result<[u8; TAG_BYTES], SealError> {
    let _timing_guard = DataIndependentTiming::enable();
    if exceeds_counter(plaintext.len()) {
        return Err(SealError::MessageTooLong);
    }
    if output.len() != plaintext.len() {
        return Err(SealError::LengthMismatch {
            plaintext: plaintext.len(),
            ciphertext: output.len(),
        });
    }
    let tag = seal_in_timing(plaintext, nonce, key, scratch, output);
    scratch.wipe();
    // Key setup, counter mode and GHASH leave round-key and hash-key words in their dead frames.
    bittensor_timing::wipe_stack::<STACK_WORDS>();
    Ok(tag)
}

/// [`seal`] after length validation.
// reason: barrier so that key setup, counter mode and GHASH frames lie below `seal`, where the
// stack wipe reaches them.
#[inline(never)]
fn seal_in_timing(
    plaintext: &[u8],
    nonce: [u8; NONCE_BYTES],
    key: &[u8; KEY_BYTES],
    scratch: &mut Scratch,
    output: &mut [u8],
) -> [u8; TAG_BYTES] {
    scratch.aes.initialize(key);
    counter_mode(plaintext, nonce, scratch, output);
    let mut tag = [0; TAG_BYTES];
    authenticate(output, nonce, scratch, &mut tag);
    tag
}

// laws: unverified -- delegates AES-GCM decryption under bittensor_timing data-independent timing barrier
/// Decrypts `ciphertext` under `key` and `nonce` into `output`, which is as long, after
/// checking `tag` in constant time.
///
/// `scratch` is wiped before the function returns. On failure nothing is written; when the
/// lengths are rejected `scratch` is untouched.
pub fn open(
    ciphertext: &[u8],
    tag: [u8; TAG_BYTES],
    nonce: [u8; NONCE_BYTES],
    key: &[u8; KEY_BYTES],
    scratch: &mut Scratch,
    output: &mut [u8],
) -> Result<(), OpenError> {
    open_with(ciphertext, tag, nonce, key, output.len(), |len| output.get_mut(..len), scratch)
}

// laws: unverified -- generic output callback and bittensor_timing data-independent timing barrier
/// Decrypts `ciphertext` under `key` and `nonce` into a lazily acquired output buffer.
///
/// Calls `output` only after tag verification succeeds in constant time. `scratch` is wiped
/// before the function returns; on failure nothing is acquired or written.
// reason: barrier so that no secret arithmetic of the caller moves past the
// restoring of the timing mode.
#[inline(never)]
pub fn open_with<'output, F: FnOnce(usize) -> Option<&'output mut [u8]>>(
    ciphertext: &[u8],
    tag: [u8; TAG_BYTES],
    nonce: [u8; NONCE_BYTES],
    key: &[u8; KEY_BYTES],
    output_len: usize,
    output: F,
    scratch: &mut Scratch,
) -> Result<(), OpenError> {
    let _timing_guard = DataIndependentTiming::enable();
    if exceeds_counter(ciphertext.len()) {
        return Err(OpenError::MessageTooLong);
    }
    if output_len != ciphertext.len() {
        return Err(OpenError::LengthMismatch {
            ciphertext: ciphertext.len(),
            plaintext: output_len,
        });
    }
    let opened = open_in_timing_with(ciphertext, tag, nonce, key, output, scratch);
    scratch.wipe();
    // Key setup, GHASH and counter mode leave round-key and hash-key words in their dead frames.
    bittensor_timing::wipe_stack::<STACK_WORDS>();
    opened
}

/// [`open_with`] after length validation: key setup, tag check, then output acquisition and
/// decryption.
// reason: barrier so that key setup, GHASH and counter mode frames lie below `open_with`, where
// the stack wipe reaches them.
#[inline(never)]
fn open_in_timing_with<'output, F: FnOnce(usize) -> Option<&'output mut [u8]>>(
    ciphertext: &[u8],
    tag: [u8; TAG_BYTES],
    nonce: [u8; NONCE_BYTES],
    key: &[u8; KEY_BYTES],
    output: F,
    scratch: &mut Scratch,
) -> Result<(), OpenError> {
    scratch.aes.initialize(key);
    let mut expected = Zeroizing::new(SecretBytes::<TAG_BYTES>::ZERO);
    authenticate(ciphertext, nonce, scratch, expected.expose_secret_mut());
    if !bittensor_timing::eql(expected.expose_secret(), &tag) {
        return Err(OpenError::TagMismatch);
    }
    let Some(destination) = output(ciphertext.len()) else {
        return Err(OpenError::LengthMismatch { ciphertext: ciphertext.len(), plaintext: 0 });
    };
    if destination.len() != ciphertext.len() {
        return Err(OpenError::LengthMismatch {
            ciphertext: ciphertext.len(),
            plaintext: destination.len(),
        });
    }
    counter_mode(ciphertext, nonce, scratch, destination);
    Ok(())
}

/// Returns whether a message of `len` bytes is longer than [`MAX_MESSAGE_BYTES`].
const fn exceeds_counter(len: usize) -> bool {
    cast::widen_usize_to_u64(len) > MAX_MESSAGE_BYTES
}

/// Writes into `output` the exclusive or of `input` with the keystream of `nonce` from counter 2
/// on, one circuit batch at a time (four blocks on 64-bit, two blocks on 32-bit).
fn counter_mode(input: &[u8], nonce: [u8; NONCE_BYTES], scratch: &mut Scratch, output: &mut [u8]) {
    let Scratch { aes } = scratch;
    let (input_batches, input_tail) = input.as_chunks::<{ aes::BATCH_BYTES }>();
    let (output_batches, output_tail) = output.as_chunks_mut::<{ aes::BATCH_BYTES }>();
    let mut counter = FIRST_MESSAGE_COUNTER;
    // reason: the caller passes two slices of the same length, so both have as many full batches.
    for (output_batch, input_batch) in output_batches.iter_mut().zip(input_batches) {
        encrypt_counters(nonce, counter, aes);
        aes.xor_keystream(input_batch, output_batch);
        // reason: the counter wraps modulo 2^32; the message length limit keeps every block on a
        // distinct counter value.
        counter = counter.wrapping_add(aes::BLOCKS_PER_BATCH);
    }
    if !input_tail.is_empty() {
        encrypt_counters(nonce, counter, aes);
        aes.xor_keystream(input_tail, output_tail);
    }
}

/// Encrypts one batch of consecutive counter blocks starting at `counter` into the AES state.
fn encrypt_counters(nonce: [u8; NONCE_BYTES], counter: u32, aes: &mut Aes256) {
    let mut blocks = [[0_u8; aes::BLOCK_BYTES]; aes::BATCH_BLOCKS];
    let mut next_counter = counter;
    for block in &mut blocks {
        *block = counter_block(nonce, next_counter);
        // reason: trailing unused lanes in the final batch may wrap past u32::MAX.
        next_counter = next_counter.wrapping_add(1);
    }
    aes.encrypt_batch(&blocks);
}

/// The block of `nonce` followed by the big-endian `counter`.
fn counter_block(nonce: [u8; NONCE_BYTES], counter: u32) -> [u8; aes::BLOCK_BYTES] {
    let mut block = [0_u8; aes::BLOCK_BYTES];
    // reason: the nonce and the counter fill the block, asserted at the constants.
    for (byte, value) in block.iter_mut().zip(nonce.into_iter().chain(counter.to_be_bytes())) {
        *byte = value;
    }
    block
}

/// Writes into `output` the GCM tag of `ciphertext` with empty associated data: GHASH under the
/// encryption of the zero block, masked by the encryption of the counter block 1.
fn authenticate(
    ciphertext: &[u8],
    nonce: [u8; NONCE_BYTES],
    scratch: &mut Scratch,
    output: &mut [u8; TAG_BYTES],
) {
    let mut hash_key = Zeroizing::new(SecretBytes::<{ aes::BLOCK_BYTES }>::ZERO);
    let counter = Zeroizing::new(SecretBytes::new(counter_block(nonce, TAG_COUNTER)));
    scratch.aes.encrypt_pair([0; aes::BLOCK_BYTES], *counter.expose_secret());
    scratch.aes.write_pair(hash_key.expose_secret_mut(), output);
    let mut mac = Zeroizing::new(Ghash::EMPTY);
    mac.initialize(&hash_key);
    mac.absorb_padded(ciphertext);
    mac.absorb_length(ciphertext.len());
    mac.xor_final(output);
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use super::*;

    #[test]
    fn the_limit_is_the_counter_range_from_counter_2() {
        assert_eq!(MAX_MESSAGE_BYTES, 16 * ((1_u64 << 32_u32) - 2));
    }

    #[test]
    fn validate_message_length_accepts_the_limit_and_rejects_one_more() {
        assert_eq!(validate_message_length(0), Ok(0));
        let Ok(maximum) = usize::try_from(MAX_MESSAGE_BYTES) else {
            assert_eq!(validate_message_length(usize::MAX), Ok(usize::MAX));
            return;
        };
        assert_eq!(validate_message_length(maximum), Ok(maximum));
        assert_eq!(validate_message_length(maximum + 1), Err(MessageLengthError::MessageTooLong));
        assert_eq!(validate_message_length(usize::MAX), Err(MessageLengthError::MessageTooLong));
    }

    #[test]
    fn counter_block_puts_the_counter_after_the_nonce_big_endian() {
        let block = counter_block([0xAB; NONCE_BYTES], 0x0102_0304);
        assert_eq!(block[..NONCE_BYTES], [0xAB; NONCE_BYTES]);
        assert_eq!(block[NONCE_BYTES..], [1, 2, 3, 4]);
    }

    #[test]
    fn the_scratch_debug_output_holds_no_word() {
        assert_eq!(alloc::format!("{:?}", Scratch::EMPTY), "Scratch(<redacted>)");
    }
}
