//! C lowering tests for the runtime compiler.
use allocators::{AllocationCounts, CountingSystem};
use metadata::depth::Depth;
use metadata::registry::TypeId;

use crate::growth::{self, GrowError};
use crate::header::collision::{self, Collision};
use crate::header::dynamic::{self, Owner, Role};
use crate::header::function::{Declaration, Passing};
use crate::header::layout::{Field, FieldType, PointerTarget, Scalar, Struct};
use crate::header::spelling::{self, Lowering, Prior};
use crate::header::view::{self, DynamicName};
use crate::header::{self, LowerError, Target, declarations, input, render};
use crate::model::operation::{
    CallIndex, Operation, OperationDefinition, OperationName, Parameter,
};
use crate::model::tests::synthetic::{self, Definition};
use crate::model::{Identity, Model, PathOwnership, Type};
use crate::names::RuntimeName;
use crate::rust::decode::variant;
use crate::rust::naming::TypeNames;
use crate::rust::source::Package;

/// One type of a synthetic registry: its path, its definition and its fixed size.
struct Spec<'text> {
    /// The scale-info path.
    path: &'text [&'text str],
    /// The definition.
    definition: Definition<'text>,
    /// The fixed size.
    fixed: Option<u32>,
}

/// Returns the wire of each of `specs`, its type id its position.
fn wires(specs: &[Spec<'_>]) -> Vec<Vec<u8>> {
    let mut writer = Vec::new();
    for (index, spec) in specs.iter().enumerate() {
        writer.push(synthetic::encode(u32::try_from(index).unwrap(), spec.path, &spec.definition));
    }
    writer
}

/// Returns the types of `wires`, with the fixed sizes of `specs`.
fn types<'wire>(wires: &'wire [Vec<u8>], specs: &[Spec<'_>]) -> Vec<Type<'wire>> {
    let count = u32::try_from(wires.len()).unwrap();
    // reason: `wires` holds one wire per spec.
    wires.iter().zip(specs).map(|(wire, spec)| synthetic::read(wire, count, spec.fixed)).collect()
}

/// Returns the model of `types` for the runtime `runtime_name`, its outer call at `outer_call`.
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

/// Returns the collision `lower_target` and `collision::find` report for `model`.
fn collision_of(model: &Model<'_>) -> Collision {
    let target = header::lower_target(model).unwrap();
    collision::find(model, &target).unwrap().unwrap()
}

/// Returns the header of `target`.
fn rendered(target: &Target<'_>) -> String {
    let mut writer = String::new();
    render::header(&mut writer, target).unwrap();
    writer
}

/// Checks the generated name and both upstream sources of `actual`.
fn assert_collision(actual: &Collision, identifier: &str, first: &str, second: &str) {
    assert_eq!(actual.identifier, identifier);
    assert_eq!(actual.first, first);
    assert_eq!(actual.second, second);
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
        fixed_types: vec![declaration.clone()],
        dynamic_types: Vec::new(),
        view_types: Vec::new(),
        declarations: vec![Declaration::Struct(Box::new(declaration.clone()))],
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

/// Returns the named type of `field`.
fn named(field: &Field) -> &str {
    match &field.ty {
        FieldType::Named(name) => name,
        FieldType::Fields(_)
        | FieldType::Pointer { target: _, many: _ }
        | FieldType::Scalar(_)
        | FieldType::Size
        | FieldType::Slice
        | FieldType::UnionFields(_) => panic!("{:?} is not a named type", field.ty),
    }
}

/// Returns the members of a struct or union field.
fn members(field: &Field) -> &[Field] {
    match &field.ty {
        FieldType::Fields(children) | FieldType::UnionFields(children) => children,
        FieldType::Named(_)
        | FieldType::Pointer { target: _, many: _ }
        | FieldType::Scalar(_)
        | FieldType::Size
        | FieldType::Slice => panic!("{:?} has no members", field.ty),
    }
}

/// Returns the call `namespace.operation` at indices 0 and 0.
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

/// Returns the runtime API `namespace.operation` decoding the type at `output`.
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

/// Returns the constant `Fixture.operation` decoding the type at `output`.
fn constant<'text>(operation: &'text [u8], output: u32, value: &'text [u8]) -> Operation<'text> {
    Operation {
        name: OperationName { namespace: b"Fixture", operation },
        definition: OperationDefinition::Constant { output: synthetic::id(output), value },
    }
}

/// Returns the parameter `name` of the type at `ty`.
const fn parameter(name: &str, ty: u32) -> Parameter<'_> {
    Parameter { name: Some(name.as_bytes()), ty: synthetic::id(ty) }
}

/// Returns an opaque declaration `name` of `ty`.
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

/// Returns the declaration of the type at `ty` among `declarations`.
fn declaration_of(declarations: &[Struct], ty: u32) -> &Struct {
    declarations.iter().find(|declaration| declaration.type_id == Some(synthetic::id(ty))).unwrap()
}

/// Returns the wire of one variant type at `path` with the alternatives `first` at index 7 and
/// `second` at index 255.
fn variant_wires(path: &[&str], first: &str, second: &str) -> Vec<Vec<u8>> {
    let variants = [synthetic::variant(first, 7, &[]), synthetic::variant(second, 255, &[])];
    vec![synthetic::encode(0, path, &Definition::Variant { variants: &variants })]
}

/// Returns the model of the one variant type of `wires`, the outer call, with `operations`.
fn variant_model<'wire>(
    wires: &'wire [Vec<u8>],
    operations: Vec<Operation<'wire>>,
) -> Model<'wire> {
    let mut outer = synthetic::read(&wires[0], 1, None);
    outer.inhabited = true;
    outer.reachable_from_input = true;
    model("forms", vec![outer], 0, operations)
}

