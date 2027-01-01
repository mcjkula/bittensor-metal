//! Every header type that has a Rust mirror against that mirror's layout, every value/bit/carrier
//! field offset, and every M1-M9 header macro against the Rust item it describes.

use std::ffi::CStr;
use std::fmt::Write as _;
use std::mem::offset_of;

use bittensor_c::crypto::account_ids::{AccountId32, AccountId32Slice, PureAccountLocation};
use bittensor_c::crypto::ecdsa::{EcdsaPrivateKey, EcdsaPublicKey, EcdsaSignature, H256};
use bittensor_c::crypto::ed25519::{Ed25519PublicKey, Ed25519Seed, Ed25519Signature};
use bittensor_c::crypto::falcon::{
    Falcon512PublicKey, Falcon512SecretKey, Falcon512Signature, Falcon1024PublicKey,
    Falcon1024SecretKey, Falcon1024Signature, FalconSeed,
};
use bittensor_c::crypto::mldsa::{
    MlDsa65Mu, MlDsa65PublicKey, MlDsa65Randomness, MlDsa65SecretKey, MlDsa65Seed,
    MlDsa65Signature, MlDsa65Tr,
};
use bittensor_c::crypto::mldsa44::{
    MlDsa44Mu, MlDsa44PublicKey, MlDsa44Randomness, MlDsa44SecretKey, MlDsa44Seed,
    MlDsa44Signature, MlDsa44Tr,
};
use bittensor_c::crypto::mldsa87::{
    MlDsa87Mu, MlDsa87PublicKey, MlDsa87Signature, MlDsa87Tr,
};
use bittensor_c::crypto::p384::{P384Prehash, P384PrivateKey, P384PublicKey, P384Signature};
use bittensor_c::crypto::slhdsa::{
    SlhDsaShake128sPublicKey, SlhDsaShake128sRandomness, SlhDsaShake128sSecretKey,
    SlhDsaShake128sSeed, SlhDsaShake128sSignature,
};
use bittensor_c::crypto::sr25519::{
    ChainCode, Sr25519Keypair, Sr25519MiniSecret, Sr25519PublicKey, Sr25519SignInput,
    Sr25519Signature, Sr25519SigningEntropy,
};
use bittensor_c::crypto::words::{Bip39EnglishWordRange, Bip39Seed};
use bittensor_c::evm::transaction::{
    EvmEip1559Transaction, EvmEip2930Transaction, EvmEip7702Transaction, EvmLegacyTransaction,
};
use bittensor_c::evm::{
    H160, H160Slice, H256Slice, OptionalH160, PUBLIC_KEY_BYTES as EVM_PUBLIC_KEY_BYTES, SizeSlice,
};
use bittensor_c::metadata::cursor::{
    PROOF_EXTENSION_CURSOR_BYTES, ProofExtensionCursor, TYPE_PATH_CURSOR_BYTES, TypePathCursor,
    VALUE_CURSOR_BYTES, VALUE_ENCODER_CURSOR_BYTES, ValueCursor, ValueEncoderCursor,
};
use bittensor_c::metadata::encoder::BitSequenceInput;
use bittensor_c::metadata::generate::{MetadataProofInput, MetadataProofTypeInput};
use bittensor_c::metadata::node::{
    BitSequence, BitSequenceFormat, CursorNode, CursorNodeMutSlice, Primitive as CPrimitive,
    ValueNode,
};
use bittensor_c::metadata::proof_transaction::{
    ProofTransactionExtension, ProofTransactionExtrinsicMetadata,
};
use bittensor_c::metadata::query::{
    MetadataCall, MetadataConstant, MetadataRuntimeApiMethod, MetadataStorageEntry,
    MetadataViewFunction,
};
use bittensor_c::rpc::btauth::{
    BtauthDecodedHeaders, BtauthHashedEnvelopeInput, BtauthRequest, BtauthVerifyRequest,
};
use bittensor_c::rpc::evm::{BlockNumberOrHash, EvmCall};
use bittensor_c::rpc::response::{Notification, Response, RpcError};
use bittensor_c::rpc::results::{
    DISPATCH_CLASS_MANDATORY, DISPATCH_CLASS_NORMAL, DISPATCH_CLASS_OPERATIONAL, OptionalH256,
    OptionalStorageValueExtent, RuntimeDispatch, RuntimeVersion, SystemProperties,
};
use bittensor_c::rpc::sequences::{
    Block, H256MutSlice, Header, OptionalBlock, OptionalHeader, ReadProof, StorageChange,
    StorageChangeExtent, StorageChangeMutSlice,
};
use bittensor_c::runtime::RuntimeTransaction;
use bittensor_c::runtime::construction::{
    RuntimeTransactionExtension, RuntimeTransactionExtensionSlice,
};
use bittensor_c::runtime::extrinsics_root::{STATE_VERSION_V0, STATE_VERSION_V1};
use bittensor_c::runtime::grandpa::{
    GrandpaAuthoritySet, GrandpaTarget, GrandpaVerifiedJustification, GrandpaVerifiedWarpProof,
};
use bittensor_c::runtime::header::{
    DIGEST_CONSENSUS, DIGEST_CURSOR_BYTES, DIGEST_OTHER, DIGEST_PRE_RUNTIME,
    DIGEST_RUNTIME_ENVIRONMENT_UPDATED, DIGEST_SEAL, RuntimeDigestCursor, RuntimeDigestItem,
    RuntimeHeaderView,
};
use bittensor_c::runtime::mortality::{
    RuntimeEra, RuntimeEraBirth, RuntimeEraInput, RuntimeOptionalEra,
};
use bittensor_c::runtime::walk::{EXTRINSIC_CURSOR_BYTES, ExtrinsicCursor, ExtrinsicPart};
use bittensor_c::scale::sequences::{
    BoolMutSlice, BoolSlice, I8MutSlice, I8Slice, I16MutSlice, I16Slice, I32MutSlice, I32Slice,
    I64MutSlice, I64Slice, I128MutSlice, I128Slice, I256MutSlice, I256Slice, U16MutSlice, U16Slice,
    U32MutSlice, U32Slice, U64MutSlice, U64Slice, U128MutSlice, U128Slice, U256MutSlice, U256Slice,
};
use bittensor_c::scale::{I128, I256, U128, U256};
use bittensor_c::shield::bounds::{
    ShieldTransactionAuthority, ShieldTransactionBounds, ShieldTransactionBoundsInput,
};
use bittensor_c::shield::seal::ShieldProofInput;
use bittensor_c::shield::{
    ShieldDecapsulationKey, ShieldEncapsulationKey, ShieldEncryptSeed, ShieldKeygenSeed,
    ShieldOuterTransactionInput, ShieldTransactionMeasurement,
};
use bittensor_c::slice::{
    ByteSequenceExtent, MutSlice, OptionalSlice, OptionalSliceMutSlice, Scratch, SizeMutSlice,
    Slice, SliceSlice,
};
use bittensor_c::status::{Status, bt_status_name, bt_version};
use bittensor_c::subtensor::authorization::{
    Falcon512SignerAddress, Falcon1024SignerAddress, FalconRandomness, HashedCommitment,
    HashedDescriptor, HashedMessageEnvelope, HashedSignerAddress, HashedSigningAuthority,
    HashedVerifyAuthority, MlDsa65SignerAddress, MlDsa65SigningInput, PqAuthority, PqCommitment,
    PqDescriptor, PqSignRequest, SubtensorDerivedSeed, SubtensorMasterSeed,
};
use bittensor_c::subtensor::call_preimage::{
    CALL_PREIMAGE_CURSOR_BYTES, CallPreimageCursor, CallPreimageRelation, CallPreimageView,
};
use bittensor_c::subtensor::evm_aliases::EvmAccountBinding;
use bittensor_c::subtensor::grandpa::{
    SubtensorGrandpaAuthoritySet, SubtensorGrandpaVerifiedWarpProof,
};
use bittensor_c::subtensor::pq_keys::extrinsic::SubtensorExtrinsicBody;
use bittensor_c::subtensor::pq_keys::{CKeyCommitment, SubtensorMigratedPayload};
use bittensor_c::subtensor::signing_transaction::profile::{
    SigningHashedAuthority, SigningPqAuthority,
};
use bittensor_c::subtensor::signing_transaction::{
    CallPreimageInput, CallPreimageInputSlice, MortalityView, SigningTransactionInput,
    SigningTransactionMeasurement,
};
use bittensor_c::subtensor::versioned_order::{
    VERSIONED_ORDER_ALIGNMENT, VERSIONED_ORDER_BYTES, VersionedOrder,
};
use bittensor_c::subtensor::weights::{Constraint, NetUid, NetUidStorageIndex};
use bittensor_c::timelock::weights::{UidMutSlice, UidSlice, WeightMutSlice, WeightSlice};
use bittensor_c::timelock::{
    DrandPublicKey, DrandPulse, DrandRandomness, DrandSignature, EncryptionEntropy,
};
use bittensor_crypto::hash::{BLAKE2_128_BYTES, BLAKE2_256_BYTES, TWOX_64_BYTES};
use bittensor_crypto::secp256k1::ecdsa;
use bittensor_crypto::ss58;
use bittensor_crypto::{bip39, ed25519, sr25519};
use bittensor_metadata::registry::bits::{BitOrder, BitStore};
use bittensor_metadata::value::CompactKind;
use bittensor_rpc::response::results::DispatchClass;
use bittensor_runtime::extrinsic::{MAX_SIGNING_MESSAGE_BYTES, SUBSTRATE};
use bittensor_scale::compact::MAX_ENCODED_BYTES;
use bittensor_scale::primitive::{U128_BYTES, U256_BYTES};
use bittensor_shield::{aead as shield_aead, kem as shield_kem};
use bittensor_subtensor::versioned_order::{MULTISIGNATURE_BYTES, SigningForm};
use bittensor_timelock::aes_gcm;
use bittensor_timelock::bls12_381::field::{FP_BYTES, FR_BYTES};
use bittensor_timelock::bls12_381::group::g2;
use bittensor_timelock::quicknet;
use bittensor_weights::{Uid, Weight};
use header_binding::header;

/// One header type's size and alignment and its mirror's.
macro_rules! layouts {
    ($($c:ty => $rust:ty;)*) => {
        [$((stringify!($c), size_of::<$c>(), align_of::<$c>(), size_of::<$rust>(), align_of::<$rust>()),)*]
    };
}

/// Rounds `value` up to a multiple of `align` (a power of two).
const fn align_up(value: usize, align: usize) -> usize {
    (value + align - 1) & !(align - 1)
}

