//! Every row of the compact, primitive and sequence tables encodes to its bytes and decodes back,
//! consuming every byte.

use core::fmt::Debug;

use bittensor_scale::{compact, primitive, sequence};
use vectors::regression;
use vectors::table::{Cell, Row};

/// The bytes of a hex cell.
fn bytes(cell: Cell) -> Vec<u8> {
    let mut output = vec![0; cell.byte_len()];
    cell.parse_bytes_into(&mut output).expect("the table holds hex bytes");
    output
}

/// The cell of `field` in `row`.
fn field(row: &Row, name: &str) -> Cell {
    row.get(name).expect("the table has the field")
}

/// The unsigned integer of `cell`.
fn unsigned(cell: Cell) -> u128 {
    cell.parse_unsigned().expect("the value is unsigned")
}

/// The signed integer of `cell`.
fn signed(cell: Cell) -> i128 {
    cell.parse_signed().expect("the value is signed")
}

/// Encodes `value` with the primitive encoder into an exact buffer.
fn encode_primitive<T: primitive::Primitive>(value: T) -> Vec<u8> {
    let mut output = vec![0; size_of::<T::Wire>()];
    let written =
        primitive::encode_into(value, &mut output).expect("the buffer holds the wire width");
    assert_eq!(written, output.len());
    output
}

/// Asserts that `encoded` decodes to `value` and consumes every byte.
fn assert_decodes<T: primitive::Primitive + PartialEq + Debug>(encoded: &[u8], value: T) {
    assert_eq!(primitive::decode::<T>(encoded), Ok((value, &[][..])));
}

#[test]
fn compact_rows_encode_and_decode() {
    for row in vectors::scale::COMPACT.rows() {
        let value = field(&row, "value").parse_unsigned().expect("the value is unsigned");
        let expected = bytes(field(&row, "bytes"));
        assert_eq!(compact::byte_len(value), expected.len());
        let mut output = vec![0; expected.len()];
        assert_eq!(compact::encode_into(value, &mut output), Ok(expected.len()));
        assert_eq!(output, expected);
        assert_eq!(compact::decode::<u128>(&expected), Ok((value, &[][..])));
    }
}

#[test]
fn primitive_rows_encode_and_decode() {
    for row in vectors::scale::PRIMITIVE.rows() {
        let value = field(&row, "value");
        let expected = bytes(field(&row, "bytes"));
        match field(&row, "type").as_str() {
            "bool" => {
                let truth = value.as_str() == "true";
                assert_eq!(primitive::decode_bool(&expected), Ok((truth, &[][..])));
                assert_eq!(expected, [u8::from(truth)]);
            }
            "u8" => {
                let number = u8::try_from(unsigned(value)).expect("the value fits");
                assert_eq!(encode_primitive(number), expected);
                assert_decodes(&expected, number);
            }
            "i8" => {
                let number = i8::try_from(signed(value)).expect("the value fits");
                assert_eq!(encode_primitive(number), expected);
                assert_decodes(&expected, number);
            }
            "u16" => {
                let number = u16::try_from(unsigned(value)).expect("the value fits");
                assert_eq!(encode_primitive(number), expected);
                assert_decodes(&expected, number);
            }
            "i16" => {
                let number = i16::try_from(signed(value)).expect("the value fits");
                assert_eq!(encode_primitive(number), expected);
                assert_decodes(&expected, number);
            }
            "u32" => {
                let number = u32::try_from(unsigned(value)).expect("the value fits");
                assert_eq!(encode_primitive(number), expected);
                assert_decodes(&expected, number);
            }
            "i32" => {
                let number = i32::try_from(signed(value)).expect("the value fits");
                assert_eq!(encode_primitive(number), expected);
                assert_decodes(&expected, number);
            }
            "u64" => {
                let number = u64::try_from(unsigned(value)).expect("the value fits");
                assert_eq!(encode_primitive(number), expected);
                assert_decodes(&expected, number);
            }
            other => panic!("no primitive type {other}"),
        }
    }
}

#[test]
fn sequence_rows_encode_and_decode() {
    for row in vectors::scale::SEQUENCE.rows() {
        let value = bytes(field(&row, "value"));
        let expected = bytes(field(&row, "bytes"));
        let mut output = vec![0; expected.len()];
        assert_eq!(sequence::encode_bytes_into(&value, &mut output), Ok(expected.len()));
        assert_eq!(output, expected);
        assert_eq!(sequence::decode_bytes(&expected), Ok((value.as_slice(), &[][..])));
    }
}

#[test]
fn regression_compact_rows_encode_and_decode() {
    for row in regression::COMPACT.rows() {
        let value = field(&row, "value").parse_unsigned().expect("the value is unsigned");
        let expected = bytes(field(&row, "expected"));
        let mut output = vec![0; compact::byte_len(value)];
        assert_eq!(compact::encode_into(value, &mut output), Ok(expected.len()));
        assert_eq!(output, expected);
        assert_eq!(compact::decode::<u128>(&expected), Ok((value, &[][..])));
    }
}
