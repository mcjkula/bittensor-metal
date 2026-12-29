//! The groups G1 and G2 of BLS12-381 against the `bls12_381_g1_*` and `bls12_381_g2_*` tables of
//! `vectors::foreign`: the curve equation, the subgroup test, the signs, the compressed encodings
//! and every rejection of the decoders.

use bittensor_timelock::bls12_381::field::{self, Fp};
use bittensor_timelock::bls12_381::fp2::Fp2;
use bittensor_timelock::bls12_381::group::{DecodeError, g1, g2};
use bittensor_timelock::bls12_381::jacobian::{Arithmetic as _, PublicField as _};
use vectors::foreign;
use vectors::table::{Row, Table};

/// The id of the G1 generator in `BLS12_381_G1_POINTS`.
const G1_GENERATOR: &str = "generator_rfc_sgn0_ark_sort_disagreement";

/// The id of the G2 generator in `BLS12_381_G2_POINTS`.
const G2_GENERATOR: &str = "generator_rfc_first_nonzero_sgn0_ark_sort_disagreement";

/// The row of `table` whose id is `id`.
fn row(table: Table, id: &str) -> Row {
    table.rows().find(|row| self::id(row) == id).expect("the row exists")
}

/// The id of `row`.
fn id(row: &Row) -> &'static str {
    row.get("id").expect("the table has ids").as_str()
}

