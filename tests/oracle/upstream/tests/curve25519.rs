//! `bittensor_crypto::curve25519` against `curve25519-dalek` 4.1.3: scalar reduction,
//! validation and arithmetic, Edwards decoding, encoding, group operations
//! and the three multiplications, and ristretto255 decoding, encoding and
//! fixed-base multiplication, on edge values and on drawn inputs.

use bittensor_crypto::curve25519::edwards::Edwards25519;
use bittensor_crypto::curve25519::ristretto::Ristretto255;
use bittensor_crypto::curve25519::scalar::CanonicalScalar;
use curve25519_dalek::edwards::{CompressedEdwardsY, EdwardsPoint};
use curve25519_dalek::ristretto::{CompressedRistretto, RistrettoPoint};
use curve25519_dalek::scalar::{Scalar, clamp_integer};
use curve25519_dalek::traits::{Identity, IsIdentity, VartimeMultiscalarMul};
use testing::SplitMix64;

/// The seed of the drawn inputs; a disagreement replays from it.
const SEED: u64 = 0xC0FF_EE25_5190_0001;
const SCALAR_DRAWS: usize = 20_000;
const POINT_DRAWS: usize = 1_000;

/// The group order L, little-endian.
const ORDER: [u8; 32] = [
    0xED, 0xD3, 0xF5, 0x5C, 0x1A, 0x63, 0x12, 0x58, 0xD6, 0x9C, 0xF7, 0xA2, 0xDE, 0xF9, 0xDE, 0x14,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10,
];

/// The field prime p = 2^255 - 19, little-endian.
const PRIME: [u8; 32] = [
    0xED, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x7F,
];

fn draw_bytes<const N: usize>(random: &mut SplitMix64) -> [u8; N] {
    let mut bytes = [0_u8; N];
    for chunk in bytes.chunks_mut(8) {
        let word = random.draw().to_le_bytes();
        chunk.copy_from_slice(&word[..chunk.len()]);
    }
    bytes
}

/// `value` plus `delta`, little-endian, modulo 2^256.
fn offset(value: [u8; 32], delta: i8) -> [u8; 32] {
    let mut out = value;
    let mut carry = i16::from(delta);
    for byte in &mut out {
        let sum = i16::from(*byte) + carry;
        *byte = sum.rem_euclid(256) as u8;
        carry = sum.div_euclid(256);
    }
    out
}

/// Edge 256-bit values: zero, small values, the neighbours of L, 2^252,
/// p, 2^255 and the largest value.
fn edge_values() -> Vec<[u8; 32]> {
    let mut values = Vec::new();
    for small in [0_u8, 1, 2, 7, 8, 15, 16, 255] {
        let mut bytes = [0_u8; 32];
        bytes[0] = small;
        values.push(bytes);
    }
    for delta in [-2_i8, -1, 0, 1, 2] {
        values.push(offset(ORDER, delta));
        values.push(offset(PRIME, delta));
    }
    let mut two_252 = [0_u8; 32];
    two_252[31] = 0x10;
    let mut two_255 = [0_u8; 32];
    two_255[31] = 0x80;
    let mut two_253 = [0_u8; 32];
    two_253[31] = 0x20;
    for value in [two_252, two_253, two_255] {
        values.push(offset(value, -1));
        values.push(value);
        values.push(offset(value, 1));
    }
    values.push([0xFF; 32]);
    let mut clamped_max = [0xFF_u8; 32];
    clamped_max[31] = 0x7F;
    values.push(clamped_max);
    values
}

fn upstream_canonical(bytes: &[u8; 32]) -> Option<Scalar> {
    Option::from(Scalar::from_canonical_bytes(*bytes))
}

fn scalars_agree(left: [u8; 32], right: [u8; 32], addend: [u8; 32]) {
    let ours = CanonicalScalar::decode(&left).map(|scalar| *scalar.expose_secret());
    let theirs = upstream_canonical(&left).map(|scalar| scalar.to_bytes());
    assert_eq!(ours, theirs, "decode {left:02x?}");

    let reduced_left = Scalar::from_bytes_mod_order(left);
    let reduced_right = Scalar::from_bytes_mod_order(right);
    let reduced_addend = Scalar::from_bytes_mod_order(addend);
    assert_eq!(
        *CanonicalScalar::add(&left, &right).expose_secret(),
        (reduced_left + reduced_right).to_bytes(),
        "add {left:02x?} {right:02x?}"
    );
    assert_eq!(
        *CanonicalScalar::mul_add(&left, &right, &addend).expose_secret(),
        (reduced_left * reduced_right + reduced_addend).to_bytes(),
        "mul_add {left:02x?} {right:02x?} {addend:02x?}"
    );
    if let Some(scalar) = CanonicalScalar::decode(&left) {
        assert_eq!(
            *scalar.negate().expose_secret(),
            (-reduced_left).to_bytes(),
            "negate {left:02x?}"
        );
    }

    let mut wide = [0_u8; 64];
    wide[..32].copy_from_slice(&left);
    wide[32..].copy_from_slice(&right);
    assert_eq!(
        *CanonicalScalar::from_wide_bytes(&wide).expose_secret(),
        Scalar::from_bytes_mod_order_wide(&wide).to_bytes(),
        "from_wide_bytes {wide:02x?}"
    );

    let mut clamped = left;
    let ours = CanonicalScalar::from_clamped(&mut clamped);
    let theirs = clamp_integer(left);
    assert_eq!(clamped, theirs, "clamp {left:02x?}");
    assert_eq!(
        *ours.expose_secret(),
        Scalar::from_bytes_mod_order(theirs).to_bytes(),
        "from_clamped {left:02x?}"
    );
}

