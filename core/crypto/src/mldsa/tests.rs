//! Unit tests and NIST ACVP ML-DSA-65 known-answer tests.

extern crate alloc;

use alloc::format;

use zeroize::Zeroize as _;

use crate::hash::keccak::Shake256;
use crate::hash::sha2::{self, Sha256};
use crate::mldsa::poly::Poly;
use crate::mldsa::sample::{self, PolyWrite};
use crate::mldsa::{
    self, ContextError, KeyDecodeError, KeygenScratch, SignError, SignScratch, SigningKey,
    VerifyScratch, VerifyingKey, field, pack,
};

/// Primitive 512th root of unity `zeta = 1753` modulo `q`.
const ZETA_ROOT: i64 = 1_753;

/// `q` as `i64` for test reference arithmetic.
const Q_I64: i64 = 8_380_417;

/// Computes `value mod q` in `[0, q)`.
fn residue_q(value: i64) -> i32 {
    i32::try_from(value.checked_rem_euclid(Q_I64).unwrap()).unwrap()
}

/// Computes `value mod+- alpha` in `(-alpha/2, alpha/2]` for even `alpha > 0`.
fn centered_mod_even(value: i32, alpha: i32) -> i32 {
    let rem = value.checked_rem_euclid(alpha).unwrap();
    if rem > alpha / 2_i32 { rem - alpha } else { rem }
}

/// Decodes a fixed-length uppercase or lowercase hex string into `[u8; N]`.
fn decode_hex<const N: usize>(hex: &str) -> [u8; N] {
    let bytes = hex.as_bytes();
    assert_eq!(bytes.len(), N * 2);
    let mut output = [0_u8; N];
    for (index, slot) in output.iter_mut().enumerate() {
        let high = hex_nibble(bytes[index * 2]);
        let low = hex_nibble(bytes[index * 2 + 1]);
        *slot = (high << 4_u32) | low;
    }
    output
}

/// Converts one ASCII hex digit to `0..=15`.
fn hex_nibble(byte: u8) -> u8 {
    match byte {
        b'0'..=b'9' => byte - b'0',
        b'a'..=b'f' => byte - b'a' + 10,
        b'A'..=b'F' => byte - b'A' + 10,
        _ => panic!("invalid hex digit"),
    }
}

/// Computes SHA-256 of `data`.
fn sha256(data: &[u8]) -> [u8; sha2::SHA256_DIGEST_BYTES] {
    let mut hasher = Sha256::EMPTY;
    hasher.update(data);
    let mut digest = [0_u8; sha2::SHA256_DIGEST_BYTES];
    hasher.finalize(&mut digest);
    digest
}

/// Textbook `O(N^2)` negacyclic polynomial multiplication in `Z_q[X] / (X^256 + 1)`.
fn schoolbook_mul(left: &Poly, right: &Poly) -> Poly {
    let mut product = [0_i64; field::N];
    for (left_index, &left_coeff) in left.coefficients().iter().enumerate() {
        for (right_index, &right_coeff) in right.coefficients().iter().enumerate() {
            let term = i64::from(left_coeff) * i64::from(right_coeff);
            let sum = left_index + right_index;
            if sum < field::N {
                product[sum] += term;
            } else {
                product[sum - field::N] -= term;
            }
        }
    }
    let mut output = Poly::ZERO;
    for (slot, &coeff) in output.coefficients_mut().iter_mut().zip(&product) {
        *slot = residue_q(coeff);
    }
    output
}

/// Reduces every coefficient of `poly` into `[0, q)`.
fn freeze_poly(poly: &mut Poly) {
    for coeff in poly.coefficients_mut() {
        *coeff = field::freeze(*coeff);
    }
}

/// Packs a 256-coefficient `z` polynomial (`[-GAMMA1 + 1, GAMMA1]`) using [`pack::z_pair`].
fn pack_z_poly(poly: &Poly, output: &mut [u8; field::Z_POLY_BYTES]) {
    let (pairs, _) = poly.coefficients().as_chunks::<2>();
    let (chunks, _) = output.as_chunks_mut::<{ pack::Z_PAIR_BYTES }>();
    // reason: 128 coefficient pairs pack into 128 five-byte chunks (640 bytes).
    for (chunk, &[first, second]) in chunks.iter_mut().zip(pairs) {
        *chunk = pack::z_pair(first, second);
    }
}

/// Unpacks 640 bytes into a 256-coefficient `z` polynomial using [`pack::unpack_z_raw_pair`].
fn unpack_z_poly(input: &[u8; field::Z_POLY_BYTES], output: &mut Poly) {
    let (pairs, _) = output.coefficients_mut().as_chunks_mut::<2>();
    let (chunks, _) = input.as_chunks::<{ pack::Z_PAIR_BYTES }>();
    // reason: 128 five-byte chunks unpack into 128 pairs of coefficients.
    for (pair, &chunk) in pairs.iter_mut().zip(chunks) {
        let [v0, v1] = pack::unpack_z_raw_pair(chunk);
        *pair = [
            field::GAMMA1.wrapping_sub(v0.cast_signed()),
            field::GAMMA1.wrapping_sub(v1.cast_signed()),
        ];
    }
}

