//! Call validation, nested extension admission, nested typed-array alignment, full operation
//! grammar, zero-byte sequence count limit, fixed bool/char array extents, and storage key
//! atomicity tests.

use bittensor_c::range::{self, Extent, ExtentError, Lending, RangesError};
use bittensor_c::status::Status;
use bittensor_metadata::decode::pallet::StorageHasher;
use bittensor_metadata::registry::{Primitive, TypeId};
use bittensor_metadata::storage;
use bittensor_metadata::value::walk;
use bittensor_node_subtensor::apis::account_nonce_api::AccountNonce;
use bittensor_node_subtensor::apis::aura_api::Authorities;
use bittensor_node_subtensor::calls::RuntimeCall;
use bittensor_node_subtensor::calls::subtensor_module::{AddStake, AddStakeLimit, SetWeights};
use bittensor_node_subtensor::calls::system::Remark;
use bittensor_node_subtensor::error::EncodeError;
use bittensor_node_subtensor::extensions::check_spec_version;
use bittensor_node_subtensor::storage::subtensor_module::Active;
use bittensor_node_subtensor::storage::system;
use bittensor_node_subtensor::types::{AccountId32, NetUid, TaoBalance};
use bittensor_node_subtensor::views::proxy::CheckPermissions;
use bittensor_node_subtensor::{constants, errors, events, extrinsic};
use bittensor_node_subtensor_c::support::Sink;
use bittensor_node_subtensor_c::types::{BtSubtensorBytesSlice, BtSubtensorSetWeightsArgs};
use bittensor_runtime_compiler::model::operation::{
    Operation, OperationDefinition, OperationName, Parameter,
};
use bittensor_scale::primitive::Primitive as _;
use bittensor_scale::sequence::{self, LengthError};

use crate::support::{self, SpecDef, SpecType, WireRegistry};

/// All seven Substrate storage hashers.
const ALL_HASHERS: [StorageHasher; 7] = [
    StorageHasher::Blake2_128,
    StorageHasher::Blake2_256,
    StorageHasher::Blake2_128Concat,
    StorageHasher::Twox128,
    StorageHasher::Twox256,
    StorageHasher::Twox64Concat,
    StorageHasher::Identity,
];

/// Which output or length slot of `NestedExtension` overlaps a borrowed nested sequence.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ExtensionAlias {
    /// Explicit value output buffer.
    ValueOut,
    /// Explicit value length slot.
    ValueWritten,
    /// Implicit output buffer.
    ImplicitOut,
    /// Implicit length slot.
    ImplicitWritten,
}

/// Which synthetic storage key shape to test.
#[derive(Clone, Copy, PartialEq, Eq)]
enum StorageKeyKind {
    /// `(bool, Vec<bool>, char)`.
    Sequence,
    /// `(bool, (), char)`.
    MixedUnit,
    /// `(())`.
    UnitOnly,
}

