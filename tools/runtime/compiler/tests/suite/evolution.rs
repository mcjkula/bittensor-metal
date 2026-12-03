//! Metadata evolution tests: the pinned metadata with one fact changed, and the model and C
//! header the change reaches.

use crypto::hash::{self, sha2};
use metadata::decode::pallet::StorageEntryType;
use metadata::query;
use metadata::registry::bits::{BitOrder, BitStore};
use metadata::registry::{Primitive, TypeDef, TypeId};
use metadata::schema::SchemaError;
use runtime::extrinsic::encoding::{EncodingError, VariantError};
use runtime_compiler::header::layout::{FieldType, Scalar};
use runtime_compiler::header::{self, LowerError};
use runtime_compiler::model::construction::ConstructionError;
use runtime_compiler::model::operation::{
    CallIndex, ImplicitVersion, OperationDefinition, OperationKind, Parameter,
};
use runtime_compiler::model::{self, DeriveError, Model, PathOwnership};
use runtime_compiler::names::NameError;
use runtime_compiler::{admission, rust};
use vectors::bit_sequence;
use vectors::table::Row;

use crate::patch;

#[test]
fn metadata_evolution_changes_only_its_owning_generated_facts() {
    let mut workspace = Vec::new();
    let base = patch::open(subtensor_metadata::METADATA, &mut workspace);
    let base_model = model::derive(&base).unwrap();
    let base_c = patch::header_of(&base_model);

    let mut changed_bytes = Vec::from(subtensor_metadata::METADATA);
    changed_bytes[patch::offset_in(subtensor_metadata::METADATA, base.spec_name())] ^= 1;
    let mut changed_workspace = Vec::new();
    let changed = patch::open(&changed_bytes, &mut changed_workspace);
    let mut changed_model = model::derive(&changed).unwrap();
    assert_eq!(base_model.types, changed_model.types);
    assert_ne!(base_model.identity.metadata_hash, changed_model.identity.metadata_hash);
    changed_model.identity.metadata_hash = base_model.identity.metadata_hash;
    let renamed = header::lower(&changed_model).unwrap();
    assert_eq!(renamed.runtime_name.file_stem, "bittensor_metal_oode_subtensor");
    assert_ne!(base_c, patch::rendered(&renamed));
    changed_model.identity.runtime_name = base_model.identity.runtime_name;
    assert_eq!(base_c, patch::header_of(&changed_model));

    let account = patch::type_by_path(&base, &[b"frame_system", b"AccountInfo"]);
    let TypeDef::Composite(fields) = base.resolve(account).unwrap().type_def else {
        panic!("AccountInfo is not a composite");
    };
    let mut field_changed_bytes = Vec::from(subtensor_metadata::METADATA);
    let data = fields
        .into_iter()
        .map(Result::unwrap)
        .filter_map(|field| field.name.filter(|name| *name == b"data"))
        .next()
        .unwrap();
    let at = patch::offset_in(subtensor_metadata::METADATA, data);
    patch::write_at(&mut field_changed_bytes, at, b"auto");
    let mut field_workspace = Vec::new();
    let field_changed = patch::open(&field_changed_bytes, &mut field_workspace);
    let field_changed_model = model::derive(&field_changed).unwrap();
    let field_changed_target = header::lower(&field_changed_model).unwrap();
    assert_ne!(base_c, patch::rendered(&field_changed_target));
    let renamed_field = field_changed_target
        .fixed_types
        .iter()
        .filter(|declaration| declaration.source == "frame_system.AccountInfo")
        .flat_map(|declaration| &declaration.fields)
        .any(|field| field.name == "auto_");
    assert!(renamed_field);
}

#[test]
fn signing_requires_byte_arrays_through_the_full_identity_type_closure() {
    let mut workspace = Vec::new();
    let base = patch::open(subtensor_metadata::METADATA, &mut workspace);
    let mut bytes = Vec::from(subtensor_metadata::METADATA);
    let mut changed: usize = 0;
    for index in 0..base.type_count() {
        let ty = base.resolve(TypeId::new(index)).unwrap();
        if ty.type_def != TypeDef::Primitive(Primitive::U8) {
            continue;
        }
        let at = patch::offset_in(subtensor_metadata::METADATA, ty.path.bytes());
        assert_eq!(bytes[at..patch::after(at, 3)], [0, 5, 3]);
        bytes[patch::after(at, 2)] = 9;
        changed += 1;
    }
    assert_ne!(changed, 0);
    let mut changed_workspace = Vec::new();
    let source = patch::open(&bytes, &mut changed_workspace);
    let mismatch = SchemaError::MetadataMismatch;
    let expected = EncodingError::InvalidVariant(VariantError::InvalidField(mismatch));
    let error = ConstructionError::Encoding(expected);
    assert_eq!(model::derive(&source).unwrap_err(), DeriveError::Construction(error));
}