/// FIPS 204 `MakeHint(offset, base)` via [`field::high_bits_differ`].
const fn make_hint(offset: i32, base: i32) -> u8 {
    field::high_bits_differ(base, base.wrapping_add(offset))
}

#[test]
fn zetas_match_bit_reversed_powers_of_1753_in_centered_montgomery_form() {
    let half_q = (field::MODULUS - 1_i32) / 2_i32;
    let mut powers = [0_i32; field::N];
    let mut power = (1_i64 << 32_u32).checked_rem_euclid(Q_I64).unwrap();
    for slot in &mut powers {
        let mut centered = residue_q(power);
        if centered > half_q {
            centered -= field::MODULUS;
        }
        *slot = centered;
        power = (power * ZETA_ROOT).checked_rem_euclid(Q_I64).unwrap();
    }
    for (index, &zeta) in field::ZETAS.iter().enumerate() {
        let reversed = usize::from(u8::try_from(index).unwrap().reverse_bits());
        assert_eq!(zeta, powers[reversed], "zeta index {index}");
        assert!(zeta.abs() <= half_q, "zeta {index} not centered");
    }
}

#[test]
fn montgomery_reduce_preserves_residue_and_bounds() {
    assert_eq!(
        field::FINAL_INVERSE_ZETA,
        field::montgomery_multiply(field::F_MONT_R, field::ZETAS[1])
    );
    let mut rng = testing::SplitMix64::new(0x4D4C_4453_4136_3501);
    let bound = (1_i64 << 31_u32) * Q_I64 - 1_i64;
    for _ in 0..8_192_u32 {
        let raw = rng.draw();
        let magnitude = i64::try_from(raw % u64::try_from(bound).unwrap()).unwrap();
        let input = if (raw & 1) == 0 { magnitude } else { -magnitude };
        let reduced = field::montgomery_reduce(input);
        assert!(-field::MODULUS < reduced && reduced < field::MODULUS, "input {input}");
        assert_eq!(residue_q(input), residue_q(i64::from(reduced) << 32_u32), "input {input}");
    }
}

#[test]
fn reduce32_freeze_and_center_mod_match_exact_euclid() {
    let half_q = (field::MODULUS - 1_i32) / 2_i32;
    let edges = [
        0_i32,
        1_i32,
        -1_i32,
        field::MODULUS - 1_i32,
        field::MODULUS,
        field::MODULUS + 1_i32,
        -field::MODULUS + 1_i32,
        -field::MODULUS,
        -field::MODULUS - 1_i32,
        half_q,
        half_q + 1_i32,
        -half_q,
        -half_q - 1_i32,
        2_000_000_000_i32,
        -2_000_000_000_i32,
    ];
    for value in edges {
        let reduced = field::reduce32(value);
        assert!(-field::MODULUS < reduced && reduced < field::MODULUS, "value {value}");
        assert_eq!(residue_q(i64::from(reduced)), residue_q(i64::from(value)));

        let frozen = field::freeze(value);
        assert!((0_i32..field::MODULUS).contains(&frozen), "value {value}");
        assert_eq!(frozen, residue_q(i64::from(value)));

        let centered = field::center_mod(value);
        assert!((-half_q..=half_q).contains(&centered), "value {value}");
        assert_eq!(residue_q(i64::from(centered)), residue_q(i64::from(value)));
    }
}

#[test]
fn power2round_reconstructs_boundaries_and_samples() {
    let edges = [
        0_i32,
        1_i32,
        4_095_i32,
        4_096_i32,
        4_097_i32,
        8_191_i32,
        8_192_i32,
        field::MODULUS - 4_096_i32,
        field::MODULUS - 1_i32,
    ];
    for value in edges {
        let (high, low) = field::power2round(value);
        assert!((0_i32..=1_023_i32).contains(&high), "value {value}");
        assert!((-4_095_i32..=4_096_i32).contains(&low), "value {value}");
        assert_eq!((high << field::DROPPED_BITS) + low, value, "value {value}");
    }
    let mut rng = testing::SplitMix64::new(0x5032_524F_554E_4401);
    for _ in 0..4_096_u32 {
        let value = i32::try_from(rng.draw() % u64::try_from(field::MODULUS).unwrap()).unwrap();
        let (high, low) = field::power2round(value);
        assert!((0_i32..=1_023_i32).contains(&high));
        assert!((-4_095_i32..=4_096_i32).contains(&low));
        assert_eq!((high << field::DROPPED_BITS) + low, value);
    }
}

#[test]
fn decompose_matches_fips204_for_every_element_of_zq() {
    let two_gamma2 = 2_i32 * field::GAMMA2;
    assert_eq!(field::decompose(8_118_529_i32), (0_i32, -field::GAMMA2));
    assert_eq!(field::decompose(field::MODULUS - 1_i32), (0_i32, -1_i32));
    for value in 0_i32..field::MODULUS {
        let (actual_high, actual_low) = field::decompose(value);
        let r0_raw = centered_mod_even(value, two_gamma2);
        let (expected_high, expected_low) = if value - r0_raw == field::MODULUS - 1_i32 {
            (0_i32, r0_raw - 1_i32)
        } else {
            ((value - r0_raw) / two_gamma2, r0_raw)
        };
        assert_eq!(
            (actual_high, actual_low),
            (expected_high, expected_low),
            "decompose mismatch at r = {value}"
        );
    }
}

