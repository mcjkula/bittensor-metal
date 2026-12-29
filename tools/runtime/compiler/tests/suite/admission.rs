//! Generation-time admission failures: the pinned model with one fact changed fails with the
//! expected admission error class.

use bittensor_metadata::decode::QueryError;
use bittensor_metadata::registry::{PortableType, Primitive, TypeDef, TypeId, portable};
use bittensor_metadata::schema::SchemaError;
use bittensor_metadata::value::WalkError;
use bittensor_runtime::encoding::EncodingError;
use bittensor_runtime_compiler::admission::{self, AdmissionError};
use bittensor_runtime_compiler::model::construction::ConstructionError;
use bittensor_runtime_compiler::model::operation::{
    ImplicitVersion, Operation, OperationDefinition, OperationKind, OperationName, Parameter,
};
use bittensor_runtime_compiler::model::{self, DeriveError, Model};

use crate::patch;

/// A type id no registry of these tests holds.
const ABSENT: TypeId = TypeId::new(u32::MAX);

/// The registry size the replacement types decode against.
const REGISTRY_BOUND: u32 = 1 << 30;

/// A `u32` constant value one byte short.
const SHORT_U32: &[u8] = &[0, 0, 0];

/// One field of a replacement type: its name, if it has one, and its type.
#[derive(Debug, Clone, Copy)]
struct FieldSpec<'name> {
    /// The source name.
    name: Option<&'name [u8]>,
    /// The type.
    ty: TypeId,
}

/// One variant of a replacement enum.
#[derive(Debug, Clone, Copy)]
struct VariantSpec<'spec> {
    /// The name.
    name: &'spec [u8],
    /// The tag.
    index: u8,
    /// The fields.
    fields: &'spec [FieldSpec<'spec>],
}

/// Returns the pinned model.
fn pinned(workspace: &mut Vec<u8>) -> Model<'_> {
    model::derive(&patch::open(subtensor_metadata::METADATA, workspace)).unwrap()
}

/// Returns the model id of the first type whose definition is `primitive`.
fn primitive(model: &Model<'_>, primitive: Primitive) -> TypeId {
    let found = model.types.iter().find(|ty| ty.source.type_def == TypeDef::Primitive(primitive));
    found.unwrap().source.type_id
}

/// Returns the index of the first operation of `kind`.
fn operation_of(model: &Model<'_>, kind: OperationKind) -> usize {
    model.operations.iter().position(|operation| operation.kind() == kind).unwrap()
}

/// Returns the index of the version extension `version`.
fn version_extension(model: &Model<'_>, version: ImplicitVersion) -> usize {
    let found = model.operations.iter().position(|operation| {
        matches!(
            operation.definition,
            OperationDefinition::Extension { implicit_version: Some(found), parameters: _ }
                if found == version
        )
    });
    found.unwrap()
}

/// Returns the index of the model type `id`.
fn type_at(model: &Model<'_>, id: TypeId) -> usize {
    usize::try_from(model.type_index(id).unwrap()).unwrap()
}

/// Appends `fields` in their scale-info encoding.
fn push_fields(writer: &mut Vec<u8>, fields: &[FieldSpec<'_>]) {
    patch::push_compact(writer, u32::try_from(fields.len()).unwrap());
    for field in fields {
        match field.name {
            Some(name) => {
                writer.push(1);
                patch::push_text(writer, name);
            }
            None => writer.push(0),
        }
        patch::push_compact(writer, field.ty.get());
        writer.extend_from_slice(&[0, 0]);
    }
}

/// Returns the portable type `id` without a path, whose definition is the scale-info encoding
/// `definition`.
fn entry(id: TypeId, definition: &[u8]) -> Vec<u8> {
    let mut writer = Vec::new();
    patch::push_compact(&mut writer, id.get());
    writer.extend_from_slice(&[0, 0]);
    writer.extend_from_slice(definition);
    writer.push(0);
    writer
}

/// Returns the struct `id` of `fields`.
fn composite(id: TypeId, fields: &[FieldSpec<'_>]) -> Vec<u8> {
    let mut definition = vec![0];
    push_fields(&mut definition, fields);
    entry(id, &definition)
}

/// Returns the enum `id` of `variants`.
fn variant(id: TypeId, variants: &[VariantSpec<'_>]) -> Vec<u8> {
    let mut definition = vec![1];
    patch::push_compact(&mut definition, u32::try_from(variants.len()).unwrap());
    for spec in variants {
        patch::push_text(&mut definition, spec.name);
        push_fields(&mut definition, spec.fields);
        definition.extend_from_slice(&[spec.index, 0]);
    }
    entry(id, &definition)
}

/// Decodes the replacement type `bytes`.
fn decoded(bytes: &[u8]) -> PortableType<'_> {
    let (ty, rest) = portable::decode_portable_type(bytes, REGISTRY_BOUND).unwrap();
    assert_eq!(rest, &[]);
    ty
}

/// Replaces the definition of the model type `id` with the one `bytes` encode.
fn replace<'bytes>(model: &mut Model<'bytes>, id: TypeId, bytes: &'bytes [u8]) {
    let index = type_at(model, id);
    model.types[index].source = decoded(bytes);
}

/// The named field `name` of type `ty`.
const fn named(name: &[u8], ty: TypeId) -> FieldSpec<'_> {
    FieldSpec { name: Some(name), ty }
}