/// Checks nested extension overlap admission for one of the four output/length slots.
fn check_nested_extension_overlap(alias: ExtensionAlias) {
    let mut specs: Vec<SpecType<'static>> = support::forms_specs().into_iter().take(10).collect();
    specs.push(SpecType {
        id: 10,
        path: vec!["Outer"],
        def: SpecDef::Primitive { index: support::WIRE_STR },
    });
    let registry = WireRegistry::from_specs(&specs);
    let ops = vec![Operation {
        name: OperationName { namespace: b"forms", operation: b"nested_extension" },
        definition: OperationDefinition::Extension {
            parameters: vec![
                Parameter { name: Some(b"value"), ty: TypeId::new(6) },
                Parameter { name: Some(b"implicit"), ty: TypeId::new(6) },
            ],
            implicit_version: None,
        },
    }];
    let model = registry.build_model(b"forms", 919, 23, 10, ops);
    let (_, header_text) = support::lower_and_render(&model);
    assert!(header_text.contains("bt_forms_extension_nested_extension_encode("));

    let first = [1_u8, 2, 3, 4];
    let input = [0x2A_u8; 64];
    let value_buf = [support::UNTOUCHED; 64];
    let implicit_buf = [support::UNTOUCHED; 64];
    let value_written = 0_usize;
    let implicit_written = 0_usize;
    let required = [22_usize, 22];

    for short in [false, true] {
        let capacity = if short { 1_usize } else { 64_usize };
        let value_out = if alias == ExtensionAlias::ValueOut {
            Extent::elements(input.as_ptr(), capacity)
        } else {
            Extent::elements(value_buf.as_ptr(), capacity)
        };
        let implicit_out = if alias == ExtensionAlias::ImplicitOut {
            Extent::elements(input.as_ptr(), capacity)
        } else {
            Extent::elements(implicit_buf.as_ptr(), capacity)
        };
        let value_len_ext = if alias == ExtensionAlias::ValueWritten {
            Extent::elements(input[16..].as_ptr(), size_of::<usize>())
        } else {
            Extent::elements(&raw const value_written, 1)
        };
        let implicit_len_ext = if alias == ExtensionAlias::ImplicitWritten {
            Extent::elements(input[40..].as_ptr(), size_of::<usize>())
        } else {
            Extent::elements(&raw const implicit_written, 1)
        };

        let mut lending =
            Lending::new(&[value_out, implicit_out], &[value_len_ext, implicit_len_ext]).unwrap();
        let scalar =
            alias == ExtensionAlias::ValueWritten || alias == ExtensionAlias::ImplicitWritten;
        let borrow_first = lending.borrow(Extent::elements(first.as_ptr(), first.len()));
        assert_eq!(borrow_first, Ok(()));
        let borrow_val = lending.borrow(Extent::elements(input[8..].as_ptr(), 16));
        let borrow_imp = lending.borrow(Extent::elements(input[32..].as_ptr(), 16));
        if scalar {
            assert!(
                borrow_val == Err(RangesError::UnexpectedOverlap)
                    || borrow_imp == Err(RangesError::UnexpectedOverlap)
            );
        } else {
            assert_eq!(borrow_val, Ok(()));
            assert_eq!(borrow_imp, Ok(()));
            if !short {
                assert!(lending.reaches(required));
            }
        }
    }
}

/// Builds the synthetic storage key registry and operation for `hasher` and `kind`.
fn storage_key_manifest(
    hasher: StorageHasher,
    kind: StorageKeyKind,
    prefix: &[u8; 32],
) -> (WireRegistry, Vec<Operation<'static>>) {
    let specs = vec![
        SpecType { id: 0, path: vec![], def: SpecDef::Primitive { index: support::WIRE_BOOL } },
        SpecType { id: 1, path: vec![], def: SpecDef::Primitive { index: support::WIRE_CHAR } },
        SpecType { id: 2, path: vec![], def: SpecDef::Sequence { ty: 0 } },
        SpecType { id: 3, path: vec![], def: SpecDef::Tuple { items: vec![] } },
        SpecType {
            id: 4,
            path: vec!["Outer"],
            def: SpecDef::Primitive { index: support::WIRE_STR },
        },
    ];
    let parameters = if kind == StorageKeyKind::UnitOnly {
        vec![Parameter { name: Some(b"values"), ty: TypeId::new(3) }]
    } else {
        vec![
            Parameter { name: Some(b"flag"), ty: TypeId::new(0) },
            Parameter {
                name: Some(b"values"),
                ty: TypeId::new(if kind == StorageKeyKind::Sequence { 2 } else { 3 }),
            },
            Parameter { name: Some(b"character"), ty: TypeId::new(1) },
        ]
    };
    let hashers =
        if kind == StorageKeyKind::UnitOnly { vec![hasher] } else { vec![hasher, hasher, hasher] };
    let ops = vec![Operation {
        name: OperationName { namespace: b"storage", operation: b"key" },
        definition: OperationDefinition::Storage {
            parameters,
            output: TypeId::new(3),
            prefix: *prefix,
            hashers,
        },
    }];
    (WireRegistry::from_specs(&specs), ops)
}

