//! Complete catalog of the 63 benchmark cases and fixture orchestration.

pub(crate) mod crypto;
pub(crate) mod generated;
pub(crate) mod metadata;
pub(crate) mod retained;
pub(crate) mod rpc;
pub(crate) mod scale;
pub(crate) mod shield;
pub(crate) mod timelock;
pub(crate) mod weights;

use core::num::NonZero;

use bittensor_metadata::cursor::Node;
use bittensor_metadata::decode::census;
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::encoder::cursor::EncoderCursor;
use bittensor_shield::ciphertext;
use bittensor_timelock::ibe;
use bittensor_weights::{Uid, Weight};

use crate::cases::crypto::CryptoFixture;
use crate::cases::generated::GeneratedBench;
use crate::cases::metadata::MetadataBench;
use crate::cases::retained::RetainedBench;
use crate::cases::rpc::RpcFixture;
use crate::cases::scale::ScaleFixture;
use crate::cases::shield::ShieldFixture;
use crate::cases::timelock::TimelockFixture;
use crate::cases::weights::WeightsFixture;
use crate::error::BenchError;
use crate::measure::{self, CaseMeta, Clock, Comparison, Measurement};

/// Comparison identity for `workflow.metadata.workspace_size_finney_v16`.
const CMP_WORKSPACE_SIZE: &[Comparison] = &[Comparison {
    group: "runtime",
    case: "workspace_size",
    implementation: None,
    input_bytes: Some(subtensor_metadata::METADATA.len()),
    operations: 0,
    aggregate: false,
}];
/// Comparison identity for `workflow.metadata.init_finney_v16_known_workspace`.
const CMP_INIT_WORKSPACE: &[Comparison] = &[Comparison {
    group: "runtime",
    case: "init_known_workspace",
    implementation: None,
    input_bytes: Some(subtensor_metadata::METADATA.len()),
    operations: 0,
    aggregate: false,
}];
/// Comparison identity for `workflow.metadata.open_finney_v16`.
const CMP_OPEN_METADATA: &[Comparison] = &[Comparison {
    group: "runtime",
    case: "open_metadata",
    implementation: None,
    input_bytes: Some(subtensor_metadata::METADATA.len()),
    operations: 0,
    aggregate: false,
}];
/// Comparison identity for `workflow.subtensor.add_stake_call`.
const CMP_ADD_STAKE_DYNAMIC: &[Comparison] = &[Comparison::new("calls", "add_stake_dynamic")];
/// Comparison identity for `workflow.subtensor.add_stake_call_generated_1000`.
const CMP_ADD_STAKE_1000: &[Comparison] = &[Comparison {
    group: "calls",
    case: "add_stake_1000",
    implementation: None,
    input_bytes: None,
    operations: 1_000,
    aggregate: true,
}];
/// Comparison identity for `workflow.subtensor.set_weights_call_generated`.
const CMP_SET_WEIGHTS: &[Comparison] = &[Comparison::new("calls", "set_weights")];
/// Comparison identity for `workflow.subtensor.add_stake_sign`.
const CMP_ADD_STAKE_SIGNED: &[Comparison] = &[Comparison {
    group: "extrinsics",
    case: "add_stake_signed",
    implementation: None,
    input_bytes: Some(44),
    operations: 0,
    aggregate: false,
}];
/// Comparison identity for `workflow.subtensor.add_stake_sign_any_runtime`.
const CMP_ADD_STAKE_SIGNED_DYNAMIC: &[Comparison] =
    &[Comparison::new("extrinsics", "add_stake_signed_dynamic")];
