//! Generated Subtensor C API, type identity, runtime identity, golden consistency, and
//! RFC-0078 proof tests.

use core::any;
use core::ptr::NonNull;
use std::collections::BTreeSet;

use c::crypto::ecdsa::EcdsaSignature;
use c::crypto::ed25519::Ed25519Signature;
use c::crypto::sr25519::Sr25519Signature;
use c::range::{self, Extent, RangesError};
use c::slice::{MutSlice, Slice};
use c::status::Status;
use crypto::hash;
use crypto::sr25519::Keypair;
use metadata::proof::generate::{Generator, TransactionParts};
use metadata::proof::transaction::Transaction;
use metadata::proof::wire::DigestFields;
use metadata::value::walk;
use runtime::extrinsic::cursor::{CursorError, Decoder, ExtrinsicCursor, PartKind};
use runtime::extrinsic::era::{Era, MortalEra};
use runtime::extrinsic::message::Payload;
use runtime::extrinsic::sign;
use runtime_compiler::{admission, header, model, rust};
use runtime_interface::calls::admin_utils::sudo_set_tao_flow_cutoff;
use runtime_interface::calls::balances::transfer_allow_death;
use runtime_interface::calls::proxy::create_safe_pure;
use runtime_interface::calls::subtensor_module::{
    add_stake, add_stake_burn, claim_root, disassociate_hotkey, set_mechanism_weights_for,
    set_weights, swap_coldkey_announced,
};
use runtime_interface::calls::system::remark;
use runtime_interface::calls::{crowdloan, utility};
use runtime_interface::extensions::{
    charge_transaction_payment, check_genesis, check_metadata_hash, check_mortality,
    check_non_zero_sender, check_nonce, check_spec_version, check_tx_version,
};
use runtime_interface::extrinsic;
use runtime_interface::fixed::DecodeError;
use runtime_interface::input::{self, EncodeError};
use runtime_interface::registry::frame_metadata_hash_extension::check_metadata_hash::CheckMetadataHash;
use runtime_interface::registry::frame_metadata_hash_extension::mode::Mode;
use runtime_interface::registry::node_subtensor_runtime::check_mortality::CheckMortality;
use runtime_interface::registry::node_subtensor_runtime::check_nonce::CheckNonce;
use runtime_interface::registry::pallet_drand;
use runtime_interface::registry::pallet_drand::beacon_configuration::BeaconConfiguration;
use runtime_interface::registry::pallet_drand::pulse::Pulse;
use runtime_interface::registry::pallet_transaction_payment::charge_transaction_payment::ChargeTransactionPayment;
use runtime_interface::registry::primitive_types::h256;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::sp_runtime::generic::digest::Digest;
use runtime_interface::registry::sp_runtime::generic::digest::digest_item::DigestItem;
use runtime_interface::registry::sp_runtime::generic::header::Header;
use runtime_interface::registry::sp_runtime::multiaddress::multi_address::MultiAddress;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::registry::subtensor_runtime_common::mech_id::MechId;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;
use runtime_interface::registry::subtensor_runtime_common::net_uid_storage_index::NetUidStorageIndex;
use runtime_interface::registry::subtensor_runtime_common::proxy::proxy_type::ProxyType;
use runtime_interface::runtime_apis::{core_api, session_keys_api, stake_info_runtime_api};
use runtime_interface::sequence::output::DecodedSequence;
use runtime_interface::sequence::system_extrinsic_data;
use runtime_interface::storage::commitments::channel_revealed_commitments;
use runtime_interface::storage::drand::has_migration_run;
use runtime_interface::storage::subtensor_module::{
    active, alpha_v2, miner_burned, root_prop, tao_flow_cutoff, validator_permit,
};
use scale::output;
use vectors::metadata_proof;

use crate::support;

/// Parses a `u32` `#define NAME VALUEu` constant from C header text.
fn parse_header_u32(header_text: &str, macro_name: &str) -> u32 {
    let prefix = format!("#define {macro_name} ");
    let line = header_text.lines().find(|line| line.starts_with(&prefix)).unwrap();
    let raw = line.strip_prefix(&prefix).unwrap().trim();
    let trimmed = raw
        .strip_prefix("UINT32_C(")
        .and_then(|inner| inner.strip_suffix(')'))
        .unwrap_or_else(|| raw.trim_end_matches('u'));
    trimmed.parse::<u32>().unwrap()
}

/// Parses the 32-byte C string literal `#define NAME "\x.."` (single or backslash-continued)
/// from C header text.
fn parse_header_hash(header_text: &str, macro_name: &str) -> [u8; 32] {
    let prefix = format!("#define {macro_name} ");
    let mut lines = header_text.lines();
    let line = lines.find(|candidate| candidate.starts_with(&prefix)).unwrap();
    let rest = line.strip_prefix(&prefix).unwrap().trim();
    let literal = if rest == "\\" { lines.next().unwrap().trim() } else { rest };
    let body = literal.strip_prefix('"').unwrap().strip_suffix('"').unwrap();
    let mut bytes = [0_u8; 32];
    let mut remaining = body;
    for slot in &mut bytes {
        let escaped = remaining.strip_prefix("\\x").unwrap();
        *slot = u8::from_str_radix(&escaped[..2], 16).unwrap();
        remaining = &escaped[2..];
    }
    assert_eq!(remaining, "");
    bytes
}

/// Asserts that `Left` and `Right` are the exact same Rust type.
fn assert_same_type<Left: 'static, Right: 'static>() {
    assert_eq!(any::TypeId::of::<Left>(), any::TypeId::of::<Right>());
}

