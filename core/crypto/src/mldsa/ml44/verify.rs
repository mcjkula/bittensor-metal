//! FIPS 204 ML-DSA-44 signature verification under Subtensor's consensus rejection-sampling
//! bounds (`<= 894` SHAKE128 bytes per `ExpandA` entry, `<= 221` SHAKE256 bytes for
//! `SampleInBall`).

use crate::hash::keccak::Shake256;
use crate::mldsa::ml44::{self, VerifyParts, VerifyScratch, codec};
use crate::mldsa::{self, field, pack, sample};

/// Bytes of `rho`.
const SEED_32_BYTES: usize = 32;

/// Bytes of the packed `z` vector inside an ML-DSA-44 signature (`4 * 576 = 2,304`).
const SIG_Z_BYTES: usize = codec::RANK_L * codec::Z_POLY_BYTES;

/// Verifies pure-mode ML-DSA-44 `signature` over `context` and `message` under `public_key` with
/// Subtensor consensus bounded rejection sampling.
pub(crate) fn with_context(
    public_key: &[u8; ml44::PUBLIC_KEY_BYTES],
    context: &[u8],
    message: &[u8],
    signature: &[u8; ml44::SIGNATURE_BYTES],
    scratch: &mut VerifyScratch,
) -> bool {
    let mut parts = scratch.parts_mut();
    with_context_parts(public_key, context, message, signature, &mut parts)
}

/// Verifies pure-mode ML-DSA-44 `signature` using caller-supplied disjoint [`VerifyParts`].
pub(crate) fn with_context_parts(
    public_key: &[u8; ml44::PUBLIC_KEY_BYTES],
    context: &[u8],
    message: &[u8],
    signature: &[u8; ml44::SIGNATURE_BYTES],
    parts: &mut VerifyParts<'_>,
) -> bool {
    let mut tr = [0_u8; ml44::TR_BYTES];
    ml44::compute_tr(public_key, &mut tr);
    let mut mu = [0_u8; ml44::MU_BYTES];
    if mldsa::compute_mu_public(&tr, context, message, &mut mu).is_err() {
        return false;
    }
    from_mu_parts(public_key, &mu, signature, parts)
}

/// Verifies ML-DSA-44 `signature` over precomputed `mu` under `public_key` with Subtensor
/// consensus bounded rejection sampling.
pub(crate) fn from_mu(
    public_key: &[u8; ml44::PUBLIC_KEY_BYTES],
    mu: &[u8; ml44::MU_BYTES],
    signature: &[u8; ml44::SIGNATURE_BYTES],
    scratch: &mut VerifyScratch,
) -> bool {
    let mut parts = scratch.parts_mut();
    from_mu_parts(public_key, mu, signature, &mut parts)
}

/// Verifies ML-DSA-44 `signature` over precomputed `mu` using caller-supplied [`VerifyParts`].
pub(crate) fn from_mu_parts(
    public_key: &[u8; ml44::PUBLIC_KEY_BYTES],
    mu: &[u8; ml44::MU_BYTES],
    signature: &[u8; ml44::SIGNATURE_BYTES],
    parts: &mut VerifyParts<'_>,
) -> bool {
    let Some((rho, pk_t1)) = public_key.split_first_chunk::<SEED_32_BYTES>() else { return false };
    let Some((c_tilde, after_c)) = signature.split_first_chunk::<{ codec::C_TILDE_BYTES }>() else {
        return false;
    };
    let Some((sig_z_bytes, sig_hints_slice)) = after_c.split_at_checked(SIG_Z_BYTES) else {
        return false;
    };
    let Some(sig_hints) = sig_hints_slice.first_chunk::<{ codec::HINT_BYTES }>() else {
        return false;
    };
    if !codec::validate_hints(sig_hints) {
        return false;
    }
    let (sig_z_chunks, _) = sig_z_bytes.as_chunks::<{ codec::Z_POLY_BYTES }>();
    // reason: `parts.z_hat` and `sig_z_chunks` both have `codec::RANK_L` (4) polynomials.
    for (z_poly, z_chunk) in parts.z_hat.iter_mut().zip(sig_z_chunks) {
        if !codec::unpack_z_checked(z_chunk, z_poly) {
            return false;
        }
    }
    for z_poly in parts.z_hat.iter_mut() {
        z_poly.ntt();
    }
    if !ml44::sample::in_ball_bounded(c_tilde, parts.c_hat) {
        return false;
    }
    parts.c_hat.ntt();

    let mut xof = Shake256::EMPTY;
    xof.update_public(mu);
    let mut w1_row = [0_u8; codec::W1_POLY_BYTES];
    let (t1_chunks, _) = pk_t1.as_chunks::<{ field::T1_POLY_BYTES }>();
    for (row_index, t1_chunk) in t1_chunks.iter().enumerate() {
        let row_byte = u8::try_from(row_index).unwrap_or(0);
        pack::unpack_t1_shifted(t1_chunk, parts.row);
        parts.row.ntt();
        parts.row.pointwise_mont_neg_mul_assign(parts.c_hat);
        for (col_index, z_poly) in parts.z_hat.iter().enumerate() {
            let col_byte = u8::try_from(col_index).unwrap_or(0);
            if !sample::rej_ntt_poly_bounded_mul_add(rho, col_byte, row_byte, z_poly, parts.row) {
                return false;
            }
        }
        parts.row.inverse_ntt();
        codec::w1_from_high_bits(parts.row, &mut w1_row);
        codec::apply_row_hints(parts.row, sig_hints, row_index, &mut w1_row);
        xof.update_public(&w1_row);
    }
    let mut computed_c_tilde = [0_u8; codec::C_TILDE_BYTES];
    let mut reader = xof.reader_public();
    reader.squeeze_public(&mut computed_c_tilde);
    *c_tilde == computed_c_tilde
}
