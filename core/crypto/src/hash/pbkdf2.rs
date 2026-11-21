//! The PBKDF2-HMAC-SHA-512 seed of BIP-39 as Substrate derives it: from the mnemonic's entropy
//! rather than its words.

use timing::DataIndependentTiming;

use crate::hash::hmac::HmacSha512;
use crate::hash::sha2;
use crate::wipe;

/// Words of a SHA-512 chaining value or digest.
const DIGEST_WORDS: usize = 8;

/// Words of a SHA-512 message schedule block.
const SCHEDULE_WORDS: usize = 16;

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
#[inline(never)]
pub fn seed_from_entropy(
    entropy: &[u8],
    password: &[u8],
    output: &mut [u8; sha2::SHA512_DIGEST_BYTES],
) {
    let _timing_guard = DataIndependentTiming::enable();
    HmacSha512::with_key_in_timing(entropy, |keyed| seed_from_keyed(password, keyed, output));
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

/// [`seed_from_entropy`] with the HMAC state keyed by the entropy, under one timing guard and
/// one wipe at exit.
fn seed_from_keyed(
    password: &[u8],
    keyed: &mut HmacSha512,
    output: &mut [u8; sha2::SHA512_DIGEST_BYTES],
) {
    let (inner, outer) = keyed.hashes_mut();
    let mut inner_prefix = *inner.chaining_value();
    let outer_prefix = *outer.chaining_value();
    inner.update_in_timing(SALT_PREFIX);
    inner.update_in_timing(password);
    inner.update_in_timing(&FIRST_BLOCK);
    let mut current = inner.finalize_words();
    let mut schedule = [0_u64; SCHEDULE_WORDS];
    compress_hmac_digest(&outer_prefix, &mut current, &mut schedule);
    let mut accumulated = current;
    for _ in 1..ITERATIONS {
        compress_hmac_digest(&inner_prefix, &mut current, &mut schedule);
        compress_hmac_digest(&outer_prefix, &mut current, &mut schedule);
        // reason: both arrays hold the eight 64-bit SHA-512 digest words.
        for (acc_word, next_word) in accumulated.iter_mut().zip(current) {
            *acc_word ^= next_word;
        }
    }
    sha2::write_sha512_digest(&accumulated, output);
    wipe::u64s(&mut inner_prefix);
    wipe::u64s(&mut current);
    wipe::u64s(&mut accumulated);
    wipe::u64s(&mut schedule);
}
