//! Standalone C package emission (`c/` + `link_root/`) verified against the lowered C header.

extern crate alloc;

use alloc::collections::BTreeSet;

use bittensor_metadata::decode::census;
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::registry::{TypeDef, portable};
use bittensor_metadata::value::Resolver as _;
use bittensor_runtime_compiler::header::function::Declaration;
use bittensor_runtime_compiler::model::operation::OperationKind;
use bittensor_runtime_compiler::names::RuntimeName;
use bittensor_runtime_compiler::rust::{self, DependencySource, EmitOptions, EmitTarget, File};
use bittensor_runtime_compiler::{admission, c_emit, header, model, rust_emit};

use crate::patch;

/// Where the runtime's digest enum is declared in the metadata.
const DIGEST_PATH: &[&[u8]] = &[b"sp_runtime", b"generic", b"digest", b"DigestItem"];

/// Returns the C target's function names and the standalone emitted files of the pinned metadata.
fn rendered() -> (BTreeSet<String>, Vec<File>) {
    let mut workspace = vec![0; census::workspace_len(subtensor_metadata::METADATA).unwrap()];
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut workspace).unwrap();
    let model = model::derive(&metadata).unwrap();
    let admitted = admission::admit(&model).unwrap();
    let target = header::lower(admitted.model()).unwrap();
    let deps = DependencySource::Path(String::from("../../../../../core"));
    let files = c_emit::emit(admitted, &target, &deps).unwrap();
    let mut functions = BTreeSet::new();
    for declaration in &target.declarations {
        if let Declaration::Function(function) = declaration {
            let _: bool = functions.insert(function.name.clone());
        }
    }
    (functions, files)
}

/// Returns the names of the C exports `files` define.
fn exports(files: &[File]) -> Vec<String> {
    let mut names = Vec::new();
    for file in files {
        if !file.path.starts_with("c/src/") {
            continue;
        }
        for line in file.text.lines() {
            let Some((_, rest)) = line.split_once("extern \"C\" fn ") else { continue };
            let name: String =
                rest.chars().take_while(|&ch| ch == '_' || ch.is_ascii_alphanumeric()).collect();
            names.push(name);
        }
    }
    names
}

/// Returns how many of `names` start with `bt_subtensor_{prefix}_`.
fn family(names: &[String], prefix: &str) -> usize {
    let start = format!("bt_subtensor_{prefix}_");
    names.iter().filter(|name| name.starts_with(&start)).count()
}

/// Expected shortened runtime API decoder names verified against the C header.
const EXPECTED_RUNTIME_API_DECODERS: &[&str] = &[
    "transaction_payment_api_query_info",
    "transaction_payment_api_query_fee_details",
    "transaction_payment_call_api_query_call_info",
    "transaction_payment_call_api_query_call_fee_details",
    "stake_info_get_coldkey_lock",
    "beta_basket_get_basket_position",
    "beta_basket_get_beta_position",
    "beta_basket_get_beta_pricing",
    "block_builder_apply_extrinsic",
    "block_builder_check_inherents",
    "contracts_api_call",
    "contracts_api_instantiate",
    "contracts_api_upload_code",
    "ethereum_runtime_rpc_api_current_receipts",
    "contracts_api_get_storage",
    "genesis_builder_build_state",
    "ethereum_runtime_rpc_api_call",
    "ethereum_runtime_rpc_api_create",
    "neuron_info_get_neuron",
    "neuron_info_get_neuron_lite",
    "subnet_info_get_subnet_state",
    "subnet_info_get_subnet_hyperparams_v3",
];

/// Expected deduplicated cursor export names verified against the C header.
const EXPECTED_CURSOR_EXPORTS: &[&str] = &[
    "digest_item",
    "h256",
    "net_uid",
    "u16",
    "u64",
    "event_record",
    "receipt_v4",
    "transaction_v3_view",
    "neuron_info",
    "neuron_info_lite",
];

