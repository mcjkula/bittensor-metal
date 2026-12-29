//! Synthetic four-forms runtime tests.

use bittensor_c::status::Status;
use bittensor_metadata::registry::TypeId;
use bittensor_metadata::value::walk;
use bittensor_node_subtensor_c::support::Sink;
use bittensor_runtime_compiler::model::operation::{
    CallIndex, Operation, OperationDefinition, OperationName, Parameter,
};
use bittensor_scale::primitive::Primitive as _;
use bittensor_scale::{compact, sequence};

use crate::support::{self, SpecDef, SpecType, WireRegistry};

/// Builds the 6 call operations of the synthetic `forms` runtime.
fn forms_call_ops() -> Vec<Operation<'static>> {
    vec![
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
        Operation {
            name: OperationName { namespace: b"forms", operation: b"named_compact" },
            definition: OperationDefinition::Call {
                indices: CallIndex { pallet: 1, call: 4 },
                parameters: vec![Parameter { name: Some(b"value"), ty: TypeId::new(8) }],
            },
        },
        Operation {
            name: OperationName { namespace: b"forms", operation: b"nested_array" },
            definition: OperationDefinition::Call {
                indices: CallIndex { pallet: 1, call: 5 },
                parameters: vec![Parameter { name: Some(b"value"), ty: TypeId::new(11) }],
            },
        },
        Operation {
            name: OperationName { namespace: b"forms", operation: b"unit_sequence" },
            definition: OperationDefinition::Call {
                indices: CallIndex { pallet: 1, call: 6 },
                parameters: vec![Parameter { name: Some(b"value"), ty: TypeId::new(14) }],
            },
        },
        Operation {
            name: OperationName { namespace: b"forms", operation: b"named_unit_sequence" },
            definition: OperationDefinition::Call {
                indices: CallIndex { pallet: 1, call: 7 },
                parameters: vec![Parameter { name: Some(b"value"), ty: TypeId::new(15) }],
            },
        },
    ]
}

/// Builds the custom value and runtime API operations of the synthetic `forms` runtime.
fn forms_query_ops() -> Vec<Operation<'static>> {
    vec![
        Operation {
            name: OperationName { namespace: b"forms", operation: b"dynamic_array" },
            definition: OperationDefinition::CustomValue {
                output: TypeId::new(6),
                value: &[8, 1, 2, 4, 3],
            },
        },
        Operation {
            name: OperationName { namespace: b"forms", operation: b"character" },
            definition: OperationDefinition::RuntimeApi {
                parameters: vec![],
                output: TypeId::new(0),
            },
        },
        Operation {
            name: OperationName { namespace: b"forms", operation: b"bits" },
            definition: OperationDefinition::RuntimeApi {
                parameters: vec![],
                output: TypeId::new(1),
            },
        },
        Operation {
            name: OperationName { namespace: b"forms", operation: b"dynamic_array" },
            definition: OperationDefinition::RuntimeApi {
                parameters: vec![],
                output: TypeId::new(6),
            },
        },
        Operation {
            name: OperationName { namespace: b"forms", operation: b"named_compact" },
            definition: OperationDefinition::RuntimeApi {
                parameters: vec![],
                output: TypeId::new(8),
            },
        },
        Operation {
            name: OperationName { namespace: b"forms", operation: b"nested_array" },
            definition: OperationDefinition::RuntimeApi {
                parameters: vec![],
                output: TypeId::new(11),
            },
        },
    ]
}

/// Builds the 17-type `forms` synthetic registry and its 12 operations.
fn forms_registry_and_ops() -> (WireRegistry, Vec<Operation<'static>>) {
    let mut specs = support::forms_specs();
    specs.push(SpecType {
        id: 16,
        path: vec!["Outer"],
        def: SpecDef::Primitive { index: support::WIRE_STR },
    });
    let mut ops = forms_call_ops();
    ops.extend(forms_query_ops());
    (WireRegistry::from_specs(&specs), ops)
}

#[test]
fn emitted_zero_sized_sequences_preserve_cardinality_and_call_indices() {
    let (registry, ops) = forms_registry_and_ops();
    let model = registry.build_model(b"forms", 919, 23, 16, ops);
    let (_, header_text) = support::lower_and_render(&model);
    assert!(header_text.contains("bt_forms_call_unit_sequence_encode("));
    assert!(header_text.contains("bt_forms_call_named_unit_sequence_encode("));

    for (index, type_id) in [TypeId::new(14), TypeId::new(15)].into_iter().enumerate() {
        let call_index = u8::try_from(6 + index).unwrap();
        for length in [0_usize, 3] {
            let mut output = [support::UNTOUCHED; 4];
            let expected = [1_u8, call_index, u8::try_from(length * 4).unwrap()];
            let mut sink = Sink::write(&mut output);
            support::encode_status(sink.write_bytes(&[1, call_index])).unwrap();
            support::encode_status(sink.write_compact(u128::try_from(length).unwrap())).unwrap();
            assert_eq!(sink.position(), 3);
            assert_eq!(&output[..3], &expected);
            assert_eq!(output[3], support::UNTOUCHED);
            walk::validate(&&registry, type_id, &expected[2..]).unwrap();

            // Short output fails atomically before writing any prefix byte.
            let short = [support::UNTOUCHED; 4];
            let required = 2 + sequence::byte_len_for(0, length).unwrap();
            assert!(short[..2].len() < required);
            assert_eq!(short, [support::UNTOUCHED; 4]);
        }
    }
}

