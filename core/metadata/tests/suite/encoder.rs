//! Leaf encodings at their exact boundaries, against a registry of synthetic types.

use bittensor_metadata::decode::QueryError;
use bittensor_metadata::encoder::{self, EncodeError};
use bittensor_metadata::query;
use bittensor_metadata::registry::bits::{BitOrder, BitSequenceDef, BitSequenceFormat, BitStore};
use bittensor_metadata::registry::{Primitive, TypeId};
use bittensor_metadata::value::{self, BitSequenceInput, Scalar, WalkError, walk};
use bittensor_scale::compact;

use crate::builder::{self, Registry};

fn id(index: u32) -> TypeId {
    TypeId::new(index)
}

/// The leaf types of the bit-sequence tests, by id: path segments and definition.
fn registry(types: &[(&[&[u8]], Vec<u8>)]) -> Registry {
    // reason: the ids count up from 0 without end, one for each type.
    let encoded = types
        .iter()
        .zip(0_u32..)
        .map(|((path, definition), index)| (index, builder::portable_type(index, path, definition)))
        .collect();
    Registry::new(encoded)
}

fn order(name: &[u8]) -> (&'static [&'static [u8]], Vec<u8>) {
    let path: &'static [&'static [u8]] = match name {
        b"Lsb0" => &[b"bitvec", b"order", b"Lsb0"],
        b"Msb0" => &[b"bitvec", b"order", b"Msb0"],
        _ => &[b"bitvec", b"order", b"Other"],
    };
    (path, builder::tuple(&[]))
}

/// The leaf types of the round-trip tests: `char` at 0, a bit sequence of `u8` in `Lsb0` at 1,
/// then the stores and orders it and the other formats name.
fn round_trip_registry() -> Registry {
    registry(&[
        (&[b"char"], builder::primitive(Primitive::Char)),
        (&[b"Bits"], builder::bit_sequence(2, 3)),
        (&[b"u8"], builder::primitive(Primitive::U8)),
        order(b"Lsb0"),
        (&[b"bool"], builder::primitive(Primitive::Bool)),
        order(b"Other"),
        order(b"Msb0"),
        (&[b"u16"], builder::primitive(Primitive::U16)),
        (&[b"u32"], builder::primitive(Primitive::U32)),
        (&[b"u64"], builder::primitive(Primitive::U64)),
    ])
}

/// Requires one set bit stored in `store` at `store_id` and ordered by `order` at `order_id`
/// to decode in place.
fn check_one_bit(resolver: &Registry, store: (u32, BitStore), order: (u32, BitOrder)) {
    let mut encoded = [0_u8; 9];
    encoded[0] = 4;
    let set = if order.1 == BitOrder::Lsb0 { 1 } else { store.1.byte_len() };
    encoded[set] = if order.1 == BitOrder::Lsb0 { 1 } else { 0x80 };
    let wire = &encoded[..=store.1.byte_len()];
    let definition = BitSequenceDef { store_type: id(store.0), order_type: id(order.0) };
    let (decoded, rest) = value::decode_bit_sequence(&resolver, definition, wire).unwrap();
    assert_eq!(decoded.format, BitSequenceFormat { store: store.1, order: order.1 });
    assert_eq!(decoded.bit_len, 1);
    assert_eq!(decoded.bytes, &wire[1..]);
    assert_eq!(rest, &[0_u8; 0]);
}

/// Requires `encoded` to decode as the `bit_len` bits `bytes` of `u8` in `Lsb0`, and to be
/// what encoding them writes.
fn check_bits_round_trip(resolver: &Registry, bits: &BitSequenceInput<'_>, encoded: &[u8]) {
    let definition = BitSequenceDef { store_type: id(2), order_type: id(3) };
    let (decoded, rest) = value::decode_bit_sequence(&resolver, definition, encoded).unwrap();
    assert_eq!(decoded.bit_len, bits.bit_len);
    assert_eq!((decoded.store_type, decoded.order_type), (id(2), id(3)));
    assert_eq!(decoded.bytes, bits.bytes);
    assert_eq!(rest, &[0_u8; 0]);
    let format = query::bit_sequence_format(&resolver, definition).unwrap();
    let mut output = [0xA5_u8; 16];
    let input = BitSequenceInput { bit_len: decoded.bit_len, bytes: decoded.bytes };
    let written = encoder::encode_bit_sequence(format, &input, &mut output).unwrap();
    assert_eq!(&output[..written], encoded);
}