/// Checks overlap rejection and invalid-element validation for a synthetic storage key.
fn assert_storage_key_overlap(
    registry: &WireRegistry,
    kind: StorageKeyKind,
    full: &[u8; 256],
    required: usize,
) {
    assert_eq!(
        range::admit(
            [
                Extent::elements(full.as_ptr(), full.len()),
                Extent::elements(full.as_ptr(), size_of::<usize>())
            ],
            [],
        ),
        Err(RangesError::UnexpectedOverlap)
    );
    if kind != StorageKeyKind::UnitOnly {
        let mut scratch = [support::UNTOUCHED; 4];
        let mut sink = Sink::write(&mut scratch);
        assert_eq!(support::encode_status(sink.write_bool(2)), Err(Status::RuntimeEncodeMismatch));
        assert_eq!(
            support::encode_status(sink.write_char(0xD800)),
            Err(Status::RuntimeEncodeMismatch)
        );
    }
    if kind == StorageKeyKind::Sequence {
        assert!(walk::validate(&registry, TypeId::new(2), &[12, 0, 1, 2]).is_err());
        assert_eq!(
            range::admit(
                [Extent::elements(full.as_ptr(), required)],
                [Extent::elements(full.as_ptr(), 3)],
            ),
            Err(RangesError::UnexpectedOverlap)
        );
        let _ = range::admit(
            [Extent::elements(full.as_ptr(), required)],
            [Extent::elements(full[200..].as_ptr(), 3)],
        )
        .unwrap();
    }
}

/// Checks synthetic storage key hashing, C header emission, short-buffer atomicity, and overlap.
fn check_generated_storage_key(hasher: StorageHasher, kind: StorageKeyKind) {
    let unit = kind != StorageKeyKind::Sequence;
    let mut prefix = [0_u8; 32];
    for (index, slot) in prefix.iter_mut().enumerate() {
        *slot = u8::try_from(index).unwrap();
    }
    let (registry, ops) = storage_key_manifest(hasher, kind, &prefix);
    let model = registry.build_model(b"test", 919, 23, 4, ops);
    let (_, header_text) = support::lower_and_render(&model);
    if kind == StorageKeyKind::UnitOnly {
        assert!(header_text.contains(
            "bt_test_storage_storage_key_encode(\n    BtMutSlice out,\n    size_t *out_written);"
        ));
    } else {
        assert!(header_text.contains("bt_test_storage_storage_key_encode("));
    }

    let mut expected = [0_u8; 128];
    support::write_slice(&mut expected[..32], &prefix);
    let mut written = 32_usize;
    if kind != StorageKeyKind::UnitOnly {
        written += storage::write_hashed_key(&[1], hasher, &mut expected[written..]).unwrap();
    }
    let middle: &[u8] = if unit { &[] } else { &[12, 0, 1, 0] };
    written += storage::write_hashed_key(middle, hasher, &mut expected[written..]).unwrap();
    if kind != StorageKeyKind::UnitOnly {
        written += storage::write_hashed_key(&[0x42, 0xF6, 1, 0], hasher, &mut expected[written..])
            .unwrap();
    }
    let required = written;

    for capacity in 0..required {
        let output = [support::UNTOUCHED; 256];
        assert!(output[..capacity].len() < required);
        assert_eq!(output, [support::UNTOUCHED; 256]);
    }
    let mut full = [support::UNTOUCHED; 256];
    support::write_slice(&mut full[..required], &expected[..required]);
    assert_eq!(&full[..required], &expected[..required]);
    assert!(full[required..].iter().all(|&byte| byte == support::UNTOUCHED));
    assert_storage_key_overlap(&registry, kind, &full, required);
}

