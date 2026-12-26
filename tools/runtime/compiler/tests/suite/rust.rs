//! The Rust target of the pinned metadata, against its C header.

extern crate alloc;

use alloc::collections::BTreeSet;

use metadata::decode::census;
use metadata::decode::open::Metadata;
use metadata::registry::{TypeDef, portable};
use metadata::value::Resolver as _;
use runtime_compiler::header::function::Declaration;
use runtime_compiler::model::operation::OperationKind;
use runtime_compiler::rust::{self, File, RenderError};
use runtime_compiler::{admission, header, model};

use crate::patch;

/// Where the runtime's digest enum is declared in the metadata.
const DIGEST_PATH: &[&[u8]] = &[b"sp_runtime", b"generic", b"digest", b"DigestItem"];
/// Where the runtime declares `InvalidTransaction`.
const INVALID_TRANSACTION: &[&[u8]] =
    &[b"sp_runtime", b"transaction_validity", b"InvalidTransaction"];
/// Where the runtime declares `UnknownTransaction`.
const UNKNOWN_TRANSACTION: &[&[u8]] =
    &[b"sp_runtime", b"transaction_validity", b"UnknownTransaction"];
/// Where the runtime declares `TransactionValidityError`.
const TRANSACTION_VALIDITY_ERROR: &[&[u8]] =
    &[b"sp_runtime", b"transaction_validity", b"TransactionValidityError"];

/// Returns the C target's function names and the files of the Rust target of the pinned
/// metadata.
fn rendered() -> (BTreeSet<String>, Vec<File>) {
    let mut workspace = vec![0; census::workspace_len(subtensor_metadata::METADATA).unwrap()];
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut workspace).unwrap();
    let model = model::derive(&metadata).unwrap();
    let admitted = admission::admit(&model).unwrap();
    let target = header::lower(admitted.model()).unwrap();
    let interface = rust::lower(admitted, &target, &metadata).unwrap();
    let files = rust::render(&interface, &target).unwrap();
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
        for line in file.text.lines() {
            let Some((_, rest)) = line.split_once("extern \"C\" fn ") else { continue };
            let name: String =
                rest.chars().take_while(|&ch| ch == '_' || ch.is_ascii_alphanumeric()).collect();
            names.push(name);
        }
    }
    names
}

/// Returns how many of `names` are exports of the family `prefix`.
fn family(names: &[String], prefix: &str) -> usize {
    let start = format!("bittensor_metal_node_subtensor_{prefix}_");
    names.iter().filter(|name| name.starts_with(&start)).count()
}

/// Expected runtime API decoder names verified against the C header.
const EXPECTED_RUNTIME_API_DECODERS: &[&str] = &[
    "transaction_payment_api_query_info",
    "transaction_payment_api_query_fee_details",
    "transaction_payment_call_api_query_call_info",
    "transaction_payment_call_api_query_call_fee_details",
    "stake_info_runtime_api_get_coldkey_lock",
    "beta_basket_runtime_api_get_basket_position",
    "beta_basket_runtime_api_get_beta_position",
    "beta_basket_runtime_api_get_beta_pricing",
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
    "neuron_info_runtime_api_get_neuron",
    "neuron_info_runtime_api_get_neuron_lite",
    "subnet_info_runtime_api_get_subnet_state",
    "subnet_info_runtime_api_get_subnet_hyperparams_v3",
];

/// Expected cursor export names verified against the C header.
const EXPECTED_CURSOR_EXPORTS: &[&str] = &[
    "ethereum_transaction_eip2930_eip2930_transaction_access_list",
    "ethereum_block_block_transactions",
    "fp_rpc_transaction_status_logs",
    "ethereum_current_transaction_statuses",
    "ethereum_current_receipts",
    "neuron_info_runtime_api_get_neurons",
    "neuron_info_runtime_api_get_neurons_lite",
    "pallet_subtensor_rpc_info_neuron_info_neuron_stake",
    "commitments_channel_revealed_commitments",
    "pallet_commitments_types_commitment_fields",
    "scheduler_agenda",
];

