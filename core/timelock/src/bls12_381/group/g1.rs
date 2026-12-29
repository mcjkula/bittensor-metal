//! The group G1 of points over Fp of y^2 = x^3 + 4.

use bittensor_timing::Choice;

use crate::bls12_381::field::{self, Fp};
use crate::bls12_381::group::{self, DecodeError};
use crate::bls12_381::jacobian::{self, Arithmetic as _, Jacobian, PublicField as _};

/// beta, a primitive cube root of unity in Fp, in Montgomery form: (x, y) maps to (beta x, y).
pub const BETA: Fp = Fp::from_montgomery(&[
    0x30F1_361B_798A_64E8,
    0xF3B8_DDAB_7ECE_5A2A,
    0x16A8_CA3A_C615_77F7,
    0xC26A_2FF8_74FD_029B,
    0x3636_B766_6070_1C6E,
    0x051B_A4AB_241B_6160,
]);

/// A point of G1 in Jacobian coordinates.
pub type Projective = Jacobian<Fp>;

/// A point of G1 in affine coordinates.
pub type Point = jacobian::Affine<Fp>;

/// A point that decoded and lies in the prime-order subgroup.
#[derive(Debug, Clone, Copy)]
pub struct SubgroupPoint {
    /// The point.
    point: Point,
}

impl SubgroupPoint {
    /// Holds a point that a multiplication by the effective cofactor put in the subgroup.
    pub(crate) const fn cleared(point: &Point) -> Self {
        Self { point: *point }
    }

    /// The point.
    #[must_use]
    pub const fn point(&self) -> &Point {
        &self.point
    }
}

// laws: unverified -- uses bittensor_timing selection and BLS12-381 curve arithmetic
/// Returns whether a point of the curve lies in the prime-order subgroup, by the test of Scott:
/// -x^2 P equals the endomorphism (beta x, y) of P.
// reason: keeps 2 projective subgroup-check temporaries out of decode_compressed's frame.
#[inline(never)]
#[must_use]
pub fn is_in_subgroup(point: &Point) -> bool {
    if point.infinity {
        return true;
    }
    let mut scaled = Projective::INFINITY;
    Projective::mul_by_curve_parameter_affine_into(point, &mut scaled);
    let mut minus_x_squared = Projective::INFINITY;
    scaled.mul_by_curve_parameter_into(&mut minus_x_squared);
    minus_x_squared.y = minus_x_squared.y.neg();
    let endomorphism = Point { x: point.x.mul(&BETA), y: point.y, infinity: false };
    minus_x_squared.eql_affine(&endomorphism)
}

// laws: unverified -- decodes compressed G1 bytes via slice conversion and curve arithmetic
/// Decodes a compressed point of 48 bytes and checks that it lies in the subgroup.
// reason: kept out of line so quicknet::verify does not inline G1 decompression and subgroup
// checking into its verification stack frame (-1.6 KB M33 stack).
#[inline(never)]
#[expect(clippy::min_ident_chars, reason = "x and y are the affine coordinates")]
pub fn decode_compressed(bytes: &[u8]) -> Result<SubgroupPoint, DecodeError> {
    let mut encoded =
        *<&[u8; field::FP_BYTES]>::try_from(bytes).map_err(|_length| DecodeError::InvalidLength)?;
    let [flags, ..] = encoded;
    if flags & group::COMPRESSION_FLAG == 0 {
        return Err(DecodeError::MissingCompression);
    }
    let infinity = flags & group::INFINITY_FLAG != 0;
    let sort = flags & group::SORT_FLAG != 0;
    encoded[0] &= group::COORDINATE_MASK;
    if infinity {
        if sort || !group::payload_zero(&encoded) {
            return Err(DecodeError::InvalidInfinity);
        }
        return Ok(SubgroupPoint { point: Point { x: Fp::ZERO, y: Fp::ZERO, infinity: true } });
    }
    let x = Fp::decode(&encoded).map_err(group::coordinate_error)?;
    let rhs = x.square().mul(&x).add(&Fp::FOUR);
    let root = rhs.sqrt().map_err(group::sqrt_error)?;
    let flip = Choice::from_low_bit(u8::from(sort != root.ark_sort()));
    let y = Fp::select(flip, &root.neg(), &root);
    let point = Point { x, y, infinity: false };
    if !is_in_subgroup(&point) {
        return Err(DecodeError::NotInSubgroup);
    }
    Ok(SubgroupPoint { point })
}

#[cfg(test)]
mod tests {
    use vectors::foreign;
    use vectors::table::Row;

    use super::*;
    use crate::bls12_381::field::montgomery;

    /// The id of the generator in `BLS12_381_G1_POINTS`.
    const GENERATOR: &str = "generator_rfc_sgn0_ark_sort_disagreement";

    /// The element of Fp whose encoding is the cell `field` of `row`.
    fn coordinate(row: &Row, field_name: &str) -> Fp {
        Fp::decode(&row.get(field_name).unwrap().parse_bytes::<{ field::FP_BYTES }>().unwrap())
            .unwrap()
    }

    /// The generator of G1, from its row of `BLS12_381_G1_POINTS`.
    fn generator() -> Point {
        let row = foreign::BLS12_381_G1_POINTS
            .rows()
            .find(|row| row.get("id").unwrap().as_str() == GENERATOR)
            .expect("the row exists");
        Point { x: coordinate(&row, "x"), y: coordinate(&row, "y"), infinity: false }
    }

    /// Returns whether (beta x, y) of the generator G is -x^2 G.
    fn is_endomorphism(beta: &Fp) -> bool {
        let point = generator();
        let image =
            Projective::from_affine(&Point { x: point.x.mul(beta), y: point.y, infinity: false });
        let multiple = Projective::from_affine(&point).mul_by_curve_parameter();
        image.eql(&multiple.mul_by_curve_parameter().neg())
    }

    #[test]
    fn beta_is_the_cube_root_of_unity_of_the_endomorphism_of_the_generator() {
        let (third, remainder) = montgomery::tests::div_small(
            &montgomery::tests::sub_big(
                &montgomery::tests::big(montgomery::FP_MODULUS.limbs()),
                &montgomery::tests::big(&[1]),
            ),
            3,
        );
        assert_eq!(remainder, 0);
        let root = (2..64)
            .map(|base| {
                montgomery::tests::pow(&Fp::try_from_limbs(&[base, 0, 0, 0, 0, 0]).unwrap(), &third)
            })
            .find(|root| !root.eql(&Fp::ONE))
            .unwrap();
        let other = root.square();
        assert!(root.mul(&other).eql(&Fp::ONE));
        let expected = if is_endomorphism(&root) { root } else { other };
        assert!(is_endomorphism(&expected));
        assert!(!is_endomorphism(&expected.square()));
        assert_eq!(BETA.montgomery_limbs(), expected.montgomery_limbs());
    }
}
