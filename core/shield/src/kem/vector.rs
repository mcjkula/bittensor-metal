//! Vectors of three ML-KEM polynomials, their inner products in the transform domain, and their
//! products with the matrix that SHAKE128 expands from a seed.

use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::cast;
use crate::kem::field;
use crate::kem::poly::{self, Poly, PolyCache};

/// The rank k of ML-KEM-768, as the byte that the key generation hashes.
pub(crate) const RANK_BYTE: u8 = 3;

/// Polynomials of a vector: the rank k.
pub(crate) const RANK: usize = cast::widen_u8_to_usize(RANK_BYTE);

/// Bytes of the 12-bit encoding of a vector.
pub(crate) const ENCODED_BYTES: usize = RANK * poly::ENCODED_BYTES;

/// Bytes of the compression of one polynomial to `d_u` bits.
pub(crate) const POLY_COMPRESSED_BYTES: usize = poly::COMPRESSED_10_BYTES;

/// Bytes of the compression of a vector to `d_u` bits.
pub(crate) const COMPRESSED_BYTES: usize = RANK * POLY_COMPRESSED_BYTES;

const _: () = assert!(
    size_of::<PolyVector>() == RANK * field::N * size_of::<i16>(),
    "a vector is its coefficients, with no padding"
);

/// The columns of the matrix, as the bytes that SHAKE128 absorbs.
pub(crate) const COLUMNS: [u8; RANK] = [0, 1, 2];

/// Whether a matrix-row product keeps its `R^-1` Montgomery factor (for subsequent `inverse_ntt`)
/// or scales back by `R` into standard NTT form (for key generation).
#[derive(Clone, Copy)]
pub(crate) enum OutputScale {
    /// Leave the `R^-1` factor from `montgomery_reduce` for a caller that runs `inverse_ntt`.
    Standard,
    /// Multiply by `R` in the writeback loop so the output is in standard NTT domain.
    Montgomery,
}

/// Precomputed odd-index twiddle products for a [`PolyVector`].
#[clippy::has_significant_drop]
pub(crate) struct VectorCache {
    /// One [`PolyCache`] per polynomial in the vector.
    entries: [PolyCache; RANK],
}

impl VectorCache {
    /// The zero cache.
    pub(crate) const ZERO: Self =
        Self { entries: [PolyCache::ZERO, PolyCache::ZERO, PolyCache::ZERO] };

    /// Populates `self` from `vector`.
    pub(crate) fn fill_from(&mut self, vector: &PolyVector) {
        // reason: both arrays hold `RANK` entries by their type.
        for (entry, poly) in self.entries.iter_mut().zip(&vector.polys) {
            entry.fill_from(poly);
        }
    }
}

impl Zeroize for VectorCache {
    // laws: unverified -- wipes polynomial cache through foreign zeroize crate
    fn zeroize(&mut self) {
        for entry in &mut self.entries {
            entry.zeroize();
        }
    }
}

impl Drop for VectorCache {
    // laws: unverified -- wipes polynomial cache on drop via zeroize
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for VectorCache {}

/// Unreduced `i32` polynomial accumulator whose [`Zeroize`] routes through one out-of-line loop.
#[clippy::has_significant_drop]
struct PolyAcc([i32; field::N]);

impl PolyAcc {
    /// The zero accumulator.
    const ZERO: Self = Self([0_i32; field::N]);
}

impl Zeroize for PolyAcc {
    // laws: unverified -- wipes polynomial accumulator through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe_accumulator(&mut self.0);
    }
}

impl Drop for PolyAcc {
    // laws: unverified -- wipes polynomial accumulator on drop via zeroize
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for PolyAcc {}

/// A vector of [`RANK`] polynomials.
///
/// It may hold secret coefficients; its owner wipes it.
#[repr(C)]
pub(crate) struct PolyVector {
    /// The polynomials, in order.
    polys: [Poly; RANK],
}

impl PolyVector {
    /// The zero vector.
    pub(crate) const ZERO: Self = Self { polys: [Poly::ZERO, Poly::ZERO, Poly::ZERO] };