#[test]
fn every_rust_export_is_a_distinct_function_of_the_c_header() {
    let (functions, files) = rendered();
    let names = exports(&files);
    let distinct: BTreeSet<&String> = names.iter().collect();
    assert_eq!(distinct.len(), names.len());
    for name in &names {
        assert!(functions.contains(name), "{name} is not in the header");
    }
    let (constants, calls) = (family(&names, "constant"), family(&names, "call"));
    let cursors = names.iter().filter(|name| name.ends_with("_cursor_next")).count();
    assert_eq!((constants, calls, cursors), (142, 369, 99));
    let call = |name: &&String| name.starts_with("bittensor_metal_node_subtensor_call_");
    let expected_calls: BTreeSet<_> = functions.iter().filter(call).collect();
    let actual_calls: BTreeSet<_> = names.iter().filter(call).collect();
    assert_eq!(actual_calls, expected_calls);
    let storage_prefix = "bittensor_metal_node_subtensor_storage_";
    let storage = names.iter().filter(|name| name.starts_with(storage_prefix));
    let encoders = storage.clone().filter(|name| name.ends_with("_encode")).count();
    let decoders = storage.filter(|name| name.ends_with("_decode")).count();
    assert_eq!((encoders, decoders), (473, 473));
    assert_eq!(family(&names, "error"), 22);
    assert_eq!(family(&names, "view_function"), 4);
    assert_eq!(
        names
            .iter()
            .filter(|name| name.contains("_runtime_api_") && name.ends_with("_decode"))
            .count(),
        134
    );
    for name in EXPECTED_RUNTIME_API_DECODERS {
        let export = format!("bittensor_metal_node_subtensor_runtime_api_{name}_decode");
        assert!(distinct.contains(&export));
    }
    let extension = |name: &&String| name.starts_with("bittensor_metal_node_subtensor_extension_");
    let expected: BTreeSet<_> = functions.iter().filter(extension).collect();
    let actual: BTreeSet<_> = names.iter().filter(extension).collect();
    assert_eq!(expected.len(), 13);
    assert_eq!(actual, expected);
    assert_eq!(family(&names, "event"), 24);
    assert_eq!(family(&names, "extrinsic"), 11);
    for name in EXPECTED_CURSOR_EXPORTS {
        let export = format!("bittensor_metal_node_subtensor_{name}_cursor_next");
        assert!(distinct.contains(&export));
    }
    assert_eq!(distinct.len(), 1_897);
    assert_eq!(functions.len(), 1_897);
    assert_eq!(names.into_iter().collect::<BTreeSet<_>>(), functions);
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

    let mut patched_workspace = Vec::new();
    let metadata = patch::open(&bytes, &mut patched_workspace);
    let model = model::derive(&metadata).unwrap();
    let admitted = admission::admit(&model).unwrap();
    let target = header::lower(admitted.model()).unwrap();
    let files = rust::render(&rust::lower(admitted, &target, &metadata).unwrap(), &target).unwrap();
    let native = files.iter().find(|file| file.path == "interface/src/storage/system/digest.rs");
    assert!(native.unwrap().text.contains("TypeId::new(16), Some(2)"));
    let export = files.iter().find(|file| file.path == "c/src/storage/system/digest.rs");
    let export = &export.unwrap().text;
    assert!(export.contains("pub logs: Cursor<TYPE_TAG>"));
    assert!(export.contains("const TYPE_TAG: usize = 18"));
}

#[test]
fn typed_sequence_readers_take_their_variant_tags_from_metadata() {
    let bytes = with_variant_tag(DIGEST_PATH, b"PreRuntime", 201);
    let files = render_metadata(&bytes);
    let path = "interface/src/sequence/output/item/sp_runtime_generic_digest_digest_item.rs";
    let reader = files.iter().find(|file| file.path == path).unwrap();
    assert!(reader.text.contains("4..=5 | 201 =>"));
    assert!(!reader.text.contains("4..=6 =>"));
}

#[test]
fn receipt_items_publish_the_variant_tags_of_the_supplied_metadata() {
    let bytes = with_variant_tag(&[b"ethereum", b"receipt", b"ReceiptV4"], b"EIP7702", 201);
    let files = render_metadata(&bytes);
    let path = "interface/src/registry/ethereum/receipt/receipt_v4.rs";
    let reader = files.iter().find(|file| file.path == path).unwrap();
    assert!(reader.text.contains("201 =>"));
    assert!(!reader.text.contains("3 =>"));
    let c_path = "c/src/registry/ethereum/receipt/receipt_v4.rs";
    let projection = files.iter().find(|file| file.path == c_path).unwrap();
    assert!(projection.text.contains("Eip7702 { value } => (201,"));
}

