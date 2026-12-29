//! C header lowering, naming, collision, and renderer unit tests.

use allocators::{AllocationCounts, CountingSystem};
use bittensor_metadata::depth::Depth;
use bittensor_metadata::registry::TypeId;

use crate::growth::{self, GrowError};
use crate::header::collision::{self, Collision};
use crate::header::function::{Declaration, Passing};
use crate::header::layout::{Field, FieldType, PointerTarget, Scalar, Struct};
use crate::header::lowering::Catalog;
use crate::header::{self, LowerError, Target, render};
use crate::model::operation::{
    CallIndex, Operation, OperationDefinition, OperationName, Parameter,
};
use crate::model::tests::synthetic::{self, Definition};
use crate::model::{Identity, Model, PathOwnership, Type};
use crate::names::RuntimeName;

/// One type of a synthetic registry: its path, definition, and fixed size.
struct Spec<'text> {
    /// Scale-info path segments.
    path: &'text [&'text str],
    /// Scale-info type definition.
    definition: Definition<'text>,
    /// Fixed encoded byte size, if known.
    fixed: Option<u32>,
}

/// Encodes `specs` into synthetic portable-type wires.
fn wires(specs: &[Spec<'_>]) -> Vec<Vec<u8>> {
    let mut writer = Vec::new();
    for (index, spec) in specs.iter().enumerate() {
        writer.push(synthetic::encode(u32::try_from(index).unwrap(), spec.path, &spec.definition));
    }
    writer
}

/// Decodes `wires` into `Model` types carrying `specs`'s fixed sizes.
fn types<'wire>(wires: &'wire [Vec<u8>], specs: &[Spec<'_>]) -> Vec<Type<'wire>> {
    let count = u32::try_from(wires.len()).unwrap();
    // reason: `wires` holds one wire per spec.
    wires.iter().zip(specs).map(|(wire, spec)| synthetic::read(wire, count, spec.fixed)).collect()
}

/// Constructs a synthetic `Model` for `runtime_name` with `outer_call` and `operations`.
fn model<'wire>(
    runtime_name: &'static str,
    types: Vec<Type<'wire>>,
    outer_call: u32,
    operations: Vec<Operation<'wire>>,
) -> Model<'wire> {
    let position = synthetic::identity(u32::try_from(types.len()).unwrap());
    Model {
        identity: Identity {
            runtime_name: runtime_name.as_bytes(),
            metadata_hash: [0; 32],
            spec_version: 1,
            transaction_version: 1,
        },
        operations,
        types,
        position,
        outer_call: synthetic::id(outer_call),
    }
}

/// Returns the spec of a pathless primitive.
const fn primitive(index: u8, fixed: Option<u32>) -> Spec<'static> {
    Spec { path: &[], definition: Definition::Primitive { index }, fixed }
}

/// Returns the first collision reported by `collision::find` on `model`.
fn collision_of(model: &Model<'_>) -> Collision {
    let target = header::lower_target(model).unwrap();
    collision::find(model, &target).unwrap().unwrap()
}

/// Renders `target` to a C header string.
fn rendered(target: &Target<'_>) -> String {
    let mut writer = String::new();
    render::header(&mut writer, target).unwrap();
    writer
}

/// Asserts exact generated identifier and both upstream collision sources.
fn assert_collision(actual: &Collision, identifier: &str, first: &str, second: &str) {
    assert_eq!(actual.identifier, identifier);
    assert_eq!(actual.first, first);
    assert_eq!(actual.second, second);
}

/// Returns a call operation at indices `(0, 0)`.
fn call<'text>(
    namespace: &'text [u8],
    operation: &'text [u8],
    parameters: Vec<Parameter<'text>>,
) -> Operation<'text> {
    let indices = CallIndex { pallet: 0, call: 0 };
    Operation {
        name: OperationName { namespace, operation },
        definition: OperationDefinition::Call { indices, parameters },
    }
}