#[test]
fn the_model_keeps_only_the_operation_type_closure() {
    let mut workspace = Vec::new();
    let value = patch::open(subtensor_metadata::METADATA, &mut workspace);
    let model = model::derive(&value).unwrap();
    for operation in &model.operations {
        for parameter in operation.parameters() {
            assert!(model.type_by_id(parameter.ty).unwrap().reachable_from_input);
        }
        if let Some(output) = operation.output() {
            assert!(model.type_by_id(output).is_some());
        }
    }
    assert!(model.type_by_id(model.outer_call).unwrap().recursive);
    let alpha = value.storage_entry_by_name(b"SubtensorModule", b"AlphaV2").unwrap().unwrap();
    let StorageEntryType::Map(map) = alpha.entry.ty else { panic!("AlphaV2 is not a map") };
    assert!(model.type_by_id(map.key_ty).is_none());
    let TypeDef::Tuple(key_types) = value.resolve(map.key_ty).unwrap().type_def else {
        panic!("the key of AlphaV2 is not a tuple");
    };
    let operation = model
        .operations
        .iter()
        .find(|operation| {
            operation.kind() == OperationKind::Storage
                && operation.name.namespace == b"SubtensorModule"
                && operation.name.operation == b"AlphaV2"
        })
        .unwrap();
    assert_eq!(map.hashers.len(), operation.parameters().len());
    let keys: Vec<TypeId> = key_types.iter().map(Result::unwrap).collect();
    let parameters: Vec<TypeId> =
        operation.parameters().iter().map(|parameter| parameter.ty).collect();
    assert_eq!(keys, parameters);
}

#[test]
fn the_version_identity_follows_the_validated_system_version() {
    let mut workspace = Vec::new();
    let base = patch::open(subtensor_metadata::METADATA, &mut workspace);
    let version = base.constant_value(b"System", b"Version").unwrap();
    let encoded = version.encoded;
    let (spec_name_prefix, spec_name_len) = patch::compact_length(encoded);
    let impl_name = patch::after(spec_name_prefix, spec_name_len);
    let (impl_name_prefix, impl_name_len) = patch::compact_length(&encoded[impl_name..]);
    let spec_version =
        patch::after(patch::after(impl_name, impl_name_prefix), patch::after(impl_name_len, 4));
    let apis = patch::after(spec_version, 8);
    let (apis_prefix, api_count) = patch::compact_length(&encoded[apis..]);
    let transaction_version =
        patch::after(patch::after(apis, apis_prefix), api_count.checked_mul(12).unwrap());
    assert_eq!(patch::read_u32(encoded, spec_version), base.spec_version());
    assert_eq!(patch::read_u32(encoded, transaction_version), base.transaction_version());

    let start = patch::offset_in(subtensor_metadata::METADATA, encoded);
    let mut bytes = Vec::from(subtensor_metadata::METADATA);
    patch::write_at(&mut bytes, patch::after(start, spec_version), &919_u32.to_le_bytes());
    patch::write_at(&mut bytes, patch::after(start, transaction_version), &23_u32.to_le_bytes());
    let mut changed_workspace = Vec::new();
    let changed = patch::open(&bytes, &mut changed_workspace);
    assert_eq!(changed.spec_version(), 919);
    assert_eq!(changed.transaction_version(), 23);
    let model = model::derive(&changed).unwrap();
    assert_eq!(model.identity.spec_version, 919);
    assert_eq!(model.identity.transaction_version, 23);
}