/// Every `BT_STATUS_` macro and the status it names.
const STATUSES: [(u32, Status); 77] = [
    (header::BT_STATUS_OK, Status::Ok),
    (header::BT_STATUS_INVALID_ARGUMENT, Status::InvalidArgument),
    (header::BT_STATUS_OVERLAPPING_RANGES, Status::OverlappingRanges),
    (header::BT_STATUS_OUTPUT_TOO_SMALL, Status::OutputTooSmall),
    (header::BT_STATUS_INSUFFICIENT_SCRATCH, Status::InsufficientScratch),
    (header::BT_STATUS_INSUFFICIENT_WORKSPACE, Status::InsufficientWorkspace),
    (header::BT_STATUS_MISALIGNED_BUFFER, Status::MisalignedBuffer),
    (header::BT_STATUS_CONSUMED, Status::Consumed),
    (header::BT_STATUS_SCALE_END_OF_INPUT, Status::ScaleEndOfInput),
    (header::BT_STATUS_SCALE_MALFORMED, Status::ScaleMalformed),
    (header::BT_STATUS_CRYPTO_MALFORMED, Status::CryptoMalformed),
    (header::BT_STATUS_CRYPTO_SOFT_KEY_IN_PATH, Status::CryptoSoftKeyInPath),
    (header::BT_STATUS_CRYPTO_VERIFICATION_FAILED, Status::CryptoVerificationFailed),
    (header::BT_STATUS_CRYPTO_SIGNATORIES_OUT_OF_ORDER, Status::CryptoSignatoriesOutOfOrder),
    (header::BT_STATUS_CRYPTO_DUPLICATE_SIGNATORY, Status::CryptoDuplicateSignatory),
    (header::BT_STATUS_TIMELOCK_INVALID_ROUND, Status::TimelockInvalidRound),
    (header::BT_STATUS_TIMELOCK_MALFORMED, Status::TimelockMalformed),
    (header::BT_STATUS_TIMELOCK_VERIFICATION_FAILED, Status::TimelockVerificationFailed),
    (header::BT_STATUS_TIMELOCK_AUTHENTICATION_FAILED, Status::TimelockAuthenticationFailed),
    (header::BT_STATUS_TIMELOCK_FULL_IDENT_MISMATCH, Status::TimelockFullIdentMismatch),
    (header::BT_STATUS_TIMELOCK_ARITHMETIC_FAILED, Status::TimelockArithmeticFailed),
    (header::BT_STATUS_TIMELOCK_INVALID_SCALAR, Status::TimelockInvalidScalar),
    (header::BT_STATUS_SHIELD_INVALID_KEY, Status::ShieldInvalidKey),
    (header::BT_STATUS_SHIELD_CIPHERTEXT_MALFORMED, Status::ShieldCiphertextMalformed),
    (header::BT_STATUS_SHIELD_AUTHENTICATION_FAILED, Status::ShieldAuthenticationFailed),
    (header::BT_STATUS_SHIELD_KEY_HASH_MISMATCH, Status::ShieldKeyHashMismatch),
    (header::BT_STATUS_SHIELD_KEY_EXPIRED, Status::ShieldKeyExpired),
    (header::BT_STATUS_SHIELD_NONCE_MISMATCH, Status::ShieldNonceMismatch),
    (header::BT_STATUS_SHIELD_VALIDITY_MISMATCH, Status::ShieldValidityMismatch),
    (header::BT_STATUS_METADATA_MALFORMED, Status::MetadataMalformed),
    (header::BT_STATUS_METADATA_UNSUPPORTED_VERSION, Status::MetadataUnsupportedVersion),
    (header::BT_STATUS_METADATA_HASH_MISMATCH, Status::MetadataHashMismatch),
    (header::BT_STATUS_METADATA_UNKNOWN_OBJECT, Status::MetadataUnknownObject),
    (header::BT_STATUS_METADATA_TYPE_NOT_VARIANT, Status::MetadataTypeNotVariant),
    (header::BT_STATUS_METADATA_UNKNOWN_VARIANT, Status::MetadataUnknownVariant),
    (header::BT_STATUS_METADATA_STORAGE_ABSENT, Status::MetadataStorageAbsent),
    (header::BT_STATUS_METADATA_NESTING_TOO_DEEP, Status::MetadataNestingTooDeep),
    (header::BT_STATUS_METADATA_PROOF_INCOMPLETE, Status::MetadataProofIncomplete),
    (header::BT_STATUS_RUNTIME_UNKNOWN_CALL, Status::RuntimeUnknownCall),
    (header::BT_STATUS_RUNTIME_UNKNOWN_STORAGE_ENTRY, Status::RuntimeUnknownStorageEntry),
    (header::BT_STATUS_RUNTIME_UNKNOWN_API_METHOD, Status::RuntimeUnknownApiMethod),
    (header::BT_STATUS_RUNTIME_UNKNOWN_CONSTANT, Status::RuntimeUnknownConstant),
    (header::BT_STATUS_RUNTIME_UNKNOWN_TYPE, Status::RuntimeUnknownType),
    (header::BT_STATUS_RUNTIME_UNKNOWN_VIEW_FUNCTION, Status::RuntimeUnknownViewFunction),
    (
        header::BT_STATUS_RUNTIME_UNKNOWN_TRANSACTION_EXTENSION,
        Status::RuntimeUnknownTransactionExtension,
    ),
    (header::BT_STATUS_RUNTIME_OPAQUE_STORAGE_KEY, Status::RuntimeOpaqueStorageKey),
    (header::BT_STATUS_RUNTIME_ENCODE_MISMATCH, Status::RuntimeEncodeMismatch),
    (header::BT_STATUS_RUNTIME_DECODE_MALFORMED, Status::RuntimeDecodeMalformed),
    (
        header::BT_STATUS_RUNTIME_UNSUPPORTED_EXTRINSIC_VERSION,
        Status::RuntimeUnsupportedExtrinsicVersion,
    ),
    (header::BT_STATUS_RUNTIME_NESTING_TOO_DEEP, Status::RuntimeNestingTooDeep),
    (header::BT_STATUS_RUNTIME_METADATA_MISMATCH, Status::RuntimeMetadataMismatch),
    (header::BT_STATUS_EVM_INVALID_INPUT, Status::EvmInvalidInput),
    (header::BT_STATUS_EVM_INVALID_SIGNATURE, Status::EvmInvalidSignature),
    (header::BT_STATUS_EVM_TRANSACTION_MALFORMED, Status::EvmTransactionMalformed),
    (header::BT_STATUS_EVM_UNSUPPORTED_TRANSACTION_TYPE, Status::EvmUnsupportedTransactionType),
    (header::BT_STATUS_RPC_JSON_MALFORMED, Status::RpcJsonMalformed),
    (header::BT_STATUS_RPC_NESTING_TOO_DEEP, Status::RpcNestingTooDeep),
    (header::BT_STATUS_RPC_ID_MISMATCH, Status::RpcIdMismatch),
    (header::BT_STATUS_RPC_INVALID_ENVELOPE, Status::RpcInvalidEnvelope),
    (header::BT_STATUS_RPC_RESULT_MALFORMED, Status::RpcResultMalformed),
    (header::BT_STATUS_SUBTENSOR_WEIGHT_VEC_NOT_EQUAL_SIZE, Status::SubtensorWeightVecNotEqualSize),
    (header::BT_STATUS_SUBTENSOR_DUPLICATE_UIDS, Status::SubtensorDuplicateUids),
    (header::BT_STATUS_SUBTENSOR_MAX_WEIGHT_EXCEEDED, Status::SubtensorMaxWeightExceeded),
    (header::BT_STATUS_SUBTENSOR_WEIGHT_VEC_LENGTH_IS_LOW, Status::SubtensorWeightVecLengthIsLow),
    (header::BT_STATUS_SUBTENSOR_INVALID_MECHANISM, Status::SubtensorInvalidMechanism),
    (header::BT_STATUS_SUBTENSOR_INVALID_NETUID, Status::SubtensorInvalidNetuid),
    (header::BT_STATUS_SUBTENSOR_BLOCK_HASH_MISMATCH, Status::SubtensorBlockHashMismatch),
    (header::BT_STATUS_SUBTENSOR_ERA_BIRTH_MISMATCH, Status::SubtensorEraBirthMismatch),
    (header::BT_STATUS_SUBTENSOR_GENESIS_HASH_MISMATCH, Status::SubtensorGenesisHashMismatch),
    (
        header::BT_STATUS_SUBTENSOR_CALL_PREIMAGE_METADATA_MISMATCH,
        Status::SubtensorCallPreimageMetadataMismatch,
    ),
    (
        header::BT_STATUS_SUBTENSOR_CALL_PREIMAGE_ROOT_MISMATCH,
        Status::SubtensorCallPreimageRootMismatch,
    ),
    (header::BT_STATUS_SUBTENSOR_CALL_PREIMAGE_UNRELATED, Status::SubtensorCallPreimageUnrelated),
    (header::BT_STATUS_SUBTENSOR_CALL_PREIMAGE_DUPLICATE, Status::SubtensorCallPreimageDuplicate),
    (
        header::BT_STATUS_SUBTENSOR_CALL_PREIMAGE_HASH_COLLISION,
        Status::SubtensorCallPreimageHashCollision,
    ),
    (header::BT_STATUS_SUBTENSOR_VERSIONED_ORDER_INVALID, Status::SubtensorVersionedOrderInvalid),
    (
        header::BT_STATUS_SUBTENSOR_VERSIONED_ORDER_SIGNER_MISMATCH,
        Status::SubtensorVersionedOrderSignerMismatch,
    ),
    (
        header::BT_STATUS_SUBTENSOR_UNSUPPORTED_VERSIONED_ORDER_VARIANT,
        Status::SubtensorUnsupportedVersionedOrderVariant,
    ),
];