#[test]
fn every_emitted_export_matches_the_c_header_one_to_one() {
    let (functions, files) = rendered();
    let names = exports(&files);
    let distinct: BTreeSet<&String> = names.iter().collect();
    assert_eq!(distinct.len(), names.len());
    for name in &names {
        assert!(functions.contains(name), "{name} is not in the header");
    }
    let call_pred =
        |name: &&String| name.starts_with("bt_subtensor_call_") && name.ends_with("_encode");
    let constants = family(&names, "constant");
    let calls = names.iter().filter(call_pred).count();
    let cursors = names.iter().filter(|name| name.ends_with("_cursor_next")).count();
    assert_eq!((constants, calls, cursors), (150, 439, 99));
    let expected_calls: BTreeSet<_> = functions.iter().filter(call_pred).collect();
    let actual_calls: BTreeSet<_> = names.iter().filter(call_pred).collect();
    assert_eq!(actual_calls, expected_calls);

    let storage_prefix = "bt_subtensor_storage_";
    let storage = names.iter().filter(|name| name.starts_with(storage_prefix));
    let encoders = storage.clone().filter(|name| name.ends_with("_encode")).count();
    let decoders = storage.filter(|name| name.ends_with("_decode")).count();
    assert_eq!((encoders, decoders), (588, 588));

    assert_eq!(family(&names, "error"), 24);
    assert_eq!(family(&names, "view"), 4);
    assert_eq!(
        names
            .iter()
            .filter(|name| name.starts_with("bt_subtensor_api_") && name.ends_with("_decode"))
            .count(),
        168
    );
    for name in EXPECTED_RUNTIME_API_DECODERS {
        let export = format!("bt_subtensor_api_{name}_decode");
        assert!(distinct.contains(&export), "missing {export}");
    }

    let extension_pred = |name: &&String| name.starts_with("bt_subtensor_extension_");
    let expected_ext: BTreeSet<_> = functions.iter().filter(extension_pred).collect();
    let actual_ext: BTreeSet<_> = names.iter().filter(extension_pred).collect();
    assert_eq!(expected_ext.len(), 14);
    assert_eq!(actual_ext, expected_ext);

    assert_eq!(
        names
            .iter()
            .filter(|name| name.starts_with("bt_subtensor_event_") && name.ends_with("_decode"))
            .count(),
        26
    );
    assert_eq!(family(&names, "extrinsic"), 11);
    for name in EXPECTED_CURSOR_EXPORTS {
        let export = format!("bt_subtensor_{name}_cursor_next");
        assert!(distinct.contains(&export), "missing {export}");
    }
    assert_eq!(distinct.len(), 2_278);
    assert_eq!(functions.len(), 2_278);
    assert_eq!(names.into_iter().collect::<BTreeSet<_>>(), functions);
}

#[test]
fn standalone_packages_omit_interface_and_wire_registry_and_are_printable_ascii() {
    let (_, files) = rendered();
    assert_eq!(files.len(), 17);
    assert!(!files.iter().any(|file| file.path.starts_with("interface/")));
    assert!(!files.iter().any(|file| file.path.contains("wire_registry")));
    for file in &files {
        let package = file.path.split('/').next().unwrap();
        assert!(["c", "link_root"].contains(&package), "{}", file.path);
        assert!(
            file.text.bytes().all(|byte| byte == b'\n' || (b' '..=b'~').contains(&byte)),
            "{}",
            file.path
        );
        if file.path.ends_with("Cargo.toml") {
            assert!(file.text.contains("[workspace]"), "{}", file.path);
            assert!(!file.text.contains(".workspace = true"), "{}", file.path);
            assert!(!file.text.contains("[lints]"), "{}", file.path);
        } else {
            assert!(file.text.starts_with("//!"), "{}", file.path);
        }
    }
    let support = files.iter().find(|file| file.path == "c/src/support.rs").unwrap();
    assert!(support.text.contains("out.zeroed_prefix(required, separated)"));
    assert!(support.text.contains("if out.len < required"));
    assert!(!support.text.contains("output.bytes(separated)"));
}

