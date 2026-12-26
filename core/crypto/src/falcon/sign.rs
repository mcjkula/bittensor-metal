//! Link-isolated Falcon signing (`sign_dyn`, `HASH_ID_ORIGINAL_FALCON`) with self-check verify.

use zeroize::Zeroizing;

use crate::cast;
use crate::falcon::fpr::Fpr;
use crate::falcon::sampler::Sampler;
use crate::falcon::{codec, fft, mq, verify};
use crate::hash::keccak::{KeccakReader, RATE_256, Shake256};

/// Logarithmic degree for Falcon-512 (`2^9 = 512`).
const LOGN_512: u32 = 9;

/// Constant `1 / 12289` as an exact IEEE-754 binary64 value.
const INV_Q: Fpr = Fpr::scaled(6_004_310_871_091_074, -66);

/// Secret-key header nibble (`0x50 | logn`).
const SECRET_KEY_HEADER_BASE: u8 = 0x50;

/// Public-key header nibble (`0x00 | logn`).
const PUBLIC_KEY_HEADER_BASE: u8 = 0x00;

/// Padded signature header nibble (`0x30 | logn`).
const SIGNATURE_HEADER_BASE: u8 = 0x30;

/// Bytes read from the signing stream per sampling attempt (matches `fn-dsa-sign 0.3.0`).
const SAMPLER_SEED_BYTES: usize = 56;

/// Bits per `(f, g)` coefficient for Falcon-512 (`logn = 9`).
const NBITS_FG_512: u32 = 6;

/// Bits per `(f, g)` coefficient for Falcon-1024 (`logn = 10`).
const NBITS_FG_1024: u32 = 5;

/// Bits per `F` coefficient in the secret key encoding.
const NBITS_CAP_F: u32 = 8;

/// Maximum signing rejection retries before failing closed (probability of failure `< 2^-200`).
const MAX_SIGN_ATTEMPTS: usize = 1_024;

/// Parameters of one Falcon signing degree.
#[derive(Clone, Copy)]
pub(crate) struct SignParams {
    /// Logarithmic degree (`9` for Falcon-512, `10` for Falcon-1024).
    logn: u32,
    /// Maximum allowed combined `(s1, s2)` squared L2 norm.
    sq_norm_bound: u32,
}

impl SignParams {
    /// Constructs signing parameters for one Falcon degree.
    pub(crate) const fn new(logn: u32, sq_norm_bound: u32) -> Self {
        Self { logn, sq_norm_bound }
    }
}

/// Borrowed caller scratch buffers for signing.
pub(crate) struct SignWork<'scratch> {
    /// Decoded secret polynomials `[f, g, F, G]` (`4 * N` bytes).
    polys: &'scratch mut [i8],
    /// Working `u16` buffer (`2 * N` elements).
    u16s: &'scratch mut [u16],
    /// Working `Fpr` buffer (`9 * N` elements).
    flr: &'scratch mut [Fpr],
}

impl<'scratch> SignWork<'scratch> {
    /// Borrows caller scratch buffers for one signing run.
    pub(crate) const fn new(
        polys: &'scratch mut [i8],
        u16s: &'scratch mut [u16],
        flr: &'scratch mut [Fpr],
    ) -> Self {
        Self { polys, u16s, flr }
    }
}

/// Internal failure reasons for signing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SignFailure {
    /// Signing failed to produce an acceptable short/encodable signature within the attempt limit.
    AttemptLimitExceeded,
    /// The encoded secret key is malformed, non-invertible, or has an out-of-range `G`.
    InvalidSecretKey,
    /// Post-sign signature verification self-check did not match.
    SelfCheckMismatch,
}

