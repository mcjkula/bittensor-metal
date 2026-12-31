//! The model of the pinned metadata, verified against its pinned digest.

use core::fmt::Write as _;
use core::str;

use bittensor_crypto::hash;
use bittensor_metadata::decode::census;
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::decode::pallet::StorageHasher;
use bittensor_metadata::registry::TypeDef;
use bittensor_runtime_compiler::model::operation::{
    ImplicitVersion, Operation, OperationDefinition, OperationKind, OperationName,
};
use bittensor_runtime_compiler::model::{self, Identity, Model, PathOwnership, Type};
use bittensor_runtime_compiler::names::{self, DefinitionKind, TypeName};

/// BLAKE2b-256 of the canonical model dump for the pinned metadata.
const PINNED_MODEL_DIGEST: [u8; 32] = [
    0x41, 0xC5, 0x9D, 0x6D, 0x14, 0xCD, 0x81, 0x95, 0xCD, 0xE4, 0x0C, 0x5C, 0x05, 0x7B, 0xB1, 0x34,
    0xA8, 0x12, 0xBD, 0xD6, 0x66, 0x5D, 0xD8, 0x85, 0x85, 0x09, 0x3C, 0x36, 0x33, 0xFB, 0xD7, 0xD7,
];

/// Opens the pinned metadata in `workspace`.
fn open(workspace: &mut Vec<u8>) -> Metadata<'_> {
    workspace.resize(census::workspace_len(subtensor_metadata::METADATA).unwrap(), 0);
    Metadata::init(subtensor_metadata::METADATA, workspace).unwrap()
}

fn text(bytes: &[u8]) -> &str {
    str::from_utf8(bytes).unwrap()
}

fn hex(writer: &mut String, bytes: &[u8]) {
    for byte in bytes {
        write!(writer, "{byte:02x}").unwrap();
    }
}

fn size(writer: &mut String, value: Option<u32>) {
    match value {
        Some(size) => write!(writer, "{size}").unwrap(),
        None => writer.push('-'),
    }
}

fn hasher_index(hasher: StorageHasher) -> u8 {
    (0..=u8::MAX).find(|&index| StorageHasher::try_from_index(index) == Some(hasher)).unwrap()
}

const fn kind_name(kind: OperationKind) -> &'static str {
    match kind {
        OperationKind::Call => "call",
        OperationKind::Storage => "storage",
        OperationKind::Constant => "constant",
        OperationKind::Event => "event",
        OperationKind::PalletError => "pallet_error",
        OperationKind::RuntimeApi => "runtime_api",
        OperationKind::ViewFunction => "view_function",
        OperationKind::CustomValue => "custom",
        OperationKind::Extrinsic => "extrinsic",
        OperationKind::Extension => "extension",
    }
}

/// The canonical text dump of a model.
pub(crate) fn dump(model: &Model<'_>) -> String {
    let mut writer = String::new();
    write!(writer, "identity {} ", text(model.identity.runtime_name)).unwrap();
    hex(&mut writer, &model.identity.metadata_hash);
    let Identity { spec_version, transaction_version, runtime_name: _, metadata_hash: _ } =
        model.identity;
    writeln!(writer, " {spec_version} {transaction_version}").unwrap();
    writeln!(writer, "outer_call {}", model.outer_call.get()).unwrap();
    for (index, ty) in model.types.iter().enumerate() {
        dump_type(&mut writer, index, ty);
    }
    for (index, operation) in model.operations.iter().enumerate() {
        dump_operation(&mut writer, index, operation);
    }
    writer
}

fn dump_type(writer: &mut String, index: usize, ty: &Type<'_>) {
    let path: Vec<&str> = ty.path.iter().map(|segment| text(segment)).collect();
    let ownership = match ty.path_ownership {
        PathOwnership::Owner => "owner",
        PathOwnership::Alias => "alias",
        PathOwnership::Anonymous => "anonymous",
    };
    write!(writer, "type {index} id={} path={} fixed=", ty.source.type_id.get(), path.join("::"))
        .unwrap();
    size(writer, ty.fixed_size);
    writer.push_str(" max=");
    size(writer, ty.max_size);
    writeln!(
        writer,
        " recursive={} inhabited={} input={} ownership={ownership}",
        u8::from(ty.recursive),
        u8::from(ty.inhabited),
        u8::from(ty.reachable_from_input),
    )
    .unwrap();
}