/// Returns the implicit version of the extension `identifier` of `model`.
fn implicit_version(model: &Model<'_>, identifier: &[u8]) -> Option<ImplicitVersion> {
    let found = model.operations.iter().find(|operation| {
        operation.kind() == OperationKind::Extension && operation.name.operation == identifier
    });
    match found.map(|operation| &operation.definition) {
        Some(OperationDefinition::Extension { parameters: _, implicit_version }) => {
            *implicit_version
        }
        other => panic!("{other:?} is not the extension"),
    }
}

#[test]
fn the_version_binding_precedes_identifier_normalization() {
    let mut workspace = Vec::new();
    let base = patch::open(subtensor_metadata::METADATA, &mut workspace);
    let base_model = model::derive(&base).unwrap();
    let extrinsic = base.extrinsic().unwrap();
    let identifier = extrinsic
        .extensions
        .into_iter()
        .map(Result::unwrap)
        .map(|extension| extension.identifier)
        .find(|identifier| *identifier == b"CheckSpecVersion")
        .unwrap();
    let at = patch::offset_in(subtensor_metadata::METADATA, identifier);
    assert_eq!(
        usize::from(subtensor_metadata::METADATA[patch::before(at, 1)]),
        identifier.len() << 2_u32
    );
    let mut bytes = Vec::with_capacity(patch::after(subtensor_metadata::METADATA.len(), 1));
    bytes.extend_from_slice(&subtensor_metadata::METADATA[..patch::before(at, 1)]);
    patch::push_compact(&mut bytes, 17);
    bytes.extend_from_slice(b"Check_SpecVersion");
    bytes.extend_from_slice(&subtensor_metadata::METADATA[patch::after(at, identifier.len())..]);
    let mut changed_workspace = Vec::new();
    let changed = patch::open(&bytes, &mut changed_workspace);
    let changed_model = model::derive(&changed).unwrap();
    assert_eq!(
        implicit_version(&base_model, b"CheckSpecVersion"),
        Some(ImplicitVersion::SpecVersion)
    );
    assert_eq!(implicit_version(&changed_model, b"Check_SpecVersion"), None);
}

#[test]
fn runtime_names_determine_the_c_target_names() {
    let mut workspace = Vec::new();
    let value = patch::open(subtensor_metadata::METADATA, &mut workspace);
    let mut model = model::derive(&value).unwrap();
    let cases = [
        ["node-subtensor", "node_subtensor", "NodeSubtensor", "NODE_SUBTENSOR"],
        ["statemint", "statemint", "Statemint", "STATEMINT"],
        ["123-main", "x_123_main", "X123Main", "X_123_MAIN"],
    ];
    for [runtime_name, snake, pascal, upper] in cases {
        model.identity.runtime_name = runtime_name.as_bytes();
        let target = header::lower(&model).unwrap();
        assert_eq!(target.identity.runtime_name, runtime_name.as_bytes());
        assert_eq!(target.runtime_name.file_stem, format!("bittensor_metal_{snake}"));
        assert_eq!(target.runtime_name.type_prefix, format!("BittensorMetal{pascal}"));
        assert_eq!(target.runtime_name.macro_prefix, format!("BITTENSOR_METAL_{upper}_"));
        assert_eq!(target.extrinsic.cursor_type, format!("BittensorMetal{pascal}ExtrinsicCursor"));
        let next = format!("bittensor_metal_{snake}_extrinsic_cursor_next");
        assert_eq!(target.extrinsic.cursor_next_function, next);
    }
    model.identity.runtime_name = b"___";
    assert_eq!(header::lower(&model).unwrap_err(), LowerError::Name(NameError::Empty));
}

#[test]
fn a_custom_metadata_value_reaches_the_c_target() {
    let mut workspace = Vec::new();
    let base = patch::open(subtensor_metadata::METADATA, &mut workspace);
    let alpha = base.storage_entry_by_name(b"SubtensorModule", b"AlphaV2").unwrap().unwrap();
    let StorageEntryType::Map(map) = alpha.entry.ty else { panic!("AlphaV2 is not a map") };
    let custom_type = map.key_ty;
    let size = base.fixed_encoded_len(custom_type).unwrap().unwrap();
    assert_eq!(subtensor_metadata::METADATA.last(), Some(&0));
    let mut bytes = Vec::from(
        &subtensor_metadata::METADATA[..patch::before(subtensor_metadata::METADATA.len(), 1)],
    );
    patch::push_compact(&mut bytes, 1);
    patch::push_text(&mut bytes, b"x");
    patch::push_compact(&mut bytes, custom_type.get());
    patch::push_compact(&mut bytes, u32::try_from(size).unwrap());
    bytes.resize(patch::after(bytes.len(), size), 0);
    let mut changed_workspace = Vec::new();
    let changed = patch::open(&bytes, &mut changed_workspace);
    let model = model::derive(&changed).unwrap();
    let last = model.operations.last().unwrap();
    assert!(matches!(
        last.definition,
        OperationDefinition::CustomValue { output, value: _ } if output == custom_type
    ));
    assert!(model.type_by_id(custom_type).is_some());
    let target = header::lower(&model).unwrap();
    let operation = target.operations.last().unwrap();
    assert_eq!(operation.source, "Custom.x");
    let output = operation.output.as_ref().unwrap();
    assert_eq!(output.function, "bittensor_metal_node_subtensor_custom_x_decode");
}