    /// Writes into `output` the inner product of `self` with `other` (using `cache` for `other`)
    /// directly in four `i32` registers per group, needing no 1,024-byte accumulator buffer.
    // reason: keeps the 1,536-byte vector inner product loop out of line across encryption and
    // re-encryption.
    #[inline(never)]
    pub(crate) fn dot_cached(&self, other: &Self, cache: &VectorCache, output: &mut Poly) {
        let [a0, a1, a2] = &self.polys;
        let [b0, b1, b2] = &other.polys;
        let [c0, c1, c2] = &cache.entries;
        let (out_groups, _) =
            output.coefficients_mut().as_chunks_mut::<{ poly::BASE_COEFFICIENTS }>();
        let (a0_g, _) = a0.coefficients().as_chunks::<{ poly::BASE_COEFFICIENTS }>();
        let (a1_g, _) = a1.coefficients().as_chunks::<{ poly::BASE_COEFFICIENTS }>();
        let (a2_g, _) = a2.coefficients().as_chunks::<{ poly::BASE_COEFFICIENTS }>();
        let (b0_g, _) = b0.coefficients().as_chunks::<{ poly::BASE_COEFFICIENTS }>();
        let (b1_g, _) = b1.coefficients().as_chunks::<{ poly::BASE_COEFFICIENTS }>();
        let (b2_g, _) = b2.coefficients().as_chunks::<{ poly::BASE_COEFFICIENTS }>();
        let (c0_p, _) = c0.scaled_odd().as_chunks::<{ poly::PAIR }>();
        let (c1_p, _) = c1.scaled_odd().as_chunks::<{ poly::PAIR }>();
        let (c2_p, _) = c2.scaled_odd().as_chunks::<{ poly::PAIR }>();
        // reason: every polynomial splits into 64 four-coefficient groups and every cache into 64 pairs.
        for (((slot, (l0, l1, l2)), (r0, r1, r2)), (k0, k1, k2)) in out_groups
            .iter_mut()
            .zip(
                a0_g.iter()
                    .zip(a1_g)
                    .zip(a2_g)
                    .map(|((first, second), third)| (first, second, third)),
            )
            .zip(
                b0_g.iter()
                    .zip(b1_g)
                    .zip(b2_g)
                    .map(|((first, second), third)| (first, second, third)),
            )
            .zip(
                c0_p.iter()
                    .zip(c1_p)
                    .zip(c2_p)
                    .map(|((first, second), third)| (first, second, third)),
            )
        {
            let mut sum = [0_i32; poly::BASE_COEFFICIENTS];
            poly::add_group(&mut sum, *l0, *r0, *k0);
            poly::add_group(&mut sum, *l1, *r1, *k1);
            poly::add_group(&mut sum, *l2, *r2, *k2);
            let [s0, s1, s2, s3] = sum;
            *slot = [
                field::montgomery_reduce(s0),
                field::montgomery_reduce(s1),
                field::montgomery_reduce(s2),
                field::montgomery_reduce(s3),
            ];
        }
    }

    /// Streams each 10-bit compressed polynomial of `compressed` through `output`, transforms it,
    /// and accumulates its inner product with `self` into `output`.
    // reason: keeps the 1,024-byte `i32` accumulator inside its own frame so it never overlaps
    // with `inverse_ntt` or caller state.
    #[inline(never)]
    pub(crate) fn dot_decompressed_10(
        &self,
        compressed: &[u8; COMPRESSED_BYTES],
        output: &mut Poly,
    ) {
        let mut sums = PolyAcc::ZERO;
        let (chunks, _) = compressed.as_chunks::<POLY_COMPRESSED_BYTES>();
        // reason: `RANK` polynomials and `RANK` 320-byte chunks by their types.
        for (secret_poly, chunk) in self.polys.iter().zip(chunks) {
            output.decompress_10(chunk);
            output.ntt();
            output.barrett_reduce();
            poly::accumulate_uncached(&mut sums.0, output, secret_poly);
        }
        output.reduce_from_acc(&sums.0);
    }

    /// Writes into `output` the inner product of `self` with one row of the public matrix of
    /// `seed` at `positions`, reusing `output` as the scratch buffer for sampled matrix entries.
    // reason: keeps the 1,024-byte `i32` accumulator inside its own frame so it pops before
    // `inverse_ntt` and noise expansion run on Cortex-M33.
    #[inline(never)]
    pub(crate) fn multiply_row_cached(
        &self,
        seed: &[u8; poly::SEED_BYTES],
        positions: [[u8; poly::PAIR]; RANK],
        cache: &VectorCache,
        scale: OutputScale,
        output: &mut Poly,
    ) {
        let mut sums = PolyAcc::ZERO;
        // reason: `RANK` positions, `RANK` polynomials, and `RANK` cache entries by their types.
        for ((position, poly), poly_cache) in
            positions.into_iter().zip(&self.polys).zip(&cache.entries)
        {
            output.sample_uniform(seed, position);
            poly::accumulate_cached(&mut sums.0, output, poly, poly_cache);
        }
        match scale {
            OutputScale::Standard => output.reduce_from_acc(&sums.0),
            OutputScale::Montgomery => output.reduce_to_montgomery_from_acc(&sums.0),
        }
    }

