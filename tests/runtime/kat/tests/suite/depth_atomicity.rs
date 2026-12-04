//! Nesting-depth boundary tests (63/64/65), recursive call/view depth, compact carrier depth,
//! fixed decoded field depth, bool canonical validation, and C input child inhabitation.

use metadata::depth::Depth;
use metadata::registry::TypeId;
use metadata::value::{WalkError, walk};
use runtime::extrinsic::cursor::CursorError;
use runtime_compiler::header;
use runtime_compiler::model::operation::{
    CallIndex, Operation, OperationDefinition, OperationName, Parameter,
};
use runtime_compiler::model::{ModelError, inhabited};
use runtime_compiler::table::Table;
use runtime_interface::calls::subtensor_module::add_stake_limit;
use runtime_interface::check::CheckedEncodeError;
use runtime_interface::extrinsic;
use runtime_interface::fixed::{self, DecodeError};
use runtime_interface::input::{self, EncodeError};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;
use scale::compact;

use crate::cursor_atomicity;
use crate::support::{self, SpecDef, SpecField, SpecType, SpecVariant, WireRegistry};

/// Builds a synthetic `fixedDepthCase` registry.
fn fixed_depth_registry(level: u32, zero: bool, empty: bool) -> WireRegistry {
    let mut specs = Vec::with_capacity(usize::try_from(level + 4).unwrap());
    specs.push(SpecType {
        id: 0,
        path: vec![],
        def: if zero {
            SpecDef::Tuple { items: vec![] }
        } else {
            SpecDef::Primitive { index: support::WIRE_CHAR }
        },
    });
    for index in 1..=level {
        let def = if empty && index == level {
            SpecDef::Array { len: 0, ty: index - 1 }
        } else if zero {
            SpecDef::Composite { fields: vec![SpecField { name: Some("value"), ty: index - 1 }] }
        } else {
            SpecDef::Array { len: 1, ty: index - 1 }
        };
        specs.push(SpecType { id: index, path: vec![], def });
    }
    specs.push(SpecType { id: level + 1, path: vec![], def: SpecDef::Sequence { ty: level } });
    specs.push(SpecType {
        id: level + 2,
        path: vec![],
        def: SpecDef::Primitive { index: support::WIRE_U8 },
    });
    specs.push(SpecType {
        id: level + 3,
        path: vec!["Outer"],
        def: SpecDef::Primitive { index: support::WIRE_STR },
    });
    WireRegistry::from_specs(&specs)
}

/// Checks one `fixedDepthCase(level, zero, sequence, empty)` boundary case.
fn check_fixed_depth(level: u32, zero: bool, sequence: bool, empty: bool) {
    let registry = fixed_depth_registry(level, zero, empty);
    let target_id = TypeId::new(if sequence { level + 1 } else { level });
    if sequence {
        let encoded: &[u8] = if zero || empty { &[4] } else { &[4, 0, 0, 0, 0] };
        if !empty && level + 1 > 64 {
            assert_eq!(
                walk::validate(&&registry, target_id, encoded),
                Err(WalkError::NestingTooDeep)
            );
        } else {
            walk::validate(&&registry, target_id, encoded).unwrap();
        }
    } else {
        let encoded: &[u8] = if zero || empty { &[] } else { &[0, 0, 0, 0] };
        if !empty && level > 64 {
            assert_eq!(
                walk::validate(&&registry, target_id, encoded),
                Err(WalkError::NestingTooDeep)
            );
        } else {
            walk::validate(&&registry, target_id, encoded).unwrap();
            if !zero && !empty {
                // Invalid UTF-16 surrogate `0xd800` is rejected at depths 63 and 64.
                assert_eq!(
                    walk::validate(&&registry, target_id, &[0, 0xD8, 0, 0]),
                    Err(WalkError::Malformed)
                );
            }
        }
    }
}