#[test]
fn git_dependency_source_renders_standalone_git_coordinates() {
    let mut workspace = vec![0; census::workspace_len(subtensor_metadata::METADATA).unwrap()];
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut workspace).unwrap();
    let model = model::derive(&metadata).unwrap();
    let admitted = admission::admit(&model).unwrap();
    let target = header::lower(admitted.model()).unwrap();
    let deps = DependencySource::Git {
        url: String::from("https://example.invalid/bittensor-metal.git"),
        rev: Some(String::from("0123456789abcdef")),
    };
    let files = c_emit::emit(admitted, &target, &deps).unwrap();
    let c_toml = files.iter().find(|file| file.path == "c/Cargo.toml").unwrap();
    assert!(
        c_toml.text.contains(
            "bittensor-c = { git = \"https://example.invalid/bittensor-metal.git\", rev = \"0123456789abcdef\" }"
        )
    );
}

#[test]
fn a_variable_array_keeps_the_cursor_layout_and_has_no_compact_count() {
    let mut workspace = Vec::new();
    let source = patch::open(subtensor_metadata::METADATA, &mut workspace);
    let item = patch::type_by_path(&source, DIGEST_PATH);
    let (start, _, count) = patch::registry(subtensor_metadata::METADATA);
    let mut remaining = &subtensor_metadata::METADATA[start..];
    let definition = (0..count)
        .filter_map(|_| {
            let record = remaining;
            let (ty, rest) = portable::decode_portable_type(record, count).unwrap();
            remaining = rest;
            if ty.type_def == TypeDef::Sequence(item) {
                let (_, parameters) = portable::decode_header(record).unwrap();
                return Some(parameters);
            }
            None
        })
        .next()
        .unwrap();
    assert_eq!(definition[..2], [0, 2], "no parameters, followed by the sequence tag");
    let tag = patch::after(patch::offset_in(subtensor_metadata::METADATA, definition), 1);
    let mut bytes = Vec::from(&subtensor_metadata::METADATA[..tag]);
    bytes.push(3);
    bytes.extend_from_slice(&2_u32.to_le_bytes());
    bytes.extend_from_slice(&subtensor_metadata::METADATA[patch::after(tag, 1)..]);

    let files = render_metadata(&bytes);
    let decode = files.iter().find(|file| file.path == "c/src/decode.rs").unwrap();
    assert!(decode.text.contains("let count: u32 = 2;"));
}

#[test]
fn variant_tags_propagate_from_metadata_into_emitted_codecs() {
    for (path, variant) in [
        (DIGEST_PATH, b"PreRuntime".as_slice()),
        (&[b"ethereum".as_slice(), b"receipt", b"ReceiptV4"], b"EIP7702".as_slice()),
        (&[b"ethereum".as_slice(), b"transaction", b"TransactionV3"], b"EIP7702".as_slice()),
        (&[b"pallet_balances".as_slice(), b"types", b"Reasons"], b"Misc".as_slice()),
    ] {
        let bytes = with_variant_tag(path, variant, 201);
        let files = render_metadata(&bytes);
        let decode = files.iter().find(|file| file.path == "c/src/decode.rs").unwrap();
        let skip = files.iter().find(|file| file.path == "c/src/skip.rs").unwrap();
        assert!(decode.text.contains("201"), "decode missing moved tag 201 for {variant:?}");
        assert!(skip.text.contains("201"), "skip missing moved tag 201 for {variant:?}");
    }
}