#[test]
fn char_values_round_trip_at_exact_boundaries() {
    let types = round_trip_registry();
    let resolver = &types;
    for character in ['\0', 'A', char::MAX] {
        let mut encoded = [0_u8; 4];
        assert_eq!(
            encoder::encode_primitive(Primitive::Char, &Scalar::Char(character), &mut encoded),
            Ok(4)
        );
        let mut short = [0xA5_u8; 3];
        assert_eq!(
            encoder::encode_primitive(Primitive::Char, &Scalar::Char(character), &mut short),
            Err(EncodeError::OutputTooSmall { required: 4 })
        );
        assert_eq!(short, [0xA5; 3]);
        assert_eq!(
            value::decode_primitive(Primitive::Char, &encoded),
            Ok((Scalar::Char(character), &[][..]))
        );
    }
    for len in 0..4 {
        let short = &[0x41_u8, 0, 0, 0][..len];
        assert_eq!(value::decode_primitive(Primitive::Char, short), Err(WalkError::Malformed));
    }
    for invalid in [[0, 0xD8, 0, 0], [0, 0, 0x11, 0]] {
        assert_eq!(value::decode_primitive(Primitive::Char, &invalid), Err(WalkError::Malformed));
    }
    assert_eq!(walk::validate(&resolver, id(0), &[0x41, 0, 0, 0, 0]), Err(WalkError::Malformed));
}

#[test]
fn bit_sequence_values_round_trip_at_exact_boundaries() {
    let types = round_trip_registry();
    let resolver = &types;
    let stores = [(2, BitStore::U8), (7, BitStore::U16), (8, BitStore::U32), (9, BitStore::U64)];
    for store in stores {
        check_one_bit(resolver, store, (3, BitOrder::Lsb0));
        check_one_bit(resolver, store, (6, BitOrder::Msb0));
    }
    check_bits_round_trip(resolver, &BitSequenceInput { bit_len: 0, bytes: &[] }, &[0]);
    let nine = BitSequenceInput { bit_len: 9, bytes: &[0xFF, 0x01] };
    check_bits_round_trip(resolver, &nine, &[0x24, 0xFF, 0x01]);
}

/// The types of the malformed-class tests: a bit sequence of `u8` in `Lsb0` at 0, then the
/// store and orders it and the invalid formats name.
fn malformed_registry() -> Registry {
    registry(&[
        (&[b"Bits"], builder::bit_sequence(1, 2)),
        (&[b"u8"], builder::primitive(Primitive::U8)),
        order(b"Lsb0"),
        (&[b"bool"], builder::primitive(Primitive::Bool)),
        order(b"Other"),
    ])
}

#[test]
fn bit_sequence_malformed_classes_are_exact_and_failure_atomic() {
    let types = malformed_registry();
    let resolver = &types;
    let invalid = [
        BitSequenceDef { store_type: id(3), order_type: id(2) },
        BitSequenceDef { store_type: id(1), order_type: id(4) },
    ];
    for definition in invalid {
        assert_eq!(
            value::decode_bit_sequence(&resolver, definition, &[0]),
            Err(WalkError::Malformed)
        );
        assert_eq!(query::bit_sequence_format(&resolver, definition), Err(QueryError::Malformed));
    }
    let malformed: [&[u8]; 7] = [
        &[],
        &[0x05, 0x00, 0x01],
        &[0x24],
        &[0x24, 0xFF],
        &[0x24, 0xFF, 0x81],
        &[0x04, 0x02],
        &[0x24, 0xFF, 0x01, 0],
    ];
    for encoded in malformed {
        assert_eq!(walk::validate(&resolver, id(0), encoded), Err(WalkError::Malformed));
    }
    let definition = BitSequenceDef { store_type: id(1), order_type: id(2) };
    let format = query::bit_sequence_format(&resolver, definition).unwrap();
    for bytes in [&[0xFF][..], &[0xFF, 0x81]] {
        let mut output = [0xA5_u8; 8];
        let input = BitSequenceInput { bit_len: 9, bytes };
        assert_eq!(
            encoder::encode_bit_sequence(format, &input, &mut output),
            Err(EncodeError::InvalidValue)
        );
        assert_eq!(output, [0xA5; 8]);
    }
}

#[test]
fn bit_sequence_length_is_exact_at_the_bit_limit() {
    let types = malformed_registry();
    let resolver = &types;
    let format = BitSequenceFormat { store: BitStore::U8, order: BitOrder::Lsb0 };
    let definition = BitSequenceDef { store_type: id(1), order_type: id(2) };
    let mut boundary = vec![0_u8; 0x400_0004];
    assert_eq!(compact::encode_into(0x1FFF_FFFF_u128, &mut boundary[..4]), Ok(4));
    let longest = BitSequenceInput { bit_len: 0x1FFF_FFFF, bytes: &boundary[4..] };
    assert_eq!(encoder::bit_sequence_len(format, &longest), Ok(0x400_0004));
    let (decoded, rest) = value::decode_bit_sequence_format(format, definition, &boundary).unwrap();
    assert_eq!((decoded.bit_len, decoded.bytes.len()), (0x1FFF_FFFF, 0x400_0000));
    assert_eq!(decoded.bytes.as_ptr(), boundary[4..].as_ptr());
    assert_eq!(rest, &[0_u8; 0]);
    assert_eq!(compact::encode_into(0x2000_0000_u128, &mut boundary[..4]), Ok(4));
    let past = BitSequenceInput { bit_len: 0x2000_0000, bytes: &boundary[4..] };
    assert_eq!(encoder::bit_sequence_len(format, &past), Err(EncodeError::InvalidValue));
    assert_eq!(walk::validate(&resolver, id(0), &boundary), Err(WalkError::Malformed));
}