/// Returns the model of `types` with the constant `Fixture.FooBar` and `second`.
fn fixture_model<'wire>(types: &[Type<'wire>], second: Operation<'wire>) -> Model<'wire> {
    let operations = vec![constant(b"FooBar", 1, &[7]), second];
    model("forms", Vec::from(types), 3, operations)
}

/// Appends the dynamic declaration `name` of the type at `ty` and returns the name it got.
fn append_named(
    lowering: &Lowering<'_, '_>,
    declarations: &mut Vec<Struct>,
    ty: u32,
    name: &str,
    role: Role,
) -> String {
    let source = name.to_ascii_lowercase();
    let name = DynamicName::plain(String::from(name));
    dynamic::append(lowering, declarations, synthetic::id(ty), name, &source, role).unwrap().ty
}

#[test]
fn the_renderer_preserves_pointer_arrays() {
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

    let payload = Field {
        name: String::from("payload"),
        ty: FieldType::Fields(target.fixed_types[0].fields.clone()),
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
    assert_eq!(ordinary.fixed_types[0].fields[0].name, "foo_bar");
    assert_eq!(ordinary.fixed_types[0].fields[1].name, "other");
}

#[test]
fn a_runtime_named_after_a_base_module_collides_with_its_scope() {
    let outer = Definition::Primitive { index: synthetic::U32 };
    let specs = [Spec { path: &["Outer"], definition: outer, fixed: Some(4) }];
    let wires = wires(&specs);
    let modules =
        ["scale", "crypto", "timelock", "shield", "metadata", "runtime", "subtensor", "evm", "rpc"];
    for module in modules {
        let upper = module.to_ascii_uppercase();
        for runtime_name in [module, upper.as_str()] {
            let mut model = model("node-subtensor", types(&wires, &specs), 0, Vec::new());
            model.identity.runtime_name = runtime_name.as_bytes();
            let actual = collision_of(&model);
            let identifier = format!("bittensor_metal_{module}");
            assert_collision(&actual, &identifier, &format!("metal.{module}"), runtime_name);
        }
    }
    for runtime_name in ["node-subtensor", "runtime-main", "cryptography", "scale2"] {
        let mut model = model("node-subtensor", types(&wires, &specs), 0, Vec::new());
        model.identity.runtime_name = runtime_name.as_bytes();
        let _: Target<'_> = header::lower(&model).unwrap();
    }
}

#[test]
fn the_lowering_rejects_a_parameter_of_no_type() {
    let model = model("node-subtensor", Vec::new(), 0, Vec::new());
    let runtime_name = RuntimeName::derive(model.identity.runtime_name).unwrap();
    let type_names = spelling::derive_type_names(&model).unwrap();
    let lowering = Lowering {
        runtime_name: &runtime_name,
        model: &model,
        type_names: &type_names,
        prior: Prior::EMPTY,
    };
    let operation = call(b"Pallet", b"call", vec![parameter("value", 0)]);
    let mut declarations = Vec::new();
    let fields = input::parameter_fields(&lowering, &mut declarations, &operation);
    assert_eq!(fields, Err(LowerError::Malformed));
    let size = declarations::call_encoded_size(&lowering, &operation);
    assert_eq!(size, Err(LowerError::Malformed));
    let max_size = declarations::call_max_encoded_size(&lowering, &operation);
    assert_eq!(max_size, Err(LowerError::Malformed));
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
    assert!(writer.contains("typedef struct BittensorMetalOtherChainExtrinsicCursor {"));
    assert!(writer.contains("size_t storage[3];"));
    assert!(writer.contains("uint32_t words[4];"));
    assert!(writer.contains("bittensor_metal_other_chain_extrinsic_cursor_next("));
    assert!(!writer.contains("BittensorMetalExtrinsicCursor *"));
    for name in &target.extrinsic.encode_functions {
        let mut found = None;
        for declaration in &target.declarations {
            if let Declaration::Function(function) = declaration
                && function.name == *name
            {
                found = Some(function);
            }
        }
        let extensions = &found.unwrap().parameters[0];
        assert_eq!(extensions.type_name, "BittensorMetalOtherChainTransactionExtensions");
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
    let model = model("other-chain", types, 0, Vec::new());
    let actual = collision_of(&model);
    let identifier = "BittensorMetalOtherChainExtrinsicCursor";
    assert_collision(&actual, identifier, "ExtrinsicCursor", "extrinsic.cursor");
}

#[test]
fn dynamic_declarations_reuse_the_path_owner() {
    let specs = [
        Spec {
            path: &["Example", "Text"],
            definition: Definition::Primitive { index: synthetic::STR },
            fixed: None,
        },
        Spec {
            path: &["Example", "Text"],
            definition: Definition::Primitive { index: synthetic::STR },
            fixed: None,
        },
    ];
    let wires = wires(&specs);
    let mut types = types(&wires, &specs);
    types[1].path_ownership = PathOwnership::Alias;
    let model = model("node-subtensor", types, 0, Vec::new());
    let runtime_name = RuntimeName::derive(model.identity.runtime_name).unwrap();
    let type_names = spelling::derive_type_names(&model).unwrap();
    let lowering = Lowering {
        runtime_name: &runtime_name,
        model: &model,
        type_names: &type_names,
        prior: Prior::EMPTY,
    };
    let name = view::path_view_name(&lowering, synthetic::id(0), &[]).unwrap();
    let mut declarations = Vec::new();
    for ty in [synthetic::id(0), synthetic::id(1)] {
        let copy = name.clone();
        let actual =
            dynamic::append(&lowering, &mut declarations, ty, copy, "Example.Text", Role::View);
        assert_eq!(actual.unwrap().ty, name.ty);
    }
    assert_eq!(declarations.len(), 1);
    assert_eq!(declarations[0].type_id, Some(synthetic::id(0)));
    assert_eq!(declarations[0].type_index, Some(0));
}

/// Returns the collision of the one variant type at `path` with `first` and `second`.
fn variant_collision(
    path: &[&str],
    first: &str,
    second: &str,
    operations: Vec<Operation<'static>>,
) -> Collision {
    let wires = variant_wires(path, first, second);
    collision_of(&variant_model(&wires, operations))
}

#[test]
fn variant_constants_keep_wire_indices_and_upstream_collision_sources() {
    let wires = variant_wires(&["Outer"], "First", "Last");
    let writer = rendered(&header::lower(&variant_model(&wires, Vec::new())).unwrap());
    assert!(writer.contains("#define BITTENSOR_METAL_FORMS_OUTER_FIRST 7u\n"));
    assert!(writer.contains("#define BITTENSOR_METAL_FORMS_OUTER_LAST 255u\n"));
    assert_collision(
        &variant_collision(&["Outer"], "FooBar", "foo_bar", Vec::new()),
        "BITTENSOR_METAL_FORMS_OUTER_FOO_BAR",
        "Outer.FooBar",
        "Outer.foo_bar",
    );
    assert_collision(
        &variant_collision(&["Spec"], "Version", "Other", Vec::new()),
        "BITTENSOR_METAL_FORMS_SPEC_VERSION",
        "runtime.spec_version",
        "Spec.Version",
    );
    let operations = vec![call(b"Pallet", b"call", Vec::new())];
    assert_collision(
        &variant_collision(&["Pallet"], "CallEncodedBytes", "Other", operations),
        "BITTENSOR_METAL_FORMS_PALLET_CALL_ENCODED_BYTES",
        "Pallet.call",
        "Pallet.CallEncodedBytes",
    );
}

#[test]
fn a_view_reuses_the_existing_declaration_and_an_input_does_not() {
    let specs = [primitive(synthetic::STR, None), primitive(synthetic::STR, None)];
    let wires = wires(&specs);
    let model = model("forms", types(&wires, &specs), 0, Vec::new());
    let runtime_name = RuntimeName::derive(b"forms").unwrap();
    let type_names = spelling::derive_type_names(&model).unwrap();
    let lowering = Lowering {
        runtime_name: &runtime_name,
        model: &model,
        type_names: &type_names,
        prior: Prior::EMPTY,
    };
    let mut declarations = vec![
        opaque("First", "first", Some(synthetic::id(0))),
        opaque("Second", "second", Some(synthetic::id(1))),
    ];
    assert_eq!(append_named(&lowering, &mut declarations, 0, "Third", Role::View), "First");
    assert_eq!(declarations.len(), 2);
    assert_eq!(append_named(&lowering, &mut declarations, 0, "Third", Role::Input), "Third");
    assert_eq!(declarations.len(), 3);
}

#[test]
fn pathless_input_roles_reuse_earlier_signatures() {
    let value = [synthetic::field(Some("value"), 0)];
    let text = [synthetic::field(Some("text"), 0)];
    let data = [synthetic::field(Some("data"), 0)];
    let alternatives = [synthetic::variant("A", 0, &text), synthetic::variant("B", 1, &data)];
    let first_definition = Definition::Composite { fields: &value };
    let outer_definition = Definition::Variant { variants: &alternatives };
    let specs = [
        primitive(synthetic::STR, None),
        primitive(synthetic::U16, Some(2)),
        Spec { path: &["First"], definition: first_definition, fixed: None },
        Spec { path: &["Outer"], definition: outer_definition, fixed: None },
    ];
    let wires = wires(&specs);
    let types = role_types(&wires, &[None, Some(2), None, None]);
    let first = vec![parameter("dests", 0), parameter("weights", 0)];
    let second = vec![parameter("targets", 0), parameter("tag", 1), parameter("amounts", 0)];
    let operations = vec![
        runtime_api(b"roles", b"first", first, 1),
        runtime_api(b"roles", b"second", second, 1),
    ];
    let target = header::lower(&model("forms", types, 3, operations)).unwrap();
    let first_fields = &target.operations[0].input.as_ref().unwrap().fields;
    let second_fields = &target.operations[1].input.as_ref().unwrap().fields;
    assert_eq!(named(&first_fields[0]), named(&second_fields[0]));
    assert_eq!(named(&first_fields[1]), named(&second_fields[2]));
    assert_ne!(named(&first_fields[0]), named(&first_fields[1]));

    let calls = vec![parameter("first", 3), parameter("second", 3)];
    let (optional, record) =
        optional_and_first_names(&wires, runtime_api(b"roles", b"calls", calls, 1));
    assert_eq!(optional, record);
    let mixed = vec![parameter("text", 2), parameter("call", 3)];
    let (mixed_optional, mixed_record) =
        optional_and_first_names(&wires, runtime_api(b"roles", b"mixed", mixed, 1));
    assert_ne!(mixed_optional, mixed_record);
}

/// Returns the types of `wires` with `fixed` sizes, each inhabited, the first two pathless and
/// anonymous, the third and fourth reached from an input.
fn role_types<'wire>(wires: &'wire [Vec<u8>], fixed: &[Option<u32>]) -> Vec<Type<'wire>> {
    let count = u32::try_from(wires.len()).unwrap();
    // reason: each test passes one fixed size per wire.
    let mut types: Vec<Type<'wire>> =
        wires.iter().zip(fixed).map(|(wire, &size)| synthetic::read(wire, count, size)).collect();
    for ty in &mut types {
        ty.inhabited = true;
    }
    types[0].path_ownership = PathOwnership::Anonymous;
    types[1].path_ownership = PathOwnership::Anonymous;
    types[2].reachable_from_input = true;
    types[3].reachable_from_input = true;
    types
}

