//! Link-isolated Falcon key generation (`fn-dsa-kgen 0.3.0`, single-lane `SHAKE256_PRNG`).

use crate::falcon::fxp::Fxr;
use crate::falcon::prng::ShakePrng;
use crate::falcon::{codec, mq, ntru};

/// Logarithmic degree for Falcon-512 (`2^9 = 512`).
const LOGN_512: u32 = 9;

/// Secret-key header nibble (`0x50 | logn`).
const SECRET_KEY_HEADER_BASE: u8 = 0x50;

/// Public-key header nibble (`0x00 | logn`).
const PUBLIC_KEY_HEADER_BASE: u8 = 0x00;

/// Squared-norm threshold `ceil((1.17 * sqrt(q))^2) = 16823` for `(g, -f)`.
const MAX_FG_SQNORM: i32 = 16_823;

/// Bits per `(f, g)` coefficient for Falcon-512 (`logn = 9`).
const NBITS_FG_512: u32 = 6;

/// Bits per `(f, g)` coefficient for Falcon-1024 (`logn = 10`).
const NBITS_FG_1024: u32 = 5;

/// Bits per `F` coefficient in the secret key encoding.
const NBITS_CAP_F: u32 = 8;

/// Maximum keygen sampling attempts before failing closed (average is ~2 attempts).
const MAX_KEYGEN_ATTEMPTS: usize = 65_536;

/// Maximum odd-parity redraws inside `sample_fg` (probability of even parity is 0.5 per draw).
const MAX_PARITY_RETRIES: usize = 4_096;

/// Gaussian CDT for sampling `(f, g)` at Falcon-512 (`logn = 9`).
static GTAB_9: [u16; 34] = [
    1, 4, 11, 28, 65, 146, 308, 615, 1164, 2083, 3535, 5692, 8706, 12669, 17574, 23285, 29542,
    35993, 42250, 47961, 52866, 56829, 59843, 62000, 63452, 64371, 64920, 65227, 65389, 65470,
    65507, 65524, 65531, 65534,
];

/// Gaussian CDT for sampling `(f, g)` at Falcon-1024 (`logn = 10`).
static GTAB_10: [u16; 24] = [
    2, 8, 28, 94, 280, 742, 1761, 3753, 7197, 12472, 19623, 28206, 37329, 45912, 53063, 58338,
    61782, 63774, 64793, 65255, 65441, 65507, 65527, 65533,
];

/// Borrowed caller scratch buffers for key generation.
pub(crate) struct KeygenWork<'scratch> {
    /// Polynomial buffers `[f, g, F, G]` (`4 * N` bytes).
    polys: &'scratch mut [i8],
    /// Working `u16` buffers `[h, t16]` (`2 * N` elements).
    u16s: &'scratch mut [u16],
    /// Working `u32` NTRU solver buffer (`6 * N` elements).
    u32s: &'scratch mut [u32],
    /// Working fixed-point FFT buffer (`5 * (N / 2)` elements).
    fxr: &'scratch mut [Fxr],
}

impl<'scratch> KeygenWork<'scratch> {
    /// Borrows caller scratch buffers for one key-generation run.
    pub(crate) const fn new(
        polys: &'scratch mut [i8],
        u16s: &'scratch mut [u16],
        u32s: &'scratch mut [u32],
        fxr: &'scratch mut [Fxr],
    ) -> Self {
        Self { polys, u16s, u32s, fxr }
    }
}

/// Extracts the low signed byte of an `i32`.
#[inline]
const fn low_i8(value: i32) -> i8 {
    let [byte0, ..] = value.to_le_bytes();
    byte0.cast_signed()
}

/// Samples a secret polynomial `f` (or `g`) with odd parity using `GTAB_9` or `GTAB_10`.
fn sample_fg(logn: u32, rng: &mut ShakePrng, target: &mut [i8]) -> bool {
    let table: &[u16] = if logn == LOGN_512 { &GTAB_9 } else { &GTAB_10 };
    let kmax = i32::try_from(table.len() >> 1_u32).unwrap_or(0_i32);
    for _ in 0..MAX_PARITY_RETRIES {
        let mut parity: u32 = 0;
        for slot in target.iter_mut() {
            let draw = u32::from(rng.next_u16());
            let mut coeff = kmax.wrapping_neg();
            for &entry in table {
                let cmp = u32::from(entry).wrapping_sub(draw) >> 31_u32;
                coeff = coeff.wrapping_add(cmp.cast_signed());
            }
            *slot = low_i8(coeff);
            parity ^= coeff.cast_unsigned();
        }
        if (parity & 1) != 0 {
            return true;
        }
    }
    false
}

