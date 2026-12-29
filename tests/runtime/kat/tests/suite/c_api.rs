//! Generated Subtensor C API, type identity, runtime identity, golden consistency, pure-Rust
//! generated interface, and RFC-0078 proof tests.

use core::ptr::NonNull;
use std::collections::BTreeSet;

use bittensor_c::crypto::ecdsa::EcdsaSignature;
use bittensor_c::crypto::ed25519::Ed25519Signature;
use bittensor_c::crypto::sr25519::{Sr25519Keypair, Sr25519Signature, Sr25519SigningEntropy};
use bittensor_c::range::{self, Extent, RangesError};
use bittensor_c::slice::{MutSlice, Slice};
use bittensor_c::status::Status;
use bittensor_crypto::hash;
use bittensor_crypto::sr25519::Keypair;
use bittensor_metadata::proof::generate::{Generator, TransactionParts};
use bittensor_metadata::proof::transaction::Transaction;
use bittensor_metadata::proof::wire::DigestFields;
use bittensor_metadata::value::walk;
use bittensor_node_subtensor::calls::admin_utils::SudoSetTaoFlowCutoff;
use bittensor_node_subtensor::calls::balances::TransferAllowDeath;
use bittensor_node_subtensor::calls::proxy::CreateSafePure;
use bittensor_node_subtensor::calls::subtensor_module::{
    AddStake, AddStakeBurn, ClaimRoot, DisassociateHotkey, SetMechanismWeightsFor, SetWeights,
    SwapColdkeyAnnounced,
};
use bittensor_node_subtensor::calls::system::Remark;
use bittensor_node_subtensor::calls::{RuntimeCall, crowdloan, utility};
use bittensor_node_subtensor::cursor::Cursor;
use bittensor_node_subtensor::error::{DecodeError, EncodeError, SignError};
use bittensor_node_subtensor::extensions::{
    TransactionExtensions, charge_transaction_payment, check_genesis, check_metadata_hash,
    check_mortality, check_non_zero_sender, check_nonce, check_spec_version, check_tx_version,
};
use bittensor_node_subtensor::extrinsic::{self, ExtrinsicPart};
use bittensor_node_subtensor::storage::commitments::ChannelRevealedCommitments;
use bittensor_node_subtensor::storage::drand::HasMigrationRun;
use bittensor_node_subtensor::storage::subtensor_module::{
    Active, AlphaV2, MinerBurned, RootProp, TaoFlowCutoff, ValidatorPermit,
};
use bittensor_node_subtensor::storage::system::{Account, ExtrinsicData};
use bittensor_node_subtensor::types::{
    self, AccountData, AccountId32, AccountInfo, BeaconConfiguration, Digest, DigestItem,
    ExtraFlags, FixedI128, MechId, Mode, MultiAddress, ProxyType, Pulse, SpRuntimeHeader,
    SubstrateFixedU128, TaoBalance,
};
use bittensor_node_subtensor::{apis, constants, runtime};
use bittensor_node_subtensor_c::support::SeqCursor;
use bittensor_node_subtensor_c::types::{
    BtSubtensorAddStakeArgs, BtSubtensorCrowdloanCreateArgs, BtSubtensorOptU32,
    BtSubtensorRuntimeCall, BtSubtensorSetWeightsArgs, BtSubtensorTransactionExtensions,
    BtSubtensorU16Slice, BtSubtensorUtilityBatchArgs,
};
use bittensor_runtime::cursor::{Decoder, ExtrinsicCursor};
use bittensor_runtime::era::{Era, MortalEra};
use bittensor_runtime::message::Payload;
use bittensor_runtime::sign;
use bittensor_runtime_compiler::{admission, header, model, rust};
use bittensor_subtensor::weights::{NetUid, NetUidStorageIndex};
use vectors::metadata_proof;

use crate::support;

/// ABI signature shared by the three generated raw-address extrinsic encoders.
type RawAddressEncode<Signature> = unsafe extern "C" fn(
    Option<NonNull<BtSubtensorTransactionExtensions>>,
    Slice,
    Option<NonNull<Signature>>,
    Option<NonNull<BtSubtensorRuntimeCall>>,
    MutSlice,
    Option<NonNull<usize>>,
) -> Status;

/// ABI signature of the generated sr25519 extrinsic signer.
type Sr25519SignFn = unsafe extern "C" fn(
    Option<NonNull<BtSubtensorTransactionExtensions>>,
    Option<NonNull<BtSubtensorRuntimeCall>>,
    Option<NonNull<Sr25519Keypair>>,
    Option<NonNull<Sr25519SigningEntropy>>,
    MutSlice,
    Option<NonNull<usize>>,
) -> Status;

/// Native input-encoder signature of `StakeInfoRuntimeApi::get_stake_availability_for_coldkeys`.
type StakeAvailabilityEncode =
    fn(&[AccountId32], Option<&[NetUid]>, &mut [u8]) -> Result<usize, EncodeError>;

/// Native input-encoder signature of `SessionKeys::generate_session_keys`.
type SessionKeysEncode = fn(Option<&[u8]>, &mut [u8]) -> Result<usize, EncodeError>;