#[test]
fn every_mirror_has_its_header_type_layout() {
    let layouts = layouts! {
        header::BtSlice => Slice;
        header::BtMutSlice => MutSlice;
        header::BtScratch => Scratch;
        header::BtSliceSlice => SliceSlice;
        header::BtOptionalSlice => OptionalSlice;
        header::BtOptionalSliceMutSlice => OptionalSliceMutSlice;
        header::BtSizeMutSlice => SizeMutSlice;
        header::BtByteSequenceExtent => ByteSequenceExtent;
        header::BtU128 => U128;
        header::BtU256 => U256;
        header::BtI128 => I128;
        header::BtI256 => I256;
        header::BtBoolSlice => BoolSlice;
        header::BtBoolMutSlice => BoolMutSlice;
        header::BtU16MutSlice => U16MutSlice;
        header::BtU32Slice => U32Slice;
        header::BtU32MutSlice => U32MutSlice;
        header::BtU64Slice => U64Slice;
        header::BtU64MutSlice => U64MutSlice;
        header::BtU128Slice => U128Slice;
        header::BtU128MutSlice => U128MutSlice;
        header::BtU256Slice => U256Slice;
        header::BtU256MutSlice => U256MutSlice;
        header::BtI8Slice => I8Slice;
        header::BtI8MutSlice => I8MutSlice;
        header::BtI16Slice => I16Slice;
        header::BtI16MutSlice => I16MutSlice;
        header::BtI32Slice => I32Slice;
        header::BtI32MutSlice => I32MutSlice;
        header::BtI64Slice => I64Slice;
        header::BtI64MutSlice => I64MutSlice;
        header::BtI128Slice => I128Slice;
        header::BtI128MutSlice => I128MutSlice;
        header::BtI256Slice => I256Slice;
        header::BtI256MutSlice => I256MutSlice;
        header::BtAccountId32 => AccountId32;
        header::BtAccountId32Slice => AccountId32Slice;
        header::BtPureAccountLocation => PureAccountLocation;
        header::BtEd25519Seed => Ed25519Seed;
        header::BtEd25519PublicKey => Ed25519PublicKey;
        header::BtEd25519Signature => Ed25519Signature;
        header::BtSr25519MiniSecret => Sr25519MiniSecret;
        header::BtSr25519Keypair => Sr25519Keypair;
        header::BtSr25519SignInput => Sr25519SignInput;
        header::BtSr25519SigningEntropy => Sr25519SigningEntropy;
        header::BtSr25519PublicKey => Sr25519PublicKey;
        header::BtSr25519Signature => Sr25519Signature;
        header::BtChainCode => ChainCode;
        header::BtEcdsaPrivateKey => EcdsaPrivateKey;
        header::BtEcdsaSignature => EcdsaSignature;
        header::BtH256 => H256;
        header::BtBip39EnglishWordRange => Bip39EnglishWordRange;
        header::BtDrandPublicKey => DrandPublicKey;
        header::BtDrandSignature => DrandSignature;
        header::BtDrandRandomness => DrandRandomness;
        header::BtDrandPulse => DrandPulse;
        header::BtTimelockEncryptionEntropy => EncryptionEntropy;
        header::BtUid => Uid;
        header::BtUidSlice => UidSlice;
        header::BtUidMutSlice => UidMutSlice;
        header::BtWeight => Weight;
        header::BtWeightSlice => WeightSlice;
        header::BtWeightMutSlice => WeightMutSlice;
        header::BtShieldEncapsulationKey => ShieldEncapsulationKey;
        header::BtShieldDecapsulationKey => ShieldDecapsulationKey;
        header::BtShieldKeygenSeed => ShieldKeygenSeed;
        header::BtShieldEncryptSeed => ShieldEncryptSeed;
        header::BtShieldOuterTransactionInput => ShieldOuterTransactionInput;
        header::BtShieldProofInput => ShieldProofInput;
        header::BtShieldTransactionMeasurement => ShieldTransactionMeasurement;
        header::BtBitSequenceFormat => BitSequenceFormat;
        header::BtBitSequence => BitSequence;
        header::BtBitSequenceInput => BitSequenceInput;
        header::BtPrimitive => CPrimitive;
        header::BtValueNode => ValueNode;
        header::BtCursorNode => CursorNode;
        header::BtCursorNodeMutSlice => CursorNodeMutSlice;
        header::BtValueCursor => ValueCursor;
        header::BtValueEncoderCursor => ValueEncoderCursor;
        header::BtTypePathCursor => TypePathCursor;
        header::BtMetadataProofTransactionExtensionCursor => ProofExtensionCursor;
        header::BtMetadataProofInput => MetadataProofInput;
        header::BtMetadataProofTypeInput => MetadataProofTypeInput;
        header::BtMetadataCall => MetadataCall;
        header::BtMetadataStorageEntry => MetadataStorageEntry;
        header::BtMetadataConstant => MetadataConstant;
        header::BtMetadataRuntimeApiMethod => MetadataRuntimeApiMethod;
        header::BtMetadataViewFunction => MetadataViewFunction;
        header::BtMetadataProofTransactionExtrinsicMetadata => ProofTransactionExtrinsicMetadata;
        header::BtMetadataProofTransactionExtension => ProofTransactionExtension;
        header::BtRuntimeTransaction => RuntimeTransaction;
        header::BtRuntimeTransactionExtension => RuntimeTransactionExtension;
        header::BtRuntimeTransactionExtensionSlice => RuntimeTransactionExtensionSlice;
        header::BtRuntimeEraInput => RuntimeEraInput;
        header::BtRuntimeEraBirth => RuntimeEraBirth;
        header::BtRuntimeEra => RuntimeEra;
        header::BtRuntimeOptionalEra => RuntimeOptionalEra;
        header::BtExtrinsicPart => ExtrinsicPart;
        header::BtExtrinsicCursor => ExtrinsicCursor;
        header::BtRuntimeHeaderView => RuntimeHeaderView;
        header::BtRuntimeDigestItem => RuntimeDigestItem;
        header::BtRuntimeDigestCursor => RuntimeDigestCursor;
        header::BtGrandpaAuthoritySet => GrandpaAuthoritySet;
        header::BtGrandpaTarget => GrandpaTarget;
        header::BtGrandpaVerifiedJustification => GrandpaVerifiedJustification;
        header::BtGrandpaVerifiedWarpProof => GrandpaVerifiedWarpProof;
        header::BtSubtensorGrandpaAuthoritySet => SubtensorGrandpaAuthoritySet;
        header::BtSubtensorGrandpaVerifiedWarpProof => SubtensorGrandpaVerifiedWarpProof;
        header::BtNetUid => NetUid;
        header::BtNetUidStorageIndex => NetUidStorageIndex;
        header::BtWeightConstraint => Constraint;
        header::BtU16Slice => U16Slice;
        header::BtSubtensorSigningTransactionInput => SigningTransactionInput;
        header::BtSubtensorSigningTransactionMeasurement => SigningTransactionMeasurement;
        header::BtSubtensorSigningTransactionMortalityView => MortalityView;
        header::BtSubtensorCallPreimageInput => CallPreimageInput;
        header::BtSubtensorCallPreimageInputSlice => CallPreimageInputSlice;
        header::BtSubtensorCallPreimageCursor => CallPreimageCursor;
        header::BtSubtensorCallPreimageRelation => CallPreimageRelation;
        header::BtSubtensorCallPreimageView => CallPreimageView;
        header::BtSubtensorVersionedOrder => VersionedOrder;
        header::BtH160 => H160;
        header::BtH160Slice => H160Slice;
        header::BtH256Slice => H256Slice;
        header::BtSizeSlice => SizeSlice;
        header::BtOptionalH160 => OptionalH160;
        header::BtEvmLegacyTransaction => EvmLegacyTransaction;
        header::BtEvmEip2930Transaction => EvmEip2930Transaction;
        header::BtEvmEip1559Transaction => EvmEip1559Transaction;
        header::BtEvmEip7702Transaction => EvmEip7702Transaction;
        header::BtRpcResponse => Response;
        header::BtRpcNotification => Notification;
        header::BtRpcError => RpcError;
        header::BtRpcEvmCall => EvmCall;
        header::BtRpcBlockNumberOrHash => BlockNumberOrHash;
        header::BtRpcOptionalStorageValueExtent => OptionalStorageValueExtent;
        header::BtOptionalH256 => OptionalH256;
        header::BtRpcSystemProperties => SystemProperties;
        header::BtRpcRuntimeDispatch => RuntimeDispatch;
        header::BtRpcBtauthRequest => BtauthRequest;
        header::BtRpcRuntimeVersion => RuntimeVersion;
        header::BtRpcHeader => Header;
        header::BtRpcBlock => Block;
        header::BtRpcOptionalHeader => OptionalHeader;
        header::BtRpcOptionalBlock => OptionalBlock;
        header::BtH256MutSlice => H256MutSlice;
        header::BtRpcStorageChange => StorageChange;
        header::BtRpcStorageChangeMutSlice => StorageChangeMutSlice;
        header::BtRpcStorageChangeExtent => StorageChangeExtent;
        header::BtRpcReadProof => ReadProof;
        header::BtEcdsaPublicKey => EcdsaPublicKey;
        header::BtBip39Seed => Bip39Seed;
        header::BtMlDsa65Seed => MlDsa65Seed;
        header::BtMlDsa65Randomness => MlDsa65Randomness;
        header::BtMlDsa65PublicKey => MlDsa65PublicKey;
        header::BtMlDsa65SecretKey => MlDsa65SecretKey;
        header::BtMlDsa65Signature => MlDsa65Signature;
        header::BtMlDsa65Tr => MlDsa65Tr;
        header::BtMlDsa65Mu => MlDsa65Mu;
        header::BtMlDsa44Seed => MlDsa44Seed;
        header::BtMlDsa44Randomness => MlDsa44Randomness;
        header::BtMlDsa44PublicKey => MlDsa44PublicKey;
        header::BtMlDsa44SecretKey => MlDsa44SecretKey;
        header::BtMlDsa44Signature => MlDsa44Signature;
        header::BtMlDsa44Tr => MlDsa44Tr;
        header::BtMlDsa44Mu => MlDsa44Mu;
        header::BtMlDsa87PublicKey => MlDsa87PublicKey;
        header::BtMlDsa87Signature => MlDsa87Signature;
        header::BtMlDsa87Tr => MlDsa87Tr;
        header::BtMlDsa87Mu => MlDsa87Mu;
        header::BtSlhDsaShake128sSeed => SlhDsaShake128sSeed;
        header::BtSlhDsaShake128sRandomness => SlhDsaShake128sRandomness;
        header::BtSlhDsaShake128sPublicKey => SlhDsaShake128sPublicKey;
        header::BtSlhDsaShake128sSecretKey => SlhDsaShake128sSecretKey;
        header::BtSlhDsaShake128sSignature => SlhDsaShake128sSignature;
        header::BtP384PrivateKey => P384PrivateKey;
        header::BtP384PublicKey => P384PublicKey;
        header::BtP384Signature => P384Signature;
        header::BtP384Prehash => P384Prehash;
        header::BtKeyCommitment => CKeyCommitment;
        header::BtSubtensorMigratedPayload => SubtensorMigratedPayload;
        header::BtSubtensorExtrinsicBody => SubtensorExtrinsicBody;
        header::BtFalconSeed => FalconSeed;
        header::BtFalcon512PublicKey => Falcon512PublicKey;
        header::BtFalcon512SecretKey => Falcon512SecretKey;
        header::BtFalcon512Signature => Falcon512Signature;
        header::BtFalcon1024PublicKey => Falcon1024PublicKey;
        header::BtFalcon1024SecretKey => Falcon1024SecretKey;
        header::BtFalcon1024Signature => Falcon1024Signature;
        header::BtShieldTransactionBoundsInput => ShieldTransactionBoundsInput;
        header::BtShieldTransactionBounds => ShieldTransactionBounds;
        header::BtShieldTransactionAuthority => ShieldTransactionAuthority;
        header::BtSubtensorMasterSeed => SubtensorMasterSeed;
        header::BtSubtensorDerivedSeed => SubtensorDerivedSeed;
        header::BtSubtensorFalconRandomness => FalconRandomness;
        header::BtSubtensorHashedCommitment => HashedCommitment;
        header::BtSubtensorHashedDescriptor => HashedDescriptor;
        header::BtSubtensorHashedSignerAddress => HashedSignerAddress;
        header::BtSubtensorHashedMessageEnvelope => HashedMessageEnvelope;
        header::BtSubtensorPqCommitment => PqCommitment;
        header::BtSubtensorPqDescriptor => PqDescriptor;
        header::BtSubtensorMlDsa65SignerAddress => MlDsa65SignerAddress;
        header::BtSubtensorFalcon512SignerAddress => Falcon512SignerAddress;
        header::BtSubtensorFalcon1024SignerAddress => Falcon1024SignerAddress;
        header::BtSubtensorHashedSigningAuthority => HashedSigningAuthority;
        header::BtSubtensorHashedVerifyAuthority => HashedVerifyAuthority;
        header::BtSubtensorPqAuthority => PqAuthority;
        header::BtSubtensorPqSignRequest => PqSignRequest;
        header::BtSubtensorMlDsa65SigningInput => MlDsa65SigningInput;
        header::BtSubtensorEvmAccountBinding => EvmAccountBinding;
        header::BtSubtensorSigningHashedAuthority => SigningHashedAuthority;
        header::BtSubtensorSigningPqAuthority => SigningPqAuthority;
        header::BtRpcBtauthHashedEnvelopeInput => BtauthHashedEnvelopeInput;
        header::BtRpcBtauthDecodedHeaders => BtauthDecodedHeaders;
        header::BtRpcBtauthVerifyRequest => BtauthVerifyRequest;
    };
    for (name, c_size, c_align, rust_size, rust_align) in layouts {
        assert_eq!((c_size, c_align), (rust_size, rust_align), "{name}");
    }
    println!("header-binding: {} mirrors match their header layouts", layouts.len());
}