/// Returns, with an outer call whose pallet calls hold an optional, a single and a pair of text,
/// the input name the optional's text takes and the one the text of `First` takes, when the one
/// operation is `operation`.
fn optional_and_first_names(base: &[Vec<u8>], operation: Operation<'static>) -> (String, String) {
    let pallet_value = [synthetic::field(Some("value"), 4)];
    let outer = [synthetic::variant("Pallet", 0, &pallet_value)];
    let optional_value = [synthetic::field(Some("value"), 5)];
    let single = [synthetic::field(Some("value"), 0)];
    let pair = [synthetic::field(Some("left"), 0), synthetic::field(Some("right"), 0)];
    let calls = [
        synthetic::variant("Optional", 0, &optional_value),
        synthetic::variant("Single", 1, &single),
        synthetic::variant("Pair", 2, &pair),
    ];
    let some = [synthetic::field(None, 0)];
    let option = [synthetic::variant("None", 0, &[]), synthetic::variant("Some", 1, &some)];
    let mut all = Vec::from(&base[..3]);
    all.push(synthetic::encode(3, &["Outer"], &Definition::Variant { variants: &outer }));
    all.push(synthetic::encode(4, &["Pallet"], &Definition::Variant { variants: &calls }));
    all.push(synthetic::encode(5, &[], &Definition::Variant { variants: &option }));
    let mut changed = role_types(&all, &[None, Some(2), None, None, None, None]);
    changed[4].reachable_from_input = true;
    changed[5].reachable_from_input = true;
    changed[5].path_ownership = PathOwnership::Anonymous;
    let lowered = header::lower(&model("forms", changed, 3, vec![operation])).unwrap();
    let optional = declaration_of(&lowered.dynamic_types, 5);
    let value = named(&members(&members(&optional.fields[1])[0])[0]);
    let first_value = named(&declaration_of(&lowered.dynamic_types, 2).fields[0]);
    (String::from(value), String::from(first_value))
}