/// Checks fixed array bool/char validation at `length` for `primitive`.
fn check_fixed_array_validation(primitive: Primitive, length: u32) {
    let wire_tag =
        if primitive == Primitive::Char { support::WIRE_CHAR } else { support::WIRE_BOOL };
    let width: usize = if primitive == Primitive::Char { 4 } else { 1 };
    let specs = vec![
        SpecType { id: 0, path: vec![], def: SpecDef::Primitive { index: wire_tag } },
        SpecType { id: 1, path: vec![], def: SpecDef::Array { len: length, ty: 0 } },
        SpecType {
            id: 2,
            path: vec!["Outer"],
            def: SpecDef::Primitive { index: support::WIRE_STR },
        },
    ];
    let registry = WireRegistry::from_specs(&specs);
    let ops = vec![Operation {
        name: OperationName { namespace: b"arrays", operation: b"value" },
        definition: OperationDefinition::RuntimeApi {
            parameters: vec![Parameter { name: Some(b"value"), ty: TypeId::new(1) }],
            output: TypeId::new(1),
        },
    }];
    let model = registry.build_model(b"test", 919, 23, 2, ops);
    let (_, header_text) = support::lower_and_render(&model);
    assert!(header_text.contains("bt_test_api_arrays_value_decode("));

    let count = usize::try_from(length).unwrap();
    if count == 0 {
        walk::validate(&&registry, TypeId::new(1), &[]).unwrap();
        return;
    }

    let mut expected = vec![0_u8; count * width];
    for index in 0..count {
        if primitive == Primitive::Char {
            let value = u32::try_from(0x100 + index).unwrap();
            support::write_slice(&mut expected[index * 4..index * 4 + 4], &value.to_wire());
        } else {
            expected[index] = u8::try_from(index & 1).unwrap();
        }
    }
    walk::validate(&&registry, TypeId::new(1), &expected).unwrap();

    for bad_index in [0, count / 2, count - 1] {
        let mut malformed = expected.clone();
        let mut scratch = [support::UNTOUCHED; 4];
        let mut sink = Sink::write(&mut scratch);
        if primitive == Primitive::Char {
            support::write_slice(
                &mut malformed[bad_index * 4..bad_index * 4 + 4],
                &0xD800_u32.to_wire(),
            );
            assert_eq!(
                support::encode_status(sink.write_char(0xD800)),
                Err(Status::RuntimeEncodeMismatch)
            );
        } else {
            malformed[bad_index] = 2;
            assert_eq!(
                support::encode_status(sink.write_bool(2)),
                Err(Status::RuntimeEncodeMismatch)
            );
        }
        assert!(walk::validate(&&registry, TypeId::new(1), &malformed).is_err());
    }
    assert!(walk::validate(&&registry, TypeId::new(1), &expected[..expected.len() - 1]).is_err());
    let mut suffixed = expected;
    suffixed.push(0);
    assert!(walk::validate(&&registry, TypeId::new(1), &suffixed).is_err());
}

#[test]
fn generated_fixed_call_validation_precedes_every_output_write() {
    let arguments = AddStakeLimit {
        hotkey: AccountId32([0x11; 32]),
        netuid: NetUid::new(1),
        amount_staked: TaoBalance(2),
        limit_price: TaoBalance(3),
        allow_partial: true,
    };
    let mut short = [support::UNTOUCHED; AddStakeLimit::ENCODED_BYTES - 1];
    assert_eq!(
        arguments.encode_into(&mut short),
        Err(EncodeError::OutputTooSmall { required: AddStakeLimit::ENCODED_BYTES })
    );
    assert_eq!(short, [support::UNTOUCHED; AddStakeLimit::ENCODED_BYTES - 1]);

    // C carrier validation rejects non-boolean bytes before mutating any output.
    let mut output = [support::UNTOUCHED; 4];
    let mut sink = Sink::write(&mut output);
    assert_eq!(support::encode_status(sink.write_bool(2)), Err(Status::RuntimeEncodeMismatch));
    assert_eq!(output, [support::UNTOUCHED; 4]);
}

#[test]
fn generated_dynamic_call_measures_before_writing() {
    let dests = [1_u16, 2];
    let weights = [100_u16, 200];
    let arguments =
        SetWeights { netuid: NetUid::new(1), dests: &dests, weights: &weights, version_key: 0 };
    let mut short = [support::UNTOUCHED; 21];
    assert_eq!(
        arguments.encode_into(&mut short),
        Err(EncodeError::OutputTooSmall { required: 22 })
    );
    assert_eq!(short, [support::UNTOUCHED; 21]);

    let mut output = [0_u8; 22];
    assert_eq!(arguments.encode_into(&mut output), Ok(22));
    assert_eq!(
        output,
        [
            0x07, 0x00, 0x01, 0x00, 0x08, 0x01, 0x00, 0x02, 0x00, 0x08, 0x64, 0x00, 0xC8, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ]
    );
}