/// Returns a runtime API operation decoding `output`.
fn runtime_api<'text>(
    namespace: &'text [u8],
    operation: &'text [u8],
    parameters: Vec<Parameter<'text>>,
    output: u32,
) -> Operation<'text> {
    Operation {
        name: OperationName { namespace, operation },
        definition: OperationDefinition::RuntimeApi { parameters, output: synthetic::id(output) },
    }
}

/// Returns a named parameter referencing type `ty`.
const fn parameter(name: &str, ty: u32) -> Parameter<'_> {
    Parameter { name: Some(name.as_bytes()), ty: synthetic::id(ty) }
}

/// Returns an empty opaque `Struct` declaration.
fn opaque(name: &str, source: &str, ty: Option<TypeId>) -> Struct {
    Struct {
        name: String::from(name),
        fields: Vec::new(),
        source: String::from(source),
        type_id: ty,
        type_index: None,
        view: None,
        is_input: false,
    }
}

/// Encodes one fieldless variant enum with wire tags 7 and 255.
fn variant_wires(path: &[&str], first: &str, second: &str) -> Vec<Vec<u8>> {
    let variants = [synthetic::variant(first, 7, &[]), synthetic::variant(second, 255, &[])];
    vec![synthetic::encode(0, path, &Definition::Variant { variants: &variants })]
}

/// Builds a one-type model whose outer call is `wires[0]`.
fn variant_model<'wire>(
    wires: &'wire [Vec<u8>],
    operations: Vec<Operation<'wire>>,
) -> Model<'wire> {
    let mut outer = synthetic::read(&wires[0], 1, None);
    outer.inhabited = true;
    outer.reachable_from_input = true;
    model("forms", vec![outer], 0, operations)
}

#[test]
fn rendering_fields_and_header_reuses_warmed_buffers() {
    let inner = Field {
        name: String::from("items"),
        ty: FieldType::Scalar(Scalar::U32),
        array_len: Some(128),
        source: None,
    };
    let nested = Field {
        name: String::from("inner"),
        ty: FieldType::Fields(vec![inner]),
        array_len: None,
        source: None,
    };
    let declaration = Struct {
        name: String::from("Sample"),
        fields: vec![nested],
        source: String::from("test.Sample"),
        type_id: None,
        type_index: None,
        view: None,
        is_input: false,
    };
    let target = Target {
        runtime_name: RuntimeName::derive(b"node-subtensor").unwrap(),
        identity: Identity {
            runtime_name: b"node-subtensor",
            metadata_hash: [0xAB; 32],
            spec_version: 1,
            transaction_version: 1,
        },
        extrinsic: header::Extrinsic {
            extensions_type: String::from("Ext"),
            cursor_function: String::from("open"),
            cursor_next_function: String::from("next"),
            cursor_type: String::from("Cursor"),
            encode_functions: [String::from("e0"), String::from("e1"), String::from("e2")],
            raw_address_encode_functions: None,
            sign_functions: [String::from("s0"), String::from("s1"), String::from("s2")],
        },
        outer_call_type_index: 0,
        operations: Vec::new(),
        integers: Vec::new(),
        aliases: Vec::new(),
        fixed_types: Vec::new(),
        dynamic_types: vec![declaration.clone()],
        view_types: Vec::new(),
        declarations: vec![Declaration::Struct(Box::new(declaration.clone()))],
        catalog: Catalog::empty(),
    };
    let mut fields_out = String::new();
    let mut pending = Vec::new();
    render::fields_with(&mut fields_out, &declaration.fields, &mut pending).unwrap();
    fields_out.clear();
    let before_fields = CountingSystem::counts();
    render::fields_with(&mut fields_out, &declaration.fields, &mut pending).unwrap();
    let after_fields = CountingSystem::counts();
    assert_eq!(after_fields.since(before_fields), AllocationCounts::ZERO);

    let mut header_out = String::new();
    render::header(&mut header_out, &target).unwrap();
    let expected_len = header_out.len();
    header_out.clear();
    let before_header = CountingSystem::counts();
    render::header(&mut header_out, &target).unwrap();
    let after_header = CountingSystem::counts();
    assert_eq!(header_out.len(), expected_len);
    // One allocation for the single reused traversal stack in `render::header`.
    assert_eq!(
        after_header.since(before_header),
        AllocationCounts { alloc: 1, alloc_zeroed: 0, realloc: 0 }
    );
}