/// Returns the parsed bytes of hex cell `column` in `row`.
fn row_bytes(row: &Row, column: &str) -> Vec<u8> {
    let cell = row.get(column).unwrap();
    let mut output = vec![0_u8; cell.byte_len()];
    cell.parse_bytes_into(&mut output).unwrap();
    output
}

/// Returns the unsigned integer cell `column` in `row`.
fn row_unsigned(row: &Row, column: &str) -> usize {
    usize::try_from(row.get(column).unwrap().parse_unsigned().unwrap()).unwrap()
}

/// Finds a type in `model` whose definition is the unit tuple `()`.
fn find_unit_type(model: &Model<'_>) -> TypeId {
    model
        .types
        .iter()
        .find(|ty| matches!(ty.source.type_def, TypeDef::Tuple(items) if items.is_empty()))
        .expect("model holds a unit tuple")
        .source
        .type_id
}

/// Finds a type in `model` whose definition is `Primitive::wanted`.
fn find_primitive_type(model: &Model<'_>, wanted: Primitive) -> TypeId {
    model
        .types
        .iter()
        .find(|ty| ty.source.type_def == TypeDef::Primitive(wanted))
        .expect("model holds the primitive")
        .source
        .type_id
}

#[test]
fn recursive_scale_info_paths_preserve_asset_hub_type_identity() {
    let mut workspace = Vec::new();
    let value = patch::open(vectors::metadata::POLKADOT_ASSET_HUB_V16, &mut workspace);
    let model = model::derive(&value).unwrap();
    assert_eq!(model.path_owner(TypeId::new(860)).unwrap().value.source.type_id, TypeId::new(823));
    assert_eq!(model.type_by_id(TypeId::new(196)).unwrap().path_ownership, PathOwnership::Owner);
    assert_eq!(model.type_by_id(TypeId::new(251)).unwrap().path_ownership, PathOwnership::Alias);
    for id in [196_u32, 251] {
        let ty = model.type_by_id(TypeId::new(id)).unwrap();
        assert_eq!(ty.path, &[b"staging_xcm".as_slice(), b"v4", b"Instruction"]);
    }
}