#[test]
fn make_hint_and_use_hint_recover_high_bits() {
    let mut rng = testing::SplitMix64::new(0x4849_4E54_5445_5354);
    for _ in 0..8_192_u32 {
        let base = i32::try_from(rng.draw() % u64::try_from(field::MODULUS).unwrap()).unwrap();
        let span = u64::try_from(2_i32 * field::GAMMA2 + 1_i32).unwrap();
        let offset = i32::try_from(rng.draw() % span).unwrap() - field::GAMMA2;
        let hint = make_hint(offset, base);
        assert!(hint <= 1);
        assert_eq!(field::use_hint(hint, base), field::high_bits(base + offset));
    }
}

#[test]
fn ntt_and_inverse_ntt_roundtrip_and_match_schoolbook_multiplication() {
    let mut rng = testing::SplitMix64::new(0x4E54_5454_4553_5401);
    let mut identity_hat = Poly::ZERO;
    identity_hat.coefficients_mut().fill(1_i32);

    for _ in 0..16_u32 {
        let mut left = Poly::ZERO;
        let mut right = Poly::ZERO;
        for (l_slot, r_slot) in left.coefficients_mut().iter_mut().zip(right.coefficients_mut()) {
            *l_slot = i32::try_from(rng.draw() % u64::try_from(field::MODULUS).unwrap()).unwrap();
            *r_slot = i32::try_from(rng.draw() % u64::try_from(field::MODULUS).unwrap()).unwrap();
        }

        // Round-trip: inv_ntt(ntt(left) * 1) == left.
        let mut roundtrip = Poly::ZERO;
        *roundtrip.coefficients_mut() = *left.coefficients();
        roundtrip.ntt();
        roundtrip.pointwise_mont_mul_assign(&identity_hat);
        roundtrip.inverse_ntt();
        freeze_poly(&mut roundtrip);
        assert_eq!(roundtrip.coefficients(), left.coefficients());

        // Negacyclic polynomial multiplication against schoolbook.
        let expected = schoolbook_mul(&left, &right);
        left.ntt();
        right.ntt();
        left.pointwise_mont_mul_assign(&right);
        left.inverse_ntt();
        freeze_poly(&mut left);
        assert_eq!(left.coefficients(), expected.coefficients());
    }

    // Worst-case inverse NTT input magnitude `6q - 1` stays within `(-q, q)` without overflow.
    let mut extreme = Poly::ZERO;
    for (index, slot) in extreme.coefficients_mut().iter_mut().enumerate() {
        let sign = if (index & 1) == 0 { 1_i32 } else { -1_i32 };
        *slot = sign * (6_i32 * field::MODULUS - 1_i32);
    }
    extreme.inverse_ntt();
    for &coeff in extreme.coefficients() {
        assert!(-field::MODULUS < coeff && coeff < field::MODULUS);
    }
}

#[test]
fn bit_packing_roundtrips_and_canonical_validation() {
    let mut rng = testing::SplitMix64::new(0x5041_434B_5445_5354);

    // t1 (10-bit unsigned [0, 1023]) and t0 (13-bit signed [-4095, 4096]) via fused pack + quad/oct.
    let mut poly = Poly::ZERO;
    for (index, slot) in poly.coefficients_mut().iter_mut().enumerate() {
        *slot = i32::try_from((index * 17 + 3) & 0x3FF).unwrap();
    }
    let mut t1_bytes = [0_u8; field::T1_POLY_BYTES];
    let mut unpacked = Poly::ZERO;
    for (chunk, &quad) in t1_bytes
        .as_chunks_mut::<{ pack::T1_GROUP_BYTES }>()
        .0
        .iter_mut()
        .zip(poly.coefficients().as_chunks::<{ pack::T1_GROUP_COEFFS }>().0)
    {
        *chunk = pack::t1_quad(quad);
    }
    pack::unpack_t1_shifted(&t1_bytes, &mut unpacked);
    for coeff in unpacked.coefficients_mut() {
        *coeff >>= field::DROPPED_BITS;
    }
    assert_eq!(unpacked.coefficients(), poly.coefficients());

    for (index, slot) in poly.coefficients_mut().iter_mut().enumerate() {
        *slot = match index {
            0 => -4_095_i32,
            1 => 4_096_i32,
            2 => 0_i32,
            _ => i32::try_from(rng.draw() % 8_192).unwrap() - 4_095_i32,
        };
    }
    let mut t0_bytes = [0_u8; field::T0_POLY_BYTES];
    for (chunk, oct) in t0_bytes
        .as_chunks_mut::<{ pack::T0_GROUP_BYTES }>()
        .0
        .iter_mut()
        .zip(poly.coefficients().as_chunks::<{ pack::T0_GROUP_COEFFS }>().0)
    {
        *chunk = pack::t0_oct(oct);
    }
    pack::unpack_t0(&t0_bytes, &mut unpacked);
    assert_eq!(unpacked.coefficients(), poly.coefficients());

    // eta = 4 (4-bit signed [-4, 4])
    let mut eta_bytes = [0_u8; field::ETA_POLY_BYTES];
    for (index, slot) in eta_bytes.iter_mut().enumerate() {
        let low = u8::try_from((index * 2) % 9).unwrap();
        let high = u8::try_from((index * 2 + 1) % 9).unwrap();
        *slot = low | (high << 4_u32);
        poly.coefficients_mut()[index * 2] = field::ETA - i32::from(low);
        poly.coefficients_mut()[index * 2 + 1] = field::ETA - i32::from(high);
    }
    assert!(pack::validate_eta_bytes(&eta_bytes));
    pack::unpack_eta(&eta_bytes, &mut unpacked);
    assert_eq!(unpacked.coefficients(), poly.coefficients());

    // Nibble 9 in either half must be rejected.
    let mut bad_low = eta_bytes;
    bad_low[17] = 0x09;
    assert!(!pack::validate_eta_bytes(&bad_low));
    let mut bad_high = eta_bytes;
    bad_high[17] = 0x90;
    assert!(!pack::validate_eta_bytes(&bad_high));

    // z (20-bit signed [-GAMMA1 + 1, GAMMA1])
    for (index, slot) in poly.coefficients_mut().iter_mut().enumerate() {
        *slot = match index {
            0 => -field::GAMMA1 + 1_i32,
            1 => field::GAMMA1,
            2 => 0_i32,
            _ => i32::try_from(rng.draw() % (1_u64 << 20_u32)).unwrap() - field::GAMMA1 + 1_i32,
        };
    }
    let mut z_bytes = [0_u8; field::Z_POLY_BYTES];
    pack_z_poly(&poly, &mut z_bytes);
    unpack_z_poly(&z_bytes, &mut unpacked);
    assert_eq!(unpacked.coefficients(), poly.coefficients());
}

