//! The hashes of Substrate, Ethereum and BIP-39, each with the one-shot form the chain names.
//!
//! A hash whose input may be secret runs in data-independent timing and wipes its state when it
//! finishes; xxHash64, whose input is public, does neither.

use bittensor_timing::DataIndependentTiming;

use crate::hash::blake2b::Blake2b;
use crate::hash::keccak::{Keccak256, Sha3_256};
use crate::hash::sha2::{Sha256, Sha384};

pub mod blake2b;
pub mod blake3;
mod block;
pub mod hkdf;
pub mod hmac;
pub mod keccak;
pub mod pbkdf2;
pub mod sha2;
pub mod xxhash;

/// Bytes of the output of [`blake2_128`].
pub const BLAKE2_128_BYTES: usize = 16;

/// Bytes of the output of [`blake2_256`].
pub const BLAKE2_256_BYTES: usize = 32;

/// Bytes of the output of [`twox_64`].
pub const TWOX_64_BYTES: usize = 8;

/// Bytes of the output of [`twox_128`].
pub const TWOX_128_BYTES: usize = 16;

/// Bytes of the output of [`twox_256`].
pub const TWOX_256_BYTES: usize = 32;

/// The seeds of the xxHash64 lanes of `twox_256`, in output order; `twox_64` and `twox_128` use
/// a prefix of them.
const TWOX_SEEDS: [u64; 4] = [0, 1, 2, 3];

/// Bytes of one xxHash64 lane of a `twox` output.
const TWOX_LANE_BYTES: usize = size_of::<u64>();