/// The unnamed field of type `ty`.
const fn unnamed(ty: TypeId) -> FieldSpec<'static> {
    FieldSpec { name: None, ty }
}

#[test]
fn the_pinned_model_is_admitted() {
    let mut workspace = Vec::new();
    let model = pinned(&mut workspace);
    let admitted = admission::admit(&model).unwrap();
    assert_eq!(admitted.model(), &model);
}

#[test]
fn a_duplicated_source_type_id_is_rejected() {
    let mut workspace = Vec::new();
    let mut model = pinned(&mut workspace);
    let first = model.types[0].source.type_id;
    model.types[1].source.type_id = first;
    assert_eq!(admission::admit(&model), Err(AdmissionError::DuplicateTypeId { ty: first }));
}

#[test]
fn a_definition_naming_a_type_outside_the_model_is_rejected() {
    let mut workspace = Vec::new();
    let mut model = pinned(&mut workspace);
    let boolean = primitive(&model, Primitive::Bool);
    let mut definition = vec![2];
    patch::push_compact(&mut definition, REGISTRY_BOUND - 1);
    let bytes = entry(boolean, &definition);
    replace(&mut model, boolean, &bytes);
    let ty = TypeId::new(REGISTRY_BOUND - 1);
    assert_eq!(admission::admit(&model), Err(AdmissionError::UnknownType { ty }));
}

#[test]
fn an_operation_naming_a_type_outside_the_model_is_rejected() {
    let mut workspace = Vec::new();
    let mut model = pinned(&mut workspace);
    let event = operation_of(&model, OperationKind::Event);
    model.operations[event].definition = OperationDefinition::Event { output: ABSENT };
    assert_eq!(admission::admit(&model), Err(AdmissionError::UnknownType { ty: ABSENT }));
}

#[test]
fn fields_mixing_named_and_unnamed_are_rejected() {
    let mut workspace = Vec::new();
    let mut model = pinned(&mut workspace);
    let boolean = primitive(&model, Primitive::Bool);
    let word = primitive(&model, Primitive::U32);
    let bytes = composite(boolean, &[named(b"first", word), unnamed(word)]);
    replace(&mut model, boolean, &bytes);
    assert_eq!(admission::admit(&model), Err(AdmissionError::InvalidFieldNaming { ty: boolean }));
}

#[test]
fn colliding_field_names_are_rejected() {
    let mut workspace = Vec::new();
    let mut model = pinned(&mut workspace);
    let boolean = primitive(&model, Primitive::Bool);
    let word = primitive(&model, Primitive::U32);
    let bytes = composite(boolean, &[named(b"same", word), named(b"same", word)]);
    replace(&mut model, boolean, &bytes);
    assert_eq!(admission::admit(&model), Err(AdmissionError::DuplicateFieldName { ty: boolean }));
}