/// Parses a `u32` `#define NAME VALUEu` constant from C header text.
fn parse_header_u32(header_text: &str, macro_name: &str) -> u32 {
    let prefix = format!("#define {macro_name} ");
    let line = header_text.lines().find(|line| line.starts_with(&prefix)).unwrap();
    let raw = line.strip_prefix(&prefix).unwrap().trim_ascii();
    let trimmed = match raw.strip_prefix("UINT32_C(").and_then(|inner| inner.strip_suffix(')')) {
        Some(inner) => inner,
        None => raw.trim_end_matches('u'),
    };
    trimmed.parse::<u32>().unwrap()
}

/// Parses the 32-byte C string literal `#define NAME "\x.."` (single or backslash-continued)
/// from C header text.
fn parse_header_hash(header_text: &str, macro_name: &str) -> [u8; 32] {
    let prefix = format!("#define {macro_name} ");
    let mut lines = header_text.lines();
    let line = lines.find(|candidate| candidate.starts_with(&prefix)).unwrap();
    let rest = line.strip_prefix(&prefix).unwrap().trim_ascii();
    let literal = if rest == "\\" { lines.next().unwrap().trim_ascii() } else { rest };
    let body = literal.strip_prefix('"').unwrap().strip_suffix('"').unwrap();
    let mut bytes = [0_u8; 32];
    let mut remaining = body;
    for slot in &mut bytes {
        let escaped = remaining.strip_prefix("\\x").unwrap();
        let (hex, tail) = escaped.split_at_checked(2).unwrap();
        *slot = u8::from_str_radix(hex, 16).unwrap();
        remaining = tail;
    }
    assert_eq!(remaining, "");
    bytes
}

/// Collects every declared `bt_subtensor_*` function name from C header text.
fn header_function_names(header_text: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for line in header_text.lines() {
        let trimmed = line.trim_ascii();
        let Some(rest) = trimmed.strip_prefix("bt_subtensor_") else { continue };
        let Some((stem, _)) = rest.split_once('(') else { continue };
        if stem.chars().all(|character| character == '_' || character.is_ascii_alphanumeric()) {
            let _ = names.insert(format!("bt_subtensor_{stem}"));
        }
    }
    names
}

/// Extracts the exact field type string of `field_name` inside `struct_name` in C header text.
fn header_struct_field_type(header_text: &str, struct_name: &str, field_name: &str) -> String {
    let start_marker = format!("struct {struct_name} {{");
    let block = if let Some(start) = header_text.find(&start_marker) {
        let tail = header_text.get(start..).unwrap();
        let end = tail.find("\n}").unwrap();
        tail.get(..end).unwrap()
    } else {
        let end_marker = format!("}} {struct_name};");
        let end = header_text.find(&end_marker).unwrap();
        let prefix_text = header_text.get(..end).unwrap();
        let start = prefix_text.rfind("typedef struct ").unwrap();
        header_text.get(start..end).unwrap()
    };
    let suffix = format!(" {field_name}");
    for statement in block.split(';') {
        let body = statement.rsplit_once('{').map(|(_, after)| after).unwrap_or(statement);
        let normalized = body.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
        if let Some(prefix) = normalized.strip_suffix(&suffix) {
            return String::from(prefix.trim_ascii());
        }
    }
    panic!("field {field_name} not found in {struct_name}");
}

/// Verifies C header deduplication for slices, optionals, `BtSlice`, Ethereum lists, and cursors.
fn assert_header_dedup_types(header_text: &str) {
    let dests_c = header_struct_field_type(header_text, "BtSubtensorSetWeightsArgs", "dests");
    let weights_c = header_struct_field_type(header_text, "BtSubtensorSetWeightsArgs", "weights");
    assert_eq!(dests_c, "BtSubtensorU16Slice");
    assert_eq!(weights_c, "BtSubtensorU16Slice");
    assert_eq!(dests_c, header_struct_field_type(header_text, "BtSubtensorOptU16Slice", "value"));
    assert_eq!(
        header_struct_field_type(
            header_text,
            "BtSubtensorAdminUtilsSudoSetMechanismEmissionSplitArgs",
            "maybe_split",
        ),
        "BtSubtensorOptU16Slice"
    );
    for field in ["uids_list", "values_list", "salts_list"] {
        assert_eq!(
            header_struct_field_type(header_text, "BtSubtensorBatchRevealWeightsArgs", field),
            "BtSubtensorU16SliceSlice"
        );
    }
    let claim_c = header_struct_field_type(header_text, "BtSubtensorClaimRootArgs", "subnets");
    assert_eq!(claim_c, "BtSubtensorNetUidSlice");
    assert_eq!(
        header_struct_field_type(
            header_text,
            "BtSubtensorStakeInfoGetStakeAvailabilityForColdkeysInput",
            "netuids",
        ),
        "BtSubtensorOptNetUidSlice"
    );
    assert_eq!(
        claim_c,
        header_struct_field_type(header_text, "BtSubtensorOptNetUidSlice", "value")
    );
    assert_eq!(header_struct_field_type(header_text, "BtSubtensorOpaqueValue", "value"), "BtSlice");
    assert_eq!(header_struct_field_type(header_text, "BtSubtensorOptBytes", "value"), "BtSlice");
    assert!(
        header_text.contains(
            "bt_subtensor_storage_drand_has_migration_run_encode(\n    const BtSlice *key,"
        )
    );
    let auth_c = header_struct_field_type(
        header_text,
        "BtSubtensorEip7702Transaction",
        "authorization_list",
    );
    assert_eq!(
        auth_c,
        header_struct_field_type(header_text, "BtSubtensorEvmCallArgs", "authorization_list")
    );
    let access_c =
        header_struct_field_type(header_text, "BtSubtensorEip2930Transaction", "access_list");
    assert_eq!(
        access_c,
        header_struct_field_type(header_text, "BtSubtensorEip1559Transaction", "access_list")
    );
    assert_eq!(
        access_c,
        header_struct_field_type(header_text, "BtSubtensorEip7702Transaction", "access_list")
    );
    assert!(header_text.contains(
        "bt_subtensor_storage_active_decode(\n    BtSlice encoded,\n    BtSubtensorBoolCursor *out_value);"
    ));
    assert!(header_text.contains(
        "bt_subtensor_storage_validator_permit_decode(\n    BtSlice encoded,\n    BtSubtensorBoolCursor *out_value);"
    ));
}