#[test]
fn scalars_agree_on_edge_values() {
    let edges = edge_values();
    for left in &edges {
        for right in &edges {
            for addend in [edges[0], edges[1], *left, ORDER, [0xFF; 32]] {
                scalars_agree(*left, *right, addend);
            }
        }
    }
}

#[test]
fn scalars_agree_on_drawn_values() {
    let mut random = SplitMix64::new(SEED);
    for _ in 0..SCALAR_DRAWS {
        let mut left = draw_bytes::<32>(&mut random);
        // Every fourth draw is cut below 2^253 so that canonical scalars occur.
        if random.draw() % 4 == 0 {
            left[31] &= 0x1F;
        }
        scalars_agree(left, draw_bytes(&mut random), draw_bytes(&mut random));
    }
}

/// The decoded point of `bytes` on both sides, compared: whether it
/// decodes, its encoding, and whether it is the identity.
fn decoded(bytes: &[u8; 32]) -> Option<(Edwards25519, EdwardsPoint)> {
    let ours = Edwards25519::decode(bytes);
    let theirs = CompressedEdwardsY(*bytes).decompress();
    assert_eq!(ours.is_some(), theirs.is_some(), "decode {bytes:02x?}");
    let (ours, theirs) = (ours?, theirs?);
    assert_eq!(ours.encode(), theirs.compress().to_bytes(), "re-encode {bytes:02x?}");
    assert_eq!(ours.is_identity(), theirs.is_identity(), "identity {bytes:02x?}");
    Some((ours, theirs))
}

fn points_agree(left: &(Edwards25519, EdwardsPoint), right: &(Edwards25519, EdwardsPoint)) {
    let context = left.1.compress().to_bytes();
    assert_eq!(
        left.0.add(&right.0).encode(),
        (left.1 + right.1).compress().to_bytes(),
        "add {context:02x?}"
    );
    assert_eq!(
        left.0.sub(&right.0).encode(),
        (left.1 - right.1).compress().to_bytes(),
        "sub {context:02x?}"
    );
    assert_eq!(left.0.neg().encode(), (-left.1).compress().to_bytes(), "neg {context:02x?}");
    let cleared = left.0.clear_cofactor();
    assert_eq!(
        cleared.encode(),
        left.1.mul_by_cofactor().compress().to_bytes(),
        "clear {context:02x?}"
    );
    assert_eq!(
        cleared.is_identity(),
        left.1.mul_by_cofactor().is_identity(),
        "clear {context:02x?}"
    );
}

/// Encodings at the edges of decoding: small-order points, y of p and
/// above, y = 0 and y = 1 with the sign bit set, and the largest encoding.
fn edge_encodings() -> Vec<[u8; 32]> {
    let mut encodings = Vec::new();
    for y in [0_u8, 1, 2, 3] {
        let mut bytes = [0_u8; 32];
        bytes[0] = y;
        encodings.push(bytes);
        bytes[31] = 0x80;
        encodings.push(bytes);
    }
    for delta in [-2_i8, -1, 0, 1, 2, 18] {
        let value = offset(PRIME, delta);
        encodings.push(value);
        let mut signed = value;
        signed[31] |= 0x80;
        encodings.push(signed);
    }
    encodings.push([0xFF; 32]);
    encodings.push(hex("26e8958fc2b227b045c3f489f2ef98f0d5dfac05d3c63339b13802886d53fc05"));
    encodings.push(hex("c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac037a"));
    encodings.push(hex("ecffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f"));
    encodings.push(hex("5866666666666666666666666666666666666666666666666666666666666666"));
    encodings
}

fn hex(text: &str) -> [u8; 32] {
    let mut bytes = [0_u8; 32];
    for (byte, pair) in bytes.iter_mut().zip(text.as_bytes().chunks(2)) {
        *byte = u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap();
    }
    bytes
}

#[test]
fn edwards_points_agree_on_edge_encodings() {
    let points: Vec<_> = edge_encodings().iter().filter_map(decoded).collect();
    assert!(points.len() > 8, "the edge encodings hold points");
    for left in &points {
        for right in &points {
            points_agree(left, right);
        }
    }
}