/// Collects every declared `bittensor_metal_node_subtensor_*` function name from C header text.
fn header_function_names(header_text: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for line in header_text.lines() {
        let trimmed = line.trim();
        let Some(rest) = trimmed.strip_prefix("bittensor_metal_node_subtensor_") else {
            continue;
        };
        let Some((stem, _)) = rest.split_once('(') else { continue };
        if stem.chars().all(|character| character == '_' || character.is_ascii_alphanumeric()) {
            let _ = names.insert(format!("bittensor_metal_node_subtensor_{stem}"));
        }
    }
    names
}

/// Extracts the exact field type string of `field_name` inside `struct_name` in C header text.
fn header_struct_field_type(header_text: &str, struct_name: &str, field_name: &str) -> String {
    let start_marker = format!("struct {struct_name} {{");
    let block = if let Some(start) = header_text.find(&start_marker) {
        let tail = &header_text[start..];
        let end = tail.find("\n}").unwrap();
        &tail[..end]
    } else {
        let end_marker = format!("}} {struct_name};");
        let end = header_text.find(&end_marker).unwrap();
        let start = header_text[..end].rfind("typedef struct ").unwrap();
        &header_text[start..end]
    };
    let suffix = format!(" {field_name}");
    for statement in block.split(';') {
        let body = statement.rsplit_once('{').map_or(statement, |(_, after)| after);
        let normalized = body.split_whitespace().collect::<Vec<_>>().join(" ");
        if let Some(prefix) = normalized.strip_suffix(&suffix) {
            return String::from(prefix.trim());
        }
    }
    panic!("field {field_name} not found in {struct_name}");
}

#[test]
fn documented_add_stake_example_encodes_exact_call_bytes() {
    let mut hotkey = [0_u8; 32];
    for (index, slot) in hotkey.iter_mut().enumerate() {
        *slot = u8::try_from(index).unwrap();
    }
    let arguments = add_stake::Arguments {
        hotkey: AccountId32 { value: hotkey },
        netuid: NetUid { value: 1 },
        amount_staked: TaoBalance { value: 1_000_000_000 },
    };
    let mut output = [support::UNTOUCHED; add_stake::Arguments::ENCODED_BYTES];
    let rest = arguments.encode_into(&mut output).unwrap();
    assert_eq!(rest, &[]);
    let expected = support::hex_bytes(
        "0702000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f010000ca9a3b00000000",
    );
    assert_eq!(output.as_slice(), expected.as_slice());

    let mut short = [support::UNTOUCHED; add_stake::Arguments::ENCODED_BYTES - 1];
    assert_eq!(arguments.encode_into(&mut short), Err(output::EncodeError::OutputTooSmall));
    assert_eq!(short, [support::UNTOUCHED; add_stake::Arguments::ENCODED_BYTES - 1]);
}

#[test]
fn generated_runtime_identity_agrees_with_the_c_header() {
    let header_text = support::golden_header_text();
    let spec_version =
        parse_header_u32(&header_text, "BITTENSOR_METAL_NODE_SUBTENSOR_SPEC_VERSION");
    let tx_version =
        parse_header_u32(&header_text, "BITTENSOR_METAL_NODE_SUBTENSOR_TRANSACTION_VERSION");
    let header_hash =
        parse_header_hash(&header_text, "BITTENSOR_METAL_NODE_SUBTENSOR_METADATA_HASH");

    assert_eq!(spec_version, runtime_interface::runtime::SPEC_VERSION);
    assert_eq!(tx_version, runtime_interface::runtime::TRANSACTION_VERSION);
    assert_eq!(header_hash, runtime_interface::runtime::METADATA_HASH);
    assert_eq!(runtime_interface::runtime::NAME, "node-subtensor");
    let mut computed_hash = [0_u8; 32];
    hash::blake2_256(subtensor_metadata::METADATA, &mut computed_hash);
    assert_eq!(runtime_interface::runtime::METADATA_HASH, computed_hash);
}

/// ABI signature shared by the three generated raw-address extrinsic encoders.
type RawAddressEncode<Signature> = unsafe extern "C" fn(
    Option<NonNull<runtime_interface_c::extrinsic::signed::TransactionExtensions>>,
    Slice,
    Option<NonNull<Signature>>,
    Option<NonNull<u8>>,
    MutSlice,
    Option<NonNull<usize>>,
) -> Status;

#[test]
fn generated_subtensor_c_signatures_match_the_header_declarations() {
    let mut workspace = Vec::new();
    let metadata = support::open_subtensor(&mut workspace);
    let derived = model::derive(&metadata).unwrap();
    let admitted = admission::admit(&derived).unwrap();
    let target = header::lower(admitted.model()).unwrap();
    let interface = rust::lower(admitted, &target, &metadata).unwrap();
    let files = rust::render(&interface, &target).unwrap();

    let mut rendered_exports = BTreeSet::new();
    for file in &files {
        for line in file.text.lines() {
            let Some((_, rest)) = line.split_once("extern \"C\" fn ") else { continue };
            let name: String = rest
                .chars()
                .take_while(|&character| character == '_' || character.is_ascii_alphanumeric())
                .collect();
            assert!(rendered_exports.insert(name));
        }
    }
    let header_exports = header_function_names(&support::golden_header_text());
    assert_eq!(rendered_exports.len(), 1_897);
    assert_eq!(header_exports, rendered_exports);

    // Pin exact ABI function pointer signatures across representative generated families.
    let _: unsafe extern "C" fn(
        Option<NonNull<runtime_interface_c::calls::subtensor_module::set_weights::Arguments>>,
        MutSlice,
        Option<NonNull<usize>>,
    ) -> Status = runtime_interface_c::calls::subtensor_module::set_weights::bittensor_metal_node_subtensor_call_subtensor_module_set_weights_encode;
    let _: unsafe extern "C" fn(
        Option<NonNull<u8>>,
        MutSlice,
        Option<NonNull<usize>>,
    ) -> Status = runtime_interface_c::calls::utility::batch::bittensor_metal_node_subtensor_call_utility_batch_encode;
    let _: unsafe extern "C" fn(
        Slice,
        Option<NonNull<runtime_interface_c::extrinsic::Cursor>>,
    ) -> Status = runtime_interface_c::extrinsic::bittensor_metal_node_subtensor_extrinsic_decode;
    let _: unsafe extern "C" fn(
        Option<NonNull<runtime_interface_c::extrinsic::Cursor>>,
        Option<NonNull<c::runtime::walk::ExtrinsicPart>>,
        Option<NonNull<u8>>,
    ) -> Status =
        runtime_interface_c::extrinsic::bittensor_metal_node_subtensor_extrinsic_cursor_next;
    let _: RawAddressEncode<Ed25519Signature> = runtime_interface_c::extrinsic::signed::raw_address::bittensor_metal_node_subtensor_extrinsic_ed25519_raw_address_encode;
    let _: RawAddressEncode<Sr25519Signature> = runtime_interface_c::extrinsic::signed::raw_address::bittensor_metal_node_subtensor_extrinsic_sr25519_raw_address_encode;
    let _: RawAddressEncode<EcdsaSignature> = runtime_interface_c::extrinsic::signed::raw_address::bittensor_metal_node_subtensor_extrinsic_ecdsa_raw_address_encode;
}