#[test]
fn value_carriers_bind_translated_c_layout() {
    assert_eq!(size_of::<header::BtValueNode>(), 40);
    assert_eq!(align_of::<header::BtValueNode>(), align_of::<header::BtPrimitive>());
    assert_eq!(offset_of!(header::BtValueNode, child_count), 0);
    assert_eq!(offset_of!(header::BtValueNode, kind), 4);
    assert_eq!(offset_of!(header::BtValueNode, __bindgen_anon_1), 5);
    assert_eq!(offset_of!(header::BtValueNode, __bindgen_anon_2), 8);
    assert_eq!(size_of::<header::BtValueNode__bindgen_ty_1>(), 2);
    assert_eq!(size_of::<header::BtValueNode__bindgen_ty_2>(), 32);

    assert_eq!(offset_of!(ValueNode, child_count), 0);
    assert_eq!(offset_of!(ValueNode, kind), 4);
    assert_eq!(offset_of!(ValueNode, detail), 5);
    assert_eq!(offset_of!(ValueNode, payload), 8);

    let slice_size = size_of::<header::BtSlice>();
    let expected_node_size = align_up(40 + 4 * slice_size + 5, align_of::<header::BtValueNode>());
    assert_eq!(size_of::<header::BtCursorNode>(), expected_node_size);
    assert_eq!(align_of::<header::BtCursorNode>(), align_of::<header::BtValueNode>());
    assert_eq!(offset_of!(header::BtCursorNode, value), 0);
    assert_eq!(offset_of!(header::BtCursorNode, encoded), 40);
    assert_eq!(offset_of!(header::BtCursorNode, field_name), 40 + slice_size);
    assert_eq!(offset_of!(header::BtCursorNode, type_name), 40 + 2 * slice_size);
    assert_eq!(offset_of!(header::BtCursorNode, variant_name), 40 + 3 * slice_size);
    assert_eq!(offset_of!(header::BtCursorNode, type_id), 40 + 4 * slice_size);
    assert_eq!(offset_of!(header::BtCursorNode, depth), 40 + 4 * slice_size + 4);

    assert_eq!(offset_of!(CursorNode, value), 0);
    assert_eq!(offset_of!(CursorNode, encoded), 40);
    assert_eq!(offset_of!(CursorNode, field_name), 40 + slice_size);
    assert_eq!(offset_of!(CursorNode, type_name), 40 + 2 * slice_size);
    assert_eq!(offset_of!(CursorNode, variant_name), 40 + 3 * slice_size);
    assert_eq!(offset_of!(CursorNode, type_id), 40 + 4 * slice_size);
    assert_eq!(offset_of!(CursorNode, depth), 40 + 4 * slice_size + 4);

    assert_eq!(size_of::<header::BtCursorNodeMutSlice>(), 2 * size_of::<usize>());
    assert_eq!(align_of::<header::BtCursorNodeMutSlice>(), align_of::<usize>());
    assert_eq!(offset_of!(header::BtCursorNodeMutSlice, ptr), 0);
    assert_eq!(offset_of!(header::BtCursorNodeMutSlice, len), size_of::<usize>());
    assert_eq!(offset_of!(CursorNodeMutSlice, ptr), 0);
    assert_eq!(offset_of!(CursorNodeMutSlice, len), size_of::<usize>());
}

#[test]
fn bit_sequence_format_binds_authored_constants_and_layout() {
    assert_eq!(size_of::<header::BtBitSequenceFormat>(), 2);
    assert_eq!(align_of::<header::BtBitSequenceFormat>(), 1);
    assert_eq!(offset_of!(header::BtBitSequenceFormat, store), 0);
    assert_eq!(offset_of!(header::BtBitSequenceFormat, order), 1);
    assert_eq!(offset_of!(BitSequenceFormat, store), 0);
    assert_eq!(offset_of!(BitSequenceFormat, order), 1);

    assert_eq!(header::BT_BIT_STORE_U8 as usize, BitStore::U8.byte_len() * 8);
    assert_eq!(header::BT_BIT_STORE_U16 as usize, BitStore::U16.byte_len() * 8);
    assert_eq!(header::BT_BIT_STORE_U32 as usize, BitStore::U32.byte_len() * 8);
    assert_eq!(header::BT_BIT_STORE_U64 as usize, BitStore::U64.byte_len() * 8);
    assert_eq!(header::BT_BIT_ORDER_LSB0, BitOrder::Lsb0 as u32);
    assert_eq!(header::BT_BIT_ORDER_MSB0, BitOrder::Msb0 as u32);
}

#[test]
fn zero_copy_c_carriers_match_their_core_representations() {
    assert_eq!(size_of::<header::BtSlice>(), size_of::<Slice>());
    assert_eq!(align_of::<header::BtSlice>(), align_of::<Slice>());
    assert_eq!(offset_of!(header::BtSlice, ptr), offset_of!(Slice, ptr));
    assert_eq!(offset_of!(header::BtSlice, len), offset_of!(Slice, len));

    assert_eq!(size_of::<header::BtRpcStorageChange>(), size_of::<StorageChange>());
    assert_eq!(align_of::<header::BtRpcStorageChange>(), align_of::<StorageChange>());
    assert_eq!(
        offset_of!(header::BtRpcStorageChange, block_index),
        offset_of!(StorageChange, block_index)
    );
    assert_eq!(
        offset_of!(header::BtRpcStorageChange, key_size),
        offset_of!(StorageChange, key_size)
    );
    assert_eq!(
        offset_of!(header::BtRpcStorageChange, value_size),
        offset_of!(StorageChange, value_size)
    );
    assert_eq!(
        offset_of!(header::BtRpcStorageChange, value_present),
        offset_of!(StorageChange, value_present)
    );
}

#[test]
fn every_status_macro_names_its_status() {
    for (value, status) in STATUSES {
        assert_eq!(value, status as u32, "{status:?}");
        assert_eq!(Status::try_from(value), Ok(status));
        let ptr = bt_status_name(value);
        assert!(!ptr.is_null(), "bt_status_name({value}) must be non-null");
        // SAFETY: `bt_status_name` returns a static NUL-terminated C string when non-null.
        let text = unsafe { CStr::from_ptr(ptr) }.to_str().expect("ASCII status name");
        assert!(text.starts_with("BT_STATUS_"), "{text}");
    }
    for unknown in [8_u32, 9, 12, 59, 73, 117, u32::MAX] {
        assert_eq!(Status::try_from(unknown), Err(bittensor_c::status::StatusError::UnknownStatus));
        assert!(bt_status_name(unknown).is_null());
    }
    println!("header-binding: {} status macros match", STATUSES.len());
}

