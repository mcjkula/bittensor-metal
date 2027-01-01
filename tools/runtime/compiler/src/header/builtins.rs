//! Base `include/bittensor.h` type matching, transparent scale-info wrappers, builtin ADTs
//! (`Option`, `Result`), and reserved base-header identifiers.

use bittensor_metadata::depth::Depth;
use bittensor_metadata::registry::{Primitive, TypeDef, TypeId};

use crate::header::LowerError;
use crate::model::{Model, PathOwnership};

/// Direct base types from `include/bittensor.h` matched by scale-info path and structure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum Builtin {
    /// `sp_core::crypto::AccountId32` (`[u8; 32]`) -> `BtAccountId32`.
    AccountId32,
    /// `primitive_types::H160` (`[u8; 20]`) -> `BtH160`.
    H160,
    /// `primitive_types::H256` (`[u8; 32]`) -> `BtH256`.
    H256,
    /// `primitive_types::U256` (`[u64; 4]` LE) -> `BtU256`.
    U256,
    /// `subtensor_runtime_common::NetUid` (`u16`) -> `BtNetUid`.
    NetUid,
    /// `subtensor_runtime_common::NetUidStorageIndex` (`u16`) -> `BtNetUidStorageIndex`.
    NetUidStorageIndex,
    /// `sp_runtime::generic::era::Era` -> `BtRuntimeOptionalEra`.
    Era,
}

impl Builtin {
    /// Returns the C type name declared in `include/bittensor.h`.
    pub(crate) const fn c_name(self) -> &'static str {
        match self {
            Self::AccountId32 => "BtAccountId32",
            Self::H160 => "BtH160",
            Self::H256 => "BtH256",
            Self::U256 => "BtU256",
            Self::NetUid => "BtNetUid",
            Self::NetUidStorageIndex => "BtNetUidStorageIndex",
            Self::Era => "BtRuntimeOptionalEra",
        }
    }

    /// Returns the short `PascalCase` name used when composing generic type names.
    pub(crate) const fn short_pascal(self) -> &'static str {
        match self {
            Self::AccountId32 => "AccountId32",
            Self::H160 => "H160",
            Self::H256 => "H256",
            Self::U256 => "U256",
            Self::NetUid => "NetUid",
            Self::NetUidStorageIndex => "NetUidStorageIndex",
            Self::Era => "Era",
        }
    }

    /// Returns the Rust type path inside `bittensor_c` mirroring this base C carrier.
    pub(crate) const fn rust_path(self) -> &'static str {
        match self {
            Self::AccountId32 => "bittensor_c::crypto::account_ids::AccountId32",
            Self::H160 => "bittensor_c::evm::H160",
            Self::H256 => "bittensor_c::crypto::ecdsa::H256",
            Self::U256 => "bittensor_c::scale::U256",
            Self::NetUid => "bittensor_c::subtensor::weights::NetUid",
            Self::NetUidStorageIndex => "bittensor_c::subtensor::weights::NetUidStorageIndex",
            Self::Era => "bittensor_c::runtime::mortality::RuntimeOptionalEra",
        }
    }
}

/// Decomposed standard `Option<T>` variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct OptionParts {
    /// Wire tag of `None`.
    pub none_index: u8,
    /// Wire tag of `Some`.
    pub some_index: u8,
    /// Payload type of `Some`.
    pub some_ty: TypeId,
}

/// Decomposed standard `Result<T, E>` variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ResultParts {
    /// Wire tag of `Ok`.
    pub ok_index: u8,
    /// Wire tag of `Err`.
    pub err_index: u8,
    /// Payload type of `Ok`.
    pub ok_ty: TypeId,
    /// Payload type of `Err`.
    pub err_ty: TypeId,
}

/// Result of unwrapping a single-field extension explicit wrapper.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct UnwrappedExtension<'metadata> {
    /// The underlying scale-info type id after unwrapping extension wrappers.
    pub ty: TypeId,
    /// The inner named field if an unwrapped wrapper carried a named field.
    pub field_name: Option<&'metadata [u8]>,
    /// Number of scale-info type edges crossed while unwrapping.
    pub edges: u8,
}