#[test]
fn the_renderer_preserves_pointer_arrays_and_aligned_storage() {
    let mut writer = String::new();
    let mut pending = Vec::new();
    let items = Field {
        name: String::from("items"),
        ty: FieldType::Pointer { target: PointerTarget::Scalar(Scalar::U8), many: false },
        array_len: Some(3),
        source: None,
    };
    render::fields_with(&mut writer, &[items], &mut pending).unwrap();
    assert_eq!(writer, "  const uint8_t *items[3];\n");

    writer.clear();
    let storage = Field {
        name: String::from("storage"),
        ty: FieldType::AlignedStorage(40),
        array_len: None,
        source: None,
    };
    let mut pending_storage = Vec::new();
    render::fields_with(&mut writer, &[storage], &mut pending_storage).unwrap();
    assert_eq!(writer, "  BT_ALIGN(8) uint8_t storage[40];\n");
}

#[test]
fn the_renderer_declares_an_empty_struct_opaque() {
    let mut writer = String::new();
    let mut pending = Vec::new();
    let empty = opaque("Empty", "test.Empty", None);
    render::structure_with(&mut writer, &empty, &mut pending).unwrap();
    assert_eq!(writer, "typedef struct Empty Empty;\n\n");
}

#[test]
fn a_normalized_field_collision_keeps_both_upstream_sources() {
    let colliding = [synthetic::field(Some("Foo_Bar"), 1), synthetic::field(Some("FooBar"), 1)];
    let input = Definition::Composite { fields: &colliding };
    let specs = [
        Spec { path: &["Pallet", "Input"], definition: input, fixed: Some(8) },
        primitive(synthetic::U32, Some(4)),
    ];
    let wires = wires(&specs);
    let model = model("node-subtensor", types(&wires, &specs), 0, Vec::new());
    let target = header::lower_target(&model).unwrap();
    let actual = collision::find(&model, &target).unwrap().unwrap();
    assert_collision(&actual, "foo_bar", "Pallet.Input.Foo_Bar", "Pallet.Input.FooBar");

    let input_decl =
        target.dynamic_types.iter().find(|item| item.name == "BtSubtensorInput").unwrap();
    let payload = Field {
        name: String::from("payload"),
        ty: FieldType::Fields(input_decl.fields.clone()),
        array_len: None,
        source: Some(String::from("Payload")),
    };
    let nested = collision::in_fields(&[payload], "Parent", Depth::ROOT).unwrap().unwrap();
    assert_eq!(nested.first, "Parent.Payload.Foo_Bar");
    assert_eq!(nested.second, "Parent.Payload.FooBar");

    let distinct = [synthetic::field(Some("Foo_Bar"), 1), synthetic::field(Some("Other"), 1)];
    let distinct_input = Definition::Composite { fields: &distinct };
    let distinct_specs = [
        Spec { path: &["Pallet", "Input"], definition: distinct_input, fixed: Some(8) },
        primitive(synthetic::U32, Some(4)),
    ];
    let distinct_wires = self::wires(&distinct_specs);
    let distinct_types = types(&distinct_wires, &distinct_specs);
    let ordinary =
        header::lower(&self::model("node-subtensor", distinct_types, 0, Vec::new())).unwrap();
    let ordinary_decl =
        ordinary.dynamic_types.iter().find(|item| item.name == "BtSubtensorInput").unwrap();
    assert_eq!(ordinary_decl.fields[0].name, "foo_bar");
    assert_eq!(ordinary_decl.fields[1].name, "other");
}