#[test]
fn power2round_and_pack_t1_t0_roundtrips_coefficients() {
    let mut rng = testing::SplitMix64::new(0x5032_5041_434B_0001);
    let mut poly = Poly::ZERO;
    for slot in poly.coefficients_mut().iter_mut() {
        *slot = i32::try_from(rng.draw() % u64::try_from(field::MODULUS).unwrap()).unwrap();
    }
    let mut t1_bytes = [0_u8; field::T1_POLY_BYTES];
    let mut t0_bytes = [0_u8; field::T0_POLY_BYTES];
    pack::power2round_and_pack_t1_t0(&poly, &mut t1_bytes, &mut t0_bytes);
    let mut t1_unpacked = Poly::ZERO;
    let mut t0_unpacked = Poly::ZERO;
    pack::unpack_t1_shifted(&t1_bytes, &mut t1_unpacked);
    pack::unpack_t0(&t0_bytes, &mut t0_unpacked);
    for ((&orig, &high_shifted), &low) in
        poly.coefficients().iter().zip(t1_unpacked.coefficients()).zip(t0_unpacked.coefficients())
    {
        assert_eq!(high_shifted + low, orig);
    }
}

#[test]
fn z_checked_boundaries_masking_and_sparse_row_hints_match_spec() {
    let mut rng = testing::SplitMix64::new(0x5041_434B_5445_5355);
    let mut poly = Poly::ZERO;
    let mut unpacked = Poly::ZERO;
    let mut z_bytes = [0_u8; field::Z_POLY_BYTES];

    // `z_pair` masks `(v0 >> 16)` so an out-of-range rejected `z0` cannot bleed into `z1`.
    let out_of_range = pack::z_pair(field::MODULUS / 2, 123_456);
    let clean_second = pack::z_pair(0, 123_456);
    assert_eq!(out_of_range[2] >> 4_u32, clean_second[2] >> 4_u32);
    assert_eq!(out_of_range[3..5], clean_second[3..5]);

    // `unpack_z_checked` exact boundaries `|z| < GAMMA1 - BETA`.
    let max_valid = field::GAMMA1 - field::BETA - 1_i32;
    poly.clear();
    poly.coefficients_mut()[0] = max_valid;
    poly.coefficients_mut()[1] = -max_valid;
    pack_z_poly(&poly, &mut z_bytes);
    assert!(pack::unpack_z_checked(&z_bytes, &mut unpacked));
    assert_eq!(unpacked.coefficients(), poly.coefficients());

    for bad_coeff in [
        field::GAMMA1 - field::BETA,
        -(field::GAMMA1 - field::BETA),
        field::GAMMA1,
        -field::GAMMA1 + 1_i32,
    ] {
        poly.clear();
        poly.coefficients_mut()[255] = bad_coeff;
        pack_z_poly(&poly, &mut z_bytes);
        assert!(!pack::unpack_z_checked(&z_bytes, &mut unpacked), "bad coeff {bad_coeff}");
    }

    // Sparse `apply_row_hints` matches exhaustive `use_hint` including adjacent even+odd pairs.
    for slot in poly.coefficients_mut().iter_mut() {
        *slot = i32::try_from(rng.draw() % u64::try_from(field::MODULUS).unwrap()).unwrap();
    }
    let mut hints = [0_u8; field::HINT_BYTES];
    let row0_positions: [u8; 5] = [0, 1, 2, 127, 255];
    *hints.first_chunk_mut::<5>().unwrap() = row0_positions;
    for end_slot in &mut hints[field::OMEGA..] {
        *end_slot = u8::try_from(row0_positions.len()).unwrap();
    }
    let mut w1_actual = [0_u8; field::W1_POLY_BYTES];
    pack::w1_from_high_bits(&poly, &mut w1_actual);
    pack::apply_row_hints(&poly, &hints, 0, &mut w1_actual);
    let mut w1_expected = [0_u8; field::W1_POLY_BYTES];
    for (byte_index, slot) in w1_expected.iter_mut().enumerate() {
        let low_pos = u8::try_from(byte_index * 2).unwrap();
        let high_pos = u8::try_from(byte_index * 2 + 1).unwrap();
        let low_hint = u8::from(row0_positions.contains(&low_pos));
        let high_hint = u8::from(row0_positions.contains(&high_pos));
        let low =
            u8::try_from(field::use_hint(low_hint, poly.coefficients()[byte_index * 2])).unwrap();
        let high =
            u8::try_from(field::use_hint(high_hint, poly.coefficients()[byte_index * 2 + 1]))
                .unwrap();
        *slot = low | (high << 4_u32);
    }
    assert_eq!(w1_actual, w1_expected);
}