/// `BtSubtensor*` typedef and struct names defined in `include/bittensor.h`.
pub(crate) const RESERVED_SUBTENSOR_TYPES: [&str; 38] = [
    "BtSubtensorCallPreimageCursor",
    "BtSubtensorCallPreimageInput",
    "BtSubtensorCallPreimageInputSlice",
    "BtSubtensorCallPreimageRelation",
    "BtSubtensorCallPreimageView",
    "BtSubtensorDerivedSeed",
    "BtSubtensorEvmAccountBinding",
    "BtSubtensorEvmBindingKind",
    "BtSubtensorExtrinsicBody",
    "BtSubtensorFalcon1024SignerAddress",
    "BtSubtensorFalcon512SignerAddress",
    "BtSubtensorFalconRandomness",
    "BtSubtensorGrandpaAuthoritySet",
    "BtSubtensorGrandpaVerifiedWarpProof",
    "BtSubtensorHashedCommitment",
    "BtSubtensorHashedDescriptor",
    "BtSubtensorHashedMessageEnvelope",
    "BtSubtensorHashedSignerAddress",
    "BtSubtensorHashedSigningAuthority",
    "BtSubtensorHashedVerifyAuthority",
    "BtSubtensorMasterSeed",
    "BtSubtensorMigratedPayload",
    "BtSubtensorMlDsa65SignerAddress",
    "BtSubtensorMlDsa65SigningInput",
    "BtSubtensorPqAuthority",
    "BtSubtensorPqCommitment",
    "BtSubtensorPqDescriptor",
    "BtSubtensorPqSignRequest",
    "BtSubtensorSigningAuthorityKind",
    "BtSubtensorSigningHashedAuthority",
    "BtSubtensorSigningPqAuthority",
    "BtSubtensorSigningTransaction",
    "BtSubtensorSigningTransactionInput",
    "BtSubtensorSigningTransactionMeasurement",
    "BtSubtensorSigningTransactionMortalityKind",
    "BtSubtensorSigningTransactionMortalityView",
    "BtSubtensorVersionedOrder",
    "BtSubtensorVersionedOrderSigningForm",
];

/// `BT_SUBTENSOR_*` macros defined in `include/bittensor.h`.
pub(crate) const RESERVED_SUBTENSOR_MACROS: [&str; 47] = [
    "BT_SUBTENSOR_CALL_PREIMAGE_RELATION_ALIGNMENT",
    "BT_SUBTENSOR_CALL_PREIMAGE_RELATION_BYTES",
    "BT_SUBTENSOR_DERIVATION_ROLE_TRANSACTION",
    "BT_SUBTENSOR_DERIVED_SEED_BYTES",
    "BT_SUBTENSOR_EVM_ALIAS_STORAGE_KEY_BYTES",
    "BT_SUBTENSOR_EVM_BINDING_BOUND",
    "BT_SUBTENSOR_EVM_BINDING_LEGACY",
    "BT_SUBTENSOR_FALCON1024_SIGNER_ADDRESS_BYTES",
    "BT_SUBTENSOR_FALCON512_SIGNER_ADDRESS_BYTES",
    "BT_SUBTENSOR_FALCON_RANDOMNESS_BYTES",
    "BT_SUBTENSOR_GRANDPA_CONTEXT",
    "BT_SUBTENSOR_GRANDPA_CONTEXT_BYTES",
    "BT_SUBTENSOR_H160_BIND_MESSAGE_BYTES",
    "BT_SUBTENSOR_H160_BIND_PQ_PAYLOAD_BYTES",
    "BT_SUBTENSOR_H160_COMMITMENT_BIND_MAX_BYTES",
    "BT_SUBTENSOR_HASHED_COMMITMENT_BYTES",
    "BT_SUBTENSOR_HASHED_DESCRIPTOR_BYTES",
    "BT_SUBTENSOR_HASHED_MESSAGE_ENVELOPE_BYTES",
    "BT_SUBTENSOR_HASHED_RECEIVING_ADDRESS_BYTES",
    "BT_SUBTENSOR_HASHED_SIGNER_ADDRESS_BYTES",
    "BT_SUBTENSOR_MASTER_SEED_BYTES",
    "BT_SUBTENSOR_MLDSA65_SIGNER_ADDRESS_BYTES",
    "BT_SUBTENSOR_PQ_BIND_PAYLOAD_MAX_BYTES",
    "BT_SUBTENSOR_PQ_COMMITMENT_BYTES",
    "BT_SUBTENSOR_PQ_DESCRIPTOR_BYTES",
    "BT_SUBTENSOR_PQ_RECEIVING_ADDRESS_BYTES",
    "BT_SUBTENSOR_PQ_TRANSACTION_CONTEXT",
    "BT_SUBTENSOR_PQ_TRANSACTION_CONTEXT_BYTES",
    "BT_SUBTENSOR_PROFILE_FALCON1024_FIXED",
    "BT_SUBTENSOR_PROFILE_FALCON1024_ROTATING",
    "BT_SUBTENSOR_PROFILE_FALCON512_FIXED",
    "BT_SUBTENSOR_PROFILE_FALCON512_ROTATING",
    "BT_SUBTENSOR_PROFILE_HASHED_ED25519",
    "BT_SUBTENSOR_PROFILE_HASHED_SR25519",
    "BT_SUBTENSOR_PROFILE_MLDSA65_FIXED",
    "BT_SUBTENSOR_PROFILE_MLDSA65_ROTATING",
    "BT_SUBTENSOR_SIGNING_AUTHORITY_STATELESS_FIXED",
    "BT_SUBTENSOR_SIGNING_AUTHORITY_STORAGE_PROOF",
    "BT_SUBTENSOR_SIGNING_AUTHORITY_TRUSTED",
    "BT_SUBTENSOR_SIGNING_TRANSACTION_MORTALITY_IMMORTAL",
    "BT_SUBTENSOR_SIGNING_TRANSACTION_MORTALITY_MORTAL",
    "BT_SUBTENSOR_VERSIONED_ORDER_ALIGNMENT",
    "BT_SUBTENSOR_VERSIONED_ORDER_BYTES",
    "BT_SUBTENSOR_VERSIONED_ORDER_MULTISIGNATURE_ENCODED_BYTES",
    "BT_SUBTENSOR_VERSIONED_ORDER_SIGNING_FORM_RAW",
    "BT_SUBTENSOR_VERSIONED_ORDER_SIGNING_FORM_READABLE",
    "BT_SUBTENSOR_VERSIONED_ORDER_SIGNING_FORM_WRAPPED",
];