#[test]
fn the_input_encoders_cover_all_runtime_api_and_view_inputs() {
    let mut workspace = vec![0; census::workspace_len(subtensor_metadata::METADATA).unwrap()];
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut workspace).unwrap();
    let model = model::derive(&metadata).unwrap();
    let admitted = admission::admit(&model).unwrap();
    let target = header::lower(admitted.model()).unwrap();
    let deps = DependencySource::Path(String::from("../../../../../core"));
    let files = c_emit::emit(admitted, &target, &deps).unwrap();
    let actual: BTreeSet<_> = exports(&files)
        .into_iter()
        .filter(|name| {
            name.ends_with("_encode")
                && (name.starts_with("bt_subtensor_api_") || name.starts_with("bt_subtensor_view_"))
        })
        .collect();
    let mut expected = BTreeSet::new();
    let mut empty: usize = 0;
    let mut fixed: usize = 0;
    let mut variable: usize = 0;
    let mut views: usize = 0;
    assert_eq!(model.operations.len(), target.operations.len());
    // reason: there is one C operation per model operation, checked above.
    for (operation, names) in model.operations.iter().zip(&target.operations) {
        let kind = operation.kind();
        if !matches!(kind, OperationKind::RuntimeApi | OperationKind::ViewFunction) {
            continue;
        }
        let input = names.input.as_ref().unwrap();
        let all_fixed = operation
            .input_parameters()
            .unwrap()
            .iter()
            .all(|parameter| model.type_by_id(parameter.ty).unwrap().fixed_size.is_some());
        if kind == OperationKind::ViewFunction {
            assert!(!all_fixed, "{}", input.function);
            views += 1;
        } else if all_fixed {
            if input.fields.is_empty() {
                empty += 1;
            } else {
                fixed += 1;
            }
        } else {
            variable += 1;
        }
        assert!(expected.insert(input.function.clone()));
    }
    assert_eq!((empty, fixed, variable, views), (52, 75, 41, 2));
    assert_eq!(actual, expected);
}

/// Changes one scale-info tag without changing any field or type identity.
fn with_variant_tag(owner: &[&[u8]], name: &[u8], replacement: u8) -> Vec<u8> {
    let mut workspace = Vec::new();
    let source = patch::open(subtensor_metadata::METADATA, &mut workspace);
    let id = patch::type_by_path(&source, owner);
    let TypeDef::Variant(variants) = source.type_def(id).unwrap() else {
        panic!("expected sparse variants");
    };
    let variant = variants.by_name(name).unwrap().unwrap();
    let fields = variant.fields.bytes();
    let tag = patch::after(patch::offset_in(subtensor_metadata::METADATA, fields), fields.len());
    assert_eq!(subtensor_metadata::METADATA[tag], variant.index);
    assert!(variants.by_index(replacement).unwrap().is_none());
    let mut bytes = Vec::from(subtensor_metadata::METADATA);
    bytes[tag] = replacement;
    bytes
}

/// Emits the standalone C packages from an external metadata encoding.
fn render_metadata(bytes: &[u8]) -> Vec<File> {
    let mut workspace = Vec::new();
    let metadata = patch::open(bytes, &mut workspace);
    let model = model::derive(&metadata).unwrap();
    let admitted = admission::admit(&model).unwrap();
    let target = header::lower(admitted.model()).unwrap();
    let deps = DependencySource::Path(String::from("../../../../../core"));
    c_emit::emit(admitted, &target, &deps).unwrap()
}