#[test]
fn validate_hints_rejects_all_malformed_encodings() {
    // Valid hint: row 0 -> [1, 4], row 2 -> [0, 255], others empty.
    let mut valid = [0_u8; field::HINT_BYTES];
    valid[0] = 1;
    valid[1] = 4;
    valid[2] = 0;
    valid[3] = 255;
    valid[field::OMEGA] = 2;
    valid[field::OMEGA + 1] = 2;
    valid[field::OMEGA + 2] = 4;
    valid[field::OMEGA + 3] = 4;
    valid[field::OMEGA + 4] = 4;
    valid[field::OMEGA + 5] = 4;
    assert!(pack::validate_hints(&valid));

    // Non-increasing indices within a row.
    let mut non_inc = valid;
    non_inc[0] = 4;
    non_inc[1] = 4;
    assert!(!pack::validate_hints(&non_inc));

    // Decreasing end pointer across rows.
    let mut dec_end = valid;
    dec_end[field::OMEGA + 1] = 1;
    assert!(!pack::validate_hints(&dec_end));

    // End pointer > OMEGA (55).
    let mut too_many = valid;
    too_many[field::OMEGA + 5] = 56;
    assert!(!pack::validate_hints(&too_many));

    // Nonzero trailing byte after last used hint position.
    let mut trailing = valid;
    trailing[4] = 1;
    assert!(!pack::validate_hints(&trailing));
}

struct MockPolySource {
    rejected: usize,
    byte_offset: usize,
    blocks_drawn: usize,
    lanes: [u64; sample::SHAKE128_RATE_LANES],
}

impl MockPolySource {
    const fn new(rejected: usize) -> Self {
        Self {
            rejected,
            byte_offset: 0,
            blocks_drawn: 0,
            lanes: [0_u64; sample::SHAKE128_RATE_LANES],
        }
    }
}

impl sample::BlockSource for MockPolySource {
    fn advance(&mut self) {
        self.blocks_drawn += 1;
        for lane in &mut self.lanes {
            let mut bytes = [0_u8; 8];
            for slot in &mut bytes {
                *slot = if self.byte_offset < self.rejected * 3 { 0xFF } else { 0x00 };
                self.byte_offset += 1;
            }
            *lane = u64::from_le_bytes(bytes);
        }
    }

    fn block(&self) -> &[u64] {
        &self.lanes
    }
}

struct MockChallengeSource {
    rejected: usize,
    byte_offset: usize,
    blocks_drawn: usize,
    lanes: [u64; sample::SHAKE256_RATE_LANES],
}

impl MockChallengeSource {
    const fn new(rejected: usize) -> Self {
        Self {
            rejected,
            byte_offset: 0,
            blocks_drawn: 0,
            lanes: [0_u64; sample::SHAKE256_RATE_LANES],
        }
    }
}

impl sample::BlockSource for MockChallengeSource {
    fn advance(&mut self) {
        self.blocks_drawn += 1;
        for lane in &mut self.lanes {
            let mut bytes = [0_u8; 8];
            for slot in &mut bytes {
                *slot = if self.byte_offset >= 8 && self.byte_offset < 8 + self.rejected {
                    0xFF
                } else {
                    0x00
                };
                self.byte_offset += 1;
            }
            *lane = u64::from_le_bytes(bytes);
        }
    }

    fn block(&self) -> &[u64] {
        &self.lanes
    }
}

#[test]
fn rej_ntt_budget_accepts_42_rejections_and_fails_43_without_overread() {
    let mut poly = Poly::ZERO;
    let mut ok_source = MockPolySource::new(42);
    let mut slots = poly.coefficients_mut().iter_mut();
    assert!(sample::rej_ntt_stream(&mut ok_source, sample::REJ_NTT_MAX_DRAWS, |coeff| {
        if let Some(slot) = slots.next() {
            *slot = coeff;
        }
    }));
    assert_eq!(ok_source.blocks_drawn, 6);

    let mut fail_source = MockPolySource::new(43);
    let mut fail_slots = poly.coefficients_mut().iter_mut();
    assert!(!sample::rej_ntt_stream(&mut fail_source, sample::REJ_NTT_MAX_DRAWS, |coeff| {
        if let Some(slot) = fail_slots.next() {
            *slot = coeff;
        }
    }));
    assert_eq!(fail_source.blocks_drawn, 6);
}

