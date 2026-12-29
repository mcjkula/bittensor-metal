//! The PBKDF2-HMAC-SHA-512 seed of BIP-39 as Substrate derives it: from the mnemonic's entropy
//! rather than its words.

use bittensor_timing::DataIndependentTiming;
use zeroize::Zeroizing;

use crate::hash::sha2::{self, Sha512};
use crate::{cast, wipe};

/// Words of a SHA-512 chaining value or digest.
const DIGEST_WORDS: usize = 8;

/// Words of a SHA-512 message schedule block.
const SCHEDULE_WORDS: usize = 16;

/// Byte masking each key-block byte for the HMAC inner hash.
const INNER_PAD: u8 = 0x36;

/// Byte toggling each inner-padded key-block byte to the outer pad (`0x36 ^ 0x5C`).
const INNER_TO_OUTER_PAD: u8 = INNER_PAD ^ 0x5C;

/// The salt in front of the password.
const SALT_PREFIX: &[u8] = b"mnemonic";

/// The index of the one block of output, big-endian.
const FIRST_BLOCK: [u8; 4] = 1_u32.to_be_bytes();

/// Iterations of PBKDF2.
const ITERATIONS: u32 = 2048;

/// SHA-512 padding marker word following an 8-word (64-byte) inner digest.
const SHA512_PAD_MARKER: u64 = 0x8000_0000_0000_0000;

/// Bit length of a 128-byte HMAC key block followed by a 64-byte SHA-512 digest: `(128 + 64) * 8`.
const SHA512_HMAC_DIGEST_BITS: u64 = 1536;

/// Writes the 64-byte seed of `entropy` and `password`, whose bytes are taken as they are,
/// without Unicode normalization.
// reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
// of the timing mode.
// laws: unverified -- runs under bittensor_timing data-independent timing barrier
#[inline(never)]
pub fn seed_from_entropy(
    entropy: &[u8],
    password: &[u8],
    output: &mut [u8; sha2::SHA512_DIGEST_BYTES],
) {
    let _timing_guard = DataIndependentTiming::enable();
    let mut inner_prefix = [0_u64; DIGEST_WORDS];
    let mut outer_prefix = [0_u64; DIGEST_WORDS];
    let mut current = [0_u64; DIGEST_WORDS];
    derive_prefixes(entropy, &mut inner_prefix, &mut outer_prefix);
    first_inner_digest(&inner_prefix, password, &mut current);
    iterate(&inner_prefix, &outer_prefix, &mut current, output);
    wipe::u64s(&mut inner_prefix);
    wipe::u64s(&mut outer_prefix);
    wipe::u64s(&mut current);
}

/// Hashes a key longer than one SHA-512 block into `output`.
// reason: keeps the 216-byte `Sha512` state off `derive_prefixes`'s frame for short keys (such as
// BIP-39 entropy) on Cortex-M33.
#[inline(never)]
fn hash_long_key(key: &[u8], output: &mut [u8; sha2::SHA512_DIGEST_BYTES]) {
    let mut digest = Sha512::EMPTY;
    digest.update_in_timing(key);
    digest.finalize_in_timing(output);
}

/// Computes the HMAC-SHA-512 inner and outer single-block midstate chaining values for `entropy`.
// reason: keeps the 128-byte padded key block off `first_inner_digest` and `iterate_pbkdf2` frames
// on Cortex-M33.
#[inline(never)]
fn derive_prefixes(
    entropy: &[u8],
    inner_prefix: &mut [u64; DIGEST_WORDS],
    outer_prefix: &mut [u64; DIGEST_WORDS],
) {
    let mut key_block = [0_u8; sha2::SHA512_BLOCK_BYTES];
    if entropy.len() > sha2::SHA512_BLOCK_BYTES {
        if let Some(head) = key_block.first_chunk_mut::<{ sha2::SHA512_DIGEST_BYTES }>() {
            hash_long_key(entropy, head);
        }
    } else {
        // reason: `entropy.len() <= SHA512_BLOCK_BYTES` is checked above.
        for (slot, &byte) in key_block.iter_mut().zip(entropy) {
            *slot = byte;
        }
    }
    for byte in &mut key_block {
        *byte ^= INNER_PAD;
    }
    *inner_prefix = sha2::SHA512_INITIAL;
    sha2::sha512_compress_block_in_timing(&key_block, inner_prefix);
    for byte in &mut key_block {
        *byte ^= INNER_TO_OUTER_PAD;
    }
    *outer_prefix = sha2::SHA512_INITIAL;
    sha2::sha512_compress_block_in_timing(&key_block, outer_prefix);
    wipe::bytes(&mut key_block);
}

/// Computes the inner SHA-512 digest of `SALT_PREFIX || password || FIRST_BLOCK` starting from
/// `inner_prefix`.
// reason: keeps the 216-byte `Sha512` state off `derive_prefixes` and `iterate_pbkdf2` frames on
// Cortex-M33.
#[inline(never)]
fn first_inner_digest(
    inner_prefix: &[u64; DIGEST_WORDS],
    password: &[u8],
    first_inner: &mut [u64; DIGEST_WORDS],
) {
    let mut inner = Zeroizing::new(Sha512::from_prefix(
        inner_prefix,
        cast::widen_usize_to_u128(sha2::SHA512_BLOCK_BYTES),
    ));
    inner.update_in_timing(SALT_PREFIX);
    inner.update_in_timing(password);
    inner.update_in_timing(&FIRST_BLOCK);
    *first_inner = inner.finalize_words();
}

/// Compresses the fixed-padding block `[words[0..8], 0x8000..., 0..0, 1536]` from `prefix` into
/// `words` in place.
fn compress_hmac_digest(
    prefix: &[u64; DIGEST_WORDS],
    words: &mut [u64; DIGEST_WORDS],
    schedule: &mut [u64; SCHEDULE_WORDS],
) {
    let [u0, u1, u2, u3, u4, u5, u6, u7] = *words;
    *schedule = [
        u0,
        u1,
        u2,
        u3,
        u4,
        u5,
        u6,
        u7,
        SHA512_PAD_MARKER,
        0,
        0,
        0,
        0,
        0,
        0,
        SHA512_HMAC_DIGEST_BITS,
    ];
    *words = *prefix;
    sha2::sha512_compress_words(schedule, words);
}

/// Runs the outer hash of iteration 1 and all remaining PBKDF2 iterations into `output`.
// reason: stack-frame barrier separating the 128-byte `schedule` and 64-byte `accumulated` from
// `derive_prefixes` and `first_inner_digest` on Cortex-M33.
#[inline(never)]
fn iterate(
    inner_prefix: &[u64; DIGEST_WORDS],
    outer_prefix: &[u64; DIGEST_WORDS],
    current: &mut [u64; DIGEST_WORDS],
    output: &mut [u8; sha2::SHA512_DIGEST_BYTES],
) {
    let mut schedule = [0_u64; SCHEDULE_WORDS];
    compress_hmac_digest(outer_prefix, current, &mut schedule);
    let mut accumulated = *current;
    for _ in 1..ITERATIONS {
        compress_hmac_digest(inner_prefix, current, &mut schedule);
        compress_hmac_digest(outer_prefix, current, &mut schedule);
        // reason: both arrays hold the eight 64-bit SHA-512 digest words.
        for (acc_word, next_word) in accumulated.iter_mut().zip(*current) {
            *acc_word ^= next_word;
        }
    }
    sha2::write_sha512_digest(&accumulated, output);
    wipe::u64s(&mut accumulated);
    wipe::u64s(&mut schedule);
}