#[test]
fn generated_subtensor_extrinsic_cursor_binds_its_decoder() {
    let mut hotkey = [0_u8; 32];
    for (index, slot) in hotkey.iter_mut().enumerate() {
        *slot = u8::try_from(index).unwrap();
    }
    let arguments = add_stake::Arguments {
        hotkey: AccountId32 { value: hotkey },
        netuid: NetUid { value: 1 },
        amount_staked: TaoBalance { value: 1_000_000_000 },
    };
    let mut call = [0_u8; add_stake::Arguments::ENCODED_BYTES];
    let _ = arguments.encode_into(&mut call).unwrap();

    let mut encoded = [0_u8; add_stake::Arguments::ENCODED_BYTES + 2];
    encoded[0] = u8::try_from((call.len() + 1) << 2_u32).unwrap();
    encoded[1] = 4;
    encoded[2..].copy_from_slice(&call);

    assert_eq!(
        size_of::<runtime_interface_c::extrinsic::Cursor>(),
        3 * size_of::<usize>() + 4 * size_of::<u32>()
    );
    assert_eq!(align_of::<runtime_interface_c::extrinsic::Cursor>(), align_of::<usize>());

    // Overlapping flag inside the encoded extrinsic is rejected before advancing.
    let cursor_storage = [0_usize; 8];
    let part_storage = [0_usize; 8];
    let overlap = range::admit(
        [
            Extent::elements(cursor_storage.as_ptr(), cursor_storage.len()),
            Extent::elements(part_storage.as_ptr(), part_storage.len()),
            Extent::elements(encoded.as_ptr(), 1),
        ],
        [Extent::elements(encoded.as_ptr(), encoded.len())],
    );
    assert_eq!(overlap, Err(RangesError::UnexpectedOverlap));

    let mut cursor = extrinsic::DECODER.open(&encoded).unwrap();
    let mut copied = cursor;
    let first = extrinsic::DECODER.next(&encoded, &mut cursor).unwrap().unwrap();
    assert_eq!(first.kind, PartKind::Call);
    assert_eq!(first.encoded, call.as_slice());
    assert!(extrinsic::DECODER.next(&encoded, &mut cursor).unwrap().is_none());

    let copy_first = extrinsic::DECODER.next(&encoded, &mut copied).unwrap().unwrap();
    assert_eq!(copy_first.kind, PartKind::Call);
    assert_eq!(copy_first.encoded, call.as_slice());
    assert!(extrinsic::DECODER.next(&encoded, &mut copied).unwrap().is_none());

    // Damaged cursor state is rejected atomically.
    let mut damaged = cursor;
    damaged.stage = u32::MAX;
    let damaged_before = damaged;
    assert_eq!(extrinsic::DECODER.next(&encoded, &mut damaged), Err(CursorError::InvalidCursor));
    assert_eq!(damaged, damaged_before);

    // Preambles 4 and 5 are accepted; all other versions or signed-without-body forms fail.
    for preamble in [4_u8, 5, 0x44, 0x45, 0x85, 0xC4, 0xC5] {
        encoded[1] = preamble;
        if preamble == 4 || preamble == 5 {
            let mut version_cursor = extrinsic::DECODER.open(&encoded).unwrap();
            let part = extrinsic::DECODER.next(&encoded, &mut version_cursor).unwrap().unwrap();
            assert_eq!(part.encoded, call.as_slice());
            assert!(extrinsic::DECODER.next(&encoded, &mut version_cursor).unwrap().is_none());
        } else {
            assert_eq!(
                extrinsic::DECODER.open(&encoded),
                Err(CursorError::UnsupportedExtrinsicVersion)
            );
        }
    }

    // Malformed call body fails atomically on `next` without advancing the cursor.
    let malformed = [8_u8, 4, 0xFF];
    let mut failing = extrinsic::DECODER.open(&malformed).unwrap();
    let before_fail = failing;
    assert!(matches!(
        extrinsic::DECODER.next(&malformed, &mut failing),
        Err(CursorError::InvalidValue(_))
    ));
    assert_eq!(failing, before_fail);
}

