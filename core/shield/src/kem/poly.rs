//! Polynomials of ML-KEM: 256 coefficients modulo q, the number-theoretic transform and its
//! inverse, the base multiplication, the 12-bit byte encoding, the compression of FIPS 203 and
//! the centred binomial noise.

use core::error::Error;
#[cfg(not(target_pointer_width = "64"))]
use core::mem;
use core::{fmt, slice};

use bittensor_crypto::hash::keccak::{self, Shake128, Shake256};
use bittensor_crypto::wipe::SecretBytes;
use zeroize::{Zeroize, Zeroizing};

use crate::cast;
use crate::kem::field;

/// Bytes of the 12-bit encoding of a polynomial.
pub(crate) const ENCODED_BYTES: usize = field::N / 2 * 3;

/// Bytes of a seed that the noise and the matrix are expanded from.
pub(crate) const SEED_BYTES: usize = 32;

/// Bytes of a 1-bit compressed polynomial (one message).
pub(crate) const COMPRESSED_1_BYTES: usize = field::N / 8;

/// Bytes of a 4-bit compressed polynomial (`d_v`).
pub(crate) const COMPRESSED_4_BYTES: usize = field::N / 2;

/// Bytes of a 10-bit compressed polynomial (`d_u`).
pub(crate) const COMPRESSED_10_BYTES: usize = field::N / 4 * 5;

/// Bits of one coefficient in the 12-bit encoding.
const ENCODED_BITS: u32 = 12;

/// Coefficients that one group of the 12-bit encoding holds.
pub(crate) const PAIR: usize = 2;

/// Bytes of one group of the 12-bit encoding.
const TRIPLE: usize = 3;

/// The shift between the second coefficient of a group and the byte boundary.
const PAIR_SHIFT: u32 = 4;

/// Bytes of the SHAKE128 matrix seed input: `rho` followed by its two coordinates.
const MATRIX_INPUT_BYTES: usize = SEED_BYTES + PAIR;

/// Bytes of the SHAKE256 noise seed input: the seed followed by its domain nonce byte.
const NOISE_INPUT_BYTES: usize = SEED_BYTES + 1;

/// The modulus q as the unsigned value of a 12-bit field.
const MODULUS_UNSIGNED: u16 = 3329;

const _: () =
    assert!(MODULUS_UNSIGNED.cast_signed() == field::MODULUS, "both forms of the modulus hold q");

/// Half the coefficients of one polynomial, for the final inverse layer.
const HALF_N: usize = field::N / 2;

/// Coefficients that one base multiplication combines: two pairs of degree-one polynomials.
pub(crate) const BASE_COEFFICIENTS: usize = 4;

/// The entries of [`field::ZETAS`] that the base multiplication skips: it uses the last 64.
const BASE_ZETA_OFFSET: usize = 63;

/// Bytes of noise squeezed for one polynomial: two bits per coefficient for each of the two
/// binomial halves of eta = 2.
const NOISE_BYTES: usize = field::N / PAIR;

/// Coefficients drawn from one 32-bit word of noise.
const NOISE_GROUP: usize = 8;

/// Bytes of one word of noise.
const NOISE_WORD_BYTES: usize = 4;

/// Selects the low bit of every two-bit field of a word.
const NOISE_MASK: u32 = 0x5555_5555;

/// Selects one two-bit field.
const NOISE_FIELD: u8 = 0b11;

/// Bits of one two-bit field.
const NOISE_FIELD_BITS: u32 = 2;

/// Bits of noise that one coefficient takes.
const NOISE_COEFFICIENT_BITS: u32 = 4;

/// Half of q, rounded down, which rounds the compression to nearest.
const HALF_MODULUS: u32 = 1664;

/// Decompressed value of a 1-bit symbol of 1: `round(q / 2) = (q + 1) / 2`.
const DECOMPRESSED_ONE: i16 = 1665;

/// Lower threshold for 1-bit compression: `coeff >= 833` iff `832 - coeff < 0`.
const COMPRESS_1_LOW: i32 = 832;

/// Upper threshold for 1-bit compression: `coeff <= 2496` iff `coeff - 2497 < 0`.
const COMPRESS_1_HIGH: i32 = 2497;

/// Reciprocal `ceil(2^27 / q)` for exact 32-bit `d = 4` compression without division.
const RECIPROCAL_4: u32 = 40_318;

/// Shift completing `d = 4` division by q.
const RECIPROCAL_4_SHIFT: u32 = 27;

/// Reciprocal `ceil(2^33 / q)` for exact 32x32->64 `d = 10` compression without division.
const RECIPROCAL_10: u64 = 2_580_335;

/// Shift completing `d = 10` division by q.
const RECIPROCAL_10_SHIFT: u32 = 33;

/// Bit mask for a 4-bit symbol.
const MASK_4: u8 = 0x0F;

/// Bit mask for a 10-bit symbol.
const MASK_10: u16 = 0x03FF;

/// Coefficients packed into one 1-bit byte.
const BITS_PER_BYTE: usize = 8;

/// Bytes holding four 10-bit symbols.
const PACK_10_BYTES: usize = 5;

const _: () = assert!(
    (RECIPROCAL_4 * 3329) >> RECIPROCAL_4_SHIFT == 1
        && (RECIPROCAL_10 * 3329) >> RECIPROCAL_10_SHIFT == 1,
    "both reciprocals reduce one modulus exactly"
);

/// A polynomial of ML-KEM: 256 coefficients, each congruent to its value modulo q.
///
/// It may hold secret coefficients; its owner wipes it.
pub(crate) struct Poly {
    /// The coefficients, lowest degree first.
    coefficients: [i16; field::N],
}

/// Precomputed `b1 * zeta` and `-b3 * zeta` odd-index products of one transformed polynomial,
/// reused across matrix rows and inner products to avoid repeating twiddle multiplications.
pub(crate) struct PolyCache {
    /// For each 4-coefficient group `[b0, b1, b2, b3]`, holds `[b1 * zeta, -b3 * zeta]` in `(-q, q)`.
    scaled_odd: [i16; field::N / PAIR],
}

/// Why an encoded polynomial is rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DecodeError {
    /// A 12-bit field holds q or more.
    NonCanonical,
}

impl PolyCache {
    /// The zero cache.
    pub(crate) const ZERO: Self = Self { scaled_odd: [0; field::N / PAIR] };

    /// The precomputed odd-index twiddle products.
    pub(crate) const fn scaled_odd(&self) -> &[i16; field::N / PAIR] {
        &self.scaled_odd
    }

    /// Precomputes `[b1 * zeta, -b3 * zeta]` for every 4-coefficient group of `poly`.
    pub(crate) fn fill_from(&mut self, poly: &Poly) {
        let [_, twiddles @ ..] = &field::ZETAS;
        let zetas = twiddles.iter().skip(BASE_ZETA_OFFSET);
        let (groups, _) = poly.coefficients.as_chunks::<BASE_COEFFICIENTS>();
        let (pairs, _) = self.scaled_odd.as_chunks_mut::<PAIR>();
        // reason: 64 four-coefficient groups, 64 output pairs, and 64 trailing zetas.
        for ((pair, &[_, odd_low, _, odd_high]), &zeta) in pairs.iter_mut().zip(groups).zip(zetas) {
            let scaled_low = field::montgomery_multiply(odd_low, zeta);
            let scaled_high = field::montgomery_multiply(odd_high, zeta);
            // reason: `scaled_high` is in `(-q, q)`, so its negation fits `i16`.
            *pair = [scaled_low, scaled_high.wrapping_neg()];
        }
    }
}

