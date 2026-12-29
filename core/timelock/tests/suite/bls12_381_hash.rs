//! The hash to G1 of RFC 9380 against the `bls12_381_hash_to_curve_parameters`,
//! `bls12_381_hash_to_g1` and `bls12_381_hash_to_g1_intermediate` tables of `vectors::foreign`,
//! step by step for the rows of the RFC and of the drand quicknet tag.

use bittensor_timelock::bls12_381::field::{self, Fp};
use bittensor_timelock::bls12_381::group::g1;
use bittensor_timelock::bls12_381::hash_to_g1;
use bittensor_timelock::bls12_381::jacobian::{Arithmetic as _, PublicField as _};
use vectors::foreign;
use vectors::table::{Row, Table};

/// The domain separation tag of the G1 test vectors of RFC 9380.
const RFC_DST: &[u8; 50] = b"QUUX-V01-CS02-with-BLS12381G1_XMD:SHA-256_SSWU_RO_";

/// The domain separation tag of drand quicknet signatures.
const QUICKNET_DST: &[u8; 43] = b"BLS_SIG_BLS12381G1_XMD:SHA-256_SSWU_RO_NUL_";

/// The row of `table` whose id is `id`.
fn row(table: Table, id: &str) -> Row {
    table
        .rows()
        .find(|row| row.get("id").expect("the table has ids").as_str() == id)
        .expect("the row exists")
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

/// The unsigned integer cell `field` of `row`.
fn unsigned(row: &Row, field: &str) -> u128 {
    row.get(field)
        .expect("the table has the field")
        .parse_unsigned()
        .expect("the cell is an integer")
}

/// The message of `row`, after checking that its tag is `domain_tag`.
fn message<const N: usize>(row: &Row, domain_tag: &[u8; N]) -> Vec<u8> {
    assert_eq!(bytes(row, "dst"), domain_tag);
    bytes(row, "message")
}

/// Asserts that the encoding of `actual` is the cell `field_name` of `row`.
fn assert_fp(row: &Row, field_name: &str, actual: &Fp) {
    assert_eq!(actual.encode(), array::<{ field::FP_BYTES }>(row, field_name), "{field_name}");
}

/// Asserts that the affine point of `point` has the coordinates `{name}_x` and `{name}_y` of `row`.
fn assert_affine(row: &Row, name: &str, point: &g1::Projective) {
    let affine = point.affine();
    assert_fp(row, &format!("{name}_x"), &affine.x);
    assert_fp(row, &format!("{name}_y"), &affine.y);
}

/// Asserts that the hash of the message of `row` under `domain_tag` is its output and its
/// compressed point.
fn assert_hash<const N: usize>(row: &Row, domain_tag: &[u8; N]) {
    let output = hash_to_g1::hash(&message(row, domain_tag), domain_tag);
    assert_fp(row, "output_x", &output.point().x);
    assert_fp(row, "output_y", &output.point().y);
    let compressed = g1::decode_compressed(&bytes(row, "compressed")).unwrap();
    assert!(compressed.point().eql(output.point()));
}

/// Asserts the uniform bytes and the two field elements of the intermediate row `id`.
fn assert_fields<const N: usize>(id: &str, domain_tag: &[u8; N]) {
    let row = row(foreign::BLS12_381_HASH_TO_G1_INTERMEDIATE, id);
    let message = message(&row, domain_tag);
    let mut uniform = [0; hash_to_g1::UNIFORM_BYTES];
    hash_to_g1::expand_message_xmd(&message, domain_tag, &mut uniform);
    assert_eq!(uniform, array::<{ hash_to_g1::UNIFORM_BYTES }>(&row, "xmd"));
    let [u0, u1] = hash_to_g1::hash_to_field(&message, domain_tag);
    assert_fp(&row, "u0", &u0);
    assert_fp(&row, "u1", &u1);
}

/// Asserts the points of the isogenous curve and of G1 of the intermediate row `id`.
fn assert_maps<const N: usize>(id: &str, domain_tag: &[u8; N]) {
    let row = row(foreign::BLS12_381_HASH_TO_G1_INTERMEDIATE, id);
    let [u0, u1] = hash_to_g1::hash_to_field(&message(&row, domain_tag), domain_tag);
    let swu = [hash_to_g1::map_to_isogenous(&u0), hash_to_g1::map_to_isogenous(&u1)];
    // reason: both arrays hold two entries, one for each element of the field.
    for (name, point) in ["swu0", "swu1"].into_iter().zip(&swu) {
        let z_inverse = point.z.inverse().unwrap();
        assert_fp(&row, &format!("{name}_x"), &point.x.mul(&z_inverse));
        assert_fp(&row, &format!("{name}_y"), &point.y.mul(&z_inverse));
    }
    let [q0, q1] = swu.map(|point| hash_to_g1::isogeny(&point));
    assert_affine(&row, "q0", &q0);
    assert_affine(&row, "q1", &q1);
    assert_affine(&row, "sum", &q0.add(&q1));
}

#[test]
fn the_suite_parameters_are_those_of_the_parameter_row() {
    let row = row(foreign::BLS12_381_HASH_TO_CURVE_PARAMETERS, "bls12381g1_xmd_sha256_sswu_ro");
    assert_eq!(unsigned(&row, "xmd_len_per_element"), 64);
    assert_eq!(unsigned(&row, "xmd_count"), 2);
    assert_eq!(u128::try_from(hash_to_g1::UNIFORM_BYTES).unwrap(), 64 * 2);
    assert_fp(&row, "swu_a", &hash_to_g1::SWU_A);
    assert_fp(&row, "swu_b", &hash_to_g1::SWU_B);
    assert_fp(&row, "swu_z", &hash_to_g1::SWU_Z);
}

#[test]
fn expansion_and_hash_to_field_match_the_intermediate_rows() {
    assert_fields("rfc_abc", RFC_DST);
    assert_fields("quicknet_round_1000", QUICKNET_DST);
}

#[test]
fn the_swu_map_and_the_isogeny_match_the_intermediate_rows() {
    assert_maps("rfc_abc", RFC_DST);
    assert_maps("quicknet_round_1000", QUICKNET_DST);
}

#[test]
fn the_hash_matches_the_output_of_the_intermediate_rows() {
    assert_hash(&row(foreign::BLS12_381_HASH_TO_G1_INTERMEDIATE, "rfc_abc"), RFC_DST);
    assert_hash(
        &row(foreign::BLS12_381_HASH_TO_G1_INTERMEDIATE, "quicknet_round_1000"),
        QUICKNET_DST,
    );
}

#[test]
fn the_hash_matches_the_rfc_and_quicknet_rows() {
    assert_hash(&row(foreign::BLS12_381_HASH_TO_G1, "rfc_empty"), RFC_DST);
    assert_hash(&row(foreign::BLS12_381_HASH_TO_G1, "rfc_abcdef0123456789"), RFC_DST);
    assert_hash(&row(foreign::BLS12_381_HASH_TO_G1, "quicknet_message_64"), QUICKNET_DST);
}