/// Encodes explicit and implicit extension bytes using the individual extension modules.
fn encode_individual_extensions() -> (Vec<u8>, Vec<u8>) {
    let mut extension = Vec::new();
    let mut implicit = Vec::new();
    implicit.extend_from_slice(&check_spec_version::IMPLICIT);
    implicit.extend_from_slice(&check_tx_version::IMPLICIT);
    let mut genesis_imp = [0_u8; 32];
    let genesis_len =
        check_genesis::encode_implicit_into(types::H256([0; 32]), &mut genesis_imp).unwrap();
    implicit.extend_from_slice(&genesis_imp[..genesis_len]);

    let mut mortality_val = [0_u8; 2];
    let mut mortality_imp = [0_u8; 32];
    let mortality_vlen = check_mortality::encode_explicit_into(
        Era::Mortal(MortalEra::from_encoded(38)),
        &mut mortality_val,
    )
    .unwrap();
    let mortality_ilen =
        check_mortality::encode_implicit_into(types::H256([0; 32]), &mut mortality_imp).unwrap();
    extension.extend_from_slice(&mortality_val[..mortality_vlen]);
    implicit.extend_from_slice(&mortality_imp[..mortality_ilen]);

    let mut nonce_val = [0_u8; 5];
    let nonce_len = check_nonce::encode_explicit_into(30_765, &mut nonce_val).unwrap();
    extension.extend_from_slice(&nonce_val[..nonce_len]);

    let mut charge_val = [0_u8; 9];
    let charge_len =
        charge_transaction_payment::encode_explicit_into(TaoBalance(0), &mut charge_val).unwrap();
    extension.extend_from_slice(&charge_val[..charge_len]);

    let mut meta_val = [0_u8; 1];
    let mut meta_imp = [0_u8; 33];
    let meta_vlen =
        check_metadata_hash::encode_explicit_into(Mode::Disabled, &mut meta_val).unwrap();
    let meta_ilen = check_metadata_hash::encode_implicit_into(None, &mut meta_imp).unwrap();
    extension.extend_from_slice(&meta_val[..meta_vlen]);
    implicit.extend_from_slice(&meta_imp[..meta_ilen]);
    (extension, implicit)
}

/// Checks spec-499 storage keys and unsplit native struct decoders.
fn assert_release_499_storage_and_unsplit_structs(hotkey: &AccountId32, account: &AccountId32) {
    let mut buffer = [0_u8; 160];
    let alpha_expected = AlphaV2::key_len(*hotkey, *account, NetUid::new(1)).unwrap();
    let alpha_len =
        AlphaV2::encode_key_into(*hotkey, *account, NetUid::new(1), &mut buffer).unwrap();
    assert_eq!(alpha_len, alpha_expected);

    let channel_expected =
        ChannelRevealedCommitments::key_len(NetUidStorageIndex::new(1), *account, 0).unwrap();
    let channel_len = ChannelRevealedCommitments::encode_key_into(
        NetUidStorageIndex::new(1),
        *account,
        0,
        &mut buffer,
    )
    .unwrap();
    assert_eq!(channel_len, channel_expected);

    let block_weights = constants::system::block_weights().unwrap();
    assert!(block_weights.max_block.ref_time > 0);
    let zero_account = Account::decode_value(&[0_u8; 56]).unwrap();
    assert_eq!(
        zero_account,
        AccountInfo {
            nonce: 0,
            consumers: 0,
            providers: 0,
            sufficients: 0,
            data: AccountData {
                free: TaoBalance(0),
                reserved: TaoBalance(0),
                frozen: TaoBalance(0),
                flags: ExtraFlags(0),
            },
        }
    );
}

#[test]
fn documented_add_stake_example_encodes_exact_call_bytes() {
    let mut hotkey = [0_u8; 32];
    for (index, slot) in hotkey.iter_mut().enumerate() {
        *slot = u8::try_from(index).unwrap();
    }
    let arguments = AddStake {
        hotkey: AccountId32(hotkey),
        netuid: NetUid::new(1),
        amount_staked: TaoBalance(1_000_000_000),
    };
    let mut output = [support::UNTOUCHED; AddStake::ENCODED_BYTES];
    assert_eq!(arguments.encode_into(&mut output), Ok(AddStake::ENCODED_BYTES));
    let expected = support::hex_bytes(
        "0702000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f010000ca9a3b00000000",
    );
    assert_eq!(output.as_slice(), expected.as_slice());

    let mut short = [support::UNTOUCHED; AddStake::ENCODED_BYTES - 1];
    assert_eq!(
        arguments.encode_into(&mut short),
        Err(EncodeError::OutputTooSmall { required: AddStake::ENCODED_BYTES })
    );
    assert_eq!(short, [support::UNTOUCHED; AddStake::ENCODED_BYTES - 1]);
}