impl Zeroize for PolyCache {
    // laws: unverified -- wipes polynomial cache through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe_coefficients(&mut self.scaled_odd);
    }
}

impl Poly {
    /// The zero polynomial.
    pub(crate) const ZERO: Self = Self { coefficients: [0; field::N] };

    /// Borrows the coefficients.
    pub(crate) const fn coefficients(&self) -> &[i16; field::N] {
        &self.coefficients
    }

    /// Writes the 12-bit encoding of the coefficients, which are in [0, q), into `output`.
    // reason: keeps the 384-byte encoding loop out of line so keygen and serialization share 1
    // copy.
    #[inline(never)]
    pub(crate) fn encode(&self, output: &mut [u8; ENCODED_BYTES]) {
        let (pairs, _) = self.coefficients.as_chunks::<PAIR>();
        let (triples, _) = output.as_chunks_mut::<TRIPLE>();
        // reason: 256 coefficients in pairs and 384 bytes in triples are 128 of each.
        for (triple, &[first, second]) in triples.iter_mut().zip(pairs) {
            *triple = encode_pair(first.cast_unsigned(), second.cast_unsigned());
        }
    }

    /// Writes the 1-bit compression of the coefficients, which are in [0, q], into `output`.
    pub(crate) fn compress_1(&self, output: &mut [u8; COMPRESSED_1_BYTES]) {
        let (groups, _) = self.coefficients.as_chunks::<BITS_PER_BYTE>();
        // reason: 256 coefficients in groups of 8 match the 32 output bytes.
        for (slot, &[c0, c1, c2, c3, c4, c5, c6, c7]) in output.iter_mut().zip(groups) {
            *slot = compress_1_coeff(c0)
                | (compress_1_coeff(c1) << 1_u32)
                | (compress_1_coeff(c2) << 2_u32)
                | (compress_1_coeff(c3) << 3_u32)
                | (compress_1_coeff(c4) << 4_u32)
                | (compress_1_coeff(c5) << 5_u32)
                | (compress_1_coeff(c6) << 6_u32)
                | (compress_1_coeff(c7) << 7_u32);
        }
    }

    /// Writes the 4-bit compression of the coefficients, which are in [0, q], into `output`.
    pub(crate) fn compress_4(&self, output: &mut [u8; COMPRESSED_4_BYTES]) {
        let (pairs, _) = self.coefficients.as_chunks::<PAIR>();
        // reason: 256 coefficients in pairs match the 128 output bytes.
        for (slot, &[first, second]) in output.iter_mut().zip(pairs) {
            *slot = compress_4_coeff(first) | (compress_4_coeff(second) << PAIR_SHIFT);
        }
    }

    /// Compresses `self`, whose coefficients are in [0, q], to 4 bits and returns the bitwise OR
    /// of its XOR with `expected`, without buffering the compressed bytes.
    pub(crate) fn compress_4_diff(&self, expected: &[u8; COMPRESSED_4_BYTES]) -> u8 {
        let (pairs, _) = self.coefficients.as_chunks::<PAIR>();
        let mut diff: u8 = 0;
        // reason: 256 coefficients in pairs match the 128 expected bytes.
        for (&expected_byte, &[first, second]) in expected.iter().zip(pairs) {
            let actual = compress_4_coeff(first) | (compress_4_coeff(second) << PAIR_SHIFT);
            diff |= actual ^ expected_byte;
        }
        diff
    }

    /// Writes the 10-bit compression of the coefficients, which are in [0, q], into `output`.
    pub(crate) fn compress_10(&self, output: &mut [u8; COMPRESSED_10_BYTES]) {
        let (groups, _) = self.coefficients.as_chunks::<BASE_COEFFICIENTS>();
        let (chunks, _) = output.as_chunks_mut::<PACK_10_BYTES>();
        // reason: 64 groups of four coefficients pack into 64 five-byte chunks (320 bytes).
        for (chunk, &group) in chunks.iter_mut().zip(groups) {
            *chunk = pack_10_group(group);
        }
    }

    /// Compresses `self`, whose coefficients are in [0, q], to 10 bits and returns the bitwise OR
    /// of its XOR with `expected`, without buffering the compressed bytes.
    pub(crate) fn compress_10_diff(&self, expected: &[u8; COMPRESSED_10_BYTES]) -> u8 {
        let (groups, _) = self.coefficients.as_chunks::<BASE_COEFFICIENTS>();
        let (chunks, _) = expected.as_chunks::<PACK_10_BYTES>();
        let mut diff: u8 = 0;
        // reason: 64 groups of four coefficients match 64 five-byte chunks (320 bytes).
        for (expected_chunk, &group) in chunks.iter().zip(groups) {
            let actual = pack_10_group(group);
            // reason: both arrays hold five bytes by their type.
            for (actual_byte, expected_byte) in actual.into_iter().zip(*expected_chunk) {
                diff |= actual_byte ^ expected_byte;
            }
        }
        diff
    }

    /// Borrows the coefficients mutably.
    pub(crate) const fn coefficients_mut(&mut self) -> &mut [i16; field::N] {
        &mut self.coefficients
    }

    /// Adds `other` to every coefficient.
    // reason: keeps the 512-byte polynomial addition loop out of line across callers.
    #[inline(never)]
    pub(crate) fn add(&mut self, other: &Self) {
        // reason: both polynomials hold `N` coefficients by their type.
        for (coefficient, addend) in self.coefficients.iter_mut().zip(&other.coefficients) {
            // reason: `self` is in `(-q, q)` and `other` is below `8q` in magnitude, so the sum
            // stays below `9q < 2^15` and fits an `i16`.
            *coefficient = coefficient.wrapping_add(*addend);
        }
    }

    /// Applies the forward number-theoretic transform via three radix-4 passes and one final
    /// radix-2 layer (four memory passes instead of seven), leaving bit-reversed order.
    // reason: keeps the 512-byte forward NTT loop out of line across callers.
    #[inline(never)]
    pub(crate) fn ntt(&mut self) {
        forward_radix4_pass::<64>(&mut self.coefficients, &field::ZETAS[1..2], &field::ZETAS[2..4]);
        forward_radix4_pass::<16>(
            &mut self.coefficients,
            &field::ZETAS[4..8],
            &field::ZETAS[8..16],
        );
        forward_radix4_pass::<4>(
            &mut self.coefficients,
            &field::ZETAS[16..32],
            &field::ZETAS[32..64],
        );
        forward_final_layer(&mut self.coefficients, &field::ZETAS[64..128]);
    }

    /// Applies the inverse number-theoretic transform via three radix-4 passes and a fused final
    /// layer that multiplies by `R^2 / 128` in the same pass, leaving the Montgomery domain.
    // reason: keeps the 512-byte inverse NTT loop out of line across callers.
    #[inline(never)]
    pub(crate) fn inverse_ntt(&mut self) {
        inverse_radix4_pass::<2>(
            &mut self.coefficients,
            &field::ZETAS[64..128],
            &field::ZETAS[32..64],
        );
        inverse_radix4_pass::<8>(
            &mut self.coefficients,
            &field::ZETAS[16..32],
            &field::ZETAS[8..16],
        );
        inverse_radix4_pass::<32>(&mut self.coefficients, &field::ZETAS[4..8], &field::ZETAS[2..4]);
        inverse_final_layer(&mut self.coefficients);
    }