/// Decodes a secret key into `polys` (`[f, g, F, G]`, `4 * N` bytes) and optionally encodes the
/// corresponding public key `h = g / f mod q` into `public_key_out`.
pub(crate) fn decode_secret_key(
    logn: u32,
    secret_key: &[u8],
    polys: &mut [i8],
    u16s: &mut [u16],
    public_key_out: Option<&mut [u8]>,
) -> bool {
    let degree = 1_usize.wrapping_shl(logn);
    let logn_byte = u8::try_from(logn).unwrap_or(0);
    let Some((&header, body)) = secret_key.split_first() else { return false };
    if header != (SECRET_KEY_HEADER_BASE | logn_byte) {
        return false;
    }
    let Some((poly_f, rest)) = polys.split_at_mut_checked(degree) else { return false };
    let Some((poly_g, rest)) = rest.split_at_mut_checked(degree) else { return false };
    let Some((poly_cap_f, poly_cap_g)) = rest.split_at_mut_checked(degree) else { return false };
    let Some(poly_cap_g) = poly_cap_g.get_mut(..degree) else { return false };

    let nbits_fg = if logn == LOGN_512 { NBITS_FG_512 } else { NBITS_FG_1024 };
    let Some(len_f) = codec::trim_i8_decode(body, poly_f, nbits_fg) else { return false };
    let Some(body_g) = body.get(len_f..) else { return false };
    let Some(len_g) = codec::trim_i8_decode(body_g, poly_g, nbits_fg) else { return false };
    let Some(body_cap_f) = body_g.get(len_g..) else { return false };
    let Some(len_cap_f) = codec::trim_i8_decode(body_cap_f, poly_cap_f, NBITS_CAP_F) else {
        return false;
    };
    if len_f.wrapping_add(len_g).wrapping_add(len_cap_f) != body.len() {
        return false;
    }

    let Some((w0, w1)) = u16s.split_at_mut_checked(degree) else { return false };
    let Some(w1) = w1.get_mut(..degree) else { return false };
    mq::poly_small_to_int(poly_g, w0);
    mq::poly_small_to_int(poly_f, w1);
    mq::poly_int_to_ntt(logn, w0);
    mq::poly_int_to_ntt(logn, w1);
    if !mq::poly_div_ntt(w0, w1) {
        return false;
    }
    mq::poly_small_to_int(poly_cap_f, w1);
    mq::poly_int_to_ntt(logn, w1);
    mq::poly_mul_ntt(w1, w0);

    if let Some(public_key_target) = public_key_out {
        mq::poly_ntt_to_int(logn, w0);
        mq::poly_int_to_ext(w0);
        let Some((pk_head, pk_body)) = public_key_target.split_first_mut() else { return false };
        *pk_head = PUBLIC_KEY_HEADER_BASE | logn_byte;
        if codec::modq_encode(w0, pk_body) != pk_body.len() {
            return false;
        }
    }

    mq::poly_ntt_to_int(logn, w1);
    mq::poly_int_to_small(w1, poly_cap_g)
}

/// Computes the FFT basis `B = [[g, -f], [G, -F]]` into `flr[0..4*N]`.
fn compute_basis(logn: u32, polys: &[i8], flr: &mut [Fpr]) {
    let degree = 1_usize.wrapping_shl(logn);
    let Some((poly_f, rest)) = polys.split_at_checked(degree) else { return };
    let Some((poly_g, rest)) = rest.split_at_checked(degree) else { return };
    let Some((poly_cap_f, poly_cap_g)) = rest.split_at_checked(degree) else { return };
    let Some(poly_cap_g) = poly_cap_g.get(..degree) else { return };

    let Some((b00, work)) = flr.split_at_mut_checked(degree) else { return };
    let Some((b01, work)) = work.split_at_mut_checked(degree) else { return };
    let Some((b10, work)) = work.split_at_mut_checked(degree) else { return };
    let Some(b11) = work.get_mut(..degree) else { return };

    fft::poly_set_small(b01, poly_f);
    fft::poly_set_small(b00, poly_g);
    fft::poly_set_small(b11, poly_cap_f);
    fft::poly_set_small(b10, poly_cap_g);
    fft::fft(logn, b01);
    fft::fft(logn, b00);
    fft::fft(logn, b11);
    fft::fft(logn, b10);
    fft::poly_neg(b01);
    fft::poly_neg(b11);
}