#[test]
fn fixed_pathless_output_collisions_keep_type_and_upstream_sources() {
    let unit = [synthetic::variant("Unit", 0, &[])];
    let outer = Definition::Variant { variants: &unit };
    let specs = [
        primitive(synthetic::U8, Some(1)),
        Spec { path: &[], definition: Definition::Array { len: 1, ty: 0 }, fixed: Some(1) },
        Spec { path: &[], definition: Definition::Array { len: 2, ty: 0 }, fixed: Some(2) },
        Spec { path: &["Outer"], definition: outer, fixed: None },
    ];
    let wires = wires(&specs);
    let mut types = types(&wires, &specs);
    for ty in &mut types {
        ty.inhabited = true;
    }
    let colliding = fixture_model(&types, constant(b"foo_bar", 2, &[8, 9]));
    let target = header::lower_target(&colliding).unwrap();
    assert_eq!(target.fixed_types.len(), 2);
    assert_eq!(target.fixed_types[0].type_id, Some(synthetic::id(1)));
    assert_eq!(target.fixed_types[1].type_id, Some(synthetic::id(2)));
    let actual = collision::find(&colliding, &target).unwrap().unwrap();
    let identifier = "BittensorMetalFormsFixtureFooBar";
    assert_collision(&actual, identifier, "Fixture.FooBar", "Fixture.foo_bar");

    let distinct = header::lower(&fixture_model(&types, constant(b"Other", 2, &[8, 9]))).unwrap();
    assert_eq!(distinct.fixed_types.len(), 2);
    assert_eq!(distinct.fixed_types[1].name, "BittensorMetalFormsFixtureOther");

    let same_name = runtime_api(b"Fixture", b"FooBar", Vec::new(), 1);
    let reused = header::lower(&fixture_model(&types, same_name)).unwrap();
    assert_eq!(reused.fixed_types.len(), 1);
    assert_eq!(reused.fixed_types[0].type_id, Some(synthetic::id(1)));
    let constant_output = reused.operations[0].output.as_ref().unwrap();
    let api_output = reused.operations[1].output.as_ref().unwrap();
    assert_eq!(constant_output.ty, api_output.ty);
    assert_eq!(constant_output.function, "bittensor_metal_forms_constant_fixture_foo_bar_decode");
    assert_eq!(api_output.function, "bittensor_metal_forms_runtime_api_fixture_foo_bar_decode");

    let other_name = runtime_api(b"Fixture", b"Other", Vec::new(), 1);
    let distinct_name = header::lower(&fixture_model(&types, other_name)).unwrap();
    assert_eq!(distinct_name.fixed_types.len(), 2);
    assert_eq!(distinct_name.fixed_types[1].name, "BittensorMetalFormsFixtureOther");
    assert_eq!(distinct_name.fixed_types[1].type_id, Some(synthetic::id(1)));
}