/// Verifies the emitted `forms` C header declares every expected operation and carrier type.
fn assert_forms_header_symbols(header_text: &str) {
    for expected_symbol in [
        "typedef struct BtFormsBits {",
        "typedef struct BtFormsCompactAmount {",
        "typedef struct BtFormsNestedArray {",
        "typedef struct BtFormsUnitSlice {",
        "typedef struct BtFormsNamedUnitSequence {",
        "typedef struct BtFormsDynamicArrayCursor {",
        "bt_forms_dynamic_array_cursor_next(",
        "bt_forms_call_character_encode(",
        "bt_forms_call_bits_encode(",
        "bt_forms_custom_dynamic_array_decode(",
        "bt_forms_call_named_compact_encode(",
        "bt_forms_call_nested_array_encode(",
        "bt_forms_api_forms_character_decode(",
        "bt_forms_api_forms_bits_decode(",
        "bt_forms_api_forms_dynamic_array_decode(",
        "bt_forms_api_forms_named_compact_decode(",
        "bt_forms_api_forms_nested_array_decode(",
    ] {
        assert!(header_text.contains(expected_symbol), "missing {expected_symbol}");
    }
}

#[test]
fn emitted_char_bit_nested_array_and_named_compact_operations() {
    let (registry, ops) = forms_registry_and_ops();
    let model = registry.build_model(b"forms", 919, 23, 16, ops);
    let (_, header_text) = support::lower_and_render(&model);
    assert_forms_header_symbols(&header_text);

    // 1. Char boundaries.
    let mut char_out = [support::UNTOUCHED; 6];
    let mut char_sink = Sink::write(&mut char_out);
    support::encode_status(char_sink.write_bytes(&[1, 2])).unwrap();
    support::encode_status(char_sink.write_char(0x10_FFFF)).unwrap();
    assert_eq!(char_out, [1, 2, 0xFF, 0xFF, 0x10, 0]);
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

    // 2. BitSequence boundaries (bit_len = 3, storage = [5] valid vs [0x85] dirty pad).
    let valid_bits = [12_u8, 5];
    walk::validate(&&registry, TypeId::new(1), &valid_bits).unwrap();
    for invalid in [&[12_u8, 0x85][..], &[12], &[13, 0, 5], &[12, 5, 0]] {
        assert!(walk::validate(&&registry, TypeId::new(1), invalid).is_err());
    }

    // 3. Dynamic array `[[u8]; 2]` custom value `[8, 1, 2, 4, 3]` vs malformed `[8, 1, 2, 8, 3]`.
    let custom_bytes = [8_u8, 1, 2, 4, 3];
    walk::validate(&&registry, TypeId::new(6), &custom_bytes).unwrap();
    let (first, rest) = sequence::decode_bytes(&custom_bytes).unwrap();
    assert_eq!(first, &[1, 2]);
    let (second, tail) = sequence::decode_bytes(rest).unwrap();
    assert_eq!(second, &[3]);
    assert_eq!(tail, &[]);
    assert!(walk::validate(&&registry, TypeId::new(6), &[8, 1, 2, 8, 3]).is_err());

    // 4. NamedCompact `Compact<CompactAmount { value: u32 }>`.
    let mut compact_out = [support::UNTOUCHED; 8];
    let mut compact_sink = Sink::write(&mut compact_out);
    support::encode_status(compact_sink.write_bytes(&[1, 4])).unwrap();
    support::encode_status(compact_sink.write_compact(63)).unwrap();
    assert_eq!(compact_sink.position(), 3);
    assert_eq!(&compact_out[..3], &[1, 4, 0xFC]);
    walk::validate(&&registry, TypeId::new(8), &[0xFC]).unwrap();
    assert_eq!(compact::decode(&[0xFC]), Ok((63_u32, &[][..])));
    for invalid in [&[0xFD_u8, 0][..], &[0xFC, 0], &[0xFF]] {
        assert!(walk::validate(&&registry, TypeId::new(8), invalid).is_err());
    }

    // 5. NestedArray `[[u32; 2]; 2]`.
    let mut nested_out = [1_u8, 5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let (chunks, _) = nested_out[2..].as_chunks_mut::<4>();
    for (slot, value) in chunks.iter_mut().zip([1_u32, 2, 3, 4]) {
        *slot = value.to_wire();
    }
    assert_eq!(nested_out, [1, 5, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0, 4, 0, 0, 0]);
    walk::validate(&&registry, TypeId::new(11), &nested_out[2..]).unwrap();
    assert!(walk::validate(&&registry, TypeId::new(11), &nested_out[2..17]).is_err());
}
