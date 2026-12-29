//! `XChaCha20-Poly1305` of the `XChaCha` draft and RFC 8439, with no associated data: the encryption
//! of MEV Shield.

use core::error::Error;
use core::fmt;

use bittensor_crypto::wipe::SecretBytes;
use bittensor_timing::DataIndependentTiming;
use zeroize::Zeroizing;

use crate::aead::poly1305::Poly1305;
use crate::{array, cast};

mod chacha20;
mod poly1305;

/// Bytes of a key.
pub const KEY_BYTES: usize = chacha20::KEY_BYTES;

/// Bytes of a nonce.
pub const NONCE_BYTES: usize = chacha20::HCHACHA_NONCE_BYTES + chacha20::NONCE_BYTES;

/// Bytes of a tag.
pub const TAG_BYTES: usize = poly1305::BLOCK_BYTES;

/// The longest message: the keystream blocks of the 32-bit counter after the block of the
/// one-time key.
pub const MAX_MESSAGE_BYTES: u64 = 64 * ((1 << 32) - 1);

const _: () = assert!(
    chacha20::BLOCK_BYTES == 64 && NONCE_BYTES == 24,
    "XChaCha20 has blocks of 64 bytes and nonces of 24"
);

/// The block counter of the one-time Poly1305 key.
const KEY_COUNTER: u32 = 0;

/// The block counter of the first block of the message.
const MESSAGE_COUNTER: u32 = 1;

/// Words of stack below [`seal`]'s and [`open`]'s frames that key derivation and `ChaCha20` stream
/// generation reach on the Cortex-M33 (420 bytes), which [`bittensor_timing::wipe_stack`] clears after the
/// message is sealed or opened.
const STACK_WORDS: usize = 108;

/// Why a message is not encrypted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncryptError {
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

impl fmt::Display for EncryptError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch { plaintext, ciphertext } => write!(
                f,
                "the ciphertext buffer holds {ciphertext} bytes for a plaintext of {plaintext}"
            ),
            Self::MessageTooLong => f.write_str("the plaintext exceeds the XChaCha20 counter"),
        }
    }
}

impl Error for EncryptError {}

/// Why a ciphertext is not decrypted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecryptError {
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

impl fmt::Display for DecryptError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch { ciphertext, plaintext } => write!(
                f,
                "the plaintext buffer holds {plaintext} bytes for a ciphertext of {ciphertext}"
            ),
            Self::MessageTooLong => f.write_str("the ciphertext exceeds the XChaCha20 counter"),
            Self::TagMismatch => f.write_str("the tag does not authenticate the ciphertext"),
        }
    }
}

impl Error for DecryptError {}

/// Encrypts `plaintext` under `key` and `nonce`: writes the ciphertext into `ciphertext`, which is
/// as long, and the tag into `tag`. Nothing is written on failure.
// laws: unverified -- encrypts under bittensor_timing barrier and XChaCha20-Poly1305 arithmetic
pub fn encrypt(
    plaintext: &[u8],
    nonce: &[u8; NONCE_BYTES],
    key: &[u8; KEY_BYTES],
    ciphertext: &mut [u8],
    tag: &mut [u8; TAG_BYTES],
) -> Result<(), EncryptError> {
    if ciphertext.len() != plaintext.len() {
        return Err(EncryptError::LengthMismatch {
            plaintext: plaintext.len(),
            ciphertext: ciphertext.len(),
        });
    }
    if cast::widen_usize_to_u64(plaintext.len()) > MAX_MESSAGE_BYTES {
        return Err(EncryptError::MessageTooLong);
    }
    seal(plaintext, nonce, key, ciphertext, tag);
    Ok(())
}

/// Decrypts `ciphertext` under `key` and `nonce` after checking `tag` in constant time: writes
/// the plaintext into `plaintext`, which is as long. Nothing is written on failure.
// laws: unverified -- decrypts under bittensor_timing barrier and XChaCha20-Poly1305 arithmetic
pub fn decrypt(
    ciphertext: &[u8],
    tag: [u8; TAG_BYTES],
    nonce: &[u8; NONCE_BYTES],
    key: &[u8; KEY_BYTES],
    plaintext: &mut [u8],
) -> Result<(), DecryptError> {
    decrypt_with(ciphertext, tag, nonce, key, plaintext.len(), |len| plaintext.get_mut(..len))
}