#[test]
fn a_named_input_keeps_its_identity_under_an_ambiguous_path() {
    let text = Definition::Primitive { index: synthetic::STR };
    let bytes = Definition::Sequence { ty: 2 };
    let specs = [
        Spec { path: &["Shared"], definition: text, fixed: None },
        Spec { path: &["Shared"], definition: bytes, fixed: None },
        primitive(synthetic::U8, Some(1)),
    ];
    let wires = wires(&specs);
    let mut types = types(&wires, &specs);
    types[0].path_ownership = PathOwnership::Anonymous;
    types[1].path_ownership = PathOwnership::Anonymous;
    let model = model("forms", types, 0, Vec::new());
    let runtime_name = RuntimeName::derive(b"forms").unwrap();
    let type_names = spelling::derive_type_names(&model).unwrap();
    let lowering = Lowering {
        runtime_name: &runtime_name,
        model: &model,
        type_names: &type_names,
        prior: Prior::EMPTY,
    };
    let mut declarations = Vec::new();
    assert_eq!(append_named(&lowering, &mut declarations, 0, "View", Role::View), "View");
    assert_eq!(append_named(&lowering, &mut declarations, 0, "First", Role::Input), "First");
    assert_eq!(append_named(&lowering, &mut declarations, 0, "Second", Role::Input), "First");
    let different = append_named(&lowering, &mut declarations, 1, "Different", Role::Input);
    assert_eq!(different, "Different");
    assert_eq!(declarations.len(), 3);
}