/// Generates a deterministic original-Falcon keypair from `seed` (arbitrary length, typically 32 B)
/// matching `fn-dsa-kgen 0.3.0` (`no_avx2`, `SHAKE256_PRNG`) bit-for-bit.
pub(crate) fn from_seed_core(
    logn: u32,
    seed: &[u8],
    secret_key: &mut [u8],
    public_key: &mut [u8],
    work: &mut KeygenWork<'_>,
) -> bool {
    let degree = 1_usize.wrapping_shl(logn);
    let Some((poly_f, rest)) = work.polys.split_at_mut_checked(degree) else { return false };
    let Some((poly_g, rest)) = rest.split_at_mut_checked(degree) else { return false };
    let Some((poly_cap_f, poly_cap_g)) = rest.split_at_mut_checked(degree) else { return false };
    let Some(poly_cap_g) = poly_cap_g.get_mut(..degree) else { return false };
    let Some((poly_h, t16)) = work.u16s.split_at_mut_checked(degree) else { return false };
    let Some(t16) = t16.get_mut(..degree) else { return false };

    let mut rng = ShakePrng::new(seed);
    let mut solved = false;
    for _ in 0..MAX_KEYGEN_ATTEMPTS {
        if !sample_fg(logn, &mut rng, poly_f) || !sample_fg(logn, &mut rng, poly_g) {
            return false;
        }
        let mut norm_sq: i32 = 0;
        // reason: `poly_f` and `poly_g` both have length `degree`.
        for (&f_c, &g_c) in poly_f.iter().zip(poly_g.iter()) {
            let f_i32 = i32::from(f_c);
            let g_i32 = i32::from(g_c);
            norm_sq = norm_sq
                .wrapping_add(f_i32.wrapping_mul(f_i32))
                .wrapping_add(g_i32.wrapping_mul(g_i32));
        }
        if norm_sq >= MAX_FG_SQNORM {
            continue;
        }
        if !mq::poly_small_is_invertible(logn, poly_f, t16) {
            continue;
        }
        if !ntru::check_ortho_norm(logn, poly_f, poly_g, work.fxr) {
            continue;
        }
        if ntru::solve(logn, poly_f, poly_g, poly_cap_f, poly_cap_g, work.u32s, work.fxr) {
            solved = true;
            break;
        }
    }
    drop(rng);
    if !solved {
        return false;
    }

    mq::poly_div_small(logn, poly_f, poly_g, poly_h, t16);

    let logn_byte = u8::try_from(logn).unwrap_or(0);
    let nbits_fg = if logn == LOGN_512 { NBITS_FG_512 } else { NBITS_FG_1024 };
    let Some((sk_head, sk_body)) = secret_key.split_first_mut() else { return false };
    *sk_head = SECRET_KEY_HEADER_BASE | logn_byte;
    let len_f = codec::trim_i8_encode(poly_f, nbits_fg, sk_body);
    let Some(sk_g) = sk_body.get_mut(len_f..) else { return false };
    let len_g = codec::trim_i8_encode(poly_g, nbits_fg, sk_g);
    let Some(sk_cap_f) = sk_g.get_mut(len_g..) else { return false };
    let len_cap_f = codec::trim_i8_encode(poly_cap_f, NBITS_CAP_F, sk_cap_f);
    if len_f.wrapping_add(len_g).wrapping_add(len_cap_f) != sk_body.len() {
        return false;
    }

    let Some((pk_head, pk_body)) = public_key.split_first_mut() else { return false };
    *pk_head = PUBLIC_KEY_HEADER_BASE | logn_byte;
    codec::modq_encode(poly_h, pk_body) == pk_body.len()
}
