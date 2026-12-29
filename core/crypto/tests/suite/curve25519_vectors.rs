//! Every row of the field, scalar and ristretto255 tables of
//! `vectors::crypto`.

use bittensor_crypto::curve25519::field::FieldElement;
use bittensor_crypto::curve25519::ristretto::{Ristretto255, RistrettoDecodeError};
use bittensor_crypto::curve25519::scalar::CanonicalScalar;
use vectors::table::Row;

/// The 32 bytes of the hex cell `field` of `row`.
fn bytes(row: &Row, field: &str) -> [u8; 32] {
    row.get(field)
        .expect("the table has the field")
        .parse_bytes()
        .expect("the cell holds 32 hex bytes")
}

/// The boolean cell `field` of `row`.
fn flag(row: &Row, field: &str) -> bool {
    match row.get(field).expect("the table has the field").as_str() {
        "true" => true,
        "false" => false,
        other => panic!("{other} is not a boolean"),
    }
}

#[test]
fn field_rows_reduce_and_validate_as_recorded() {
    for row in vectors::crypto::CURVE25519_FIELD.rows() {
        let input = bytes(&row, "input");
        assert_eq!(
            FieldElement::from_bytes(&input).encode(),
            bytes(&row, "reduced"),
            "{input:02x?}"
        );
        assert_eq!(FieldElement::decode(&input).is_some(), flag(&row, "canonical"), "{input:02x?}");
        let mut low_bits = input;
        low_bits[31] &= 0x7F;
        let canonical_ignoring_top_bit = FieldElement::decode(&low_bits).is_some();
        assert_eq!(
            canonical_ignoring_top_bit,
            flag(&row, "canonical_ignore_top_bit"),
            "{input:02x?}"
        );
    }
}

#[test]
fn scalar_rows_reduce_and_validate_as_recorded() {
    for row in vectors::crypto::CURVE25519_SCALAR.rows() {
        let input = bytes(&row, "input");
        let reduced = CanonicalScalar::add(&input, &[0; 32]);
        assert_eq!(*reduced.expose_secret(), bytes(&row, "reduced"), "{input:02x?}");
        assert_eq!(
            CanonicalScalar::decode(&input).is_some(),
            flag(&row, "canonical"),
            "{input:02x?}"
        );
    }
}

#[test]
fn ristretto255_multiples_of_the_generator_encode_as_recorded() {
    for row in vectors::crypto::RISTRETTO255.rows() {
        let multiple =
            row.get("scalar").expect("the table has the field").parse_unsigned().unwrap();
        let mut scalar_bytes = [0_u8; 32];
        scalar_bytes[0] = u8::try_from(multiple).expect("the multiples are below 256");
        let scalar = CanonicalScalar::decode(&scalar_bytes).unwrap();
        let encoded = bytes(&row, "encoded");
        let mut product = Ristretto255::IDENTITY;
        assert!(Ristretto255::mul_base(&scalar, &mut product), "{multiple}");
        assert_eq!(product.encode(), encoded, "{multiple}");
        assert_eq!(Ristretto255::decode(&encoded).unwrap().encode(), encoded, "{multiple}");
    }
}

#[test]
fn ristretto255_invalid_encodings_are_rejected_for_the_recorded_reason() {
    for table in
        [&vectors::crypto::RISTRETTO255_INVALID, &vectors::crypto::RISTRETTO255_INVALID_ADDITIONAL]
    {
        for row in table.rows() {
            let encoded = bytes(&row, "encoded");
            let expected = match row.get("expected").expect("the table has the field").as_str() {
                "NonCanonical" => RistrettoDecodeError::NonCanonical,
                "InvalidEncoding" => RistrettoDecodeError::InvalidEncoding,
                other => panic!("{other} is not a rejection"),
            };
            assert_eq!(
                Ristretto255::decode(&encoded).map(|element| element.encode()),
                Err(expected),
                "{encoded:02x?}"
            );
        }
    }
}
