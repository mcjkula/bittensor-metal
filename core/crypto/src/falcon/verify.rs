//! Link-isolated integer-only Falcon verification (`HASH_ID_ORIGINAL_FALCON`).

use crate::cast;
use crate::falcon::{codec, mq};
use crate::hash::keccak::{KeccakReader, RATE_256, Shake256};

/// Rejection bound `5 * 12289 = 61445` for `hash_to_point`.
const MAX_HASH_TO_POINT_DRAW: u16 = 61_445;

/// Double Falcon modulus `2 * 12289 = 24578` for branchless reduction of `< 5 * q`.
const DOUBLE_MODULUS_U32: u32 = 24_578;

/// Bytes of a Falcon signature nonce.
pub(crate) const NONCE_BYTES: usize = 40;

/// Public-key header nibble (`0x00 | logn`).
const PUBLIC_KEY_HEADER_BASE: u8 = 0x00;

/// Padded signature header nibble (`0x30 | logn`).
const SIGNATURE_HEADER_BASE: u8 = 0x30;

/// Maximum rejection draws per coefficient before aborting `hash_to_point` (unreachable for honest
/// SHAKE256 output, guarantees bounded execution).
const MAX_REJECTION_DRAWS: usize = 65_536;

/// Conditionally subtracts `modulus` from `value` without branching.
#[inline]
const fn csub(value: u32, modulus: u32) -> u32 {
    let diff = value.wrapping_sub(modulus);
    diff.wrapping_add(modulus & (diff.cast_signed() >> 31_u32).cast_unsigned())
}

/// Reduces a rejection-accepted `candidate < 5 * 12289` modulo `12289` via 3 branchless
/// conditional subtractions.
#[inline]
pub(crate) fn reduce_point_candidate(candidate: u16) -> u16 {
    let reduced = csub(
        csub(csub(u32::from(candidate), DOUBLE_MODULUS_U32), DOUBLE_MODULUS_U32),
        mq::MODULUS_U32,
    );
    cast::truncate_u32_to_u16(reduced)
}

/// Public SHAKE256 reader drawing `hash_to_point` coefficients directly from the sponge state.
pub(crate) struct PointReader<'reader> {
    /// Underlying public SHAKE256 sponge reader.
    reader: &'reader mut KeccakReader<RATE_256>,
}

impl<'reader> PointReader<'reader> {
    /// Wraps `reader` for direct big-endian `u16` candidate draws.
    pub(crate) const fn new(reader: &'reader mut KeccakReader<RATE_256>) -> Self {
        Self { reader }
    }

    /// Draws one uniform coefficient in `[0, 12288]` matching `fn_dsa_comm::hash_to_point`.
    pub(crate) fn next_coeff(&mut self) -> Option<u16> {
        for _ in 0..MAX_REJECTION_DRAWS {
            let candidate = self.reader.squeeze_u16_be_public();
            if candidate < MAX_HASH_TO_POINT_DRAW {
                return Some(reduce_point_candidate(candidate));
            }
        }
        None
    }
}

/// Hashes `nonce || message` into `point` (`c[0..N]` in `[0, 12288]`), matching
/// `HASH_ID_ORIGINAL_FALCON` in `fn-dsa-comm 0.3.0`.
pub(crate) fn hash_to_point_original(
    nonce: &[u8; NONCE_BYTES],
    message: &[u8],
    point: &mut [u16],
) -> bool {
    let mut sponge = Shake256::EMPTY;
    sponge.update_public(nonce);
    sponge.update_public(message);
    let mut reader = sponge.reader_public();
    finish_hash_to_point(&mut reader, point)
}

/// Squeezes `point.len()` uniform modulo-`q` coefficients from `reader`.
pub(crate) fn finish_hash_to_point(reader: &mut KeccakReader<RATE_256>, point: &mut [u16]) -> bool {
    let mut points = PointReader::new(reader);
    for slot in point.iter_mut() {
        let Some(coeff) = points.next_coeff() else { return false };
        *slot = coeff;
    }
    true
}