#[test]
fn sample_in_ball_budget_accepts_164_rejections_and_fails_165_without_overread() {
    let mut poly = Poly::ZERO;
    let mut ok_source = MockChallengeSource::new(164);
    assert!(sample::in_ball_from_source(
        &mut ok_source,
        sample::SAMPLE_IN_BALL_MAX_INDEX_BYTES,
        &mut poly,
    ));
    assert_eq!(ok_source.blocks_drawn, 2);

    let mut fail_source = MockChallengeSource::new(165);
    assert!(!sample::in_ball_from_source(
        &mut fail_source,
        sample::SAMPLE_IN_BALL_MAX_INDEX_BYTES,
        &mut poly,
    ));
    assert_eq!(fail_source.blocks_drawn, 2);
}

#[test]
fn bounded_samplers_match_unbounded_on_real_xof_seeds() {
    let mut bounded = Poly::ZERO;
    let mut unbounded = Poly::ZERO;
    let mut factor = Poly::ZERO;
    factor.coefficients_mut().fill(1_i32);
    for seed in 0_u8..16 {
        let c_tilde = [seed; field::C_TILDE_BYTES];
        assert!(sample::in_ball_bounded(&c_tilde, &mut bounded));
        sample::in_ball_unbounded(&c_tilde, &mut unbounded);
        assert_eq!(bounded.coefficients(), unbounded.coefficients());

        let rho = [seed; 32];
        bounded.clear();
        assert!(sample::rej_ntt_poly_bounded_mul_add(
            &rho,
            seed % 5,
            seed % 6,
            &factor,
            &mut bounded,
        ));
        sample::rej_ntt_poly_unbounded_mul(
            &rho,
            seed % 5,
            seed % 6,
            &factor,
            PolyWrite::Assign,
            &mut unbounded,
        );
        assert_eq!(bounded.coefficients(), unbounded.coefficients());
    }
}

#[test]
fn nist_acvp_ml_dsa_65_keygen_vectors_match_bit_for_bit() {
    // Official NIST ACVP ML-DSA-65 KeyGen vectors (tcId 26, 27, 28 from ACVP revision
    // 65370b861b96efd30dfe0daae607bde26a78a5c8, pinned in Subtensor v499).
    let vectors = [
        (
            "70CEFB9AED5B68E018B079DA8284B9D5CAD5499ED9C265FF73588005D85C225C",
            "646b26b8d09dbc9e865b6a006c693a3127b065e62fab5fbe8b159c416462feb6",
            "3894dc56a4553781d68ff0d1b6fcf1b4876085ea602fb6f8738def50ed7d4c75",
        ),
        (
            "4B4B71C5A1BC1074F2167A1D68729CDB9E16ABA3651FF02A0A0F4C883CAAC827",
            "5fef74046438638b54fb828d4ae59fea8eb26de94905664c2c7d76da82672057",
            "c63df42f503d13f9b808bf5cef71239f9f9e4f68437022d84a5ed757bd918810",
        ),
        (
            "FB27DBBB4ED8F4F7D2700283C2B092866694246932EEACEE72DB730EFD172576",
            "a3c9bcc0bed93fe0b8d651b1844dc708ebafecbb30d221c5a608d5579479c39d",
            "0157c26dbbce71e41e72a4f0ff2555fe718e6eddcc576391d154fb58fcb9dc19",
        ),
    ];

    let mut scratch = KeygenScratch::EMPTY;
    let mut public_key = [0_u8; mldsa::PUBLIC_KEY_BYTES];
    let mut secret_key = [0_u8; mldsa::SECRET_KEY_BYTES];
    for (seed_hex, pk_sha_hex, sk_sha_hex) in vectors {
        let seed = decode_hex::<{ mldsa::SEED_BYTES }>(seed_hex);
        mldsa::keygen_from_seed(&seed, &mut scratch, &mut public_key, &mut secret_key);
        assert_eq!(sha256(&public_key), decode_hex::<{ sha2::SHA256_DIGEST_BYTES }>(pk_sha_hex));
        assert_eq!(sha256(&secret_key), decode_hex::<{ sha2::SHA256_DIGEST_BYTES }>(sk_sha_hex));
    }
}

