//! Pseudorandom polynomial sampling for FIPS 204 ML-DSA-65 (`ExpandA` / `RejNTTPoly`,
//! `ExpandS` / `RejBoundedPoly`, `ExpandMask`, and `SampleInBall`), including Subtensor's
//! consensus-bounded verification samplers (`<= 894` XOF bytes for `RejNTTPoly`, `<= 221` XOF
//! bytes for `SampleInBall`).

use core::slice;

use zeroize::Zeroizing;

use crate::hash::keccak::{self, Shake128, Shake256};
use crate::mldsa::poly::Poly;
use crate::mldsa::{field, pack};
use crate::wipe::SecretBytes;

/// Subtensor consensus maximum logical SHAKE128 output bytes per `ExpandA` polynomial (`298 * 3`).
pub(crate) const REJ_NTT_MAX_BYTES: usize = 894;

/// Maximum 3-byte draws in bounded `RejNTTPoly` (`894 / 3 = 298`).
const REJ_NTT_MAX_DRAWS: usize = REJ_NTT_MAX_BYTES / THREE_BYTES;

/// Subtensor consensus maximum logical SHAKE256 output bytes for `SampleInBall`, including the
/// initial 8 sign bytes.
pub(crate) const SAMPLE_IN_BALL_MAX_BYTES: usize = 221;

/// Bytes of a public matrix seed `rho`.
const RHO_BYTES: usize = 32;

/// Bytes of a secret expansion seed `rho_prime` or `rho_prime_prime`.
const SEED_64_BYTES: usize = 64;

/// Bytes per candidate in `CoeffFromThreeBytes`.
const THREE_BYTES: usize = 3;

/// Initial sign-bit bytes squeezed by `SampleInBall`.
const SIGN_BYTES: usize = 8;

/// Chunk size for `SampleInBall` squeezing (small stack buffer, few Keccak squeeze calls).
const BALL_CHUNK_BYTES: usize = 64;

/// Chunk size for `ExpandMask`: 20 bytes = 4 five-byte pairs = 8 coefficients (32 iterations = 640
/// bytes), avoiding a 640-byte stack buffer on Cortex-M33.
const MASK_CHUNK_BYTES: usize = 20;

/// Coefficients unpacked per [`MASK_CHUNK_BYTES`] chunk of `ExpandMask`.
const MASK_CHUNK_COEFFS: usize = 8;

/// Exclusive upper bound on accepted nibbles for `eta = 4` (`0..=8` maps to `4..-4`).
const MAX_ETA4_EXCLUSIVE: u8 = 9;

/// Mask clearing the top bit of the third byte in `CoeffFromThreeBytes`.
const THREE_BYTE_HIGH_MASK: u8 = 0x7F;

/// Mask for the low nibble of a byte.
const LOW_NIBBLE_MASK: u8 = 0x0F;

const _: () = assert!(
    REJ_NTT_MAX_BYTES == REJ_NTT_MAX_DRAWS * THREE_BYTES
        && keccak::RATE_SHAKE128.is_multiple_of(THREE_BYTES),
    "REJ_NTT_MAX_BYTES and SHAKE128 rate are exact multiples of 3 bytes"
);

/// Byte source abstraction for bounded samplers so tests can exercise exact budget boundaries.
pub(crate) trait ByteSource {
    /// Fills `output` with the next logical XOF bytes.
    fn fill(&mut self, output: &mut [u8]);
}

impl<const RATE: usize> ByteSource for keccak::KeccakReader<RATE> {
    fn fill(&mut self, output: &mut [u8]) {
        self.squeeze(output);
    }
}

/// Decodes a 23-bit candidate from 3 bytes (`CoeffFromThreeBytes`, FIPS 204 Algorithm 14),
/// returning `Some(coeff)` when `coeff < q`.
const fn coeff_from_three_bytes(triple: [u8; THREE_BYTES]) -> Option<i32> {
    let [b0, b1, b2] = triple;
    let value = i32::from_le_bytes([b0, b1, b2 & THREE_BYTE_HIGH_MASK, 0]);
    if value < field::MODULUS { Some(value) } else { None }
}