#[test]
fn a_duplicated_variant_tag_is_rejected() {
    let mut workspace = Vec::new();
    let mut model = pinned(&mut workspace);
    let boolean = primitive(&model, Primitive::Bool);
    let bytes = variant(
        boolean,
        &[
            VariantSpec { name: b"First", index: 7, fields: &[] },
            VariantSpec { name: b"Second", index: 7, fields: &[] },
        ],
    );
    replace(&mut model, boolean, &bytes);
    assert_eq!(
        admission::admit(&model),
        Err(AdmissionError::DuplicateVariantIndex { ty: boolean, index: 7 })
    );
}

#[test]
fn a_duplicated_variant_name_is_rejected() {
    let mut workspace = Vec::new();
    let mut model = pinned(&mut workspace);
    let boolean = primitive(&model, Primitive::Bool);
    let bytes = variant(
        boolean,
        &[
            VariantSpec { name: b"Same", index: 0, fields: &[] },
            VariantSpec { name: b"Same", index: 1, fields: &[] },
        ],
    );
    replace(&mut model, boolean, &bytes);
    assert_eq!(admission::admit(&model), Err(AdmissionError::DuplicateVariantName { ty: boolean }));
}

#[test]
fn the_fields_of_a_variant_are_admitted_as_fields() {
    let mut workspace = Vec::new();
    let mut model = pinned(&mut workspace);
    let boolean = primitive(&model, Primitive::Bool);
    let word = primitive(&model, Primitive::U32);
    let fields = [named(b"same", word), named(b"same", word)];
    let bytes = variant(boolean, &[VariantSpec { name: b"Only", index: 0, fields: &fields }]);
    replace(&mut model, boolean, &bytes);
    assert_eq!(admission::admit(&model), Err(AdmissionError::DuplicateFieldName { ty: boolean }));
}

#[test]
fn a_bit_sequence_whose_store_is_no_unsigned_integer_is_rejected() {
    let mut workspace = Vec::new();
    let mut model = pinned(&mut workspace);
    let boolean = primitive(&model, Primitive::Bool);
    let word = primitive(&model, Primitive::U32);
    let mut definition = vec![7];
    patch::push_compact(&mut definition, boolean.get());
    patch::push_compact(&mut definition, word.get());
    let bytes = entry(boolean, &definition);
    replace(&mut model, boolean, &bytes);
    assert_eq!(
        admission::admit(&model),
        Err(AdmissionError::InvalidBitSequence { ty: boolean, source: QueryError::Malformed })
    );
}

#[test]
fn a_second_extrinsic_operation_is_rejected() {
    let mut workspace = Vec::new();
    let mut model = pinned(&mut workspace);
    let extrinsic = model.operations[operation_of(&model, OperationKind::Extrinsic)].clone();
    model.operations.push(extrinsic);
    let operation = model.operations.len() - 1;
    assert_eq!(admission::admit(&model), Err(AdmissionError::DuplicateExtrinsic { operation }));
}

#[test]
fn an_absent_outer_call_type_is_rejected() {
    let mut workspace = Vec::new();
    let mut model = pinned(&mut workspace);
    model.outer_call = ABSENT;
    assert_eq!(admission::admit(&model), Err(AdmissionError::MissingOuterCall { ty: ABSENT }));
}

#[test]
fn an_extrinsic_outer_call_that_is_not_a_variant_is_rejected() {
    let mut workspace = Vec::new();
    let mut model = pinned(&mut workspace);
    let word = primitive(&model, Primitive::U32);
    let outer_call = model.outer_call;
    let bytes = composite(outer_call, &[named(b"payload", word)]);
    replace(&mut model, outer_call, &bytes);
    let extrinsic = model.operations[operation_of(&model, OperationKind::Extrinsic)].clone();
    model.operations = vec![extrinsic];
    assert_eq!(admission::admit(&model), Err(AdmissionError::InvalidOuterCall { ty: outer_call }));
}

#[test]
fn a_call_whose_pallet_is_absent_from_the_outer_call_is_rejected() {
    let mut workspace = Vec::new();
    let mut model = pinned(&mut workspace);
    let call = operation_of(&model, OperationKind::Call);
    let OperationDefinition::Call { indices, parameters: _ } =
        &mut model.operations[call].definition
    else {
        panic!("the operation is not a call");
    };
    indices.pallet = u8::MAX;
    assert_eq!(admission::admit(&model), Err(AdmissionError::UnknownPallet { pallet: u8::MAX }));
}

