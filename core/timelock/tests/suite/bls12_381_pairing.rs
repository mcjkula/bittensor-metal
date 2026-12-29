//! The pairing of BLS12-381 against the `bls12_381_pairing` table of `vectors::foreign`: the
//! pairings of multiples of the generators and of the points at infinity, and the comparison of
//! two pairings.

use bittensor_timelock::bls12_381::field::Fp;
use bittensor_timelock::bls12_381::fp2::Fp2;
use bittensor_timelock::bls12_381::fp12::{self, Fp12};
use bittensor_timelock::bls12_381::group::{g1, g2};
use bittensor_timelock::bls12_381::pairing::{self, SecretScratch};
use vectors::foreign;
use vectors::table::{Row, Table};

/// The id of the G1 generator in `BLS12_381_G1_POINTS`.
const G1_GENERATOR: &str = "generator_rfc_sgn0_ark_sort_disagreement";

/// The id of the G2 generator in `BLS12_381_G2_POINTS`.
const G2_GENERATOR: &str = "generator_rfc_first_nonzero_sgn0_ark_sort_disagreement";

/// The row of `table` whose id is `id`.
fn row(table: Table, id: &str) -> Row {
    table
        .rows()
        .find(|row| row.get("id").expect("the table has ids").as_str() == id)
        .expect("the row exists")
}

/// The fixed-length bytes of the hex cell `field` of `row`.
fn array<const N: usize>(row: &Row, field: &str) -> [u8; N] {
    row.get(field).expect("the table has the field").parse_bytes().expect("the cell holds N bytes")
}

/// The decoded compressed G1 point of the row `id` of `BLS12_381_G1_POINTS`.
fn g1_point(id: &str) -> g1::Point {
    let compressed = array::<48>(&row(foreign::BLS12_381_G1_POINTS, id), "compressed");
    *g1::decode_compressed(&compressed).unwrap().point()
}

/// The decoded compressed G2 point of the row `id` of `BLS12_381_G2_POINTS`.
fn g2_point(id: &str) -> g2::Point {
    let compressed =
        array::<{ g2::COMPRESSED_BYTES }>(&row(foreign::BLS12_381_G2_POINTS, id), "compressed");
    *g2::decode_compressed(&compressed).unwrap().point()
}

/// The arkworks encoding of `value`.
fn ark(value: &Fp12) -> [u8; fp12::ARK_BYTES] {
    let mut scratch = fp12::SecretScratch::ZERO;
    let mut encoded = [0; fp12::ARK_BYTES];
    value.encode_ark(&mut scratch, &mut encoded);
    encoded
}

/// The arkworks encoding of e(first, second).
fn pair(first: &g1::Point, second: &g2::Point) -> [u8; fp12::ARK_BYTES] {
    let mut scratch = SecretScratch::ZERO;
    pairing::pair_secret(first, second, &mut scratch).unwrap();
    ark(scratch.value())
}

#[test]
fn the_pairing_of_twice_and_thrice_the_generators_is_the_bilinear_row() {
    let row = row(foreign::BLS12_381_PAIRING, "generator");
    let actual = pair(&g1_point("double_generator"), &g2_point("triple_generator"));
    assert_eq!(actual, array(&row, "bilinear_2_3_ark"));
}

#[test]
fn a_pairing_with_the_g1_point_at_infinity_is_the_g1_infinity_row() {
    let row = row(foreign::BLS12_381_PAIRING, "generator");
    let infinity = g1::Point { x: Fp::ZERO, y: Fp::ZERO, infinity: true };
    assert_eq!(pair(&infinity, &g2_point(G2_GENERATOR)), array(&row, "g1_infinity_ark"));
}

#[test]
fn a_pairing_with_the_g2_point_at_infinity_is_the_g2_infinity_row() {
    let row = row(foreign::BLS12_381_PAIRING, "generator");
    let infinity = g2::Point { x: Fp2::ZERO, y: Fp2::ZERO, infinity: true };
    assert_eq!(pair(&g1_point(G1_GENERATOR), &infinity), array(&row, "g2_infinity_ark"));
}

#[test]
fn the_pairing_of_the_generators_is_the_final_row() {
    let row = row(foreign::BLS12_381_PAIRING, "generator");
    assert_eq!(pair(&g1_point(G1_GENERATOR), &g2_point(G2_GENERATOR)), array(&row, "final_ark"));
}

#[test]
fn pairings_of_swapped_multiples_compare_equal_and_others_do_not() {
    let mut scratch = SecretScratch::ZERO;
    let (g1_double, g1_triple) = (g1_point("double_generator"), g1_point("triple_generator"));
    let (g2_double, g2_triple) = (g2_point("double_generator"), g2_point("triple_generator"));
    let swapped =
        pairing::equal_pairs(&g1_double, &g2_triple, &g1_triple, &g2_double, &mut scratch);
    assert_eq!(swapped, Ok(true));
    let other = pairing::equal_pairs(&g1_double, &g2_triple, &g1_double, &g2_double, &mut scratch);
    assert_eq!(other, Ok(false));
}