    /// Reduces every coefficient into [0, q).
    // reason: keeps the 512-byte normalization loop out of line across callers.
    #[inline(never)]
    pub(crate) fn normalize(&mut self) {
        for coefficient in &mut self.coefficients {
            *coefficient = field::subtract_modulus(field::barrett_reduce(*coefficient));
        }
    }

    /// Reduces every coefficient into [0, q].
    // reason: keeps the 512-byte Barrett reduction loop out of line across callers.
    #[inline(never)]
    pub(crate) fn barrett_reduce(&mut self) {
        for coefficient in &mut self.coefficients {
            *coefficient = field::barrett_reduce(*coefficient);
        }
    }

    /// Reduces each entry of `sums` with Montgomery reduction into `self`.
    pub(crate) fn reduce_from_acc(&mut self, sums: &[i32; field::N]) {
        // reason: both arrays hold `N` elements by their type.
        for (slot, &sum) in self.coefficients.iter_mut().zip(sums) {
            *slot = field::montgomery_reduce(sum);
        }
    }

    /// Reduces each entry of `sums` with Montgomery reduction and multiplies by `R` into `self`
    /// in one register pass, cancelling the `R^-1` factor of base multiplication without a
    /// separate `scale_to_montgomery` pass.
    pub(crate) fn reduce_to_montgomery_from_acc(&mut self, sums: &[i32; field::N]) {
        // reason: both arrays hold `N` elements by their type.
        for (slot, &sum) in self.coefficients.iter_mut().zip(sums) {
            *slot = field::to_montgomery(field::montgomery_reduce(sum));
        }
    }

    /// Fills `self` with the centred binomial noise of eta = 2 that SHAKE256 expands from `seed`
    /// and `nonce`.
    pub(crate) fn noise(&mut self, seed: &[u8; SEED_BYTES], nonce: u8) {
        let mut bytes = Zeroizing::new(SecretBytes::<NOISE_BYTES>::ZERO);
        squeeze_noise(seed, nonce, bytes.expose_secret_mut());
        let (groups, _) = self.coefficients.as_chunks_mut::<NOISE_GROUP>();
        let (words, _) = bytes.expose_secret().as_chunks::<NOISE_WORD_BYTES>();
        // reason: 256 coefficients in groups of 8 and 128 bytes in words of 4 are 32 of each.
        for (group, word) in groups.iter_mut().zip(words) {
            binomial_group(u32::from_le_bytes(*word), group);
        }
    }

    /// Adds to `self` the centred binomial noise of eta = 2 expanded from `seed` and `nonce`,
    /// without allocating a second 512-byte polynomial buffer.
    pub(crate) fn add_noise(&mut self, seed: &[u8; SEED_BYTES], nonce: u8) {
        let mut bytes = Zeroizing::new(SecretBytes::<NOISE_BYTES>::ZERO);
        squeeze_noise(seed, nonce, bytes.expose_secret_mut());
        let (groups, _) = self.coefficients.as_chunks_mut::<NOISE_GROUP>();
        let (words, _) = bytes.expose_secret().as_chunks::<NOISE_WORD_BYTES>();
        // reason: 256 coefficients in groups of 8 and 128 bytes in words of 4 are 32 of each.
        for (group, word) in groups.iter_mut().zip(words) {
            add_binomial_group(u32::from_le_bytes(*word), group);
        }
    }

    /// Adds to `self` the 1-bit decompressed coefficients of `message`, without a temporary
    /// polynomial buffer.
    pub(crate) fn add_decompressed_1(&mut self, message: &[u8; COMPRESSED_1_BYTES]) {
        let (groups, _) = self.coefficients.as_chunks_mut::<BITS_PER_BYTE>();
        // reason: 256 coefficients in groups of 8 match the 32 message bytes.
        for (group, &byte) in groups.iter_mut().zip(message) {
            let mut bits = byte;
            for coefficient in group {
                let mask = i16::from(bits & 1).wrapping_neg();
                // reason: `self` coefficients are in `(-q, q)` and adding `0` or `1665` fits `i16`.
                *coefficient = coefficient.wrapping_add(mask & DECOMPRESSED_ONE);
                bits >>= 1_u32;
            }
        }
    }

    /// Replaces each coefficient `c` of `self` with `decompress_4(input) - c`, without a second
    /// 512-byte polynomial buffer.
    pub(crate) fn subtract_from_decompressed_4(&mut self, input: &[u8; COMPRESSED_4_BYTES]) {
        let (pairs, _) = self.coefficients.as_chunks_mut::<PAIR>();
        // reason: 256 coefficients in pairs match the 128 bytes of 4-bit symbols.
        for ([first, second], &byte) in pairs.iter_mut().zip(input) {
            let low = decompress_4_symbol(byte & MASK_4);
            let high = decompress_4_symbol(byte >> PAIR_SHIFT);
            // reason: both operands are below q in magnitude, so the difference fits `i16`.
            *first = low.wrapping_sub(*first);
            *second = high.wrapping_sub(*second);
        }
    }

    /// Fills `self` with the entry of the public matrix that SHAKE128 expands from `seed` at
    /// `position`: 12-bit values below q, taken in order, and the others rejected.
    // reason: kept out of line so matrix-row accumulation does not merge SHAKE128 state and block
    // buffers with the 1 KB i32 accumulator on Cortex-M33.
    #[inline(never)]
    pub(crate) fn sample_uniform(&mut self, seed: &[u8; SEED_BYTES], position: [u8; PAIR]) {
        let mut reader = {
            let mut input = [0_u8; MATRIX_INPUT_BYTES];
            if let Some((head, tail)) = input.split_first_chunk_mut::<SEED_BYTES>()
                && let Some(tail) = tail.as_mut_array::<PAIR>()
            {
                *head = *seed;
                *tail = position;
            }
            let mut expander = Shake128::EMPTY;
            expander.update_public(&input);
            expander.reader_public()
        };
        let mut block = [0_u8; keccak::RATE_SHAKE128];
        let mut slots = self.coefficients.iter_mut();
        // Bound: none in FIPS 203. Every pass squeezes one block of 112 candidates, each rejected
        // with probability 767/4096, so three blocks fill the 256 coefficients in all but a
        // vanishing share of seeds, and a block that fills none has probability (767/4096)^112.
        while slots.len() != 0 {
            reader.squeeze_public(&mut block);
            let (triples, _) = block.as_chunks::<TRIPLE>();
            for triple in triples {
                let [first, second] = decode_pair(*triple);
                accept(first, &mut slots);
                accept(second, &mut slots);
                if slots.len() == 0 {
                    break;
                }
            }
        }
    }

    /// Reads the coefficients from their 12-bit encoding, stopping at the first field that holds
    /// q or more.
    // reason: keeps the 384-byte decoding loop out of line so vector decoding shares 1 copy.
    #[inline(never)]
    pub(crate) fn decode(&mut self, bytes: &[u8; ENCODED_BYTES]) -> Result<(), DecodeError> {
        let (pairs, _) = self.coefficients.as_chunks_mut::<PAIR>();
        let (triples, _) = bytes.as_chunks::<TRIPLE>();
        // reason: 256 coefficients in pairs and 384 bytes in triples are 128 of each.
        for (pair, triple) in pairs.iter_mut().zip(triples) {
            let [first, second] = decode_pair(*triple);
            if first >= MODULUS_UNSIGNED || second >= MODULUS_UNSIGNED {
                return Err(DecodeError::NonCanonical);
            }
            *pair = [first.cast_signed(), second.cast_signed()];
        }
        Ok(())
    }

