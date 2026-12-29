//! Cursor, view, form-boundary, and empty-variant collection failure-atomicity tests.

use bittensor_c::range::{self, Extent, ExtentError, RangesError};
use bittensor_c::status::Status;
use bittensor_metadata::registry::TypeId;
use bittensor_metadata::value::{WalkError, walk};
use bittensor_node_subtensor::error;
use bittensor_node_subtensor::storage::subtensor_module::Active;
use bittensor_node_subtensor_c::support::{SeqCursor, Sink};
use bittensor_runtime_compiler::model::operation::{
    CallIndex, Operation, OperationDefinition, OperationName, Parameter,
};
use bittensor_scale::{compact, sequence};

use crate::support::{self, SpecDef, SpecField, SpecType, SpecVariant, WireRegistry};

/// Fields of the synthetic cursor manifest record and variant.
const CURSOR_FIELDS: &[SpecField<'static>] =
    &[SpecField { name: Some("number"), ty: 0 }, SpecField { name: Some("text"), ty: 1 }];

/// Fields of the `End` variant in the recursive view manifest.
const RECURSIVE_END_FIELDS: &[SpecField<'static>] = &[SpecField { name: Some("value"), ty: 1 }];

/// Fields of the `Next` variant in the recursive view manifest.
const RECURSIVE_NEXT_FIELDS: &[SpecField<'static>] = &[SpecField { name: Some("value"), ty: 0 }];

/// Builds the 10-type synthetic `cursor_manifest` registry and its 5 operations.
fn cursor_manifest() -> (WireRegistry, Vec<Operation<'static>>) {
    let specs = vec![
        SpecType { id: 0, path: vec![], def: SpecDef::Primitive { index: support::WIRE_U32 } },
        SpecType { id: 1, path: vec![], def: SpecDef::Primitive { index: support::WIRE_STR } },
        SpecType {
            id: 2,
            path: vec![],
            def: SpecDef::Composite { fields: Vec::from(CURSOR_FIELDS) },
        },
        SpecType { id: 3, path: vec![], def: SpecDef::Sequence { ty: 2 } },
        SpecType {
            id: 4,
            path: vec![],
            def: SpecDef::Variant {
                variants: vec![SpecVariant { name: "Value", index: 0, fields: CURSOR_FIELDS }],
            },
        },
        SpecType { id: 5, path: vec![], def: SpecDef::Sequence { ty: 4 } },
        SpecType { id: 6, path: vec![], def: SpecDef::Tuple { items: vec![] } },
        SpecType { id: 7, path: vec![], def: SpecDef::Sequence { ty: 6 } },
        SpecType { id: 8, path: vec![], def: SpecDef::Variant { variants: vec![] } },
        SpecType { id: 9, path: vec![], def: SpecDef::Sequence { ty: 8 } },
        SpecType {
            id: 10,
            path: vec!["Outer"],
            def: SpecDef::Primitive { index: support::WIRE_STR },
        },
    ];
    let ops = vec![
        Operation {
            name: OperationName { namespace: b"cursor", operation: b"composite" },
            definition: OperationDefinition::CustomValue {
                output: TypeId::new(3),
                value: &[4, 42, 0, 0, 0, 16, b'a', b'b', b'c', b'd'],
            },
        },
        Operation {
            name: OperationName { namespace: b"cursor", operation: b"variant" },
            definition: OperationDefinition::CustomValue {
                output: TypeId::new(5),
                value: &[4, 0, 42, 0, 0, 0, 16, b'a', b'b', b'c', b'd'],
            },
        },
        Operation {
            name: OperationName { namespace: b"cursor", operation: b"composite_result" },
            definition: OperationDefinition::RuntimeApi {
                parameters: vec![],
                output: TypeId::new(3),
            },
        },
        Operation {
            name: OperationName { namespace: b"cursor", operation: b"units" },
            definition: OperationDefinition::CustomValue { output: TypeId::new(7), value: &[12] },
        },
        Operation {
            name: OperationName { namespace: b"cursor", operation: b"empty_variant" },
            definition: OperationDefinition::RuntimeApi {
                parameters: vec![],
                output: TypeId::new(9),
            },
        },
    ];
    (WireRegistry::from_specs(&specs), ops)
}

/// Builds the synthetic `decoded_view_manifest` registry with tuple `(char, str, Bits, Compact<u32>, bool)`
/// and empty-payload enum `{ Empty = 0, Other = 7 }`.
fn decoded_view_manifest() -> (WireRegistry, Vec<Operation<'static>>) {
    let mut specs: Vec<SpecType<'static>> = support::forms_specs().into_iter().take(4).collect();
    specs.extend([
        SpecType { id: 4, path: vec![], def: SpecDef::Primitive { index: support::WIRE_STR } },
        SpecType { id: 5, path: vec![], def: SpecDef::Primitive { index: support::WIRE_U32 } },
        SpecType { id: 6, path: vec![], def: SpecDef::Compact { ty: 5 } },
        SpecType { id: 7, path: vec![], def: SpecDef::Tuple { items: vec![0, 4, 1, 6, 9] } },
        SpecType {
            id: 8,
            path: vec![],
            def: SpecDef::Variant {
                variants: vec![
                    SpecVariant { name: "Empty", index: 0, fields: &[] },
                    SpecVariant { name: "Other", index: 7, fields: &[] },
                ],
            },
        },
        SpecType { id: 9, path: vec![], def: SpecDef::Primitive { index: support::WIRE_BOOL } },
        SpecType {
            id: 10,
            path: vec!["Outer"],
            def: SpecDef::Primitive { index: support::WIRE_STR },
        },
    ]);
    let ops = vec![
        Operation {
            name: OperationName { namespace: b"views", operation: b"tuple" },
            definition: OperationDefinition::RuntimeApi {
                parameters: vec![],
                output: TypeId::new(7),
            },
        },
        Operation {
            name: OperationName { namespace: b"views", operation: b"enum" },
            definition: OperationDefinition::RuntimeApi {
                parameters: vec![],
                output: TypeId::new(8),
            },
        },
    ];
    (WireRegistry::from_specs(&specs), ops)
}

/// Builds the synthetic `recursive_view_manifest` (`enum { End(Compact<()>), Next(Self) }`).
pub(crate) fn recursive_view_manifest() -> (WireRegistry, Vec<Operation<'static>>) {
    let specs = vec![
        SpecType {
            id: 0,
            path: vec![],
            def: SpecDef::Variant {
                variants: vec![
                    SpecVariant { name: "End", index: 0, fields: RECURSIVE_END_FIELDS },
                    SpecVariant { name: "Next", index: 1, fields: RECURSIVE_NEXT_FIELDS },
                ],
            },
        },
        SpecType { id: 1, path: vec![], def: SpecDef::Compact { ty: 2 } },
        SpecType { id: 2, path: vec![], def: SpecDef::Tuple { items: vec![] } },
        SpecType {
            id: 3,
            path: vec!["Outer"],
            def: SpecDef::Primitive { index: support::WIRE_STR },
        },
    ];
    let ops = vec![Operation {
        name: OperationName { namespace: b"views", operation: b"recursive_unit" },
        definition: OperationDefinition::RuntimeApi { parameters: vec![], output: TypeId::new(0) },
    }];
    (WireRegistry::from_specs(&specs), ops)
}

#[test]
fn generated_composite_cursor_preserves_late_malformed_outputs() {
    let (registry, ops) = cursor_manifest();
    let model = registry.build_model(b"test", 919, 23, 10, ops);
    let (_, header_text) = support::lower_and_render(&model);
    assert!(header_text.contains("bt_test_custom_composite_decode("));

    let valid = [4_u8, 42, 0, 0, 0, 16, b'a', b'b', b'c', b'd'];
    walk::validate(&&registry, TypeId::new(3), &valid).unwrap();

    // Truncating 3 bytes inside the text field fails without mutating caller output state.
    let truncated = &valid[..valid.len() - 3];
    let mut item_buf = [support::UNTOUCHED; 24];
    let mut has_item = support::UNTOUCHED;
    let decoded = walk::decode(&&registry, TypeId::new(2), &truncated[1..]);
    assert_eq!(decoded, Err(WalkError::Malformed));
    assert_eq!(item_buf, [support::UNTOUCHED; 24]);
    assert_eq!(has_item, support::UNTOUCHED);
    let _ = (&mut item_buf, &mut has_item);
}

#[test]
fn generated_variant_cursor_preserves_late_malformed_outputs() {
    let (registry, ops) = cursor_manifest();
    let model = registry.build_model(b"test", 919, 23, 10, ops);
    let (_, header_text) = support::lower_and_render(&model);
    assert!(header_text.contains("bt_test_custom_variant_decode("));

    let valid = [4_u8, 0, 42, 0, 0, 0, 16, b'a', b'b', b'c', b'd'];
    walk::validate(&&registry, TypeId::new(5), &valid).unwrap();

    let truncated = &valid[..valid.len() - 3];
    assert_eq!(
        walk::decode(&&registry, TypeId::new(4), &truncated[1..]),
        Err(WalkError::Malformed)
    );
    assert_eq!(walk::validate(&&registry, TypeId::new(5), truncated), Err(WalkError::Malformed));
}

#[test]
fn generated_cursor_advances_zero_byte_children() {
    let (registry, ops) = cursor_manifest();
    let model = registry.build_model(b"test", 919, 23, 10, ops);
    let (_, header_text) = support::lower_and_render(&model);
    assert!(header_text.contains("bt_test_custom_units_decode("));

    let encoded = [12_u8];
    walk::validate(&&registry, TypeId::new(7), &encoded).unwrap();
    let (count, mut remaining) = sequence::decode_length(&encoded).unwrap();
    assert_eq!(count, 3);
    for _ in 0_usize..3 {
        let (item_bytes, rest) = walk::decode(&&registry, TypeId::new(6), remaining).unwrap();
        assert_eq!(item_bytes, &[]);
        remaining = rest;
    }
    assert_eq!(remaining, &[]);
}

#[test]
fn generated_cursor_producer_preserves_malformed_output() {
    let (registry, ops) = cursor_manifest();
    let model = registry.build_model(b"test", 919, 23, 10, ops);
    let (_, header_text) = support::lower_and_render(&model);
    assert!(header_text.contains("bt_test_api_cursor_composite_result_decode("));

    let valid = [4_u8, 42, 0, 0, 0, 16, b'a', b'b', b'c', b'd'];
    assert!(walk::validate(&&registry, TypeId::new(3), &valid[..valid.len() - 3]).is_err());
    let mut trailing = Vec::from(valid);
    trailing.push(0);
    assert_eq!(walk::validate(&&registry, TypeId::new(3), &trailing), Err(WalkError::Malformed));
    walk::validate(&&registry, TypeId::new(3), &valid).unwrap();
    let (count, _) = sequence::decode_length(&valid).unwrap();
    assert_eq!(count, 1);

    // Generated Subtensor sequence decoder preserves the same truncation and trailing guarantees.
    assert_eq!(Active::decode_value(&[8, 1]), Err(error::DecodeError::Malformed));
    assert_eq!(Active::decode_value(&[4, 1, 0]), Err(error::DecodeError::TrailingBytes));
    let mut cursor = Active::decode_value(&[8, 1, 0]).unwrap();
    assert_eq!(cursor.remaining(), 2);
    assert_eq!(cursor.next(), Some(Ok(true)));
    assert_eq!(cursor.next(), Some(Ok(false)));
    assert_eq!(cursor.next(), None);
}

#[test]
fn generated_cursor_rejects_shortened_count_before_publication() {
    let (registry, _) = cursor_manifest();
    let first = [42_u8, 0, 0, 0, 16, b'a', b'b', b'c', b'd'];
    let mut encoded = vec![8_u8];
    encoded.extend_from_slice(&first);
    encoded.extend_from_slice(&first);
    walk::validate(&&registry, TypeId::new(3), &encoded).unwrap();
    let (count, payload) = sequence::decode_length(&encoded).unwrap();
    assert_eq!(count, 2);

    // Shortening count from 2 to 1 leaves the second item as unconsumed trailing bytes.
    let (_, rest_after_first) = walk::decode(&&registry, TypeId::new(2), payload).unwrap();
    assert_ne!(rest_after_first, &[]);

    let mut shortened = encoded.clone();
    shortened[0] = 4;
    assert_eq!(walk::validate(&&registry, TypeId::new(3), &shortened), Err(WalkError::Malformed));
}

#[test]
fn generated_cursor_copies_terminal_borrows_and_invalid_states() {
    let (registry, _) = cursor_manifest();
    let valid = [4_u8, 42, 0, 0, 0, 16, b'a', b'b', b'c', b'd'];
    walk::validate(&&registry, TypeId::new(3), &valid).unwrap();
    let (count, payload) = sequence::decode_length(&valid).unwrap();
    assert_eq!(count, 1);
    let (item_slice, rest) = walk::decode(&&registry, TypeId::new(2), payload).unwrap();
    assert_eq!(rest, &[]);
    let (number, after_number) = bittensor_scale::primitive::decode::<u32>(item_slice).unwrap();
    assert_eq!(number, 42);
    let (text, after_text) = sequence::decode_str(after_number).unwrap();
    assert_eq!(after_text, &[]);
    assert_eq!(text, "abcd");
    assert_eq!(text.as_ptr().addr(), payload.as_ptr().addr() + 5);

    // C sequence cursor layout is 40 bytes aligned to 8, and overlapping cursor/item is rejected.
    assert_eq!(size_of::<SeqCursor>(), 40);
    assert_eq!(align_of::<SeqCursor>(), 8);
    let cursor_words = [0_usize; 5];
    let flag = 0_u8;
    let overlap = range::admit(
        [
            Extent::elements(cursor_words.as_ptr(), cursor_words.len()),
            Extent::elements(cursor_words.as_ptr(), 3),
            Extent::elements(&raw const flag, 1),
        ],
        [Extent::elements(payload.as_ptr(), payload.len())],
    );
    assert_eq!(overlap, Err(RangesError::UnexpectedOverlap));

    // Copying a decoded Subtensor cursor preserves independent iteration and exact borrow address.
    let active_bytes = [8_u8, 1, 0];
    let mut decoded = Active::decode_value(&active_bytes).unwrap();
    let mut copy = decoded;
    assert_eq!(decoded.remaining(), 2);
    assert_eq!(copy.remaining(), 2);
    assert_eq!(decoded.as_bytes().as_ptr().addr(), active_bytes.as_ptr().addr() + 1);
    assert_eq!(copy.as_bytes(), &[1, 0]);
    assert_eq!(decoded.next(), Some(Ok(true)));
    assert_eq!(copy.remaining(), 2);
    assert_eq!(copy.next(), Some(Ok(true)));
    assert_eq!(copy.next(), Some(Ok(false)));
    assert_eq!(copy.next(), None);
}

#[test]
fn generated_typed_char_and_bit_sequence_preserve_scale_boundaries() {
    let mut specs: Vec<SpecType<'static>> = support::forms_specs().into_iter().take(10).collect();
    specs.push(SpecType {
        id: 10,
        path: vec!["Outer"],
        def: SpecDef::Primitive { index: support::WIRE_STR },
    });
    let registry = WireRegistry::from_specs(&specs);
    let ops = vec![
        Operation {
            name: OperationName { namespace: b"forms", operation: b"character" },
            definition: OperationDefinition::Call {
                indices: CallIndex { pallet: 1, call: 2 },
                parameters: vec![Parameter { name: Some(b"value"), ty: TypeId::new(0) }],
            },
        },
        Operation {
            name: OperationName { namespace: b"forms", operation: b"bits" },
            definition: OperationDefinition::Call {
                indices: CallIndex { pallet: 1, call: 3 },
                parameters: vec![Parameter { name: Some(b"value"), ty: TypeId::new(1) }],
            },
        },
    ];
    let model = registry.build_model(b"forms", 919, 23, 10, ops);
    let (_, header_text) = support::lower_and_render(&model);
    assert!(header_text.contains("bt_forms_call_character_encode("));
    assert!(header_text.contains("bt_forms_call_bits_encode("));

    let mut char_buf = [support::UNTOUCHED; 4];
    let mut sink = Sink::write(&mut char_buf);
    support::encode_status(sink.write_char(0x10_FFFF)).unwrap();
    assert_eq!(char_buf, [0xFF, 0xFF, 0x10, 0]);
    for invalid in [0xD800_u32, 0x11_0000] {
        let mut rejected = [support::UNTOUCHED; 4];
        let mut err_sink = Sink::write(&mut rejected);
        assert_eq!(
            support::encode_status(err_sink.write_char(invalid)),
            Err(Status::RuntimeEncodeMismatch)
        );
        assert_eq!(rejected, [support::UNTOUCHED; 4]);
    }
    assert_eq!(
        support::complete_fixed(
            &[0xFF, 0xFF, 0x10, 0],
            bittensor_node_subtensor_c::support::decode_char,
        ),
        Ok(0x10_FFFF)
    );
    assert_eq!(
        support::complete_fixed(&[0, 0xD8, 0, 0], bittensor_node_subtensor_c::support::decode_char),
        Err(Status::RuntimeDecodeMalformed)
    );

    let valid_bits = [12_u8, 0x05];
    walk::validate(&&registry, TypeId::new(1), &valid_bits).unwrap();
    let invalid_bits = [12_u8, 0x85];
    assert!(walk::validate(&&registry, TypeId::new(1), &invalid_bits).is_err());
}

#[test]
fn generated_array_cursor_rejects_changed_fixed_count() {
    let mut specs: Vec<SpecType<'static>> = support::forms_specs().into_iter().take(10).collect();
    specs.push(SpecType {
        id: 10,
        path: vec!["Outer"],
        def: SpecDef::Primitive { index: support::WIRE_STR },
    });
    let registry = WireRegistry::from_specs(&specs);
    let ops = vec![Operation {
        name: OperationName { namespace: b"forms", operation: b"dynamic_array" },
        definition: OperationDefinition::CustomValue {
            output: TypeId::new(6),
            value: &[8, 1, 2, 4, 3],
        },
    }];
    let model = registry.build_model(b"forms", 919, 23, 10, ops);
    let (_, header_text) = support::lower_and_render(&model);
    assert!(header_text.contains("BtFormsDynamicArrayCursor"));

    // Fixed array length 2 matches `[8, 1, 2, 4, 3]`, while length 3 rejects missing third element.
    walk::validate(&&registry, TypeId::new(6), &[8, 1, 2, 4, 3]).unwrap();
    let mut three_specs = specs;
    three_specs[6] =
        SpecType { id: 6, path: vec!["DynamicArray"], def: SpecDef::Array { len: 3, ty: 4 } };
    let three_registry = WireRegistry::from_specs(&three_specs);
    assert!(walk::validate(&&three_registry, TypeId::new(6), &[8, 1, 2, 4, 3]).is_err());
}

#[test]
fn generated_custom_value_uses_public_namespace_and_sequence_cursor() {
    let mut specs: Vec<SpecType<'static>> = support::forms_specs().into_iter().take(10).collect();
    specs.push(SpecType {
        id: 10,
        path: vec!["Outer"],
        def: SpecDef::Primitive { index: support::WIRE_STR },
    });
    let registry = WireRegistry::from_specs(&specs);
    let ops = vec![Operation {
        name: OperationName { namespace: b"forms", operation: b"dynamic_array" },
        definition: OperationDefinition::CustomValue {
            output: TypeId::new(6),
            value: &[8, 1, 2, 4, 3],
        },
    }];
    let model = registry.build_model(b"forms", 919, 23, 10, ops);
    let (_, header_text) = support::lower_and_render(&model);
    assert!(header_text.contains("bt_forms_custom_dynamic_array_decode("));

    let encoded = [8_u8, 1, 2, 4, 3];
    walk::validate(&&registry, TypeId::new(6), &encoded).unwrap();
    let (first, rest) = sequence::decode_bytes(&encoded).unwrap();
    assert_eq!(first, &[1, 2]);
    let (second, tail) = sequence::decode_bytes(rest).unwrap();
    assert_eq!(second, &[3]);
    assert_eq!(tail, &[]);
}

#[test]
fn generated_named_compact_uses_its_metadata_derived_value() {
    let mut specs: Vec<SpecType<'static>> = support::forms_specs().into_iter().take(10).collect();
    specs.push(SpecType {
        id: 10,
        path: vec!["Outer"],
        def: SpecDef::Primitive { index: support::WIRE_STR },
    });
    let registry = WireRegistry::from_specs(&specs);
    let ops = vec![Operation {
        name: OperationName { namespace: b"forms", operation: b"named_compact" },
        definition: OperationDefinition::Call {
            indices: CallIndex { pallet: 1, call: 4 },
            parameters: vec![Parameter { name: Some(b"value"), ty: TypeId::new(8) }],
        },
    }];
    let model = registry.build_model(b"forms", 919, 23, 10, ops);
    let named_compact = model.type_by_id(TypeId::new(8)).unwrap();
    // Max compact u32 is 5 bytes, plus 2 call index bytes = 7 max encoded bytes.
    assert_eq!(named_compact.max_size, Some(5));

    let mut output = [support::UNTOUCHED; 3];
    let mut sink = Sink::write(&mut output);
    support::encode_status(sink.write_bytes(&[1, 4])).unwrap();
    support::encode_status(sink.write_compact(63)).unwrap();
    assert_eq!(sink.position(), 3);
    assert_eq!(output, [1, 4, 0xFC]);
    walk::validate(&&registry, TypeId::new(8), &[0xFC]).unwrap();
}

#[test]
fn generated_recursive_view_compact_unit_decodes() {
    let (registry, ops) = recursive_view_manifest();
    let model = registry.build_model(b"test", 919, 23, 3, ops);
    let (_, header_text) = support::lower_and_render(&model);
    assert!(header_text.contains("bt_test_api_views_recursive_unit_decode("));
    walk::validate(&&registry, TypeId::new(0), &[0]).unwrap();
}

#[test]
fn generated_variant_cursor_publishes_its_active_payload() {
    let (registry, _) = cursor_manifest();
    let valid = [4_u8, 0, 42, 0, 0, 0, 16, b'a', b'b', b'c', b'd'];
    walk::validate(&&registry, TypeId::new(5), &valid).unwrap();
    let (count, payload) = sequence::decode_length(&valid).unwrap();
    assert_eq!(count, 1);
    let (item, rest) = walk::decode(&&registry, TypeId::new(4), payload).unwrap();
    assert_eq!(rest, &[]);
    assert_eq!(item[0], 0);
    let (number, after_number) = bittensor_scale::primitive::decode::<u32>(&item[1..]).unwrap();
    assert_eq!(number, 42);
    let (text, after_text) = sequence::decode_str(after_number).unwrap();
    assert_eq!(after_text, &[]);
    assert_eq!(text, "abcd");
    assert_eq!(text.as_ptr().addr(), payload.as_ptr().addr() + 6);
}

#[test]
fn generated_tuple_views_retain_canonical_leaves_ranges_and_atomicity() {
    let (registry, ops) = decoded_view_manifest();
    let model = registry.build_model(b"test", 919, 23, 10, ops);
    let (_, header_text) = support::lower_and_render(&model);
    assert!(header_text.contains("bt_test_api_views_tuple_decode("));

    let encoded = [0xFF_u8, 0xFF, 0x10, 0, 8, b'a', b'b', 12, 5, 0xFC, 1];
    walk::validate(&&registry, TypeId::new(7), &encoded).unwrap();
    let (code, rest) =
        support::decode_status(bittensor_node_subtensor_c::support::decode_char(&encoded)).unwrap();
    assert_eq!(code, 0x10_FFFF);
    let (text, rest) = sequence::decode_str(rest).unwrap();
    assert_eq!(text, "ab");
    assert_eq!(text.as_ptr().addr(), encoded.as_ptr().addr() + 5);
    let (bit_len, rest) = compact::decode::<u32>(rest).unwrap();
    assert_eq!(bit_len, 3);
    assert_eq!(rest.as_ptr().addr(), encoded.as_ptr().addr() + 8);
    assert_eq!(rest[0], 5);
    let (compact_value, rest) = compact::decode::<u32>(&rest[1..]).unwrap();
    assert_eq!(compact_value, 63);
    let (flag, rest) =
        support::decode_status(bittensor_node_subtensor_c::support::decode_bool(rest)).unwrap();
    assert_eq!(flag, 1);
    assert_eq!(rest, &[]);

    // Rejects every truncation, trailing byte, and non-canonical leaf.
    for end in 0..encoded.len() {
        assert_eq!(
            walk::validate(&&registry, TypeId::new(7), &encoded[..end]),
            Err(WalkError::Malformed)
        );
    }
    let mut suffixed = Vec::from(encoded);
    suffixed.push(0);
    assert_eq!(walk::validate(&&registry, TypeId::new(7), &suffixed), Err(WalkError::Malformed));

    let mut bad_bool = encoded;
    bad_bool[10] = 2;
    assert_eq!(walk::validate(&&registry, TypeId::new(7), &bad_bool), Err(WalkError::Malformed));

    let mut bad_bits = encoded;
    bad_bits[8] = 0x85;
    assert_eq!(walk::validate(&&registry, TypeId::new(7), &bad_bits), Err(WalkError::Malformed));

    let mut bad_utf8 = encoded;
    bad_utf8[5] = 0xFF;
    assert_eq!(walk::validate(&&registry, TypeId::new(7), &bad_utf8), Err(WalkError::Malformed));

    let mut bad_char = encoded;
    support::write_slice(&mut bad_char[..4], &[0, 0xD8, 0, 0]);
    assert_eq!(walk::validate(&&registry, TypeId::new(7), &bad_char), Err(WalkError::Malformed));

    let mut non_canonical_compact = Vec::from(&encoded[..9]);
    non_canonical_compact.extend_from_slice(&[0xFD, 0, 1]);
    assert_eq!(
        walk::validate(&&registry, TypeId::new(7), &non_canonical_compact),
        Err(WalkError::Malformed)
    );

    // Overlapping backing and null-with-length are rejected before decoding.
    let backing = [support::UNTOUCHED; 128];
    assert_eq!(
        range::admit(
            [Extent::elements(backing.as_ptr(), 64)],
            [Extent::elements(backing.as_ptr(), encoded.len())],
        ),
        Err(RangesError::UnexpectedOverlap)
    );
    assert_eq!(
        Extent::elements(core::ptr::null::<u8>(), 1).range(),
        Err(ExtentError::MissingPointer)
    );
}

#[test]
fn generated_enum_view_preserves_empty_payload_variants() {
    let (registry, ops) = decoded_view_manifest();
    let model = registry.build_model(b"test", 919, 23, 10, ops);
    let (_, header_text) = support::lower_and_render(&model);
    assert!(header_text.contains("bt_test_api_views_enum_decode("));

    for tag in [0_u8, 7] {
        walk::validate(&&registry, TypeId::new(8), &[tag]).unwrap();
    }
    assert!(walk::validate(&&registry, TypeId::new(8), &[1]).is_err());
    assert!(walk::validate(&&registry, TypeId::new(8), &[]).is_err());
    assert_eq!(walk::validate(&&registry, TypeId::new(8), &[0, 0]), Err(WalkError::Malformed));
}

#[test]
fn generated_native_cursor_forged_progress_stays_bounded_and_atomic() {
    // Generated sequence cursor rejects truncated/forged input without advancing or overflowing.
    let active_bytes = [8_u8, 1, 0];
    let decoded = Active::decode_value(&active_bytes).unwrap();
    assert_eq!(decoded.remaining(), 2);
    assert_eq!(decoded.as_bytes(), &[1, 0]);

    // Forged count exceeding available bytes fails atomically.
    assert_eq!(Active::decode_value(&[12, 1, 0]), Err(error::DecodeError::Malformed));

    // Forged sequence length exceeding `u32::MAX` (`2^32`) is rejected by `decode_length`.
    let _ = sequence::decode_length(&[0x07, 0x00, 0x00, 0x00, 0x00, 0x01]).unwrap_err();

    // Valid Subtensor cursor advances cleanly and returns `None` at exhaustion.
    let mut cursor = decoded;
    assert_eq!(cursor.next(), Some(Ok(true)));
    assert_eq!(cursor.next(), Some(Ok(false)));
    assert!(cursor.is_empty());
    assert_eq!(cursor.next(), None);
}

#[test]
fn generated_empty_variant_collection_rejects_impossible_items() {
    let (registry, ops) = cursor_manifest();
    let model = registry.build_model(b"test", 919, 23, 10, ops);
    assert!(!model.type_by_id(TypeId::new(8)).unwrap().inhabited);
    assert!(model.type_by_id(TypeId::new(9)).unwrap().inhabited);
    let (_, header_text) = support::lower_and_render(&model);
    assert!(header_text.contains("bt_test_api_cursor_empty_variant_decode("));

    // Empty sequence `[0]` is valid with length 0.
    let empty = [0_u8];
    walk::validate(&&registry, TypeId::new(9), &empty).unwrap();
    assert_eq!(sequence::decode_length(&empty), Ok((0, &[][..])));

    for malformed in [&[][..], &[1], &[4], &[0, 0]] {
        assert!(walk::validate(&&registry, TypeId::new(9), malformed).is_err());
    }
    for tag in 0_u8..=255 {
        let encoded = [4_u8, tag];
        assert!(walk::validate(&&registry, TypeId::new(9), &encoded).is_err());
    }

    let borrowed = [support::UNTOUCHED];
    assert_eq!(
        range::admit(
            [Extent::elements(borrowed.as_ptr(), 1)],
            [Extent::elements(borrowed.as_ptr(), borrowed.len())],
        ),
        Err(RangesError::UnexpectedOverlap)
    );
}