/// Returns the pinned model with the outer call replaced by the enum `bytes` encode, whose one
/// pallet variant is the pallet of the first call; the operations are that call and the
/// extrinsic.
fn one_pallet<'bytes>(model: &mut Model<'bytes>, bytes: &'bytes [u8]) {
    let call = model.operations[operation_of(model, OperationKind::Call)].clone();
    let extrinsic = model.operations[operation_of(model, OperationKind::Extrinsic)].clone();
    model.operations = vec![extrinsic, call];
    let outer_call = model.outer_call;
    replace(model, outer_call, bytes);
}

/// Returns the pallet index of the first call of `model`.
fn first_pallet(model: &Model<'_>) -> u8 {
    let call = &model.operations[operation_of(model, OperationKind::Call)];
    let OperationDefinition::Call { indices, parameters: _ } = call.definition else {
        panic!("the operation is not a call");
    };
    indices.pallet
}

#[test]
fn an_outer_call_variant_without_one_unnamed_field_is_rejected() {
    let mut workspace = Vec::new();
    let mut model = pinned(&mut workspace);
    let pallet = first_pallet(&model);
    let word = primitive(&model, Primitive::U32);
    let fields = [named(b"call", word)];
    let bytes =
        variant(model.outer_call, &[VariantSpec { name: b"P", index: pallet, fields: &fields }]);
    one_pallet(&mut model, &bytes);
    assert_eq!(admission::admit(&model), Err(AdmissionError::InvalidPalletVariant { pallet }));
}

#[test]
fn a_pallet_call_that_is_not_a_variant_is_rejected() {
    let mut workspace = Vec::new();
    let mut model = pinned(&mut workspace);
    let pallet = first_pallet(&model);
    let word = primitive(&model, Primitive::U32);
    let fields = [unnamed(word)];
    let bytes =
        variant(model.outer_call, &[VariantSpec { name: b"P", index: pallet, fields: &fields }]);
    one_pallet(&mut model, &bytes);
    assert_eq!(admission::admit(&model), Err(AdmissionError::InvalidPalletCall { pallet }));
}

#[test]
fn a_call_index_absent_from_its_pallet_call_is_rejected() {
    let mut workspace = Vec::new();
    let mut model = pinned(&mut workspace);
    let call = operation_of(&model, OperationKind::Call);
    let OperationDefinition::Call { indices, parameters: _ } =
        &mut model.operations[call].definition
    else {
        panic!("the operation is not a call");
    };
    indices.call = u8::MAX;
    let absent = *indices;
    assert_eq!(admission::admit(&model), Err(AdmissionError::UnknownCall { indices: absent }));
}

/// Returns the index of the first call with a parameter.
fn call_with_parameters(model: &Model<'_>) -> usize {
    let found = model.operations.iter().position(|operation| {
        operation.kind() == OperationKind::Call && !operation.parameters().is_empty()
    });
    found.unwrap()
}

#[test]
fn a_call_parameter_count_differing_from_its_pallet_call_is_rejected() {
    let mut workspace = Vec::new();
    let mut model = pinned(&mut workspace);
    let call = call_with_parameters(&model);
    let OperationDefinition::Call { parameters, indices: _ } =
        &mut model.operations[call].definition
    else {
        panic!("the operation is not a call");
    };
    parameters.truncate(parameters.len() - 1);
    assert_eq!(
        admission::admit(&model),
        Err(AdmissionError::CallParameterCountMismatch { operation: call })
    );
}

#[test]
fn a_call_parameter_differing_from_its_pallet_call_is_rejected() {
    let mut workspace = Vec::new();
    let mut model = pinned(&mut workspace);
    let call = call_with_parameters(&model);
    let OperationDefinition::Call { parameters, indices: _ } =
        &mut model.operations[call].definition
    else {
        panic!("the operation is not a call");
    };
    let last = parameters.len() - 1;
    parameters[last].name = Some(b"renamed");
    assert_eq!(
        admission::admit(&model),
        Err(AdmissionError::CallParameterMismatch { operation: call, parameter: last })
    );
}