#[test]
fn pathless_compact_scalar_inputs_keep_named_wide_unit_and_view_contracts() {
    let specs = [
        primitive(synthetic::U32, Some(4)),
        Spec { path: &[], definition: Definition::Compact { ty: 0 }, fixed: None },
        Spec { path: &["Compact"], definition: Definition::Compact { ty: 0 }, fixed: None },
        primitive(synthetic::U128, Some(16)),
        Spec { path: &[], definition: Definition::Compact { ty: 3 }, fixed: None },
        Spec { path: &[], definition: Definition::Tuple { items: &[] }, fixed: Some(0) },
        Spec { path: &[], definition: Definition::Compact { ty: 5 }, fixed: Some(0) },
    ];
    let wires = wires(&specs);
    let mut types = types(&wires, &specs);
    for ty in &mut types {
        ty.inhabited = true;
    }
    let parameters = vec![
        parameter("raw", 1),
        parameter("named", 2),
        parameter("wide", 4),
        parameter("unit", 6),
    ];
    let indices = CallIndex { pallet: 1, call: 2 };
    let operation = Operation {
        name: OperationName { namespace: b"example", operation: b"compact" },
        definition: OperationDefinition::Call { indices, parameters },
    };
    let model = model("forms", types, 0, vec![operation.clone()]);
    let runtime_name = RuntimeName::derive(b"forms").unwrap();
    let type_names = spelling::derive_type_names(&model).unwrap();
    let lowering = Lowering {
        runtime_name: &runtime_name,
        model: &model,
        type_names: &type_names,
        prior: Prior::EMPTY,
    };
    let mut declarations = Vec::new();
    let fields = input::parameter_fields(&lowering, &mut declarations, &operation).unwrap();
    assert_eq!(fields.len(), 3);
    assert_eq!(fields[0].ty, FieldType::Scalar(Scalar::U32));
    assert!(matches!(fields[1].ty, FieldType::Named(_)));
    assert!(matches!(fields[2].ty, FieldType::Named(_)));
    let parent = DynamicName::plain(String::from("Header"));
    let owner = Owner { name: &parent, source: "Header.number", role: Role::Input };
    let nested =
        dynamic::field(&lowering, &mut declarations, synthetic::id(1), b"number", &owner, None);
    assert_eq!(nested.unwrap().ty, FieldType::Scalar(Scalar::U32));
    let element = dynamic::field_type_name(
        &lowering,
        &mut declarations,
        synthetic::id(1),
        "Numbers",
        b"Item",
        "numbers",
    );
    assert_eq!(element, Ok(PointerTarget::Scalar(Scalar::U32)));
    let _: String = append_named(&lowering, &mut declarations, 1, "CompactView", Role::View);
    let view = declarations.last().unwrap();
    assert_eq!(view.name, "CompactView");
    assert_eq!(view.fields[0].name, "value");
    assert_eq!(view.fields[0].ty, FieldType::Scalar(Scalar::U32));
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

#[test]
fn the_native_pallet_error_preserves_sparse_scale_info_tags() {
    let wires = variant_wires(&["pallet_sparse", "Error"], "First", "Last");
    let operation = Operation {
        name: OperationName { namespace: b"Sparse", operation: b"Error" },
        definition: OperationDefinition::PalletError { output: synthetic::id(0) },
    };
    let model = variant_model(&wires, vec![operation]);
    let target = header::lower(&model).unwrap();
    let errors = variant::lower(&model, &target, &TypeNames::derive(&model).unwrap()).unwrap();
    assert_eq!(errors.len(), 1);
    let mut package = Package::EMPTY;
    package.module(&[]).unwrap().doc = String::from("The generated sparse pallet interface.");
    variant::write_interface(&mut package, &errors).unwrap();
    let files = package.files("interface").unwrap();
    let registry = files
        .iter()
        .find(|file| file.path == "interface/src/registry/pallet_sparse/error.rs")
        .unwrap();
    assert!(registry.text.contains("7 => Self::First"));
    assert!(registry.text.contains("255 => Self::Last"));
    assert!(!registry.text.contains("0 => Self::First"));
    assert!(!registry.text.contains("1 => Self::Last"));
    assert!(files.iter().any(|file| file.path == "interface/src/errors/sparse.rs"));
}

#[test]
fn generated_c_names_flatten_d34_rust_names_and_resolve_value_collisions() {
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
        runtime_api(b"Api", b"weight", Vec::new(), 3),
        runtime_api(b"Api", b"kind", Vec::new(), 4),
    ];
    let target = header::lower(&model("forms", types, 4, operations)).unwrap();
    assert_eq!(target.fixed_types[0].name, "BittensorMetalFormsPalletTypesAccount");
    assert!(target.dynamic_types.iter().any(|item| item.name == "BittensorMetalFormsPalletWeight"));
    assert!(target.dynamic_types.iter().any(|item| item.name == "BittensorMetalFormsPalletKind"));
    assert_eq!(
        target.operations[0].output.as_ref().unwrap().ty,
        "BittensorMetalFormsPalletWeightFields"
    );
    assert_eq!(
        target.operations[1].output.as_ref().unwrap().ty,
        "BittensorMetalFormsPalletKindKind"
    );
}

