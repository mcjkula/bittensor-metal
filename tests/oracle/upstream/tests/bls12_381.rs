//! `bittensor_timelock::bls12_381` against zkcrypto `bls12_381` 0.8.0 (0.9.2 is in the registry but younger
//! than the workspace's minimum publish age), on edge values and on drawn inputs.
//!
//! zkcrypto keeps its base field and extension tower private, so Fp is compared through the
//! coordinates of G1 and G2 points and Fp12 through the elements of Gt. Its `Debug` of a Gt
//! element prints the twelve coordinates in Fp, big-endian hex, in the order c0.c0.c0, c0.c0.c1,
//! c0.c1.c0, ..., c1.c2.c1: the order of the arkworks encoding, for the same tower
//! Fp6 = Fp2[v] / (v^3 - (u + 1)) and Fp12 = Fp6[w] / (w^2 - v). The hash to G1 is compared with
//! `ExpandMsgXmd` over the SHA-256 of sha2 0.9.9, the digest generation zkcrypto 0.8.0 takes.

use bls12_381::hash_to_curve::{ExpandMsgXmd, HashToCurve};
use bls12_381::{G1Affine, G1Projective, G2Affine, G2Projective, Gt, Scalar};
use sha2_0_9::Sha256;
use testing::SplitMix64;
use bittensor_timelock::bls12_381::field::{FP_BYTES, FR_BYTES, Fp, Fr, InverseError};
use bittensor_timelock::bls12_381::fp2::Fp2;
use bittensor_timelock::bls12_381::fp6::Fp6;
use bittensor_timelock::bls12_381::fp12::{self, Fp12};
use bittensor_timelock::bls12_381::group::{g1, g2};
use bittensor_timelock::bls12_381::hash_to_g1;
use bittensor_timelock::bls12_381::jacobian::{CanonicalScalar, ScalarScratch};
use bittensor_timelock::bls12_381::pairing::{self, SecretScratch};

/// The seed of the drawn inputs; a disagreement replays from it.
const SEED: u64 = 0xB15_1238_1000_0001;
const SCALAR_DRAWS: usize = 10_000;
const G1_DRAWS: usize = 128;
const G2_DRAWS: usize = 48;
const DECODE_DRAWS: usize = 500;
const PAIRING_DRAWS: usize = 8;
const HASH_DRAWS: usize = 64;

/// The `expand_message_xmd` of upstream with SHA-256.
type Xmd = ExpandMsgXmd<Sha256>;

/// The domain separation tag of the G1 test vectors of RFC 9380.
const RFC_DST: &[u8; 50] = b"QUUX-V01-CS02-with-BLS12381G1_XMD:SHA-256_SSWU_RO_";

/// The domain separation tag of drand quicknet signatures.
const QUICKNET_DST: &[u8; 43] = b"BLS_SIG_BLS12381G1_XMD:SHA-256_SSWU_RO_NUL_";

fn draw_bytes<const N: usize>(random: &mut SplitMix64) -> [u8; N] {
    let mut bytes = [0_u8; N];
    for chunk in bytes.chunks_mut(8) {
        let word = random.draw().to_le_bytes();
        chunk.copy_from_slice(&word[..chunk.len()]);
    }
    bytes
}

/// A drawn scalar, as upstream's and as the canonical little-endian bytes the timelock crate
/// multiplies by.
fn draw_scalar(random: &mut SplitMix64) -> (Scalar, [u8; FR_BYTES]) {
    let scalar = Scalar::from_bytes_wide(&draw_bytes(random));
    (scalar, scalar.to_bytes())
}

/// The scalars at the edges: zero, one, two, r - 2 and r - 1.
fn edge_scalars() -> Vec<Scalar> {
    vec![Scalar::zero(), Scalar::one(), Scalar::from(2), -Scalar::from(2), -Scalar::one()]
}

/// The timelock crate's element of Fr of upstream's scalar.
fn fr(scalar: &Scalar) -> Fr {
    Fr::decode(&scalar.to_bytes()).unwrap()
}