/// Consumes 3-byte candidates from `block` into `slots`, returning `true` once 256 are accepted.
fn absorb_ntt_triples(block: &[u8], slots: &mut slice::IterMut<'_, i32>) -> bool {
    let (triples, _) = block.as_chunks::<THREE_BYTES>();
    for &triple in triples {
        if let Some(coeff) = coeff_from_three_bytes(triple)
            && let Some(slot) = slots.next()
        {
            *slot = coeff;
            if slots.len() == 0 {
                return true;
            }
        }
    }
    slots.len() == 0
}

/// Samples one matrix entry `A_hat[row][col]` with FIPS 204 Algorithm 30 (`RejNTTPoly`) for
/// keygen and signing, absorbing `rho || [col, row]` into SHAKE128.
// reason: stack-frame barrier keeping the 168-byte SHAKE128 block and sponge out of keygen and
// sign loop frames.
#[inline(never)]
pub(crate) fn rej_ntt_poly_unbounded(rho: &[u8; RHO_BYTES], col: u8, row: u8, output: &mut Poly) {
    let mut xof = Shake128::EMPTY;
    xof.update(rho);
    xof.update(&[col, row]);
    let mut reader = xof.reader();
    let mut block = [0_u8; keccak::RATE_SHAKE128];
    let mut slots = output.coefficients_mut().iter_mut();
    // Bound: none in FIPS 204. Each pass squeezes 56 three-byte candidates, each rejected with
    // probability `8191 / 8388608 < 10^-3`, so 5 blocks fill 256 coefficients for almost all seeds.
    while slots.len() != 0 {
        reader.squeeze(&mut block);
        if absorb_ntt_triples(&block, &mut slots) {
            break;
        }
    }
}

/// Samples one matrix entry `A_hat[row][col]` under Subtensor's consensus bound (`<= 894` logical
/// SHAKE128 bytes = 298 three-byte draws), returning `false` if the budget is exhausted.
// reason: stack-frame barrier keeping the 168-byte SHAKE128 block and sponge out of verify's frame.
#[inline(never)]
pub(crate) fn rej_ntt_poly_bounded(
    rho: &[u8; RHO_BYTES],
    col: u8,
    row: u8,
    output: &mut Poly,
) -> bool {
    let mut xof = Shake128::EMPTY;
    xof.update(rho);
    xof.update(&[col, row]);
    let mut reader = xof.reader();
    rej_ntt_poly_bounded_from_source(&mut reader, output)
}

/// Core bounded `RejNTTPoly` reading at most [`REJ_NTT_MAX_BYTES`] bytes from `source`.
pub(crate) fn rej_ntt_poly_bounded_from_source<S: ByteSource>(
    source: &mut S,
    output: &mut Poly,
) -> bool {
    let mut block = [0_u8; keccak::RATE_SHAKE128];
    let mut slots = output.coefficients_mut().iter_mut();
    let mut remaining = REJ_NTT_MAX_BYTES;
    // Bound: `remaining` decreases by at least 3 bytes per pass, at most 6 passes (`894` bytes).
    while remaining != 0 && slots.len() != 0 {
        let take = remaining.min(block.len());
        let Some(slice) = block.get_mut(..take) else { return false };
        source.fill(slice);
        remaining = remaining.saturating_sub(take);
        if absorb_ntt_triples(slice, &mut slots) {
            return true;
        }
    }
    slots.len() == 0
}