/// The boolean cell `field` of `row`.
fn flag(row: &Row, field: &str) -> bool {
    match row.get(field).expect("the table has the field").as_str() {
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

/// The G1 point of a row of `BLS12_381_G1_POINTS`.
fn g1_point(row: &Row) -> g1::Point {
    g1::Point { x: fp(row, "x"), y: fp(row, "y"), infinity: flag(row, "infinity") }
}

/// The G2 point of a row of `BLS12_381_G2_POINTS`.
fn g2_point(row: &Row) -> g2::Point {
    g2::Point {
        x: Fp2 { c0: fp(row, "x_c0"), c1: fp(row, "x_c1") },
        y: Fp2 { c0: fp(row, "y_c0"), c1: fp(row, "y_c1") },
        infinity: flag(row, "infinity"),
    }
}

/// The error that the id of a rejected row of a decoding table names.
fn expected_rejection(id: &str) -> DecodeError {
    if id.starts_with("truncated_") || id.starts_with("trailing_") {
        DecodeError::InvalidLength
    } else if id == "missing_compression_flag" {
        DecodeError::MissingCompression
    } else if id.starts_with("noncanonical_infinity_") {
        DecodeError::InvalidInfinity
    } else if id.starts_with("noncanonical_x_") {
        DecodeError::NonCanonical
    } else if id == "no_square_x" {
        DecodeError::NoSquareRoot
    } else if id.starts_with("non_subgroup") {
        DecodeError::NotInSubgroup
    } else {
        panic!("no rejection is named by {id:?}")
    }
}

#[test]
fn g1_points_have_the_curve_subgroup_and_sign_properties_of_every_row() {
    for row in foreign::BLS12_381_G1_POINTS.rows() {
        let point = g1_point(&row);
        let rhs = point.x.square().mul(&point.x).add(&Fp::FOUR);
        let on_curve = point.infinity || point.y.square().eql(&rhs);
        assert_eq!(on_curve, flag(&row, "on_curve"), "{}", id(&row));
        if on_curve {
            assert_eq!(g1::is_in_subgroup(&point), flag(&row, "in_subgroup"), "{}", id(&row));
        }
        let normalized = g1::Projective::from_affine(&point).affine();
        assert!(normalized.eql(&point), "{}", id(&row));
        assert_eq!(point.y.is_odd(), flag(&row, "rfc_sgn0_y"), "{}", id(&row));
        assert_eq!(point.y.ark_sort(), flag(&row, "ark_sort_y"), "{}", id(&row));
    }
}

#[test]
fn every_g1_point_of_the_subgroup_decodes_from_its_compressed_row() {
    for row in foreign::BLS12_381_G1_POINTS.rows() {
        if flag(&row, "on_curve") && flag(&row, "in_subgroup") {
            let decoded = g1::decode_compressed(&bytes(&row, "compressed")).unwrap();
            assert!(decoded.point().eql(&g1_point(&row)), "{}", id(&row));
        }
    }
}

#[test]
fn g1_decoding_accepts_the_canonical_rows_and_rejects_the_rest_with_their_errors() {
    for row in foreign::BLS12_381_G1_DECODE.rows() {
        let input = bytes(&row, "input");
        if !flag(&row, "canonical") {
            let error = g1::decode_compressed(&input).unwrap_err();
            assert_eq!(error, expected_rejection(id(&row)), "{}", id(&row));
            continue;
        }
        let point = *g1::decode_compressed(&input).unwrap().point();
        let mut expected = array::<{ field::FP_BYTES }>(&row, "reencoded");
        assert_eq!(input, expected, "{}", id(&row));
        if point.infinity {
            assert_eq!(expected[0], 0xC0, "{}", id(&row));
            assert!(expected[1..].iter().all(|&byte| byte == 0), "{}", id(&row));
        } else {
            assert_eq!(expected[0] & 0x20 != 0, point.y.ark_sort(), "{}", id(&row));
            expected[0] &= 0x1F;
            assert_eq!(point.x.encode(), expected, "{}", id(&row));
        }
    }
}

#[test]
fn g1_doubling_and_addition_of_the_generator_give_the_double_and_triple_rows() {
    let generator =
        g1::Projective::from_affine(&g1_point(&row(foreign::BLS12_381_G1_POINTS, G1_GENERATOR)));
    let doubled = generator.double().affine();
    let tripled = generator.add(&generator.double()).affine();
    assert!(doubled.eql(&g1_point(&row(foreign::BLS12_381_G1_POINTS, "double_generator"))));
    assert!(tripled.eql(&g1_point(&row(foreign::BLS12_381_G1_POINTS, "triple_generator"))));
}

#[test]
fn g2_points_have_the_curve_subgroup_and_sign_properties_of_every_row() {
    for row in foreign::BLS12_381_G2_POINTS.rows() {
        let point = g2_point(&row);
        let rhs = point.x.square().mul(&point.x).add(&g2::CURVE_B);
        let on_curve = point.infinity || point.y.square().eql(&rhs);
        assert_eq!(on_curve, flag(&row, "on_curve"), "{}", id(&row));
        if on_curve {
            assert_eq!(g2::is_in_subgroup(&point), flag(&row, "in_subgroup"), "{}", id(&row));
        }
        assert_eq!(point.y.ark_sort(), flag(&row, "ark_sort_y"), "{}", id(&row));
    }
}

#[test]
fn g2_compression_writes_the_compressed_bytes_of_every_row() {
    for row in foreign::BLS12_381_G2_POINTS.rows() {
        let expected = array::<{ g2::COMPRESSED_BYTES }>(&row, "compressed");
        assert_eq!(g2::encode_compressed(&g2_point(&row)), expected, "{}", id(&row));
    }
}

#[test]
fn g2_decoding_accepts_the_canonical_rows_and_rejects_the_rest_with_their_errors() {
    for row in foreign::BLS12_381_G2_DECODE.rows() {
        let input = bytes(&row, "input");
        if flag(&row, "canonical") {
            let point = g2::decode_compressed(&input).unwrap();
            let expected = array::<{ g2::COMPRESSED_BYTES }>(&row, "reencoded");
            assert_eq!(g2::encode_compressed(point.point()), expected, "{}", id(&row));
        } else {
            let error = g2::decode_compressed(&input).unwrap_err();
            assert_eq!(error, expected_rejection(id(&row)), "{}", id(&row));
        }
    }
}

#[test]
fn g2_doubling_and_addition_of_the_generator_give_the_double_and_triple_rows() {
    let generator =
        g2::Projective::from_affine(&g2_point(&row(foreign::BLS12_381_G2_POINTS, G2_GENERATOR)));
    let doubled = generator.double().affine();
    let tripled = generator.add(&generator.double()).affine();
    assert!(doubled.eql(&g2_point(&row(foreign::BLS12_381_G2_POINTS, "double_generator"))));
    assert!(tripled.eql(&g2_point(&row(foreign::BLS12_381_G2_POINTS, "triple_generator"))));
}