/// Checks a zero-sized field depth boundary at `level`.
fn check_zero_field_depth(level: u32, variant: bool) {
    let mut specs = Vec::with_capacity(usize::try_from(level + 4).unwrap());
    specs.push(SpecType { id: 0, path: vec![], def: SpecDef::Tuple { items: vec![] } });
    for index in 1..=level {
        specs.push(SpecType {
            id: index,
            path: vec![],
            def: SpecDef::Composite {
                fields: vec![SpecField { name: Some("value"), ty: index - 1 }],
            },
        });
    }
    specs.push(SpecType {
        id: level + 1,
        path: vec![],
        def: SpecDef::Primitive { index: support::WIRE_STR },
    });
    let variant_fields = [SpecField { name: Some("zero"), ty: level }];
    let composite_fields = vec![
        SpecField { name: Some("zero"), ty: level },
        SpecField { name: Some("text"), ty: level + 1 },
    ];
    let root_def = if variant {
        SpecDef::Variant {
            variants: vec![SpecVariant { name: "Value", index: 7, fields: &variant_fields }],
        }
    } else {
        SpecDef::Composite { fields: composite_fields }
    };
    specs.push(SpecType { id: level + 2, path: vec![], def: root_def });
    let registry = WireRegistry::from_specs(&specs);
    let encoded: &[u8] = if variant { &[7] } else { &[0] };
    if level + 1 > 64 {
        assert_eq!(
            walk::validate(&&registry, TypeId::new(level + 2), encoded),
            Err(WalkError::NestingTooDeep)
        );
    } else {
        walk::validate(&&registry, TypeId::new(level + 2), encoded).unwrap();
    }
}

/// Checks the compact view depth boundary for `wrappers` nesting levels.
fn check_compact_view_boundary(wrappers: u32) {
    let mut specs = Vec::with_capacity(usize::try_from(wrappers + 4).unwrap());
    specs.push(SpecType {
        id: 0,
        path: vec![],
        def: SpecDef::Primitive { index: support::WIRE_U32 },
    });
    for index in 1..=wrappers {
        specs.push(SpecType {
            id: index,
            path: vec![],
            def: SpecDef::Tuple { items: vec![index - 1] },
        });
    }
    specs.push(SpecType { id: wrappers + 1, path: vec![], def: SpecDef::Compact { ty: wrappers } });
    specs.push(SpecType {
        id: wrappers + 2,
        path: vec![],
        def: SpecDef::Composite {
            fields: vec![SpecField { name: Some("compact"), ty: wrappers + 1 }],
        },
    });
    let registry = WireRegistry::from_specs(&specs);
    let accepted = wrappers + 2 <= 64;
    if accepted {
        walk::validate(&&registry, TypeId::new(wrappers + 2), &[0xFC]).unwrap();
        assert_eq!(compact::decode(&[0xFC]), Ok((63, &[][..])));
        let mut output = [support::UNTOUCHED; 5];
        let written = {
            let rest = input::write_bytes(&[1, 2], &mut output).unwrap();
            let rest = input::write_compact(0, rest).unwrap();
            5 - rest.len()
        };
        assert_eq!(written, 3);
        assert_eq!(output, [1, 2, 0, support::UNTOUCHED, support::UNTOUCHED]);
    } else {
        assert_eq!(
            walk::validate(&&registry, TypeId::new(wrappers + 2), &[0xFC]),
            Err(WalkError::NestingTooDeep)
        );
    }
}

/// Checks the fixed decoded field depth boundary for `wrappers` nesting levels.
fn check_fixed_decoded_boundary(wrappers: u32, zero: bool) {
    let mut specs = Vec::with_capacity(usize::try_from(wrappers + 4).unwrap());
    specs.push(SpecType {
        id: 0,
        path: vec![],
        def: if zero {
            SpecDef::Tuple { items: vec![] }
        } else {
            SpecDef::Primitive { index: support::WIRE_U32 }
        },
    });
    for index in 1..=wrappers {
        specs.push(SpecType {
            id: index,
            path: vec![],
            def: SpecDef::Tuple { items: vec![index - 1] },
        });
    }
    specs.push(SpecType {
        id: wrappers + 1,
        path: vec![],
        def: SpecDef::Primitive { index: support::WIRE_STR },
    });
    specs.push(SpecType {
        id: wrappers + 2,
        path: vec![],
        def: SpecDef::Composite {
            fields: vec![
                SpecField { name: Some("number"), ty: wrappers },
                SpecField { name: Some("text"), ty: wrappers + 1 },
            ],
        },
    });
    let registry = WireRegistry::from_specs(&specs);
    let encoded: &[u8] = if zero { &[0] } else { &[63, 0, 0, 0, 0] };
    let accepted = wrappers < 64;
    if accepted {
        walk::validate(&&registry, TypeId::new(wrappers + 2), encoded).unwrap();
    } else {
        assert_eq!(
            walk::validate(&&registry, TypeId::new(wrappers + 2), encoded),
            Err(WalkError::NestingTooDeep)
        );
    }
}