/// The element of Fp of the big-endian `bytes`.
fn fp(bytes: &[u8]) -> Fp {
    Fp::decode(bytes).unwrap()
}

/// The timelock crate's affine G1 point of upstream's point.
fn g1_point(point: &G1Affine) -> g1::Point {
    if bool::from(point.is_identity()) {
        return g1::Point { x: Fp::ZERO, y: Fp::ZERO, infinity: true };
    }
    let bytes = point.to_uncompressed();
    g1::Point { x: fp(&bytes[..48]), y: fp(&bytes[48..]), infinity: false }
}

/// The timelock crate's affine G2 point of upstream's point.
fn g2_point(point: &G2Affine) -> g2::Point {
    if bool::from(point.is_identity()) {
        return g2::Point { x: Fp2::ZERO, y: Fp2::ZERO, infinity: true };
    }
    let bytes = point.to_uncompressed();
    g2::Point {
        x: Fp2 { c0: fp(&bytes[48..96]), c1: fp(&bytes[..48]) },
        y: Fp2 { c0: fp(&bytes[144..]), c1: fp(&bytes[96..144]) },
        infinity: false,
    }
}

/// The timelock crate's element of Fp12 of upstream's element of Gt, read from its `Debug`.
fn fp12_of(value: &Gt) -> Fp12 {
    let text = format!("{value:?}");
    let coordinates: Vec<Fp> = text
        .split("0x")
        .skip(1)
        .map(|hex| {
            let digits = &hex[..2 * FP_BYTES];
            let bytes: Vec<u8> = (0..FP_BYTES)
                .map(|index| u8::from_str_radix(&digits[2 * index..2 * index + 2], 16).unwrap())
                .collect();
            fp(&bytes)
        })
        .collect();
    assert_eq!(coordinates.len(), 12, "{text}");
    let fp2 = |index: usize| Fp2 { c0: coordinates[2 * index], c1: coordinates[2 * index + 1] };
    Fp12 {
        c0: Fp6 { c0: fp2(0), c1: fp2(1), c2: fp2(2) },
        c1: Fp6 { c0: fp2(3), c1: fp2(4), c2: fp2(5) },
    }
}

/// A drawn encoding of 48 bytes, by the kind `draw % 5`: a point of the subgroup, the same with
/// its sort flag flipped, an infinity flag with a drawn or a zero payload, or a drawn x.
fn draw_g1_encoding(random: &mut SplitMix64, draw: usize) -> [u8; 48] {
    let point = G1Affine::from(G1Projective::generator() * draw_scalar(random).0);
    let mut bytes: [u8; 48] = draw_bytes(random);
    match draw % 5 {
        0 => bytes = point.to_compressed(),
        1 => {
            bytes = point.to_compressed();
            bytes[0] ^= 0x20;
        }
        2 => bytes[0] = 0xC0 | (bytes[0] & 0x3F),
        3 => {
            bytes =
                std::array::from_fn(|index| if index == 0 { 0xC0 | (bytes[0] & 0x20) } else { 0 })
        }
        _ => bytes[0] = 0x80 | (bytes[0] & 0x3F),
    }
    bytes
}

/// A drawn encoding of 96 bytes, by the kinds of [`draw_g1_encoding`].
fn draw_g2_encoding(random: &mut SplitMix64, draw: usize) -> [u8; 96] {
    let point = G2Affine::from(G2Projective::generator() * draw_scalar(random).0);
    let mut bytes: [u8; 96] = draw_bytes(random);
    bytes[48] &= 0x1F;
    match draw % 5 {
        0 => bytes = point.to_compressed(),
        1 => {
            bytes = point.to_compressed();
            bytes[0] ^= 0x20;
        }
        2 => bytes[0] = 0xC0 | (bytes[0] & 0x3F),
        3 => {
            bytes =
                std::array::from_fn(|index| if index == 0 { 0xC0 | (bytes[0] & 0x20) } else { 0 })
        }
        _ => bytes[0] = 0x80 | (bytes[0] & 0x3F),
    }
    bytes
}