/// `bt_subtensor_*` function names defined in `include/bittensor.h`.
pub(crate) const RESERVED_SUBTENSOR_FUNCTIONS: [&str; 98] = [
    "bt_subtensor_call_preimage_cursor_next",
    "bt_subtensor_call_preimage_relation_containing_call_type_path_cursor_type_init",
    "bt_subtensor_call_preimage_relation_containing_call_value_cursor_init",
    "bt_subtensor_call_preimage_relation_preimage_call_type_path_cursor_type_init",
    "bt_subtensor_call_preimage_relation_preimage_call_value_cursor_init",
    "bt_subtensor_call_preimage_relation_view",
    "bt_subtensor_evm_alias_storage_key",
    "bt_subtensor_evm_alias_verify_binding",
    "bt_subtensor_falcon1024_account_id",
    "bt_subtensor_falcon1024_commitment",
    "bt_subtensor_falcon1024_derive_fixed_account",
    "bt_subtensor_falcon1024_derive_seed",
    "bt_subtensor_falcon1024_sign",
    "bt_subtensor_falcon1024_verify",
    "bt_subtensor_falcon512_account_id",
    "bt_subtensor_falcon512_commitment",
    "bt_subtensor_falcon512_derive_fixed_account",
    "bt_subtensor_falcon512_derive_seed",
    "bt_subtensor_falcon512_sign",
    "bt_subtensor_falcon512_verify",
    "bt_subtensor_grandpa_justification_verify",
    "bt_subtensor_grandpa_scratch_align",
    "bt_subtensor_grandpa_scratch_len",
    "bt_subtensor_grandpa_warp_proof_verify",
    "bt_subtensor_grandpa_workspace_align",
    "bt_subtensor_grandpa_workspace_len",
    "bt_subtensor_hashed_message_scratch_align",
    "bt_subtensor_hashed_message_scratch_len",
    "bt_subtensor_hashed_message_sign_ed25519",
    "bt_subtensor_hashed_message_sign_sr25519",
    "bt_subtensor_hashed_message_verify_ed25519",
    "bt_subtensor_hashed_message_verify_sr25519",
    "bt_subtensor_hashed_v1_account_id",
    "bt_subtensor_hashed_v1_commitment",
    "bt_subtensor_hashed_v1_derive_seed",
    "bt_subtensor_hashed_v1_sign_ed25519",
    "bt_subtensor_hashed_v1_sign_sr25519",
    "bt_subtensor_hashed_v1_verify_ed25519",
    "bt_subtensor_hashed_v1_verify_sr25519",
    "bt_subtensor_mechanism_storage_index_decode",
    "bt_subtensor_mechanism_storage_index_encode",
    "bt_subtensor_mldsa65_account_id",
    "bt_subtensor_mldsa65_commitment",
    "bt_subtensor_mldsa65_derive_fixed_account",
    "bt_subtensor_mldsa65_derive_seed",
    "bt_subtensor_mldsa65_sign",
    "bt_subtensor_mldsa65_verify",
    "bt_subtensor_pq_keys_bind_payload_encode",
    "bt_subtensor_pq_keys_commitment",
    "bt_subtensor_pq_keys_derive_mldsa44_seed",
    "bt_subtensor_pq_keys_derive_mldsa65_seed",
    "bt_subtensor_pq_keys_derive_p384_scalar",
    "bt_subtensor_pq_keys_derive_slhdsa_seed",
    "bt_subtensor_pq_keys_extrinsic_mldsa44_encode",
    "bt_subtensor_pq_keys_extrinsic_mldsa65_encode",
    "bt_subtensor_pq_keys_extrinsic_mldsa65_reveal_encode",
    "bt_subtensor_pq_keys_extrinsic_p384_rolling_encode",
    "bt_subtensor_pq_keys_extrinsic_p384_transition_encode",
    "bt_subtensor_pq_keys_extrinsic_slhdsa_encode",
    "bt_subtensor_pq_keys_h160_bind_message_encode",
    "bt_subtensor_pq_keys_h160_bind_pq_payload_encode",
    "bt_subtensor_pq_keys_h160_commitment_bind_message_encode",
    "bt_subtensor_pq_keys_migrated_payload_encode",
    "bt_subtensor_pq_keys_p384_rolling_prehash",
    "bt_subtensor_pq_keys_p384_transition_prehash",
    "bt_subtensor_receiving_address_decode_hashed",
    "bt_subtensor_receiving_address_decode_pq",
    "bt_subtensor_receiving_address_encode_hashed",
    "bt_subtensor_receiving_address_encode_pq",
    "bt_subtensor_signing_transaction_account",
    "bt_subtensor_signing_transaction_call_preimage_cursor_init",
    "bt_subtensor_signing_transaction_init",
    "bt_subtensor_signing_transaction_mldsa65_sign",
    "bt_subtensor_signing_transaction_mortality_view",
    "bt_subtensor_signing_transaction_profile_extrinsic_len",
    "bt_subtensor_signing_transaction_signed_extrinsic_ecdsa_in_place_encode",
    "bt_subtensor_signing_transaction_signed_extrinsic_ed25519_in_place_encode",
    "bt_subtensor_signing_transaction_signed_extrinsic_falcon1024_in_place_encode",
    "bt_subtensor_signing_transaction_signed_extrinsic_falcon512_in_place_encode",
    "bt_subtensor_signing_transaction_signed_extrinsic_hashed_ed25519_in_place_encode",
    "bt_subtensor_signing_transaction_signed_extrinsic_hashed_sr25519_in_place_encode",
    "bt_subtensor_signing_transaction_signed_extrinsic_mldsa65_in_place_encode",
    "bt_subtensor_signing_transaction_signed_extrinsic_sr25519_in_place_encode",
    "bt_subtensor_signing_transaction_signing_message_encode",
    "bt_subtensor_signing_transaction_workspace_align",
    "bt_subtensor_versioned_order_authorized_approval_commitment",
    "bt_subtensor_versioned_order_authorized_order_id",
    "bt_subtensor_versioned_order_init",
    "bt_subtensor_versioned_order_multisignature_ed25519_encode",
    "bt_subtensor_versioned_order_multisignature_sr25519_encode",
    "bt_subtensor_versioned_order_signing_form",
    "bt_subtensor_versioned_order_signing_message_encode",
    "bt_subtensor_versioned_order_signing_payload_encode",
    "bt_subtensor_versioned_order_value_cursor_init",
    "bt_subtensor_weights_commit_hash",
    "bt_subtensor_weights_derive",
    "bt_subtensor_weights_derive_scratch_align",
    "bt_subtensor_weights_derive_scratch_len",
];