#[test]
fn authored_c_header_constants_and_core_structs_match_declarations() {
    assert_eq!(header::BT_CRYPTO_BIP39_ENGLISH_WORD_COUNT, u32::from(bip39::WORD_COUNT));
    assert_eq!(
        CStr::from_bytes_with_nul(header::BT_CRYPTO_SR25519_SUBSTRATE_CONTEXT).unwrap().to_bytes(),
        SUBSTRATE
    );
    assert_eq!(u64::from(header::BT_EVAL_TIMELOCK_QUICKNET_GENESIS_TIME), quicknet::GENESIS_TIME);
    assert_eq!(u64::from(header::BT_EVAL_TIMELOCK_QUICKNET_PERIOD), quicknet::PERIOD);

    let mut quicknet_hex = String::with_capacity(quicknet::PUBLIC_KEY.len() * 2);
    for byte in quicknet::PUBLIC_KEY {
        write!(quicknet_hex, "{byte:02x}").unwrap();
    }
    assert_eq!(
        CStr::from_bytes_with_nul(header::BT_TIMELOCK_QUICKNET_PUBLIC_KEY_HEX).unwrap().to_bytes(),
        quicknet_hex.as_bytes()
    );

    assert_eq!(header::BT_VALUE_KIND_COMPOSITE, 0);
    assert_eq!(header::BT_VALUE_KIND_VARIANT, 1);
    assert_eq!(header::BT_VALUE_KIND_SEQUENCE, 2);
    assert_eq!(header::BT_VALUE_KIND_ARRAY, 3);
    assert_eq!(header::BT_VALUE_KIND_TUPLE, 4);
    assert_eq!(header::BT_VALUE_KIND_PRIMITIVE, 5);
    assert_eq!(header::BT_VALUE_KIND_COMPACT, 6);
    assert_eq!(header::BT_VALUE_KIND_BIT_SEQUENCE, 7);

    assert_eq!(header::BT_PRIMITIVE_KIND_BOOL, 0);
    assert_eq!(header::BT_PRIMITIVE_KIND_STRING, 1);
    assert_eq!(header::BT_PRIMITIVE_KIND_U8, 2);
    assert_eq!(header::BT_PRIMITIVE_KIND_U16, 3);
    assert_eq!(header::BT_PRIMITIVE_KIND_U32, 4);
    assert_eq!(header::BT_PRIMITIVE_KIND_U64, 5);
    assert_eq!(header::BT_PRIMITIVE_KIND_U128, 6);
    assert_eq!(header::BT_PRIMITIVE_KIND_U256, 7);
    assert_eq!(header::BT_PRIMITIVE_KIND_I8, 8);
    assert_eq!(header::BT_PRIMITIVE_KIND_I16, 9);
    assert_eq!(header::BT_PRIMITIVE_KIND_I32, 10);
    assert_eq!(header::BT_PRIMITIVE_KIND_I64, 11);
    assert_eq!(header::BT_PRIMITIVE_KIND_I128, 12);
    assert_eq!(header::BT_PRIMITIVE_KIND_I256, 13);
    assert_eq!(header::BT_PRIMITIVE_KIND_CHAR, 14);

    assert_eq!(header::BT_COMPACT_KIND_UNIT, CompactKind::Unit as u32);
    assert_eq!(header::BT_COMPACT_KIND_U8, CompactKind::U8 as u32);
    assert_eq!(header::BT_COMPACT_KIND_U16, CompactKind::U16 as u32);
    assert_eq!(header::BT_COMPACT_KIND_U32, CompactKind::U32 as u32);
    assert_eq!(header::BT_COMPACT_KIND_U64, CompactKind::U64 as u32);
    assert_eq!(header::BT_COMPACT_KIND_U128, CompactKind::U128 as u32);

    assert_eq!(header::BT_RPC_DISPATCH_CLASS_NORMAL, u32::from(DISPATCH_CLASS_NORMAL));
    assert_eq!(header::BT_RPC_DISPATCH_CLASS_OPERATIONAL, u32::from(DISPATCH_CLASS_OPERATIONAL));
    assert_eq!(header::BT_RPC_DISPATCH_CLASS_MANDATORY, u32::from(DISPATCH_CLASS_MANDATORY));
    assert_eq!(DispatchClass::Normal as u32, header::BT_RPC_DISPATCH_CLASS_NORMAL);
    assert_eq!(DispatchClass::Operational as u32, header::BT_RPC_DISPATCH_CLASS_OPERATIONAL);
    assert_eq!(DispatchClass::Mandatory as u32, header::BT_RPC_DISPATCH_CLASS_MANDATORY);

    assert_eq!(header::BT_SUBTENSOR_VERSIONED_ORDER_SIGNING_FORM_RAW, SigningForm::Raw as u32);
    assert_eq!(
        header::BT_SUBTENSOR_VERSIONED_ORDER_SIGNING_FORM_WRAPPED,
        SigningForm::Wrapped as u32
    );
    assert_eq!(
        header::BT_SUBTENSOR_VERSIONED_ORDER_SIGNING_FORM_READABLE,
        SigningForm::Readable as u32
    );
    assert_eq!(header::BT_SUBTENSOR_SIGNING_TRANSACTION_MORTALITY_IMMORTAL, 0);
    assert_eq!(header::BT_SUBTENSOR_SIGNING_TRANSACTION_MORTALITY_MORTAL, 1);
    assert_eq!(header::BT_SUBTENSOR_DERIVATION_ROLE_TRANSACTION, 0);

    assert_eq!(header::BT_RPC_BTAUTH_SCHEME_ED25519, 0);
    assert_eq!(header::BT_RPC_BTAUTH_SCHEME_SR25519, 1);
    assert_eq!(header::BT_RPC_BTAUTH_SCHEME_HASHED_SR25519, 2);
    assert_eq!(header::BT_RPC_BTAUTH_SCHEME_HASHED_ED25519, 3);

    assert_eq!(header::BT_EXTRINSIC_PART_ADDRESS, 0);
    assert_eq!(header::BT_EXTRINSIC_PART_SIGNATURE, 1);
    assert_eq!(header::BT_EXTRINSIC_PART_EXTENSION, 2);
    assert_eq!(header::BT_EXTRINSIC_PART_CALL, 3);

    assert_eq!(header::BT_RUNTIME_DIGEST_OTHER, u32::from(DIGEST_OTHER));
    assert_eq!(header::BT_RUNTIME_DIGEST_CONSENSUS, u32::from(DIGEST_CONSENSUS));
    assert_eq!(header::BT_RUNTIME_DIGEST_SEAL, u32::from(DIGEST_SEAL));
    assert_eq!(header::BT_RUNTIME_DIGEST_PRE_RUNTIME, u32::from(DIGEST_PRE_RUNTIME));
    assert_eq!(
        header::BT_RUNTIME_DIGEST_RUNTIME_ENVIRONMENT_UPDATED,
        u32::from(DIGEST_RUNTIME_ENVIRONMENT_UPDATED)
    );
    assert_eq!(header::BT_RUNTIME_STATE_VERSION_V0, u32::from(STATE_VERSION_V0));
    assert_eq!(header::BT_RUNTIME_STATE_VERSION_V1, u32::from(STATE_VERSION_V1));

    assert_eq!(header::BT_RPC_BLOCK_NUMBER_OR_HASH_NUMBER, 0);
    assert_eq!(header::BT_RPC_BLOCK_NUMBER_OR_HASH_HASH, 1);
    assert_eq!(header::BT_RPC_BLOCK_NUMBER_OR_HASH_LATEST, 2);
    assert_eq!(header::BT_RPC_BLOCK_NUMBER_OR_HASH_EARLIEST, 3);
    assert_eq!(header::BT_RPC_BLOCK_NUMBER_OR_HASH_PENDING, 4);
    assert_eq!(header::BT_RPC_BLOCK_NUMBER_OR_HASH_SAFE, 5);
    assert_eq!(header::BT_RPC_BLOCK_NUMBER_OR_HASH_FINALIZED, 6);
    assert_eq!(header::BT_RPC_RESPONSE_RESULT, 0);
    assert_eq!(header::BT_RPC_RESPONSE_ERROR, 1);

    // Verify field offsets of the 11 core carrier structs.
    assert_eq!(offset_of!(header::BtEd25519Seed, bytes), offset_of!(Ed25519Seed, bytes));
    assert_eq!(
        offset_of!(header::BtSr25519MiniSecret, bytes),
        offset_of!(Sr25519MiniSecret, bytes)
    );
    assert_eq!(offset_of!(header::BtSr25519Keypair, bytes), offset_of!(Sr25519Keypair, bytes));
    assert_eq!(
        offset_of!(header::BtSr25519SignInput, context),
        offset_of!(Sr25519SignInput, context)
    );
    assert_eq!(
        offset_of!(header::BtSr25519SignInput, message),
        offset_of!(Sr25519SignInput, message)
    );
    assert_eq!(
        offset_of!(header::BtSr25519SigningEntropy, bytes),
        offset_of!(Sr25519SigningEntropy, bytes)
    );
    assert_eq!(
        offset_of!(header::BtTimelockEncryptionEntropy, scalar_le),
        offset_of!(EncryptionEntropy, scalar_le)
    );
    assert_eq!(
        offset_of!(header::BtTimelockEncryptionEntropy, aes_key),
        offset_of!(EncryptionEntropy, aes_key)
    );
    assert_eq!(
        offset_of!(header::BtTimelockEncryptionEntropy, nonce),
        offset_of!(EncryptionEntropy, nonce)
    );
    assert_eq!(offset_of!(header::BtUid, value), offset_of!(Uid, value));
    assert_eq!(offset_of!(header::BtWeight, value), offset_of!(Weight, value));
    assert_eq!(
        offset_of!(header::BtWeightConstraint, max_weight_limit),
        offset_of!(Constraint, max_weight_limit)
    );
    assert_eq!(
        offset_of!(header::BtWeightConstraint, min_allowed_weights),
        offset_of!(Constraint, min_allowed_weights)
    );
    assert_eq!(
        offset_of!(header::BtShieldEncryptSeed, m),
        offset_of!(ShieldEncryptSeed, encapsulation_seed)
    );
    assert_eq!(
        offset_of!(header::BtShieldEncryptSeed, nonce),
        offset_of!(ShieldEncryptSeed, nonce)
    );
    assert_eq!(offset_of!(header::BtEcdsaPrivateKey, bytes), offset_of!(EcdsaPrivateKey, bytes));

    // Verify field offsets of the 7 FN-1 input structs.
    assert_eq!(offset_of!(header::BtDrandPulse, public_key), offset_of!(DrandPulse, public_key));
    assert_eq!(offset_of!(header::BtDrandPulse, signature), offset_of!(DrandPulse, signature));
    assert_eq!(offset_of!(header::BtDrandPulse, round), offset_of!(DrandPulse, round));
    assert_eq!(offset_of!(header::BtDrandPulse, randomness), offset_of!(DrandPulse, randomness));

    assert_eq!(
        offset_of!(header::BtSubtensorSigningTransactionInput, account),
        offset_of!(SigningTransactionInput, account)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorSigningTransactionInput, encoded_header),
        offset_of!(SigningTransactionInput, encoded_header)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorSigningTransactionInput, last_runtime_upgrade_proof_nodes),
        offset_of!(SigningTransactionInput, last_runtime_upgrade_proof_nodes)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorSigningTransactionInput, preimage_calls),
        offset_of!(SigningTransactionInput, preimage_calls)
    );

    assert_eq!(
        offset_of!(header::BtMetadataProofInput, call),
        offset_of!(MetadataProofInput, call)
    );
    assert_eq!(
        offset_of!(header::BtMetadataProofInput, extension),
        offset_of!(MetadataProofInput, extension)
    );
    assert_eq!(
        offset_of!(header::BtMetadataProofInput, implicit),
        offset_of!(MetadataProofInput, implicit)
    );
    assert_eq!(
        offset_of!(header::BtMetadataProofInput, decimals),
        offset_of!(MetadataProofInput, decimals)
    );
    assert_eq!(
        offset_of!(header::BtMetadataProofInput, token_symbol),
        offset_of!(MetadataProofInput, token_symbol)
    );

    assert_eq!(offset_of!(header::BtShieldProofInput, call), offset_of!(ShieldProofInput, call));
    assert_eq!(
        offset_of!(header::BtShieldProofInput, extension),
        offset_of!(ShieldProofInput, extension)
    );
    assert_eq!(
        offset_of!(header::BtShieldProofInput, implicit),
        offset_of!(ShieldProofInput, implicit)
    );
    assert_eq!(
        offset_of!(header::BtShieldProofInput, outer_extension),
        offset_of!(ShieldProofInput, outer_extension)
    );
    assert_eq!(
        offset_of!(header::BtShieldProofInput, outer_implicit),
        offset_of!(ShieldProofInput, outer_implicit)
    );
    assert_eq!(
        offset_of!(header::BtShieldProofInput, decimals),
        offset_of!(ShieldProofInput, decimals)
    );
    assert_eq!(
        offset_of!(header::BtShieldProofInput, token_symbol),
        offset_of!(ShieldProofInput, token_symbol)
    );

    assert_eq!(
        offset_of!(header::BtMetadataProofTypeInput, root_type_id),
        offset_of!(MetadataProofTypeInput, root_type_id)
    );
    assert_eq!(
        offset_of!(header::BtMetadataProofTypeInput, encoded_value),
        offset_of!(MetadataProofTypeInput, encoded_value)
    );
    assert_eq!(
        offset_of!(header::BtMetadataProofTypeInput, decimals),
        offset_of!(MetadataProofTypeInput, decimals)
    );
    assert_eq!(
        offset_of!(header::BtMetadataProofTypeInput, token_symbol),
        offset_of!(MetadataProofTypeInput, token_symbol)
    );

    assert_eq!(
        offset_of!(header::BtRuntimeTransaction, call),
        offset_of!(RuntimeTransaction, call)
    );
    assert_eq!(
        offset_of!(header::BtRuntimeTransaction, extension),
        offset_of!(RuntimeTransaction, extension)
    );
    assert_eq!(
        offset_of!(header::BtRuntimeTransaction, implicit),
        offset_of!(RuntimeTransaction, implicit)
    );

    assert_eq!(offset_of!(header::BtRpcBtauthRequest, method), offset_of!(BtauthRequest, method));
    assert_eq!(offset_of!(header::BtRpcBtauthRequest, target), offset_of!(BtauthRequest, target));
    assert_eq!(offset_of!(header::BtRpcBtauthRequest, body), offset_of!(BtauthRequest, body));
    assert_eq!(
        offset_of!(header::BtRpcBtauthRequest, nonce_ns),
        offset_of!(BtauthRequest, nonce_ns)
    );
    assert_eq!(offset_of!(header::BtRpcBtauthRequest, sender), offset_of!(BtauthRequest, sender));
    assert_eq!(
        offset_of!(header::BtRpcBtauthRequest, receiver),
        offset_of!(BtauthRequest, receiver)
    );

    // Verify field offsets of all 7 de-reserved structs.
    assert_eq!(
        offset_of!(header::BtSubtensorHashedVerifyAuthority, generation),
        offset_of!(HashedVerifyAuthority, generation)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorHashedVerifyAuthority, descriptor),
        offset_of!(HashedVerifyAuthority, descriptor)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorHashedVerifyAuthority, expected_commitment),
        offset_of!(HashedVerifyAuthority, expected_commitment)
    );

    assert_eq!(
        offset_of!(header::BtSubtensorPqAuthority, generation),
        offset_of!(PqAuthority, generation)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorPqAuthority, descriptor),
        offset_of!(PqAuthority, descriptor)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorPqAuthority, expected_commitment),
        offset_of!(PqAuthority, expected_commitment)
    );

    assert_eq!(
        offset_of!(header::BtSubtensorPqSignRequest, generation),
        offset_of!(PqSignRequest, generation)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorPqSignRequest, transaction),
        offset_of!(PqSignRequest, transaction)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorPqSignRequest, account),
        offset_of!(PqSignRequest, account)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorPqSignRequest, next_commitment),
        offset_of!(PqSignRequest, next_commitment)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorPqSignRequest, profile),
        offset_of!(PqSignRequest, profile)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorMlDsa65SigningInput, generation),
        offset_of!(MlDsa65SigningInput, generation)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorMlDsa65SigningInput, next_commitment),
        offset_of!(MlDsa65SigningInput, next_commitment)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorMlDsa65SigningInput, randomness),
        offset_of!(MlDsa65SigningInput, randomness)
    );

    assert_eq!(
        offset_of!(header::BtSubtensorSigningHashedAuthority, trusted),
        offset_of!(SigningHashedAuthority, trusted)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorSigningHashedAuthority, proof_nodes),
        offset_of!(SigningHashedAuthority, proof_nodes)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorSigningHashedAuthority, kind),
        offset_of!(SigningHashedAuthority, kind)
    );

    assert_eq!(
        offset_of!(header::BtSubtensorSigningPqAuthority, trusted),
        offset_of!(SigningPqAuthority, trusted)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorSigningPqAuthority, proof_nodes),
        offset_of!(SigningPqAuthority, proof_nodes)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorSigningPqAuthority, kind),
        offset_of!(SigningPqAuthority, kind)
    );

    assert_eq!(
        offset_of!(header::BtRpcBtauthHashedEnvelopeInput, generation),
        offset_of!(BtauthHashedEnvelopeInput, generation)
    );
    assert_eq!(
        offset_of!(header::BtRpcBtauthHashedEnvelopeInput, initial_commitment),
        offset_of!(BtauthHashedEnvelopeInput, initial_commitment)
    );
    assert_eq!(
        offset_of!(header::BtRpcBtauthHashedEnvelopeInput, public_key),
        offset_of!(BtauthHashedEnvelopeInput, public_key)
    );
    assert_eq!(
        offset_of!(header::BtRpcBtauthHashedEnvelopeInput, signature),
        offset_of!(BtauthHashedEnvelopeInput, signature)
    );
    assert_eq!(
        offset_of!(header::BtRpcBtauthHashedEnvelopeInput, scheme),
        offset_of!(BtauthHashedEnvelopeInput, scheme)
    );

    assert_eq!(
        offset_of!(header::BtRpcBtauthDecodedHeaders, nonce_ns),
        offset_of!(BtauthDecodedHeaders, nonce_ns)
    );
    assert_eq!(
        offset_of!(header::BtRpcBtauthDecodedHeaders, sender),
        offset_of!(BtauthDecodedHeaders, sender)
    );
    assert_eq!(
        offset_of!(header::BtRpcBtauthDecodedHeaders, receiver),
        offset_of!(BtauthDecodedHeaders, receiver)
    );
    assert_eq!(
        offset_of!(header::BtRpcBtauthDecodedHeaders, signature),
        offset_of!(BtauthDecodedHeaders, signature)
    );
    assert_eq!(
        offset_of!(header::BtRpcBtauthDecodedHeaders, scheme),
        offset_of!(BtauthDecodedHeaders, scheme)
    );
    assert_eq!(
        offset_of!(header::BtRpcBtauthDecodedHeaders, has_receiver),
        offset_of!(BtauthDecodedHeaders, has_receiver)
    );

    assert_eq!(offset_of!(header::BtKeyCommitment, alg), offset_of!(CKeyCommitment, alg));
    assert_eq!(offset_of!(header::BtKeyCommitment, hash), offset_of!(CKeyCommitment, hash));
    assert_eq!(
        offset_of!(header::BtSubtensorMigratedPayload, call),
        offset_of!(SubtensorMigratedPayload, call)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorMigratedPayload, extension),
        offset_of!(SubtensorMigratedPayload, extension)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorMigratedPayload, implicit),
        offset_of!(SubtensorMigratedPayload, implicit)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorMigratedPayload, account),
        offset_of!(SubtensorMigratedPayload, account)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorExtrinsicBody, extension),
        offset_of!(SubtensorExtrinsicBody, extension)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorExtrinsicBody, call),
        offset_of!(SubtensorExtrinsicBody, call)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorExtrinsicBody, account),
        offset_of!(SubtensorExtrinsicBody, account)
    );

    // Light-client & optional-slice field offsets.
    assert_eq!(offset_of!(header::BtOptionalSlice, value), offset_of!(OptionalSlice, value));
    assert_eq!(offset_of!(header::BtOptionalSlice, present), offset_of!(OptionalSlice, present));
    assert_eq!(
        offset_of!(header::BtOptionalSliceMutSlice, ptr),
        offset_of!(OptionalSliceMutSlice, ptr)
    );
    assert_eq!(
        offset_of!(header::BtOptionalSliceMutSlice, len),
        offset_of!(OptionalSliceMutSlice, len)
    );
    assert_eq!(
        offset_of!(header::BtRuntimeHeaderView, parent_hash),
        offset_of!(RuntimeHeaderView, parent_hash)
    );
    assert_eq!(
        offset_of!(header::BtRuntimeHeaderView, state_root),
        offset_of!(RuntimeHeaderView, state_root)
    );
    assert_eq!(
        offset_of!(header::BtRuntimeHeaderView, extrinsics_root),
        offset_of!(RuntimeHeaderView, extrinsics_root)
    );
    assert_eq!(
        offset_of!(header::BtRuntimeHeaderView, digest_bytes),
        offset_of!(RuntimeHeaderView, digest_bytes)
    );
    assert_eq!(
        offset_of!(header::BtRuntimeHeaderView, digest_offset),
        offset_of!(RuntimeHeaderView, digest_offset)
    );
    assert_eq!(
        offset_of!(header::BtRuntimeHeaderView, digest_count),
        offset_of!(RuntimeHeaderView, digest_count)
    );
    assert_eq!(
        offset_of!(header::BtRuntimeHeaderView, number),
        offset_of!(RuntimeHeaderView, number)
    );
    assert_eq!(
        offset_of!(header::BtRuntimeDigestItem, data),
        offset_of!(RuntimeDigestItem, data)
    );
    assert_eq!(
        offset_of!(header::BtRuntimeDigestItem, engine_id),
        offset_of!(RuntimeDigestItem, engine_id)
    );
    assert_eq!(
        offset_of!(header::BtRuntimeDigestItem, kind),
        offset_of!(RuntimeDigestItem, kind)
    );
    assert_eq!(
        offset_of!(header::BtGrandpaAuthoritySet, authorities_encoded),
        offset_of!(GrandpaAuthoritySet, authorities_encoded)
    );
    assert_eq!(
        offset_of!(header::BtGrandpaAuthoritySet, set_id),
        offset_of!(GrandpaAuthoritySet, set_id)
    );
    assert_eq!(offset_of!(header::BtGrandpaTarget, hash), offset_of!(GrandpaTarget, hash));
    assert_eq!(offset_of!(header::BtGrandpaTarget, number), offset_of!(GrandpaTarget, number));
    assert_eq!(
        offset_of!(header::BtGrandpaVerifiedJustification, round),
        offset_of!(GrandpaVerifiedJustification, round)
    );
    assert_eq!(
        offset_of!(header::BtGrandpaVerifiedJustification, precommit_count),
        offset_of!(GrandpaVerifiedJustification, precommit_count)
    );
    assert_eq!(
        offset_of!(header::BtGrandpaVerifiedJustification, target),
        offset_of!(GrandpaVerifiedJustification, target)
    );
    assert_eq!(
        offset_of!(header::BtGrandpaVerifiedWarpProof, next_set),
        offset_of!(GrandpaVerifiedWarpProof, next_set)
    );
    assert_eq!(
        offset_of!(header::BtGrandpaVerifiedWarpProof, last_header_encoded),
        offset_of!(GrandpaVerifiedWarpProof, last_header_encoded)
    );
    assert_eq!(
        offset_of!(header::BtGrandpaVerifiedWarpProof, fragment_count),
        offset_of!(GrandpaVerifiedWarpProof, fragment_count)
    );
    assert_eq!(
        offset_of!(header::BtGrandpaVerifiedWarpProof, is_finished),
        offset_of!(GrandpaVerifiedWarpProof, is_finished)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorGrandpaAuthoritySet, authorities_encoded),
        offset_of!(SubtensorGrandpaAuthoritySet, authorities_encoded)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorGrandpaAuthoritySet, set_id),
        offset_of!(SubtensorGrandpaAuthoritySet, set_id)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorGrandpaAuthoritySet, legacy_format),
        offset_of!(SubtensorGrandpaAuthoritySet, legacy_format)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorGrandpaVerifiedWarpProof, next_set),
        offset_of!(SubtensorGrandpaVerifiedWarpProof, next_set)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorGrandpaVerifiedWarpProof, last_header_encoded),
        offset_of!(SubtensorGrandpaVerifiedWarpProof, last_header_encoded)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorGrandpaVerifiedWarpProof, fragment_count),
        offset_of!(SubtensorGrandpaVerifiedWarpProof, fragment_count)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorGrandpaVerifiedWarpProof, is_finished),
        offset_of!(SubtensorGrandpaVerifiedWarpProof, is_finished)
    );
    assert_eq!(
        offset_of!(header::BtSubtensorGrandpaVerifiedWarpProof, pq_activated),
        offset_of!(SubtensorGrandpaVerifiedWarpProof, pq_activated)
    );
}