    /// Reads the coefficients from their 10-bit compression in `input`.
    pub(crate) fn decompress_10(&mut self, input: &[u8; COMPRESSED_10_BYTES]) {
        let (groups, _) = self.coefficients.as_chunks_mut::<BASE_COEFFICIENTS>();
        let (chunks, _) = input.as_chunks::<PACK_10_BYTES>();
        // reason: 64 groups of four coefficients match 64 five-byte chunks (320 bytes).
        for (group, &[b0, b1, b2, b3, b4]) in groups.iter_mut().zip(chunks) {
            let s0 = (u32::from(b0) | (u32::from(b1) << 8_u32)) & u32::from(MASK_10);
            let s1 = ((u32::from(b1) >> 2_u32) | (u32::from(b2) << 6_u32)) & u32::from(MASK_10);
            let s2 = ((u32::from(b2) >> 4_u32) | (u32::from(b3) << 4_u32)) & u32::from(MASK_10);
            let s3 = ((u32::from(b3) >> 6_u32) | (u32::from(b4) << 2_u32)) & u32::from(MASK_10);
            *group = [
                decompress_10_symbol(s0),
                decompress_10_symbol(s1),
                decompress_10_symbol(s2),
                decompress_10_symbol(s3),
            ];
        }
    }
}

/// Adds one four-coefficient group product `(left, right, cache)` into `sum`.
pub(crate) const fn add_group(
    sum: &mut [i32; BASE_COEFFICIENTS],
    left: [i16; BASE_COEFFICIENTS],
    right: [i16; BASE_COEFFICIENTS],
    cache: [i16; PAIR],
) {
    let [a0, a1, a2, a3] = left;
    let [b0, b1, b2, b3] = right;
    let [b1z, neg_b3z] = cache;
    let [a0, a1, a2, a3] = [
        cast::widen_i16_to_i32(a0),
        cast::widen_i16_to_i32(a1),
        cast::widen_i16_to_i32(a2),
        cast::widen_i16_to_i32(a3),
    ];
    let [b0, b1, b2, b3] = [
        cast::widen_i16_to_i32(b0),
        cast::widen_i16_to_i32(b1),
        cast::widen_i16_to_i32(b2),
        cast::widen_i16_to_i32(b3),
    ];
    let (b1z, neg_b3z) = (cast::widen_i16_to_i32(b1z), cast::widen_i16_to_i32(neg_b3z));
    let [o0, o1, o2, o3] = sum;
    // reason: at most `RANK = 3` pairs of `(-q, q)` products stay below `6 * q^2 < 2^27`,
    // well inside the `(-q * 2^15, q * 2^15)` domain of `montgomery_reduce`.
    *o0 = o0.wrapping_add(a0.wrapping_mul(b0).wrapping_add(a1.wrapping_mul(b1z)));
    *o1 = o1.wrapping_add(a0.wrapping_mul(b1).wrapping_add(a1.wrapping_mul(b0)));
    *o2 = o2.wrapping_add(a2.wrapping_mul(b2).wrapping_add(a3.wrapping_mul(neg_b3z)));
    *o3 = o3.wrapping_add(a2.wrapping_mul(b3).wrapping_add(a3.wrapping_mul(b2)));
}

/// Adds into `sums` the unreduced product of two transformed polynomials `left` and `right`,
/// using the precomputed odd twiddle products in `right_cache`.
pub(crate) fn accumulate_cached(
    sums: &mut [i32; field::N],
    left: &Poly,
    right: &Poly,
    right_cache: &PolyCache,
) {
    let (sum_groups, _) = sums.as_chunks_mut::<BASE_COEFFICIENTS>();
    let (left_groups, _) = left.coefficients.as_chunks::<BASE_COEFFICIENTS>();
    let (right_groups, _) = right.coefficients.as_chunks::<BASE_COEFFICIENTS>();
    let (cache_pairs, _) = right_cache.scaled_odd.as_chunks::<PAIR>();
    // reason: 64 four-coefficient groups in each polynomial and 64 pairs in the cache.
    for (((output, &left_group), &right_group), &cache_pair) in
        sum_groups.iter_mut().zip(left_groups).zip(right_groups).zip(cache_pairs)
    {
        add_group(output, left_group, right_group, cache_pair);
    }
}

/// Adds into `sums` the unreduced product of two transformed polynomials `left` and `right`,
/// computing `right`'s twiddle products on the fly when `right` is only used once.
pub(crate) fn accumulate_uncached(sums: &mut [i32; field::N], left: &Poly, right: &Poly) {
    let (sum_groups, _) = sums.as_chunks_mut::<BASE_COEFFICIENTS>();
    let (left_groups, _) = left.coefficients.as_chunks::<BASE_COEFFICIENTS>();
    let (right_groups, _) = right.coefficients.as_chunks::<BASE_COEFFICIENTS>();
    let [_, twiddles @ ..] = &field::ZETAS;
    let zetas = twiddles.iter().skip(BASE_ZETA_OFFSET);
    // reason: 64 four-coefficient groups in each polynomial and 64 trailing zetas.
    for (((output, &left_group), &right_group), &zeta) in
        sum_groups.iter_mut().zip(left_groups).zip(right_groups).zip(zetas)
    {
        let [_, b1, _, b3] = right_group;
        let b1z = field::montgomery_multiply(b1, zeta);
        // reason: `montgomery_multiply` returns in `(-q, q)`, so its negation fits `i16`.
        let neg_b3z = field::montgomery_multiply(b3, zeta).wrapping_neg();
        add_group(output, left_group, right_group, [b1z, neg_b3z]);
    }
}

/// Returns whether every 12-bit coefficient encoded in `bytes` (a whole number of 3-byte pairs) is
/// below q without decoding into a polynomial buffer.
// reason: keeps the 384-byte validation loop out of line so encapsulation-key and
// decapsulation-key checks share 1 copy.
#[inline(never)]
pub(crate) fn is_canonical_encoded(bytes: &[u8]) -> bool {
    let (triples, _) = bytes.as_chunks::<TRIPLE>();
    for triple in triples {
        let [first, second] = decode_pair(*triple);
        if first >= MODULUS_UNSIGNED || second >= MODULUS_UNSIGNED {
            return false;
        }
    }
    true
}

impl Zeroize for Poly {
    // laws: unverified -- wipes polynomial coefficients through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe_coefficients(&mut self.coefficients);
    }
}

impl fmt::Display for DecodeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonCanonical => f.write_str("an encoded coefficient is not below q"),
        }
    }
}

impl Error for DecodeError {}

/// Writes `value` to the next of `slots` when it is below q.
fn accept(value: u16, slots: &mut slice::IterMut<'_, i16>) {
    if value < MODULUS_UNSIGNED
        && let Some(slot) = slots.next()
    {
        *slot = value.cast_signed();
    }
}

/// Wipes coefficients with the dependency's wipe.
// reason: timing barrier keeping the 512-byte zeroize loop out of line so callers do not unroll
// 256 stores.
#[inline(never)]
fn wipe_coefficients(coefficients: &mut [i16]) {
    coefficients.zeroize();
}