fn dump_operation(writer: &mut String, index: usize, operation: &Operation<'_>) {
    let OperationName { namespace, operation: name } = operation.name;
    write!(
        writer,
        "op {index} {} {}.{} params=",
        kind_name(operation.kind()),
        text(namespace),
        text(name)
    )
    .unwrap();
    for (position, parameter) in operation.parameters().iter().enumerate() {
        if position != 0 {
            writer.push(',');
        }
        let label = match parameter.name {
            Some(label) => text(label),
            None => "-",
        };
        write!(writer, "{label}:{}", parameter.ty.get()).unwrap();
    }
    writer.push_str(" output=");
    match operation.output() {
        Some(output) => write!(writer, "{}", output.get()).unwrap(),
        None => writer.push('-'),
    }
    dump_facts(writer, &operation.definition);
    writer.push('\n');
}

fn dump_facts(writer: &mut String, definition: &OperationDefinition<'_>) {
    match definition {
        OperationDefinition::Call { indices, parameters: _ } => {
            write!(writer, " index={}.{}", indices.pallet, indices.call).unwrap();
        }
        OperationDefinition::Storage { prefix, hashers, parameters: _, output: _ } => {
            writer.push_str(" prefix=");
            hex(writer, prefix);
            writer.push_str(" hashers=");
            for &hasher in hashers {
                write!(writer, "{}", hasher_index(hasher)).unwrap();
            }
        }
        OperationDefinition::Constant { value, output: _ }
        | OperationDefinition::CustomValue { value, output: _ } => {
            writer.push_str(" value=");
            hex(writer, value);
        }
        OperationDefinition::ViewFunction { query_id, parameters: _, output: _ } => {
            writer.push_str(" query=");
            hex(writer, query_id);
        }
        OperationDefinition::Extrinsic { supported_versions, tags, parameters: _ } => {
            writer.push_str(" versions=");
            hex(writer, supported_versions);
            let [ed25519, sr25519, ecdsa] = tags.signatures;
            write!(writer, " tags={},{ed25519},{sr25519},{ecdsa}", tags.address).unwrap();
        }
        OperationDefinition::Extension { implicit_version, parameters: _ } => {
            let version = match implicit_version {
                Some(ImplicitVersion::SpecVersion) => "spec_version",
                Some(ImplicitVersion::TransactionVersion) => "transaction_version",
                None => "-",
            };
            write!(writer, " implicit={version}").unwrap();
        }
        OperationDefinition::Event { output: _ }
        | OperationDefinition::PalletError { output: _ }
        | OperationDefinition::RuntimeApi { parameters: _, output: _ } => {}
    }
}

#[test]
fn the_pinned_model_matches_the_pinned_digest() {
    let mut workspace = Vec::new();
    let metadata = open(&mut workspace);
    let model = model::derive(&metadata).unwrap();
    let text = dump(&model);
    let mut digest = [0_u8; 32];
    hash::blake2_256(text.as_bytes(), &mut digest);
    assert_eq!(digest, PINNED_MODEL_DIGEST);
}

#[test]
fn the_pinned_type_names_follow_the_rust_name_rule() {
    let mut workspace = Vec::new();
    let metadata = open(&mut workspace);
    let model = model::derive(&metadata).unwrap();
    let owned: Vec<&Type<'_>> = model.types.iter().filter(|ty| ty.has_path()).collect();
    let typed: Vec<TypeName<'_>> = owned
        .iter()
        .map(|ty| TypeName {
            path: &ty.path,
            kind: match ty.source.type_def {
                TypeDef::Composite(_) => DefinitionKind::Composite,
                TypeDef::Variant(_) => DefinitionKind::Variant,
                TypeDef::Sequence(_)
                | TypeDef::Array { len: _, ty: _ }
                | TypeDef::Tuple(_)
                | TypeDef::Primitive(_)
                | TypeDef::Compact(_)
                | TypeDef::BitSequence(_) => DefinitionKind::Plain,
            },
        })
        .collect();
    let names = names::rust_types(&typed).unwrap();
    let mut renamed: Vec<(&str, &str)> = Vec::new();
    // reason: `rust_types` returns one name per type it is given.
    for (ty, name) in typed.iter().zip(&names) {
        let last = ty.path.last().map(|segment| text(segment)).unwrap_or("");
        if last != name {
            renamed.push((last, name));
        }
    }
    for (source, expected) in [
        ("AccountInfo", "Account"),
        ("ProxyTypeInfo", "ProxyTypeFields"),
        ("Data", "Kind"),
        ("RuntimeDispatchInfo", "RuntimeDispatch"),
    ] {
        assert!(renamed.contains(&(source, expected)), "{source} -> {expected} in {renamed:?}");
    }
}