/// Decrypts `ciphertext` under `key` and `nonce` into a lazily acquired output buffer.
///
/// Calls `acquire` only after checking `tag` in constant time. Nothing is acquired or written on
/// failure.
// laws: unverified -- generic callback and bittensor_timing authenticated decryption
pub fn decrypt_with<'output, F: FnOnce(usize) -> Option<&'output mut [u8]>>(
    ciphertext: &[u8],
    tag: [u8; TAG_BYTES],
    nonce: &[u8; NONCE_BYTES],
    key: &[u8; KEY_BYTES],
    plaintext_len: usize,
    acquire: F,
) -> Result<(), DecryptError> {
    if plaintext_len != ciphertext.len() {
        return Err(DecryptError::LengthMismatch {
            ciphertext: ciphertext.len(),
            plaintext: plaintext_len,
        });
    }
    if cast::widen_usize_to_u64(ciphertext.len()) > MAX_MESSAGE_BYTES {
        return Err(DecryptError::MessageTooLong);
    }
    open_with(ciphertext, tag, nonce, key, acquire)
}

/// [`encrypt`] for buffers of the same length within the limit.
// reason: timing barrier so no secret arithmetic of the caller moves past restoring the timing
// mode.
#[inline(never)]
fn seal(
    plaintext: &[u8],
    nonce: &[u8; NONCE_BYTES],
    key: &[u8; KEY_BYTES],
    ciphertext: &mut [u8],
    tag: &mut [u8; TAG_BYTES],
) {
    let _timing_guard = DataIndependentTiming::enable();
    // The block wipes the keys where they lie, before the timing mode is restored.
    {
        let (_, stream_nonce) = split_nonce(nonce);
        let mut subkey = Zeroizing::new(SecretBytes::<KEY_BYTES>::ZERO);
        let mut poly_key = Zeroizing::new(SecretBytes::<{ poly1305::KEY_BYTES }>::ZERO);
        derive_keys(key, nonce, subkey.expose_secret_mut(), poly_key.expose_secret_mut());
        chacha20::xor_stream(
            plaintext,
            subkey.expose_secret(),
            stream_nonce,
            MESSAGE_COUNTER,
            ciphertext,
        );
        authenticate(ciphertext, poly_key.expose_secret(), tag);
    }
    // `HChaCha20` leaves words of the subkey in the dead frames of the calls.
    bittensor_timing::wipe_stack::<STACK_WORDS>();
}

/// [`decrypt_with`] for buffers of the same length within the limit.
// reason: timing barrier so no secret arithmetic of the caller moves past restoring the timing
// mode.
#[inline(never)]
fn open_with<'output, F: FnOnce(usize) -> Option<&'output mut [u8]>>(
    ciphertext: &[u8],
    tag: [u8; TAG_BYTES],
    nonce: &[u8; NONCE_BYTES],
    key: &[u8; KEY_BYTES],
    acquire: F,
) -> Result<(), DecryptError> {
    let timing = DataIndependentTiming::enable();
    // The block wipes the keys where they lie, before the timing mode is restored.
    let opened = {
        let (_, stream_nonce) = split_nonce(nonce);
        let mut subkey = Zeroizing::new(SecretBytes::<KEY_BYTES>::ZERO);
        let mut poly_key = Zeroizing::new(SecretBytes::<{ poly1305::KEY_BYTES }>::ZERO);
        derive_keys(key, nonce, subkey.expose_secret_mut(), poly_key.expose_secret_mut());
        let mut computed = Zeroizing::new(SecretBytes::<TAG_BYTES>::ZERO);
        authenticate(ciphertext, poly_key.expose_secret(), computed.expose_secret_mut());
        if bittensor_timing::eql(computed.expose_secret(), &tag) {
            match acquire(ciphertext.len()) {
                Some(plaintext) if plaintext.len() == ciphertext.len() => {
                    chacha20::xor_stream(
                        ciphertext,
                        subkey.expose_secret(),
                        stream_nonce,
                        MESSAGE_COUNTER,
                        plaintext,
                    );
                    Ok(())
                }
                Some(plaintext) => Err(DecryptError::LengthMismatch {
                    ciphertext: ciphertext.len(),
                    plaintext: plaintext.len(),
                }),
                None => {
                    Err(DecryptError::LengthMismatch { ciphertext: ciphertext.len(), plaintext: 0 })
                }
            }
        } else {
            Err(DecryptError::TagMismatch)
        }
    };
    // `HChaCha20` leaves words of the subkey in the dead frames of the calls, whether the tag
    // matches or not.
    bittensor_timing::wipe_stack::<STACK_WORDS>();
    drop(timing);
    opened
}