/// Squeezes `NOISE_BYTES` bytes of SHAKE256 from `seed` and `nonce` into `output`.
fn squeeze_noise(seed: &[u8; SEED_BYTES], nonce: u8, output: &mut [u8; NOISE_BYTES]) {
    let mut reader = {
        let mut input = Zeroizing::new(SecretBytes::<NOISE_INPUT_BYTES>::ZERO);
        if let Some((head, tail)) = input.expose_secret_mut().split_first_chunk_mut::<SEED_BYTES>()
            && let Some(tail) = tail.as_mut_array::<1>()
        {
            *head = *seed;
            *tail = [nonce];
        }
        let mut expander = Shake256::EMPTY;
        expander.update(input.expose_secret());
        Zeroizing::new(expander.reader())
    };
    reader.squeeze(output);
}

/// Applies one fused two-layer forward radix-4 butterfly on four coefficients.
const fn forward_butterfly(coefficients: [&mut i16; BASE_COEFFICIENTS], z0: i16, z1: i16, z2: i16) {
    let [c0, c1, c2, c3] = coefficients;
    let t0 = field::montgomery_multiply(z0, *c2);
    let t1 = field::montgomery_multiply(z0, *c3);
    // reason: input magnitude `<= q` grows by at most `q` per layer, staying `<= 8q < 2^15`.
    let b0 = c0.wrapping_add(t0);
    let b2 = c0.wrapping_sub(t0);
    let b1 = c1.wrapping_add(t1);
    let b3 = c1.wrapping_sub(t1);
    let u0 = field::montgomery_multiply(z1, b1);
    let u1 = field::montgomery_multiply(z2, b3);
    *c0 = b0.wrapping_add(u0);
    *c1 = b0.wrapping_sub(u0);
    *c2 = b2.wrapping_add(u1);
    *c3 = b2.wrapping_sub(u1);
}

/// Applies two fused forward NTT layers (`2 * QUARTER` then `QUARTER`) in one pass over
/// `coefficients` with compile-time stride for 64-bit SIMD auto-vectorization.
#[cfg(target_pointer_width = "64")]
fn forward_radix4_pass<const QUARTER: usize>(
    coefficients: &mut [i16; field::N],
    zetas_first: &[i16],
    zetas_second: &[i16],
) {
    let (quarters, _) = coefficients.as_chunks_mut::<QUARTER>();
    let (blocks, _) = quarters.as_chunks_mut::<BASE_COEFFICIENTS>();
    let (second_pairs, _) = zetas_second.as_chunks::<PAIR>();
    // reason: `blocks`, `zetas_first`, and `second_pairs` each hold `N / (4 * QUARTER)` items.
    for (([q0, q1, q2, q3], &z0), &[z1, z2]) in blocks.iter_mut().zip(zetas_first).zip(second_pairs)
    {
        // reason: all four quarters hold `QUARTER` coefficients by their type.
        for (((c0, c1), c2), c3) in q0.iter_mut().zip(q1).zip(q2).zip(q3) {
            forward_butterfly([c0, c1, c2, c3], z0, z1, z2);
        }
    }
}

/// Dispatches a fused forward radix-4 NTT pass to the shared runtime-stride body on targets
/// narrower than 64 bits.
#[cfg(not(target_pointer_width = "64"))]
fn forward_radix4_pass<const QUARTER: usize>(
    coefficients: &mut [i16; field::N],
    zetas_first: &[i16],
    zetas_second: &[i16],
) {
    forward_radix4_pass_runtime(coefficients, QUARTER, zetas_first, zetas_second);
}

/// Applies two fused forward NTT layers (`2 * quarter` then `quarter`) in one pass over
/// `coefficients`.
#[cfg(not(target_pointer_width = "64"))]
// reason: keeps the 512-byte radix-4 forward butterfly loop out of line across 3 passes on
// Cortex-M33.
#[inline(never)]
fn forward_radix4_pass_runtime(
    coefficients: &mut [i16; field::N],
    quarter: usize,
    zetas_first: &[i16],
    zetas_second: &[i16],
) {
    let mut rest: &mut [i16] = coefficients;
    let mut first_iter = zetas_first.iter();
    let mut second_iter = zetas_second.iter();
    // Bound: every pass consumes `4 * quarter` coefficients from `rest` (`N / (4 * quarter)`
    // iterations, matching `zetas_first.len()`).
    while let Some((q0, after0)) = mem::take(&mut rest).split_at_mut_checked(quarter)
        && let Some((q1, after1)) = after0.split_at_mut_checked(quarter)
        && let Some((q2, after2)) = after1.split_at_mut_checked(quarter)
        && let Some((q3, later)) = after2.split_at_mut_checked(quarter)
        && let Some(&z0) = first_iter.next()
        && let Some(&z1) = second_iter.next()
        && let Some(&z2) = second_iter.next()
    {
        // reason: all four quarters were split to `quarter` elements above.
        for (((c0, c1), c2), c3) in q0.iter_mut().zip(q1).zip(q2).zip(q3) {
            forward_butterfly([c0, c1, c2, c3], z0, z1, z2);
        }
        rest = later;
    }
}

/// Applies the final forward NTT layer (`half = 2`) over 64 four-coefficient groups.
fn forward_final_layer(coefficients: &mut [i16; field::N], zetas: &[i16]) {
    let (groups, _) = coefficients.as_chunks_mut::<BASE_COEFFICIENTS>();
    // reason: 64 groups of four coefficients match the 64 twiddles of the final layer.
    for ([c0, c1, c2, c3], &zeta) in groups.iter_mut().zip(zetas) {
        let t0 = field::montgomery_multiply(zeta, *c2);
        let t1 = field::montgomery_multiply(zeta, *c3);
        // reason: after six layers coefficients stay `<= 7q`, so adding/subtracting `< q` fits `i16`.
        *c2 = c0.wrapping_sub(t0);
        *c3 = c1.wrapping_sub(t1);
        *c0 = c0.wrapping_add(t0);
        *c1 = c1.wrapping_add(t1);
    }
}

/// Applies one fused two-layer inverse radix-4 butterfly on four coefficients, Barrett-reducing
/// the single sum lane so every output stays below `2q`.
const fn inverse_butterfly(coefficients: [&mut i16; BASE_COEFFICIENTS], z0: i16, z1: i16, z2: i16) {
    let [c0, c1, c2, c3] = coefficients;
    // reason: inputs enter every radix-4 inverse pass below `2q`, so `t0` and `t2` stay below `4q`
    // and `t0 +/- t2` below `8q = 26632 < 2^15`; reducing `c0` restores `<= q`, while `t1 + t3`
    // stays below `2q` and `c2`, `c3` stay below `q`.
    let t0 = c0.wrapping_add(*c1);
    let t1 = field::montgomery_multiply(z1, c1.wrapping_sub(*c0));
    let t2 = c2.wrapping_add(*c3);
    let t3 = field::montgomery_multiply(z2, c3.wrapping_sub(*c2));
    *c0 = field::barrett_reduce(t0.wrapping_add(t2));
    *c1 = t1.wrapping_add(t3);
    *c2 = field::montgomery_multiply(z0, t2.wrapping_sub(t0));
    *c3 = field::montgomery_multiply(z0, t3.wrapping_sub(t1));
}