/// Comparison identity for `workflow.storage.read_and_verify`.
const CMP_READ_VERIFY: &[Comparison] = &[Comparison::new("storage", "read_and_verify_proof")];
/// Comparison identities for `workflow.storage.system_account_100`.
const CMP_SYS_ACCOUNT_100: &[Comparison] = &[
    Comparison {
        group: "storage",
        case: "system_account_dynamic_100",
        implementation: None,
        input_bytes: Some(metadata::SYSTEM_ACCOUNT_BASE.len() * 100),
        operations: 100,
        aggregate: true,
    },
    Comparison {
        group: "storage_dynamic_raw",
        case: "system_account_100",
        implementation: None,
        input_bytes: Some(metadata::SYSTEM_ACCOUNT_BASE.len() * 100),
        operations: 100,
        aggregate: true,
    },
];
/// Comparison identities for `workflow.storage.system_account_1000`.
const CMP_SYS_ACCOUNT_1000: &[Comparison] = &[
    Comparison {
        group: "storage",
        case: "system_account_dynamic_1000",
        implementation: None,
        input_bytes: Some(metadata::SYSTEM_ACCOUNT_BASE.len() * 1_000),
        operations: 1_000,
        aggregate: true,
    },
    Comparison {
        group: "storage_dynamic_raw",
        case: "system_account_1000",
        implementation: None,
        input_bytes: Some(metadata::SYSTEM_ACCOUNT_BASE.len() * 1_000),
        operations: 1_000,
        aggregate: true,
    },
];
/// Comparison identity for `workflow.storage.system_account_same_task_100`.
const CMP_SYS_SAME_TASK_100: &[Comparison] = &[Comparison {
    group: "storage_dynamic_same_task",
    case: "system_account_100",
    implementation: None,
    input_bytes: Some(metadata::SYSTEM_ACCOUNT_BASE.len() * 100),
    operations: 100,
    aggregate: true,
}];
/// Comparison identity for `workflow.storage.system_account_same_task_1000`.
const CMP_SYS_SAME_TASK_1000: &[Comparison] = &[Comparison {
    group: "storage_dynamic_same_task",
    case: "system_account_1000",
    implementation: None,
    input_bytes: Some(metadata::SYSTEM_ACCOUNT_BASE.len() * 1_000),
    operations: 1_000,
    aggregate: true,
}];
/// Comparison identity for `workflow.storage.system_account_control_100`.
const CMP_SYS_CONTROL_100: &[Comparison] = &[Comparison {
    group: "storage_dynamic_control",
    case: "system_account_100",
    implementation: None,
    input_bytes: Some(metadata::SYSTEM_ACCOUNT_BASE.len() * 100),
    operations: 100,
    aggregate: true,
}];
/// Comparison identity for `workflow.storage.system_account_control_1000`.
const CMP_SYS_CONTROL_1000: &[Comparison] = &[Comparison {
    group: "storage_dynamic_control",
    case: "system_account_1000",
    implementation: None,
    input_bytes: Some(metadata::SYSTEM_ACCOUNT_BASE.len() * 1_000),
    operations: 1_000,
    aggregate: true,
}];
/// Comparison identity for `workflow.storage.system_account_generated_100`.
const CMP_SYS_GENERATED_100: &[Comparison] = &[Comparison {
    group: "storage",
    case: "system_account_100",
    implementation: None,
    input_bytes: Some(metadata::SYSTEM_ACCOUNT_BASE.len() * 100),
    operations: 100,
    aggregate: true,
}];
/// Comparison identity for `workflow.storage.system_account_generated_1000`.
const CMP_SYS_GENERATED_1000: &[Comparison] = &[Comparison {
    group: "storage",
    case: "system_account_1000",
    implementation: None,
    input_bytes: Some(metadata::SYSTEM_ACCOUNT_BASE.len() * 1_000),
    operations: 1_000,
    aggregate: true,
}];
/// Comparison identity for `workflow.storage.system_account_key_generated_1000`.
const CMP_SYS_KEY_1000: &[Comparison] = &[Comparison {
    group: "storage_key",
    case: "system_account_1000",
    implementation: None,
    input_bytes: None,
    operations: 1_000,
    aggregate: true,
}];
/// Comparison identity for `workflow.storage.active_view_generated_1000`.
const CMP_ACTIVE_1000: &[Comparison] = &[Comparison {
    group: "storage",
    case: "active_1000",
    implementation: None,
    input_bytes: Some(generated::ACTIVE_ENCODED.len() * generated::BATCH_1000),
    operations: 1_000,
    aggregate: true,
}];
/// Comparison identity for `workflow.event.balances_view_generated_1000`.
const CMP_BALANCES_1000: &[Comparison] = &[Comparison {
    group: "event",
    case: "balances_1000",
    implementation: None,
    input_bytes: Some(generated::BALANCES_EVENT_BYTES * generated::BATCH_1000),
    operations: 1_000,
    aggregate: true,
}];
/// Comparison identity for `workflow.event.balances_c_in_unit_generated_1000`.
const CMP_BALANCES_1000_C: &[Comparison] = &[Comparison {
    group: "event",
    case: "balances_1000_c",
    implementation: Some("C in-unit"),
    input_bytes: Some(generated::BALANCES_EVENT_BYTES * generated::BATCH_1000),
    operations: 1_000,
    aggregate: true,
}];
/// Comparison identity for `workflow.runtime_api.account_nonce_generated_1000`.
const CMP_ACCOUNT_NONCE_1000: &[Comparison] = &[Comparison {
    group: "runtime_api",
    case: "account_nonce_1000",
    implementation: None,
    input_bytes: Some((32 + 4) * generated::BATCH_1000),
    operations: 1_000,
    aggregate: true,
}];
/// Comparison identity for `workflow.weights.timelock_788`.
const CMP_TIMELOCK_788: &[Comparison] = &[Comparison {
    group: "timelock",
    case: "weights_788",
    implementation: None,
    input_bytes: Some(timelock::PAYLOAD_LEN_788),
    operations: 0,
    aggregate: false,
}];
/// Comparison identity for `workflow.shield.signed_extrinsic`.
const CMP_SHIELD_EXTRINSIC: &[Comparison] = &[Comparison::new("shield", "signed_extrinsic")];
/// Comparison identity for `workflow.evm.eip1559_sign`.
const CMP_EVM_EIP1559: &[Comparison] = &[Comparison::new("evm", "eip1559_signed")];
/// Comparison identity for `crypto.sr25519.keypair_from_mini_secret`.
const CMP_SR25519_KEYPAIR: &[Comparison] = &[Comparison {
    group: "crypto",
    case: "sr25519_keypair",
    implementation: None,
    input_bytes: Some(32),
    operations: 0,
    aggregate: false,
}];
/// Comparison identity for `crypto.sr25519.derive_hard`.
const CMP_SR25519_HARD: &[Comparison] = &[Comparison {
    group: "crypto",
    case: "sr25519_derive_hard",
    implementation: None,
    input_bytes: Some(32),
    operations: 0,
    aggregate: false,
}];
/// Comparison identity for `crypto.sr25519.derive_soft`.
const CMP_SR25519_SOFT: &[Comparison] = &[Comparison {
    group: "crypto",
    case: "sr25519_derive_soft",
    implementation: None,
    input_bytes: Some(32),
    operations: 0,
    aggregate: false,
}];
/// Comparison identity for `crypto.sr25519.sign`.
const CMP_SR25519_SIGN: &[Comparison] = &[Comparison {
    group: "crypto",
    case: "sr25519_sign",
    implementation: None,
    input_bytes: Some(32),
    operations: 0,
    aggregate: false,
}];
/// Comparison identity for `crypto.sr25519.verify`.
const CMP_SR25519_VERIFY: &[Comparison] = &[Comparison {
    group: "crypto",
    case: "sr25519_verify",
    implementation: None,
    input_bytes: Some(32),
    operations: 0,
    aggregate: false,
}];
/// Comparison identity for `runtime.call.push_encoded_c_in_unit`.
const CMP_PUSH_ENCODED: &[Comparison] = &[Comparison::new("metadata", "push_encoded")];
/// Comparison identity for `scale.vec_u32_64_roundtrip_rust`.
const CMP_SCALE_64: &[Comparison] = &[Comparison {
    group: "scale",
    case: "vec_u32_64_roundtrip",
    implementation: Some("Rust"),
    input_bytes: Some(258),
    operations: 0,
    aggregate: false,
}];
/// Comparison identity for `scale.vec_u32_1024_roundtrip_rust`.
const CMP_SCALE_1024: &[Comparison] = &[Comparison {
    group: "scale",
    case: "vec_u32_1024_roundtrip",
    implementation: Some("Rust"),
    input_bytes: Some(4_098),
    operations: 0,
    aggregate: false,
}];
/// Comparison identity for `scale.vec_u32_16384_roundtrip_rust`.
const CMP_SCALE_16384: &[Comparison] = &[Comparison {
    group: "scale",
    case: "vec_u32_16384_roundtrip",
    implementation: Some("Rust"),
    input_bytes: Some(65_539),
    operations: 0,
    aggregate: false,
}];