/// Decodes `public_key` and `signature`, computes `s2 * h` in `work[degree..2*degree]`, and
/// returns `(nonce, norm2, s2_h)`.
fn decode_and_mul_s2_h<'sig, 'work>(
    logn: u32,
    public_key: &[u8],
    signature: &'sig [u8],
    work: &'work mut [u16],
) -> Result<(&'sig [u8; NONCE_BYTES], u32, &'work [u16]), VerifyFailure> {
    let degree = 1_usize.wrapping_shl(logn);
    let logn_byte = u8::try_from(logn).unwrap_or(0);
    let (&pk_header, pk_body) = public_key.split_first().ok_or(VerifyFailure::InvalidPublicKey)?;
    if pk_header != (PUBLIC_KEY_HEADER_BASE | logn_byte) {
        return Err(VerifyFailure::InvalidPublicKey);
    }
    let (&sig_header, sig_rest) = signature.split_first().ok_or(VerifyFailure::InvalidSignature)?;
    if sig_header != (SIGNATURE_HEADER_BASE | logn_byte) {
        return Err(VerifyFailure::InvalidSignature);
    }
    let (nonce, sig_body) =
        sig_rest.split_first_chunk::<NONCE_BYTES>().ok_or(VerifyFailure::InvalidSignature)?;
    let (h_poly, s2_poly) =
        work.split_at_mut_checked(degree).ok_or(VerifyFailure::InvalidSignature)?;
    let s2_poly = s2_poly.get_mut(..degree).ok_or(VerifyFailure::InvalidSignature)?;

    if codec::modq_decode(pk_body, h_poly).is_none() {
        return Err(VerifyFailure::InvalidPublicKey);
    }
    let norm2 = codec::comp_decode_to_mq_and_sqnorm(sig_body, s2_poly)
        .ok_or(VerifyFailure::InvalidSignature)?;

    mq::poly_ext_to_int(h_poly);
    mq::poly_int_to_ntt(logn, h_poly);
    mq::poly_int_to_ntt(logn, s2_poly);
    mq::poly_mul_ntt(s2_poly, h_poly);
    mq::poly_ntt_to_int(logn, s2_poly);
    Ok((nonce, norm2, s2_poly))
}

/// Core integer-only original-Falcon verification using exactly `2 * N` `u16`s of scratch.
///
/// `work` must have length `2 * (1 << logn)`. Does not touch floating-point or signing tables.
pub(crate) fn original_core(
    logn: u32,
    sq_norm_bound: u32,
    public_key: &[u8],
    message: &[u8],
    signature: &[u8],
    work: &mut [u16],
) -> Result<(), VerifyFailure> {
    let (nonce, norm2, s2_h) = decode_and_mul_s2_h(logn, public_key, signature, work)?;

    let mut sponge = Shake256::EMPTY;
    sponge.update_public(nonce);
    sponge.update_public(message);
    let mut reader = sponge.reader_public();
    let mut points = PointReader::new(&mut reader);
    let mut norm1_sum: u32 = 0;
    let mut norm1_sat: u32 = 0;
    for &product in s2_h {
        let point_coeff = points.next_coeff().ok_or(VerifyFailure::InvalidSignature)?;
        (norm1_sum, norm1_sat) =
            mq::centered_diff_sqnorm_step(point_coeff, product, norm1_sum, norm1_sat);
    }
    let norm1 = mq::finalize_sqnorm(norm1_sum, norm1_sat);
    if norm1.saturating_add(norm2) <= sq_norm_bound {
        Ok(())
    } else {
        Err(VerifyFailure::NormExceeded)
    }
}

/// Core integer-only verification when the caller already computed `point = hash_to_point`.
pub(crate) fn point_core(
    logn: u32,
    sq_norm_bound: u32,
    public_key: &[u8],
    point: &[u16],
    signature: &[u8],
    work: &mut [u16],
) -> Result<(), VerifyFailure> {
    let (_nonce, norm2, s2_h) = decode_and_mul_s2_h(logn, public_key, signature, work)?;
    if point.len() != s2_h.len() {
        return Err(VerifyFailure::InvalidSignature);
    }
    let mut norm1_sum: u32 = 0;
    let mut norm1_sat: u32 = 0;
    // reason: `point.len() == s2_h.len()` was checked above.
    for (&point_coeff, &product) in point.iter().zip(s2_h) {
        if point_coeff >= mq::MODULUS_U16 {
            return Err(VerifyFailure::InvalidSignature);
        }
        (norm1_sum, norm1_sat) =
            mq::centered_diff_sqnorm_step(point_coeff, product, norm1_sum, norm1_sat);
    }
    let norm1 = mq::finalize_sqnorm(norm1_sum, norm1_sat);
    if norm1.saturating_add(norm2) <= sq_norm_bound {
        Ok(())
    } else {
        Err(VerifyFailure::NormExceeded)
    }
}

/// Internal classification of verification failures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum VerifyFailure {
    /// The public key header or 14-bit encoding is invalid.
    InvalidPublicKey,
    /// The signature header or Golomb-Rice encoding is invalid.
    InvalidSignature,
    /// The combined `(s1, s2)` squared L2 norm exceeds the Falcon bound.
    NormExceeded,
}