#[test]
fn generated_runtime_identity_agrees_with_the_c_header() {
    let header_text = support::golden_header_text();
    let spec_version = parse_header_u32(&header_text, "BT_SUBTENSOR_SPEC_VERSION");
    let tx_version = parse_header_u32(&header_text, "BT_SUBTENSOR_TRANSACTION_VERSION");
    let header_hash = parse_header_hash(&header_text, "BT_SUBTENSOR_METADATA_HASH");

    assert_eq!(spec_version, runtime::SPEC_VERSION);
    assert_eq!(tx_version, runtime::TRANSACTION_VERSION);
    assert_eq!(header_hash, runtime::METADATA_HASH);
    assert_eq!(spec_version, bittensor_node_subtensor_c::SPEC_VERSION);
    assert_eq!(tx_version, bittensor_node_subtensor_c::TRANSACTION_VERSION);
    assert_eq!(header_hash, bittensor_node_subtensor_c::METADATA_HASH);
    assert_eq!(runtime::NAME, "node-subtensor");
    let mut computed_hash = [0_u8; 32];
    hash::blake2_256(subtensor_metadata::METADATA, &mut computed_hash);
    assert_eq!(runtime::METADATA_HASH, computed_hash);
}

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
        if !file.path.starts_with("c/src/") {
            continue;
        }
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
    assert_eq!(rendered_exports.len(), 1_888);
    assert_eq!(header_exports, rendered_exports);

    // Pin exact ABI function pointer signatures across representative generated families.
    let _: unsafe extern "C" fn(
        Option<NonNull<BtSubtensorAddStakeArgs>>,
        Option<NonNull<u8>>,
    ) -> Status = bittensor_node_subtensor_c::calls::bt_subtensor_call_add_stake_encode;
    let _: unsafe extern "C" fn(
        Option<NonNull<BtSubtensorSetWeightsArgs>>,
        MutSlice,
        Option<NonNull<usize>>,
    ) -> Status = bittensor_node_subtensor_c::calls::bt_subtensor_call_set_weights_encode;
    let _: unsafe extern "C" fn(
        Option<NonNull<BtSubtensorUtilityBatchArgs>>,
        MutSlice,
        Option<NonNull<usize>>,
    ) -> Status = bittensor_node_subtensor_c::calls::bt_subtensor_call_utility_batch_encode;
    let _: unsafe extern "C" fn(
        Option<NonNull<BtSubtensorCrowdloanCreateArgs>>,
        MutSlice,
        Option<NonNull<usize>>,
    ) -> Status = bittensor_node_subtensor_c::calls::bt_subtensor_call_crowdloan_create_encode;
    let _: unsafe extern "C" fn(
        Slice,
        Option<NonNull<bittensor_node_subtensor_c::support::ExtrinsicCursor>>,
    ) -> Status = bittensor_node_subtensor_c::extrinsic::bt_subtensor_extrinsic_decode;
    let _: unsafe extern "C" fn(
        Option<NonNull<bittensor_node_subtensor_c::support::ExtrinsicCursor>>,
        Option<NonNull<bittensor_c::runtime::walk::ExtrinsicPart>>,
        Option<NonNull<u8>>,
    ) -> Status = bittensor_node_subtensor_c::extrinsic::bt_subtensor_extrinsic_cursor_next;
    let _: RawAddressEncode<Ed25519Signature> =
        bittensor_node_subtensor_c::extrinsic::bt_subtensor_extrinsic_ed25519_raw_address_encode;
    let _: RawAddressEncode<Sr25519Signature> =
        bittensor_node_subtensor_c::extrinsic::bt_subtensor_extrinsic_sr25519_raw_address_encode;
    let _: RawAddressEncode<EcdsaSignature> =
        bittensor_node_subtensor_c::extrinsic::bt_subtensor_extrinsic_ecdsa_raw_address_encode;
    let _: Sr25519SignFn =
        bittensor_node_subtensor_c::extrinsic::bt_subtensor_extrinsic_sr25519_sign;
}