/// Samples one secret polynomial `s1[r]` or `s2[r]` with FIPS 204 Algorithm 31 (`RejBoundedPoly`,
/// `eta = 4`), absorbing `rho_prime || nonce.to_le_bytes()` into SHAKE256.
// reason: stack-frame barrier keeping the secret SHAKE256 sponge and 136-byte rate buffer out of
// keygen's frame.
#[inline(never)]
pub(crate) fn rej_bounded_poly(rho_prime: &[u8; SEED_64_BYTES], nonce: u16, output: &mut Poly) {
    let mut xof = Zeroizing::new(Shake256::EMPTY);
    xof.update(rho_prime);
    xof.update(&nonce.to_le_bytes());
    let mut reader = Zeroizing::new(xof.reader());
    let mut block = Zeroizing::new(SecretBytes::<{ keccak::RATE_256 }>::ZERO);
    let mut slots = output.coefficients_mut().iter_mut();
    // Bound: none in FIPS 204. Each pass squeezes 272 nibbles, each accepted with probability 9/16,
    // so 2-3 blocks fill all 256 coefficients in virtually every case.
    while slots.len() != 0 {
        reader.squeeze(block.expose_secret_mut());
        for &byte in block.expose_secret() {
            accept_eta4_nibble(byte & LOW_NIBBLE_MASK, &mut slots);
            accept_eta4_nibble(byte >> 4_u32, &mut slots);
            if slots.len() == 0 {
                break;
            }
        }
    }
}

/// Accepts one nibble `0..=8` as `4 - nibble` into `slots`.
fn accept_eta4_nibble(nibble: u8, slots: &mut slice::IterMut<'_, i32>) {
    if nibble < MAX_ETA4_EXCLUSIVE
        && let Some(slot) = slots.next()
    {
        // reason: `nibble <= 8`, so `4 - nibble` is in `[-4, 4]`.
        *slot = field::ETA.wrapping_sub(i32::from(nibble));
    }
}

/// Samples one masking polynomial `y[r]` with FIPS 204 Algorithm 34 (`ExpandMask`,
/// `gamma1 = 2^19`), streaming 20-byte chunks from `SHAKE256(rho_prime_prime || nonce_le)`.
// reason: stack-frame barrier keeping the secret SHAKE256 sponge out of signing's loop frame.
#[inline(never)]
pub(crate) fn expand_mask_poly(
    rho_prime_prime: &[u8; SEED_64_BYTES],
    nonce: u16,
    output: &mut Poly,
) {
    let mut xof = Zeroizing::new(Shake256::EMPTY);
    xof.update(rho_prime_prime);
    xof.update(&nonce.to_le_bytes());
    let mut reader = Zeroizing::new(xof.reader());
    let mut chunk = Zeroizing::new(SecretBytes::<MASK_CHUNK_BYTES>::ZERO);
    let (coeff_groups, _) = output.coefficients_mut().as_chunks_mut::<MASK_CHUNK_COEFFS>();
    for group in coeff_groups {
        reader.squeeze(chunk.expose_secret_mut());
        let (five_byte_chunks, _) = chunk.expose_secret().as_chunks::<{ pack::Z_PAIR_BYTES }>();
        let (pairs, _) = group.as_chunks_mut::<2>();
        // reason: 20 bytes hold 4 five-byte chunks matching 4 pairs of 8 coefficients.
        for (pair, &five) in pairs.iter_mut().zip(five_byte_chunks) {
            *pair = pack::unpack_z_pair(five);
        }
    }
}

/// Samples the sparse challenge polynomial `c` (FIPS 204 Algorithm 29, `tau = 49`) for signing.
// reason: stack-frame barrier keeping the SHAKE256 sponge and chunk buffer out of signing's frame.
#[inline(never)]
pub(crate) fn in_ball_unbounded(c_tilde: &[u8; field::C_TILDE_BYTES], output: &mut Poly) {
    let mut xof = Shake256::EMPTY;
    xof.update(c_tilde);
    let mut reader = xof.reader();
    let mut signs = [0_u8; SIGN_BYTES];
    reader.squeeze(&mut signs);
    output.clear();
    let mut buffer = [0_u8; BALL_CHUNK_BYTES];
    let mut cursor = buffer.len();
    let start = field::N.saturating_sub(field::TAU);
    for target in start..field::N {
        let pick = next_bounded_pick_unbounded(&mut reader, &mut buffer, &mut cursor, target);
        apply_ball_step(signs, target, pick, output);
    }
}

/// Samples the sparse challenge polynomial `c` under Subtensor's consensus bound
/// (`<= 221` logical SHAKE256 bytes including the 8 sign bytes), returning `false` on exhaustion.
// reason: stack-frame barrier keeping the SHAKE256 sponge and chunk buffer out of verify's frame.
#[inline(never)]
pub(crate) fn in_ball_bounded(c_tilde: &[u8; field::C_TILDE_BYTES], output: &mut Poly) -> bool {
    let mut xof = Shake256::EMPTY;
    xof.update(c_tilde);
    let mut reader = xof.reader();
    in_ball_bounded_from_source(&mut reader, output)
}