#[test]
fn standalone_rust_interface_emits_all_calls_with_native_types_and_zero_legacy_bloat() {
    let mut workspace = vec![0; census::workspace_len(subtensor_metadata::METADATA).unwrap()];
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut workspace).unwrap();
    let model = model::derive(&metadata).unwrap();
    let admitted = admission::admit(&model).unwrap();
    let runtime_name = RuntimeName::derive(model.identity.runtime_name).unwrap();
    let deps = DependencySource::Path(String::from("../../../../../core"));
    let files = rust_emit::emit(admitted, &runtime_name, &deps).unwrap();

    assert!(files.len() < 100, "expected compact module layout, got {}", files.len());
    assert!(files.iter().all(|file| file.path.starts_with("interface/")));
    assert!(!files.iter().any(|file| file.path.contains("wire_registry")));

    let manifest = files.iter().find(|file| file.path == "interface/Cargo.toml").unwrap();
    assert!(manifest.text.contains("name = \"bittensor-node-subtensor\""));
    assert!(manifest.text.contains("[workspace]"));
    assert!(!manifest.text.contains(".workspace = true"));
    assert!(!manifest.text.contains("[lints]"));

    let mut call_count: usize = 0;
    for file in &files {
        assert!(
            file.text.bytes().all(|byte| byte == b'\n' || (b' '..=b'~').contains(&byte)),
            "{}",
            file.path
        );
        assert!(!file.text.contains("OptionKind"), "found OptionKind in {}", file.path);
        assert!(!file.text.contains("ResultKind"), "found ResultKind in {}", file.path);
        assert!(!file.text.contains("dyn Items"), "found dyn Items in {}", file.path);
        assert!(!file.text.contains("Group0"), "found Group0 in {}", file.path);
        if file.path.starts_with("interface/src/calls/") {
            call_count =
                call_count.saturating_add(file.text.matches("pub const CALL_INDEX: u8 = ").count());
        }
    }
    assert_eq!(call_count, 439);

    let extrinsic = files.iter().find(|file| file.path == "interface/src/extrinsic.rs").unwrap();
    assert!(extrinsic.text.contains("pub fn encode_bare("));
    assert!(extrinsic.text.contains("pub fn encode_signed_ed25519("));
    assert!(extrinsic.text.contains("pub fn encode_signed_sr25519("));
    assert!(extrinsic.text.contains("pub fn encode_signed_ecdsa("));
    assert!(extrinsic.text.contains("pub fn encode_signed_raw_address_sr25519("));
    assert!(extrinsic.text.contains("pub fn sign_ed25519("));
    assert!(extrinsic.text.contains("pub fn sign_sr25519("));
    assert!(extrinsic.text.contains("pub fn sign_ecdsa("));
    assert!(extrinsic.text.contains("pub fn decode<'a>("));
}

#[test]
fn unified_emit_respects_rust_only_c_only_and_all_targets() {
    let mut workspace = vec![0; census::workspace_len(subtensor_metadata::METADATA).unwrap()];
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut workspace).unwrap();
    let model = model::derive(&metadata).unwrap();
    let admitted = admission::admit(&model).unwrap();
    let deps = DependencySource::Git {
        url: String::from("https://example.invalid/bittensor-metal.git"),
        rev: None,
    };

    let rust_only = rust::emit(
        admitted,
        &EmitOptions {
            target: EmitTarget::RustOnly,
            dependencies: deps.clone(),
            prefix_override: None,
            crate_name_override: None,
        },
    )
    .unwrap();
    assert!(rust_only.iter().all(|file| file.path.starts_with("interface/")));
    let manifest = rust_only.iter().find(|file| file.path == "interface/Cargo.toml").unwrap();
    assert!(
        manifest.text.contains(
            "bittensor-scale = { git = \"https://example.invalid/bittensor-metal.git\" }"
        )
    );

    let c_only = rust::emit(
        admitted,
        &EmitOptions {
            target: EmitTarget::COnly,
            dependencies: deps.clone(),
            prefix_override: None,
            crate_name_override: None,
        },
    )
    .unwrap();
    assert!(c_only.iter().any(|file| file.path.ends_with(".h")));
    assert!(c_only.iter().any(|file| file.path.starts_with("c/")));
    assert!(c_only.iter().any(|file| file.path.starts_with("link_root/")));
    assert!(!c_only.iter().any(|file| file.path.starts_with("interface/")));

    let all = rust::emit(
        admitted,
        &EmitOptions {
            target: EmitTarget::All,
            dependencies: deps,
            prefix_override: None,
            crate_name_override: None,
        },
    )
    .unwrap();
    assert!(all.iter().any(|file| file.path.ends_with(".h")));
    assert!(all.iter().any(|file| file.path.starts_with("c/")));
    assert!(all.iter().any(|file| file.path.starts_with("link_root/")));
    assert!(all.iter().any(|file| file.path.starts_with("interface/")));
}