#[test]
fn wide_integer_sequence_inputs_lower_to_byte_array_carriers() {
    let unit = [synthetic::variant("Unit", 0, &[])];
    let specs = [
        primitive(synthetic::U128, Some(16)),
        primitive(synthetic::I128, Some(16)),
        primitive(synthetic::U256, Some(32)),
        primitive(synthetic::I256, Some(32)),
        Spec { path: &[], definition: Definition::Sequence { ty: 0 }, fixed: None },
        Spec { path: &[], definition: Definition::Sequence { ty: 1 }, fixed: None },
        Spec { path: &[], definition: Definition::Sequence { ty: 2 }, fixed: None },
        Spec { path: &[], definition: Definition::Sequence { ty: 3 }, fixed: None },
        Spec { path: &["Outer"], definition: Definition::Variant { variants: &unit }, fixed: None },
    ];
    let wires = wires(&specs);
    let mut types = types(&wires, &specs);
    for ty in &mut types {
        ty.inhabited = true;
        ty.reachable_from_input = true;
    }
    for ty in types.iter_mut().take(8) {
        ty.path_ownership = PathOwnership::Anonymous;
    }
    let operation = runtime_api(
        b"Wide",
        b"submit",
        vec![
            parameter("unsigned_128", 4),
            parameter("signed_128", 5),
            parameter("unsigned_256", 6),
            parameter("signed_256", 7),
        ],
        0,
    );
    let target = header::lower(&model("forms", types, 8, vec![operation])).unwrap();
    let fields = &target.operations[0].input.as_ref().unwrap().fields;
    assert_eq!(fields.len(), 4);
    for (seq_id, expected_bytes) in [(4_u32, 16_u32), (5, 16), (6, 32), (7, 32)] {
        let seq = declaration_of(&target.dynamic_types, seq_id);
        let FieldType::Pointer { target: PointerTarget::Named(item_name), many: true } =
            &seq.fields[0].ty
        else {
            panic!("expected sequence pointer to wide integer carrier");
        };
        let item = target.dynamic_types.iter().find(|entry| entry.name == *item_name).unwrap();
        assert_eq!(item.fields.len(), 1);
        assert_eq!(item.fields[0].name, "value");
        assert_eq!(item.fields[0].ty, FieldType::Scalar(Scalar::U8));
        assert_eq!(item.fields[0].array_len, Some(expected_bytes));
    }
}