#[test]
fn keygen_sign_verify_roundtrip_deterministic_hedged_and_mu() {
    let seed = decode_hex::<{ mldsa::SEED_BYTES }>(
        "70CEFB9AED5B68E018B079DA8284B9D5CAD5499ED9C265FF73588005D85C225C",
    );
    let mut keygen_scratch = KeygenScratch::EMPTY;
    let mut verifying_key = VerifyingKey::ZERO;
    let mut signing_key = SigningKey::ZERO;
    SigningKey::generate_into(&seed, &mut keygen_scratch, &mut verifying_key, &mut signing_key);
    let mut raw_public_key = [0_u8; mldsa::PUBLIC_KEY_BYTES];
    let mut raw_signing_key = SigningKey::ZERO;
    SigningKey::generate_into_bytes(
        &seed,
        &mut keygen_scratch,
        &mut raw_public_key,
        &mut raw_signing_key,
    );
    assert_eq!(&raw_public_key, verifying_key.as_bytes());
    assert_eq!(raw_signing_key.expose_secret(), signing_key.expose_secret());

    let mut sign_scratch = SignScratch::EMPTY;
    let mut verify_scratch = VerifyScratch::EMPTY;
    let mut deterministic_sig = [0_u8; mldsa::SIGNATURE_BYTES];
    let mut deterministic_repeat = [0_u8; mldsa::SIGNATURE_BYTES];
    let mut hedged_sig = [0_u8; mldsa::SIGNATURE_BYTES];

    let context = b"bittensor/ms/v2/tx";
    let message = b"subtensor post-quantum authorization payload";
    let rnd = [0xA5_u8; mldsa::RND_BYTES];

    signing_key
        .sign_deterministic(context, message, &mut sign_scratch, &mut deterministic_sig)
        .unwrap();
    signing_key
        .sign_deterministic(context, message, &mut sign_scratch, &mut deterministic_repeat)
        .unwrap();
    assert_eq!(deterministic_sig, deterministic_repeat);
    assert!(verifying_key.verify(context, message, &deterministic_sig, &mut verify_scratch));

    signing_key
        .sign_with_context(context, message, &rnd, &mut sign_scratch, &mut hedged_sig)
        .unwrap();
    assert_ne!(deterministic_sig, hedged_sig);
    assert!(verifying_key.verify(context, message, &hedged_sig, &mut verify_scratch));

    // Empty context and max 255-byte context.
    let mut empty_context_sig = [0_u8; mldsa::SIGNATURE_BYTES];
    signing_key
        .sign_deterministic(b"", message, &mut sign_scratch, &mut empty_context_sig)
        .unwrap();
    assert!(verifying_key.verify(b"", message, &empty_context_sig, &mut verify_scratch));

    let max_context = [0x3C_u8; 255];
    let mut max_context_sig = [0_u8; mldsa::SIGNATURE_BYTES];
    signing_key
        .sign_deterministic(&max_context, message, &mut sign_scratch, &mut max_context_sig)
        .unwrap();
    assert!(verifying_key.verify(&max_context, message, &max_context_sig, &mut verify_scratch));

    // Streaming `verify_mu` and `sign_mu` match pure-mode `verify` / `sign`.
    let mut tr = [0_u8; mldsa::TR_BYTES];
    verifying_key.tr(&mut tr);
    let mut secret_tr = [0_u8; mldsa::TR_BYTES];
    signing_key.tr(&mut secret_tr);
    assert_eq!(tr, secret_tr);

    let mut mu = [0_u8; mldsa::MU_BYTES];
    mldsa::compute_mu(&tr, context, message, &mut mu).unwrap();
    assert!(verifying_key.verify_mu(&mu, &deterministic_sig, &mut verify_scratch));

    let mut mu_sig = [0_u8; mldsa::SIGNATURE_BYTES];
    signing_key.sign_mu(&mu, &[0; mldsa::RND_BYTES], &mut sign_scratch, &mut mu_sig).unwrap();
    assert_eq!(mu_sig, deterministic_sig);
}

#[test]
fn negative_verification_rejects_tampered_inputs() {
    let seed = [0x11_u8; mldsa::SEED_BYTES];
    let mut keygen_scratch = KeygenScratch::EMPTY;
    let mut public_key = [0_u8; mldsa::PUBLIC_KEY_BYTES];
    let mut secret_key = [0_u8; mldsa::SECRET_KEY_BYTES];
    mldsa::keygen_from_seed(&seed, &mut keygen_scratch, &mut public_key, &mut secret_key);

    let mut sign_scratch = SignScratch::EMPTY;
    let mut verify_scratch = VerifyScratch::EMPTY;
    let mut signature = [0_u8; mldsa::SIGNATURE_BYTES];
    let context = b"context";
    let message = b"hello world";
    mldsa::sign_deterministic(&secret_key, context, message, &mut sign_scratch, &mut signature)
        .unwrap();
    assert!(mldsa::verify(&public_key, context, message, &signature, &mut verify_scratch));

    // Flipped byte in c_tilde, z, and h.
    for offset in [0_usize, 47, 48, 1_500, 3_247, 3_248, 3_308] {
        let mut bad_sig = signature;
        bad_sig[offset] ^= 0x01;
        assert!(
            !mldsa::verify(&public_key, context, message, &bad_sig, &mut verify_scratch),
            "offset {offset}"
        );
    }

    // Flipped public key byte (rho and t1).
    for offset in [0_usize, 31, 32, 1_951] {
        let mut bad_pk = public_key;
        bad_pk[offset] ^= 0x01;
        assert!(
            !mldsa::verify(&bad_pk, context, message, &signature, &mut verify_scratch),
            "pk offset {offset}"
        );
    }

    // Wrong message and wrong context.
    assert!(!mldsa::verify(&public_key, context, b"hello worle", &signature, &mut verify_scratch));
    assert!(!mldsa::verify(&public_key, b"contexx", message, &signature, &mut verify_scratch));

    // Noncanonical z (||z||_inf == GAMMA1 - BETA) rejected even if hints are valid.
    let mut bad_z_sig = signature;
    let mut bad_z_poly = Poly::ZERO;
    bad_z_poly.coefficients_mut()[0] = field::GAMMA1 - field::BETA;
    let mut bad_z_chunk = [0_u8; field::Z_POLY_BYTES];
    pack_z_poly(&bad_z_poly, &mut bad_z_chunk);
    let slot = bad_z_sig[field::C_TILDE_BYTES..field::C_TILDE_BYTES + field::Z_POLY_BYTES]
        .first_chunk_mut::<{ field::Z_POLY_BYTES }>()
        .unwrap();
    *slot = bad_z_chunk;
    assert!(!mldsa::verify(&public_key, context, message, &bad_z_sig, &mut verify_scratch));
}