/// Core bounded `SampleInBall` reading at most [`SAMPLE_IN_BALL_MAX_BYTES`] bytes from `source`.
pub(crate) fn in_ball_bounded_from_source<S: ByteSource>(
    source: &mut S,
    output: &mut Poly,
) -> bool {
    let mut signs = [0_u8; SIGN_BYTES];
    source.fill(&mut signs);
    output.clear();
    let mut buffer = [0_u8; BALL_CHUNK_BYTES];
    let mut position: usize = 0;
    let mut valid: usize = 0;
    let mut remaining = SAMPLE_IN_BALL_MAX_BYTES.saturating_sub(SIGN_BYTES);
    let start = field::N.saturating_sub(field::TAU);
    for target in start..field::N {
        let Some(pick) = next_bounded_pick_capped(
            source,
            &mut buffer,
            &mut position,
            &mut valid,
            &mut remaining,
            target,
        ) else {
            return false;
        };
        apply_ball_step(signs, target, pick, output);
    }
    true
}

/// Applies one Fisher-Yates placement step of `SampleInBall`.
fn apply_ball_step(signs: [u8; SIGN_BYTES], target: usize, pick: usize, output: &mut Poly) {
    let moved = output.coefficients().get(pick).copied().unwrap_or(0_i32);
    if let Some(target_slot) = output.coefficients_mut().get_mut(target) {
        *target_slot = moved;
    }
    let bit_index = target.saturating_sub(field::N.saturating_sub(field::TAU));
    let sign_byte = signs.get(bit_index >> 3_u32).copied().unwrap_or(0);
    let shift = u32::try_from(bit_index & 7).unwrap_or(0);
    let bit = sign_byte.wrapping_shr(shift) & 1;
    // reason: `bit` is `0` or `1`, so `1 - 2 * bit` is `+1` or `-1`.
    let sign = 1_i32.wrapping_sub(i32::from(bit).wrapping_mul(2));
    if let Some(pick_slot) = output.coefficients_mut().get_mut(pick) {
        *pick_slot = sign;
    }
}

/// Draws bytes from `reader` until one satisfies `usize::from(byte) <= target`.
fn next_bounded_pick_unbounded(
    reader: &mut keccak::KeccakReader<{ keccak::RATE_256 }>,
    buffer: &mut [u8; BALL_CHUNK_BYTES],
    cursor: &mut usize,
    target: usize,
) -> usize {
    // Bound: none in FIPS 204. `target >= 207`, so each byte succeeds with probability >= 208/256.
    loop {
        if *cursor >= buffer.len() {
            reader.squeeze(buffer);
            *cursor = 0;
        }
        let byte = buffer.get(*cursor).copied().unwrap_or(0);
        *cursor = cursor.saturating_add(1);
        let pick = usize::from(byte);
        if pick <= target {
            return pick;
        }
    }
}

/// Draws bytes from `source` within `remaining` budget until `usize::from(byte) <= target`.
fn next_bounded_pick_capped<S: ByteSource>(
    source: &mut S,
    buffer: &mut [u8; BALL_CHUNK_BYTES],
    position: &mut usize,
    valid: &mut usize,
    remaining: &mut usize,
    target: usize,
) -> Option<usize> {
    // Bound: each iteration advances `position` or reduces `remaining`, at most 213 iterations.
    loop {
        if *position >= *valid {
            if *remaining == 0 {
                return None;
            }
            let take = (*remaining).min(buffer.len());
            let slice = buffer.get_mut(..take)?;
            source.fill(slice);
            *remaining = remaining.saturating_sub(take);
            *position = 0;
            *valid = take;
        }
        let byte = buffer.get(*position).copied()?;
        *position = position.saturating_add(1);
        let pick = usize::from(byte);
        if pick <= target {
            return Some(pick);
        }
    }
}