#[test]
fn generated_subtensor_extrinsic_cursor_binds_its_decoder() {
    let mut hotkey = [0_u8; 32];
    for (index, slot) in hotkey.iter_mut().enumerate() {
        *slot = u8::try_from(index).unwrap();
    }
    let arguments = AddStake {
        hotkey: AccountId32(hotkey),
        netuid: NetUid::new(1),
        amount_staked: TaoBalance(1_000_000_000),
    };
    let mut call = [0_u8; AddStake::ENCODED_BYTES];
    assert_eq!(arguments.encode_into(&mut call), Ok(AddStake::ENCODED_BYTES));

    let mut encoded = [0_u8; AddStake::ENCODED_BYTES + 2];
    let bare_len = extrinsic::encode_bare(&RuntimeCall::from(arguments), &mut encoded).unwrap();
    assert_eq!(bare_len, encoded.len());
    assert_eq!(encoded[0], u8::try_from((call.len() + 1) << 2_u32).unwrap());
    assert_eq!(encoded[1], 4);
    assert_eq!(&encoded[2..], call.as_slice());

    assert_eq!(size_of::<bittensor_node_subtensor_c::support::ExtrinsicCursor>(), 48);
    assert_eq!(align_of::<bittensor_node_subtensor_c::support::ExtrinsicCursor>(), 8);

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

    let mut cursor = extrinsic::decode(&encoded).unwrap();
    assert_eq!(cursor.version(), 4);
    assert!(cursor.is_bare());
    assert!(!cursor.is_signed());
    let mut copied = cursor;
    assert_eq!(cursor.next(), Some(Ok(ExtrinsicPart::Call(call.as_slice()))));
    assert_eq!(cursor.next(), None);
    assert_eq!(copied.next(), Some(Ok(ExtrinsicPart::Call(call.as_slice()))));
    assert_eq!(copied.next(), None);

    // Preambles 4 and 5 are accepted; all other versions or signed-without-body forms fail.
    for preamble in [4_u8, 5, 0x44, 0x45, 0x85, 0xC4, 0xC5] {
        encoded[1] = preamble;
        if preamble == 4 || preamble == 5 {
            let mut version_cursor = extrinsic::decode(&encoded).unwrap();
            assert_eq!(version_cursor.version(), preamble);
            assert_eq!(version_cursor.next(), Some(Ok(ExtrinsicPart::Call(call.as_slice()))));
            assert_eq!(version_cursor.next(), None);
        } else {
            assert_eq!(extrinsic::decode(&encoded), Err(DecodeError::UnsupportedExtrinsicVersion));
        }
    }

    // Malformed call body fails on `next` and stops iteration.
    let malformed = [8_u8, 4, 0xFF];
    let mut failing = extrinsic::decode(&malformed).unwrap();
    assert_eq!(failing.next(), Some(Err(DecodeError::Malformed)));
    assert_eq!(failing.next(), None);
}

#[test]
fn generated_subtensor_c_types_match_the_header_layouts() {
    let mut workspace = Vec::new();
    let metadata = support::open_subtensor(&mut workspace);
    let derived = model::derive(&metadata).unwrap();
    let target = header::lower(&derived).unwrap();
    let rendered = support::render_header(&target);
    assert_eq!(rendered, support::golden_header_text());

    assert_eq!(size_of::<BtSubtensorAddStakeArgs>(), 48);
    assert_eq!(align_of::<BtSubtensorAddStakeArgs>(), 8);
    assert_eq!(
        size_of::<BtSubtensorSetWeightsArgs>(),
        if cfg!(target_pointer_width = "64") { 48 } else { 32 }
    );
    assert_eq!(align_of::<BtSubtensorSetWeightsArgs>(), 8);
    assert_eq!(size_of::<SeqCursor>(), 40);
    assert_eq!(align_of::<SeqCursor>(), 8);
    assert_eq!(size_of::<bittensor_node_subtensor_c::support::ExtrinsicCursor>(), 48);
    assert_eq!(align_of::<bittensor_node_subtensor_c::support::ExtrinsicCursor>(), 8);
    assert_eq!(size_of::<BtSubtensorU16Slice>(), 2 * size_of::<usize>());
    assert_eq!(size_of::<BtSubtensorOptU32>(), 2 * size_of::<u32>());
}

#[test]
fn generated_c_and_rust_types_deduplicate_slices_cursors_and_builtins() {
    let header_text = support::golden_header_text();
    assert_header_dedup_types(&header_text);

    // Native byte sequences share `&[u8]` across `pallet_drand` and `System::ExtrinsicData`.
    let pulse = Pulse { round: 0, randomness: &[], signature: &[] };
    let config = BeaconConfiguration {
        public_key: &[],
        period: 0,
        genesis_time: 0,
        hash: &[],
        group_hash: &[],
        scheme_id: &[],
        metadata: types::Metadata { beacon_id: &[] },
    };
    let _: [&[u8]; 5] = [
        pulse.randomness,
        config.hash,
        config.group_hash,
        config.scheme_id,
        config.metadata.beacon_id,
    ];
    let extrinsic_data: fn(&[u8]) -> Result<&[u8], DecodeError> = ExtrinsicData::decode_value;
    let claim = ClaimRoot { subnets: &[] };
    let _: &[NetUid] = claim.subnets;
    let avail_input: StakeAvailabilityEncode =
        apis::stake_info_runtime_api::GetStakeAvailabilityForColdkeys::encode_input_into;
    let drand_key: fn(&[u8], &mut [u8]) -> Result<usize, EncodeError> =
        HasMigrationRun::encode_key_into;
    let session_seed: SessionKeysEncode =
        apis::session_keys::GenerateSessionKeys::encode_input_into;
    let active_fn: fn(&[u8]) -> Result<Cursor<'_, bool>, DecodeError> = Active::decode_value;
    let permit_fn: fn(&[u8]) -> Result<Cursor<'_, bool>, DecodeError> =
        ValidatorPermit::decode_value;
    let _ = (extrinsic_data, avail_input, drand_key, session_seed, active_fn, permit_fn);
}