#[test]
fn non_subtensor_base_module_stems_collide_while_subtensor_uses_reserved_symbol_checks() {
    let outer = Definition::Primitive { index: synthetic::U32 };
    let specs = [Spec { path: &["Outer"], definition: outer, fixed: Some(4) }];
    let wires = wires(&specs);
    let modules = ["scale", "crypto", "timelock", "shield", "metadata", "runtime", "evm", "rpc"];
    for module in modules {
        let upper = module.to_ascii_uppercase();
        for runtime_name in [module, upper.as_str()] {
            let mut model = model("node-subtensor", types(&wires, &specs), 0, Vec::new());
            model.identity.runtime_name = runtime_name.as_bytes();
            let actual = collision_of(&model);
            let identifier = format!("bittensor_{module}");
            assert_collision(&actual, &identifier, &format!("bittensor.{module}"), runtime_name);
        }
    }
    for runtime_name in ["node-subtensor", "subtensor", "runtime-main", "cryptography", "scale2"] {
        let mut model = model("node-subtensor", types(&wires, &specs), 0, Vec::new());
        model.identity.runtime_name = runtime_name.as_bytes();
        let _: Target<'_> = header::lower(&model).unwrap();
    }
}

#[test]
fn the_lowering_rejects_a_parameter_of_no_type() {
    let operation = call(b"Pallet", b"call", vec![parameter("value", 0)]);
    let model = model("node-subtensor", Vec::new(), 0, vec![operation]);
    assert_eq!(header::lower(&model).unwrap_err(), LowerError::Malformed);
}

#[test]
fn the_extrinsic_cursor_owns_its_runtime_declaration_and_next_function() {
    let unit = [synthetic::variant("Unit", 0, &[])];
    let outer = Definition::Variant { variants: &unit };
    let specs = [Spec { path: &["Outer"], definition: outer, fixed: None }];
    let wires = wires(&specs);
    let mut types = types(&wires, &specs);
    types[0].inhabited = true;
    types[0].reachable_from_input = true;
    let model = model("other-chain", types, 0, Vec::new());
    let target = header::lower(&model).unwrap();
    let writer = rendered(&target);
    assert!(writer.contains("#ifndef BITTENSOR_OTHER_CHAIN_H\n"));
    assert!(writer.contains("#include \"bittensor.h\"\n"));
    assert!(writer.contains("typedef struct BtOtherChainExtrinsicCursor {"));
    assert!(writer.contains("BT_ALIGN(8) uint8_t storage[48];"));
    assert!(writer.contains("bt_other_chain_extrinsic_cursor_next("));
    for name in &target.extrinsic.encode_functions {
        let found = target
            .declarations
            .iter()
            .filter_map(|declaration| match declaration {
                Declaration::Function(function) if function.name == *name => Some(function),
                Declaration::Function(_) | Declaration::Struct(_) => None,
            })
            .next();
        let extensions = &found.unwrap().parameters[0];
        assert_eq!(extensions.type_name, "BtOtherChainTransactionExtensions");
        assert_eq!(extensions.name, "extensions");
        assert_eq!(extensions.passing, Passing::Constant);
    }
}

#[test]
fn an_extrinsic_cursor_collision_keeps_both_sources() {
    let unit = [synthetic::variant("Unit", 0, &[])];
    let value = [synthetic::field(Some("value"), 2)];
    let outer = Definition::Variant { variants: &unit };
    let cursor = Definition::Composite { fields: &value };
    let specs = [
        Spec { path: &["Outer"], definition: outer, fixed: None },
        Spec { path: &["ExtrinsicCursor"], definition: cursor, fixed: Some(4) },
        primitive(synthetic::U32, Some(4)),
    ];
    let wires = wires(&specs);
    let mut types = types(&wires, &specs);
    types[0].inhabited = true;
    types[0].reachable_from_input = true;
    let operation = runtime_api(b"Api", b"cursor", Vec::new(), 1);
    let model = model("other-chain", types, 0, vec![operation]);
    assert_eq!(header::lower_target(&model).unwrap_err(), LowerError::DuplicateName);
}