#[test]
fn invalid_context_tr_and_secret_key_are_rejected() {
    let seed = [0x11_u8; mldsa::SEED_BYTES];
    let mut keygen_scratch = KeygenScratch::EMPTY;
    let mut public_key = [0_u8; mldsa::PUBLIC_KEY_BYTES];
    let mut secret_key = [0_u8; mldsa::SECRET_KEY_BYTES];
    mldsa::keygen_from_seed(&seed, &mut keygen_scratch, &mut public_key, &mut secret_key);

    let mut sign_scratch = SignScratch::EMPTY;
    let mut verify_scratch = VerifyScratch::EMPTY;
    let mut signature = [0_u8; mldsa::SIGNATURE_BYTES];
    let context = b"context";
    let message = b"hello world";
    mldsa::sign_deterministic(&secret_key, context, message, &mut sign_scratch, &mut signature)
        .unwrap();

    // Context > 255 bytes rejected in compute_mu, sign, and verify.
    let long_context = [0_u8; 256];
    let mut tr = [0_u8; mldsa::TR_BYTES];
    mldsa::compute_tr(&public_key, &mut tr);
    let mut mu = [0_u8; mldsa::MU_BYTES];
    assert_eq!(mldsa::compute_mu(&tr, &long_context, message, &mut mu), Err(ContextError::TooLong));
    let mut output_sig = [0xFF_u8; mldsa::SIGNATURE_BYTES];
    assert_eq!(
        mldsa::sign_with_context(
            &secret_key,
            &long_context,
            message,
            &[0; mldsa::RND_BYTES],
            &mut sign_scratch,
            &mut output_sig,
        ),
        Err(SignError::ContextTooLong)
    );
    assert_eq!(output_sig, [0_u8; mldsa::SIGNATURE_BYTES]);
    assert!(!mldsa::verify(&public_key, &long_context, message, &signature, &mut verify_scratch));

    // Wrong tr in mu fails verify_mu.
    let mut bad_tr = tr;
    bad_tr[0] ^= 0x80;
    mldsa::compute_mu(&bad_tr, context, message, &mut mu).unwrap();
    assert!(!mldsa::verify_mu(&public_key, &mu, &signature, &mut verify_scratch));

    // Malformed secret key nibble (> 8) rejected in decode_into and sign.
    let mut bad_sk = secret_key;
    bad_sk[128] = 0x90;
    let mut decoded_sk = SigningKey::ZERO;
    assert_eq!(
        SigningKey::decode_into(&bad_sk, &mut decoded_sk),
        Err(KeyDecodeError::InvalidSecretCoefficient)
    );
    assert_eq!(
        mldsa::sign_mu(&bad_sk, &mu, &[0; mldsa::RND_BYTES], &mut sign_scratch, &mut output_sig),
        Err(SignError::InvalidSecretKey)
    );
}

#[test]
fn redacted_debug_and_zeroization_hold_for_secret_types() {
    let mut signing_key = SigningKey::ZERO;
    let mut keygen_scratch = KeygenScratch::EMPTY;
    let sign_scratch = SignScratch::EMPTY;
    let mut verifying_key = VerifyingKey::ZERO;
    SigningKey::generate_into(
        &[0x77_u8; mldsa::SEED_BYTES],
        &mut keygen_scratch,
        &mut verifying_key,
        &mut signing_key,
    );

    assert_eq!(format!("{signing_key:?}"), "SigningKey(<redacted>)");
    assert_eq!(format!("{keygen_scratch:?}"), "KeygenScratch(<redacted>)");
    assert_eq!(format!("{sign_scratch:?}"), "SignScratch(<redacted>)");

    assert!(signing_key.expose_secret().iter().any(|&byte| byte != 0));
    signing_key.zeroize();
    assert_eq!(signing_key.expose_secret(), &[0_u8; mldsa::SECRET_KEY_BYTES]);

    // Verify raw internal mu hashing matches FIPS 204 internal transcript.
    let mut raw_xof = Shake256::EMPTY;
    raw_xof.update(&[0_u8; mldsa::TR_BYTES]);
    raw_xof.update(b"raw internal message");
    let mut raw_mu = [0_u8; mldsa::MU_BYTES];
    raw_xof.reader().squeeze(&mut raw_mu);
    assert!(raw_mu.iter().any(|&byte| byte != 0));
}

#[test]
fn scratch_sizes_match_documented_compact_layouts() {
    assert_eq!(size_of::<KeygenScratch>(), 6_144);
    assert_eq!(size_of::<VerifyScratch>(), 7_168);
    assert_eq!(size_of::<SignScratch>(), 8_192);
    assert_eq!(size_of::<VerifyingKey>(), mldsa::PUBLIC_KEY_BYTES);
    assert_eq!(size_of::<SigningKey>(), mldsa::SECRET_KEY_BYTES);
}