#[test]
fn compiler_bit_sequence_formats_match_upstream_v16_metadata() {
    let base_metadata = vectors::metadata::SUBTENSOR_SPEC452_V16;
    let mut base_digest = [0_u8; sha2::SHA256_DIGEST_BYTES];
    hash::sha2_256(base_metadata, &mut base_digest);
    let mut seen = [[false; 2]; 4];

    for (index, row) in bit_sequence::METADATA.rows().enumerate() {
        if row_unsigned(&row, "version") != 16 {
            continue;
        }
        assert_eq!(row_bytes(&row, "base_sha256").as_slice(), &base_digest);
        let mut bytes = Vec::new();
        let mut cursor: usize = 0;
        for patch in bit_sequence::METADATA_PATCHES
            .rows()
            .filter(|patch| row_unsigned(patch, "row") == index)
        {
            let expected = row_bytes(&patch, "expected");
            let offset = row_unsigned(&patch, "offset");
            let end = patch::after(offset, expected.len());
            assert!(offset >= cursor);
            assert_eq!(&base_metadata[offset..end], expected.as_slice());
            bytes.extend_from_slice(&base_metadata[cursor..offset]);
            bytes.extend_from_slice(&row_bytes(&patch, "replacement"));
            cursor = end;
        }
        bytes.extend_from_slice(&base_metadata[cursor..]);

        let mut workspace = Vec::new();
        let value = patch::open(&bytes, &mut workspace);
        let model = model::derive(&value).unwrap();
        let admitted = admission::admit(&model).unwrap();
        let c_target = header::lower(admitted.model()).unwrap();
        assert_ne!(patch::rendered(&c_target), "");

        let type_id = TypeId::new(u32::try_from(row_unsigned(&row, "type_id")).unwrap());
        let TypeDef::BitSequence(source) = value.resolve(type_id).unwrap().type_def else {
            panic!("fixture type {type_id:?} is not a bit sequence");
        };
        let format = query::bit_sequence_format(&value, source).unwrap();
        assert_eq!(format.store.byte_len() * 8, row_unsigned(&row, "store"));
        let order_slot = usize::from(matches!(format.order, BitOrder::Msb0));
        assert_eq!(order_slot, row_unsigned(&row, "order"));

        let model_ty = model.type_by_id(type_id).unwrap();
        let TypeDef::BitSequence(model_bits) = model_ty.source.type_def else {
            panic!("model type {type_id:?} is not a bit sequence");
        };
        assert_eq!(model_bits.store_type, source.store_type);
        assert_eq!(model_bits.order_type, source.order_type);
        let emitted_store = model.type_by_id(model_bits.store_type).unwrap();
        assert_eq!(
            emitted_store.source.type_def,
            value.resolve(source.store_type).unwrap().type_def
        );
        let emitted_order = model.type_by_id(model_bits.order_type).unwrap();
        let expected_path: Vec<&[u8]> =
            value.resolve(source.order_type).unwrap().path.iter().map(Result::unwrap).collect();
        assert_eq!(emitted_order.path, expected_path);

        let store_slot = match format.store {
            BitStore::U8 => 0,
            BitStore::U16 => 1,
            BitStore::U32 => 2,
            BitStore::U64 => 3,
        };
        assert!(!seen[store_slot][order_slot]);
        seen[store_slot][order_slot] = true;
    }

    for orders in seen {
        for found in orders {
            assert!(found);
        }
    }
}

#[test]
fn pathless_recursive_input_bindings_encode_nested_sequences() {
    let mut workspace = Vec::new();
    let base = patch::open(subtensor_metadata::METADATA, &mut workspace);
    let (first, end, count) = patch::registry(subtensor_metadata::METADATA);
    let method = base.runtime_api_method_by_name(b"Core", b"execute_block").unwrap().unwrap();
    let params: Vec<_> = method.params.into_iter().map(Result::unwrap).collect();
    assert_eq!(params.len(), 1);
    let argument_type_at = patch::after(
        patch::offset_in(subtensor_metadata::METADATA, params[0].name),
        params[0].name.len(),
    );
    let argument_type_end = patch::after(
        argument_type_at,
        patch::read_compact(&subtensor_metadata::METADATA[argument_type_at..]).0,
    );

    let recursive_id = count;
    let mut bytes = Vec::from(&subtensor_metadata::METADATA[..5]);
    patch::push_compact(&mut bytes, patch::added(count, 1));
    bytes.extend_from_slice(&subtensor_metadata::METADATA[first..end]);
    // Appended type `recursive_id`: empty path, no params, TypeDef::Sequence(recursive_id), no docs.
    patch::push_compact(&mut bytes, recursive_id);
    bytes.extend_from_slice(&[0, 0, 2]);
    patch::push_compact(&mut bytes, recursive_id);
    bytes.push(0);
    bytes.extend_from_slice(&subtensor_metadata::METADATA[end..argument_type_at]);
    patch::push_compact(&mut bytes, recursive_id);
    bytes.extend_from_slice(&subtensor_metadata::METADATA[argument_type_end..]);

    let mut changed_workspace = Vec::new();
    let value = patch::open(&bytes, &mut changed_workspace);
    let model = model::derive(&value).unwrap();
    let ty = model.type_by_id(TypeId::new(recursive_id)).unwrap();
    assert!(ty.recursive);
    assert_eq!(ty.path, Vec::<&[u8]>::new());
    assert!(ty.reachable_from_input);

    let admitted = admission::admit(&model).unwrap();
    let c_target = header::lower(admitted.model()).unwrap();
    let header_text = patch::rendered(&c_target);
    assert!(header_text.contains("BittensorMetalNodeSubtensorCoreExecuteBlockBlockInput"));
    let rust_interface = rust::lower(admitted, &c_target, &value).unwrap();
    let files = rust::render(&rust_interface, &c_target).unwrap();
    assert_ne!(files.len(), 0);
}