#[test]
fn variant_constants_keep_wire_indices_and_upstream_collision_sources() {
    let wires = variant_wires(&["Outer"], "First", "Last");
    let writer = rendered(&header::lower(&variant_model(&wires, Vec::new())).unwrap());
    assert!(writer.contains("#define BT_FORMS_OUTER_FIRST 7u\n"));
    assert!(writer.contains("#define BT_FORMS_OUTER_LAST 255u\n"));

    let dup_wires = variant_wires(&["Outer"], "FooBar", "foo_bar");
    assert_collision(
        &collision_of(&variant_model(&dup_wires, Vec::new())),
        "BT_FORMS_OUTER_FOO_BAR",
        "Outer.FooBar",
        "Outer.foo_bar",
    );

    let spec_wires = variant_wires(&["Spec"], "Version", "Other");
    assert_collision(
        &collision_of(&variant_model(&spec_wires, Vec::new())),
        "BT_FORMS_SPEC_VERSION",
        "runtime.spec_version",
        "Spec.Version",
    );

    let bytes_wires = variant_wires(&["Pallet"], "CallBytes", "Other");
    let operations = vec![call(b"Pallet", b"call", Vec::new())];
    assert_collision(
        &collision_of(&variant_model(&bytes_wires, operations)),
        "BT_FORMS_PALLET_CALL_BYTES",
        "Pallet.call",
        "Pallet.CallBytes",
    );
}

#[test]
fn verbatim_upstream_names_and_unwrapped_compact_apply_in_both_inputs_and_views() {
    let u32_field = [synthetic::field(Some("value"), 0)];
    let unit = [synthetic::variant("Unit", 0, &[])];
    let compact_field = [synthetic::field(Some("count"), 2)];
    let specs = [
        primitive(synthetic::U32, Some(4)),
        Spec {
            path: &["pallet", "types", "AccountInfo"],
            definition: Definition::Composite { fields: &u32_field },
            fixed: Some(4),
        },
        Spec { path: &[], definition: Definition::Compact { ty: 0 }, fixed: None },
        Spec {
            path: &["pallet", "Weight"],
            definition: Definition::Composite { fields: &compact_field },
            fixed: None,
        },
        Spec {
            path: &["pallet", "Data"],
            definition: Definition::Variant { variants: &unit },
            fixed: None,
        },
    ];
    let wires = wires(&specs);
    let mut types = types(&wires, &specs);
    for ty in &mut types {
        ty.inhabited = true;
    }
    types[0].path_ownership = PathOwnership::Anonymous;
    types[2].path_ownership = PathOwnership::Anonymous;
    types[3].reachable_from_input = true;
    types[4].reachable_from_input = true;
    let operations = vec![
        runtime_api(b"Api", b"account", Vec::new(), 1),
        runtime_api(b"Api", b"weight", vec![parameter("w", 3)], 3),
        runtime_api(b"Api", b"kind", Vec::new(), 4),
    ];
    let target = header::lower(&model("forms", types, 4, operations)).unwrap();
    assert!(target.dynamic_types.iter().any(|item| item.name == "BtFormsAccountInfo"));
    let weight = target.dynamic_types.iter().find(|item| item.name == "BtFormsWeight").unwrap();
    assert_eq!(weight.fields.len(), 1);
    assert_eq!(weight.fields[0].name, "count");
    assert_eq!(weight.fields[0].ty, FieldType::Scalar(Scalar::U32));
    assert_eq!(target.operations[1].output.as_ref().unwrap().ty, "BtFormsWeight");
    assert!(
        target.aliases.iter().any(|alias| alias.name == "BtFormsData" && alias.target == "uint8_t")
    );
    assert_eq!(target.operations[2].output.as_ref().unwrap().ty, "BtFormsData");
}

