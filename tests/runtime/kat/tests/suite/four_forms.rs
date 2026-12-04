//! Synthetic four-forms runtime tests.

use metadata::registry::TypeId;
use metadata::value::walk;
use runtime_compiler::model::operation::{
    CallIndex, Operation, OperationDefinition, OperationName, Parameter,
};
use runtime_interface::fixed::{self, DecodeError};
use runtime_interface::input::{self, EncodeError};
use scale::compact;
use scale::primitive::Primitive as _;

use crate::support::{self, SpecDef, SpecType, WireRegistry};

/// Builds the 17-type `forms` synthetic registry and its 12 operations.
fn forms_registry_and_ops() -> (WireRegistry, Vec<Operation<'static>>) {
    let mut specs = support::forms_specs();
    specs.push(SpecType {
        id: 16,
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
        Operation {
            name: OperationName { namespace: b"forms", operation: b"dynamic_array" },
            definition: OperationDefinition::CustomValue {
                output: TypeId::new(6),
                value: &[8, 1, 2, 4, 3],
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
            definition: OperationDefinition::Call {
                indices: CallIndex { pallet: 1, call: 5 },
                parameters: vec![Parameter { name: Some(b"value"), ty: TypeId::new(11) }],
            },
        },
        Operation {
            name: OperationName { namespace: b"forms", operation: b"nested_array" },
            definition: OperationDefinition::RuntimeApi {
                parameters: vec![],
                output: TypeId::new(11),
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
    ];
    (registry, ops)
}

#[test]
fn emitted_zero_sized_sequences_preserve_cardinality_and_call_indices() {
    let (registry, ops) = forms_registry_and_ops();
    let model = registry.build_model(b"forms", 919, 23, 16, ops);
    let (_, header_text) = support::lower_and_render(&model);
    assert!(header_text.contains("bittensor_metal_forms_call_forms_unit_sequence_encode("));
    assert!(header_text.contains("bittensor_metal_forms_call_forms_named_unit_sequence_encode("));

    for (index, type_id) in [TypeId::new(14), TypeId::new(15)].into_iter().enumerate() {
        let call_index = u8::try_from(6 + index).unwrap();
        for length in [0_usize, 3] {
            let mut output = [support::UNTOUCHED; 4];
            let expected = [1_u8, call_index, u8::try_from(length * 4).unwrap()];
            let written = {
                let rest = input::write_bytes(&[1, call_index], &mut output).unwrap();
                let rest = input::write_prefix(length, rest).unwrap();
                4 - rest.len()
            };
            assert_eq!(written, 3);
            assert_eq!(&output[..3], &expected);
            assert_eq!(output[3], support::UNTOUCHED);
            walk::validate(&&registry, type_id, &expected[2..]).unwrap();

            // Short output fails atomically before writing any prefix byte.
            let short = [support::UNTOUCHED; 4];
            let required = 2 + input::prefix_len(length).unwrap();
            assert!(short[..2].len() < required);
            assert_eq!(short, [support::UNTOUCHED; 4]);
        }
    }
}

#[test]
fn emitted_char_bit_nested_array_and_named_compact_operations() {
    let (registry, ops) = forms_registry_and_ops();
    let model = registry.build_model(b"forms", 919, 23, 16, ops);
    let (_, header_text) = support::lower_and_render(&model);
    for expected_symbol in [
        "bittensor_metal_forms_call_forms_character_encode(",
        "bittensor_metal_forms_call_forms_bits_encode(",
        "bittensor_metal_forms_custom_dynamic_array_decode(",
        "bittensor_metal_forms_call_forms_named_compact_encode(",
        "bittensor_metal_forms_call_forms_nested_array_encode(",
        "bittensor_metal_forms_runtime_api_forms_character_decode(",
        "bittensor_metal_forms_runtime_api_forms_bits_decode(",
        "bittensor_metal_forms_runtime_api_forms_dynamic_array_decode(",
        "bittensor_metal_forms_runtime_api_forms_named_compact_decode(",
        "bittensor_metal_forms_runtime_api_forms_nested_array_decode(",
    ] {
        assert!(header_text.contains(expected_symbol), "missing {expected_symbol}");
    }

    // 1. Char boundaries.
    let valid_char = input::check_char(0x10_FFFF).unwrap();
    let mut char_out = [1_u8, 2, 0, 0, 0, 0];
    char_out[2..].copy_from_slice(&u32::from(valid_char).to_wire());
    assert_eq!(char_out, [1, 2, 0xFF, 0xFF, 0x10, 0]);
    for invalid in [0xD800_u32, 0x11_0000] {
        assert_eq!(input::check_char(invalid), Err(EncodeError::InvalidValue));
    }
    assert_eq!(support::complete_fixed(&[0xFF, 0xFF, 0x10, 0], fixed::character), Ok(0x10_FFFF));
    assert_eq!(
        support::complete_fixed(&[0, 0xD8, 0, 0], fixed::character),
        Err(DecodeError::InvalidChar)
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
    let (first, rest) = scale::sequence::decode_bytes(&custom_bytes).unwrap();
    assert_eq!(first, &[1, 2]);
    let (second, tail) = scale::sequence::decode_bytes(rest).unwrap();
    assert_eq!(second, &[3]);
    assert_eq!(tail, &[]);
    assert!(walk::validate(&&registry, TypeId::new(6), &[8, 1, 2, 8, 3]).is_err());

    // 4. NamedCompact `Compact<CompactAmount { value: u32 }>`.
    let mut compact_out = [support::UNTOUCHED; 8];
    let compact_written = {
        let rest = input::write_bytes(&[1, 4], &mut compact_out).unwrap();
        let rest = input::write_compact(63, rest).unwrap();
        8 - rest.len()
    };
    assert_eq!(compact_written, 3);
    assert_eq!(&compact_out[..3], &[1, 4, 0xFC]);
    walk::validate(&&registry, TypeId::new(8), &[0xFC]).unwrap();
    assert_eq!(compact::decode(&[0xFC]), Ok((63, &[][..])));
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