#[test]
fn generated_equal_scale_info_aliases_share_native_types() {
    let bits = [0_u8, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
    let signed_bits = i128::from_le_bytes(bits);
    let unsigned_bits = u128::from_le_bytes(bits);
    let arguments = SudoSetTaoFlowCutoff { flow_cutoff: FixedI128 { bits: signed_bits } };
    let mut encoded = [0_u8; SudoSetTaoFlowCutoff::ENCODED_BYTES];
    assert_eq!(arguments.encode_into(&mut encoded), Ok(SudoSetTaoFlowCutoff::ENCODED_BYTES));
    let mut expected = [0_u8; 18];
    expected[0] = 19;
    expected[1] = 81;
    support::write_slice(&mut expected[2..], &bits);
    assert_eq!(encoded, expected);

    assert_eq!(TaoFlowCutoff::decode_value(&bits), Ok(FixedI128 { bits: signed_bits }));
    assert_eq!(RootProp::decode_value(&bits), Ok(SubstrateFixedU128 { bits: unsigned_bits }));
    assert_eq!(MinerBurned::decode_value(&bits), Ok(SubstrateFixedU128 { bits: unsigned_bits }));

    assert_eq!(TaoFlowCutoff::decode_value(&bits[..15]), Err(DecodeError::Malformed));
    let mut trailing = [0_u8; 17];
    support::write_slice(&mut trailing[..16], &bits);
    assert_eq!(RootProp::decode_value(&trailing), Err(DecodeError::TrailingBytes));
}

/// Asserts that the generated static cursor and metadata cursor yield identical signed parts.
fn assert_signed_cursors_agree(
    metadata: &bittensor_metadata::decode::open::Metadata<'_>,
    signed: &[u8],
) {
    let exact = extrinsic::decode(signed).unwrap();
    let mut base = ExtrinsicCursor::open(Decoder::Metadata(metadata), signed).unwrap();
    let mut count = 0_usize;
    for part in exact {
        let base_part = base.next(Decoder::Metadata(metadata), signed).unwrap().unwrap();
        let bytes = match part.unwrap() {
            ExtrinsicPart::Address(slice)
            | ExtrinsicPart::Signature(slice)
            | ExtrinsicPart::Extension { encoded: slice, identifier: _ }
            | ExtrinsicPart::Call(slice) => slice,
        };
        assert_eq!(bytes, base_part.encoded);
        count += 1;
    }
    assert!(base.next(Decoder::Metadata(metadata), signed).unwrap().is_none());
    assert_eq!(count, 16);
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
    let arguments = AddStake {
        hotkey: AccountId32(hotkey),
        netuid: NetUid::new(1),
        amount_staked: TaoBalance(1_000_000_000),
    };
    let mut call_bytes = [0_u8; AddStake::ENCODED_BYTES];
    assert_eq!(arguments.encode_into(&mut call_bytes), Ok(AddStake::ENCODED_BYTES));

    let tx_extensions = TransactionExtensions {
        check_genesis: types::H256([0; 32]),
        check_mortality: Era::Mortal(MortalEra::from_encoded(38)),
        check_mortality_implicit: types::H256([0; 32]),
        check_nonce: 30_765,
        charge_transaction_payment: TaoBalance(0),
        check_metadata_hash_mode: Mode::Disabled,
        check_metadata_hash: None,
    };
    let (extension, implicit) = encode_individual_extensions();
    assert_eq!(extension, [0x26, 0x00, 0xB6, 0xE0, 0x01, 0x00, 0x00, 0x00]);
    let mut expected_implicit = [0_u8; 73];
    support::write_slice(
        &mut expected_implicit[..8],
        &[0xF3, 0x01, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00],
    );
    assert_eq!(implicit.as_slice(), expected_implicit.as_slice());

    let mut agg_ext = [0_u8; 16];
    let agg_ext_len = tx_extensions.encode_explicit_into(&mut agg_ext).unwrap();
    assert_eq!(&agg_ext[..agg_ext_len], extension.as_slice());
    let mut agg_imp = [0_u8; 80];
    let agg_imp_len = tx_extensions.encode_implicit_into(&mut agg_imp).unwrap();
    assert_eq!(&agg_imp[..agg_imp_len], implicit.as_slice());

    let runtime_call = RuntimeCall::from(arguments);
    let mut pure_signed = [support::UNTOUCHED; 192];
    let written = extrinsic::sign_sr25519(
        &tx_extensions,
        &runtime_call,
        &keypair,
        &entropy,
        &mut pure_signed,
    )
    .unwrap();
    let payload = Payload { call: &call_bytes, extension: &extension, implicit: &implicit };
    let mut meta_signed = [support::UNTOUCHED; 192];
    let meta_written =
        sign::sr25519(&metadata, &payload, &keypair, &entropy, &mut meta_signed).unwrap();
    assert_eq!(written, meta_written);
    assert_eq!(&pure_signed[..written], &meta_signed[..meta_written]);

    let mut short = [support::UNTOUCHED; 192];
    let short_result = extrinsic::sign_sr25519(
        &tx_extensions,
        &runtime_call,
        &keypair,
        &entropy,
        &mut short[..written - 1],
    );
    assert_eq!(
        short_result,
        Err(SignError::Encode(EncodeError::OutputTooSmall { required: written }))
    );
    assert_eq!(short, [support::UNTOUCHED; 192]);
    assert_signed_cursors_agree(&metadata, &pure_signed[..written]);
}

#[test]
fn two_door_actual_runtime_call_in_utility_batch_preserves_full_bytes() {
    let mut workspace = Vec::new();
    let metadata = support::open_subtensor(&mut workspace);

    assert_eq!(utility::Batch::PALLET_INDEX, 11);
    assert_eq!(utility::Batch::CALL_INDEX, 0);

    let dests = [11_u16, 12];
    let weights_slice = [21_u16];
    let direct = SetWeights {
        netuid: NetUid::new(3),
        dests: &dests,
        weights: &weights_slice,
        version_key: 7,
    };
    let mut inner = [support::UNTOUCHED; 32];
    let inner_len = direct.encode_into(&mut inner).unwrap();
    assert_eq!(
        &inner[..inner_len],
        &[7, 0, 3, 0, 8, 11, 0, 12, 0, 4, 21, 0, 7, 0, 0, 0, 0, 0, 0, 0]
    );
    let mut short = [support::UNTOUCHED; 32];
    assert_eq!(
        direct.encode_into(&mut short[..inner_len - 1]),
        Err(EncodeError::OutputTooSmall { required: inner_len })
    );
    assert_eq!(short, [support::UNTOUCHED; 32]);

    // Encode `Utility::Batch([SetWeights])` directly through the pure-Rust generated API.
    let nested_calls = [RuntimeCall::from(direct)];
    let batch = utility::Batch { calls: &nested_calls };
    let mut batch_buf = [support::UNTOUCHED; 32];
    let batch_len = batch.encode_into(&mut batch_buf).unwrap();
    let batch_call = &batch_buf[..batch_len];
    assert_eq!(
        batch_call,
        &[11, 0, 4, 7, 0, 3, 0, 8, 11, 0, 12, 0, 4, 21, 0, 7, 0, 0, 0, 0, 0, 0, 0]
    );
    let mut short_batch = [support::UNTOUCHED; 32];
    assert_eq!(
        batch.encode_into(&mut short_batch[..batch_len - 1]),
        Err(EncodeError::OutputTooSmall { required: batch_len })
    );
    assert_eq!(short_batch, [support::UNTOUCHED; 32]);
    walk::validate(&metadata, metadata.call_ty(), batch_call).unwrap();

    let mut ext_buf = [support::UNTOUCHED; 64];
    let ext_len = extrinsic::encode_bare(&RuntimeCall::from(batch), &mut ext_buf).unwrap();
    let mut cursor = extrinsic::decode(&ext_buf[..ext_len]).unwrap();
    assert_eq!(cursor.next(), Some(Ok(ExtrinsicPart::Call(batch_call))));
    assert_eq!(cursor.next(), None);
}

#[test]
fn two_door_crowdloan_recursive_option_preserves_full_bytes() {
    let mut workspace = Vec::new();
    let metadata = support::open_subtensor(&mut workspace);
    let call_ref = metadata.call_by_name(b"Crowdloan", b"create").unwrap().unwrap();
    assert_eq!(call_ref.pallet_index, 27);
    assert_eq!(call_ref.call.index, 0);
    assert_eq!(crowdloan::Create::PALLET_INDEX, 27);
    assert_eq!(crowdloan::Create::CALL_INDEX, 0);

    let remark_args = Remark { remark: &[0xAA, 0xBB, 0xCC] };
    let mut remark_out = [support::UNTOUCHED; 16];
    let remark_len = remark_args.encode_into(&mut remark_out).unwrap();
    assert_eq!(&remark_out[..remark_len], &[0, 0, 12, 0xAA, 0xBB, 0xCC]);
    let mut short = [support::UNTOUCHED; 16];
    assert_eq!(
        remark_args.encode_into(&mut short[..remark_len - 1]),
        Err(EncodeError::OutputTooSmall { required: remark_len })
    );
    assert_eq!(short, [support::UNTOUCHED; 16]);

    let inner_call = RuntimeCall::from(remark_args);
    let absent: &[u8] = &[27, 0, 4, 8, 12, 16, 0, 0];
    let present: &[u8] = &[27, 0, 4, 8, 12, 16, 1, 0, 0, 12, 0xAA, 0xBB, 0xCC, 0];
    let outer_call = metadata.call_ty();
    for (maybe_call, expected) in [(None, absent), (Some(&inner_call), present)] {
        let create = crowdloan::Create {
            deposit: TaoBalance(1),
            min_contribution: TaoBalance(2),
            cap: TaoBalance(3),
            end: 4,
            call: maybe_call,
            target_address: None,
        };
        let mut output = [support::UNTOUCHED; 24];
        let written = create.encode_into(&mut output).unwrap();
        assert_eq!(&output[..written], expected);
        assert!(output[written..].iter().all(|&byte| byte == support::UNTOUCHED));
        let mut too_small = [support::UNTOUCHED; 24];
        assert_eq!(
            create.encode_into(&mut too_small[..written - 1]),
            Err(EncodeError::OutputTooSmall { required: written })
        );
        assert_eq!(too_small, [support::UNTOUCHED; 24]);

        walk::validate(&metadata, outer_call, expected).unwrap();
        let mut ext_buf = [support::UNTOUCHED; 32];
        let ext_len = extrinsic::encode_bare(&RuntimeCall::from(create), &mut ext_buf).unwrap();
        let mut cursor = extrinsic::decode(&ext_buf[..ext_len]).unwrap();
        assert_eq!(cursor.next(), Some(Ok(ExtrinsicPart::Call(expected))));
        assert_eq!(cursor.next(), None);
    }
}

#[test]
fn generated_multi_address_unit_index_encodes_and_decodes() {
    let arguments = TransferAllowDeath { dest: MultiAddress::Index, value: TaoBalance(0) };
    let expected = [5_u8, 0, 1, 0];
    for capacity in 0..=expected.len() {
        let mut output = [support::UNTOUCHED; 8];
        if capacity < expected.len() {
            assert_eq!(
                arguments.encode_into(&mut output[..capacity]),
                Err(EncodeError::OutputTooSmall { required: expected.len() })
            );
            assert_eq!(output, [support::UNTOUCHED; 8]);
        } else {
            let written = arguments.encode_into(&mut output[..capacity]).unwrap();
            assert_eq!(written, expected.len());
            assert_eq!(&output[..written], &expected);
            assert_eq!(&output[written..], &[support::UNTOUCHED; 4]);
        }
    }

    let encoded = [20_u8, 4, 5, 0, 1, 0];
    let mut cursor = extrinsic::decode(&encoded).unwrap();
    assert_eq!(cursor.next(), Some(Ok(ExtrinsicPart::Call(&expected))));
    assert_eq!(cursor.next(), None);

    let trailing = [24_u8, 4, 5, 0, 1, 0, 0];
    let mut trailing_cursor = extrinsic::decode(&trailing).unwrap();
    assert_eq!(trailing_cursor.next(), Some(Err(DecodeError::TrailingBytes)));
}

#[test]
fn generated_compact_scalar_inputs_agree_across_c_and_native() {
    let empty_logs: &[DigestItem<'_>] = &[];
    let header_input = SpRuntimeHeader {
        parent_hash: types::H256([0; 32]),
        number: 16_384_u32,
        state_root: types::H256([0; 32]),
        extrinsics_root: types::H256([0; 32]),
        digest: Digest { logs: empty_logs },
    };
    let mut expected = [0_u8; 101];
    expected[32] = 2;
    expected[34] = 1;

    let mut output = [support::UNTOUCHED; 105];
    let written =
        apis::core::InitializeBlock::encode_input_into(header_input, &mut output).unwrap();
    assert_eq!(written, 101);
    assert_eq!(&output[..written], &expected);
    assert_eq!(&output[written..], &[support::UNTOUCHED; 4]);

    let mut short = [support::UNTOUCHED; 105];
    assert_eq!(
        apis::core::InitializeBlock::encode_input_into(header_input, &mut short[..100]),
        Err(EncodeError::OutputTooSmall { required: 101 })
    );
    assert_eq!(short, [support::UNTOUCHED; 105]);

    // C header declares the pathless compact block number as `uint32_t`.
    let field_type = header_struct_field_type(
        &support::golden_header_text(),
        "BtSubtensorSpRuntimeHeader",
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
    let account = AccountId32([0x11; 32]);
    let hotkey = AccountId32([0x22; 32]);

    let mut buffer = [0_u8; 160];
    let burn_len = AddStakeBurn {
        hotkey,
        netuid: NetUid::new(1),
        amount: TaoBalance(1_000_000_000),
        limit: Some(TaoBalance(500_000_000)),
    }
    .encode_into(&mut buffer)
    .unwrap();
    walk::validate(&metadata, call_ty, &buffer[..burn_len]).unwrap();

    let mut fixed = [0_u8; DisassociateHotkey::ENCODED_BYTES];
    assert_eq!(
        DisassociateHotkey { hotkey }.encode_into(&mut fixed),
        Ok(DisassociateHotkey::ENCODED_BYTES)
    );
    walk::validate(&metadata, call_ty, &fixed).unwrap();

    let mut swap = [0_u8; SwapColdkeyAnnounced::ENCODED_BYTES];
    assert_eq!(
        SwapColdkeyAnnounced { new_coldkey: account }.encode_into(&mut swap),
        Ok(SwapColdkeyAnnounced::ENCODED_BYTES)
    );
    walk::validate(&metadata, call_ty, &swap).unwrap();

    let dests = [1_u16, 2];
    let weights_slice = [100_u16, 200];
    let weights_len = SetMechanismWeightsFor {
        netuid: NetUid::new(1),
        mecid: MechId(0),
        hotkey,
        dests: &dests,
        weights: &weights_slice,
        version_key: 7,
    }
    .encode_into(&mut buffer)
    .unwrap();
    walk::validate(&metadata, call_ty, &buffer[..weights_len]).unwrap();

    let proxy_len = CreateSafePure { proxy_type: ProxyType::Staking, delay: 0, index: 0 }
        .encode_into(&mut buffer)
        .unwrap();
    walk::validate(&metadata, call_ty, &buffer[..proxy_len]).unwrap();

    assert_release_499_storage_and_unsplit_structs(&hotkey, &account);

    let mut empty_imp = [support::UNTOUCHED; 4];
    assert_eq!(check_non_zero_sender::encode_implicit_into(&mut empty_imp), Ok(0));
    assert_eq!(empty_imp, [support::UNTOUCHED; 4]);
    assert_eq!(metadata.call_type(b"SubtensorModule", b"set_root_weights"), Ok(None));
    assert!(!support::golden_header_text().contains("set_root_weights"));
}
