//! The fields of BLS12-381 against the `bls12_381_fp_*`, `bls12_381_fr_*` and `bls12_381_pairing`
//! tables of `vectors::foreign`, plus field edge-case tests: selection, secret
//! inversion, the square roots of Fp2 and the products of the extension tower.

use bittensor_timelock::bls12_381::field::{
    self, DecodeError, Fp, Fr, FrReductionScratch, InverseError, SecretScratch, SqrtError,
};
use bittensor_timelock::bls12_381::fp2::Fp2;
use bittensor_timelock::bls12_381::fp6::Fp6;
use bittensor_timelock::bls12_381::fp12::{self, Fp12};
use bittensor_timelock::bls12_381::jacobian::{Arithmetic as _, PublicField as _};
use bittensor_timing::Choice;
use vectors::foreign;
use vectors::table::{Row, Table};

/// The row of `table` whose id is `id`.
fn row(table: Table, id: &str) -> Row {
    table
        .rows()
        .find(|row| row.get("id").expect("the table has ids").as_str() == id)
        .expect("the row exists")
}

/// The id of `row`.
fn id(row: &Row) -> &'static str {
    row.get("id").expect("the table has ids").as_str()
}

/// The text of the cell `field` of `row`.
fn text(row: &Row, field: &str) -> &'static str {
    row.get(field).expect("the table has the field").as_str()
}

/// The boolean cell `field` of `row`.
fn flag(row: &Row, field: &str) -> bool {
    match text(row, field) {
        "true" => true,
        "false" => false,
        other => panic!("{field} holds {other:?}, not a boolean"),
    }
}

/// The bytes of the hex cell `field` of `row`.
fn bytes(row: &Row, field: &str) -> Vec<u8> {
    let cell = row.get(field).expect("the table has the field");
    let mut output = vec![0; cell.byte_len()];
    cell.parse_bytes_into(&mut output).expect("the cell holds hex bytes");
    output
}

/// The fixed-length bytes of the hex cell `field` of `row`.
fn array<const N: usize>(row: &Row, field: &str) -> [u8; N] {
    row.get(field).expect("the table has the field").parse_bytes().expect("the cell holds N bytes")
}

/// The element of Fp whose encoding is the cell `field_name` of `row`.
fn fp(row: &Row, field_name: &str) -> Fp {
    Fp::decode(&array::<{ field::FP_BYTES }>(row, field_name)).expect("the cell is canonical")
}

/// The element of Fr whose encoding is the cell `field_name` of `row`.
fn fr(row: &Row, field_name: &str) -> Fr {
    Fr::decode(&array::<{ field::FR_BYTES }>(row, field_name)).expect("the cell is canonical")
}

/// The element of Fp of the integer `value`.
fn fp_of(value: u64) -> Fp {
    Fp::try_from_limbs(&[value, 0, 0, 0, 0, 0]).expect("a small integer is canonical")
}

/// The element of Fr of the integer `value`.
fn fr_of(value: u64) -> Fr {
    Fr::try_from_limbs(&[value, 0, 0, 0]).expect("a small integer is canonical")
}

/// The element of Fp2 of the integers `real` and `imaginary`.
fn fp2_of(real: u64, imaginary: u64) -> Fp2 {
    Fp2 { c0: fp_of(real), c1: fp_of(imaginary) }
}

/// The arkworks encoding of `value`.
fn ark(value: &Fp12) -> [u8; fp12::ARK_BYTES] {
    let mut scratch = fp12::SecretScratch::ZERO;
    let mut encoded = [0; fp12::ARK_BYTES];
    value.encode_ark(&mut scratch, &mut encoded);
    encoded
}

/// The element of Fp of the little-endian `encoded`.
fn fp_le(encoded: &[u8; field::FP_BYTES]) -> Fp {
    let mut big_endian = *encoded;
    big_endian.reverse();
    Fp::decode(&big_endian).expect("the coordinate is canonical")
}

/// The element of Fp12 whose arkworks encoding is `encoded`: twelve little-endian coordinates.
fn from_ark(encoded: &[u8; fp12::ARK_BYTES]) -> Fp12 {
    let (coordinates, _) = encoded.as_chunks::<{ field::FP_BYTES }>();
    let (pairs, _) = coordinates.as_chunks::<2>();
    let elements: Vec<Fp2> =
        pairs.iter().map(|[c0, c1]| Fp2 { c0: fp_le(c0), c1: fp_le(c1) }).collect();
    let [a0, a1, a2, b0, b1, b2] = <[Fp2; 6]>::try_from(elements).expect("twelve coordinates");
    Fp12 { c0: Fp6 { c0: a0, c1: a1, c2: a2 }, c1: Fp6 { c0: b0, c1: b1, c2: b2 } }
}

