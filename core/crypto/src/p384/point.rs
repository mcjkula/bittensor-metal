//! Complete projective NIST P-384 curve arithmetic (Renes-Costello-Batina 2015/1060 `a = -3`
//! formulas), 49-byte compressed SEC1 encoding, constant-time generator multiplication, and
//! public Shamir double-scalar multiplication.

use zeroize::Zeroize;

use crate::p384::field::{self, Fp};
use crate::p384::limb;
use crate::p384::scalar::Scalar;

/// Bytes of a compressed SEC1 P-384 public key (`0x02` or `0x03`, followed by 48-byte `x`).
pub(crate) const COMPRESSED_BYTES: usize = 1 + limb::ENCODED_BYTES;

/// SEC1 compressed prefix for an even `y` coordinate.
const EVEN_PREFIX: u8 = 0x02;

/// SEC1 compressed prefix for an odd `y` coordinate.
const ODD_PREFIX: u8 = 0x03;

/// Entries in a 4-bit constant-time generator multiple table (`2^4 = 16`).
const WINDOW_TABLE_LEN: usize = 16;

/// Bits consumed per 4-bit generator window step.
const WINDOW_BITS: u32 = 4;

/// Bit shift of the top 4-bit nibble in a 64-bit word.
const TOP_NIBBLE_SHIFT: u32 = 60;

/// Bit shift of the top bit in a 64-bit word.
const TOP_BIT_SHIFT: u32 = 63;

/// A P-384 point in homogeneous projective coordinates `(X : Y : Z)` with `x = X/Z, y = Y/Z`
/// and point at infinity `(0 : 1 : 0)`.
#[derive(Clone, Copy)]
pub(crate) struct Point {
    /// Projective `X`.
    coord_x: Fp,
    /// Projective `Y`.
    coord_y: Fp,
    /// Projective `Z`.
    coord_z: Fp,
}

impl Zeroize for Point {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        self.coord_x.zeroize();
        self.coord_y.zeroize();
        self.coord_z.zeroize();
    }
}

impl Point {
    /// Point at infinity `(0 : 1 : 0)`.
    pub(crate) const IDENTITY: Self =
        Self { coord_x: Fp::ZERO, coord_y: Fp::ONE, coord_z: Fp::ZERO };

    /// Standard NIST P-384 generator `G`.
    pub(crate) const GENERATOR: Self =
        Self { coord_x: field::GENERATOR_X, coord_y: field::GENERATOR_Y, coord_z: Fp::ONE };

    /// Decodes a 49-byte compressed SEC1 public key (`0x02`/`0x03`, `x < p`, valid square root
    /// of `x^3 - 3x + b`), rejecting infinity, uncompressed points, and off-curve inputs.
    pub(crate) fn decode_compressed(bytes: &[u8; COMPRESSED_BYTES]) -> Option<Self> {
        let (&prefix, rest) = bytes.split_first()?;
        let want_odd = match prefix {
            EVEN_PREFIX => false,
            ODD_PREFIX => true,
            _ => return None,
        };
        let x_bytes = rest.first_chunk::<{ limb::ENCODED_BYTES }>()?;
        let coord_x = Fp::decode_strict(x_bytes)?;
        let x3 = coord_x.sqr().mul(&coord_x);
        let three_x = coord_x.double().add(&coord_x);
        let rhs = x3.sub(&three_x).add(&field::CURVE_B);
        let root = rhs.sqrt()?;
        let coord_y = if root.is_odd() == want_odd { root } else { root.neg() };
        Some(Self { coord_x, coord_y, coord_z: Fp::ONE })
    }

    /// Constant-time fixed-window (4-bit) scalar multiplication `scalar * G`.
    pub(crate) fn mul_generator_ct(scalar: &Scalar) -> Self {
        let mut table = [Self::IDENTITY; WINDOW_TABLE_LEN];
        let mut multiple = Self::IDENTITY;
        for slot in &mut table {
            *slot = multiple;
            multiple = multiple.add(&Self::GENERATOR);
        }
        let limbs = scalar.to_canonical_limbs();
        let mut result = Self::IDENTITY;
        for &word in limbs.iter().rev() {
            let mut shift = TOP_NIBBLE_SHIFT;
            // Bound: `shift` starts at 60 and steps down by `WINDOW_BITS` (4) to 0 (16 passes).
            loop {
                result = result.double().double().double().double();
                let [nibble, ..] = (word.wrapping_shr(shift) & 0x0F).to_le_bytes();
                let addend = Self::ct_table_lookup(&table, nibble);
                result = result.add(&addend);
                if shift == 0 {
                    break;
                }
                shift = shift.wrapping_sub(WINDOW_BITS);
            }
        }
        result
    }

    /// Public Shamir double-scalar multiplication `u1 * G + u2 * other` for signature verification.
    pub(crate) fn mul_double_public(u1: &Scalar, u2: &Scalar, other: &Self) -> Self {
        let g_plus_other = Self::GENERATOR.add(other);
        let l1 = u1.to_canonical_limbs();
        let l2 = u2.to_canonical_limbs();
        let mut result = Self::IDENTITY;
        // reason: both `l1` and `l2` are 6-limb canonical scalars (`limb::LIMBS`).
        for (&w1, &w2) in l1.iter().rev().zip(l2.iter().rev()) {
            let mut shift = TOP_BIT_SHIFT;
            // Bound: `shift` starts at 63 and steps down by 1 to 0 (64 passes).
            loop {
                result = result.double();
                let b1 = w1.wrapping_shr(shift) & 1;
                let b2 = w2.wrapping_shr(shift) & 1;
                match (b1, b2) {
                    (1, 0) => result = result.add(&Self::GENERATOR),
                    (0, 1) => result = result.add(other),
                    (1, 1) => result = result.add(&g_plus_other),
                    _ => {}
                }
                if shift == 0 {
                    break;
                }
                shift = shift.wrapping_sub(1);
            }
        }
        result
    }