#[test]
fn transaction_items_publish_the_variant_tags_of_the_supplied_metadata() {
    let bytes = with_variant_tag(&[b"ethereum", b"transaction", b"TransactionV3"], b"EIP7702", 201);
    let files = render_metadata(&bytes);
    let path = "interface/src/registry/ethereum/transaction/transaction_v3.rs";
    let reader = files.iter().find(|file| file.path == path).unwrap();
    assert!(reader.text.contains("201 =>"));
    assert!(!reader.text.contains("3 =>"));
    let c_path = "c/src/registry/ethereum/transaction/transaction_v3.rs";
    let projection = files.iter().find(|file| file.path == c_path).unwrap();
    assert!(projection.text.contains("Eip7702 { value } => (201,"));
}

#[test]
fn balance_lock_reason_uses_the_admitted_name_at_its_scale_tag() {
    let (_, files) = rendered();
    let path = "interface/src/registry/pallet_balances/reasons.rs";
    let source = files.iter().find(|file| file.path == path).unwrap();
    assert!(source.text.contains("NonFee = 1,"));
    assert!(source.text.contains("The upstream `Misc` variant."));
    let owner = &[b"pallet_balances".as_slice(), b"types", b"Reasons"];
    let bytes = with_variant_tag(owner, b"Misc", 201);
    let moved = render_metadata(&bytes);
    let moved_source = moved.iter().find(|file| file.path == path).unwrap();
    assert!(moved_source.text.contains("NonFee = 201,"));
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

/// Renders the Rust target from an external metadata encoding.
fn render_metadata(bytes: &[u8]) -> Vec<File> {
    let mut workspace = Vec::new();
    let metadata = patch::open(bytes, &mut workspace);
    let model = model::derive(&metadata).unwrap();
    let admitted = admission::admit(&model).unwrap();
    let target = header::lower(admitted.model()).unwrap();
    rust::render(&rust::lower(admitted, &target, &metadata).unwrap(), &target).unwrap()
}

#[test]
fn every_file_is_printable_ascii_in_one_of_the_three_packages() {
    let (_, files) = rendered();
    for file in &files {
        let package = file.path.split('/').next().unwrap();
        assert!(["interface", "c", "link_root"].contains(&package), "{}", file.path);
        assert!(
            file.text.bytes().all(|byte| byte == b'\n' || (b' '..=b'~').contains(&byte)),
            "{}",
            file.path
        );
        assert!(file.text.starts_with("//!") || file.path.ends_with("Cargo.toml"), "{}", file.path);
    }
}

#[test]
fn the_input_encoders_cover_all_runtime_api_and_view_inputs() {
    let mut workspace = vec![0; census::workspace_len(subtensor_metadata::METADATA).unwrap()];
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut workspace).unwrap();
    let model = model::derive(&metadata).unwrap();
    let admitted = admission::admit(&model).unwrap();
    let target = header::lower(admitted.model()).unwrap();
    let interface = rust::lower(admitted, &target, &metadata).unwrap();
    let files = rust::render(&interface, &target).unwrap();
    let actual: BTreeSet<_> = exports(&files)
        .into_iter()
        .filter(|name| {
            name.ends_with("_encode")
                && (name.contains("_runtime_api_") || name.contains("_view_function_"))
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
    assert_eq!((empty, fixed, variable, views), (36, 60, 38, 2));
    assert_eq!(actual, expected);
}

#[test]
fn the_opaque_digest_variant_takes_the_native_byte_name_and_retains_its_tag() {
    let (_, files) = rendered();
    let digest = "interface/src/registry/sp_runtime/generic/digest/digest_item.rs";
    let native = &files.iter().find(|file| file.path == digest).unwrap().text;
    assert!(native.contains("    /// The variant `Other`.\n    Bytes {\n"));
    assert!(native.contains("Self::Bytes { value } => {\n"));
    assert!(native.contains("::write_bytes(&[0], output)?;\n"));
    let mirror = "c/src/registry/sp_runtime/generic/digest/digest_item.rs";
    let mirror_source = &files.iter().find(|file| file.path == mirror).unwrap().text;
    assert!(mirror_source.contains("self.value.other"));
}

#[test]
fn transaction_validity_uses_native_names_with_upstream_docs_and_c_members() {
    let (_, files) = rendered();
    for (file, upstream, native, member) in [
        ("invalid_transaction", "Custom", "Code", "custom"),
        ("unknown_transaction", "Custom", "Code", "custom"),
        ("transaction_validity_error", "Unknown", "UnknownTransaction", "unknown"),
    ] {
        let path = format!("src/registry/sp_runtime/transaction_validity/{file}.rs");
        let interface = format!("interface/{path}");
        let mirror = format!("c/{path}");
        let declaration = &files.iter().find(|candidate| candidate.path == interface).unwrap().text;
        let carrier = &files.iter().find(|candidate| candidate.path == mirror).unwrap().text;
        assert!(
            declaration.contains(&format!("The upstream `{upstream}` variant.\n    {native} {{"))
        );
        assert!(carrier.contains(&format!("The fixed C fields of the `{upstream}` variant.")));
        assert!(carrier.contains(&format!("pub {member}: {native},")));
    }
}

#[test]
fn transaction_validity_names_follow_moved_tags_and_require_unnamed_fields() {
    let mut workspace = Vec::new();
    let source = patch::open(subtensor_metadata::METADATA, &mut workspace);
    for (path, file, upstream, native) in [
        (INVALID_TRANSACTION, "invalid_transaction", "Custom", "Code"),
        (UNKNOWN_TRANSACTION, "unknown_transaction", "Custom", "Code"),
        (TRANSACTION_VALIDITY_ERROR, "transaction_validity_error", "Unknown", "UnknownTransaction"),
    ] {
        let id = patch::type_by_path(&source, path);
        let TypeDef::Variant(variants) = source.type_def(id).unwrap() else {
            panic!("expected a transaction validity enum");
        };
        let variant = variants.by_name(upstream.as_bytes()).unwrap().unwrap();
        let fields = variant.fields.bytes();
        let tag =
            patch::after(patch::offset_in(subtensor_metadata::METADATA, fields), fields.len());
        assert_eq!(subtensor_metadata::METADATA[tag], variant.index);
        assert!(variants.by_index(201).unwrap().is_none());
        let mut bytes = Vec::from(subtensor_metadata::METADATA);
        bytes[tag] = 201;
        let moved = render_metadata(&bytes);
        let file_path = format!("interface/src/registry/sp_runtime/transaction_validity/{file}.rs");
        let declaration = &moved.iter().find(|item| item.path == file_path).unwrap().text;
        assert!(declaration.contains(&format!("    {native} {{")));
        assert!(declaration.contains("201 =>"));

        let owner = str::from_utf8(path.last().unwrap()).unwrap();
        let name = format!("sp_runtime.transaction_validity.{owner}::{upstream}");
        let field = patch::offset_in(subtensor_metadata::METADATA, fields);
        assert_eq!(subtensor_metadata::METADATA[field], 0, "an unnamed field");
        let mut named_bytes = Vec::from(&subtensor_metadata::METADATA[..field]);
        named_bytes.extend_from_slice(&[1, 16]);
        named_bytes.extend_from_slice(b"code");
        named_bytes.extend_from_slice(&subtensor_metadata::METADATA[patch::after(field, 1)..]);
        rejects_variant_name(&named_bytes, &RenderError::Keyword { name });
    }
}

/// One variant-collision case against the pinned metadata.
struct VariantCollisionCase {
    path: &'static [&'static [u8]],
    upstream: &'static str,
    replacement: &'static str,
    expected: RenderError,
}

/// Returns the variant-collision test cases against the pinned metadata.
fn variant_collision_cases() -> Vec<VariantCollisionCase> {
    let dispatch: &[&[u8]] = &[b"sp_runtime", b"DispatchError"];
    let trie: &[&[u8]] = &[b"sp_runtime", b"proving_trie", b"TrieError"];
    let evm_error: &[&[u8]] = &[b"evm_core", b"error", b"ExitError"];
    let evm_fatal: &[&[u8]] = &[b"evm_core", b"error", b"ExitFatal"];
    let case = |path, upstream, replacement, expected| VariantCollisionCase {
        path,
        upstream,
        replacement,
        expected,
    };
    let collision = |name: &str| RenderError::VariantNameCollision { name: String::from(name) };
    vec![
        case(
            DIGEST_PATH,
            "Seal",
            "Misc",
            RenderError::Keyword {
                name: String::from("sp_runtime.generic.digest.DigestItem::Misc"),
            },
        ),
        case(
            DIGEST_PATH,
            "RuntimeEnvironmentUpdated",
            "Bytes",
            collision("sp_runtime.generic.digest.DigestItem::Other"),
        ),
        case(dispatch, "CannotLookup", "Unspecified", collision("sp_runtime.DispatchError::Other")),
        case(
            dispatch,
            "CannotLookup",
            "InvalidOrigin",
            collision("sp_runtime.DispatchError::BadOrigin"),
        ),
        case(
            trie,
            "RootMismatch",
            "MalformedTrieItem",
            collision("sp_runtime.proving_trie.TrieError::DecoderError"),
        ),
        case(
            trie,
            "RootMismatch",
            "MalformedProofNode",
            collision("sp_runtime.proving_trie.TrieError::DecodeError"),
        ),
        case(evm_error, "MaxNonce", "Message", collision("evm_core.error.ExitError::Other")),
        case(evm_fatal, "NotSupported", "Message", collision("evm_core.error.ExitFatal::Other")),
        case(
            INVALID_TRANSACTION,
            "BadSigner",
            "Code",
            collision("sp_runtime.transaction_validity.InvalidTransaction::Custom"),
        ),
        case(
            UNKNOWN_TRANSACTION,
            "CannotLookup",
            "Code",
            collision("sp_runtime.transaction_validity.UnknownTransaction::Custom"),
        ),
        case(
            TRANSACTION_VALIDITY_ERROR,
            "Invalid",
            "UnknownTransaction",
            collision("sp_runtime.transaction_validity.TransactionValidityError::Unknown"),
        ),
    ]
}

#[test]
fn a_variant_without_a_unique_native_spelling_reports_its_owner() {
    let mut bytes = Vec::new();
    let original = patch::open(subtensor_metadata::METADATA, &mut bytes);
    for case in variant_collision_cases() {
        let owner = patch::type_by_path(&original, case.path);
        let TypeDef::Variant(variants) = original.resolve(owner).unwrap().type_def else {
            panic!("the scale-info type must be an enum");
        };
        let variant = variants
            .iter()
            .map(Result::unwrap)
            .find(|variant| variant.name == case.upstream.as_bytes())
            .unwrap();
        let at = patch::offset_in(subtensor_metadata::METADATA, variant.name);
        let mut changed = Vec::from(&subtensor_metadata::METADATA[..patch::before(at, 1)]);
        patch::push_compact(&mut changed, u32::try_from(case.replacement.len()).unwrap());
        changed.extend_from_slice(case.replacement.as_bytes());
        changed.extend_from_slice(
            &subtensor_metadata::METADATA[patch::after(at, variant.name.len())..],
        );
        rejects_variant_name(&changed, &case.expected);
    }
}

#[test]
fn runtime_api_input_exports_initialize_only_required_prefix_bytes() {
    let (_, files) = rendered();
    let mut checked_count: usize = 0;
    for file in &files {
        if !file.path.starts_with("c/src/runtime_apis/") {
            continue;
        }
        assert!(
            !file.text.contains("output.bytes(separated)"),
            "{} creates a mutable slice over uninitialized caller memory",
            file.path
        );
        if file.text.contains("Input::ENCODED_BYTES") {
            assert!(
                file.text.contains("output.zeroed_prefix(required, separated)"),
                "{} must initialize only the required prefix bytes",
                file.path
            );
            assert!(
                file.text.contains("if output.len < required"),
                "{} must check output length before touching output",
                file.path
            );
            checked_count = checked_count.saturating_add(1);
        }
    }
    assert!(checked_count > 0);
}

/// Checks the naming diagnostic against a mutation of the pinned metadata.
fn rejects_variant_name(bytes: &[u8], expected: &RenderError) {
    let mut workspace = Vec::new();
    let metadata = patch::open(bytes, &mut workspace);
    let model = model::derive(&metadata).unwrap();
    let admitted = admission::admit(&model).unwrap();
    let target = header::lower(admitted.model()).unwrap();
    assert_eq!(rust::lower(admitted, &target, &metadata).unwrap_err(), *expected);
}