#[test]
fn generated_recursive_input_accepts_depth_63_and_64_and_rejects_65() {
    let mut workspace = Vec::new();
    let metadata = support::open_subtensor(&mut workspace);
    let outer_call = metadata.call_ty();
    let sudo_ref = metadata.call_by_name(b"Sudo", b"sudo").unwrap().unwrap();
    let remove_key_ref = metadata.call_by_name(b"Sudo", b"remove_key").unwrap().unwrap();
    let batch_ref = metadata.call_by_name(b"Utility", b"batch").unwrap().unwrap();

    // Helper: wraps `leaf` in `wrappers` layers of `Sudo::sudo`.
    let wrap_sudo = |wrappers: usize, leaf: &[u8]| -> Vec<u8> {
        let mut encoded = Vec::with_capacity(wrappers * 2 + leaf.len());
        for _ in 0..wrappers {
            encoded.push(sudo_ref.pallet_index);
            encoded.push(sudo_ref.call.index);
        }
        encoded.extend_from_slice(leaf);
        encoded
    };

    let remove_key = [remove_key_ref.pallet_index, remove_key_ref.call.index];
    // Depth 63: 31 Sudo::sudo wrappers around Sudo::remove_key (64 bytes of call + 32 query id + 1 proxy_type = 97).
    let call_63 = wrap_sudo(31, &remove_key);
    assert_eq!(call_63.len() + 33, 97);
    walk::validate(&metadata, outer_call, &call_63).unwrap();

    // Depth 64: 30 Sudo::sudo wrappers around Utility::batch([Sudo::remove_key]) (65 bytes + 33 = 98).
    let batch_leaf =
        [batch_ref.pallet_index, batch_ref.call.index, 4, remove_key[0], remove_key[1]];
    let call_64 = wrap_sudo(30, &batch_leaf);
    assert_eq!(call_64.len() + 33, 98);
    walk::validate(&metadata, outer_call, &call_64).unwrap();

    // Depth 65: 32 Sudo::sudo wrappers around Sudo::remove_key -> NestingTooDeep.
    let call_65 = wrap_sudo(32, &remove_key);
    assert_eq!(walk::validate(&metadata, outer_call, &call_65), Err(WalkError::NestingTooDeep));

    // Generated static extrinsic decoder enforces the exact same 63/64/65 boundary.
    for (call, should_accept) in [(&call_63, true), (&call_64, true), (&call_65, false)] {
        let mut extrinsic = Vec::new();
        let mut prefix = [0_u8; 5];
        let prefix_len =
            compact::encode_into(u128::try_from(call.len() + 1).unwrap(), &mut prefix).unwrap();
        extrinsic.extend_from_slice(&prefix[..prefix_len]);
        extrinsic.push(4);
        extrinsic.extend_from_slice(call);
        let mut cursor = extrinsic::DECODER.open(&extrinsic).unwrap();
        let result = extrinsic::DECODER.next(&extrinsic, &mut cursor);
        if should_accept {
            assert_eq!(result.unwrap().unwrap().encoded, call.as_slice());
        } else {
            assert_eq!(result, Err(CursorError::InvalidValue(WalkError::NestingTooDeep)));
        }
    }
}

#[test]
fn generated_fixed_depth_root_63_and_64() {
    for level in [63_u32, 64] {
        check_fixed_depth(level, false, false, false);
    }
}

#[test]
fn generated_fixed_depth_zero_sized_root_63_and_64() {
    for level in [63_u32, 64] {
        check_fixed_depth(level, true, false, false);
    }
}

#[test]
fn generated_fixed_depth_nonroot_63_64_and_65() {
    for level in [62_u32, 63, 64] {
        check_fixed_depth(level, false, true, false);
    }
}

#[test]
fn generated_fixed_depth_zero_sized_nonroot_63_64_and_65() {
    for level in [62_u32, 63, 64] {
        check_fixed_depth(level, true, true, false);
    }
}

#[test]
fn generated_fixed_depth_empty_arrays_have_no_child_edge() {
    check_fixed_depth(65, true, false, true);
    check_fixed_depth(65, true, true, true);
}

#[test]
fn generated_fixed_depth_zero_sized_fields_in_dynamic_containers() {
    for level in [62_u32, 63, 64] {
        check_zero_field_depth(level, false);
        check_zero_field_depth(level, true);
    }
}