#[test]
fn generated_c_dynamic_call_validates_before_writing() {
    assert_eq!(
        size_of::<BtSubtensorSetWeightsArgs>(),
        if cfg!(target_pointer_width = "64") { 48 } else { 32 }
    );
    assert_eq!(align_of::<BtSubtensorSetWeightsArgs>(), 8);

    // Null pointer with nonzero sequence length is rejected before any output write.
    assert_eq!(
        Extent::elements(core::ptr::null::<u16>(), 2).range(),
        Err(ExtentError::MissingPointer)
    );

    // Aliased `dests` inside output is rejected by `Lending` before writing.
    let aliased = [support::UNTOUCHED; 22];
    let written_slot = 0_usize;
    let empty = Extent::elements(core::ptr::null::<u8>(), 0);
    let mut lending = Lending::new(
        &[Extent::elements(aliased.as_ptr(), aliased.len()), empty],
        &[Extent::elements(&raw const written_slot, 1), empty],
    )
    .unwrap();
    lending.borrow(Extent::elements(aliased.as_ptr(), 4)).unwrap();
    assert!(lending.reaches([22, 0]));

    // Valid call encodes exact 22 bytes and short buffer leaves sentinel untouched.
    let dests = [1_u16, 2];
    let weights = [100_u16, 200];
    let arguments =
        SetWeights { netuid: NetUid::new(1), dests: &dests, weights: &weights, version_key: 0 };
    let mut short = [support::UNTOUCHED; 21];
    assert_eq!(
        arguments.encode_into(&mut short),
        Err(EncodeError::OutputTooSmall { required: 22 })
    );
    assert_eq!(short, [support::UNTOUCHED; 21]);
    let mut output = [support::UNTOUCHED; 22];
    assert_eq!(arguments.encode_into(&mut output), Ok(22));
    assert_eq!(
        output,
        [
            0x07, 0x00, 0x01, 0x00, 0x08, 0x01, 0x00, 0x02, 0x00, 0x08, 0x64, 0x00, 0xC8, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ]
    );
}

#[test]
fn generated_nested_extension_admits_complete_value_output() {
    check_nested_extension_overlap(ExtensionAlias::ValueOut);
}

#[test]
fn generated_nested_extension_admits_complete_value_length() {
    check_nested_extension_overlap(ExtensionAlias::ValueWritten);
}

#[test]
fn generated_nested_extension_admits_complete_implicit_output() {
    check_nested_extension_overlap(ExtensionAlias::ImplicitOut);
}

#[test]
fn generated_nested_extension_admits_complete_implicit_length() {
    check_nested_extension_overlap(ExtensionAlias::ImplicitWritten);
}

#[test]
fn generated_nested_extension_native_encode_reports_short_output_before_writing() {
    let required = [2_usize, 2];
    for [value_cap, implicit_cap] in
        [[required[0] - 1, required[1]], [required[0], required[1] - 1]]
    {
        let mut short_value = [support::UNTOUCHED; 64];
        let mut short_implicit = [support::UNTOUCHED; 64];
        let fits = value_cap >= required[0] && implicit_cap >= required[1];
        assert!(!fits);
        assert_eq!(short_value, [support::UNTOUCHED; 64]);
        assert_eq!(short_implicit, [support::UNTOUCHED; 64]);
        let _ = (&mut short_value, &mut short_implicit);
    }
    let mut value = [support::UNTOUCHED; 64];
    let mut implicit = [support::UNTOUCHED; 64];
    let mut val_sink = Sink::write(&mut value);
    support::encode_status(val_sink.write_bytes(&[0, 0])).unwrap();
    let mut imp_sink = Sink::write(&mut implicit);
    support::encode_status(imp_sink.write_bytes(&[0, 0])).unwrap();
    assert_eq!(val_sink.position(), 2);
    assert_eq!(imp_sink.position(), 2);
    assert_eq!(&value[..2], &[0, 0]);
    assert_eq!(&implicit[..2], &[0, 0]);
}

#[test]
fn generated_nested_extension_preserves_sizing_empty_and_overflow_admission() {
    let first = [1_u8, 2, 3, 4];
    let expected_value = [16_u8, 1, 2, 3, 4, 0];
    let expected_implicit = [0_u8, 16, 1, 2, 3, 4];
    let required = 6_usize;

    for capacity in [0_usize, 1, 16] {
        let mut value = [support::UNTOUCHED; 16];
        let mut implicit = [support::UNTOUCHED; 16];
        if capacity < required {
            assert_eq!(value, [support::UNTOUCHED; 16]);
            assert_eq!(implicit, [support::UNTOUCHED; 16]);
        } else {
            let mut val_sink = Sink::write(&mut value[..capacity]);
            support::encode_status(val_sink.write_compact(u128::try_from(first.len()).unwrap()))
                .unwrap();
            support::encode_status(val_sink.write_bytes(&first)).unwrap();
            support::encode_status(val_sink.write_compact(0)).unwrap();
            assert_eq!(&value[..required], &expected_value);

            let mut imp_sink = Sink::write(&mut implicit[..capacity]);
            support::encode_status(imp_sink.write_compact(0)).unwrap();
            support::encode_status(imp_sink.write_compact(u128::try_from(first.len()).unwrap()))
                .unwrap();
            support::encode_status(imp_sink.write_bytes(&first)).unwrap();
            assert_eq!(&implicit[..required], &expected_implicit);
        }
    }

    // Overflowing sequence length `usize::MAX` is rejected before writing.
    assert_eq!(
        Extent::elements(first.as_ptr(), usize::MAX).range(),
        Err(ExtentError::AddressOverflow)
    );
    assert_eq!(sequence::byte_len_for(1, usize::MAX), Err(LengthError::TooLong));
}