/// Returns whether `name` is reserved by `include/bittensor.h` as a type name.
pub(crate) fn is_reserved_base_type(name: &str) -> bool {
    RESERVED_SUBTENSOR_TYPES.contains(&name)
}

/// Returns whether `name` is reserved by `include/bittensor.h` as a macro name.
pub(crate) fn is_reserved_base_macro(name: &str) -> bool {
    RESERVED_SUBTENSOR_MACROS.contains(&name)
}

/// Returns whether `name` is reserved by `include/bittensor.h` as a function name.
pub(crate) fn is_reserved_base_function(name: &str) -> bool {
    RESERVED_SUBTENSOR_FUNCTIONS.contains(&name)
}

/// Matches a scale-info type against a direct base `include/bittensor.h` type, verifying both
/// path and structural definition.
pub(crate) fn match_builtin(model: &Model<'_>, id: TypeId) -> Option<Builtin> {
    let ty = model.type_by_id(id)?;
    let path = ty.path.as_slice();
    if path == [b"sp_core".as_slice(), b"crypto", b"AccountId32"]
        && composite_single_array(model, id, 32, Primitive::U8)
    {
        return Some(Builtin::AccountId32);
    }
    if path == [b"primitive_types".as_slice(), b"H160"]
        && composite_single_array(model, id, 20, Primitive::U8)
    {
        return Some(Builtin::H160);
    }
    if path == [b"primitive_types".as_slice(), b"H256"]
        && composite_single_array(model, id, 32, Primitive::U8)
    {
        return Some(Builtin::H256);
    }
    if path == [b"primitive_types".as_slice(), b"U256"]
        && (composite_single_array(model, id, 4, Primitive::U64)
            || composite_single_array(model, id, 32, Primitive::U8))
    {
        return Some(Builtin::U256);
    }
    if path == [b"subtensor_runtime_common".as_slice(), b"NetUid"]
        && composite_single_primitive(model, id, Primitive::U16)
    {
        return Some(Builtin::NetUid);
    }
    if path == [b"subtensor_runtime_common".as_slice(), b"NetUidStorageIndex"]
        && composite_single_primitive(model, id, Primitive::U16)
    {
        return Some(Builtin::NetUidStorageIndex);
    }
    if path == [b"sp_runtime".as_slice(), b"generic", b"era", b"Era"] && is_era_variant(model, id) {
        return Some(Builtin::Era);
    }
    None
}