/// Closed enumeration of all 63 benchmark cases, in canonical order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CaseId {
    /// Case `timelock.decrypt_fullident_32`.
    TimelockDecryptFullident32,
    /// Case `subtensor.weights.derive.small`.
    SubtensorWeightsDeriveSmall,
    /// Case `subtensor.weights.derive.high_uid`.
    SubtensorWeightsDeriveHighUid,
    /// Case `subtensor.weights.derive.full_domain`.
    SubtensorWeightsDeriveFullDomain,
    /// Case `subtensor.signing_transaction.ed25519`.
    SubtensorSigningTransactionEd25519,
    /// Case `shield.transaction.ed25519`.
    ShieldTransactionEd25519,
    /// Case `subtensor.versioned_order.ed25519`.
    SubtensorVersionedOrderEd25519,
    /// Case `workflow.metadata.workspace_size_finney_v16`.
    WorkflowMetadataWorkspaceSize,
    /// Case `workflow.metadata.init_finney_v16_known_workspace`.
    WorkflowMetadataInitKnownWorkspace,
    /// Case `workflow.metadata.open_finney_v16`.
    WorkflowMetadataOpen,
    /// Case `workflow.subtensor.add_stake_call`.
    WorkflowSubtensorAddStakeCall,
    /// Case `workflow.subtensor.add_stake_call_generated_1000`.
    WorkflowSubtensorAddStakeCallGenerated1000,
    /// Case `workflow.subtensor.set_weights_call_generated`.
    WorkflowSubtensorSetWeightsCallGenerated,
    /// Case `workflow.subtensor.add_stake_sign`.
    WorkflowSubtensorAddStakeSign,
    /// Case `workflow.subtensor.add_stake_sign_any_runtime`.
    WorkflowSubtensorAddStakeSignAnyRuntime,
    /// Case `workflow.subtensor.add_stake_extrinsic_generated`.
    WorkflowSubtensorAddStakeExtrinsicGenerated,
    /// Case `workflow.storage.read_and_verify`.
    WorkflowStorageReadAndVerify,
    /// Case `workflow.storage.system_account_100`.
    WorkflowStorageSystemAccount100,
    /// Case `workflow.storage.system_account_1000`.
    WorkflowStorageSystemAccount1000,
    /// Case `workflow.storage.system_account_same_task_100`.
    WorkflowStorageSystemAccountSameTask100,
    /// Case `workflow.storage.system_account_same_task_1000`.
    WorkflowStorageSystemAccountSameTask1000,
    /// Case `workflow.storage.system_account_control_100`.
    WorkflowStorageSystemAccountControl100,
    /// Case `workflow.storage.system_account_control_1000`.
    WorkflowStorageSystemAccountControl1000,
    /// Case `workflow.storage.system_account_generated_100`.
    WorkflowStorageSystemAccountGenerated100,
    /// Case `workflow.storage.system_account_generated_1000`.
    WorkflowStorageSystemAccountGenerated1000,
    /// Case `workflow.storage.system_account_key_c`.
    WorkflowStorageSystemAccountKeyC,
    /// Case `workflow.storage.system_account_key_generated_1000`.
    WorkflowStorageSystemAccountKeyGenerated1000,
    /// Case `workflow.storage.active_view_generated_1000`.
    WorkflowStorageActiveViewGenerated1000,
    /// Case `workflow.event.balances_view_generated_1000`.
    WorkflowEventBalancesViewGenerated1000,
    /// Case `workflow.event.balances_c_in_unit_generated_1000`.
    WorkflowEventBalancesCInUnitGenerated1000,
    /// Case `workflow.runtime_api.account_nonce_generated_1000`.
    WorkflowRuntimeApiAccountNonceGenerated1000,
    /// Case `workflow.weights.timelock_788`.
    WorkflowWeightsTimelock788,
    /// Case `workflow.shield.signed_extrinsic`.
    WorkflowShieldSignedExtrinsic,
    /// Case `workflow.evm.eip1559_sign`.
    WorkflowEvmEip1559Sign,
    /// Case `crypto.ed25519.sign`.
    CryptoEd25519Sign,
    /// Case `crypto.sr25519.keypair_from_mini_secret`.
    CryptoSr25519Keypair,
    /// Case `crypto.sr25519.derive_hard`.
    CryptoSr25519DeriveHard,
    /// Case `crypto.sr25519.derive_soft`.
    CryptoSr25519DeriveSoft,
    /// Case `crypto.sr25519.sign`.
    CryptoSr25519Sign,
    /// Case `crypto.sr25519.verify`.
    CryptoSr25519Verify,
    /// Case `crypto.bip39.entropy_to_mnemonic`.
    CryptoBip39Encode,
    /// Case `crypto.bip39.mnemonic_to_mini_secret`.
    CryptoBip39MiniSecret,
    /// Case `evm.sign_size_probe`.
    EvmSignSizeProbe,
    /// Case `timelock.weights_payload.representative`.
    TimelockWeightsPayloadRepresentative,
    /// Case `shield.ml_kem_768.keygen`.
    ShieldMlKem768Keygen,
    /// Case `shield.ml_kem_768.encapsulate`.
    ShieldMlKem768Encapsulate,
    /// Case `shield.ml_kem_768.decapsulate`.
    ShieldMlKem768Decapsulate,
    /// Case `runtime.call.typed_outer_rust`.
    RuntimeCallTypedOuter,
    /// Case `runtime.call.write_c_in_unit`.
    RuntimeCallWrite,
    /// Case `runtime.call.push_encoded_c_in_unit`.
    RuntimeCallPushEncoded,
    /// Case `runtime.value.bytes_c_in_unit`.
    RuntimeValueBytes,
    /// Case `runtime.write_payload_c_in_unit`.
    RuntimeWritePayload,
    /// Case `runtime.extrinsic_cursor.drain_signed_c_in_unit`.
    RuntimeExtrinsicCursorDrain,
    /// Case `metadata.value_cursor.call_c_in_unit`.
    MetadataValueCursorCall,
    /// Case `metadata.proof.generate`.
    MetadataProofGenerate,
    /// Case `scale.compact.decode_bounded.u32_batch`.
    ScaleCompactDecodeBoundedU32Batch,
    /// Case `scale.vec_u32_64_roundtrip_rust`.
    ScaleVecU32Roundtrip64,
    /// Case `scale.vec_u32_1024_roundtrip_rust`.
    ScaleVecU32Roundtrip1024,
    /// Case `scale.vec_u32_16384_roundtrip_rust`.
    ScaleVecU32Roundtrip16384,
    /// Case `rpc.response.envelope`.
    RpcResponseEnvelope,
    /// Case `rpc.response.hex_2k`.
    RpcResponseHex2k,
    /// Case `rpc.response.unicode_256`.
    RpcResponseUnicode256,
    /// Case `metadata.trie.verify_finney`.
    MetadataTrieVerifyFinney,
}