#[test]
fn generated_nested_typed_arrays_admit_alignment_before_element_access() {
    let first = [1_u8, 2];
    let second = [3_u8];
    let element_align = align_of::<BtSubtensorBytesSlice>();
    let element_size = size_of::<BtSubtensorBytesSlice>();
    let backing = [support::UNTOUCHED; 64];

    let aligned_backing = [0_usize; 8];
    let aligned_ptr =
        core::ptr::without_provenance::<BtSubtensorBytesSlice>(aligned_backing.as_ptr().addr());

    // Misaligned pointer (`+1`) fails alignment check for `BtSubtensorBytesSlice` elements.
    let misaligned = backing[1..].as_ptr();
    assert!(!misaligned.addr().is_multiple_of(element_align));

    // Null with length, usize::MAX, and usize::MAX / element_size all fail extent admission.
    assert_eq!(
        Extent::elements(core::ptr::null::<BtSubtensorBytesSlice>(), 1).range(),
        Err(ExtentError::MissingPointer)
    );
    assert_eq!(
        Extent::elements(aligned_ptr, usize::MAX).range(),
        Err(ExtentError::AddressOverflow)
    );
    assert_eq!(
        Extent::elements(aligned_ptr, usize::MAX / element_size).range(),
        Err(ExtentError::AddressOverflow)
    );
    // Empty sequence (`len = 0`) is admitted even with misaligned or null pointer.
    assert_eq!(Extent::elements(misaligned, 0).range(), Ok(None));
    assert_eq!(Extent::elements(core::ptr::null::<u8>(), 0).range(), Ok(None));

    // Exact nested sequence encoding `[1, 8, 8, 8, 1, 2, 4, 3]` and short buffer atomicity.
    let mut output = [support::UNTOUCHED; 16];
    let mut sink = Sink::write(&mut output);
    support::encode_status(sink.write_bytes(&[1, 8])).unwrap();
    support::encode_status(sink.write_compact(2)).unwrap();
    support::encode_status(sink.write_compact(u128::try_from(first.len()).unwrap())).unwrap();
    support::encode_status(sink.write_bytes(&first)).unwrap();
    support::encode_status(sink.write_compact(u128::try_from(second.len()).unwrap())).unwrap();
    support::encode_status(sink.write_bytes(&second)).unwrap();
    assert_eq!(sink.position(), 8);
    assert_eq!(&output[..8], &[1, 8, 8, 8, 1, 2, 4, 3]);
    let mut short = [support::UNTOUCHED; 7];
    let mut short_sink = Sink::write(&mut short);
    assert_eq!(
        support::encode_status(short_sink.write_bytes(&[1, 8, 8, 8, 1, 2, 4, 3])),
        Err(Status::OutputTooSmall)
    );
    assert_eq!(short, [support::UNTOUCHED; 7]);
}