/// Writes the 16-byte `BLAKE2b` digest of `input`: Substrate's `blake2_128`.
// reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
// of the timing mode.
// laws: unverified -- runs under bittensor_timing data-independent timing barrier
#[inline(never)]
pub fn blake2_128(input: &[u8], output: &mut [u8; BLAKE2_128_BYTES]) {
    let _timing_guard = DataIndependentTiming::enable();
    let mut state = Blake2b::<BLAKE2_128_BYTES>::EMPTY;
    state.update_in_timing(input);
    state.finalize_in_timing(output);
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Writes the 16-byte `BLAKE2b` digest of public `input` without enabling DIT or wiping state.
pub fn blake2_128_public(input: &[u8], output: &mut [u8; BLAKE2_128_BYTES]) {
    blake2b::hash_public(input, output);
}

/// Writes the 32-byte `BLAKE2b` digest of `input`: Substrate's `blake2_256`.
// reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
// of the timing mode.
// laws: unverified -- runs under bittensor_timing data-independent timing barrier
#[inline(never)]
pub fn blake2_256(input: &[u8], output: &mut [u8; BLAKE2_256_BYTES]) {
    let _timing_guard = DataIndependentTiming::enable();
    let mut state = Blake2b::<BLAKE2_256_BYTES>::EMPTY;
    state.update_in_timing(input);
    state.finalize_in_timing(output);
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Writes the 32-byte `BLAKE2b` digest of public `input` without enabling DIT or wiping state.
pub fn blake2_256_public(input: &[u8], output: &mut [u8; BLAKE2_256_BYTES]) {
    blake2b::hash_public(input, output);
}

/// Writes the 32-byte BLAKE3 digest of `input`.
// reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
// of the timing mode.
// laws: unverified -- runs under bittensor_timing data-independent timing barrier
#[inline(never)]
pub fn blake3(input: &[u8], output: &mut [u8; blake3::DIGEST_BYTES]) {
    let _timing_guard = DataIndependentTiming::enable();
    blake3::hash_in_timing(input, output);
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Writes the 32-byte BLAKE3 digest of public `input` without enabling DIT or wiping state.
pub fn blake3_public(input: &[u8], output: &mut [u8; blake3::DIGEST_BYTES]) {
    blake3::hash_public(input, output);
}

/// Writes the Keccak-256 digest of `input`, Ethereum's hash.
// reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
// of the timing mode.
// laws: unverified -- runs under bittensor_timing data-independent timing barrier
#[inline(never)]
pub fn keccak_256(input: &[u8], output: &mut [u8; keccak::DIGEST_256_BYTES]) {
    let _timing_guard = DataIndependentTiming::enable();
    Keccak256::hash_in_timing(input, output);
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Writes the Keccak-256 digest of public `input` without enabling DIT or wiping state.
pub fn keccak_256_public(input: &[u8], output: &mut [u8; keccak::DIGEST_256_BYTES]) {
    keccak::keccak256_public(input, output);
}

/// Writes the FIPS 202 SHA3-256 digest of `input`.
// reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
// of the timing mode.
// laws: unverified -- runs under bittensor_timing data-independent timing barrier
#[inline(never)]
pub fn sha3_256(input: &[u8], output: &mut [u8; keccak::DIGEST_256_BYTES]) {
    let _timing_guard = DataIndependentTiming::enable();
    Sha3_256::hash_in_timing(input, output);
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Writes the FIPS 202 SHA3-256 digest of public `input` without enabling DIT or wiping state.
pub fn sha3_256_public(input: &[u8], output: &mut [u8; keccak::DIGEST_256_BYTES]) {
    keccak::sha3_256_public(input, output);
}

/// Writes the FIPS 180-4 SHA-256 digest of `input`.
// reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
// of the timing mode.
// laws: unverified -- runs under bittensor_timing data-independent timing barrier
#[inline(never)]
pub fn sha2_256(input: &[u8], output: &mut [u8; sha2::SHA256_DIGEST_BYTES]) {
    let _timing_guard = DataIndependentTiming::enable();
    let mut state = Sha256::EMPTY;
    state.update_in_timing(input);
    state.finalize_in_timing(output);
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Writes the FIPS 180-4 SHA-256 digest of public `input` without enabling DIT or wiping state.
pub fn sha2_256_public(input: &[u8], output: &mut [u8; sha2::SHA256_DIGEST_BYTES]) {
    sha2::sha256_public(input, output);
}

/// Writes the FIPS 180-4 SHA-384 digest of `input`.
// reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
// of the timing mode.
// laws: unverified -- runs under bittensor_timing data-independent timing barrier
#[inline(never)]
pub fn sha2_384(input: &[u8], output: &mut [u8; sha2::SHA384_DIGEST_BYTES]) {
    let _timing_guard = DataIndependentTiming::enable();
    let mut state = Sha384::EMPTY;
    state.update_in_timing(input);
    state.finalize_in_timing(output);
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Writes the FIPS 180-4 SHA-384 digest of public `input` without enabling DIT or wiping state.
pub fn sha2_384_public(input: &[u8], output: &mut [u8; sha2::SHA384_DIGEST_BYTES]) {
    Sha384::hash_public(input, output);
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Writes Substrate's `twox_64` of `input`: xxHash64 under seed 0, least significant byte first.
pub const fn twox_64(input: &[u8], output: &mut [u8; TWOX_64_BYTES]) {
    twox(input, output);
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Writes Substrate's `twox_128` of `input`: xxHash64 under seeds 0 and 1, concatenated.
pub const fn twox_128(input: &[u8], output: &mut [u8; TWOX_128_BYTES]) {
    twox(input, output);
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Writes Substrate's `twox_256` of `input`: xxHash64 under seeds 0 to 3, concatenated.
pub const fn twox_256(input: &[u8], output: &mut [u8; TWOX_256_BYTES]) {
    twox(input, output);
}

/// Writes one xxHash64 lane of `input` per eight bytes of `output`, under the seeds in order.
const fn twox<const BYTES: usize>(input: &[u8], output: &mut [u8; BYTES]) {
    const { assert!(BYTES.is_multiple_of(TWOX_LANE_BYTES), "a twox output is whole lanes") };
    let (mut lanes, _) = output.as_chunks_mut::<TWOX_LANE_BYTES>();
    let mut seeds = TWOX_SEEDS.as_slice();
    // Bound: each pass takes one lane from `lanes` and one seed from `seeds`, stopping when either ends.
    while let (Some((lane, later)), Some((seed, after))) =
        (lanes.split_first_mut(), seeds.split_first())
    {
        *lane = xxhash::digest(*seed, input).to_le_bytes();
        lanes = later;
        seeds = after;
    }
}