/// Transforms `[b00, b01, b10, b11, hm_fft]` in place into `[g00, g01, g11, t0, t1]` in one pass
/// with zero polynomial copies.
fn fuse_gram_and_target(logn: u32, flr: &mut [Fpr]) {
    let degree = 1_usize.wrapping_shl(logn);
    let half = degree >> 1_u32;
    let Some((s0, rest)) = flr.split_at_mut_checked(degree) else { return };
    let Some((s1, rest)) = rest.split_at_mut_checked(degree) else { return };
    let Some((s2, rest)) = rest.split_at_mut_checked(degree) else { return };
    let Some((s3, rest)) = rest.split_at_mut_checked(degree) else { return };
    let Some(s4) = rest.get_mut(..degree) else { return };

    let Some((b00_re, b00_im)) = s0.split_at_mut_checked(half) else { return };
    let Some((b01_re, b01_im)) = s1.split_at_mut_checked(half) else { return };
    let Some((b10_re, b10_im)) = s2.split_at_mut_checked(half) else { return };
    let Some((b11_re, b11_im)) = s3.split_at_mut_checked(half) else { return };
    let Some((hm_re, hm_im)) = s4.split_at_mut_checked(half) else { return };
    let neg_inv_q = INV_Q.neg();

    // reason: all ten half-degree slices have length `half`.
    for (((r00, i00), (r01, i01)), (((r10, i10), (r11, i11)), (rhm, ihm))) in
        b00_re.iter_mut().zip(b00_im).zip(b01_re.iter_mut().zip(b01_im)).zip(
            b10_re
                .iter_mut()
                .zip(b10_im)
                .zip(b11_re.iter_mut().zip(b11_im))
                .zip(hm_re.iter_mut().zip(hm_im)),
        )
    {
        let (b00r, b00i) = (*r00, *i00);
        let (b01r, b01i) = (*r01, *i01);
        let (b10r, b10i) = (*r10, *i10);
        let (b11r, b11i) = (*r11, *i11);
        let (hmr, hmi) = (*rhm, *ihm);

        *r00 = b00r.square().add(b00i.square()).add(b01r.square().add(b01i.square()));
        *i00 = Fpr::ZERO;

        let (p0_re, p0_im) = fft::flc_mul(b00r, b00i, b10r, b10i.neg());
        let (p1_re, p1_im) = fft::flc_mul(b01r, b01i, b11r, b11i.neg());
        *r01 = p1_re.add(p0_re);
        *i01 = p1_im.add(p0_im);

        *r10 = b10r.square().add(b10i.square()).add(b11r.square().add(b11i.square()));
        *i10 = Fpr::ZERO;

        let (t0_re, t0_im) = fft::flc_mul(hmr, hmi, b11r, b11i);
        *r11 = t0_re.mul(INV_Q);
        *i11 = t0_im.mul(INV_Q);

        let (t1_re, t1_im) = fft::flc_mul(hmr, hmi, b01r, b01i);
        *rhm = t1_re.mul(neg_inv_q);
        *ihm = t1_im.mul(neg_inv_q);
    }
}

/// Builds the Gram matrix `[g00, g01, g11, t0, t1]` in `flr[0..5*N]` from `polys` and `hm`.
fn build_gram_and_target(logn: u32, polys: &[i8], hm: &[u16], flr: &mut [Fpr]) {
    let degree = 1_usize.wrapping_shl(logn);
    compute_basis(logn, polys, flr);
    if let Some(hm_fft) = flr.get_mut(degree.wrapping_mul(4)..degree.wrapping_mul(5)) {
        // reason: `hm_fft` and `hm` both have length `degree`.
        for (slot, &coeff) in hm_fft.iter_mut().zip(hm) {
            *slot = Fpr::from_i32(i32::from(coeff));
        }
        fft::fft(logn, hm_fft);
    }
    fuse_gram_and_target(logn, flr);
}

/// Maps `(t0, t1)` in place by basis `B = [[b00, b01], [b10, b11]]` in one fused pass.
fn fuse_basis_apply(logn: u32, t0: &mut [Fpr], t1: &mut [Fpr], basis: &[Fpr]) {
    let degree = 1_usize.wrapping_shl(logn);
    let half = degree >> 1_u32;
    let Some((b00, rest)) = basis.split_at_checked(degree) else { return };
    let Some((b01, rest)) = rest.split_at_checked(degree) else { return };
    let Some((b10, rest)) = rest.split_at_checked(degree) else { return };
    let Some(b11) = rest.get(..degree) else { return };

    let Some((t0_re, t0_im)) = t0.split_at_mut_checked(half) else { return };
    let Some((t1_re, t1_im)) = t1.split_at_mut_checked(half) else { return };
    let Some((b00_re, b00_im)) = b00.split_at_checked(half) else { return };
    let Some((b01_re, b01_im)) = b01.split_at_checked(half) else { return };
    let Some((b10_re, b10_im)) = b10.split_at_checked(half) else { return };
    let Some((b11_re, b11_im)) = b11.split_at_checked(half) else { return };

    // reason: all twelve half-degree slices have length `half`.
    for (((z0r, z0i), (z1r, z1i)), (((&r00, &i00), (&r01, &i01)), ((&r10, &i10), (&r11, &i11)))) in
        t0_re.iter_mut().zip(t0_im).zip(t1_re.iter_mut().zip(t1_im)).zip(
            b00_re
                .iter()
                .zip(b00_im)
                .zip(b01_re.iter().zip(b01_im))
                .zip(b10_re.iter().zip(b10_im).zip(b11_re.iter().zip(b11_im))),
        )
    {
        let (a_re, a_im) = (*z0r, *z0i);
        let (b_re, b_im) = (*z1r, *z1i);
        let (p00_re, p00_im) = fft::flc_mul(a_re, a_im, r00, i00);
        let (p10_re, p10_im) = fft::flc_mul(b_re, b_im, r10, i10);
        *z0r = p00_re.add(p10_re);
        *z0i = p00_im.add(p10_im);

        let (p11_re, p11_im) = fft::flc_mul(b_re, b_im, r11, i11);
        let (p01_re, p01_im) = fft::flc_mul(a_re, a_im, r01, i01);
        *z1r = p11_re.add(p01_re);
        *z1i = p11_im.add(p01_im);
    }
}