/// Applies two fused inverse NTT layers (`QUARTER` then `2 * QUARTER`) in one pass over
/// `coefficients` with compile-time stride for 64-bit SIMD auto-vectorization.
#[cfg(target_pointer_width = "64")]
fn inverse_radix4_pass<const QUARTER: usize>(
    coefficients: &mut [i16; field::N],
    zetas_inner: &[i16],
    zetas_outer: &[i16],
) {
    let (quarters, _) = coefficients.as_chunks_mut::<QUARTER>();
    let (blocks, _) = quarters.as_chunks_mut::<BASE_COEFFICIENTS>();
    let (inner_pairs, _) = zetas_inner.as_chunks::<PAIR>();
    // reason: `blocks`, `inner_pairs`, and `zetas_outer` each hold `N / (4 * QUARTER)` items;
    // destructuring `&[z2, z1]` over `inner_pairs.iter().rev()` preserves `z1` as the higher index
    // and `z2` as the lower index.
    for (([q0, q1, q2, q3], &[z2, z1]), &z0) in
        blocks.iter_mut().zip(inner_pairs.iter().rev()).zip(zetas_outer.iter().rev())
    {
        // reason: all four quarters hold `QUARTER` coefficients by their type.
        for (((c0, c1), c2), c3) in q0.iter_mut().zip(q1).zip(q2).zip(q3) {
            inverse_butterfly([c0, c1, c2, c3], z0, z1, z2);
        }
    }
}

/// Dispatches a fused inverse radix-4 NTT pass to the shared runtime-stride body on targets
/// narrower than 64 bits.
#[cfg(not(target_pointer_width = "64"))]
fn inverse_radix4_pass<const QUARTER: usize>(
    coefficients: &mut [i16; field::N],
    zetas_inner: &[i16],
    zetas_outer: &[i16],
) {
    inverse_radix4_pass_runtime(coefficients, QUARTER, zetas_inner, zetas_outer);
}

/// Applies two fused inverse NTT layers (`quarter` then `2 * quarter`) in one pass over
/// `coefficients`, Barrett-reducing the single sum lane so every output stays below `2q`.
#[cfg(not(target_pointer_width = "64"))]
// reason: keeps the 512-byte radix-4 inverse butterfly loop out of line across 3 passes on
// Cortex-M33.
#[inline(never)]
fn inverse_radix4_pass_runtime(
    coefficients: &mut [i16; field::N],
    quarter: usize,
    zetas_inner: &[i16],
    zetas_outer: &[i16],
) {
    let mut rest: &mut [i16] = coefficients;
    let mut inner_iter = zetas_inner.iter().rev();
    let mut outer_iter = zetas_outer.iter().rev();
    // Bound: every pass consumes `4 * quarter` coefficients from `rest` (`N / (4 * quarter)`
    // iterations, matching `zetas_outer.len()`).
    while let Some((q0, after0)) = mem::take(&mut rest).split_at_mut_checked(quarter)
        && let Some((q1, after1)) = after0.split_at_mut_checked(quarter)
        && let Some((q2, after2)) = after1.split_at_mut_checked(quarter)
        && let Some((q3, later)) = after2.split_at_mut_checked(quarter)
        && let Some(&z1) = inner_iter.next()
        && let Some(&z2) = inner_iter.next()
        && let Some(&z0) = outer_iter.next()
    {
        // reason: all four quarters were split to `quarter` elements above.
        for (((c0, c1), c2), c3) in q0.iter_mut().zip(q1).zip(q2).zip(q3) {
            inverse_butterfly([c0, c1, c2, c3], z0, z1, z2);
        }
        rest = later;
    }
}

/// Applies the final inverse NTT layer (`half = 128`) fused with the `R^2 / 128` domain exit.
fn inverse_final_layer(coefficients: &mut [i16; field::N]) {
    let ([low, high], _) = coefficients.as_chunks_mut::<HALF_N>() else { return };
    // reason: both halves hold `N / 2` coefficients by their type.
    for (first, second) in low.iter_mut().zip(high) {
        // reason: inputs enter below `2q`, so sum and difference stay below `4q < 2^15`.
        let sum = first.wrapping_add(*second);
        let diff = second.wrapping_sub(*first);
        *first = field::montgomery_multiply(field::R_SQUARED_OVER_128, sum);
        *second = field::montgomery_multiply(field::FINAL_INVERSE_ZETA, diff);
    }
}

/// Writes 8 coefficients of centred binomial noise from one little-endian word of `bits`.
fn binomial_group(bits: u32, group: &mut [i16; NOISE_GROUP]) {
    // reason: each two-bit field of the sum adds two bits, so it holds at most 2 and carries into
    // no other field.
    let mut sums = (bits & NOISE_MASK).wrapping_add((bits >> 1_u32) & NOISE_MASK);
    for coefficient in group {
        let [low, ..] = sums.to_le_bytes();
        let first = low & NOISE_FIELD;
        let second = (low >> NOISE_FIELD_BITS) & NOISE_FIELD;
        // reason: both fields hold at most 2, so the difference is in [-2, 2].
        *coefficient = i16::from(first).wrapping_sub(i16::from(second));
        sums >>= NOISE_COEFFICIENT_BITS;
    }
}

/// Adds 8 coefficients of centred binomial noise from one little-endian word of `bits` into
/// `group`.
fn add_binomial_group(bits: u32, group: &mut [i16; NOISE_GROUP]) {
    // reason: each two-bit field of the sum adds two bits, so it holds at most 2 and carries into
    // no other field.
    let mut sums = (bits & NOISE_MASK).wrapping_add((bits >> 1_u32) & NOISE_MASK);
    for coefficient in group {
        let [low, ..] = sums.to_le_bytes();
        let first = low & NOISE_FIELD;
        let second = (low >> NOISE_FIELD_BITS) & NOISE_FIELD;
        // reason: `coefficient` is below `2q` in magnitude and the noise is in `[-2, 2]`.
        let noise = i16::from(first).wrapping_sub(i16::from(second));
        *coefficient = coefficient.wrapping_add(noise);
        sums >>= NOISE_COEFFICIENT_BITS;
    }
}

/// Returns the three bytes that encode two coefficients of 12 bits, the first in the low bits.
const fn encode_pair(first: u16, second: u16) -> [u8; TRIPLE] {
    let [first_low, first_high] = first.to_le_bytes();
    let [second_low_shifted, _] = (second << PAIR_SHIFT).to_le_bytes();
    let [second_high, _] = (second >> PAIR_SHIFT).to_le_bytes();
    [first_low, first_high | second_low_shifted, second_high]
}

/// Returns the two 12-bit fields that three bytes encode, the first from the low bits.
const fn decode_pair(triple: [u8; TRIPLE]) -> [u16; PAIR] {
    let [low, middle, high] = triple;
    let first = u16::from_le_bytes([low, middle]) & ((1 << ENCODED_BITS) - 1);
    let second = u16::from_le_bytes([middle, high]) >> PAIR_SHIFT;
    [first, second]
}

/// Returns the 1-bit compression of `coefficient` in `[0, q]`: 1 iff `833 <= coefficient <= 2496`,
/// without branches or multiplication.
const fn compress_1_coeff(coefficient: i16) -> u8 {
    let value = cast::widen_i16_to_i32(coefficient);
    // reason: `value` is in `[0, q]`, so both differences stay within `[-2497, 832]` and their
    // sign bits indicate `value >= 833` and `value <= 2496` respectively.
    let above_low = COMPRESS_1_LOW.wrapping_sub(value) >> 31_u32;
    let below_high = value.wrapping_sub(COMPRESS_1_HIGH) >> 31_u32;
    cast::truncate_u32_to_u8((above_low & below_high).cast_unsigned()) & 1
}