#[test]
fn fp_decoding_accepts_exactly_the_canonical_rows() {
    for row in foreign::BLS12_381_FP_CANONICAL.rows() {
        let input = array::<{ field::FP_BYTES }>(&row, "input");
        if flag(&row, "canonical") {
            assert_eq!(Fp::decode(&input).unwrap().encode(), input, "{}", id(&row));
        } else {
            assert_eq!(Fp::decode(&input).unwrap_err(), DecodeError::NonCanonical, "{}", id(&row));
        }
    }
}

#[test]
fn fp_decoding_rejects_every_wrong_length() {
    for row in foreign::BLS12_381_FP_INVALID_LENGTH.rows() {
        let result = Fp::decode(&bytes(&row, "input"));
        assert_eq!(result.unwrap_err(), DecodeError::InvalidLength, "{}", id(&row));
    }
}

#[test]
fn fp_sums_differences_and_products_match_every_row() {
    for row in foreign::BLS12_381_FP_BINARY.rows() {
        let (left, right) = (fp(&row, "a"), fp(&row, "b"));
        let actual = match text(&row, "op") {
            "add" => left.add(&right),
            "sub" => left.sub(&right),
            "mul" => left.mul(&right),
            other => panic!("unknown operation {other:?}"),
        };
        assert_eq!(actual.encode(), array(&row, "expected"), "{}", id(&row));
    }
}

#[test]
fn fp_negations_inversions_and_powers_match_every_row() {
    for row in foreign::BLS12_381_FP_UNARY.rows() {
        let input = fp(&row, "input");
        let actual = match text(&row, "op") {
            "neg" => input.neg(),
            "invert" => input.inverse().unwrap(),
            "square_3" => input.square().square().square(),
            other => panic!("unknown operation {other:?}"),
        };
        assert_eq!(actual.encode(), array(&row, "expected"), "{}", id(&row));
    }
}

#[test]
fn fp_square_roots_match_every_row() {
    for row in foreign::BLS12_381_FP_SQRT.rows() {
        let input = fp(&row, "input");
        if flag(&row, "has_root") {
            let root = input.sqrt().unwrap().encode();
            let roots = [array(&row, "root_a"), array(&row, "root_b")];
            assert!(roots.contains(&root), "{}", id(&row));
        } else {
            assert_eq!(input.sqrt().unwrap_err(), SqrtError::NoSquareRoot, "{}", id(&row));
        }
    }
}

#[test]
fn fp_parity_is_the_sgn0_of_every_row() {
    for row in foreign::BLS12_381_FP_SGN0.rows() {
        assert_eq!(fp(&row, "input").is_odd(), flag(&row, "sgn0"), "{}", id(&row));
    }
}

#[test]
fn fp_reduction_of_wide_integers_matches_every_row() {
    for row in foreign::BLS12_381_FP_WIDE_BE.rows() {
        let reduced = Fp::reduce_be(&array::<64>(&row, "input")).unwrap();
        assert_eq!(reduced.encode(), array(&row, "expected"), "{}", id(&row));
    }
}

#[test]
fn fr_decoding_accepts_exactly_the_canonical_rows() {
    for row in foreign::BLS12_381_FR_ARK_CANONICAL.rows() {
        let input = array::<{ field::FR_BYTES }>(&row, "input");
        if flag(&row, "canonical") {
            assert_eq!(Fr::decode(&input).unwrap().encode(), input, "{}", id(&row));
        } else {
            assert_eq!(Fr::decode(&input).unwrap_err(), DecodeError::NonCanonical, "{}", id(&row));
        }
    }
}

#[test]
fn fr_decoding_rejects_every_wrong_length() {
    for row in foreign::BLS12_381_FR_INVALID_LENGTH.rows() {
        let result = Fr::decode(&bytes(&row, "input"));
        assert_eq!(result.unwrap_err(), DecodeError::InvalidLength, "{}", id(&row));
    }
}

#[test]
fn fr_sums_differences_and_products_match_every_row() {
    for row in foreign::BLS12_381_FR_BINARY.rows() {
        let (left, right) = (fr(&row, "a"), fr(&row, "b"));
        let actual = match text(&row, "op") {
            "add" => left.add(&right),
            "sub" => left.sub(&right),
            "mul" => left.mul(&right),
            other => panic!("unknown operation {other:?}"),
        };
        assert_eq!(actual.encode(), array(&row, "expected"), "{}", id(&row));
    }
}

#[test]
fn fr_negations_and_inversions_match_every_row() {
    for row in foreign::BLS12_381_FR_UNARY.rows() {
        let input = fr(&row, "input");
        let actual = match text(&row, "op") {
            "neg" => input.neg(),
            "invert" => input.inverse().unwrap(),
            other => panic!("unknown operation {other:?}"),
        };
        assert_eq!(actual.encode(), array(&row, "expected"), "{}", id(&row));
    }
}