/// The timelock crate's e(p, q).
fn pair(p: &g1::Point, q: &g2::Point) -> Fp12 {
    let mut scratch = SecretScratch::ZERO;
    pairing::pair_secret(p, q, &mut scratch).unwrap();
    *scratch.value()
}

/// The 12 coordinates of `value`, big-endian, for a readable failure.
fn hex(value: &Fp12) -> Vec<String> {
    [value.c0, value.c1]
        .iter()
        .flat_map(|fp6| [fp6.c0, fp6.c1, fp6.c2])
        .flat_map(|fp2| [fp2.c0, fp2.c1])
        .map(|coordinate| coordinate.encode().iter().map(|byte| format!("{byte:02x}")).collect())
        .collect()
}

#[test]
fn fr_arithmetic_agrees_with_upstream_on_drawn_and_edge_scalars() {
    let mut random = SplitMix64::new(SEED);
    let mut scalars = edge_scalars();
    scalars.extend((0..SCALAR_DRAWS).map(|_| draw_scalar(&mut random).0));
    for pair in scalars.windows(2) {
        let (left, right) = (pair[0], pair[1]);
        let (ours_left, ours_right) = (fr(&left), fr(&right));
        assert_eq!(ours_left.add(&ours_right).encode(), (left + right).to_bytes());
        assert_eq!(ours_left.sub(&ours_right).encode(), (left - right).to_bytes());
        assert_eq!(ours_left.mul(&ours_right).encode(), (left * right).to_bytes());
        assert_eq!(ours_left.neg().encode(), (-left).to_bytes());
        let inverse = Option::<Scalar>::from(left.invert()).map(|inverse| inverse.to_bytes());
        assert_eq!(ours_left.inverse().map(|inverse| inverse.encode()).ok(), inverse);
        if inverse.is_none() {
            assert_eq!(ours_left.inverse().unwrap_err(), InverseError::NotInvertible);
        }
    }
}

#[test]
fn fr_decoding_accepts_exactly_what_upstream_accepts() {
    let mut random = SplitMix64::new(SEED ^ 1);
    for _ in 0..SCALAR_DRAWS {
        let mut bytes: [u8; FR_BYTES] = draw_bytes(&mut random);
        bytes[31] &= 0x7F;
        let theirs = Option::<Scalar>::from(Scalar::from_bytes(&bytes)).map(|s| s.to_bytes());
        assert_eq!(Fr::decode(&bytes).ok().map(|value| value.encode()), theirs, "{bytes:02x?}");
    }
}

#[test]
fn fr_wide_reduction_agrees_with_upstream_at_every_length() {
    let mut random = SplitMix64::new(SEED ^ 2);
    for length in 0..=64 {
        for _ in 0..16 {
            let drawn: [u8; 64] = draw_bytes(&mut random);
            let big_endian = &drawn[..length];
            let mut little_endian = [0_u8; 64];
            for (slot, byte) in little_endian.iter_mut().zip(big_endian.iter().rev()) {
                *slot = *byte;
            }
            let theirs = Scalar::from_bytes_wide(&little_endian).to_bytes();
            let ours = Fr::reduce_be(big_endian).unwrap().encode();
            assert_eq!(ours, theirs, "length {length}: {big_endian:02x?}");
        }
    }
}

#[test]
fn g1_multiplication_and_encoding_agree_with_upstream() {
    let mut random = SplitMix64::new(SEED ^ 3);
    let generator = g1::Projective::from_affine(&g1_point(&G1Affine::generator()));
    let mut scalars = edge_scalars();
    scalars.extend((0..G1_DRAWS).map(|_| draw_scalar(&mut random).0));
    for scalar in scalars {
        let theirs = G1Affine::from(G1Projective::generator() * scalar);
        let ours = generator.mul_scalar(&scalar.to_bytes()).affine();
        assert!(ours.eql(&g1_point(&theirs)), "{scalar:?}");
        let decoded = g1::decode_compressed(&theirs.to_compressed()).unwrap();
        assert!(decoded.point().eql(&ours), "{scalar:?}");
    }
}