/// Finishes one signing attempt after `ffsamp_fft`: maps `(t0, t1)` through basis `B`, checks
/// L2 squared norm, and Golomb-Rice encodes `s2`.
fn finish_sign_attempt(
    logn: u32,
    sq_norm_bound: u32,
    polys: &[i8],
    u16s: &mut [u16],
    flr: &mut [Fpr],
    sig_body: &mut [u8],
) -> bool {
    let degree = 1_usize.wrapping_shl(logn);
    let Some((_, tail)) = flr.split_at_mut_checked(degree.wrapping_mul(3)) else { return false };
    let Some((t0, tail)) = tail.split_at_mut_checked(degree) else { return false };
    let Some((t1, basis)) = tail.split_at_mut_checked(degree) else { return false };

    compute_basis(logn, polys, basis);
    fuse_basis_apply(logn, t0, t1, basis);
    fft::ifft(logn, t0);
    fft::ifft(logn, t1);

    let Some((hm, s2_u16)) = u16s.split_at_mut_checked(degree) else { return false };
    let Some(s2_u16) = s2_u16.get_mut(..degree) else { return false };
    let mut norm_sq: u32 = 0;
    let mut overflow: u32 = 0;
    // reason: `hm` and `t0` both have length `degree`.
    for (&hm_coeff, &t0_coeff) in hm.iter().zip(t0.iter()) {
        let diff = i32::from(hm_coeff).wrapping_sub(cast::truncate_i64_to_i32(t0_coeff.rint()));
        let centered = i32::from(cast::truncate_u32_to_u16(diff.cast_unsigned()).cast_signed());
        norm_sq = norm_sq.wrapping_add(centered.wrapping_mul(centered).cast_unsigned());
        overflow |= norm_sq;
    }
    // reason: `s2_u16` and `t1` both have length `degree`.
    for (slot, &t1_coeff) in s2_u16.iter_mut().zip(t1.iter()) {
        let neg_rint = t1_coeff.rint().wrapping_neg();
        let coeff = cast::truncate_u32_to_u16(cast::truncate_u64_to_u32(neg_rint.cast_unsigned()))
            .cast_signed();
        let coeff_i32 = i32::from(coeff);
        norm_sq = norm_sq.wrapping_add(coeff_i32.wrapping_mul(coeff_i32).cast_unsigned());
        overflow |= norm_sq;
        *slot = coeff.cast_unsigned();
    }
    norm_sq |= (overflow.cast_signed() >> 31).cast_unsigned();
    if norm_sq > sq_norm_bound {
        return false;
    }
    codec::comp_encode_u16_bits(s2_u16, sig_body)
}

/// Writes the padded signature header and 40-byte nonce into `signature`.
fn write_signature_prefix(logn: u32, nonce: &[u8; verify::NONCE_BYTES], signature: &mut [u8]) {
    let logn_byte = u8::try_from(logn).unwrap_or(0);
    if let Some((head, rest)) = signature.split_first_mut() {
        *head = SIGNATURE_HEADER_BASE | logn_byte;
        if let Some(nonce_slot) = rest.first_chunk_mut::<{ verify::NONCE_BYTES }>() {
            *nonce_slot = *nonce;
        }
    }
}