/// Returns whether `id` is a 1-field composite wrapping `[primitive; expected_len]`.
fn composite_single_array(
    model: &Model<'_>,
    id: TypeId,
    expected_len: u32,
    expected_primitive: Primitive,
) -> bool {
    let Some(inner) = single_composite_field(model, id) else { return false };
    let Some(inner_ty) = model.type_by_id(inner) else { return false };
    let TypeDef::Array { len, ty: elem } = inner_ty.source.type_def else { return false };
    if len != expected_len {
        return false;
    }
    matches!(
        model.type_by_id(elem).map(|entry| entry.source.type_def),
        Some(TypeDef::Primitive(primitive)) if primitive == expected_primitive
    )
}

/// Returns whether `id` is a 1-field composite wrapping `expected_primitive`.
fn composite_single_primitive(
    model: &Model<'_>,
    id: TypeId,
    expected_primitive: Primitive,
) -> bool {
    let Some(inner) = single_composite_field(model, id) else { return false };
    matches!(
        model.type_by_id(inner).map(|entry| entry.source.type_def),
        Some(TypeDef::Primitive(primitive)) if primitive == expected_primitive
    )
}

/// Number of variant tags defined by Substrate's `sp_runtime::generic::era::Era`.
const ERA_VARIANTS: usize = 256;

/// Returns whether `id` has Substrate's `Era` variant structure (Immortal=0, Mortal 1..=255 u8).
fn is_era_variant(model: &Model<'_>, id: TypeId) -> bool {
    let Some(ty) = model.type_by_id(id) else { return false };
    let TypeDef::Variant(variants) = ty.source.type_def else { return false };
    if crate::cast::widen_u32_to_usize(variants.len()) != ERA_VARIANTS {
        return false;
    }
    let mut seen = [false; ERA_VARIANTS];
    for variant in &variants {
        let Ok(variant) = variant else { return false };
        let Some(slot) = seen.get_mut(usize::from(variant.index)) else { return false };
        if *slot {
            return false;
        }
        *slot = true;
        if variant.index == 0 {
            if variant.name != b"Immortal" || !variant.fields.is_empty() {
                return false;
            }
            continue;
        }
        let mut fields = variant.fields.iter();
        let (Some(Ok(field)), None) = (fields.next(), fields.next()) else { return false };
        if !matches!(
            model.type_by_id(field.ty).map(|entry| entry.source.type_def),
            Some(TypeDef::Primitive(Primitive::U8))
        ) {
            return false;
        }
    }
    seen.iter().all(|&present| present)
}