#[test]
fn constructed_u32_call_elides_unit_parameters_without_losing_wire_bytes() {
    let mut workspace = Vec::new();
    let value = patch::open(subtensor_metadata::METADATA, &mut workspace);
    let mut model = model::derive(&value).unwrap();
    let unit_ty = find_unit_type(&model);
    let u32_ty = find_primitive_type(&model, Primitive::U32);

    let remark = model
        .operations
        .iter_mut()
        .find(|operation| {
            operation.kind() == OperationKind::Call
                && operation.name.namespace == b"System"
                && operation.name.operation == b"remark"
        })
        .unwrap();
    remark.definition = OperationDefinition::Call {
        indices: CallIndex { pallet: 9, call: 7 },
        parameters: vec![
            Parameter { name: Some(b"count"), ty: unit_ty },
            Parameter { name: Some(b"count"), ty: u32_ty },
        ],
    };

    let target = header::lower(&model).unwrap();
    let lowered =
        target.operations.iter().find(|operation| operation.source == "System.remark").unwrap();
    let input = lowered.input.as_ref().unwrap();
    assert_eq!(input.fields.len(), 1);
    assert_eq!(input.fields[0].name, "count");
    assert_eq!(input.fields[0].ty, FieldType::Scalar(Scalar::U32));
    let size_macro = target
        .integers
        .iter()
        .find(|integer| {
            integer.name == "BITTENSOR_METAL_NODE_SUBTENSOR_SYSTEM_REMARK_ENCODED_BYTES"
        })
        .unwrap();
    assert_eq!(size_macro.value, 6);
}

#[test]
fn nullable_parameter_names_retain_original_positions_after_unit_elision() {
    let mut workspace = Vec::new();
    let value = patch::open(subtensor_metadata::METADATA, &mut workspace);
    let mut model = model::derive(&value).unwrap();
    let unit_ty = find_unit_type(&model);
    let u8_ty = find_primitive_type(&model, Primitive::U8);

    let execute_block = model
        .operations
        .iter_mut()
        .find(|operation| {
            operation.kind() == OperationKind::RuntimeApi
                && operation.name.namespace == b"Core"
                && operation.name.operation == b"execute_block"
        })
        .unwrap();
    let OperationDefinition::RuntimeApi { parameters, output: _ } = &mut execute_block.definition
    else {
        panic!("Core.execute_block is not a runtime API");
    };
    *parameters = vec![
        Parameter { name: None, ty: unit_ty },
        Parameter { name: None, ty: u8_ty },
        Parameter { name: Some(b"field_0"), ty: u8_ty },
        Parameter { name: None, ty: u8_ty },
    ];

    let target = header::lower(&model).unwrap();
    let lowered = target
        .operations
        .iter()
        .find(|operation| operation.source == "Core.execute_block")
        .unwrap();
    let input = lowered.input.as_ref().unwrap();
    let names: Vec<&str> = input.fields.iter().map(|field| field.name.as_str()).collect();
    assert_eq!(names, vec!["field_1", "field_0", "field_3"]);

    let updated_execute_block = model
        .operations
        .iter_mut()
        .find(|operation| {
            operation.kind() == OperationKind::RuntimeApi
                && operation.name.namespace == b"Core"
                && operation.name.operation == b"execute_block"
        })
        .unwrap();
    let OperationDefinition::RuntimeApi { parameters: updated_parameters, output: _ } =
        &mut updated_execute_block.definition
    else {
        panic!("Core.execute_block is not a runtime API");
    };
    *updated_parameters = vec![
        Parameter { name: None, ty: unit_ty },
        Parameter { name: None, ty: u8_ty },
        Parameter { name: Some(b""), ty: u8_ty },
        Parameter { name: Some(b"field_0"), ty: u8_ty },
        Parameter { name: None, ty: u8_ty },
    ];
    assert_eq!(header::lower(&model).unwrap_err(), LowerError::Name(NameError::Empty));
}