/// Ordered list of all 63 benchmark cases with their CLI names.
pub(crate) const ALL_CASES: &[(CaseId, &str)] = &[
    (CaseId::TimelockDecryptFullident32, "timelock.decrypt_fullident_32"),
    (CaseId::SubtensorWeightsDeriveSmall, "subtensor.weights.derive.small"),
    (CaseId::SubtensorWeightsDeriveHighUid, "subtensor.weights.derive.high_uid"),
    (CaseId::SubtensorWeightsDeriveFullDomain, "subtensor.weights.derive.full_domain"),
    (CaseId::SubtensorSigningTransactionEd25519, "subtensor.signing_transaction.ed25519"),
    (CaseId::ShieldTransactionEd25519, "shield.transaction.ed25519"),
    (CaseId::SubtensorVersionedOrderEd25519, "subtensor.versioned_order.ed25519"),
    (CaseId::WorkflowMetadataWorkspaceSize, "workflow.metadata.workspace_size_finney_v16"),
    (
        CaseId::WorkflowMetadataInitKnownWorkspace,
        "workflow.metadata.init_finney_v16_known_workspace",
    ),
    (CaseId::WorkflowMetadataOpen, "workflow.metadata.open_finney_v16"),
    (CaseId::WorkflowSubtensorAddStakeCall, "workflow.subtensor.add_stake_call"),
    (
        CaseId::WorkflowSubtensorAddStakeCallGenerated1000,
        "workflow.subtensor.add_stake_call_generated_1000",
    ),
    (
        CaseId::WorkflowSubtensorSetWeightsCallGenerated,
        "workflow.subtensor.set_weights_call_generated",
    ),
    (CaseId::WorkflowSubtensorAddStakeSign, "workflow.subtensor.add_stake_sign"),
    (
        CaseId::WorkflowSubtensorAddStakeSignAnyRuntime,
        "workflow.subtensor.add_stake_sign_any_runtime",
    ),
    (
        CaseId::WorkflowSubtensorAddStakeExtrinsicGenerated,
        "workflow.subtensor.add_stake_extrinsic_generated",
    ),
    (CaseId::WorkflowStorageReadAndVerify, "workflow.storage.read_and_verify"),
    (CaseId::WorkflowStorageSystemAccount100, "workflow.storage.system_account_100"),
    (CaseId::WorkflowStorageSystemAccount1000, "workflow.storage.system_account_1000"),
    (
        CaseId::WorkflowStorageSystemAccountSameTask100,
        "workflow.storage.system_account_same_task_100",
    ),
    (
        CaseId::WorkflowStorageSystemAccountSameTask1000,
        "workflow.storage.system_account_same_task_1000",
    ),
    (CaseId::WorkflowStorageSystemAccountControl100, "workflow.storage.system_account_control_100"),
    (
        CaseId::WorkflowStorageSystemAccountControl1000,
        "workflow.storage.system_account_control_1000",
    ),
    (
        CaseId::WorkflowStorageSystemAccountGenerated100,
        "workflow.storage.system_account_generated_100",
    ),
    (
        CaseId::WorkflowStorageSystemAccountGenerated1000,
        "workflow.storage.system_account_generated_1000",
    ),
    (CaseId::WorkflowStorageSystemAccountKeyC, "workflow.storage.system_account_key_c"),
    (
        CaseId::WorkflowStorageSystemAccountKeyGenerated1000,
        "workflow.storage.system_account_key_generated_1000",
    ),
    (CaseId::WorkflowStorageActiveViewGenerated1000, "workflow.storage.active_view_generated_1000"),
    (CaseId::WorkflowEventBalancesViewGenerated1000, "workflow.event.balances_view_generated_1000"),
    (
        CaseId::WorkflowEventBalancesCInUnitGenerated1000,
        "workflow.event.balances_c_in_unit_generated_1000",
    ),
    (
        CaseId::WorkflowRuntimeApiAccountNonceGenerated1000,
        "workflow.runtime_api.account_nonce_generated_1000",
    ),
    (CaseId::WorkflowWeightsTimelock788, "workflow.weights.timelock_788"),
    (CaseId::WorkflowShieldSignedExtrinsic, "workflow.shield.signed_extrinsic"),
    (CaseId::WorkflowEvmEip1559Sign, "workflow.evm.eip1559_sign"),
    (CaseId::CryptoEd25519Sign, "crypto.ed25519.sign"),
    (CaseId::CryptoSr25519Keypair, "crypto.sr25519.keypair_from_mini_secret"),
    (CaseId::CryptoSr25519DeriveHard, "crypto.sr25519.derive_hard"),
    (CaseId::CryptoSr25519DeriveSoft, "crypto.sr25519.derive_soft"),
    (CaseId::CryptoSr25519Sign, "crypto.sr25519.sign"),
    (CaseId::CryptoSr25519Verify, "crypto.sr25519.verify"),
    (CaseId::CryptoBip39Encode, "crypto.bip39.entropy_to_mnemonic"),
    (CaseId::CryptoBip39MiniSecret, "crypto.bip39.mnemonic_to_mini_secret"),
    (CaseId::EvmSignSizeProbe, "evm.sign_size_probe"),
    (CaseId::TimelockWeightsPayloadRepresentative, "timelock.weights_payload.representative"),
    (CaseId::ShieldMlKem768Keygen, "shield.ml_kem_768.keygen"),
    (CaseId::ShieldMlKem768Encapsulate, "shield.ml_kem_768.encapsulate"),
    (CaseId::ShieldMlKem768Decapsulate, "shield.ml_kem_768.decapsulate"),
    (CaseId::RuntimeCallTypedOuter, "runtime.call.typed_outer_rust"),
    (CaseId::RuntimeCallWrite, "runtime.call.write_c_in_unit"),
    (CaseId::RuntimeCallPushEncoded, "runtime.call.push_encoded_c_in_unit"),
    (CaseId::RuntimeValueBytes, "runtime.value.bytes_c_in_unit"),
    (CaseId::RuntimeWritePayload, "runtime.write_payload_c_in_unit"),
    (CaseId::RuntimeExtrinsicCursorDrain, "runtime.extrinsic_cursor.drain_signed_c_in_unit"),
    (CaseId::MetadataValueCursorCall, "metadata.value_cursor.call_c_in_unit"),
    (CaseId::MetadataProofGenerate, "metadata.proof.generate"),
    (CaseId::ScaleCompactDecodeBoundedU32Batch, "scale.compact.decode_bounded.u32_batch"),
    (CaseId::ScaleVecU32Roundtrip64, "scale.vec_u32_64_roundtrip_rust"),
    (CaseId::ScaleVecU32Roundtrip1024, "scale.vec_u32_1024_roundtrip_rust"),
    (CaseId::ScaleVecU32Roundtrip16384, "scale.vec_u32_16384_roundtrip_rust"),
    (CaseId::RpcResponseEnvelope, "rpc.response.envelope"),
    (CaseId::RpcResponseHex2k, "rpc.response.hex_2k"),
    (CaseId::RpcResponseUnicode256, "rpc.response.unicode_256"),
    (CaseId::MetadataTrieVerifyFinney, "metadata.trie.verify_finney"),
];

impl CaseId {
    /// Resolves a CLI benchmark case name into its [`CaseId`].
    pub(crate) fn parse(name: &str) -> Option<Self> {
        for &(id, label) in ALL_CASES {
            if label == name {
                return Some(id);
            }
        }
        None
    }

    /// Returns the CLI name of this benchmark case.
    pub(crate) fn name(self) -> &'static str {
        for &(id, label) in ALL_CASES {
            if id == self {
                return label;
            }
        }
        ""
    }
}

/// Prepared suite holding every fixture required by the 63 benchmark cases.
struct Suite<'meta> {
    /// Crypto and EVM fixtures.
    crypto: CryptoFixture,
    /// Timelock fixtures.
    timelock: TimelockFixture,
    /// Weight derivation fixtures.
    weights: WeightsFixture,
    /// ML-KEM-768 and Shield ciphertext fixtures.
    shield: ShieldFixture,
    /// SCALE roundtrip fixtures.
    scale: ScaleFixture,
    /// JSON-RPC and trie proof fixtures.
    rpc: RpcFixture,
    /// Metadata cursor, encoder and proof fixtures.
    metadata: MetadataBench<'meta>,
    /// Generated `node-subtensor` interface fixtures.
    generated: GeneratedBench<'meta>,
    /// Retained signing, Shield transaction and `VersionedOrder` fixtures.
    retained: RetainedBench,
}