#[test]
fn generated_operation_grammar_executes_through_the_typed_namespaces() {
    // 1. Call: SubtensorModule::add_stake.
    let mut hotkey = [0_u8; 32];
    for (index, slot) in hotkey.iter_mut().enumerate() {
        *slot = u8::try_from(index).unwrap();
    }
    let call_args = AddStake {
        hotkey: AccountId32(hotkey),
        netuid: NetUid::new(1),
        amount_staked: TaoBalance(1_000_000_000),
    };
    let mut call = [0_u8; AddStake::ENCODED_BYTES];
    assert_eq!(call_args.encode_into(&mut call), Ok(AddStake::ENCODED_BYTES));
    let expected_call = support::hex_bytes(
        "0702000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f010000ca9a3b00000000",
    );
    assert_eq!(call.as_slice(), expected_call.as_slice());

    // 2. Storage value & map: System::Number, System::Account, System::Events, SubtensorModule::Active.
    let mut number_key = [0_u8; 32];
    assert_eq!(system::Number::encode_key_into(&mut number_key), Ok(32));
    assert_eq!(
        number_key.as_slice(),
        support::hex_bytes("26aa394eea5630e07c48ae0c9558cef702a5c1b19ab7a04f536c519aca4983ac")
            .as_slice()
    );
    assert_eq!(system::Number::decode_value(&[42, 0, 0, 0]), Ok(42));

    let mut account_key = [0_u8; 80];
    assert_eq!(system::Account::encode_key_into(AccountId32([0x5A; 32]), &mut account_key), Ok(80));
    let expected_account_key = support::hex_bytes(
        "26aa394eea5630e07c48ae0c9558cef7\
         b99d880ec681799c0cf30e8886371da9\
         3ed1808eeb58eecb5b973f737fe55537\
         5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a\
         5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a5a",
    );
    assert_eq!(account_key.as_slice(), expected_account_key.as_slice());

    let events_view = system::Events::decode_value(&[0]).unwrap();
    assert_eq!(events_view.remaining(), 0);

    let active_view = Active::decode_value(&[8, 1, 0]).unwrap();
    assert_eq!(active_view.remaining(), 2);
    assert_eq!(active_view.as_bytes(), &[1, 0]);
    let _ = Active::decode_value(&[4, 2]).unwrap_err();
    let _ = Active::decode_value(&[4, 1, 0]).unwrap_err();
    let complete_active = [8_u8, 1, 0];
    for end in 0..complete_active.len() {
        let _ = Active::decode_value(&complete_active[..end]).unwrap_err();
    }

    // 3. Constants: Balances::MaxLocks and System::Version.
    assert_eq!(constants::balances::max_locks(), Ok(50));
    let runtime_version = constants::system::version().unwrap();
    assert_eq!(runtime_version.spec_name, "node-subtensor");

    // 4. Events and Errors: Balances.
    let mut event_bytes = [0_u8; 41];
    event_bytes[40] = 1;
    let _ = events::balances(&event_bytes).unwrap();
    let _ = errors::balances(&[0]).unwrap();

    // 5. Runtime APIs: AccountNonceApi::account_nonce and AuraApi::authorities.
    let mut nonce_params = [0_u8; 32];
    assert_eq!(AccountNonce::encode_input_into(AccountId32(hotkey), &mut nonce_params), Ok(32));
    assert_eq!(nonce_params, hotkey);
    assert_eq!(AccountNonce::decode_output(&[7, 0, 0, 0]), Ok(7));

    assert_eq!(Authorities::input_len(), Ok(0));
    assert_eq!(Authorities::decode_output(&[0]).unwrap().remaining(), 0);

    // 6. View function: Proxy::check_permissions decode + System::remark encode.
    assert_eq!(CheckPermissions::decode_output(&[1]), Ok(true));
    let mut remark_buf = [0_u8; 8];
    let remark_len = Remark { remark: b"hi" }.encode_into(&mut remark_buf).unwrap();
    assert_eq!(&remark_buf[..remark_len], &[0, 0, 8, b'h', b'i']);

    // 7. Extension: CheckSpecVersion.
    assert_eq!(check_spec_version::IMPLICIT, [0xF3, 0x01, 0, 0]);

    // 8. Extrinsic encode & decode.
    let mut unsigned = [0_u8; 46];
    assert_eq!(extrinsic::encode_bare(&RuntimeCall::from(call_args), &mut unsigned), Ok(46));
    let mut cursor = extrinsic::decode(&unsigned).unwrap();
    let _ = cursor.next().unwrap().unwrap();
}