#[test]
fn generated_subtensor_c_types_match_the_header_layouts() {
    let mut workspace = Vec::new();
    let metadata = support::open_subtensor(&mut workspace);
    let derived = model::derive(&metadata).unwrap();
    let target = header::lower(&derived).unwrap();
    let rendered = support::render_header(&target);
    assert_eq!(rendered, support::golden_header_text());

    assert_eq!(size_of::<add_stake::Arguments>(), 48);
    assert_eq!(align_of::<add_stake::Arguments>(), 8);
    assert_eq!(
        size_of::<runtime_interface_c::calls::subtensor_module::set_weights::Arguments>(),
        if cfg!(target_pointer_width = "64") { 48 } else { 32 }
    );
    assert_eq!(
        align_of::<runtime_interface_c::calls::subtensor_module::set_weights::Arguments>(),
        8
    );
    assert_eq!(size_of::<runtime_interface_c::sequence::Cursor<446>>(), 5 * size_of::<usize>());
    assert_eq!(align_of::<runtime_interface_c::sequence::Cursor<446>>(), align_of::<usize>());
    assert_eq!(size_of::<runtime_interface_c::input::Sequence<u16>>(), 2 * size_of::<usize>());
    assert_eq!(size_of::<runtime_interface_c::input::Optional<u32>>(), 2 * size_of::<u32>());
}

#[test]
fn generated_input_fields_stay_distinct_and_views_reuse_type_ids() {
    let header_text = support::golden_header_text();

    // Same scale-info TypeId in `pallet_drand` shares one native cursor type.
    let pulse = |value: Pulse<'static>| value.randomness;
    let config_hash = |value: BeaconConfiguration<'static>| value.hash;
    let config_group = |value: BeaconConfiguration<'static>| value.group_hash;
    let config_scheme = |value: BeaconConfiguration<'static>| value.scheme_id;
    let drand_id = |value: pallet_drand::metadata::Metadata<'static>| value.beacon_id;
    let _ = (pulse, config_hash, config_group, config_scheme, drand_id);
    assert_same_type::<
        system_extrinsic_data::Cursor<'static>,
        system_extrinsic_data::Cursor<'static>,
    >();

    // Dynamic call inputs `set_weights.dests` and `set_weights.weights` stay distinct in C.
    let dests_c = header_struct_field_type(
        &header_text,
        "BittensorMetalNodeSubtensorSubtensorModuleSetWeightsArguments",
        "dests",
    );
    let weights_c = header_struct_field_type(
        &header_text,
        "BittensorMetalNodeSubtensorSubtensorModuleSetWeightsArguments",
        "weights",
    );
    assert_ne!(dests_c, weights_c);

    // Pathless `Vec<NetUid>` inputs share one C type across `claim_root` and stake availability.
    let claim_subnets = |value: claim_root::Arguments<'static>| value.subnets;
    let avail_netuids =
        |value: stake_info_runtime_api::get_stake_availability_for_coldkeys::Input<'static>| {
            value.netuids
        };
    let _ = (claim_subnets, avail_netuids);
    let claim_c = header_struct_field_type(
        &header_text,
        "BittensorMetalNodeSubtensorSubtensorModuleClaimRootArguments",
        "subnets",
    );
    let claim_value_c = header_struct_field_type(&header_text, &claim_c, "value");
    assert_eq!(
        claim_value_c,
        header_struct_field_type(
            &header_text,
            "BittensorMetalNodeSubtensorStakeInfoRuntimeApiGetStakeAvailabilityForColdkeysNetuidsInput",
            "value",
        )
    );

    // Pathless byte sequence inputs share one C type across OpaqueValue, Drand, SessionKeys, Digest.
    let drand_key = |value: has_migration_run::Key<'static>| value.field_0;
    let session_seed = |value: session_keys_api::generate_session_keys::Input<'static>| value.seed;
    let _ = (drand_key, session_seed);
    let opaque_c = header_struct_field_type(
        &header_text,
        "BittensorMetalNodeSubtensorSpRuntimeOpaque",
        "value",
    );
    let drand_field0_c = header_struct_field_type(
        &header_text,
        "BittensorMetalNodeSubtensorDrandHasMigrationRunKey",
        "field_0",
    );
    assert_eq!(opaque_c, header_struct_field_type(&header_text, &drand_field0_c, "value"));
    assert_eq!(
        opaque_c,
        "BittensorMetalNodeSubtensorSpRuntimeGenericDigestDigestItemPreRuntimeField1"
    );

    // Ethereum access_list and authorization_list share one C type across EIP-2930/1559/7702 and EVM.
    let auth_c = header_struct_field_type(
        &header_text,
        "BittensorMetalNodeSubtensorEthereumTransactionEip7702Eip7702Transaction",
        "authorization_list",
    );
    assert_eq!(
        auth_c,
        header_struct_field_type(
            &header_text,
            "BittensorMetalNodeSubtensorEvmCallArguments",
            "authorization_list"
        )
    );
    let access_c = header_struct_field_type(
        &header_text,
        "BittensorMetalNodeSubtensorEthereumTransactionEip2930Eip2930Transaction",
        "access_list",
    );
    assert_eq!(
        access_c,
        header_struct_field_type(
            &header_text,
            "BittensorMetalNodeSubtensorEthereumTransactionEip1559Eip1559Transaction",
            "access_list"
        )
    );
    assert_eq!(
        access_c,
        header_struct_field_type(
            &header_text,
            "BittensorMetalNodeSubtensorEthereumTransactionEip7702Eip7702Transaction",
            "access_list"
        )
    );

    // Optional `Vec<u16>` reuses `dests` C type, while nested `batch_reveal_weights` roles stay distinct.
    assert_eq!(
        dests_c,
        header_struct_field_type(
            &header_text,
            "BittensorMetalNodeSubtensorAdminUtilsSudoSetMechanismEmissionSplitMaybeSplitInput",
            "value",
        )
    );
    let uids_c = header_struct_field_type(
        &header_text,
        "BittensorMetalNodeSubtensorSubtensorModuleBatchRevealWeightsArguments",
        "uids_list",
    );
    let values_c = header_struct_field_type(
        &header_text,
        "BittensorMetalNodeSubtensorSubtensorModuleBatchRevealWeightsArguments",
        "values_list",
    );
    let salts_c = header_struct_field_type(
        &header_text,
        "BittensorMetalNodeSubtensorSubtensorModuleBatchRevealWeightsArguments",
        "salts_list",
    );
    assert_ne!(uids_c, values_c);
    assert_ne!(uids_c, salts_c);
    assert_ne!(values_c, salts_c);

    // Same-TypeId views (`Active` and `ValidatorPermit`) share one native view and one C cursor.
    let active_fn: fn(&[u8]) -> Result<DecodedSequence<'_>, _> = active::decode;
    let permit_fn: fn(&[u8]) -> Result<DecodedSequence<'_>, _> = validator_permit::decode;
    let _ = (active_fn, permit_fn);
    assert!(header_text.contains(
        "bittensor_metal_node_subtensor_storage_subtensor_module_validator_permit_decode(\n    BittensorMetalSlice encoded,\n    BittensorMetalNodeSubtensorSubtensorModuleActiveCursor *out_cursor);"
    ));
}