/// The two parts of an `XChaCha20` nonce: the `HChaCha20` nonce, then the `ChaCha20` nonce.
fn split_nonce(
    nonce: &[u8; NONCE_BYTES],
) -> ([u8; chacha20::HCHACHA_NONCE_BYTES], [u8; chacha20::NONCE_BYTES]) {
    let (hchacha_nonce, stream_nonce) =
        array::split::<{ chacha20::HCHACHA_NONCE_BYTES }, { chacha20::NONCE_BYTES }, NONCE_BYTES>(
            nonce,
        );
    (*hchacha_nonce, *stream_nonce)
}

/// Writes into `subkey` the `HChaCha20` subkey of `key` and `nonce`, and into `poly_key` the
/// first 32 bytes of the keystream block of counter 0 under that subkey.
fn derive_keys(
    key: &[u8; KEY_BYTES],
    nonce: &[u8; NONCE_BYTES],
    subkey: &mut [u8; KEY_BYTES],
    poly_key: &mut [u8; poly1305::KEY_BYTES],
) {
    let (hchacha_nonce, stream_nonce) = split_nonce(nonce);
    chacha20::hchacha20(key, hchacha_nonce, subkey);
    chacha20::xor_stream(&[0; poly1305::KEY_BYTES], subkey, stream_nonce, KEY_COUNTER, poly_key);
}

/// Writes into `tag` the Poly1305 tag of `ciphertext` with empty associated data: the
/// ciphertext padded with zeros to whole blocks, then the two little-endian lengths.
fn authenticate(
    ciphertext: &[u8],
    poly_key: &[u8; poly1305::KEY_BYTES],
    tag: &mut [u8; TAG_BYTES],
) {
    let mut mac = Poly1305::EMPTY;
    mac.initialize(poly_key);
    let (blocks, tail) = ciphertext.as_chunks::<{ poly1305::BLOCK_BYTES }>();
    mac.absorb_blocks(blocks);
    if !tail.is_empty() {
        let mut padded = [0_u8; poly1305::BLOCK_BYTES];
        // reason: the tail is shorter than a block and bounds the copy.
        for (byte, value) in padded.iter_mut().zip(tail) {
            *byte = *value;
        }
        mac.absorb_blocks(&[padded]);
    }
    let lengths =
        (u128::from(cast::widen_usize_to_u64(ciphertext.len())) << u64::BITS).to_le_bytes();
    mac.absorb_blocks(&[lengths]);
    mac.finalize(tag);
}

#[cfg(test)]
mod tests {
    use core::array;

    use super::*;

    #[test]
    fn hchacha20_matches_the_xchacha_draft_vector() {
        let key: [u8; KEY_BYTES] = array::from_fn(|index| u8::try_from(index).unwrap());
        let nonce = [0, 0, 0, 0x09, 0, 0, 0, 0x4A, 0, 0, 0, 0, 0x31, 0x41, 0x59, 0x27];
        let expected = [
            0x82, 0x41, 0x3B, 0x42, 0x27, 0xB2, 0x7B, 0xFE, 0xD3, 0x0E, 0x42, 0x50, 0x8A, 0x87,
            0x7D, 0x73, 0xA0, 0xF9, 0xE4, 0xD5, 0x8A, 0x74, 0xA8, 0x53, 0xC1, 0x2E, 0xC4, 0x13,
            0x26, 0xD3, 0xEC, 0xDC,
        ];
        let mut actual = [0; KEY_BYTES];
        chacha20::hchacha20(&key, nonce, &mut actual);
        assert_eq!(actual, expected);
    }

    #[test]
    fn the_limit_is_the_counter_range_after_the_key_block() {
        assert_eq!(MAX_MESSAGE_BYTES, 64_u64 * ((1_u64 << 32_u32) - 1_u64));
    }
}