#[test]
fn fr_reductions_of_32_byte_integers_match_every_row() {
    let mut scratch = FrReductionScratch::ZERO;
    for row in foreign::BLS12_381_FR_REDUCE_BE.rows() {
        let input = array::<{ field::FR_BYTES }>(&row, "input");
        let expected = array::<{ field::FR_BYTES }>(&row, "expected_ark_le");
        assert_eq!(Fr::reduce_be(&input).unwrap().encode(), expected, "{}", id(&row));
        let mut canonical = [0xA5; field::FR_BYTES];
        Fr::reduce_be_to_bytes(&input, &mut scratch, &mut canonical);
        assert_eq!(canonical, expected, "{}", id(&row));
    }
}

#[test]
fn the_arkworks_encoding_of_fp12_round_trips_the_generator_pairing() {
    let encoded =
        array::<{ fp12::ARK_BYTES }>(&row(foreign::BLS12_381_PAIRING, "generator"), "final_ark");
    assert_eq!(ark(&from_ark(&encoded)), encoded);
}

#[test]
fn an_fp2_square_root_of_a_square_is_the_value_or_its_negation() {
    let value = fp2_of(3, 4);
    let root = value.square().sqrt().unwrap();
    assert!(root.eql(&value) || root.eql(&value.neg()));
}

#[test]
fn products_and_squares_agree_whichever_operand_they_replace() {
    let (left, right) = (fp_of(0x0123_4567_89AB_CDEF), fp_of(0x0FED_CBA9_8765_4321));
    let product = left.mul(&right);
    let mut replaced_left = left;
    replaced_left = replaced_left.mul(&right);
    assert!(product.eql(&replaced_left));
    let mut replaced_right = right;
    replaced_right = left.mul(&replaced_right);
    assert!(product.eql(&replaced_right));
    let mut squared = left;
    squared = squared.square();
    assert!(left.mul(&left).eql(&squared));
}

#[test]
fn secret_inversion_rejects_zero_and_inverts_two_to_the_inverse_of_two() {
    let value = fp_of(0x0123_4567_89AB_CDEF);
    let mut scratch = SecretScratch::ZERO;
    let zero = Fp::ZERO.inverse_secret(&mut scratch);
    assert_eq!(zero.unwrap_err(), InverseError::NotInvertible);
    let inverse = value.inverse_secret(&mut scratch).unwrap();
    assert!(value.mul(&inverse).eql(&Fp::ONE));
    let two_inverse = fp_of(2).inverse_secret(&mut scratch).unwrap();
    assert_eq!(two_inverse.encode(), Fp::TWO_INVERSE.encode());
}

#[test]
fn fp_selection_returns_the_chosen_operand_for_both_choices() {
    let (selected, other) = (fp_of(2), fp_of(3));
    for on in [false, true] {
        let expected = if on { selected } else { other };
        let choice = Choice::from_low_bit(u8::from(on));
        assert!(Fp::select(choice, &selected, &other).eql(&expected), "{on}");
        assert!(Fp::select_secret(u64::from(on), &selected, &other).eql(&expected), "{on}");
    }
}

#[test]
fn fr_selection_returns_the_chosen_operand_for_both_choices() {
    let (selected, other) = (fr_of(2), fr_of(3));
    for on in [false, true] {
        let expected = if on { selected } else { other };
        let choice = Choice::from_low_bit(u8::from(on));
        assert!(Fr::select(choice, &selected, &other).eql(&expected), "{on}");
    }
}