#[test]
fn g1_addition_and_doubling_agree_with_upstream() {
    let mut random = SplitMix64::new(SEED ^ 4);
    for _ in 0..G1_DRAWS {
        let left = G1Projective::generator() * draw_scalar(&mut random).0;
        let right = G1Projective::generator() * draw_scalar(&mut random).0;
        let ours_left = g1::Projective::from_affine(&g1_point(&G1Affine::from(left)));
        let ours_right = g1::Projective::from_affine(&g1_point(&G1Affine::from(right)));
        let sum = ours_left.add(&ours_right).affine();
        assert!(sum.eql(&g1_point(&G1Affine::from(left + right))));
        let doubled = ours_left.double().affine();
        assert!(doubled.eql(&g1_point(&G1Affine::from(left.double()))));
    }
}

#[test]
fn g1_decoding_accepts_exactly_what_upstream_accepts() {
    let mut random = SplitMix64::new(SEED ^ 5);
    for draw in 0..DECODE_DRAWS {
        let bytes = draw_g1_encoding(&mut random, draw);
        let theirs = Option::<G1Affine>::from(G1Affine::from_compressed(&bytes));
        let ours = g1::decode_compressed(&bytes);
        assert_eq!(ours.is_ok(), theirs.is_some(), "{bytes:02x?}");
        if let (Ok(ours), Some(theirs)) = (ours, theirs) {
            assert!(ours.point().eql(&g1_point(&theirs)), "{bytes:02x?}");
        }
    }
}

#[test]
fn g2_multiplication_and_encoding_agree_with_upstream() {
    let mut random = SplitMix64::new(SEED ^ 6);
    let generator = g2::Projective::from_affine(&g2::GENERATOR);
    assert!(g2::GENERATOR.eql(&g2_point(&G2Affine::generator())));
    let mut scalars = edge_scalars();
    scalars.extend((0..G2_DRAWS).map(|_| draw_scalar(&mut random).0));
    for scalar in scalars {
        let theirs = G2Affine::from(G2Projective::generator() * scalar);
        let ours = generator.mul_scalar(&scalar.to_bytes()).affine();
        assert!(ours.eql(&g2_point(&theirs)), "{scalar:?}");
        assert_eq!(g2::encode_compressed(&ours), theirs.to_compressed(), "{scalar:?}");
        let decoded = g2::decode_compressed(&theirs.to_compressed()).unwrap();
        assert!(decoded.point().eql(&ours), "{scalar:?}");
    }
}

#[test]
fn secret_g2_multiplications_agree_with_upstream() {
    let mut random = SplitMix64::new(SEED ^ 7);
    let mut scalars = edge_scalars();
    scalars.extend((0..G2_DRAWS).map(|_| draw_scalar(&mut random).0));
    let mut scratch = ScalarScratch::ZERO;
    for scalar in scalars {
        let expected = g2_point(&G2Affine::from(G2Projective::generator() * scalar));
        let mut canonical = CanonicalScalar::ZERO;
        canonical.encode_from(&fr(&scalar));
        let mut endomorphism = g2::Projective::INFINITY;
        g2::mul_scalar_projective_secret(
            &g2::SubgroupPoint::GENERATOR,
            &canonical,
            &mut scratch,
            &mut endomorphism,
        )
        .unwrap();
        assert!(endomorphism.affine().eql(&expected), "{scalar:?}");
        let mut comb = g2::Projective::INFINITY;
        g2::Projective::mul_scalar_projective_comb_secret(
            &g2::GENERATOR_COMB,
            &canonical,
            &mut scratch,
            &mut comb,
        );
        let mut affine = g2::Point { x: Fp2::ZERO, y: Fp2::ZERO, infinity: false };
        g2::Projective::to_affine_secret(&comb, &mut scratch, &mut affine).unwrap();
        assert!(affine.eql(&expected), "{scalar:?}");
    }
}