/// Returns the sole field type of a 1-field composite, if `id` is one.
pub(crate) fn single_composite_field(model: &Model<'_>, id: TypeId) -> Option<TypeId> {
    let ty = model.type_by_id(id)?;
    let TypeDef::Composite(fields) = ty.source.type_def else { return None };
    let mut iter = fields.iter();
    let (Some(Ok(field)), None) = (iter.next(), iter.next()) else { return None };
    Some(field.ty)
}

/// Returns the transparent inner type of `id` if `id` is a `Compact` or standard container wrapper
/// (`BoundedVec`, `WeakBoundedVec`, `BoundedBTreeMap`, `BTreeMap`, `BTreeSet`, `Cow`).
pub(crate) fn transparent_inner(model: &Model<'_>, id: TypeId) -> Option<TypeId> {
    let ty = model.type_by_id(id)?;
    if let TypeDef::Compact(inner) = ty.source.type_def {
        return Some(inner);
    }
    transparent_container_inner(model, id)
}

/// Returns the inner sequence/string/map type of a transparent container wrapper (excluding
/// `Compact`).
pub(crate) fn transparent_container_inner(model: &Model<'_>, id: TypeId) -> Option<TypeId> {
    let ty = model.type_by_id(id)?;
    let TypeDef::Composite(fields) = ty.source.type_def else { return None };
    let mut iter = fields.iter();
    let (Some(Ok(field)), None) = (iter.next(), iter.next()) else { return None };
    if field.name.is_some() {
        return None;
    }
    let path = ty.path.as_slice();
    let bounded_vec = path == [b"bounded_collections".as_slice(), b"bounded_vec", b"BoundedVec"]
        || path == [b"bounded_collections".as_slice(), b"weak_bounded_vec", b"WeakBoundedVec"];
    if bounded_vec {
        let inner_ty = model.type_by_id(field.ty)?;
        return if matches!(inner_ty.source.type_def, TypeDef::Sequence(_)) {
            Some(field.ty)
        } else {
            None
        };
    }
    let bounded_map =
        path == [b"bounded_collections".as_slice(), b"bounded_btree_map", b"BoundedBTreeMap"];
    if bounded_map {
        return Some(field.ty);
    }
    if matches!(ty.path_ownership, PathOwnership::Anonymous) {
        let is_std_container = path == [b"BTreeSet".as_slice()]
            || path == [b"BTreeMap".as_slice()]
            || path == [b"Cow".as_slice()];
        if is_std_container {
            let inner_ty = model.type_by_id(field.ty)?;
            if matches!(
                inner_ty.source.type_def,
                TypeDef::Sequence(_) | TypeDef::Primitive(Primitive::Str)
            ) {
                return Some(field.ty);
            }
        }
    }
    None
}

/// Unwraps `Compact<T>` and transparent container wrappers iteratively, returning the inner
/// `TypeId` and the number of scale-info edges crossed.
pub(crate) fn unwrap_transparent(
    model: &Model<'_>,
    id: TypeId,
) -> Result<(TypeId, u8), LowerError> {
    let mut current = id;
    let mut depth = Depth::ROOT;
    let mut edges: u8 = 0;
    // Bound: `depth.descend()` succeeds at most `MAX_TYPE_NESTING` times.
    while let Some(next) = transparent_inner(model, current) {
        depth = depth.descend().map_err(|_err| LowerError::NestingTooDeep)?;
        edges = edges.saturating_add(1);
        current = next;
    }
    Ok((current, edges))
}

/// Unwraps transparent container wrappers without unwrapping `Compact<T>`.
pub(crate) fn unwrap_container(model: &Model<'_>, id: TypeId) -> Result<(TypeId, u8), LowerError> {
    let mut current = id;
    let mut depth = Depth::ROOT;
    let mut edges: u8 = 0;
    // Bound: `depth.descend()` succeeds at most `MAX_TYPE_NESTING` times.
    while let Some(next) = transparent_container_inner(model, current) {
        depth = depth.descend().map_err(|_err| LowerError::NestingTooDeep)?;
        edges = edges.saturating_add(1);
        current = next;
    }
    Ok((current, edges))
}