/// Signs `message` with `secret_key` using `stream` (`HASH_ID_ORIGINAL_FALCON`), performing a
/// mandatory post-sign verification self-check inside `work.u16s` before returning.
pub(crate) fn original_core(
    params: SignParams,
    secret_key: &[u8],
    message: &[u8],
    stream: &mut KeccakReader<RATE_256>,
    signature: &mut [u8],
    work: &mut SignWork<'_>,
) -> Result<(), SignFailure> {
    let logn = params.logn;
    let degree = 1_usize.wrapping_shl(logn);
    if !decode_secret_key(logn, secret_key, work.polys, work.u16s, None) {
        return Err(SignFailure::InvalidSecretKey);
    }
    let mut nonce = [0_u8; verify::NONCE_BYTES];
    stream.squeeze(&mut nonce);
    let hm_slice = work.u16s.get_mut(..degree).ok_or(SignFailure::InvalidSecretKey)?;
    if !verify::hash_to_point_original(&nonce, message, hm_slice) {
        return Err(SignFailure::AttemptLimitExceeded);
    }

    let mut signed = false;
    let mut sampler_seed = Zeroizing::new([0_u8; SAMPLER_SEED_BYTES]);
    for _ in 0..MAX_SIGN_ATTEMPTS {
        stream.squeeze(&mut *sampler_seed);
        let mut samp = Sampler::new(logn, &*sampler_seed);
        if let Some(hm_ref) = work.u16s.get(..degree) {
            build_gram_and_target(logn, work.polys, hm_ref, work.flr);
        }
        samp.ffsamp_fft(work.flr);
        drop(samp);
        let sig_body =
            signature.get_mut(1 + verify::NONCE_BYTES..).ok_or(SignFailure::InvalidSecretKey)?;
        if finish_sign_attempt(
            logn,
            params.sq_norm_bound,
            work.polys,
            work.u16s,
            work.flr,
            sig_body,
        ) {
            write_signature_prefix(logn, &nonce, signature);
            signed = true;
            break;
        }
    }
    drop(sampler_seed);
    if !signed {
        return Err(SignFailure::AttemptLimitExceeded);
    }

    // Mandatory post-sign self-check: recompute `h = g / f` in NTT and verify `signature`.
    if !self_check_signature(logn, params.sq_norm_bound, work.polys, message, signature, work.u16s)
    {
        return Err(SignFailure::SelfCheckMismatch);
    }
    Ok(())
}

/// Verifies a freshly produced signature against `(f, g)` in `polys` using `u16s` (`2 * N`).
fn self_check_signature(
    logn: u32,
    sq_norm_bound: u32,
    polys: &[i8],
    message: &[u8],
    signature: &[u8],
    u16s: &mut [u16],
) -> bool {
    let degree = 1_usize.wrapping_shl(logn);
    let Some((poly_f, rest)) = polys.split_at_checked(degree) else { return false };
    let Some(poly_g) = rest.get(..degree) else { return false };
    let Some((h_ntt, s2_work)) = u16s.split_at_mut_checked(degree) else { return false };
    let Some(s2_work) = s2_work.get_mut(..degree) else { return false };

    // Compute `h = g / f` in NTT form inside `h_ntt`.
    mq::poly_small_to_int(poly_g, h_ntt);
    mq::poly_small_to_int(poly_f, s2_work);
    mq::poly_int_to_ntt(logn, h_ntt);
    mq::poly_int_to_ntt(logn, s2_work);
    if !mq::poly_div_ntt(h_ntt, s2_work) {
        return false;
    }

    // Decode `s2` from `signature` into `s2_work`, multiply by `h_ntt`, check norm against `hm`.
    let Some((&sig_header, sig_rest)) = signature.split_first() else { return false };
    let logn_byte = u8::try_from(logn).unwrap_or(0);
    if sig_header != (SIGNATURE_HEADER_BASE | logn_byte) {
        return false;
    }
    let Some((nonce, sig_body)) = sig_rest.split_first_chunk::<{ verify::NONCE_BYTES }>() else {
        return false;
    };
    let Some(norm2) = codec::comp_decode_to_mq_and_sqnorm(sig_body, s2_work) else {
        return false;
    };
    mq::poly_int_to_ntt(logn, s2_work);
    mq::poly_mul_ntt(s2_work, h_ntt);
    mq::poly_ntt_to_int(logn, s2_work);

    let mut sponge = Shake256::EMPTY;
    sponge.update_public(nonce);
    sponge.update_public(message);
    let mut reader = sponge.reader_public();
    let mut points = verify::PointReader::new(&mut reader);
    let mut norm1_sum: u32 = 0;
    let mut norm1_sat: u32 = 0;
    for &product in s2_work.iter() {
        let Some(point_coeff) = points.next_coeff() else { return false };
        (norm1_sum, norm1_sat) =
            mq::centered_diff_sqnorm_step(point_coeff, product, norm1_sum, norm1_sat);
    }
    let norm1 = mq::finalize_sqnorm(norm1_sum, norm1_sat);
    norm1.saturating_add(norm2) <= sq_norm_bound
}