#[test]
fn g2_decoding_accepts_exactly_what_upstream_accepts() {
    let mut random = SplitMix64::new(SEED ^ 8);
    for draw in 0..DECODE_DRAWS {
        let bytes = draw_g2_encoding(&mut random, draw);
        let theirs = Option::<G2Affine>::from(G2Affine::from_compressed(&bytes));
        let ours = g2::decode_compressed(&bytes);
        assert_eq!(ours.is_ok(), theirs.is_some(), "{bytes:02x?}");
        if let (Ok(ours), Some(theirs)) = (ours, theirs) {
            assert!(ours.point().eql(&g2_point(&theirs)), "{bytes:02x?}");
        }
    }
}

#[test]
fn g2_decoding_of_subgroup_points_agrees_with_upstream() {
    let mut random = SplitMix64::new(SEED ^ 9);
    for _ in 0..G2_DRAWS {
        let theirs = G2Affine::from(G2Projective::generator() * draw_scalar(&mut random).0);
        let mut compressed = theirs.to_compressed();
        let ours = g2::decode_compressed(&compressed).unwrap();
        assert!(ours.point().eql(&g2_point(&theirs)));
        compressed[0] ^= 0x20;
        let flipped = g2::decode_compressed(&compressed).unwrap();
        assert!(flipped.point().eql(&g2_point(&-theirs)));
    }
}

#[test]
fn the_pairing_agrees_with_upstream() {
    let mut random = SplitMix64::new(SEED ^ 10);
    let mut cases = vec![(Scalar::one(), Scalar::one()), (Scalar::zero(), Scalar::one())];
    cases.extend(
        (0..PAIRING_DRAWS).map(|_| (draw_scalar(&mut random).0, draw_scalar(&mut random).0)),
    );
    for (left, right) in cases {
        let p = G1Affine::from(G1Projective::generator() * left);
        let q = G2Affine::from(G2Projective::generator() * right);
        let theirs = fp12_of(&bls12_381::pairing(&p, &q));
        let ours = pair(&g1_point(&p), &g2_point(&q));
        assert_eq!(hex(&ours), hex(&theirs), "{left:?} {right:?}");
    }
}

#[test]
fn fp12_products_agree_with_the_group_law_of_upstream_gt() {
    let mut random = SplitMix64::new(SEED ^ 11);
    let base = bls12_381::pairing(&G1Affine::generator(), &G2Affine::generator());
    let mut scratch = fp12::SecretScratch::ZERO;
    for _ in 0..PAIRING_DRAWS {
        let left = base * draw_scalar(&mut random).0;
        let right = base * draw_scalar(&mut random).0;
        let mut product = fp12_of(&left);
        product.mul_assign(&fp12_of(&right), &mut scratch);
        assert_eq!(hex(&product), hex(&fp12_of(&(left + right))));
        let mut square = Fp12::ZERO;
        Fp12::square_into(&fp12_of(&left), &mut scratch, &mut square);
        assert_eq!(hex(&square), hex(&fp12_of(&left.double())));
        let mut conjugate = fp12_of(&left);
        conjugate.conjugate_assign();
        assert_eq!(hex(&conjugate), hex(&fp12_of(&-left)));
    }
}

#[test]
fn the_hash_to_g1_agrees_with_upstream() {
    let mut random = SplitMix64::new(SEED ^ 12);
    for draw in 0..HASH_DRAWS {
        let length = usize::try_from(random.draw() % 200).unwrap();
        let message: Vec<u8> = (0..length).map(|_| random.draw().to_le_bytes()[0]).collect();
        let (ours, theirs) = if draw % 2 == 0 {
            let theirs = <G1Projective as HashToCurve<Xmd>>::hash_to_curve(&message, RFC_DST);
            (hash_to_g1::hash(&message, RFC_DST), theirs)
        } else {
            let theirs = <G1Projective as HashToCurve<Xmd>>::hash_to_curve(&message, QUICKNET_DST);
            (hash_to_g1::hash(&message, QUICKNET_DST), theirs)
        };
        assert!(ours.point().eql(&g1_point(&G1Affine::from(theirs))), "{message:02x?}");
    }
}