/// Returns whether `id` (after unwrapping transparent containers, but NOT `Compact`) is a raw
/// `Vec<u8>` byte sequence represented directly as `BtSlice`.
pub(crate) fn is_raw_byte_sequence(model: &Model<'_>, id: TypeId) -> Result<bool, LowerError> {
    let (unwrapped, _) = unwrap_container(model, id)?;
    let Some(ty) = model.type_by_id(unwrapped) else { return Err(LowerError::Malformed) };
    let TypeDef::Sequence(elem) = ty.source.type_def else { return Ok(false) };
    let Some(elem_ty) = model.type_by_id(elem) else { return Err(LowerError::Malformed) };
    Ok(!elem_ty.has_path() && elem_ty.source.type_def == TypeDef::Primitive(Primitive::U8))
}

/// Returns whether `id` (after unwrapping transparent containers) is a UTF-8 `str` primitive
/// represented directly as `BtSlice`.
pub(crate) fn is_string_type(model: &Model<'_>, id: TypeId) -> Result<bool, LowerError> {
    let (unwrapped, _) = unwrap_container(model, id)?;
    let Some(ty) = model.type_by_id(unwrapped) else { return Err(LowerError::Malformed) };
    Ok(!ty.has_path() && ty.source.type_def == TypeDef::Primitive(Primitive::Str))
}

/// Matches a standard `Option<T>` enum (`path == ["Option"]`, `None` unit + `Some(T)`).
pub(crate) fn match_option(model: &Model<'_>, id: TypeId) -> Option<OptionParts> {
    let ty = model.type_by_id(id)?;
    if ty.path.as_slice() != [b"Option".as_slice()] {
        return None;
    }
    let TypeDef::Variant(variants) = ty.source.type_def else { return None };
    if variants.len() != 2 {
        return None;
    }
    let mut none_index = None;
    let mut some = None;
    for variant in &variants {
        let Ok(variant) = variant else { return None };
        if variant.name == b"None" && variant.fields.is_empty() {
            none_index = Some(variant.index);
        } else if variant.name == b"Some" {
            let mut fields = variant.fields.iter();
            let (Some(Ok(field)), None) = (fields.next(), fields.next()) else { return None };
            some = Some((variant.index, field.ty));
        } else {
            return None;
        }
    }
    let (Some(none_index), Some((some_index, some_ty))) = (none_index, some) else {
        return None;
    };
    Some(OptionParts { none_index, some_index, some_ty })
}

/// Matches a standard `Result<T, E>` enum (`path == ["Result"]`, `Ok(T)` + `Err(E)`).
pub(crate) fn match_result(model: &Model<'_>, id: TypeId) -> Option<ResultParts> {
    let ty = model.type_by_id(id)?;
    if ty.path.as_slice() != [b"Result".as_slice()] {
        return None;
    }
    let TypeDef::Variant(variants) = ty.source.type_def else { return None };
    if variants.len() != 2 {
        return None;
    }
    let mut ok = None;
    let mut error_branch = None;
    for variant in &variants {
        let Ok(variant) = variant else { return None };
        let mut fields = variant.fields.iter();
        let (Some(Ok(field)), None) = (fields.next(), fields.next()) else { return None };
        if variant.name == b"Ok" {
            ok = Some((variant.index, field.ty));
        } else if variant.name == b"Err" {
            error_branch = Some((variant.index, field.ty));
        } else {
            return None;
        }
    }
    let (Some((ok_index, ok_ty)), Some((err_index, err_ty))) = (ok, error_branch) else {
        return None;
    };
    Some(ResultParts { ok_index, err_index, ok_ty, err_ty })
}