/// Returns the 4-bit compression of `coefficient` in `[0, q]` using an exact 32-bit reciprocal.
const fn compress_4_coeff(coefficient: i16) -> u8 {
    let scaled =
        (cast::widen_i16_to_i32(coefficient).cast_unsigned() << 4_u32).wrapping_add(HALF_MODULUS);
    // reason: `scaled <= 54928` and `54928 * 40318 < 2^32`, avoiding variable-time division
    // (KyberSlash) while matching `scaled / 3329` exactly for every coefficient in `[0, q]`.
    let quotient = scaled.wrapping_mul(RECIPROCAL_4) >> RECIPROCAL_4_SHIFT;
    cast::truncate_u32_to_u8(quotient) & MASK_4
}

/// Returns the 10-bit compression of `coefficient` in `[0, q]` using an exact 32x32->64 reciprocal.
fn compress_10_coeff(coefficient: i16) -> u16 {
    let scaled = (u32::from(coefficient.cast_unsigned()) << 10_u32).wrapping_add(HALF_MODULUS);
    // reason: `scaled <= 3410560` and `scaled * RECIPROCAL_10 < 2^44`, avoiding variable-time
    // division (KyberSlash) while matching `scaled / 3329` exactly for every coefficient in `[0, q]`.
    let quotient = u64::from(scaled).wrapping_mul(RECIPROCAL_10) >> RECIPROCAL_10_SHIFT;
    let [low, high, ..] = quotient.to_le_bytes();
    u16::from_le_bytes([low, high]) & MASK_10
}

/// Packs four coefficients in `[0, q]` into five bytes of 10-bit compressed symbols.
fn pack_10_group(group: [i16; BASE_COEFFICIENTS]) -> [u8; PACK_10_BYTES] {
    let [c0, c1, c2, c3] = group;
    let s0 = compress_10_coeff(c0);
    let s1 = compress_10_coeff(c1);
    let s2 = compress_10_coeff(c2);
    let s3 = compress_10_coeff(c3);
    let [b0, s0_hi] = s0.to_le_bytes();
    let [b1_hi, _] = (s1 << 2_u32).to_le_bytes();
    let [b2_lo, _] = (s1 >> 6_u32).to_le_bytes();
    let [b2_hi, _] = (s2 << 4_u32).to_le_bytes();
    let [b3_lo, _] = (s2 >> 4_u32).to_le_bytes();
    let [b3_hi, _] = (s3 << 6_u32).to_le_bytes();
    let [b4, _] = (s3 >> 2_u32).to_le_bytes();
    [b0, s0_hi | b1_hi, b2_lo | b2_hi, b3_lo | b3_hi, b4]
}

/// Returns the coefficient that a 4-bit symbol decompresses to: `round(q * symbol / 16)`.
fn decompress_4_symbol(symbol: u8) -> i16 {
    // reason: `symbol <= 15`, so `symbol * q + 8 <= 49943` and shifted right by 4 fits `i16`.
    let scaled =
        u32::from(symbol).wrapping_mul(u32::from(MODULUS_UNSIGNED)).wrapping_add(8) >> 4_u32;
    let [low, high, ..] = scaled.to_le_bytes();
    i16::from_le_bytes([low, high])
}