#[test]
fn a_call_parameter_of_another_type_is_rejected() {
    let mut workspace = Vec::new();
    let mut model = pinned(&mut workspace);
    let call = call_with_parameters(&model);
    let boolean = primitive(&model, Primitive::Bool);
    let OperationDefinition::Call { parameters, indices: _ } =
        &mut model.operations[call].definition
    else {
        panic!("the operation is not a call");
    };
    parameters[0].ty = boolean;
    assert_eq!(
        admission::admit(&model),
        Err(AdmissionError::CallParameterMismatch { operation: call, parameter: 0 })
    );
}

#[test]
fn an_extrinsic_call_parameter_other_than_the_outer_call_is_rejected() {
    let mut workspace = Vec::new();
    let mut model = pinned(&mut workspace);
    let word = primitive(&model, Primitive::U32);
    let extrinsic = operation_of(&model, OperationKind::Extrinsic);
    let OperationDefinition::Extrinsic { parameters, supported_versions: _, tags: _ } =
        &mut model.operations[extrinsic].definition
    else {
        panic!("the operation is not the extrinsic");
    };
    parameters[1].ty = word;
    assert_eq!(admission::admit(&model), Err(AdmissionError::OuterCallMismatch { ty: word }));
}

#[test]
fn storage_hashers_and_parameters_differing_in_count_are_rejected() {
    let mut workspace = Vec::new();
    let mut model = pinned(&mut workspace);
    let storage = model
        .operations
        .iter()
        .position(|operation| {
            matches!(
                &operation.definition,
                OperationDefinition::Storage { hashers, parameters: _, output: _, prefix: _ }
                    if !hashers.is_empty()
            )
        })
        .unwrap();
    let OperationDefinition::Storage { hashers, parameters: _, output: _, prefix: _ } =
        &mut model.operations[storage].definition
    else {
        panic!("the operation is not a storage entry");
    };
    hashers.truncate(hashers.len() - 1);
    assert_eq!(
        admission::admit(&model),
        Err(AdmissionError::HasherCountMismatch { operation: storage })
    );
}

#[test]
fn an_extension_without_two_values_is_rejected() {
    let mut workspace = Vec::new();
    let mut model = pinned(&mut workspace);
    let extension = operation_of(&model, OperationKind::Extension);
    let OperationDefinition::Extension { parameters, implicit_version: _ } =
        &mut model.operations[extension].definition
    else {
        panic!("the operation is not an extension");
    };
    parameters.truncate(parameters.len() - 1);
    assert_eq!(
        admission::admit(&model),
        Err(AdmissionError::InvalidExtensionParameters { operation: extension })
    );
}

#[test]
fn a_version_extension_whose_value_is_not_unit_is_rejected() {
    let mut workspace = Vec::new();
    let model = pinned(&mut workspace);
    let word = primitive(&model, Primitive::U32);
    for version in [ImplicitVersion::SpecVersion, ImplicitVersion::TransactionVersion] {
        let mut changed = model.clone();
        let extension = version_extension(&changed, version);
        let OperationDefinition::Extension { parameters, implicit_version: _ } =
            &mut changed.operations[extension].definition
        else {
            panic!("the operation is not an extension");
        };
        parameters[0].ty = word;
        assert_eq!(
            admission::admit(&changed),
            Err(AdmissionError::InvalidVersionValue {
                operation: extension,
                source: WalkError::Malformed
            })
        );
    }
}

#[test]
fn a_version_extension_whose_implicit_value_is_not_u32_is_rejected() {
    let mut workspace = Vec::new();
    let model = pinned(&mut workspace);
    for implicit in [Primitive::Bool, Primitive::U64] {
        let ty = primitive(&model, implicit);
        let mut changed = model.clone();
        let extension = version_extension(&changed, ImplicitVersion::TransactionVersion);
        let OperationDefinition::Extension { parameters, implicit_version: _ } =
            &mut changed.operations[extension].definition
        else {
            panic!("the operation is not an extension");
        };
        parameters[1].ty = ty;
        assert_eq!(
            admission::admit(&changed),
            Err(AdmissionError::InvalidVersionImplicit {
                operation: extension,
                source: SchemaError::MetadataMismatch
            })
        );
    }
}

