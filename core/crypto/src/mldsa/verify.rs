//! FIPS 204 ML-DSA-65 verification (`Verify_internal`) with Subtensor consensus bounded rejection
//! sampling (`<= 894` XOF bytes for `ExpandA`, `<= 221` XOF bytes for `SampleInBall`) and
//! row-streamed `ExpandA` / `t1` / `w1` in `7,168` bytes of scratch.

use crate::hash::keccak::Shake256;
use crate::mldsa::{self, VerifyParts, VerifyScratch, field, pack, sample};

/// Bytes of `rho` inside an encoded public key.
const RHO_BYTES: usize = 32;

/// Bytes of the packed `z` vector inside a signature (`5 * 640 = 3,200`).
const SIG_Z_BYTES: usize = field::RANK_L * field::Z_POLY_BYTES;

/// Verifies pure-mode `signature` over `context` and `message` under `public_key`.
pub(crate) fn with_context(
    public_key: &[u8; mldsa::PUBLIC_KEY_BYTES],
    context: &[u8],
    message: &[u8],
    signature: &[u8; mldsa::SIGNATURE_BYTES],
    scratch: &mut VerifyScratch,
) -> bool {
    let mut parts = scratch.parts_mut();
    with_context_parts(public_key, context, message, signature, &mut parts)
}

/// Verifies pure-mode `signature` using caller-supplied disjoint [`VerifyParts`].
pub(crate) fn with_context_parts(
    public_key: &[u8; mldsa::PUBLIC_KEY_BYTES],
    context: &[u8],
    message: &[u8],
    signature: &[u8; mldsa::SIGNATURE_BYTES],
    parts: &mut VerifyParts<'_>,
) -> bool {
    let mut tr = [0_u8; mldsa::TR_BYTES];
    mldsa::compute_tr(public_key, &mut tr);
    let mut mu = [0_u8; mldsa::MU_BYTES];
    if mldsa::compute_mu_public(&tr, context, message, &mut mu).is_err() {
        return false;
    }
    from_mu_parts(public_key, &mu, signature, parts)
}

/// Verifies `signature` over precomputed message representative `mu` under `public_key` using
/// Subtensor's consensus-bounded samplers and row-streamed matrix evaluation.
pub(crate) fn from_mu(
    public_key: &[u8; mldsa::PUBLIC_KEY_BYTES],
    mu: &[u8; mldsa::MU_BYTES],
    signature: &[u8; mldsa::SIGNATURE_BYTES],
    scratch: &mut VerifyScratch,
) -> bool {
    let mut parts = scratch.parts_mut();
    from_mu_parts(public_key, mu, signature, &mut parts)
}

/// Verifies `signature` over precomputed `mu` using caller-supplied disjoint [`VerifyParts`].
pub(crate) fn from_mu_parts(
    public_key: &[u8; mldsa::PUBLIC_KEY_BYTES],
    mu: &[u8; mldsa::MU_BYTES],
    signature: &[u8; mldsa::SIGNATURE_BYTES],
    parts: &mut VerifyParts<'_>,
) -> bool {
    let Some((rho, pk_t1)) = public_key.split_first_chunk::<RHO_BYTES>() else { return false };
    let Some((c_tilde, after_c)) = signature.split_first_chunk::<{ field::C_TILDE_BYTES }>() else {
        return false;
    };
    let Some((sig_z_bytes, sig_hints_slice)) = after_c.split_at_checked(SIG_Z_BYTES) else {
        return false;
    };
    let Some(sig_hints) = sig_hints_slice.first_chunk::<{ field::HINT_BYTES }>() else {
        return false;
    };
    if !pack::validate_hints(sig_hints) {
        return false;
    }

    let (sig_z_chunks, _) = sig_z_bytes.as_chunks::<{ field::Z_POLY_BYTES }>();
    // reason: `z_hat` and `sig_z_chunks` both hold `L = 5` polynomials.
    for (z_poly, z_chunk) in parts.z_hat.iter_mut().zip(sig_z_chunks) {
        if !pack::unpack_z_checked(z_chunk, z_poly) {
            return false;
        }
    }
    for z_poly in parts.z_hat.iter_mut() {
        z_poly.ntt();
    }

    if !sample::in_ball_bounded(c_tilde, parts.c_hat) {
        return false;
    }
    parts.c_hat.ntt();

    let mut xof = Shake256::EMPTY;
    xof.update_public(mu);
    let mut w1_row = [0_u8; field::W1_POLY_BYTES];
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
        pack::w1_from_high_bits(parts.row, &mut w1_row);
        pack::apply_row_hints(parts.row, sig_hints, row_index, &mut w1_row);
        xof.update_public(&w1_row);
    }

    let mut computed_c_tilde = [0_u8; field::C_TILDE_BYTES];
    let mut reader = xof.reader_public();
    reader.squeeze_public(&mut computed_c_tilde);
    *c_tilde == computed_c_tilde
}