    /// Complete projective point addition (Renes-Costello-Batina 2015/1060 Algorithm 4 for
    /// `a = -3`), valid for ALL pairs including identity, `P == Q`, and `P == -Q` with zero
    /// branches.
    pub(crate) fn add(&self, other: &Self) -> Self {
        let t0 = self.coord_x.mul(&other.coord_x);
        let t1 = self.coord_y.mul(&other.coord_y);
        let t2 = self.coord_z.mul(&other.coord_z);
        let t3 = self
            .coord_x
            .add(&self.coord_y)
            .mul(&other.coord_x.add(&other.coord_y))
            .sub(&t0.add(&t1));
        let t4 = self
            .coord_y
            .add(&self.coord_z)
            .mul(&other.coord_y.add(&other.coord_z))
            .sub(&t1.add(&t2));
        let y3_init = self
            .coord_x
            .add(&self.coord_z)
            .mul(&other.coord_x.add(&other.coord_z))
            .sub(&t0.add(&t2));
        let x3_pre = y3_init.sub(&field::CURVE_B.mul(&t2));
        let x3_3 = x3_pre.double().add(&x3_pre);
        let z3_mid = t1.sub(&x3_3);
        let x3_mid = t1.add(&x3_3);
        let t2_3 = t2.double().add(&t2);
        let y3_pre = field::CURVE_B.mul(&y3_init).sub(&t2_3).sub(&t0);
        let y3_3 = y3_pre.double().add(&y3_pre);
        let t0_3 = t0.double().add(&t0).sub(&t2_3);
        let coord_x = t3.mul(&x3_mid).sub(&t4.mul(&y3_3));
        let coord_y = x3_mid.mul(&z3_mid).add(&t0_3.mul(&y3_3));
        let coord_z = t4.mul(&z3_mid).add(&t3.mul(&t0_3));
        Self { coord_x, coord_y, coord_z }
    }

    /// Complete projective point doubling (Renes-Costello-Batina 2015/1060 Algorithm 6 for
    /// `a = -3`), valid for ALL points including identity with zero branches.
    pub(crate) fn double(&self) -> Self {
        let t0 = self.coord_x.sqr();
        let t1 = self.coord_y.sqr();
        let t2 = self.coord_z.sqr();
        let t3 = self.coord_x.mul(&self.coord_y).double();
        let z3_init = self.coord_x.mul(&self.coord_z).double();
        let y3_pre = field::CURVE_B.mul(&t2).sub(&z3_init);
        let y3_3 = y3_pre.double().add(&y3_pre);
        let x3_mid = t1.sub(&y3_3);
        let y3_mid = t1.add(&y3_3);
        let y3_prod = x3_mid.mul(&y3_mid);
        let x3_prod = x3_mid.mul(&t3);
        let t2_3 = t2.double().add(&t2);
        let z3_pre = field::CURVE_B.mul(&z3_init).sub(&t2_3).sub(&t0);
        let z3_3 = z3_pre.double().add(&z3_pre);
        let t0_3 = t0.double().add(&t0).sub(&t2_3);
        let coord_y = y3_prod.add(&t0_3.mul(&z3_3));
        let yz2 = self.coord_y.mul(&self.coord_z).double();
        let coord_x = x3_prod.sub(&yz2.mul(&z3_3));
        let coord_z = yz2.mul(&t1).double().double();
        Self { coord_x, coord_y, coord_z }
    }

    /// Converts to affine `(x, y)` coordinates, returning `None` for the point at infinity.
    pub(crate) fn affine(&self) -> Option<(Fp, Fp)> {
        if self.coord_z.is_zero() {
            return None;
        }
        let z_inv = self.coord_z.invert();
        Some((self.coord_x.mul(&z_inv), self.coord_y.mul(&z_inv)))
    }

    /// Encodes a non-identity point as a 49-byte compressed SEC1 public key.
    pub(crate) fn encode_compressed(&self) -> Option<[u8; COMPRESSED_BYTES]> {
        let (coord_x, coord_y) = self.affine()?;
        let mut output = [0_u8; COMPRESSED_BYTES];
        output[0] = if coord_y.is_odd() { ODD_PREFIX } else { EVEN_PREFIX };
        if let Some((_, tail)) = output.split_first_mut()
            && let Some(x_slot) = tail.first_chunk_mut::<{ limb::ENCODED_BYTES }>()
        {
            *x_slot = coord_x.encode();
        }
        Some(output)
    }

    /// Constant-time conditional select (`if_true` when `mask == u64::MAX`, `self` when `0`).
    const fn ct_select(&self, if_true: &Self, mask: u64) -> Self {
        Self {
            coord_x: self.coord_x.ct_select(&if_true.coord_x, mask),
            coord_y: self.coord_y.ct_select(&if_true.coord_y, mask),
            coord_z: self.coord_z.ct_select(&if_true.coord_z, mask),
        }
    }

    /// Constant-time lookup into a 16-point table.
    fn ct_table_lookup(table: &[Self; WINDOW_TABLE_LEN], nibble: u8) -> Self {
        let mut selected = Self::IDENTITY;
        let target = u64::from(nibble);
        for (slot_idx, point) in table.iter().enumerate() {
            let slot_u64 = u64::try_from(slot_idx).unwrap_or(0);
            let eq_mask = !limb::mask_from_nonzero(slot_u64 ^ target);
            selected = selected.ct_select(point, eq_mask);
        }
        selected
    }
}