#[test]
fn a_constant_that_is_not_one_value_of_its_type_is_rejected() {
    let mut workspace = Vec::new();
    let mut model = pinned(&mut workspace);
    let word = primitive(&model, Primitive::U32);
    let constant = operation_of(&model, OperationKind::Constant);
    model.operations[constant].definition =
        OperationDefinition::Constant { output: word, value: SHORT_U32 };
    assert_eq!(
        admission::admit(&model),
        Err(AdmissionError::MalformedConstant {
            operation: constant,
            source: WalkError::Malformed
        })
    );
}

#[test]
fn a_custom_value_that_is_not_one_value_of_its_type_is_rejected() {
    let mut workspace = Vec::new();
    let mut model = pinned(&mut workspace);
    let word = primitive(&model, Primitive::U32);
    model.operations.push(Operation {
        name: OperationName { namespace: b"Custom", operation: b"x" },
        definition: OperationDefinition::CustomValue { output: word, value: SHORT_U32 },
    });
    let operation = model.operations.len() - 1;
    assert_eq!(
        admission::admit(&model),
        Err(AdmissionError::MalformedCustomValue { operation, source: WalkError::Malformed })
    );
}

/// Applies `change` to the parameters and supported versions of the extrinsic of `model`.
fn change_extrinsic<'bytes>(
    model: &mut Model<'bytes>,
    change: impl FnOnce(&mut Vec<Parameter<'bytes>>, &mut &'bytes [u8]),
) -> usize {
    let extrinsic = operation_of(model, OperationKind::Extrinsic);
    let OperationDefinition::Extrinsic { parameters, supported_versions, tags: _ } =
        &mut model.operations[extrinsic].definition
    else {
        panic!("the operation is not the extrinsic");
    };
    change(parameters, supported_versions);
    extrinsic
}

#[test]
fn an_extrinsic_without_three_parameters_is_rejected() {
    let mut workspace = Vec::new();
    let mut model = pinned(&mut workspace);
    let operation = change_extrinsic(&mut model, |parameters, _| {
        parameters.truncate(parameters.len() - 1);
    });
    assert_eq!(
        admission::admit(&model),
        Err(AdmissionError::InvalidExtrinsicParameters { operation })
    );
}

#[test]
fn an_extrinsic_without_version_4_is_rejected() {
    let mut workspace = Vec::new();
    let mut model = pinned(&mut workspace);
    let _: usize = change_extrinsic(&mut model, |_, versions| *versions = &[5, 3]);
    assert_eq!(admission::admit(&model), Err(AdmissionError::UnsupportedExtrinsicVersion));
}

#[test]
fn an_extrinsic_address_without_a_signed_encoding_is_rejected() {
    let mut workspace = Vec::new();
    let mut model = pinned(&mut workspace);
    let word = primitive(&model, Primitive::U32);
    let _: usize = change_extrinsic(&mut model, |parameters, _| parameters[0].ty = word);
    assert_eq!(
        admission::admit(&model),
        Err(AdmissionError::InvalidSignedEncoding(EncodingError::InvalidPath(
            SchemaError::MetadataMismatch
        )))
    );
}

#[test]
fn a_metadata_whose_extrinsic_lacks_version_4_has_no_model() {
    let mut workspace = Vec::new();
    let base = patch::open(subtensor_metadata::METADATA, &mut workspace);
    let versions = base.extrinsic_header().unwrap().supported_versions;
    assert_eq!(versions.len(), 2);
    let at = patch::offset_in(subtensor_metadata::METADATA, versions);
    let mut bytes = Vec::from(subtensor_metadata::METADATA);
    bytes[at] = 5;
    bytes[at + 1] = 4;
    let mut accepted_workspace = Vec::new();
    let accepted = model::derive(&patch::open(&bytes, &mut accepted_workspace)).unwrap();
    let extrinsic = &accepted.operations[operation_of(&accepted, OperationKind::Extrinsic)];
    assert!(matches!(
        extrinsic.definition,
        OperationDefinition::Extrinsic { supported_versions: &[5, 4], parameters: _, tags: _ }
    ));
    bytes[at + 1] = 3;
    let mut refused_workspace = Vec::new();
    assert_eq!(
        model::derive(&patch::open(&bytes, &mut refused_workspace)),
        Err(DeriveError::Construction(ConstructionError::UnsupportedExtrinsicVersion))
    );
}