    /// Writes the 12-bit encoding of the polynomials, whose coefficients are in [0, q), into
    /// `output`.
    pub(crate) fn encode(&self, output: &mut [u8; ENCODED_BYTES]) {
        let (slots, _) = output.as_chunks_mut::<{ poly::ENCODED_BYTES }>();
        // reason: `RANK` polynomials and `RANK` slots by the definition of the length.
        for (slot, poly) in slots.iter_mut().zip(&self.polys) {
            poly.encode(slot);
        }
    }

    /// Applies the forward transform to every polynomial.
    pub(crate) fn ntt(&mut self) {
        for poly in &mut self.polys {
            poly.ntt();
        }
    }

    /// Reduces every coefficient into [0, q).
    pub(crate) fn normalize(&mut self) {
        for poly in &mut self.polys {
            poly.normalize();
        }
    }

    /// Reduces every coefficient into [0, q].
    pub(crate) fn barrett_reduce(&mut self) {
        for poly in &mut self.polys {
            poly.barrett_reduce();
        }
    }

    /// Fills the polynomials with the noise of `seed` under the nonces from `first_nonce` on.
    pub(crate) fn noise(&mut self, seed: &[u8; poly::SEED_BYTES], first_nonce: u8) {
        // reason: the three polynomials end the loop; every caller starts at most at nonce 2k, so
        // the nonces never reach the end of their range.
        for (poly, nonce) in self.polys.iter_mut().zip(first_nonce..=u8::MAX) {
            poly.noise(seed, nonce);
        }
    }

    /// Adds to the polynomials the transformed noise of `seed` under the nonces from
    /// `first_nonce` on, expanding each into `term`.
    pub(crate) fn add_transformed_noise(
        &mut self,
        seed: &[u8; poly::SEED_BYTES],
        first_nonce: u8,
        term: &mut Poly,
    ) {
        // reason: the three polynomials end the loop; every caller starts at nonce k, so the
        // nonces never reach the end of their range.
        for (poly, nonce) in self.polys.iter_mut().zip(first_nonce..=u8::MAX) {
            term.noise(seed, nonce);
            term.ntt();
            poly.add(term);
        }
    }

    /// Writes into each polynomial of `self` the product of row `i` of the normal matrix `A` of
    /// `seed` with `vector`, scaled into standard NTT domain (`OutputScale::Montgomery`).
    pub(crate) fn multiply_matrix_normal(&mut self, seed: &[u8; poly::SEED_BYTES], vector: &Self) {
        let mut cache = VectorCache::ZERO;
        cache.fill_from(vector);
        // reason: `RANK` output polynomials and `RANK` rows by their types.
        for (poly, row) in self.polys.iter_mut().zip(COLUMNS) {
            let positions = COLUMNS.map(|column| [column, row]);
            vector.multiply_row_cached(seed, positions, &cache, OutputScale::Montgomery, poly);
        }
    }

    /// Reads the polynomials from their 12-bit encoding, stopping at the first field that holds q
    /// or more.
    pub(crate) fn decode(&mut self, bytes: &[u8; ENCODED_BYTES]) -> Result<(), poly::DecodeError> {
        let (slots, _) = bytes.as_chunks::<{ poly::ENCODED_BYTES }>();
        // reason: `RANK` polynomials and `RANK` slots by the definition of the length.
        for (poly, slot) in self.polys.iter_mut().zip(slots) {
            poly.decode(slot)?;
        }
        Ok(())
    }
}

impl Zeroize for PolyVector {
    // laws: unverified -- wipes polynomial vector through foreign zeroize crate
    fn zeroize(&mut self) {
        for poly in &mut self.polys {
            poly.zeroize();
        }
    }
}

/// Returns whether every 12-bit coefficient of an encoded vector is below q.
pub(crate) fn is_canonical(bytes: &[u8; ENCODED_BYTES]) -> bool {
    poly::is_canonical_encoded(bytes)
}

/// Wipes an `i32` polynomial accumulator through one shared out-of-line loop.
// reason: barrier keeping fixed-array `Zeroize` from unrolling two 1,024-byte volatile loops at
// `dot_decompressed_10` and `multiply_row_cached`.
#[inline(never)]
fn wipe_accumulator(sums: &mut [i32]) {
    sums.zeroize();
}