#[test]
fn wide_integer_and_byte_sequences_lower_to_base_carriers() {
    let unit = [synthetic::variant("Unit", 0, &[])];
    let specs = [
        primitive(synthetic::U128, Some(16)),
        primitive(synthetic::I128, Some(16)),
        primitive(synthetic::U256, Some(32)),
        primitive(synthetic::I256, Some(32)),
        primitive(synthetic::U8, Some(1)),
        Spec { path: &[], definition: Definition::Sequence { ty: 0 }, fixed: None },
        Spec { path: &[], definition: Definition::Sequence { ty: 1 }, fixed: None },
        Spec { path: &[], definition: Definition::Sequence { ty: 2 }, fixed: None },
        Spec { path: &[], definition: Definition::Sequence { ty: 3 }, fixed: None },
        Spec { path: &[], definition: Definition::Sequence { ty: 4 }, fixed: None },
        Spec { path: &["Outer"], definition: Definition::Variant { variants: &unit }, fixed: None },
    ];
    let wires = wires(&specs);
    let mut types = types(&wires, &specs);
    for ty in &mut types {
        ty.inhabited = true;
        ty.reachable_from_input = true;
    }
    for ty in types.iter_mut().take(10) {
        ty.path_ownership = PathOwnership::Anonymous;
    }
    let operation = runtime_api(
        b"Wide",
        b"submit",
        vec![
            parameter("unsigned_128", 5),
            parameter("signed_128", 6),
            parameter("unsigned_256", 7),
            parameter("signed_256", 8),
            parameter("raw_bytes", 9),
        ],
        9,
    );
    let target = header::lower(&model("forms", types, 10, vec![operation])).unwrap();
    let fields = &target.operations[0].input.as_ref().unwrap().fields;
    assert_eq!(fields.len(), 5);
    assert_eq!(fields[0].ty, FieldType::Named(String::from("BtFormsU128Slice")));
    assert_eq!(fields[1].ty, FieldType::Named(String::from("BtFormsI128Slice")));
    assert_eq!(fields[2].ty, FieldType::Named(String::from("BtFormsU256Slice")));
    assert_eq!(fields[3].ty, FieldType::Named(String::from("BtFormsI256Slice")));
    assert_eq!(fields[4].ty, FieldType::Slice);
    assert_eq!(target.operations[0].output.as_ref().unwrap().ty, "BtSlice");

    for (slice_name, base_name) in [
        ("BtFormsU128Slice", "BtU128"),
        ("BtFormsI128Slice", "BtI128"),
        ("BtFormsU256Slice", "BtU256"),
        ("BtFormsI256Slice", "BtI256"),
    ] {
        let decl = target.dynamic_types.iter().find(|entry| entry.name == slice_name).unwrap();
        assert_eq!(decl.fields[0].name, "ptr");
        assert_eq!(
            decl.fields[0].ty,
            FieldType::Pointer {
                target: PointerTarget::Named(String::from(base_name)),
                many: true
            }
        );
        assert_eq!(decl.fields[1].name, "len");
        assert_eq!(decl.fields[1].ty, FieldType::Size);
    }
}

#[test]
fn the_fields_of_one_declaration_fill_to_their_limit_and_refuse_one_more() {
    let mut fields = growth::with_room(header::MAX_FIELDS, header::MAX_FIELDS).unwrap();
    let field = Field { name: String::new(), ty: FieldType::Size, array_len: None, source: None };
    for _ in 0..header::MAX_FIELDS {
        growth::push(&mut fields, field.clone(), header::MAX_FIELDS).unwrap();
    }
    assert_eq!(growth::push(&mut fields, field, header::MAX_FIELDS), Err(GrowError::LimitReached));
    assert_eq!(fields.len(), header::MAX_FIELDS);
}

#[test]
fn the_declarations_refuse_more_than_their_limit_before_reserving() {
    let refused =
        growth::with_room::<Struct>(header::MAX_DECLARATIONS + 1, header::MAX_DECLARATIONS);
    assert_eq!(refused.unwrap_err(), GrowError::LimitReached);
}