#[test]
fn generated_fixed_depth_bool_canonical_validation() {
    for value in [0_u8, 1, 2, 255] {
        let arguments = add_stake_limit::Arguments {
            hotkey: AccountId32 { value: [0x11; 32] },
            netuid: NetUid { value: 1 },
            amount_staked: TaoBalance { value: 2 },
            limit_price: TaoBalance { value: 3 },
            allow_partial: value,
        };
        let mut output = [support::UNTOUCHED; add_stake_limit::Arguments::ENCODED_BYTES];
        if value > 1 {
            assert_eq!(arguments.encode_into(&mut output), Err(CheckedEncodeError::Bool));
            assert_eq!(output, [support::UNTOUCHED; add_stake_limit::Arguments::ENCODED_BYTES]);
            assert_eq!(input::check_bool(value), Err(EncodeError::InvalidValue));
            assert_eq!(
                support::complete_fixed(&[value], fixed::boolean),
                Err(DecodeError::InvalidBool)
            );
        } else {
            let rest = arguments.encode_into(&mut output).unwrap();
            assert_eq!(rest, &[]);
            assert_eq!(output[output.len() - 1], value);
            assert_eq!(input::check_bool(value), Ok(value == 1));
            assert_eq!(support::complete_fixed(&[value], fixed::boolean), Ok(value));
        }
    }

    // Also verify synthetic single-bool call compiles cleanly through `header::lower`.
    let specs = vec![
        SpecType { id: 0, path: vec![], def: SpecDef::Primitive { index: support::WIRE_BOOL } },
        SpecType {
            id: 1,
            path: vec!["Outer"],
            def: SpecDef::Primitive { index: support::WIRE_STR },
        },
    ];
    let registry = WireRegistry::from_specs(&specs);
    let ops = vec![Operation {
        name: OperationName { namespace: b"depth", operation: b"bool" },
        definition: OperationDefinition::Call {
            indices: CallIndex { pallet: 1, call: 2 },
            parameters: vec![Parameter { name: Some(b"value"), ty: TypeId::new(0) }],
        },
    }];
    let model = registry.build_model(b"test", 919, 23, 1, ops);
    let _ = header::lower(&model).unwrap();
}

#[test]
fn generated_recursive_child_view_consumes_its_complete_encoded_span() {
    let (registry, _) = cursor_atomicity::recursive_view_manifest();
    walk::validate(&&registry, TypeId::new(0), &[1, 0]).unwrap();
    assert_eq!(walk::validate(&&registry, TypeId::new(0), &[0, 0]), Err(WalkError::Malformed));
    walk::validate(&&registry, TypeId::new(0), &[0]).unwrap();
}

#[test]
fn generated_recursive_decoded_view_enforces_depth_c_and_native() {
    let (registry, _) = cursor_atomicity::recursive_view_manifest();
    for depth in [63_usize, 64, 65] {
        let mut encoded = vec![1_u8; depth - 2];
        encoded.push(0);
        if depth > 64 {
            assert_eq!(
                walk::validate(&&registry, TypeId::new(0), &encoded),
                Err(WalkError::NestingTooDeep)
            );
        } else {
            walk::validate(&&registry, TypeId::new(0), &encoded).unwrap();
        }
    }
}

#[test]
fn generated_compact_carrier_depth_63_64_and_65() {
    check_compact_view_boundary(61);
    check_compact_view_boundary(62);
    check_compact_view_boundary(63);
}

#[test]
fn generated_fixed_decoded_fields_preserve_complete_depth() {
    for zero in [false, true] {
        check_fixed_decoded_boundary(62, zero);
        check_fixed_decoded_boundary(63, zero);
        check_fixed_decoded_boundary(64, zero);
    }
}

#[test]
fn c_input_child_representation_includes_its_enclosing_depth_edge() {
    for level in [63_u32, 64, 65] {
        let mut specs = Vec::with_capacity(usize::try_from(level + 1).unwrap());
        specs.push(SpecType {
            id: 0,
            path: vec![],
            def: SpecDef::Primitive { index: support::WIRE_STR },
        });
        for index in 1..=level {
            specs.push(SpecType {
                id: index,
                path: vec![],
                def: SpecDef::Composite {
                    fields: vec![SpecField { name: Some("value"), ty: index - 1 }],
                },
            });
        }
        let registry = WireRegistry::from_specs(&specs);
        let model = registry.build_model(b"test", 919, 23, 0, vec![]);
        let table = Table { types: &model.types, position: &model.position };
        let parent = inhabited::has_value(&table, TypeId::new(level), Depth::ROOT);
        let child = inhabited::has_value(&table, TypeId::new(level - 1), Depth::ROOT);
        assert_eq!(child, Ok(true));
        if level == 65 {
            assert_eq!(parent, Err(ModelError::NestingTooDeep));
            assert_eq!(
                walk::validate(&&registry, TypeId::new(level), &[0]),
                Err(WalkError::NestingTooDeep)
            );
        } else {
            assert_eq!(parent, Ok(true));
            walk::validate(&&registry, TypeId::new(level), &[0]).unwrap();
        }
    }
}