#[test]
fn fp2_square_roots_cover_real_imaginary_and_nonsquare_inputs() {
    let minus_one = Fp::ONE.neg();
    let rows = [
        (Fp2 { c0: Fp::ZERO, c1: Fp::ZERO }, true),
        (Fp2 { c0: Fp::ONE, c1: Fp::ZERO }, true),
        (Fp2 { c0: minus_one, c1: Fp::ZERO }, true),
        (Fp2 { c0: fp_of(2), c1: Fp::ZERO }, true),
        (Fp2 { c0: Fp::ZERO, c1: Fp::ONE }, true),
        (Fp2 { c0: Fp::ONE, c1: Fp::ONE }, false),
        (Fp2 { c0: fp_of(2), c1: Fp::ONE }, false),
        (Fp2 { c0: fp_of(3), c1: fp_of(4) }, true),
        (Fp2 { c0: minus_one, c1: Fp::ONE }, false),
        (Fp2 { c0: Fp::ONE, c1: minus_one }, false),
        (Fp2 { c0: minus_one, c1: minus_one }, false),
    ];
    for (index, (value, square)) in rows.into_iter().enumerate() {
        if square {
            assert!(value.sqrt().unwrap().square().eql(&value), "row {index}");
        } else {
            assert_eq!(value.sqrt().unwrap_err(), SqrtError::NoSquareRoot, "row {index}");
        }
    }
    let mut rng = testing::SplitMix64::new(0x4670_3253_5152_5431);
    for case in 0_u32..64_u32 {
        let c0 = Fp::try_from_limbs(&[
            rng.draw(),
            rng.draw(),
            rng.draw(),
            rng.draw(),
            rng.draw(),
            rng.draw() >> 8_u32,
        ])
        .unwrap();
        let c1 = Fp::try_from_limbs(&[
            rng.draw(),
            rng.draw(),
            rng.draw(),
            rng.draw(),
            rng.draw(),
            rng.draw() >> 8_u32,
        ])
        .unwrap();
        let value = Fp2 { c0, c1 };
        let squared = value.square();
        let root = squared.sqrt().unwrap();
        assert!(root.eql(&value) || root.eql(&value.neg()), "square {case}");
        let nonresidue = Fp2 { c0: Fp::ONE, c1: Fp::ONE };
        assert_eq!(
            squared.mul(&nonresidue).sqrt().unwrap_err(),
            SqrtError::NoSquareRoot,
            "nonsquare {case}"
        );
    }
}

#[test]
fn fp_zero_has_no_inverse() {
    assert_eq!(Fp::ZERO.inverse().unwrap_err(), InverseError::NotInvertible);
}

#[test]
fn fp6_products_agree_whichever_operand_they_replace() {
    let two = fp_of(2);
    let left = Fp6 { c0: Fp2 { c0: two, c1: Fp::ONE }, c1: Fp2::ONE, c2: Fp2::ZERO };
    let right = Fp6 { c0: Fp2::ONE, c1: Fp2 { c0: Fp::ONE, c1: two }, c2: Fp2::ONE };
    let expected = left.mul(&right);
    let mut replaced_left = left;
    replaced_left = replaced_left.mul(&right);
    assert!(expected.eql(&replaced_left));
    let mut replaced_right = right;
    replaced_right = left.mul(&replaced_right);
    assert!(expected.eql(&replaced_right));
}

#[test]
fn fp6_multiplication_by_the_nonresidue_shifts_the_coordinates() {
    let left = Fp6 { c0: fp2_of(2, 1), c1: Fp2::ONE, c2: Fp2::ZERO };
    let shifted = Fp6 { c0: Fp2::ZERO, c1: left.c0, c2: left.c1 };
    assert!(left.mul_by_nonresidue().eql(&shifted));
}

#[test]
fn the_sparse_fp12_product_is_the_product_with_the_sparse_element() {
    let sparse = fp2_of(2, 1);
    let left = Fp6 { c0: sparse, c1: Fp2::ONE, c2: Fp2::ZERO };
    let right = Fp6 { c0: Fp2::ONE, c1: Fp2 { c0: Fp::ONE, c1: fp_of(2) }, c2: Fp2::ONE };
    let value = Fp12 { c0: left, c1: right };
    let mut expected = Fp12::ZERO;
    Fp12::mul_by_014_into(&value, &sparse, &Fp2::ONE, &sparse, &mut expected);
    let element = Fp12 {
        c0: Fp6 { c0: sparse, c1: Fp2::ONE, c2: Fp2::ZERO },
        c1: Fp6 { c0: Fp2::ZERO, c1: sparse, c2: Fp2::ZERO },
    };
    let mut scratch = fp12::SecretScratch::ZERO;
    let mut product = value;
    product.mul_assign(&element, &mut scratch);
    assert!(expected.eql(&product));
}

#[test]
fn fp2_scaling_by_its_own_coordinate_scales_both_coordinates() {
    let value = fp2_of(2, 3);
    assert!(value.mul_by_fp(&value.c0).eql(&fp2_of(4, 6)));
    assert!(value.mul_by_fp(&value.c1).eql(&fp2_of(6, 9)));
}

#[test]
fn fp6_scaling_by_its_own_coordinate_scales_every_coordinate() {
    let value = Fp6 { c0: fp2_of(2, 0), c1: fp2_of(3, 0), c2: fp2_of(5, 0) };
    let cases = [(value.c0, [4, 6, 10]), (value.c1, [6, 9, 15]), (value.c2, [10, 15, 25])];
    for (scalar, [c0, c1, c2]) in cases {
        let expected = Fp6 { c0: fp2_of(c0, 0), c1: fp2_of(c1, 0), c2: fp2_of(c2, 0) };
        assert!(value.mul_by_fp2(&scalar).eql(&expected), "{c0}");
    }
}