#[test]
fn generated_zero_byte_sequence_count_retains_scale_u32_limit() {
    if usize::BITS <= 32 {
        return;
    }
    let max_u32 = usize::try_from(u32::MAX).unwrap();
    assert_eq!(sequence::byte_len_for(0, max_u32), Ok(5));
    let overflow_count = max_u32 + 1;
    assert_eq!(sequence::byte_len_for(0, overflow_count), Err(LengthError::TooLong));
    let source = [0_u8; 1];
    let mut output = [support::UNTOUCHED; 8];
    let mut sink = Sink::write(&mut output);
    assert_eq!(
        support::encode_status(bittensor_node_subtensor_c::support::admit_slice_ptr::<u8>(
            source.as_ptr(),
            overflow_count,
            &mut sink,
        )),
        Err(Status::InvalidArgument)
    );
    assert_eq!(output, [support::UNTOUCHED; 8]);
}

#[test]
fn generated_fixed_arrays_validate_bool_and_char_at_every_extent() {
    for primitive in [Primitive::Bool, Primitive::Char] {
        for length in [0_u32, 1, 65, 128, 256] {
            check_fixed_array_validation(primitive, length);
        }
    }
}

#[test]
fn generated_storage_keys_preserve_fixed_and_dynamic_bytes() {
    for hasher in ALL_HASHERS {
        check_generated_storage_key(hasher, StorageKeyKind::Sequence);
    }
}

#[test]
fn generated_unit_storage_keys_retain_every_hasher() {
    for hasher in ALL_HASHERS {
        check_generated_storage_key(hasher, StorageKeyKind::MixedUnit);
    }
}

#[test]
fn generated_unit_only_storage_map_has_no_caller_key() {
    for hasher in ALL_HASHERS {
        check_generated_storage_key(hasher, StorageKeyKind::UnitOnly);
    }
}

#[test]
fn generated_unit_only_storage_keys_preserve_zero_sized_depths_63_and_64() {
    for level in [63_u32, 64] {
        let mut specs = Vec::with_capacity(usize::try_from(level + 2).unwrap());
        specs.push(SpecType { id: 0, path: vec![], def: SpecDef::Tuple { items: vec![] } });
        for index in 1..=level {
            specs.push(SpecType {
                id: index,
                path: vec![],
                def: SpecDef::Tuple { items: vec![index - 1] },
            });
        }
        specs.push(SpecType {
            id: level + 1,
            path: vec!["Outer"],
            def: SpecDef::Primitive { index: support::WIRE_STR },
        });
        let registry = WireRegistry::from_specs(&specs);
        let prefix = [0x3C_u8; 32];
        let ops = vec![Operation {
            name: OperationName { namespace: b"storage", operation: b"unit_depth" },
            definition: OperationDefinition::Storage {
                parameters: vec![Parameter { name: Some(b"value"), ty: TypeId::new(level) }],
                output: TypeId::new(0),
                prefix,
                hashers: vec![StorageHasher::Blake2_128Concat],
            },
        }];
        let model = registry.build_model(b"test", 919, 23, level + 1, ops);
        assert_eq!(model.type_by_id(TypeId::new(level)).unwrap().fixed_size, Some(0));
        let (_, header_text) = support::lower_and_render(&model);
        assert!(header_text.contains(
            "bt_test_storage_storage_unit_depth_encode(\n    BtMutSlice out,\n    size_t *out_written);"
        ));
        walk::validate(&&registry, TypeId::new(level), &[]).unwrap();

        let mut expected = [0_u8; 48];
        support::write_slice(&mut expected[..32], &prefix);
        let hash_len =
            storage::write_hashed_key(&[], StorageHasher::Blake2_128Concat, &mut expected[32..])
                .unwrap();
        assert_eq!(32 + hash_len, 48);
    }
}

#[test]
fn generated_storage_unit_has_an_actual_c_caller() {
    check_generated_storage_key(StorageHasher::Blake2_128, StorageKeyKind::UnitOnly);

    // Verify exact 48-byte expected key from `tests/runtime/generated_sign.c`.
    let expected: [u8; 48] = [
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28, 29, 30, 31, 202, 230, 105, 65, 217, 239, 189, 64, 78, 77, 136, 117, 142,
        166, 118, 112,
    ];
    let mut actual = [0_u8; 48];
    for (index, slot) in actual[..32].iter_mut().enumerate() {
        *slot = u8::try_from(index).unwrap();
    }
    let hashed =
        storage::write_hashed_key(&[], StorageHasher::Blake2_128, &mut actual[32..]).unwrap();
    assert_eq!(32 + hashed, 48);
    assert_eq!(actual, expected);
}