#[test]
fn opaque_c_carriers_and_size_macros_match_actual_storage() {
    let pairs: [(&str, usize, usize); 96] = [
        ("SCALE_U128_BYTES", header::BT_SCALE_U128_BYTES as usize, U128_BYTES),
        ("SCALE_U256_BYTES", header::BT_SCALE_U256_BYTES as usize, U256_BYTES),
        ("SCALE_COMPACT_MAX_BYTES", header::BT_SCALE_COMPACT_MAX_BYTES as usize, MAX_ENCODED_BYTES),
        (
            "CRYPTO_ACCOUNT_ID_BYTES",
            header::BT_CRYPTO_ACCOUNT_ID_BYTES as usize,
            ss58::ACCOUNT_ID_BYTES,
        ),
        ("CRYPTO_HASH256_BYTES", header::BT_CRYPTO_HASH256_BYTES as usize, BLAKE2_256_BYTES),
        (
            "CRYPTO_HASH384_BYTES",
            header::BT_CRYPTO_HASH384_BYTES as usize,
            bittensor_crypto::hash::sha2::SHA384_DIGEST_BYTES,
        ),
        ("CRYPTO_HASH128_BYTES", header::BT_CRYPTO_HASH128_BYTES as usize, BLAKE2_128_BYTES),
        ("CRYPTO_HASH64_BYTES", header::BT_CRYPTO_HASH64_BYTES as usize, TWOX_64_BYTES),
        (
            "CRYPTO_PUBLIC_KEY_BYTES",
            header::BT_CRYPTO_PUBLIC_KEY_BYTES as usize,
            ed25519::PUBLIC_KEY_BYTES,
        ),
        (
            "CRYPTO_CHAIN_CODE_BYTES",
            header::BT_CRYPTO_CHAIN_CODE_BYTES as usize,
            sr25519::CHAIN_CODE_BYTES,
        ),
        (
            "CRYPTO_SIGNATURE_BYTES",
            header::BT_CRYPTO_SIGNATURE_BYTES as usize,
            ed25519::SIGNATURE_BYTES,
        ),
        (
            "CRYPTO_ECDSA_SIGNATURE_BYTES",
            header::BT_CRYPTO_ECDSA_SIGNATURE_BYTES as usize,
            ecdsa::SIGNATURE_BYTES,
        ),
        (
            "CRYPTO_ECDSA_PRIVATE_KEY_BYTES",
            header::BT_CRYPTO_ECDSA_PRIVATE_KEY_BYTES as usize,
            size_of::<EcdsaPrivateKey>(),
        ),
        (
            "CRYPTO_ED25519_SEED_BYTES",
            header::BT_CRYPTO_ED25519_SEED_BYTES as usize,
            ed25519::SEED_BYTES,
        ),
        (
            "CRYPTO_MINI_SECRET_BYTES",
            header::BT_CRYPTO_MINI_SECRET_BYTES as usize,
            sr25519::MINI_SECRET_BYTES,
        ),
        (
            "CRYPTO_SR25519_KEYPAIR_BYTES",
            header::BT_CRYPTO_SR25519_KEYPAIR_BYTES as usize,
            sr25519::KEYPAIR_BYTES,
        ),
        (
            "CRYPTO_SR25519_SIGNING_ENTROPY_BYTES",
            header::BT_CRYPTO_SR25519_SIGNING_ENTROPY_BYTES as usize,
            sr25519::ENTROPY_BYTES,
        ),
        (
            "CRYPTO_SS58_MAX_BYTES",
            header::BT_CRYPTO_SS58_MAX_BYTES as usize,
            ss58::MAX_ADDRESS_BYTES,
        ),
        (
            "CRYPTO_MNEMONIC_MAX_BYTES",
            header::BT_CRYPTO_MNEMONIC_MAX_BYTES as usize,
            bip39::MAX_MNEMONIC_BYTES,
        ),
        (
            "CRYPTO_MNEMONIC_ENTROPY_MAX_BYTES",
            header::BT_CRYPTO_MNEMONIC_ENTROPY_MAX_BYTES as usize,
            bip39::MAX_ENTROPY_BYTES,
        ),
        (
            "TIMELOCK_PUBLIC_KEY_BYTES",
            header::BT_TIMELOCK_PUBLIC_KEY_BYTES as usize,
            g2::COMPRESSED_BYTES,
        ),
        ("TIMELOCK_SIGNATURE_BYTES", header::BT_TIMELOCK_SIGNATURE_BYTES as usize, FP_BYTES),
        (
            "TIMELOCK_RANDOMNESS_BYTES",
            header::BT_TIMELOCK_RANDOMNESS_BYTES as usize,
            size_of::<DrandRandomness>(),
        ),
        ("TIMELOCK_SCALAR_BYTES", header::BT_TIMELOCK_SCALAR_BYTES as usize, FR_BYTES),
        ("TIMELOCK_AES_KEY_BYTES", header::BT_TIMELOCK_AES_KEY_BYTES as usize, aes_gcm::KEY_BYTES),
        ("TIMELOCK_NONCE_BYTES", header::BT_TIMELOCK_NONCE_BYTES as usize, aes_gcm::NONCE_BYTES),
        (
            "SHIELD_ENCAPSULATION_KEY_BYTES",
            header::BT_SHIELD_ENCAPSULATION_KEY_BYTES as usize,
            shield_kem::ENCAPSULATION_KEY_BYTES,
        ),
        (
            "SHIELD_DECAPSULATION_KEY_BYTES",
            header::BT_SHIELD_DECAPSULATION_KEY_BYTES as usize,
            shield_kem::DECAPSULATION_KEY_BYTES,
        ),
        ("SHIELD_NONCE_BYTES", header::BT_SHIELD_NONCE_BYTES as usize, shield_aead::NONCE_BYTES),
        ("SHIELD_SEED_BYTES", header::BT_SHIELD_SEED_BYTES as usize, shield_kem::SEED_BYTES),
        ("METADATA_HASH_BYTES", header::BT_METADATA_HASH_BYTES as usize, BLAKE2_256_BYTES),
        (
            "RUNTIME_SIGNING_MESSAGE_MAX_BYTES",
            header::BT_RUNTIME_SIGNING_MESSAGE_MAX_BYTES as usize,
            MAX_SIGNING_MESSAGE_BYTES,
        ),
        (
            "SUBTENSOR_CALL_PREIMAGE_RELATION_BYTES",
            header::BT_SUBTENSOR_CALL_PREIMAGE_RELATION_BYTES as usize,
            size_of::<CallPreimageRelation>(),
        ),
        (
            "SUBTENSOR_CALL_PREIMAGE_RELATION_ALIGNMENT",
            header::BT_SUBTENSOR_CALL_PREIMAGE_RELATION_ALIGNMENT as usize,
            align_of::<CallPreimageRelation>(),
        ),
        (
            "SUBTENSOR_VERSIONED_ORDER_BYTES",
            header::BT_EVAL_SUBTENSOR_VERSIONED_ORDER_BYTES as usize,
            VERSIONED_ORDER_BYTES,
        ),
        (
            "SUBTENSOR_VERSIONED_ORDER_ALIGNMENT",
            header::BT_EVAL_SUBTENSOR_VERSIONED_ORDER_ALIGNMENT as usize,
            VERSIONED_ORDER_ALIGNMENT,
        ),
        (
            "SUBTENSOR_VERSIONED_ORDER_MULTISIGNATURE_ENCODED_BYTES",
            header::BT_SUBTENSOR_VERSIONED_ORDER_MULTISIGNATURE_ENCODED_BYTES as usize,
            MULTISIGNATURE_BYTES,
        ),
        ("EVM_PUBLIC_KEY_BYTES", header::BT_EVM_PUBLIC_KEY_BYTES as usize, EVM_PUBLIC_KEY_BYTES),
        (
            "BT_CRYPTO_MLDSA65_SEED_BYTES",
            header::BT_CRYPTO_MLDSA65_SEED_BYTES as usize,
            bittensor_crypto::mldsa::SEED_BYTES,
        ),
        (
            "BT_CRYPTO_MLDSA65_RANDOMNESS_BYTES",
            header::BT_CRYPTO_MLDSA65_RANDOMNESS_BYTES as usize,
            bittensor_crypto::mldsa::RND_BYTES,
        ),
        (
            "BT_CRYPTO_MLDSA65_PUBLIC_KEY_BYTES",
            header::BT_CRYPTO_MLDSA65_PUBLIC_KEY_BYTES as usize,
            bittensor_crypto::mldsa::PUBLIC_KEY_BYTES,
        ),
        (
            "BT_CRYPTO_MLDSA65_SECRET_KEY_BYTES",
            header::BT_CRYPTO_MLDSA65_SECRET_KEY_BYTES as usize,
            bittensor_crypto::mldsa::SECRET_KEY_BYTES,
        ),
        (
            "BT_CRYPTO_MLDSA65_SIGNATURE_BYTES",
            header::BT_CRYPTO_MLDSA65_SIGNATURE_BYTES as usize,
            bittensor_crypto::mldsa::SIGNATURE_BYTES,
        ),
        (
            "BT_CRYPTO_MLDSA65_TR_BYTES",
            header::BT_CRYPTO_MLDSA65_TR_BYTES as usize,
            bittensor_crypto::mldsa::TR_BYTES,
        ),
        (
            "BT_CRYPTO_MLDSA65_MU_BYTES",
            header::BT_CRYPTO_MLDSA65_MU_BYTES as usize,
            bittensor_crypto::mldsa::MU_BYTES,
        ),
        (
            "BT_CRYPTO_MLDSA44_SEED_BYTES",
            header::BT_CRYPTO_MLDSA44_SEED_BYTES as usize,
            bittensor_crypto::mldsa::ml44::SEED_BYTES,
        ),
        (
            "BT_CRYPTO_MLDSA44_RANDOMNESS_BYTES",
            header::BT_CRYPTO_MLDSA44_RANDOMNESS_BYTES as usize,
            bittensor_crypto::mldsa::ml44::RND_BYTES,
        ),
        (
            "BT_CRYPTO_MLDSA44_PUBLIC_KEY_BYTES",
            header::BT_CRYPTO_MLDSA44_PUBLIC_KEY_BYTES as usize,
            bittensor_crypto::mldsa::ml44::PUBLIC_KEY_BYTES,
        ),
        (
            "BT_CRYPTO_MLDSA44_SECRET_KEY_BYTES",
            header::BT_CRYPTO_MLDSA44_SECRET_KEY_BYTES as usize,
            bittensor_crypto::mldsa::ml44::SECRET_KEY_BYTES,
        ),
        (
            "BT_CRYPTO_MLDSA44_SIGNATURE_BYTES",
            header::BT_CRYPTO_MLDSA44_SIGNATURE_BYTES as usize,
            bittensor_crypto::mldsa::ml44::SIGNATURE_BYTES,
        ),
        (
            "BT_CRYPTO_MLDSA44_TR_BYTES",
            header::BT_CRYPTO_MLDSA44_TR_BYTES as usize,
            bittensor_crypto::mldsa::ml44::TR_BYTES,
        ),
        (
            "BT_CRYPTO_MLDSA44_MU_BYTES",
            header::BT_CRYPTO_MLDSA44_MU_BYTES as usize,
            bittensor_crypto::mldsa::ml44::MU_BYTES,
        ),
        (
            "BT_CRYPTO_MLDSA87_PUBLIC_KEY_BYTES",
            header::BT_CRYPTO_MLDSA87_PUBLIC_KEY_BYTES as usize,
            bittensor_crypto::mldsa::ml87::PUBLIC_KEY_BYTES,
        ),
        (
            "BT_CRYPTO_MLDSA87_SIGNATURE_BYTES",
            header::BT_CRYPTO_MLDSA87_SIGNATURE_BYTES as usize,
            bittensor_crypto::mldsa::ml87::SIGNATURE_BYTES,
        ),
        (
            "BT_CRYPTO_MLDSA87_TR_BYTES",
            header::BT_CRYPTO_MLDSA87_TR_BYTES as usize,
            bittensor_crypto::mldsa::ml87::TR_BYTES,
        ),
        (
            "BT_CRYPTO_MLDSA87_MU_BYTES",
            header::BT_CRYPTO_MLDSA87_MU_BYTES as usize,
            bittensor_crypto::mldsa::ml87::MU_BYTES,
        ),
        (
            "BT_CRYPTO_SLHDSA_SHAKE128S_SEED_BYTES",
            header::BT_CRYPTO_SLHDSA_SHAKE128S_SEED_BYTES as usize,
            bittensor_crypto::slhdsa::SEED_BYTES,
        ),
        (
            "BT_CRYPTO_SLHDSA_SHAKE128S_RANDOMNESS_BYTES",
            header::BT_CRYPTO_SLHDSA_SHAKE128S_RANDOMNESS_BYTES as usize,
            bittensor_crypto::slhdsa::RND_BYTES,
        ),
        (
            "BT_CRYPTO_SLHDSA_SHAKE128S_PUBLIC_KEY_BYTES",
            header::BT_CRYPTO_SLHDSA_SHAKE128S_PUBLIC_KEY_BYTES as usize,
            bittensor_crypto::slhdsa::PUBLIC_KEY_BYTES,
        ),
        (
            "BT_CRYPTO_SLHDSA_SHAKE128S_SECRET_KEY_BYTES",
            header::BT_CRYPTO_SLHDSA_SHAKE128S_SECRET_KEY_BYTES as usize,
            bittensor_crypto::slhdsa::SECRET_KEY_BYTES,
        ),
        (
            "BT_CRYPTO_SLHDSA_SHAKE128S_SIGNATURE_BYTES",
            header::BT_CRYPTO_SLHDSA_SHAKE128S_SIGNATURE_BYTES as usize,
            bittensor_crypto::slhdsa::SIGNATURE_BYTES,
        ),
        (
            "BT_CRYPTO_P384_PRIVATE_KEY_BYTES",
            header::BT_CRYPTO_P384_PRIVATE_KEY_BYTES as usize,
            bittensor_crypto::p384::PRIVATE_KEY_BYTES,
        ),
        (
            "BT_CRYPTO_P384_PUBLIC_KEY_BYTES",
            header::BT_CRYPTO_P384_PUBLIC_KEY_BYTES as usize,
            bittensor_crypto::p384::PUBLIC_KEY_BYTES,
        ),
        (
            "BT_CRYPTO_P384_SIGNATURE_BYTES",
            header::BT_CRYPTO_P384_SIGNATURE_BYTES as usize,
            bittensor_crypto::p384::SIGNATURE_BYTES,
        ),
        (
            "BT_CRYPTO_P384_PREHASH_BYTES",
            header::BT_CRYPTO_P384_PREHASH_BYTES as usize,
            bittensor_crypto::p384::PREHASH_BYTES,
        ),
        (
            "BT_SUBTENSOR_PQ_BIND_PAYLOAD_MAX_BYTES",
            header::BT_SUBTENSOR_PQ_BIND_PAYLOAD_MAX_BYTES as usize,
            bittensor_subtensor::pq_keys::BIND_PQ_PAYLOAD_MAX_BYTES,
        ),
        (
            "BT_SUBTENSOR_H160_BIND_PQ_PAYLOAD_BYTES",
            header::BT_SUBTENSOR_H160_BIND_PQ_PAYLOAD_BYTES as usize,
            bittensor_subtensor::pq_keys::H160_BIND_PQ_PAYLOAD_BYTES,
        ),
        (
            "BT_SUBTENSOR_H160_BIND_MESSAGE_BYTES",
            header::BT_SUBTENSOR_H160_BIND_MESSAGE_BYTES as usize,
            bittensor_subtensor::pq_keys::H160_BIND_MESSAGE_BYTES,
        ),
        (
            "BT_SUBTENSOR_H160_COMMITMENT_BIND_MAX_BYTES",
            header::BT_SUBTENSOR_H160_COMMITMENT_BIND_MAX_BYTES as usize,
            bittensor_subtensor::pq_keys::H160_COMMITMENT_BIND_MAX_BYTES,
        ),
        (
            "BT_CRYPTO_FALCON_SEED_BYTES",
            header::BT_CRYPTO_FALCON_SEED_BYTES as usize,
            bittensor_crypto::falcon::SEED_BYTES,
        ),
        (
            "BT_CRYPTO_FALCON512_PUBLIC_KEY_BYTES",
            header::BT_CRYPTO_FALCON512_PUBLIC_KEY_BYTES as usize,
            bittensor_crypto::falcon::PUBLIC_KEY_BYTES_512,
        ),
        (
            "BT_CRYPTO_FALCON512_SECRET_KEY_BYTES",
            header::BT_CRYPTO_FALCON512_SECRET_KEY_BYTES as usize,
            bittensor_crypto::falcon::SECRET_KEY_BYTES_512,
        ),
        (
            "BT_CRYPTO_FALCON512_SIGNATURE_BYTES",
            header::BT_CRYPTO_FALCON512_SIGNATURE_BYTES as usize,
            bittensor_crypto::falcon::SIGNATURE_BYTES_512,
        ),
        (
            "BT_CRYPTO_FALCON1024_PUBLIC_KEY_BYTES",
            header::BT_CRYPTO_FALCON1024_PUBLIC_KEY_BYTES as usize,
            bittensor_crypto::falcon::PUBLIC_KEY_BYTES_1024,
        ),
        (
            "BT_CRYPTO_FALCON1024_SECRET_KEY_BYTES",
            header::BT_CRYPTO_FALCON1024_SECRET_KEY_BYTES as usize,
            bittensor_crypto::falcon::SECRET_KEY_BYTES_1024,
        ),
        (
            "BT_CRYPTO_FALCON1024_SIGNATURE_BYTES",
            header::BT_CRYPTO_FALCON1024_SIGNATURE_BYTES as usize,
            bittensor_crypto::falcon::SIGNATURE_BYTES_1024,
        ),
        (
            "BT_SHIELD_MAX_CIPHERTEXT_BYTES",
            header::BT_SHIELD_MAX_CIPHERTEXT_BYTES as usize,
            bittensor_shield::ciphertext::MAX_CIPHERTEXT_BYTES,
        ),
        (
            "BT_SHIELD_MAX_CALL_BYTES",
            header::BT_SHIELD_MAX_CALL_BYTES as usize,
            bittensor_shield::ciphertext::MAX_CALL_BYTES,
        ),
        (
            "BT_SUBTENSOR_HASHED_COMMITMENT_BYTES",
            header::BT_SUBTENSOR_HASHED_COMMITMENT_BYTES as usize,
            bittensor_subtensor::authorization::hashed::COMMITMENT_BYTES,
        ),
        (
            "BT_SUBTENSOR_HASHED_DESCRIPTOR_BYTES",
            header::BT_SUBTENSOR_HASHED_DESCRIPTOR_BYTES as usize,
            bittensor_subtensor::authorization::hashed::DESCRIPTOR_BYTES,
        ),
        (
            "BT_SUBTENSOR_HASHED_SIGNER_ADDRESS_BYTES",
            header::BT_SUBTENSOR_HASHED_SIGNER_ADDRESS_BYTES as usize,
            bittensor_subtensor::authorization::hashed::SIGNER_ADDRESS_BYTES,
        ),
        (
            "BT_SUBTENSOR_HASHED_MESSAGE_ENVELOPE_BYTES",
            header::BT_SUBTENSOR_HASHED_MESSAGE_ENVELOPE_BYTES as usize,
            bittensor_subtensor::authorization::message::ENVELOPE_BYTES,
        ),
        (
            "BT_SUBTENSOR_HASHED_RECEIVING_ADDRESS_BYTES",
            header::BT_SUBTENSOR_HASHED_RECEIVING_ADDRESS_BYTES as usize,
            bittensor_subtensor::authorization::receiving::HASHED_ADDRESS_BYTES,
        ),
        (
            "BT_SUBTENSOR_PQ_COMMITMENT_BYTES",
            header::BT_SUBTENSOR_PQ_COMMITMENT_BYTES as usize,
            bittensor_subtensor::authorization::pq_descriptor::COMMITMENT_BYTES,
        ),
        (
            "BT_SUBTENSOR_PQ_DESCRIPTOR_BYTES",
            header::BT_SUBTENSOR_PQ_DESCRIPTOR_BYTES as usize,
            bittensor_subtensor::authorization::pq_descriptor::DESCRIPTOR_BYTES,
        ),
        (
            "BT_SUBTENSOR_PQ_RECEIVING_ADDRESS_BYTES",
            header::BT_SUBTENSOR_PQ_RECEIVING_ADDRESS_BYTES as usize,
            bittensor_subtensor::authorization::receiving::PQ_ADDRESS_BYTES,
        ),
        (
            "BT_SUBTENSOR_MLDSA65_SIGNER_ADDRESS_BYTES",
            header::BT_SUBTENSOR_MLDSA65_SIGNER_ADDRESS_BYTES as usize,
            bittensor_subtensor::authorization::mldsa::SIGNER_ADDRESS_BYTES,
        ),
        (
            "BT_SUBTENSOR_FALCON512_SIGNER_ADDRESS_BYTES",
            header::BT_SUBTENSOR_FALCON512_SIGNER_ADDRESS_BYTES as usize,
            bittensor_subtensor::authorization::falcon::SIGNER_ADDRESS_BYTES_512,
        ),
        (
            "BT_SUBTENSOR_FALCON1024_SIGNER_ADDRESS_BYTES",
            header::BT_SUBTENSOR_FALCON1024_SIGNER_ADDRESS_BYTES as usize,
            bittensor_subtensor::authorization::falcon::SIGNER_ADDRESS_BYTES_1024,
        ),
        (
            "BT_SUBTENSOR_EVM_ALIAS_STORAGE_KEY_BYTES",
            header::BT_SUBTENSOR_EVM_ALIAS_STORAGE_KEY_BYTES as usize,
            bittensor_subtensor::evm_aliases::STORAGE_KEY_BYTES,
        ),
        (
            "BT_SUBTENSOR_PQ_BIND_PAYLOAD_MAX_BYTES",
            header::BT_SUBTENSOR_PQ_BIND_PAYLOAD_MAX_BYTES as usize,
            bittensor_subtensor::pq_keys::BIND_PQ_PAYLOAD_MAX_BYTES,
        ),
        (
            "BT_SUBTENSOR_H160_BIND_PQ_PAYLOAD_BYTES",
            header::BT_SUBTENSOR_H160_BIND_PQ_PAYLOAD_BYTES as usize,
            bittensor_subtensor::pq_keys::H160_BIND_PQ_PAYLOAD_BYTES,
        ),
        (
            "BT_SUBTENSOR_H160_BIND_MESSAGE_BYTES",
            header::BT_SUBTENSOR_H160_BIND_MESSAGE_BYTES as usize,
            bittensor_subtensor::pq_keys::H160_BIND_MESSAGE_BYTES,
        ),
        (
            "BT_SUBTENSOR_H160_COMMITMENT_BIND_MAX_BYTES",
            header::BT_SUBTENSOR_H160_COMMITMENT_BIND_MAX_BYTES as usize,
            bittensor_subtensor::pq_keys::H160_COMMITMENT_BIND_MAX_BYTES,
        ),
        (
            "BT_SUBTENSOR_PQ_TRANSACTION_CONTEXT_BYTES",
            header::BT_SUBTENSOR_PQ_TRANSACTION_CONTEXT_BYTES as usize,
            bittensor_subtensor::pq_keys::PQ_TRANSACTION_CONTEXT.len(),
        ),
        (
            "BT_SUBTENSOR_GRANDPA_CONTEXT_BYTES",
            header::BT_SUBTENSOR_GRANDPA_CONTEXT_BYTES as usize,
            bittensor_subtensor::grandpa::GRANDPA_CONTEXT.len(),
        ),
    ];
    for (name, c_value, rust_value) in pairs {
        assert_eq!(c_value, rust_value, "{name}");
    }
    assert_eq!(
        CStr::from_bytes_with_nul(header::BT_SUBTENSOR_PQ_TRANSACTION_CONTEXT).unwrap().to_bytes(),
        bittensor_subtensor::pq_keys::PQ_TRANSACTION_CONTEXT
    );
    assert_eq!(
        CStr::from_bytes_with_nul(header::BT_SUBTENSOR_GRANDPA_CONTEXT).unwrap().to_bytes(),
        bittensor_subtensor::grandpa::GRANDPA_CONTEXT
    );

    // Verify all 8 unified cursor/relation typedef sizes and alignments (align 8 across 32/64-bit).
    assert_eq!(size_of::<header::BtRuntimeDigestCursor>(), DIGEST_CURSOR_BYTES);
    assert_eq!(align_of::<header::BtRuntimeDigestCursor>(), 8);
    assert_eq!(size_of::<header::BtValueCursor>(), VALUE_CURSOR_BYTES);
    assert_eq!(align_of::<header::BtValueCursor>(), 8);
    assert_eq!(size_of::<header::BtValueEncoderCursor>(), VALUE_ENCODER_CURSOR_BYTES);
    assert_eq!(align_of::<header::BtValueEncoderCursor>(), 8);
    assert_eq!(size_of::<header::BtTypePathCursor>(), TYPE_PATH_CURSOR_BYTES);
    assert_eq!(align_of::<header::BtTypePathCursor>(), 8);
    assert_eq!(size_of::<header::BtExtrinsicCursor>(), EXTRINSIC_CURSOR_BYTES);
    assert_eq!(align_of::<header::BtExtrinsicCursor>(), 8);
    assert_eq!(
        size_of::<header::BtMetadataProofTransactionExtensionCursor>(),
        PROOF_EXTENSION_CURSOR_BYTES
    );
    assert_eq!(align_of::<header::BtMetadataProofTransactionExtensionCursor>(), 8);
    assert_eq!(size_of::<header::BtSubtensorCallPreimageCursor>(), CALL_PREIMAGE_CURSOR_BYTES);
    assert_eq!(align_of::<header::BtSubtensorCallPreimageCursor>(), 8);
    assert_eq!(
        size_of::<header::BtSubtensorCallPreimageRelation>(),
        header::BT_SUBTENSOR_CALL_PREIMAGE_RELATION_BYTES as usize
    );
    assert_eq!(
        align_of::<header::BtSubtensorCallPreimageRelation>(),
        header::BT_SUBTENSOR_CALL_PREIMAGE_RELATION_ALIGNMENT as usize
    );

    // Opaque workspace-backed handles stay incomplete (zero-sized in bindgen).
    assert_eq!(size_of::<header::BtMetadata>(), 0);
    assert_eq!(size_of::<header::BtMetadataProofTransaction>(), 0);
    assert_eq!(size_of::<header::BtMetadataProofValue>(), 0);
    assert_eq!(size_of::<header::BtSubtensorSigningTransaction>(), 0);
    assert_eq!(size_of::<header::BtSubtensorVersionedOrder>(), 0);
    assert_eq!(size_of::<header::BtShieldTransaction>(), 0);
    assert_eq!(size_of::<header::BtShieldEncryptedTransaction>(), 0);
}

#[test]
fn scale_and_version_macros_match_their_items() {
    assert_eq!(header::BT_SCALE_U128_BYTES as usize, U128_BYTES);
    assert_eq!(header::BT_SCALE_U256_BYTES as usize, U256_BYTES);
    assert_eq!(header::BT_SCALE_COMPACT_MAX_BYTES as usize, MAX_ENCODED_BYTES);
    assert_eq!((header::BT_BOOL_FALSE, header::BT_BOOL_TRUE), (u32::from(false), u32::from(true)));
    let ptr = bt_version();
    assert!(!ptr.is_null());
    // SAFETY: `bt_version` returns a static NUL-terminated C string.
    let text = unsafe { CStr::from_ptr(ptr) }.to_bytes();
    let macro_text =
        CStr::from_bytes_with_nul(header::BT_VERSION_STRING).expect("a C string").to_bytes();
    assert_eq!(text, macro_text);
    let parts = format!(
        "{}.{}.{}",
        header::BT_VERSION_MAJOR,
        header::BT_VERSION_MINOR,
        header::BT_VERSION_PATCH
    );
    assert_eq!(text, parts.as_bytes());
}