/// Payload field for the legal-unit depth boundary test.
const VALUE_FIELDS: &[SpecField<'static>] = &[SpecField { name: Some("value"), ty: 0 }];

/// Payload field for the empty-sequence depth boundary test.
const EMPTY_FIELDS: &[SpecField<'static>] = &[SpecField { name: Some("value"), ty: 1 }];

#[test]
fn c_input_child_inhabitation_keeps_a_legal_unit_alternative_at_the_depth_boundary() {
    for level in [63_u32, 64, 65] {
        let mut specs = Vec::with_capacity(usize::try_from(level + 2).unwrap());
        specs.push(SpecType {
            id: 0,
            path: vec![],
            def: SpecDef::Primitive { index: support::WIRE_STR },
        });
        specs.push(SpecType {
            id: 1,
            path: vec![],
            def: SpecDef::Variant {
                variants: vec![
                    SpecVariant { name: "Value", index: 7, fields: VALUE_FIELDS },
                    SpecVariant { name: "Unit", index: 9, fields: &[] },
                ],
            },
        });
        for index in 2..=level + 1 {
            specs.push(SpecType {
                id: index,
                path: vec![],
                def: SpecDef::Composite {
                    fields: vec![SpecField { name: Some("value"), ty: index - 1 }],
                },
            });
        }
        let registry = WireRegistry::from_specs(&specs);
        // Unit variant `9` at depth `level` (for 63 and 64) stays valid; at 65 exceeds depth.
        if level == 65 {
            assert_eq!(
                walk::validate(&&registry, TypeId::new(level + 1), &[9]),
                Err(WalkError::NestingTooDeep)
            );
        } else {
            walk::validate(&&registry, TypeId::new(level + 1), &[9]).unwrap();
        }
        // Payload variant `Value("")` adds one more edge past the variant, so rejects at 64 & 65.
        if level >= 64 {
            assert_eq!(
                walk::validate(&&registry, TypeId::new(level + 1), &[7, 0]),
                Err(WalkError::NestingTooDeep)
            );
        } else {
            walk::validate(&&registry, TypeId::new(level + 1), &[7, 0]).unwrap();
        }
    }
}

#[test]
fn c_input_child_inhabitation_bounds_empty_sequences_and_zero_length_arrays() {
    for sequence in [false, true] {
        for level in [63_u32, 64, 65] {
            let mut specs = Vec::with_capacity(usize::try_from(level + 2).unwrap());
            specs.push(SpecType {
                id: 0,
                path: vec![],
                def: if sequence {
                    SpecDef::Tuple { items: vec![] }
                } else {
                    SpecDef::Primitive { index: support::WIRE_STR }
                },
            });
            specs.push(SpecType {
                id: 1,
                path: vec![],
                def: if sequence {
                    SpecDef::Sequence { ty: 0 }
                } else {
                    SpecDef::Array { len: 0, ty: 0 }
                },
            });
            if !sequence {
                specs.push(SpecType {
                    id: 2,
                    path: vec![],
                    def: SpecDef::Variant {
                        variants: vec![SpecVariant {
                            name: "Empty",
                            index: 7,
                            fields: EMPTY_FIELDS,
                        }],
                    },
                });
            }
            let start = if sequence { 2_u32 } else { 3_u32 };
            for index in start..=level + 1 {
                specs.push(SpecType {
                    id: index,
                    path: vec![],
                    def: SpecDef::Composite {
                        fields: vec![SpecField { name: Some("value"), ty: index - 1 }],
                    },
                });
            }
            let registry = WireRegistry::from_specs(&specs);
            let encoded: &[u8] = if sequence { &[0] } else { &[7] };
            let model = registry.build_model(b"test", 919, 23, 0, vec![]);
            let table = Table { types: &model.types, position: &model.position };
            let parent = inhabited::has_value(&table, TypeId::new(level + 1), Depth::ROOT);
            let child = inhabited::has_value(&table, TypeId::new(level), Depth::ROOT);
            assert_eq!(child, Ok(true));
            if level == 65 {
                assert_eq!(parent, Err(ModelError::NestingTooDeep));
                assert_eq!(
                    walk::validate(&&registry, TypeId::new(level + 1), encoded),
                    Err(WalkError::NestingTooDeep)
                );
            } else {
                assert_eq!(parent, Ok(true));
                walk::validate(&&registry, TypeId::new(level + 1), encoded).unwrap();
            }
        }
    }
}