/// Returns whether `id` is a fieldless variant enum (including empty uninhabited enums), excluding
/// `Era` and `Option<T>`.
pub(crate) fn is_fieldless_variant(model: &Model<'_>, id: TypeId) -> Result<bool, LowerError> {
    if match_builtin(model, id).is_some() || match_option(model, id).is_some() {
        return Ok(false);
    }
    let Some(ty) = model.type_by_id(id) else { return Err(LowerError::Malformed) };
    let TypeDef::Variant(variants) = ty.source.type_def else { return Ok(false) };
    for variant in &variants {
        let variant = variant.map_err(|_err| LowerError::Malformed)?;
        for field in &variant.fields {
            let field = field.map_err(|_err| LowerError::Malformed)?;
            if model.type_carries_data(field.ty).map_err(|_err| LowerError::Malformed)? {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// Unwraps single-field transaction extension wrapper structs (such as `CheckMortality(Era)`,
/// `CheckNonce(Compact<u32>)`, `ChargeTransactionPaymentWrapper(ChargeTransactionPayment(..))`,
/// `CheckMetadataHash { mode }`) while stopping at base types and domain newtypes wrapping
/// bare primitives or arrays.
pub(crate) fn unwrap_extension_explicit<'metadata>(
    model: &Model<'metadata>,
    id: TypeId,
) -> Result<UnwrappedExtension<'metadata>, LowerError> {
    let mut current = id;
    let mut field_name = None;
    let mut edges: u8 = 0;
    let mut depth = Depth::ROOT;
    // Bound: `depth.descend()` succeeds at most `MAX_TYPE_NESTING` times.
    loop {
        if match_builtin(model, current).is_some() {
            break;
        }
        let Some(ty) = model.type_by_id(current) else { return Err(LowerError::Malformed) };
        let TypeDef::Composite(fields) = ty.source.type_def else { break };
        let found = single_data_carrying_field(model, &fields)?;
        let Some(sole) = found else { break };
        let is_outer = edges == 0;
        let Some(inner) = model.type_by_id(sole.ty) else { return Err(LowerError::Malformed) };
        let wraps_raw_leaf = matches!(
            inner.source.type_def,
            TypeDef::Primitive(_) | TypeDef::Array { len: _, ty: _ }
        );
        if !is_outer && wraps_raw_leaf {
            break;
        }
        depth = depth.descend().map_err(|_err| LowerError::NestingTooDeep)?;
        edges = edges.saturating_add(1);
        if let Some(name) = sole.name {
            field_name = Some(name);
        }
        current = sole.ty;
    }
    Ok(UnwrappedExtension { ty: current, field_name, edges })
}

/// Sole data-carrying field of a composite: optional upstream name and type id.
struct SoleField<'metadata> {
    /// Upstream field name, if named.
    name: Option<&'metadata [u8]>,
    /// Field type id.
    ty: TypeId,
}

/// Returns the sole data-carrying field of `fields`, or `None` when there are zero or multiple.
fn single_data_carrying_field<'metadata>(
    model: &Model<'metadata>,
    fields: &bittensor_metadata::registry::field::Fields<'metadata>,
) -> Result<Option<SoleField<'metadata>>, LowerError> {
    let mut found = None;
    for field in fields {
        let field = field.map_err(|_err| LowerError::Malformed)?;
        if !model.type_carries_data(field.ty).map_err(|_err| LowerError::Malformed)? {
            continue;
        }
        if found.is_some() {
            return Ok(None);
        }
        found = Some(SoleField { name: field.name, ty: field.ty });
    }
    Ok(found)
}

/// Returns the wide-integer base C type name for `primitive`, if it is 128-bit or 256-bit.
pub(crate) const fn wide_c_name(primitive: Primitive) -> Option<&'static str> {
    match primitive {
        Primitive::U128 => Some("BtU128"),
        Primitive::I128 => Some("BtI128"),
        Primitive::U256 => Some("BtU256"),
        Primitive::I256 => Some("BtI256"),
        Primitive::Bool
        | Primitive::Char
        | Primitive::Str
        | Primitive::U8
        | Primitive::U16
        | Primitive::U32
        | Primitive::U64
        | Primitive::I8
        | Primitive::I16
        | Primitive::I32
        | Primitive::I64 => None,
    }
}

/// Returns the short `PascalCase` name of `primitive` for generic type composition.
pub(crate) const fn primitive_short_pascal(primitive: Primitive) -> &'static str {
    match primitive {
        Primitive::Bool => "Bool",
        Primitive::Char => "Char",
        Primitive::Str => "Str",
        Primitive::U8 => "U8",
        Primitive::U16 => "U16",
        Primitive::U32 => "U32",
        Primitive::U64 => "U64",
        Primitive::U128 => "U128",
        Primitive::U256 => "U256",
        Primitive::I8 => "I8",
        Primitive::I16 => "I16",
        Primitive::I32 => "I32",
        Primitive::I64 => "I64",
        Primitive::I128 => "I128",
        Primitive::I256 => "I256",
    }
}