#[test]
fn edwards_points_agree_on_drawn_encodings() {
    let mut random = SplitMix64::new(SEED ^ 1);
    let mut previous: Option<(Edwards25519, EdwardsPoint)> = None;
    let mut decoded_count = 0_usize;
    for _ in 0..POINT_DRAWS * 4 {
        let bytes = draw_bytes::<32>(&mut random);
        let Some(point) = decoded(&bytes) else { continue };
        decoded_count += 1;
        if let Some(prior) = &previous {
            points_agree(&point, prior);
        }
        previous = Some(point);
    }
    assert!(decoded_count > POINT_DRAWS, "about half of all encodings decode");
}

fn multiplications_agree(scalar_bytes: [u8; 32], other_bytes: [u8; 32]) {
    let ours = Edwards25519::clamped_mul_base(&scalar_bytes);
    let theirs = EdwardsPoint::mul_base_clamped(scalar_bytes);
    assert_eq!(ours.encode(), theirs.compress().to_bytes(), "clamped {scalar_bytes:02x?}");

    let reduced = Scalar::from_bytes_mod_order(scalar_bytes);
    let other = Scalar::from_bytes_mod_order(other_bytes);
    let ours_scalar =
        CanonicalScalar::decode(&reduced.to_bytes()).expect("a reduced scalar is canonical");
    let ours_other =
        CanonicalScalar::decode(&other.to_bytes()).expect("a reduced scalar is canonical");
    let ours = Edwards25519::mul_base(&ours_scalar);
    let theirs = EdwardsPoint::mul_base(&reduced);
    assert_eq!(ours.encode(), theirs.compress().to_bytes(), "mul_base {scalar_bytes:02x?}");
    let mut checked = Edwards25519::IDENTITY;
    assert_eq!(
        Edwards25519::mul_base_checked(&ours_scalar, &mut checked),
        !theirs.is_identity(),
        "mul_base_checked {scalar_bytes:02x?}"
    );

    let point = Edwards25519::mul_base(&ours_other);
    let upstream_point = EdwardsPoint::mul_base(&other);
    let ours = Edwards25519::mul_double_base_vartime(&ours_scalar, &point, &ours_other);
    let theirs =
        EdwardsPoint::vartime_double_scalar_mul_basepoint(&other, &upstream_point, &reduced);
    assert_eq!(ours.encode(), theirs.compress().to_bytes(), "double base {scalar_bytes:02x?}");
    let multiscalar = EdwardsPoint::vartime_multiscalar_mul(
        [reduced, other],
        [EdwardsPoint::mul_base(&Scalar::ONE), upstream_point],
    );
    assert_eq!(ours.encode(), multiscalar.compress().to_bytes(), "multiscalar {scalar_bytes:02x?}");

    let mut ours = Ristretto255::IDENTITY;
    let made = Ristretto255::mul_base(&ours_scalar, &mut ours);
    let theirs = RistrettoPoint::mul_base(&reduced);
    assert_eq!(made, theirs != RistrettoPoint::identity(), "ristretto zero {scalar_bytes:02x?}");
    if made {
        let encoded = ours.encode();
        assert_eq!(encoded, theirs.compress().to_bytes(), "ristretto mul_base {scalar_bytes:02x?}");
        ristretto_agrees(&encoded);
    }
}

/// Decodes `bytes` as ristretto255 on both sides and compares the outcome
/// and the re-encoding.
fn ristretto_agrees(bytes: &[u8; 32]) {
    let ours = Ristretto255::decode(bytes);
    let theirs = CompressedRistretto(*bytes).decompress();
    assert_eq!(ours.is_ok(), theirs.is_some(), "ristretto decode {bytes:02x?}");
    if let (Ok(ours), Some(theirs)) = (ours, theirs) {
        assert_eq!(ours.encode(), theirs.compress().to_bytes(), "ristretto re-encode {bytes:02x?}");
    }
}

#[test]
fn multiplications_agree_on_edge_scalars() {
    let edges = edge_values();
    for (index, scalar) in edges.iter().enumerate() {
        multiplications_agree(*scalar, edges[(index + 1) % edges.len()]);
    }
}

#[test]
fn multiplications_agree_on_drawn_scalars() {
    let mut random = SplitMix64::new(SEED ^ 2);
    for _ in 0..POINT_DRAWS {
        multiplications_agree(draw_bytes(&mut random), draw_bytes(&mut random));
    }
}

#[test]
fn ristretto_decoding_agrees_on_edge_and_drawn_encodings() {
    for bytes in edge_encodings().iter().chain(edge_values().iter()) {
        ristretto_agrees(bytes);
    }
    let mut random = SplitMix64::new(SEED ^ 3);
    for _ in 0..POINT_DRAWS * 4 {
        let mut bytes = draw_bytes::<32>(&mut random);
        ristretto_agrees(&bytes);
        // Even, canonical encodings reach the curve checks past the first.
        bytes[0] &= 0xFE;
        bytes[31] &= 0x7F;
        ristretto_agrees(&bytes);
    }
}