/// Returns the coefficient that a 10-bit symbol decompresses to: `round(q * symbol / 1024)`.
fn decompress_10_symbol(symbol: u32) -> i16 {
    // reason: `symbol < 1024`, so `symbol * q + 512 < 2^22` and shifted right by 10 fits `i16`.
    let scaled = symbol.wrapping_mul(u32::from(MODULUS_UNSIGNED)).wrapping_add(512) >> 10_u32;
    let [low, high, ..] = scaled.to_le_bytes();
    i16::from_le_bytes([low, high])
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::format;

    use super::*;

    /// A polynomial whose coefficients are drawn from `random` in [-q, q].
    fn drawn(random: &mut testing::SplitMix64) -> Poly {
        let span = u64::from(MODULUS_UNSIGNED)
            .checked_mul(2)
            .and_then(|span| span.checked_add(1))
            .unwrap();
        let mut poly = Poly::ZERO;
        for coefficient in &mut poly.coefficients {
            let offset = random.draw().checked_rem(span).unwrap();
            *coefficient = i16::try_from(offset).unwrap().checked_sub(field::MODULUS).unwrap();
        }
        poly
    }

    /// A polynomial with the coefficients of `poly`.
    const fn copied(poly: &Poly) -> Poly {
        Poly { coefficients: poly.coefficients }
    }

    /// Moves every coefficient of `poly` into the Montgomery domain.
    fn scale_to_montgomery(poly: &mut Poly) {
        for coefficient in &mut poly.coefficients {
            *coefficient = field::to_montgomery(*coefficient);
        }
    }

    /// The product of `left` and `right` modulo X^256 + 1, term by term, with each sum
    /// Barrett-reduced.
    fn schoolbook(left: &Poly, right: &Poly) -> Poly {
        let mut product = Poly::ZERO;
        for (left_degree, left_coefficient) in left.coefficients.into_iter().enumerate() {
            for (right_degree, right_coefficient) in right.coefficients.into_iter().enumerate() {
                let term = field::montgomery_multiply(left_coefficient, right_coefficient);
                let degree = left_degree.checked_add(right_degree).unwrap();
                let (slot, signed) = match degree.checked_sub(field::N) {
                    Some(wrapped) => (wrapped, term.checked_neg().unwrap()),
                    None => (degree, term),
                };
                let sum = signed.checked_add(product.coefficients[slot]).unwrap();
                product.coefficients[slot] = field::barrett_reduce(sum);
            }
        }
        product
    }

    /// The compression to `D` bits in which every symbol is `symbol`, built bit by bit.
    fn repeated<const D: usize, const BYTES: usize>(symbol: u16) -> [u8; BYTES] {
        let mut encoded = [0_u8; BYTES];
        let mut offset = 0_u32;
        for _ in 0..field::N {
            for bit in 0..u32::try_from(D).unwrap() {
                let value = u8::try_from(symbol.checked_shr(bit).unwrap() & 1).unwrap();
                let byte = usize::try_from(offset.checked_div(u8::BITS).unwrap()).unwrap();
                encoded[byte] |= value.checked_shl(offset.checked_rem(u8::BITS).unwrap()).unwrap();
                offset = offset.checked_add(1).unwrap();
            }
        }
        encoded
    }

    /// Compresses `poly` to `D` bits (1, 4, or 10).
    fn compress_d<const D: usize, const BYTES: usize>(poly: &Poly, output: &mut [u8; BYTES]) {
        match D {
            1 => poly.compress_1(
                <&mut [u8; COMPRESSED_1_BYTES]>::try_from(output.as_mut_slice()).unwrap(),
            ),
            4 => poly.compress_4(
                <&mut [u8; COMPRESSED_4_BYTES]>::try_from(output.as_mut_slice()).unwrap(),
            ),
            10 => poly.compress_10(
                <&mut [u8; COMPRESSED_10_BYTES]>::try_from(output.as_mut_slice()).unwrap(),
            ),
            _ => panic!("unsupported d"),
        }
    }

    /// Decompresses `input` of `D` bits (1, 4, or 10) into `poly`.
    fn decompress_d<const D: usize, const BYTES: usize>(poly: &mut Poly, input: &[u8; BYTES]) {
        match D {
            1 => {
                *poly = Poly::ZERO;
                poly.add_decompressed_1(
                    <&[u8; COMPRESSED_1_BYTES]>::try_from(input.as_slice()).unwrap(),
                );
            }
            4 => {
                *poly = Poly::ZERO;
                poly.subtract_from_decompressed_4(
                    <&[u8; COMPRESSED_4_BYTES]>::try_from(input.as_slice()).unwrap(),
                );
            }
            10 => poly
                .decompress_10(<&[u8; COMPRESSED_10_BYTES]>::try_from(input.as_slice()).unwrap()),
            _ => panic!("unsupported d"),
        }
    }

    /// Checks that every symbol of `D` bits decompresses into [0, q) and compresses back.
    fn check_symbols<const D: usize, const BYTES: usize>() {
        for symbol in 0..(1_u16 << D) {
            let encoded: [u8; BYTES] = repeated::<D, BYTES>(symbol);
            let mut decoded = Poly::ZERO;
            decompress_d::<D, BYTES>(&mut decoded, &encoded);
            assert!(
                decoded
                    .coefficients
                    .iter()
                    .all(|coefficient| (0..field::MODULUS).contains(coefficient))
            );
            let mut roundtrip = [0_u8; BYTES];
            compress_d::<D, BYTES>(&decoded, &mut roundtrip);
            assert_eq!(roundtrip, encoded, "d {D} symbol {symbol}");
        }
    }

    /// Checks that every coefficient in [0, q) compresses to `D` bits and back within
    /// round(q / 2^(D + 1)), the bound of FIPS 203.
    fn check_error<const D: usize, const BYTES: usize>() {
        let bits = u32::try_from(D).unwrap();
        let step = 1_i32.checked_shl(bits.checked_add(1).unwrap()).unwrap();
        let bound =
            field::MODULUS_WIDE.checked_add(step).and_then(|sum| sum.checked_sub(1)).unwrap();
        let bound = bound.checked_div(step).unwrap();
        for coefficient in 0..field::MODULUS {
            let poly = Poly { coefficients: [coefficient; field::N] };
            let mut encoded = [0_u8; BYTES];
            compress_d::<D, BYTES>(&poly, &mut encoded);
            let mut decoded = Poly::ZERO;
            decompress_d::<D, BYTES>(&mut decoded, &encoded);
            let difference = coefficient.abs_diff(decoded.coefficients[0]);
            let circular = difference.min(MODULUS_UNSIGNED.checked_sub(difference).unwrap());
            assert!(i32::from(circular) <= bound, "d {D} coefficient {coefficient}");
        }
        let mut zero_encoded = [0_u8; BYTES];
        compress_d::<D, BYTES>(&Poly::ZERO, &mut zero_encoded);
        let mut modulus_encoded = [0_u8; BYTES];
        compress_d::<D, BYTES>(
            &Poly { coefficients: [field::MODULUS; field::N] },
            &mut modulus_encoded,
        );
        assert_eq!(modulus_encoded, zero_encoded, "d {D} coefficient q");
    }

    #[test]
    fn ntt_and_inverse_ntt_preserve_the_ring_element() {
        let mut random = testing::SplitMix64::new(0);
        for _ in 0..100_u32 {
            let poly = drawn(&mut random);
            let mut expected = copied(&poly);
            scale_to_montgomery(&mut expected);
            expected.normalize();
            let mut actual = poly;
            actual.ntt();
            actual.normalize();
            actual.inverse_ntt();
            actual.normalize();
            assert_eq!(actual.coefficients, expected.coefficients);
        }
    }

    #[test]
    fn multiply_transformed_equals_schoolbook_multiplication_in_the_ring() {
        let mut random = testing::SplitMix64::new(1);
        for _ in 0..16_u32 {
            let left = drawn(&mut random);
            let right = drawn(&mut random);
            let mut left_transformed = copied(&left);
            left_transformed.ntt();
            left_transformed.barrett_reduce();
            let mut right_transformed = copied(&right);
            right_transformed.ntt();
            right_transformed.barrett_reduce();
            let mut cache = PolyCache::ZERO;
            cache.fill_from(&right_transformed);
            let mut acc = [0_i32; field::N];
            accumulate_cached(&mut acc, &left_transformed, &right_transformed, &cache);
            let mut actual = Poly::ZERO;
            actual.reduce_from_acc(&acc);
            actual.inverse_ntt();
            actual.normalize();
            let mut expected = schoolbook(&left, &right);
            scale_to_montgomery(&mut expected);
            expected.normalize();
            assert_eq!(actual.coefficients, expected.coefficients);
        }
    }

    #[test]
    fn compression_to_one_bit_satisfies_the_fips_bounds_and_symbol_identity() {
        check_symbols::<1, 32>();
        check_error::<1, 32>();
    }

    #[test]
    fn compression_to_four_bits_satisfies_the_fips_bounds_and_symbol_identity() {
        check_symbols::<4, 128>();
        check_error::<4, 128>();
    }

    #[test]
    fn compression_to_ten_bits_satisfies_the_fips_bounds_and_symbol_identity() {
        check_symbols::<10, 320>();
        check_error::<10, 320>();
    }

    #[test]
    fn byte_encoding_round_trips_every_coefficient_below_q() {
        let mut poly = Poly::ZERO;
        for (index, coefficient) in poly.coefficients.iter_mut().enumerate() {
            let value = i16::try_from(index).unwrap();
            *coefficient = if index == 0 {
                field::MODULUS - 1
            } else {
                value.checked_rem(field::MODULUS).unwrap()
            };
        }
        let mut encoded = [0_u8; ENCODED_BYTES];
        poly.encode(&mut encoded);
        let mut decoded = Poly::ZERO;
        assert_eq!(decoded.decode(&encoded), Ok(()));
        assert_eq!(decoded.coefficients, poly.coefficients);
        encoded[0] += 1;
        assert_eq!(decoded.decode(&encoded), Err(DecodeError::NonCanonical));
    }

    #[test]
    fn byte_decoding_rejects_a_coefficient_of_q_in_either_field() {
        let mut encoded = [0_u8; ENCODED_BYTES];
        Poly { coefficients: [field::MODULUS - 1; field::N] }.encode(&mut encoded);
        for patch in [[0x01, 0x0D, 0x00], [0x00, 0x10, 0xD0]] {
            let mut malformed = encoded;
            *malformed.last_chunk_mut::<TRIPLE>().unwrap() = patch;
            let mut decoded = Poly::ZERO;
            assert_eq!(decoded.decode(&malformed), Err(DecodeError::NonCanonical), "{patch:02x?}");
            assert_eq!(decoded.coefficients[..field::N - 2], [field::MODULUS - 1; field::N - 2]);
        }
    }

    #[test]
    fn centred_binomial_noise_stays_in_range() {
        let mut seed = [0_u8; SEED_BYTES];
        for round in 0..8_usize {
            for (index, byte) in seed.iter_mut().enumerate() {
                *byte = u8::try_from((index + round * 31) % 256).unwrap();
            }
            for nonce in 0..8 {
                let mut poly = Poly::ZERO;
                poly.noise(&seed, nonce);
                assert!(poly.coefficients.iter().all(|coefficient| (-2..=2).contains(coefficient)));
            }
        }
    }

    #[test]
    fn wipe_zeroes_every_coefficient() {
        let mut poly = Poly { coefficients: [field::MODULUS - 1; field::N] };
        poly.zeroize();
        assert_eq!(poly.coefficients, [0; field::N]);
    }

    #[test]
    fn decode_error_names_the_condition() {
        assert_eq!(
            format!("{}", DecodeError::NonCanonical),
            "an encoded coefficient is not below q"
        );
    }
}