impl<'meta> Suite<'meta> {
    /// Constructs all benchmark fixtures from an opened FINNEY V16 `metadata`.
    fn try_new(metadata: &'meta Metadata<'meta>, workspace_len: usize) -> Result<Self, BenchError> {
        let crypto = CryptoFixture::prepare()?;
        let timelock = TimelockFixture::prepare()?;
        let weights = WeightsFixture::prepare();
        let scale = ScaleFixture::prepare()?;
        let rpc = RpcFixture::prepare()?;
        let metadata_bench = MetadataBench::try_new(metadata, workspace_len)?;
        let generated = GeneratedBench::try_new(
            metadata,
            crypto.sr25519_keypair(),
            crypto.sr25519_entropy(),
            crypto.sr25519_signature(),
        )?;
        let shield = ShieldFixture::try_new(Vec::from(generated.signed_extrinsic()))?;
        let retained = RetainedBench::try_new(metadata)?;
        Ok(Self {
            crypto,
            timelock,
            weights,
            shield,
            scale,
            rpc,
            metadata: metadata_bench,
            generated,
            retained,
        })
    }

    /// Builds the [`CaseMeta`] describing `case`.
    #[expect(clippy::too_many_lines, reason = "one exhaustive match arm for each of the 63 cases")]
    fn meta(&self, case: CaseId) -> CaseMeta {
        let name = case.name();
        let pair_bytes = size_of::<Uid>() + size_of::<Weight>();
        let ws = self.metadata.workspace_len();
        let ws_u64 = u64::try_from(ws).unwrap_or(u64::MAX);
        let node_batch = size_of::<Node<'_>>() * metadata::SYSTEM_ACCOUNT_NODE_COUNT;
        match case {
            CaseId::TimelockDecryptFullident32 => CaseMeta::base(
                name,
                "foreign Quicknet round1000 / complete ciphertext / signature verification / 32-byte plaintext oracle",
            )
            .with_scratch(size_of::<ibe::DecryptScratch>())
            .with_output(32)
            .with_expected(self.timelock.decrypt_expected_observation()),
            CaseId::SubtensorWeightsDeriveSmall => CaseMeta::base(name, "3 positive UIDs 0..2")
                .with_ops(crypto::MICRO_ITERATIONS)
                .with_scratch(bittensor_subtensor::weights::DERIVE_SCRATCH_BYTES)
                .with_output(weights::SMALL_COUNT * pair_bytes)
                .with_expected(WeightsFixture::expected_observation(
                    0,
                    3,
                    crypto::MICRO_ITERATIONS,
                )),
            CaseId::SubtensorWeightsDeriveHighUid => {
                CaseMeta::base(name, "3 positive UIDs 65533..65535")
                    .with_ops(crypto::MICRO_ITERATIONS)
                    .with_scratch(bittensor_subtensor::weights::DERIVE_SCRATCH_BYTES)
                    .with_output(weights::SMALL_COUNT * pair_bytes)
                    .with_expected(WeightsFixture::expected_observation(
                        65_533,
                        3,
                        crypto::MICRO_ITERATIONS,
                    ))
            }
            CaseId::SubtensorWeightsDeriveFullDomain => {
                CaseMeta::base(name, "65536 unique positive UIDs")
                    .with_scratch(bittensor_subtensor::weights::DERIVE_SCRATCH_BYTES)
                    .with_output(weights::FULL_DOMAIN_COUNT * pair_bytes)
                    .with_expected(WeightsFixture::expected_observation(0, 65_536, 1))
            }
            CaseId::SubtensorSigningTransactionEd25519 => CaseMeta::base(
                name,
                "public Rust / System.remark / mortal RFC proof / known exact buffers / supplied signature / terminal extrinsic",
            )
            .with_workspace(self.retained.ordinary_workspace_bytes())
            .with_scratch(self.retained.ordinary_scratch_bytes())
            .with_output(self.retained.ordinary_output_bytes()),
            CaseId::ShieldTransactionEd25519 => CaseMeta::base(
                name,
                "public Rust / System.remark / combined RFC proof / independent mortal outer / supplied signatures and seed / terminal extrinsic",
            )
            .with_workspace(self.retained.shield_workspace_bytes())
            .with_scratch(self.retained.shield_scratch_bytes())
            .with_output(self.retained.shield_output_bytes()),
            CaseId::SubtensorVersionedOrderEd25519 => CaseMeta::base(
                name,
                "public Rust / V1 proof value / READABLE / supplied signature / terminal SCALE MultiSignature",
            )
            .with_workspace(self.retained.order_workspace_bytes())
            .with_output(retained::ORDER_SIGNATURE_BYTES),
            CaseId::WorkflowMetadataWorkspaceSize => CaseMeta::base(name, "pinned FINNEY V16 metadata")
                .with_workspace(ws)
                .with_comparisons(CMP_WORKSPACE_SIZE),
            CaseId::WorkflowMetadataInitKnownWorkspace => {
                CaseMeta::base(name, "pinned FINNEY V16 metadata / known caller workspace")
                    .with_workspace(ws)
                    .with_expected(ws_u64)
                    .with_comparisons(CMP_INIT_WORKSPACE)
            }
            CaseId::WorkflowMetadataOpen => {
                CaseMeta::base(name, "pinned FINNEY V16 metadata / workspace sizing / caller workspace")
                    .with_workspace(ws)
                    .with_expected(ws_u64)
                    .with_comparisons(CMP_OPEN_METADATA)
            }
            CaseId::WorkflowSubtensorAddStakeCall => {
                CaseMeta::base(name, "SubtensorModule.add_stake / dynamic metadata")
                    .with_ops(crypto::MICRO_ITERATIONS)
                    .with_output(self.generated.add_stake_call_len())
                    .with_comparisons(CMP_ADD_STAKE_DYNAMIC)
            }
            CaseId::WorkflowSubtensorAddStakeCallGenerated1000 => {
                CaseMeta::base(name, "1000 SubtensorModule.add_stake calls / generated layout")
                    .with_ops(1_000)
                    .with_output(self.generated.add_stake_call_len() * 1_000)
                    .with_comparisons(CMP_ADD_STAKE_1000)
            }
            CaseId::WorkflowSubtensorSetWeightsCallGenerated => {
                CaseMeta::base(name, "SubtensorModule.set_weights / generated typed input")
                    .with_ops(crypto::MICRO_ITERATIONS)
                    .with_output(self.generated.weights_call_len())
                    .with_comparisons(CMP_SET_WEIGHTS)
            }
            CaseId::WorkflowSubtensorAddStakeSign => CaseMeta::base(
                name,
                "typed V16 SubtensorModule.add_stake / sr25519 / fixed caller entropy",
            )
            .with_output(self.generated.signed_extrinsic().len())
            .with_comparisons(CMP_ADD_STAKE_SIGNED),
            CaseId::WorkflowSubtensorAddStakeSignAnyRuntime => CaseMeta::base(
                name,
                "SubtensorModule.add_stake / metadata-validating sr25519 signed extrinsic",
            )
            .with_output(self.generated.signed_extrinsic().len())
            .with_comparisons(CMP_ADD_STAKE_SIGNED_DYNAMIC),
            CaseId::WorkflowSubtensorAddStakeExtrinsicGenerated => CaseMeta::base(
                name,
                "SubtensorModule.add_stake / generated sr25519 extrinsic construction",
            )
            .with_ops(crypto::MICRO_ITERATIONS)
            .with_output(self.generated.generated_extrinsic_len()),
            CaseId::WorkflowStorageReadAndVerify => {
                CaseMeta::base(name, "state_getStorage / four-node FINNEY proof")
                    .with_ops(crypto::MICRO_ITERATIONS)
                    .with_output(4)
                    .with_comparisons(CMP_READ_VERIFY)
            }
            CaseId::WorkflowStorageSystemAccount100 => {
                CaseMeta::base(name, "100 System.Account values / batched dynamic traversal")
                    .with_ops(100)
                    .with_workspace(node_batch)
                    .with_output(node_batch * 100)
                    .with_expected(measure::expected_system_account_checksum(100))
                    .with_comparisons(CMP_SYS_ACCOUNT_100)
            }
            CaseId::WorkflowStorageSystemAccount1000 => {
                CaseMeta::base(name, "1000 System.Account values / batched dynamic traversal")
                    .with_ops(1_000)
                    .with_workspace(node_batch)
                    .with_output(node_batch * 1_000)
                    .with_expected(measure::expected_system_account_checksum(1_000))
                    .with_comparisons(CMP_SYS_ACCOUNT_1000)
            }
            CaseId::WorkflowStorageSystemAccountSameTask100 => {
                CaseMeta::base(name, "100 System.Account values / native dynamic traversal")
                    .with_ops(100)
                    .with_output(size_of::<u64>())
                    .with_expected(measure::expected_system_account_checksum(100))
                    .with_comparisons(CMP_SYS_SAME_TASK_100)
            }
            CaseId::WorkflowStorageSystemAccountSameTask1000 => {
                CaseMeta::base(name, "1000 System.Account values / native dynamic traversal")
                    .with_ops(1_000)
                    .with_output(size_of::<u64>())
                    .with_expected(measure::expected_system_account_checksum(1_000))
                    .with_comparisons(CMP_SYS_SAME_TASK_1000)
            }
            CaseId::WorkflowStorageSystemAccountControl100 => {
                CaseMeta::base(name, "100 System.Account values / matched observation control")
                    .with_ops(100)
                    .with_output(size_of::<u64>())
                    .with_expected(measure::expected_system_account_checksum(100))
                    .with_comparisons(CMP_SYS_CONTROL_100)
            }
            CaseId::WorkflowStorageSystemAccountControl1000 => {
                CaseMeta::base(name, "1000 System.Account values / matched observation control")
                    .with_ops(1_000)
                    .with_output(size_of::<u64>())
                    .with_expected(measure::expected_system_account_checksum(1_000))
                    .with_comparisons(CMP_SYS_CONTROL_1000)
            }
            CaseId::WorkflowStorageSystemAccountGenerated100 => CaseMeta::base(
                name,
                "100 System.Account values / generated layout and full leaf observation",
            )
            .with_ops(100)
            .with_expected(measure::expected_system_account_checksum(100))
            .with_comparisons(CMP_SYS_GENERATED_100),
            CaseId::WorkflowStorageSystemAccountGenerated1000 => CaseMeta::base(
                name,
                "1000 System.Account values / generated layout and full leaf observation",
            )
            .with_ops(1_000)
            .with_expected(measure::expected_system_account_checksum(1_000))
            .with_comparisons(CMP_SYS_GENERATED_1000),
            CaseId::WorkflowStorageSystemAccountKeyC => CaseMeta::base(
                name,
                "System.Account / zero AccountId32 / dynamic init, encoded push, finalize / pinned full 80-byte key / 96-byte staging",
            )
            .with_ops(crypto::MICRO_ITERATIONS)
            .with_workspace(ws + size_of::<EncoderCursor<'_>>())
            .with_output(metadata::STORAGE_KEY_STAGING_BYTES)
            .with_expected(crypto::MICRO_ITERATIONS * 80),
            CaseId::WorkflowStorageSystemAccountKeyGenerated1000 => {
                CaseMeta::base(name, "1000 System.Account keys / generated layout")
                    .with_ops(1_000)
                    .with_comparisons(CMP_SYS_KEY_1000)
            }
            CaseId::WorkflowStorageActiveViewGenerated1000 => {
                CaseMeta::base(name, "1000 SubtensorModule.Active values / generated typed view")
                    .with_ops(1_000)
                    .with_comparisons(CMP_ACTIVE_1000)
            }
            CaseId::WorkflowEventBalancesViewGenerated1000 => {
                CaseMeta::base(name, "1000 varying Balances events / generated typed value")
                    .with_ops(1_000)
                    .with_comparisons(CMP_BALANCES_1000)
            }
            CaseId::WorkflowEventBalancesCInUnitGenerated1000 => {
                CaseMeta::base(name, "1000 varying Balances events / generated in-unit call")
                    .with_ops(1_000)
                    .with_comparisons(CMP_BALANCES_1000_C)
            }
            CaseId::WorkflowRuntimeApiAccountNonceGenerated1000 => CaseMeta::base(
                name,
                "1000 AccountNonceApi.account_nonce inputs and results / generated layout",
            )
            .with_ops(1_000)
            .with_output((32 + 4) * generated::BATCH_1000)
            .with_comparisons(CMP_ACCOUNT_NONCE_1000),
            CaseId::WorkflowWeightsTimelock788 => {
                CaseMeta::base(name, "788 uids / 788 values / round 1000 / fixed caller entropy")
                    .with_scratch(size_of::<ibe::Scratch>())
                    .with_output(self.timelock.ciphertext_len())
                    .with_comparisons(CMP_TIMELOCK_788)
            }
            CaseId::WorkflowShieldSignedExtrinsic => {
                CaseMeta::base(name, "sr25519 signed extrinsic / ML-KEM-768 / XChaCha20-Poly1305")
                    .with_scratch(size_of::<ciphertext::Scratch>())
                    .with_output(self.shield.shield_len())
                    .with_comparisons(CMP_SHIELD_EXTRINSIC)
            }
            CaseId::WorkflowEvmEip1559Sign => {
                CaseMeta::base(name, "mixed-width integer fields / empty access list")
                    .with_ops(crypto::MICRO_ITERATIONS)
                    .with_output(self.crypto.eip1559_len())
                    .with_comparisons(CMP_EVM_EIP1559)
            }
            CaseId::CryptoEd25519Sign => {
                CaseMeta::base(name, "32-byte message").with_ops(crypto::SIGN_ITERATIONS)
            }
            CaseId::CryptoSr25519Keypair => CaseMeta::base(
                name,
                "mini secret 0x22 repeated 32 / caller-owned 96-byte keypair / private-first and public-last observation",
            )
            .with_ops(crypto::SIGN_ITERATIONS)
            .with_output(96)
            .with_comparisons(CMP_SR25519_KEYPAIR),
            CaseId::CryptoSr25519DeriveHard => {
                CaseMeta::base(name, "constructed keypair / 32-byte chain code")
                    .with_ops(crypto::SIGN_ITERATIONS)
                    .with_comparisons(CMP_SR25519_HARD)
            }
            CaseId::CryptoSr25519DeriveSoft => {
                CaseMeta::base(name, "constructed keypair / 32-byte chain code")
                    .with_ops(crypto::SIGN_ITERATIONS)
                    .with_comparisons(CMP_SR25519_SOFT)
            }
            CaseId::CryptoSr25519Sign => CaseMeta::base(
                name,
                "substrate / message 0x42 repeated 32 / caller entropy 0x33 repeated 32",
            )
            .with_ops(crypto::SIGN_ITERATIONS)
            .with_output(64)
            .with_comparisons(CMP_SR25519_SIGN),
            CaseId::CryptoSr25519Verify => CaseMeta::base(
                name,
                "substrate / message 0x42 repeated 32 / signature from fixed caller entropy 0x33 repeated 32",
            )
            .with_ops(crypto::SIGN_ITERATIONS)
            .with_comparisons(CMP_SR25519_VERIFY),
            CaseId::CryptoBip39Encode => {
                CaseMeta::base(name, "128-bit entropy / 12 words").with_ops(crypto::MICRO_ITERATIONS)
            }
            CaseId::CryptoBip39MiniSecret => {
                CaseMeta::base(name, "12 words / empty password").with_ops(crypto::MICRO_ITERATIONS)
            }
            CaseId::EvmSignSizeProbe => {
                CaseMeta::base(name, "legacy transaction / zero-capacity output")
                    .with_ops(crypto::SIGN_ITERATIONS)
            }
            CaseId::TimelockWeightsPayloadRepresentative => {
                CaseMeta::base(name, "3 uids / 3 values")
                    .with_ops(timelock::WEIGHTS_PAYLOAD_ITERATIONS)
            }
            CaseId::ShieldMlKem768Keygen => {
                CaseMeta::base(name, "64-byte deterministic seed").with_ops(shield::KEM_ITERATIONS)
            }
            CaseId::ShieldMlKem768Encapsulate => {
                CaseMeta::base(name, "1184-byte public key / 32-byte seed")
                    .with_ops(shield::KEM_ITERATIONS)
            }
            CaseId::ShieldMlKem768Decapsulate => {
                CaseMeta::base(name, "2400-byte secret key / 1088-byte ciphertext")
                    .with_ops(shield::KEM_ITERATIONS)
            }
            CaseId::RuntimeCallTypedOuter => CaseMeta::base(
                name,
                "pinned FINNEY V16 RuntimeCall / System.remark / nested variants / six complete output bytes",
            )
            .with_ops(crypto::MICRO_ITERATIONS)
            .with_workspace(ws)
            .with_output(6),
            CaseId::RuntimeCallWrite => {
                CaseMeta::base(name, "System.remark / 6 output bytes")
                    .with_ops(crypto::MICRO_ITERATIONS)
            }
            CaseId::RuntimeCallPushEncoded => {
                CaseMeta::base(name, "System.remark / validated encoded field / 6 output bytes")
                    .with_ops(crypto::MICRO_ITERATIONS)
                    .with_comparisons(CMP_PUSH_ENCODED)
            }
            CaseId::RuntimeValueBytes => CaseMeta::base(
                name,
                "pinned FINNEY V16 type 1 / [u8;32] / init, bytes push, finalize / 32 complete output bytes",
            )
            .with_ops(crypto::MICRO_ITERATIONS)
            .with_workspace(ws + size_of::<EncoderCursor<'_>>())
            .with_output(32)
            .with_expected(crypto::MICRO_ITERATIONS * 32),
            CaseId::RuntimeWritePayload => {
                CaseMeta::base(name, "87-byte unhashed payload").with_ops(crypto::MICRO_ITERATIONS)
            }
            CaseId::RuntimeExtrinsicCursorDrain => {
                CaseMeta::base(name, "83-byte signed extrinsic / 13 extensions")
                    .with_ops(crypto::MICRO_ITERATIONS)
            }
            CaseId::MetadataValueCursorCall => {
                CaseMeta::base(name, "6-byte call / caller cursor workspace")
                    .with_ops(crypto::MICRO_ITERATIONS)
            }
            CaseId::MetadataProofGenerate => {
                CaseMeta::base(name, "pinned V16 metadata / System.remark 0x010203")
            }
            CaseId::ScaleCompactDecodeBoundedU32Batch => {
                CaseMeta::base(name, "4096 decodes across four modes")
            }
            CaseId::ScaleVecU32Roundtrip64 => CaseMeta::base(name, "Vec<u32> / 64 items / direct Rust")
                .with_ops(scale::SCALE_64_ITERATIONS)
                .with_output(self.scale.len_64())
                .with_comparisons(CMP_SCALE_64),
            CaseId::ScaleVecU32Roundtrip1024 => {
                CaseMeta::base(name, "Vec<u32> / 1024 items / direct Rust")
                    .with_ops(scale::SCALE_1024_ITERATIONS)
                    .with_output(self.scale.len_1024())
                    .with_comparisons(CMP_SCALE_1024)
            }
            CaseId::ScaleVecU32Roundtrip16384 => {
                CaseMeta::base(name, "Vec<u32> / 16384 items / direct Rust")
                    .with_ops(scale::SCALE_16384_ITERATIONS)
                    .with_output(self.scale.len_16384())
                    .with_comparisons(CMP_SCALE_16384)
            }
            CaseId::RpcResponseEnvelope => {
                CaseMeta::base(name, "short successful JSON-RPC response")
                    .with_ops(crypto::MICRO_ITERATIONS)
            }
            CaseId::RpcResponseHex2k => {
                CaseMeta::base(name, "4 KiB unescaped hex JSON result")
                    .with_ops(crypto::MICRO_ITERATIONS)
            }
            CaseId::RpcResponseUnicode256 => {
                CaseMeta::base(name, "256 escaped astral codepoints")
                    .with_ops(crypto::MICRO_ITERATIONS)
            }
            CaseId::MetadataTrieVerifyFinney => {
                CaseMeta::base(name, "System.Number / four proof nodes")
                    .with_ops(crypto::MICRO_ITERATIONS)
            }
        }
    }

    /// Executes one timed sample of `case`.
    #[expect(clippy::too_many_lines, reason = "one dispatch arm per benchmark case")]
    fn execute(&mut self, case: CaseId) -> Result<u64, BenchError> {
        match case {
            CaseId::TimelockDecryptFullident32 => self.timelock.decrypt_fullident_32(),
            CaseId::SubtensorWeightsDeriveSmall => self.weights.small(),
            CaseId::SubtensorWeightsDeriveHighUid => self.weights.high_uid(),
            CaseId::SubtensorWeightsDeriveFullDomain => self.weights.full_domain(),
            CaseId::SubtensorSigningTransactionEd25519 => self.retained.ordinary(),
            CaseId::ShieldTransactionEd25519 => self.retained.encrypted(),
            CaseId::SubtensorVersionedOrderEd25519 => self.retained.order(),
            CaseId::WorkflowMetadataWorkspaceSize => self.metadata.workspace_size_finney(),
            CaseId::WorkflowMetadataInitKnownWorkspace => self.metadata.init_known_workspace(),
            CaseId::WorkflowMetadataOpen => self.metadata.open_metadata(),
            CaseId::WorkflowSubtensorAddStakeCall => self.generated.add_stake_call_dynamic(),
            CaseId::WorkflowSubtensorAddStakeCallGenerated1000 => {
                self.generated.add_stake_call_generated_1000()
            }
            CaseId::WorkflowSubtensorSetWeightsCallGenerated => {
                self.generated.weights_call_generated()
            }
            CaseId::WorkflowSubtensorAddStakeSign => self.generated.add_stake_sign_generated(
                self.crypto.sr25519_keypair(),
                self.crypto.sr25519_entropy(),
            ),
            CaseId::WorkflowSubtensorAddStakeSignAnyRuntime => {
                self.generated.add_stake_sign_any_runtime(
                    self.crypto.sr25519_keypair(),
                    self.crypto.sr25519_entropy(),
                )
            }
            CaseId::WorkflowSubtensorAddStakeExtrinsicGenerated => {
                self.generated.add_stake_extrinsic_generated(self.crypto.sr25519_signature())
            }
            CaseId::WorkflowStorageReadAndVerify => self.rpc.storage_read_and_verify(),
            CaseId::WorkflowStorageSystemAccount100 => self.metadata.system_accounts_batch(100),
            CaseId::WorkflowStorageSystemAccount1000 => self.metadata.system_accounts_batch(1_000),
            CaseId::WorkflowStorageSystemAccountSameTask100 => {
                self.metadata.system_accounts_same_task(100)
            }
            CaseId::WorkflowStorageSystemAccountSameTask1000 => {
                self.metadata.system_accounts_same_task(1_000)
            }
            CaseId::WorkflowStorageSystemAccountControl100 => {
                self.metadata.system_accounts_control(100)
            }
            CaseId::WorkflowStorageSystemAccountControl1000 => {
                self.metadata.system_accounts_control(1_000)
            }
            CaseId::WorkflowStorageSystemAccountGenerated100 => {
                self.generated.system_accounts_generated(self.metadata.system_accounts(), 100)
            }
            CaseId::WorkflowStorageSystemAccountGenerated1000 => {
                self.generated.system_accounts_generated(self.metadata.system_accounts(), 1_000)
            }
            CaseId::WorkflowStorageSystemAccountKeyC => self.metadata.system_account_key_dynamic(),
            CaseId::WorkflowStorageSystemAccountKeyGenerated1000 => {
                self.generated.system_account_key_generated_1000()
            }
            CaseId::WorkflowStorageActiveViewGenerated1000 => {
                self.generated.active_view_generated_1000()
            }
            CaseId::WorkflowEventBalancesViewGenerated1000
            | CaseId::WorkflowEventBalancesCInUnitGenerated1000 => {
                self.generated.balances_events_generated_1000()
            }
            CaseId::WorkflowRuntimeApiAccountNonceGenerated1000 => {
                self.generated.account_nonce_generated_1000()
            }
            CaseId::WorkflowWeightsTimelock788 => self.timelock.timelock_788(),
            CaseId::WorkflowShieldSignedExtrinsic => self.shield.shield_signed_extrinsic(),
            CaseId::WorkflowEvmEip1559Sign => self.crypto.eip1559_sign(),
            CaseId::CryptoEd25519Sign => self.crypto.ed25519_sign(),
            CaseId::CryptoSr25519Keypair => self.crypto.sr25519_keypair_from_mini_secret(),
            CaseId::CryptoSr25519DeriveHard => self.crypto.sr25519_derive_hard(),
            CaseId::CryptoSr25519DeriveSoft => self.crypto.sr25519_derive_soft(),
            CaseId::CryptoSr25519Sign => self.crypto.sr25519_sign(),
            CaseId::CryptoSr25519Verify => self.crypto.sr25519_verify(),
            CaseId::CryptoBip39Encode => self.crypto.bip39_encode(),
            CaseId::CryptoBip39MiniSecret => self.crypto.bip39_mini_secret(),
            CaseId::EvmSignSizeProbe => self.crypto.evm_sign_size_probe(),
            CaseId::TimelockWeightsPayloadRepresentative => {
                self.timelock.weights_payload_representative()
            }
            CaseId::ShieldMlKem768Keygen => self.shield.kem_keygen(),
            CaseId::ShieldMlKem768Encapsulate => self.shield.kem_encapsulate(),
            CaseId::ShieldMlKem768Decapsulate => self.shield.kem_decapsulate(),
            CaseId::RuntimeCallTypedOuter => self.metadata.call_typed_outer(),
            CaseId::RuntimeCallWrite => self.metadata.call_write(),
            CaseId::RuntimeCallPushEncoded => self.metadata.call_push_encoded(),
            CaseId::RuntimeValueBytes => self.metadata.value_bytes(),
            CaseId::RuntimeWritePayload => self.metadata.write_payload(),
            CaseId::RuntimeExtrinsicCursorDrain => self.metadata.extrinsic_cursor(),
            CaseId::MetadataValueCursorCall => self.metadata.value_cursor_call(),
            CaseId::MetadataProofGenerate => self.metadata.proof_generate(),
            CaseId::ScaleCompactDecodeBoundedU32Batch => scale::compact_decode_u32_batch(),
            CaseId::ScaleVecU32Roundtrip64 => self.scale.roundtrip_64(),
            CaseId::ScaleVecU32Roundtrip1024 => self.scale.roundtrip_1024(),
            CaseId::ScaleVecU32Roundtrip16384 => self.scale.roundtrip_16384(),
            CaseId::RpcResponseEnvelope => self.rpc.rpc_envelope(),
            CaseId::RpcResponseHex2k => self.rpc.rpc_hex_2k(),
            CaseId::RpcResponseUnicode256 => self.rpc.rpc_unicode_256(),
            CaseId::MetadataTrieVerifyFinney => self.rpc.trie_verify_finney(),
        }
    }
}

/// Runs the selected benchmark cases (or all 63 when `selected` is empty) and returns their
/// measurements.
pub(crate) fn run_suite<C: Clock>(
    selected: &[CaseId],
    sample_count: NonZero<usize>,
    clock: &mut C,
) -> Result<Vec<Measurement>, BenchError> {
    let workspace_len = census::workspace_len(subtensor_metadata::METADATA)
        .map_err(|_failed| BenchError::InvalidOperation)?;
    let mut workspace = vec![0_u8; workspace_len];
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut workspace)
        .map_err(|_failed| BenchError::InvalidOperation)?;
    let mut suite = Suite::try_new(&metadata, workspace_len)?;
    let mut results = Vec::new();
    for &(case, _) in ALL_CASES {
        if !selected.is_empty() && !selected.contains(&case) {
            continue;
        }
        let meta = suite.meta(case);
        let measurement = measure::case(&meta, sample_count, clock, || suite.execute(case))?;
        results.push(measurement);
    }
    Ok(results)
}