#[test]
fn generated_equal_scale_info_aliases_share_native_types() {
    let bits = [0_u8, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
    let arguments = sudo_set_tao_flow_cutoff::Arguments {
        flow_cutoff: sudo_set_tao_flow_cutoff::ArgumentsFlowCutoff { bits },
    };
    let mut encoded = [0_u8; sudo_set_tao_flow_cutoff::Arguments::ENCODED_BYTES];
    let rest = arguments.encode_into(&mut encoded).unwrap();
    assert_eq!(rest, &[]);
    let mut expected = [0_u8; 18];
    expected[0] = 19;
    expected[1] = 81;
    expected[2..].copy_from_slice(&bits);
    assert_eq!(encoded, expected);

    let decoded_cutoff = tao_flow_cutoff::decode(&bits).unwrap();
    assert_eq!(decoded_cutoff.value.bits, bits);
    let proportion = root_prop::decode(&bits).unwrap();
    let burned = miner_burned::decode(&bits).unwrap();
    assert_eq!(proportion.value.bits, bits);
    assert_eq!(burned.value.bits, bits);

    assert!(matches!(tao_flow_cutoff::decode(&bits[..15]), Err(DecodeError::Primitive(_))));
    let mut trailing = [0_u8; 17];
    trailing[..16].copy_from_slice(&bits);
    assert_eq!(root_prop::decode(&trailing), Err(DecodeError::UnexpectedTrailingBytes));
}

#[test]
fn generated_variant_construction_signs_the_complete_sr25519_extrinsic() {
    let mut workspace = Vec::new();
    let metadata = support::open_subtensor(&mut workspace);

    let mut keypair = Keypair::ZERO;
    keypair.expand(&[0x11_u8; 32]);
    let entropy = [0x33_u8; 32];

    let mut hotkey = [0_u8; 32];
    for (index, slot) in hotkey.iter_mut().enumerate() {
        *slot = u8::try_from(index).unwrap();
    }
    let arguments = add_stake::Arguments {
        hotkey: AccountId32 { value: hotkey },
        netuid: NetUid { value: 1 },
        amount_staked: TaoBalance { value: 1_000_000_000 },
    };
    let mut call = [0_u8; add_stake::Arguments::ENCODED_BYTES];
    let _ = arguments.encode_into(&mut call).unwrap();

    // Assemble extension and implicit bytes through the generated extension encoders.
    let mut extension = Vec::new();
    let mut implicit = Vec::new();
    implicit.extend_from_slice(check_spec_version::IMPLICIT);
    implicit.extend_from_slice(check_tx_version::IMPLICIT);
    let mut genesis_imp = [0_u8; 32];
    let genesis_len =
        check_genesis::Input::encode_implicit(&h256::H256 { value: [0; 32] }, &mut genesis_imp)
            .unwrap();
    implicit.extend_from_slice(&genesis_imp[..genesis_len]);

    let mut mortality_val = [0_u8; 2];
    let mut mortality_imp = [0_u8; 32];
    let [mortality_vlen, mortality_ilen] = check_mortality::Input {
        value: CheckMortality { value: Era::Mortal(MortalEra::from_encoded(38)) },
        implicit: h256::H256 { value: [0; 32] },
    }
    .encode(&mut mortality_val, &mut mortality_imp)
    .unwrap();
    extension.extend_from_slice(&mortality_val[..mortality_vlen]);
    implicit.extend_from_slice(&mortality_imp[..mortality_ilen]);

    let mut nonce_val = [0_u8; 5];
    let nonce_len =
        check_nonce::Input::encode_value(CheckNonce { value: 30_765 }, &mut nonce_val).unwrap();
    extension.extend_from_slice(&nonce_val[..nonce_len]);

    let mut charge_val = [0_u8; 9];
    let charge_len = charge_transaction_payment::Input::encode_value(
        ChargeTransactionPayment { value: TaoBalance { value: 0 } },
        &mut charge_val,
    )
    .unwrap();
    extension.extend_from_slice(&charge_val[..charge_len]);

    let mut meta_val = [0_u8; 1];
    let mut meta_imp = [0_u8; 33];
    let [meta_vlen, meta_ilen] = check_metadata_hash::Input {
        value: CheckMetadataHash { mode: Mode::Disabled },
        implicit: None,
    }
    .encode(&mut meta_val, &mut meta_imp)
    .unwrap();
    extension.extend_from_slice(&meta_val[..meta_vlen]);
    implicit.extend_from_slice(&meta_imp[..meta_ilen]);

    assert_eq!(extension, [0x26, 0x00, 0xB6, 0xE0, 0x01, 0x00, 0x00, 0x00]);
    let mut expected_implicit = [0_u8; 73];
    expected_implicit[..8].copy_from_slice(&[0xF3, 0x01, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00]);
    assert_eq!(implicit.as_slice(), expected_implicit.as_slice());

    let payload = Payload { call: &call, extension: &extension, implicit: &implicit };
    let mut signed_out = [support::UNTOUCHED; 192];
    let written = sign::sr25519(&metadata, &payload, &keypair, &entropy, &mut signed_out).unwrap();

    // Short buffer fails atomically without writing any byte.
    let mut short = [support::UNTOUCHED; 192];
    let short_result =
        sign::sr25519(&metadata, &payload, &keypair, &entropy, &mut short[..written - 1]);
    assert_eq!(short_result, Err(sign::SignError::OutputTooSmall { required: written }));
    assert_eq!(short, [support::UNTOUCHED; 192]);

    // Both the generated static decoder and metadata cursor agree on every signed extrinsic part.
    let mut exact = extrinsic::DECODER.open(&signed_out[..written]).unwrap();
    let mut base =
        ExtrinsicCursor::open(Decoder::Metadata(&metadata), &signed_out[..written]).unwrap();
    let mut count = 0_usize;
    while let Some(part) = extrinsic::DECODER.next(&signed_out[..written], &mut exact).unwrap() {
        let base_part =
            base.next(Decoder::Metadata(&metadata), &signed_out[..written]).unwrap().unwrap();
        assert_eq!(part.type_id, base_part.type_id);
        assert_eq!(part.encoded, base_part.encoded);
        count += 1;
    }
    assert!(base.next(Decoder::Metadata(&metadata), &signed_out[..written]).unwrap().is_none());
    assert_eq!(count, 16);
}

#[test]
fn two_door_actual_runtime_call_in_utility_batch_preserves_full_bytes() {
    let mut workspace = Vec::new();
    let metadata = support::open_subtensor(&mut workspace);

    assert_eq!(utility::batch::PALLET_INDEX, 11);
    assert_eq!(utility::batch::CALL_INDEX, 0);

    let dests = [11_u16, 12];
    let weights = [21_u16];
    let direct = set_weights::Arguments {
        netuid: NetUid { value: 3 },
        dests: &dests,
        weights: &weights,
        version_key: 7,
    };
    let mut inner = [support::UNTOUCHED; 32];
    let inner_len = input::encode_into(&direct, &mut inner).unwrap();
    assert_eq!(
        &inner[..inner_len],
        &[7, 0, 3, 0, 8, 11, 0, 12, 0, 4, 21, 0, 7, 0, 0, 0, 0, 0, 0, 0]
    );
    let mut short = [support::UNTOUCHED; 32];
    assert_eq!(
        input::encode_into(&direct, &mut short[..inner_len - 1]),
        Err(EncodeError::OutputTooSmall)
    );
    assert_eq!(short, [support::UNTOUCHED; 32]);

    // Wrap the encoded inner call in Utility::batch([set_weights]) and validate as RuntimeCall.
    let mut batch_call = vec![utility::batch::PALLET_INDEX, utility::batch::CALL_INDEX, 4];
    batch_call.extend_from_slice(&inner[..inner_len]);
    assert_eq!(
        batch_call.as_slice(),
        &[11, 0, 4, 7, 0, 3, 0, 8, 11, 0, 12, 0, 4, 21, 0, 7, 0, 0, 0, 0, 0, 0, 0]
    );
    walk::validate(&metadata, metadata.call_ty(), &batch_call).unwrap();

    let mut extrinsic = vec![u8::try_from((batch_call.len() + 1) << 2_u32).unwrap(), 4];
    extrinsic.extend_from_slice(&batch_call);
    let mut cursor = extrinsic::DECODER.open(&extrinsic).unwrap();
    let part = extrinsic::DECODER.next(&extrinsic, &mut cursor).unwrap().unwrap();
    assert_eq!(part.kind, PartKind::Call);
    assert_eq!(part.encoded, batch_call.as_slice());
    assert!(extrinsic::DECODER.next(&extrinsic, &mut cursor).unwrap().is_none());
}

#[test]
fn two_door_crowdloan_recursive_option_preserves_full_bytes() {
    let mut workspace = Vec::new();
    let metadata = support::open_subtensor(&mut workspace);
    let call_ref = metadata.call_by_name(b"Crowdloan", b"create").unwrap().unwrap();
    assert_eq!(call_ref.pallet_index, 27);
    assert_eq!(call_ref.call.index, 0);
    assert_eq!(crowdloan::create::PALLET_INDEX, 27);
    assert_eq!(crowdloan::create::CALL_INDEX, 0);

    let remark_args = remark::Arguments { remark: &[0xAA, 0xBB, 0xCC] };
    let mut remark_out = [support::UNTOUCHED; 16];
    let remark_len = input::encode_into(&remark_args, &mut remark_out).unwrap();
    assert_eq!(&remark_out[..remark_len], &[0, 0, 12, 0xAA, 0xBB, 0xCC]);
    let mut short = [support::UNTOUCHED; 16];
    assert_eq!(
        input::encode_into(&remark_args, &mut short[..remark_len - 1]),
        Err(EncodeError::OutputTooSmall)
    );
    assert_eq!(short, [support::UNTOUCHED; 16]);

    let absent: &[u8] = &[27, 0, 4, 8, 12, 16, 0, 0];
    let present: &[u8] = &[27, 0, 4, 8, 12, 16, 1, 0, 0, 12, 0xAA, 0xBB, 0xCC, 0];
    let outer_call = metadata.call_ty();
    for expected in [absent, present] {
        walk::validate(&metadata, outer_call, expected).unwrap();
        let mut extrinsic = vec![u8::try_from((expected.len() + 1) << 2_u32).unwrap(), 4];
        extrinsic.extend_from_slice(expected);
        let mut cursor = extrinsic::DECODER.open(&extrinsic).unwrap();
        let part = extrinsic::DECODER.next(&extrinsic, &mut cursor).unwrap().unwrap();
        assert_eq!(part.kind, PartKind::Call);
        assert_eq!(part.encoded, expected);
        assert!(extrinsic::DECODER.next(&extrinsic, &mut cursor).unwrap().is_none());
    }
}

#[test]
fn generated_multi_address_unit_index_encodes_and_decodes() {
    let arguments = transfer_allow_death::Arguments {
        destination: MultiAddress::Index,
        value: TaoBalance { value: 0 },
    };
    let expected = [5_u8, 0, 1, 0];
    for capacity in 0..=expected.len() {
        let mut output = [support::UNTOUCHED; 8];
        if capacity < expected.len() {
            assert_eq!(
                input::encode_into(&arguments, &mut output[..capacity]),
                Err(EncodeError::OutputTooSmall)
            );
            assert_eq!(output, [support::UNTOUCHED; 8]);
        } else {
            let written = input::encode_into(&arguments, &mut output[..capacity]).unwrap();
            assert_eq!(written, expected.len());
            assert_eq!(&output[..written], &expected);
            assert_eq!(&output[written..], &[support::UNTOUCHED; 4]);
        }
    }

    let encoded = [20_u8, 4, 5, 0, 1, 0];
    let mut cursor = extrinsic::DECODER.open(&encoded).unwrap();
    let part = extrinsic::DECODER.next(&encoded, &mut cursor).unwrap().unwrap();
    assert_eq!(part.kind, PartKind::Call);
    assert_eq!(part.encoded, &expected);
    assert!(extrinsic::DECODER.next(&encoded, &mut cursor).unwrap().is_none());

    let trailing = [24_u8, 4, 5, 0, 1, 0, 0];
    let mut trailing_cursor = extrinsic::DECODER.open(&trailing).unwrap();
    assert_eq!(
        extrinsic::DECODER.next(&trailing, &mut trailing_cursor),
        Err(CursorError::MalformedExtrinsic)
    );
}

#[test]
fn generated_compact_scalar_inputs_agree_across_c_and_native() {
    let empty_logs: &[DigestItem<'_>] = &[];
    let header_input = Header {
        parent_hash: h256::H256 { value: [0; 32] },
        number: 16_384_u32,
        state_root: h256::H256 { value: [0; 32] },
        extrinsics_root: h256::H256 { value: [0; 32] },
        digest: Digest { logs: &empty_logs },
    };
    let call_input = core_api::initialize_block::Input { header: header_input };
    let mut expected = [0_u8; 101];
    expected[32] = 2;
    expected[34] = 1;

    let mut output = [support::UNTOUCHED; 105];
    let written = input::encode_into(&call_input, &mut output).unwrap();
    assert_eq!(written, 101);
    assert_eq!(&output[..written], &expected);
    assert_eq!(&output[written..], &[support::UNTOUCHED; 4]);

    let mut short = [support::UNTOUCHED; 105];
    assert_eq!(
        input::encode_into(&call_input, &mut short[..100]),
        Err(EncodeError::OutputTooSmall)
    );
    assert_eq!(short, [support::UNTOUCHED; 105]);

    // C header declares the pathless compact block number as `uint32_t`.
    let field_type = header_struct_field_type(
        &support::golden_header_text(),
        "BittensorMetalNodeSubtensorSpRuntimeGenericHeaderHeader",
        "number",
    );
    assert_eq!(field_type, "uint32_t");
}

#[test]
fn fresh_subtensor_generation_matches_tracked_header() {
    let mut workspace = Vec::new();
    let metadata = support::open_subtensor(&mut workspace);
    let derived = model::derive(&metadata).unwrap();
    let admitted = admission::admit(&derived).unwrap();
    let target = header::lower(admitted.model()).unwrap();
    let fresh_header = support::render_header(&target);
    assert_eq!(fresh_header, support::golden_header_text());
}

#[test]
fn rfc0078_actual_runtime_control_proofs_retain_complete_signing_closure() {
    let mut workspace = Vec::new();
    let metadata = support::open_subtensor(&mut workspace);

    // 1. Generate and verify current Subtensor spec 499 proofs against pinned CURRENT vectors.
    for row in metadata_proof::CURRENT.rows() {
        let call_cell = row.get("call").unwrap();
        let mut call = vec![0_u8; call_cell.byte_len()];
        call_cell.parse_bytes_into(&mut call).unwrap();
        let ext_cell = row.get("extension").unwrap();
        let mut extension = vec![0_u8; ext_cell.byte_len()];
        ext_cell.parse_bytes_into(&mut extension).unwrap();
        let imp_cell = row.get("implicit").unwrap();
        let mut implicit = vec![0_u8; imp_cell.byte_len()];
        imp_cell.parse_bytes_into(&mut implicit).unwrap();
        let decimals =
            u8::try_from(row.get("decimals").unwrap().parse_unsigned().unwrap()).unwrap();
        let symbol = row.get("token_symbol").unwrap().as_str().as_bytes();
        let expected_len =
            usize::try_from(row.get("proof_bytes").unwrap().parse_unsigned().unwrap()).unwrap();
        let expected_sha: [u8; 32] = row.get("proof_sha256").unwrap().parse_bytes().unwrap();
        let expected_digest: [u8; 32] = row.get("digest").unwrap().parse_bytes().unwrap();

        let parts = TransactionParts { call: &call, extension: &extension, implicit: &implicit };
        let fields = DigestFields {
            spec_version: metadata.spec_version(),
            spec_name: metadata.spec_name(),
            base58_prefix: metadata.ss58_prefix(),
            decimals,
            token_symbol: symbol,
        };
        let generator = Generator::transaction(&metadata, &parts, None, &fields).unwrap();
        let mut scratch = vec![support::UNTOUCHED; generator.scratch_len()];
        let mut output = vec![support::UNTOUCHED; generator.output_len().unwrap()];
        let written = generator.write(&mut scratch, &mut output).unwrap();
        assert_eq!(written.len, expected_len);
        assert_eq!(written.digest, expected_digest);
        let mut actual_sha = [0_u8; 32];
        hash::sha2_256(&output[..written.len], &mut actual_sha);
        assert_eq!(actual_sha, expected_sha);

        // Re-open the generated proof to verify complete signing closure.
        let proof_bytes = &output[..written.len];
        let required = Transaction::workspace_len(proof_bytes).unwrap();
        let mut tx_workspace = vec![0_u8; required];
        let transaction =
            Transaction::open(proof_bytes, &call, &extension, &implicit, &mut tx_workspace)
                .unwrap();
        assert_eq!(transaction.parts().view().digest(), &expected_digest);
    }

    // 2. Verify retained signing closure on external TRANSACTION proofs (CheckMetadataHash enabled).
    for row in metadata_proof::TRANSACTION.rows() {
        let call_cell = row.get("call").unwrap();
        let mut call = vec![0_u8; call_cell.byte_len()];
        call_cell.parse_bytes_into(&mut call).unwrap();
        let ext_cell = row.get("extension").unwrap();
        let mut extension = vec![0_u8; ext_cell.byte_len()];
        ext_cell.parse_bytes_into(&mut extension).unwrap();
        let imp_cell = row.get("implicit").unwrap();
        let mut implicit = vec![0_u8; imp_cell.byte_len()];
        imp_cell.parse_bytes_into(&mut implicit).unwrap();
        let proof_cell = row.get("proof").unwrap();
        let mut proof_bytes = vec![0_u8; proof_cell.byte_len()];
        proof_cell.parse_bytes_into(&mut proof_bytes).unwrap();
        let expected_digest: [u8; 32] = row.get("digest").unwrap().parse_bytes().unwrap();

        let required = Transaction::workspace_len(&proof_bytes).unwrap();
        let mut tx_workspace = vec![0_u8; required];
        let transaction =
            Transaction::open(&proof_bytes, &call, &extension, &implicit, &mut tx_workspace)
                .unwrap();
        assert_eq!(transaction.parts().view().digest(), &expected_digest);
    }
}

#[test]
fn generated_release_499_families_encode_and_validate_against_metadata() {
    let mut work = Vec::new();
    let metadata = support::open_subtensor(&mut work);
    let call_ty = metadata.extrinsic().unwrap().header.call_ty;
    let account = AccountId32 { value: [0x11; 32] };
    let hotkey = AccountId32 { value: [0x22; 32] };

    let mut buffer = [0_u8; 128];
    let len = input::encode_into(
        &add_stake_burn::Arguments {
            hotkey,
            netuid: NetUid { value: 1 },
            amount: TaoBalance { value: 1_000_000_000 },
            limit: Some(TaoBalance { value: 500_000_000 }),
        },
        &mut buffer,
    )
    .unwrap();
    walk::validate(&metadata, call_ty, &buffer[..len]).unwrap();

    let mut fixed = [0_u8; disassociate_hotkey::Arguments::ENCODED_BYTES];
    let rest = disassociate_hotkey::Arguments { hotkey }.encode_into(&mut fixed).unwrap();
    assert_eq!(rest, &[]);
    walk::validate(&metadata, call_ty, &fixed).unwrap();

    let mut swap = [0_u8; swap_coldkey_announced::Arguments::ENCODED_BYTES];
    let rest =
        swap_coldkey_announced::Arguments { new_coldkey: account }.encode_into(&mut swap).unwrap();
    assert_eq!(rest, &[]);
    walk::validate(&metadata, call_ty, &swap).unwrap();

    let dests = [1_u16, 2];
    let weights = [100_u16, 200];
    let len = input::encode_into(
        &set_mechanism_weights_for::Arguments {
            netuid: NetUid { value: 1 },
            mecid: MechId { value: 0 },
            hotkey,
            dests: &dests,
            weights: &weights,
            version_key: 7,
        },
        &mut buffer,
    )
    .unwrap();
    walk::validate(&metadata, call_ty, &buffer[..len]).unwrap();

    let len = input::encode_into(
        &create_safe_pure::Arguments { proxy_type: ProxyType::Staking, delay: 0, index: 0 },
        &mut buffer,
    )
    .unwrap();
    walk::validate(&metadata, call_ty, &buffer[..len]).unwrap();

    let mut alpha_key = [0_u8; alpha_v2::KEY_BYTES];
    let alpha_len = alpha_v2::encode_into(
        &alpha_v2::Key { field_0: hotkey, field_1: account, field_2: NetUid { value: 1 } },
        &mut alpha_key,
    )
    .unwrap();
    assert_eq!(alpha_len, alpha_v2::KEY_BYTES);

    let mut channel_key = [0_u8; channel_revealed_commitments::KEY_BYTES];
    let channel_len = channel_revealed_commitments::encode_into(
        &channel_revealed_commitments::Key {
            field_0: NetUidStorageIndex { value: 1 },
            field_1: account,
            field_2: 0,
        },
        &mut channel_key,
    )
    .unwrap();
    assert_eq!(channel_len, channel_revealed_commitments::KEY_BYTES);

    assert_eq!(check_non_zero_sender::IMPLICIT, &[]);
    assert_eq!(metadata.call_type(b"SubtensorModule", b"set_root_weights"), Ok(None));
    assert!(!support::golden_header_text().contains("set_root_weights"));
}
