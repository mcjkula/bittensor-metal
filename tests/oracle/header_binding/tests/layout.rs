//! Every header type that has a Rust mirror against that mirror's layout, every value/bit/carrier
//! field offset, and every M1-M9 header macro against the Rust item it describes.

use std::ffi::CStr;
use std::fmt::Write as _;
use std::mem::offset_of;
use std::ptr::NonNull;

use c::crypto::account_ids::{AccountId32, AccountId32Slice, PureAccountLocation};
use c::crypto::ecdsa::{EcdsaPrivateKey, EcdsaPublicKey, EcdsaSignature, H256};
use c::crypto::ed25519::{Ed25519PublicKey, Ed25519Seed, Ed25519Signature};
use c::crypto::falcon::{
    Falcon512PublicKey, Falcon512SecretKey, Falcon512Signature, Falcon1024PublicKey,
    Falcon1024SecretKey, Falcon1024Signature, FalconSeed,
};
use c::crypto::mldsa::{
    MlDsa65Mu, MlDsa65PublicKey, MlDsa65Randomness, MlDsa65SecretKey, MlDsa65Seed,
    MlDsa65Signature, MlDsa65Tr,
};
use c::crypto::sr25519::{
    ChainCode, Sr25519Keypair, Sr25519MiniSecret, Sr25519PublicKey, Sr25519SignInput,
    Sr25519Signature, Sr25519SigningEntropy,
};
use c::crypto::words::{Bip39EnglishWordRange, Bip39Seed};
use c::evm::transaction::{
    EvmEip1559Transaction, EvmEip2930Transaction, EvmEip7702Transaction, EvmLegacyTransaction,
};
use c::evm::{
    H160, H160Slice, H256Slice, OptionalH160, PUBLIC_KEY_BYTES as EVM_PUBLIC_KEY_BYTES, SizeSlice,
};
use c::metadata::cursor::{
    PROOF_EXTENSION_CURSOR_BYTES, ProofExtensionCursor, TYPE_PATH_CURSOR_BYTES, TypePathCursor,
    VALUE_CURSOR_BYTES, VALUE_ENCODER_CURSOR_BYTES, ValueCursor, ValueEncoderCursor,
};
use c::metadata::encoder::BitSequenceInput;
use c::metadata::generate::{MetadataProofInput, MetadataProofTypeInput};
use c::metadata::node::{
    BitSequence, BitSequenceFormat, CursorNode, CursorNodeMutSlice, Primitive as CPrimitive,
    ValueNode,
};
use c::metadata::proof_transaction::{
    ProofTransactionExtension, ProofTransactionExtrinsicMetadata,
};
use c::metadata::query::{
    MetadataCall, MetadataConstant, MetadataRuntimeApiMethod, MetadataStorageEntry,
    MetadataViewFunction,
};
use c::rpc::btauth::{
    BtauthDecodedHeaders, BtauthHashedEnvelopeInput, BtauthHashedSignature, BtauthRequest,
    BtauthVerifyRequest,
};
use c::rpc::evm::{BlockNumberOrHash, EvmCall};
use c::rpc::response::{Notification, Response, RpcError};
use c::rpc::results::{
    DISPATCH_CLASS_MANDATORY, DISPATCH_CLASS_NORMAL, DISPATCH_CLASS_OPERATIONAL, OptionalH256,
    OptionalStorageValueExtent, RuntimeDispatch, RuntimeVersion, SystemProperties,
};
use c::rpc::sequences::{
    Block, H256MutSlice, Header, OptionalBlock, OptionalHeader, ReadProof, StorageChange,
    StorageChangeExtent, StorageChangeMutSlice,
};
use c::runtime::RuntimeTransaction;
use c::runtime::construction::{RuntimeTransactionExtension, RuntimeTransactionExtensionSlice};
use c::runtime::mortality::{RuntimeEra, RuntimeEraBirth, RuntimeEraInput, RuntimeOptionalEra};
use c::runtime::walk::{EXTRINSIC_CURSOR_BYTES, ExtrinsicCursor, ExtrinsicPart};
use c::scale::sequences::{
    BoolMutSlice, BoolSlice, I8MutSlice, I8Slice, I16MutSlice, I16Slice, I32MutSlice, I32Slice,
    I64MutSlice, I64Slice, I128MutSlice, I128Slice, I256MutSlice, I256Slice, U16MutSlice, U16Slice,
    U32MutSlice, U32Slice, U64MutSlice, U64Slice, U128MutSlice, U128Slice, U256MutSlice, U256Slice,
};
use c::scale::{I128, I256, U128, U256};
use c::shield::bounds::{
    ShieldTransactionAuthority, ShieldTransactionBounds, ShieldTransactionBoundsInput,
};
use c::shield::cursor::{
    SHIELD_TRANSACTION_TYPE_PATH_CURSOR_BYTES, SHIELD_TRANSACTION_VALUE_CURSOR_BYTES,
    ShieldTransactionTypePathCursor, ShieldTransactionValueCursor,
};
use c::shield::seal::ShieldProofInput;
use c::shield::{
    ShieldDecapsulationKey, ShieldEncapsulationKey, ShieldEncryptSeed, ShieldKeygenSeed,
    ShieldOuterTransactionInput, ShieldTransactionMeasurement,
};
use c::slice::{ByteSequenceExtent, MutSlice, Scratch, SizeMutSlice, Slice, SliceSlice};
use c::status::{Status, bittensor_metal_version};
use c::subtensor::authorization::{
    Falcon512SignerAddress, Falcon1024SignerAddress, FalconRandomness, HashedAuthority,
    HashedCommitment, HashedDescriptor, HashedMessageEnvelope, HashedSignerAddress,
    HashedSigningAuthority, MlDsa65SignerAddress, PqAuthority, PqCommitment, PqDescriptor,
    PqSignRequest, SubtensorDerivedSeed, SubtensorMasterSeed,
};
use c::subtensor::call_preimage::{
    CALL_PREIMAGE_CURSOR_BYTES, CALL_PREIMAGE_TYPE_PATH_CURSOR_BYTES,
    CALL_PREIMAGE_VALUE_CURSOR_BYTES, CallPreimageCursor, CallPreimageRelation,
    CallPreimageTypePathCursor, CallPreimageValueCursor, CallPreimageView,
};
use c::subtensor::evm_aliases::EvmAccountBinding;
use c::subtensor::signing_transaction::profile::{SigningHashedAuthority, SigningPqAuthority};
use c::subtensor::signing_transaction::{
    CallPreimageInput, CallPreimageInputSlice, MortalityView, SigningTransactionInput,
    SigningTransactionMeasurement,
};
use c::subtensor::versioned_order::{
    VERSIONED_ORDER_ALIGNMENT, VERSIONED_ORDER_BYTES, VERSIONED_ORDER_VALUE_CURSOR_BYTES,
    VersionedOrder, VersionedOrderValueCursor,
};
use c::subtensor::weights::{Constraint, NetUid, NetUidStorageIndex};
use c::timelock::weights::{UidMutSlice, UidSlice, WeightMutSlice, WeightSlice};
use c::timelock::{DrandPublicKey, DrandPulse, DrandRandomness, DrandSignature, EncryptionEntropy};
use crypto::hash::{BLAKE2_128_BYTES, BLAKE2_256_BYTES, TWOX_64_BYTES};
use crypto::secp256k1::ecdsa;
use crypto::ss58;
use crypto::{bip39, ed25519, sr25519};
use header_binding::header;
use metadata::registry::bits::{BitOrder, BitStore};
use metadata::value::CompactKind;
use rpc::response::results::DispatchClass;
use runtime::extrinsic::{MAX_SIGNING_MESSAGE_BYTES, SUBSTRATE};
use scale::compact::MAX_ENCODED_BYTES;
use scale::primitive::{U128_BYTES, U256_BYTES};
use shield::{aead as shield_aead, kem as shield_kem};
use subtensor::versioned_order::{MULTISIGNATURE_BYTES, SigningForm};
use timelock::aes_gcm;
use timelock::bls12_381::field::{FP_BYTES, FR_BYTES};
use timelock::bls12_381::group::g2;
use timelock::quicknet;
use weight_types::{Uid, Weight};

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

/// Every `BITTENSOR_METAL_STATUS_` macro and the status it names.
const STATUSES: [(u32, Status); 81] = [
    (header::BITTENSOR_METAL_STATUS_OK, Status::Ok),
    (header::BITTENSOR_METAL_STATUS_INVALID_ARGUMENT, Status::InvalidArgument),
    (header::BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES, Status::OverlappingRanges),
    (header::BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL, Status::OutputTooSmall),
    (header::BITTENSOR_METAL_STATUS_INSUFFICIENT_SCRATCH, Status::InsufficientScratch),
    (header::BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE, Status::InsufficientWorkspace),
    (header::BITTENSOR_METAL_STATUS_METADATA_HASH_MISMATCH, Status::MetadataHashMismatch),
    (header::BITTENSOR_METAL_STATUS_SCALE_END_OF_INPUT, Status::ScaleEndOfInput),
    (header::BITTENSOR_METAL_STATUS_SCALE_MALFORMED, Status::ScaleMalformed),
    (header::BITTENSOR_METAL_STATUS_CRYPTO_MALFORMED, Status::CryptoMalformed),
    (header::BITTENSOR_METAL_STATUS_CRYPTO_SOFT_KEY_IN_PATH, Status::CryptoSoftKeyInPath),
    (header::BITTENSOR_METAL_STATUS_TIMELOCK_INVALID_ROUND, Status::TimelockInvalidRound),
    (header::BITTENSOR_METAL_STATUS_TIMELOCK_MALFORMED, Status::TimelockMalformed),
    (
        header::BITTENSOR_METAL_STATUS_TIMELOCK_VERIFICATION_FAILED,
        Status::TimelockVerificationFailed,
    ),
    (
        header::BITTENSOR_METAL_STATUS_TIMELOCK_AUTHENTICATION_FAILED,
        Status::TimelockAuthenticationFailed,
    ),
    (
        header::BITTENSOR_METAL_STATUS_TIMELOCK_FULL_IDENT_MISMATCH,
        Status::TimelockFullIdentMismatch,
    ),
    (header::BITTENSOR_METAL_STATUS_TIMELOCK_ARITHMETIC_FAILED, Status::TimelockArithmeticFailed),
    (header::BITTENSOR_METAL_STATUS_SHIELD_INVALID_KEY, Status::ShieldInvalidKey),
    (header::BITTENSOR_METAL_STATUS_SHIELD_CIPHERTEXT_MALFORMED, Status::ShieldCiphertextMalformed),
    (
        header::BITTENSOR_METAL_STATUS_SHIELD_AUTHENTICATION_FAILED,
        Status::ShieldAuthenticationFailed,
    ),
    (header::BITTENSOR_METAL_STATUS_SHIELD_KEY_HASH_MISMATCH, Status::ShieldKeyHashMismatch),
    (header::BITTENSOR_METAL_STATUS_METADATA_MALFORMED, Status::MetadataMalformed),
    (header::BITTENSOR_METAL_STATUS_RUNTIME_UNKNOWN_CALL, Status::RuntimeUnknownCall),
    (
        header::BITTENSOR_METAL_STATUS_RUNTIME_UNKNOWN_STORAGE_ENTRY,
        Status::RuntimeUnknownStorageEntry,
    ),
    (header::BITTENSOR_METAL_STATUS_RUNTIME_UNKNOWN_API_METHOD, Status::RuntimeUnknownApiMethod),
    (header::BITTENSOR_METAL_STATUS_RUNTIME_UNKNOWN_CONSTANT, Status::RuntimeUnknownConstant),
    (header::BITTENSOR_METAL_STATUS_RUNTIME_UNKNOWN_TYPE, Status::RuntimeUnknownType),
    (header::BITTENSOR_METAL_STATUS_RUNTIME_ENCODE_MISMATCH, Status::RuntimeEncodeMismatch),
    (header::BITTENSOR_METAL_STATUS_RUNTIME_DECODE_MALFORMED, Status::RuntimeDecodeMalformed),
    (header::BITTENSOR_METAL_STATUS_EVM_INVALID_INPUT, Status::EvmInvalidInput),
    (header::BITTENSOR_METAL_STATUS_EVM_INVALID_SIGNATURE, Status::EvmInvalidSignature),
    (header::BITTENSOR_METAL_STATUS_EVM_TRANSACTION_MALFORMED, Status::EvmTransactionMalformed),
    (header::BITTENSOR_METAL_STATUS_RPC_JSON_MALFORMED, Status::RpcJsonMalformed),
    (header::BITTENSOR_METAL_STATUS_RPC_NESTING_TOO_DEEP, Status::RpcNestingTooDeep),
    (header::BITTENSOR_METAL_STATUS_RPC_ID_MISMATCH, Status::RpcIdMismatch),
    (header::BITTENSOR_METAL_STATUS_RPC_INVALID_ENVELOPE, Status::RpcInvalidEnvelope),
    (header::BITTENSOR_METAL_STATUS_RPC_RESULT_MALFORMED, Status::RpcResultMalformed),
    (
        header::BITTENSOR_METAL_STATUS_RUNTIME_UNKNOWN_VIEW_FUNCTION,
        Status::RuntimeUnknownViewFunction,
    ),
    (header::BITTENSOR_METAL_STATUS_CRYPTO_VERIFICATION_FAILED, Status::CryptoVerificationFailed),
    (
        header::BITTENSOR_METAL_STATUS_RUNTIME_UNSUPPORTED_EXTRINSIC_VERSION,
        Status::RuntimeUnsupportedExtrinsicVersion,
    ),
    (
        header::BITTENSOR_METAL_STATUS_METADATA_UNSUPPORTED_VERSION,
        Status::MetadataUnsupportedVersion,
    ),
    (header::BITTENSOR_METAL_STATUS_METADATA_UNKNOWN_OBJECT, Status::MetadataUnknownObject),
    (
        header::BITTENSOR_METAL_STATUS_EVM_UNSUPPORTED_TRANSACTION_TYPE,
        Status::EvmUnsupportedTransactionType,
    ),
    (header::BITTENSOR_METAL_STATUS_MISALIGNED_BUFFER, Status::MisalignedBuffer),
    (
        header::BITTENSOR_METAL_STATUS_SUBTENSOR_WEIGHT_VEC_NOT_EQUAL_SIZE,
        Status::SubtensorWeightVecNotEqualSize,
    ),
    (header::BITTENSOR_METAL_STATUS_SUBTENSOR_DUPLICATE_UIDS, Status::SubtensorDuplicateUids),
    (
        header::BITTENSOR_METAL_STATUS_SUBTENSOR_MAX_WEIGHT_EXCEEDED,
        Status::SubtensorMaxWeightExceeded,
    ),
    (
        header::BITTENSOR_METAL_STATUS_SUBTENSOR_WEIGHT_VEC_LENGTH_IS_LOW,
        Status::SubtensorWeightVecLengthIsLow,
    ),
    (header::BITTENSOR_METAL_STATUS_SUBTENSOR_INVALID_MECHANISM, Status::SubtensorInvalidMechanism),
    (
        header::BITTENSOR_METAL_STATUS_CRYPTO_SIGNATORIES_OUT_OF_ORDER,
        Status::CryptoSignatoriesOutOfOrder,
    ),
    (header::BITTENSOR_METAL_STATUS_CRYPTO_DUPLICATE_SIGNATORY, Status::CryptoDuplicateSignatory),
    (header::BITTENSOR_METAL_STATUS_RUNTIME_INVALID_ERA_PERIOD, Status::RuntimeInvalidEraPeriod),
    (header::BITTENSOR_METAL_STATUS_SUBTENSOR_INVALID_NETUID, Status::SubtensorInvalidNetuid),
    (header::BITTENSOR_METAL_STATUS_TIMELOCK_INVALID_SCALAR, Status::TimelockInvalidScalar),
    (
        header::BITTENSOR_METAL_STATUS_RUNTIME_UNKNOWN_TRANSACTION_EXTENSION,
        Status::RuntimeUnknownTransactionExtension,
    ),
    (header::BITTENSOR_METAL_STATUS_RUNTIME_OPAQUE_STORAGE_KEY, Status::RuntimeOpaqueStorageKey),
    (header::BITTENSOR_METAL_STATUS_METADATA_TYPE_NOT_VARIANT, Status::MetadataTypeNotVariant),
    (header::BITTENSOR_METAL_STATUS_METADATA_UNKNOWN_VARIANT, Status::MetadataUnknownVariant),
    (
        header::BITTENSOR_METAL_STATUS_METADATA_PROOF_ENCODING_MISMATCH,
        Status::MetadataProofEncodingMismatch,
    ),
    (header::BITTENSOR_METAL_STATUS_METADATA_STORAGE_ABSENT, Status::MetadataStorageAbsent),
    (header::BITTENSOR_METAL_STATUS_METADATA_NESTING_TOO_DEEP, Status::MetadataNestingTooDeep),
    (header::BITTENSOR_METAL_STATUS_RUNTIME_NESTING_TOO_DEEP, Status::RuntimeNestingTooDeep),
    (header::BITTENSOR_METAL_STATUS_METADATA_TOO_LARGE, Status::MetadataTooLarge),
    (
        header::BITTENSOR_METAL_STATUS_METADATA_TYPE_HEADER_TOO_LARGE,
        Status::MetadataTypeHeaderTooLarge,
    ),
    (header::BITTENSOR_METAL_STATUS_METADATA_PROOF_INCOMPLETE, Status::MetadataProofIncomplete),
    (header::BITTENSOR_METAL_STATUS_RUNTIME_METADATA_MISMATCH, Status::RuntimeMetadataMismatch),
    (
        header::BITTENSOR_METAL_STATUS_SUBTENSOR_BLOCK_HASH_MISMATCH,
        Status::SubtensorBlockHashMismatch,
    ),
    (
        header::BITTENSOR_METAL_STATUS_SUBTENSOR_ERA_BIRTH_MISMATCH,
        Status::SubtensorEraBirthMismatch,
    ),
    (header::BITTENSOR_METAL_STATUS_CONSUMED, Status::Consumed),
    (
        header::BITTENSOR_METAL_STATUS_SUBTENSOR_CALL_PREIMAGE_METADATA_MISMATCH,
        Status::SubtensorCallPreimageMetadataMismatch,
    ),
    (
        header::BITTENSOR_METAL_STATUS_SUBTENSOR_CALL_PREIMAGE_ROOT_MISMATCH,
        Status::SubtensorCallPreimageRootMismatch,
    ),
    (
        header::BITTENSOR_METAL_STATUS_SUBTENSOR_CALL_PREIMAGE_UNRELATED,
        Status::SubtensorCallPreimageUnrelated,
    ),
    (
        header::BITTENSOR_METAL_STATUS_SUBTENSOR_CALL_PREIMAGE_DUPLICATE,
        Status::SubtensorCallPreimageDuplicate,
    ),
    (
        header::BITTENSOR_METAL_STATUS_SUBTENSOR_CALL_PREIMAGE_HASH_COLLISION,
        Status::SubtensorCallPreimageHashCollision,
    ),
    (
        header::BITTENSOR_METAL_STATUS_SUBTENSOR_VERSIONED_ORDER_INVALID,
        Status::SubtensorVersionedOrderInvalid,
    ),
    (
        header::BITTENSOR_METAL_STATUS_SUBTENSOR_VERSIONED_ORDER_SIGNER_MISMATCH,
        Status::SubtensorVersionedOrderSignerMismatch,
    ),
    (
        header::BITTENSOR_METAL_STATUS_SUBTENSOR_UNSUPPORTED_VERSIONED_ORDER_VARIANT,
        Status::SubtensorUnsupportedVersionedOrderVariant,
    ),
    (
        header::BITTENSOR_METAL_STATUS_SUBTENSOR_GENESIS_HASH_MISMATCH,
        Status::SubtensorGenesisHashMismatch,
    ),
    (header::BITTENSOR_METAL_STATUS_SHIELD_KEY_EXPIRED, Status::ShieldKeyExpired),
    (header::BITTENSOR_METAL_STATUS_SHIELD_NONCE_MISMATCH, Status::ShieldNonceMismatch),
    (header::BITTENSOR_METAL_STATUS_SHIELD_VALIDITY_MISMATCH, Status::ShieldValidityMismatch),
];

#[test]
fn every_mirror_has_its_header_type_layout() {
    let layouts = layouts! {
        header::BittensorMetalSlice => Slice;
        header::BittensorMetalMutSlice => MutSlice;
        header::BittensorMetalScratch => Scratch;
        header::BittensorMetalSliceSlice => SliceSlice;
        header::BittensorMetalSizeMutSlice => SizeMutSlice;
        header::BittensorMetalByteSequenceExtent => ByteSequenceExtent;
        header::BittensorMetalU128 => U128;
        header::BittensorMetalU256 => U256;
        header::BittensorMetalI128 => I128;
        header::BittensorMetalI256 => I256;
        header::BittensorMetalBoolSlice => BoolSlice;
        header::BittensorMetalBoolMutSlice => BoolMutSlice;
        header::BittensorMetalU16MutSlice => U16MutSlice;
        header::BittensorMetalU32Slice => U32Slice;
        header::BittensorMetalU32MutSlice => U32MutSlice;
        header::BittensorMetalU64Slice => U64Slice;
        header::BittensorMetalU64MutSlice => U64MutSlice;
        header::BittensorMetalU128Slice => U128Slice;
        header::BittensorMetalU128MutSlice => U128MutSlice;
        header::BittensorMetalU256Slice => U256Slice;
        header::BittensorMetalU256MutSlice => U256MutSlice;
        header::BittensorMetalI8Slice => I8Slice;
        header::BittensorMetalI8MutSlice => I8MutSlice;
        header::BittensorMetalI16Slice => I16Slice;
        header::BittensorMetalI16MutSlice => I16MutSlice;
        header::BittensorMetalI32Slice => I32Slice;
        header::BittensorMetalI32MutSlice => I32MutSlice;
        header::BittensorMetalI64Slice => I64Slice;
        header::BittensorMetalI64MutSlice => I64MutSlice;
        header::BittensorMetalI128Slice => I128Slice;
        header::BittensorMetalI128MutSlice => I128MutSlice;
        header::BittensorMetalI256Slice => I256Slice;
        header::BittensorMetalI256MutSlice => I256MutSlice;
        header::BittensorMetalAccountId32 => AccountId32;
        header::BittensorMetalAccountId32Slice => AccountId32Slice;
        header::BittensorMetalPureAccountLocation => PureAccountLocation;
        header::BittensorMetalEd25519Seed => Ed25519Seed;
        header::BittensorMetalEd25519PublicKey => Ed25519PublicKey;
        header::BittensorMetalEd25519Signature => Ed25519Signature;
        header::BittensorMetalSr25519MiniSecret => Sr25519MiniSecret;
        header::BittensorMetalSr25519Keypair => Sr25519Keypair;
        header::BittensorMetalSr25519SignInput => Sr25519SignInput;
        header::BittensorMetalSr25519SigningEntropy => Sr25519SigningEntropy;
        header::BittensorMetalSr25519PublicKey => Sr25519PublicKey;
        header::BittensorMetalSr25519Signature => Sr25519Signature;
        header::BittensorMetalChainCode => ChainCode;
        header::BittensorMetalEcdsaPrivateKey => EcdsaPrivateKey;
        header::BittensorMetalEcdsaSignature => EcdsaSignature;
        header::BittensorMetalH256 => H256;
        header::BittensorMetalBip39EnglishWordRange => Bip39EnglishWordRange;
        header::BittensorMetalDrandPublicKey => DrandPublicKey;
        header::BittensorMetalDrandSignature => DrandSignature;
        header::BittensorMetalDrandRandomness => DrandRandomness;
        header::BittensorMetalDrandPulse => DrandPulse;
        header::BittensorMetalTimelockEncryptionEntropy => EncryptionEntropy;
        header::BittensorMetalUid => Uid;
        header::BittensorMetalUidSlice => UidSlice;
        header::BittensorMetalUidMutSlice => UidMutSlice;
        header::BittensorMetalWeight => Weight;
        header::BittensorMetalWeightSlice => WeightSlice;
        header::BittensorMetalWeightMutSlice => WeightMutSlice;
        header::BittensorMetalShieldEncapsulationKey => ShieldEncapsulationKey;
        header::BittensorMetalShieldDecapsulationKey => ShieldDecapsulationKey;
        header::BittensorMetalShieldKeygenSeed => ShieldKeygenSeed;
        header::BittensorMetalShieldEncryptSeed => ShieldEncryptSeed;
        header::BittensorMetalShieldOuterTransactionInput => ShieldOuterTransactionInput;
        header::BittensorMetalShieldProofInput => ShieldProofInput;
        header::BittensorMetalShieldTransactionMeasurement => ShieldTransactionMeasurement;
        header::BittensorMetalShieldTransactionValueCursor => ShieldTransactionValueCursor;
        header::BittensorMetalShieldTransactionTypePathCursor => ShieldTransactionTypePathCursor;
        header::BittensorMetalBitSequenceFormat => BitSequenceFormat;
        header::BittensorMetalBitSequence => BitSequence;
        header::BittensorMetalBitSequenceInput => BitSequenceInput;
        header::BittensorMetalPrimitive => CPrimitive;
        header::BittensorMetalValueNode => ValueNode;
        header::BittensorMetalCursorNode => CursorNode;
        header::BittensorMetalCursorNodeMutSlice => CursorNodeMutSlice;
        header::BittensorMetalValueCursor => ValueCursor;
        header::BittensorMetalValueEncoderCursor => ValueEncoderCursor;
        header::BittensorMetalTypePathCursor => TypePathCursor;
        header::BittensorMetalMetadataProofTransactionExtensionCursor => ProofExtensionCursor;
        header::BittensorMetalMetadataProofInput => MetadataProofInput;
        header::BittensorMetalMetadataProofTypeInput => MetadataProofTypeInput;
        header::BittensorMetalMetadataCall => MetadataCall;
        header::BittensorMetalMetadataStorageEntry => MetadataStorageEntry;
        header::BittensorMetalMetadataConstant => MetadataConstant;
        header::BittensorMetalMetadataRuntimeApiMethod => MetadataRuntimeApiMethod;
        header::BittensorMetalMetadataViewFunction => MetadataViewFunction;
        header::BittensorMetalMetadataProofTransactionExtrinsicMetadata => ProofTransactionExtrinsicMetadata;
        header::BittensorMetalMetadataProofTransactionExtension => ProofTransactionExtension;
        header::BittensorMetalRuntimeTransaction => RuntimeTransaction;
        header::BittensorMetalRuntimeTransactionExtension => RuntimeTransactionExtension;
        header::BittensorMetalRuntimeTransactionExtensionSlice => RuntimeTransactionExtensionSlice;
        header::BittensorMetalRuntimeEraInput => RuntimeEraInput;
        header::BittensorMetalRuntimeEraBirth => RuntimeEraBirth;
        header::BittensorMetalRuntimeEra => RuntimeEra;
        header::BittensorMetalRuntimeOptionalEra => RuntimeOptionalEra;
        header::BittensorMetalExtrinsicPart => ExtrinsicPart;
        header::BittensorMetalExtrinsicCursor => ExtrinsicCursor;
        header::BittensorMetalNetUid => NetUid;
        header::BittensorMetalNetUidStorageIndex => NetUidStorageIndex;
        header::BittensorMetalWeightConstraint => Constraint;
        header::BittensorMetalU16Slice => U16Slice;
        header::BittensorMetalSubtensorSigningTransactionInput => SigningTransactionInput;
        header::BittensorMetalSubtensorSigningTransactionMeasurement => SigningTransactionMeasurement;
        header::BittensorMetalSubtensorSigningTransactionMortalityView => MortalityView;
        header::BittensorMetalSubtensorCallPreimageInput => CallPreimageInput;
        header::BittensorMetalSubtensorCallPreimageInputSlice => CallPreimageInputSlice;
        header::BittensorMetalSubtensorCallPreimageCursor => CallPreimageCursor;
        header::BittensorMetalSubtensorCallPreimageRelation => CallPreimageRelation;
        header::BittensorMetalSubtensorCallPreimageView => CallPreimageView;
        header::BittensorMetalSubtensorCallPreimageValueCursor => CallPreimageValueCursor;
        header::BittensorMetalSubtensorCallPreimageTypePathCursor => CallPreimageTypePathCursor;
        header::BittensorMetalSubtensorVersionedOrder => VersionedOrder;
        header::BittensorMetalSubtensorVersionedOrderValueCursor => VersionedOrderValueCursor;
        header::BittensorMetalH160 => H160;
        header::BittensorMetalH160Slice => H160Slice;
        header::BittensorMetalH256Slice => H256Slice;
        header::BittensorMetalSizeSlice => SizeSlice;
        header::BittensorMetalOptionalH160 => OptionalH160;
        header::BittensorMetalEvmLegacyTransaction => EvmLegacyTransaction;
        header::BittensorMetalEvmEip2930Transaction => EvmEip2930Transaction;
        header::BittensorMetalEvmEip1559Transaction => EvmEip1559Transaction;
        header::BittensorMetalEvmEip7702Transaction => EvmEip7702Transaction;
        header::BittensorMetalRpcResponse => Response;
        header::BittensorMetalRpcNotification => Notification;
        header::BittensorMetalRpcError => RpcError;
        header::BittensorMetalRpcEvmCall => EvmCall;
        header::BittensorMetalRpcBlockNumberOrHash => BlockNumberOrHash;
        header::BittensorMetalRpcOptionalStorageValueExtent => OptionalStorageValueExtent;
        header::BittensorMetalOptionalH256 => OptionalH256;
        header::BittensorMetalRpcSystemProperties => SystemProperties;
        header::BittensorMetalRpcRuntimeDispatch => RuntimeDispatch;
        header::BittensorMetalRpcBtauthRequest => BtauthRequest;
        header::BittensorMetalRpcRuntimeVersion => RuntimeVersion;
        header::BittensorMetalRpcHeader => Header;
        header::BittensorMetalRpcBlock => Block;
        header::BittensorMetalRpcOptionalHeader => OptionalHeader;
        header::BittensorMetalRpcOptionalBlock => OptionalBlock;
        header::BittensorMetalH256MutSlice => H256MutSlice;
        header::BittensorMetalRpcStorageChange => StorageChange;
        header::BittensorMetalRpcStorageChangeMutSlice => StorageChangeMutSlice;
        header::BittensorMetalRpcStorageChangeExtent => StorageChangeExtent;
        header::BittensorMetalRpcReadProof => ReadProof;
        header::BittensorMetalEcdsaPublicKey => EcdsaPublicKey;
        header::BittensorMetalBip39Seed => Bip39Seed;
        header::BittensorMetalMlDsa65Seed => MlDsa65Seed;
        header::BittensorMetalMlDsa65Randomness => MlDsa65Randomness;
        header::BittensorMetalMlDsa65PublicKey => MlDsa65PublicKey;
        header::BittensorMetalMlDsa65SecretKey => MlDsa65SecretKey;
        header::BittensorMetalMlDsa65Signature => MlDsa65Signature;
        header::BittensorMetalMlDsa65Tr => MlDsa65Tr;
        header::BittensorMetalMlDsa65Mu => MlDsa65Mu;
        header::BittensorMetalFalconSeed => FalconSeed;
        header::BittensorMetalFalcon512PublicKey => Falcon512PublicKey;
        header::BittensorMetalFalcon512SecretKey => Falcon512SecretKey;
        header::BittensorMetalFalcon512Signature => Falcon512Signature;
        header::BittensorMetalFalcon1024PublicKey => Falcon1024PublicKey;
        header::BittensorMetalFalcon1024SecretKey => Falcon1024SecretKey;
        header::BittensorMetalFalcon1024Signature => Falcon1024Signature;
        header::BittensorMetalShieldTransactionBoundsInput => ShieldTransactionBoundsInput;
        header::BittensorMetalShieldTransactionBounds => ShieldTransactionBounds;
        header::BittensorMetalShieldTransactionAuthority => ShieldTransactionAuthority;
        header::BittensorMetalSubtensorMasterSeed => SubtensorMasterSeed;
        header::BittensorMetalSubtensorDerivedSeed => SubtensorDerivedSeed;
        header::BittensorMetalSubtensorFalconRandomness => FalconRandomness;
        header::BittensorMetalSubtensorHashedCommitment => HashedCommitment;
        header::BittensorMetalSubtensorHashedDescriptor => HashedDescriptor;
        header::BittensorMetalSubtensorHashedSignerAddress => HashedSignerAddress;
        header::BittensorMetalSubtensorHashedMessageEnvelope => HashedMessageEnvelope;
        header::BittensorMetalSubtensorPqCommitment => PqCommitment;
        header::BittensorMetalSubtensorPqDescriptor => PqDescriptor;
        header::BittensorMetalSubtensorMlDsa65SignerAddress => MlDsa65SignerAddress;
        header::BittensorMetalSubtensorFalcon512SignerAddress => Falcon512SignerAddress;
        header::BittensorMetalSubtensorFalcon1024SignerAddress => Falcon1024SignerAddress;
        header::BittensorMetalSubtensorHashedSigningAuthority => HashedSigningAuthority;
        header::BittensorMetalSubtensorHashedAuthority => HashedAuthority;
        header::BittensorMetalSubtensorPqAuthority => PqAuthority;
        header::BittensorMetalSubtensorPqSignRequest => PqSignRequest;
        header::BittensorMetalSubtensorEvmAccountBinding => EvmAccountBinding;
        header::BittensorMetalSubtensorSigningHashedAuthority => SigningHashedAuthority;
        header::BittensorMetalSubtensorSigningPqAuthority => SigningPqAuthority;
        header::BittensorMetalRpcBtauthHashedSignature => BtauthHashedSignature;
        header::BittensorMetalRpcBtauthHashedEnvelopeInput => BtauthHashedEnvelopeInput;
        header::BittensorMetalRpcBtauthDecodedHeaders => BtauthDecodedHeaders;
        header::BittensorMetalRpcBtauthVerifyRequest => BtauthVerifyRequest;
    };
    for (name, c_size, c_align, rust_size, rust_align) in layouts {
        assert_eq!((c_size, c_align), (rust_size, rust_align), "{name}");
    }
    println!("header-binding: {} mirrors match their header layouts", layouts.len());
}

#[test]
fn value_carriers_bind_translated_c_layout() {
    assert_eq!(size_of::<header::BittensorMetalValueNode>(), 40);
    assert_eq!(
        align_of::<header::BittensorMetalValueNode>(),
        align_of::<header::BittensorMetalPrimitive>()
    );
    assert_eq!(offset_of!(header::BittensorMetalValueNode, child_count), 0);
    assert_eq!(offset_of!(header::BittensorMetalValueNode, kind), 4);
    assert_eq!(offset_of!(header::BittensorMetalValueNode, __bindgen_anon_1), 5);
    assert_eq!(offset_of!(header::BittensorMetalValueNode, __bindgen_anon_2), 8);
    assert_eq!(size_of::<header::BittensorMetalValueNode__bindgen_ty_1>(), 2);
    assert_eq!(size_of::<header::BittensorMetalValueNode__bindgen_ty_2>(), 32);

    assert_eq!(offset_of!(ValueNode, child_count), 0);
    assert_eq!(offset_of!(ValueNode, kind), 4);
    assert_eq!(offset_of!(ValueNode, detail), 5);
    assert_eq!(offset_of!(ValueNode, payload), 8);

    let slice_size = size_of::<header::BittensorMetalSlice>();
    let expected_node_size =
        align_up(40 + 4 * slice_size + 5, align_of::<header::BittensorMetalValueNode>());
    assert_eq!(size_of::<header::BittensorMetalCursorNode>(), expected_node_size);
    assert_eq!(
        align_of::<header::BittensorMetalCursorNode>(),
        align_of::<header::BittensorMetalValueNode>()
    );
    assert_eq!(offset_of!(header::BittensorMetalCursorNode, value), 0);
    assert_eq!(offset_of!(header::BittensorMetalCursorNode, encoded), 40);
    assert_eq!(offset_of!(header::BittensorMetalCursorNode, field_name), 40 + slice_size);
    assert_eq!(offset_of!(header::BittensorMetalCursorNode, type_name), 40 + 2 * slice_size);
    assert_eq!(offset_of!(header::BittensorMetalCursorNode, variant_name), 40 + 3 * slice_size);
    assert_eq!(offset_of!(header::BittensorMetalCursorNode, type_id), 40 + 4 * slice_size);
    assert_eq!(offset_of!(header::BittensorMetalCursorNode, depth), 40 + 4 * slice_size + 4);

    assert_eq!(offset_of!(CursorNode, value), 0);
    assert_eq!(offset_of!(CursorNode, encoded), 40);
    assert_eq!(offset_of!(CursorNode, field_name), 40 + slice_size);
    assert_eq!(offset_of!(CursorNode, type_name), 40 + 2 * slice_size);
    assert_eq!(offset_of!(CursorNode, variant_name), 40 + 3 * slice_size);
    assert_eq!(offset_of!(CursorNode, type_id), 40 + 4 * slice_size);
    assert_eq!(offset_of!(CursorNode, depth), 40 + 4 * slice_size + 4);

    assert_eq!(size_of::<header::BittensorMetalCursorNodeMutSlice>(), 2 * size_of::<usize>());
    assert_eq!(align_of::<header::BittensorMetalCursorNodeMutSlice>(), align_of::<usize>());
    assert_eq!(offset_of!(header::BittensorMetalCursorNodeMutSlice, ptr), 0);
    assert_eq!(offset_of!(header::BittensorMetalCursorNodeMutSlice, len), size_of::<usize>());
    assert_eq!(offset_of!(CursorNodeMutSlice, ptr), 0);
    assert_eq!(offset_of!(CursorNodeMutSlice, len), size_of::<usize>());
}

#[test]
fn bit_sequence_format_binds_authored_constants_and_layout() {
    assert_eq!(size_of::<header::BittensorMetalBitSequenceFormat>(), 2);
    assert_eq!(align_of::<header::BittensorMetalBitSequenceFormat>(), 1);
    assert_eq!(offset_of!(header::BittensorMetalBitSequenceFormat, store), 0);
    assert_eq!(offset_of!(header::BittensorMetalBitSequenceFormat, order), 1);
    assert_eq!(offset_of!(BitSequenceFormat, store), 0);
    assert_eq!(offset_of!(BitSequenceFormat, order), 1);

    assert_eq!(header::BITTENSOR_METAL_BIT_STORE_U8 as usize, BitStore::U8.byte_len() * 8);
    assert_eq!(header::BITTENSOR_METAL_BIT_STORE_U16 as usize, BitStore::U16.byte_len() * 8);
    assert_eq!(header::BITTENSOR_METAL_BIT_STORE_U32 as usize, BitStore::U32.byte_len() * 8);
    assert_eq!(header::BITTENSOR_METAL_BIT_STORE_U64 as usize, BitStore::U64.byte_len() * 8);
    assert_eq!(header::BITTENSOR_METAL_BIT_ORDER_LSB0, BitOrder::Lsb0 as u32);
    assert_eq!(header::BITTENSOR_METAL_BIT_ORDER_MSB0, BitOrder::Msb0 as u32);
}

#[test]
fn zero_copy_c_carriers_match_their_core_representations() {
    assert_eq!(size_of::<header::BittensorMetalSlice>(), size_of::<Slice>());
    assert_eq!(align_of::<header::BittensorMetalSlice>(), align_of::<Slice>());
    assert_eq!(offset_of!(header::BittensorMetalSlice, ptr), offset_of!(Slice, ptr));
    assert_eq!(offset_of!(header::BittensorMetalSlice, len), offset_of!(Slice, len));

    assert_eq!(size_of::<header::BittensorMetalRpcStorageChange>(), size_of::<StorageChange>());
    assert_eq!(align_of::<header::BittensorMetalRpcStorageChange>(), align_of::<StorageChange>());
    assert_eq!(
        offset_of!(header::BittensorMetalRpcStorageChange, block_index),
        offset_of!(StorageChange, block_index)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalRpcStorageChange, key_size),
        offset_of!(StorageChange, key_size)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalRpcStorageChange, value_size),
        offset_of!(StorageChange, value_size)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalRpcStorageChange, value_present),
        offset_of!(StorageChange, value_present)
    );
}

#[test]
fn every_status_macro_names_its_status() {
    for (value, status) in STATUSES {
        assert_eq!(value, status as u32, "{status:?}");
        assert_eq!(Status::try_from(value), Ok(status));
    }
    assert_eq!(Status::try_from(81), Err(c::status::StatusError::UnknownStatus));
    println!("header-binding: {} status macros match", STATUSES.len());
}

#[test]
fn authored_c_header_constants_and_core_structs_match_declarations() {
    assert_eq!(
        header::BITTENSOR_METAL_CRYPTO_BIP39_ENGLISH_WORD_COUNT,
        u32::from(bip39::WORD_COUNT)
    );
    assert_eq!(
        CStr::from_bytes_with_nul(header::BITTENSOR_METAL_CRYPTO_SR25519_SUBSTRATE_CONTEXT)
            .unwrap()
            .to_bytes(),
        SUBSTRATE
    );
    assert_eq!(u64::from(header::BM_EVAL_TIMELOCK_QUICKNET_GENESIS_TIME), quicknet::GENESIS_TIME);
    assert_eq!(u64::from(header::BM_EVAL_TIMELOCK_QUICKNET_PERIOD), quicknet::PERIOD);

    let mut quicknet_hex = String::with_capacity(quicknet::PUBLIC_KEY.len() * 2);
    for byte in quicknet::PUBLIC_KEY {
        write!(quicknet_hex, "{byte:02x}").unwrap();
    }
    assert_eq!(
        CStr::from_bytes_with_nul(header::BITTENSOR_METAL_TIMELOCK_QUICKNET_PUBLIC_KEY_HEX)
            .unwrap()
            .to_bytes(),
        quicknet_hex.as_bytes()
    );

    assert_eq!(header::BITTENSOR_METAL_VALUE_KIND_COMPOSITE, 0);
    assert_eq!(header::BITTENSOR_METAL_VALUE_KIND_VARIANT, 1);
    assert_eq!(header::BITTENSOR_METAL_VALUE_KIND_SEQUENCE, 2);
    assert_eq!(header::BITTENSOR_METAL_VALUE_KIND_ARRAY, 3);
    assert_eq!(header::BITTENSOR_METAL_VALUE_KIND_TUPLE, 4);
    assert_eq!(header::BITTENSOR_METAL_VALUE_KIND_PRIMITIVE, 5);
    assert_eq!(header::BITTENSOR_METAL_VALUE_KIND_COMPACT, 6);
    assert_eq!(header::BITTENSOR_METAL_VALUE_KIND_BIT_SEQUENCE, 7);

    assert_eq!(header::BITTENSOR_METAL_PRIMITIVE_KIND_BOOL, 0);
    assert_eq!(header::BITTENSOR_METAL_PRIMITIVE_KIND_STRING, 1);
    assert_eq!(header::BITTENSOR_METAL_PRIMITIVE_KIND_U8, 2);
    assert_eq!(header::BITTENSOR_METAL_PRIMITIVE_KIND_U16, 3);
    assert_eq!(header::BITTENSOR_METAL_PRIMITIVE_KIND_U32, 4);
    assert_eq!(header::BITTENSOR_METAL_PRIMITIVE_KIND_U64, 5);
    assert_eq!(header::BITTENSOR_METAL_PRIMITIVE_KIND_U128, 6);
    assert_eq!(header::BITTENSOR_METAL_PRIMITIVE_KIND_U256, 7);
    assert_eq!(header::BITTENSOR_METAL_PRIMITIVE_KIND_I8, 8);
    assert_eq!(header::BITTENSOR_METAL_PRIMITIVE_KIND_I16, 9);
    assert_eq!(header::BITTENSOR_METAL_PRIMITIVE_KIND_I32, 10);
    assert_eq!(header::BITTENSOR_METAL_PRIMITIVE_KIND_I64, 11);
    assert_eq!(header::BITTENSOR_METAL_PRIMITIVE_KIND_I128, 12);
    assert_eq!(header::BITTENSOR_METAL_PRIMITIVE_KIND_I256, 13);
    assert_eq!(header::BITTENSOR_METAL_PRIMITIVE_KIND_CHAR, 14);

    assert_eq!(header::BITTENSOR_METAL_COMPACT_KIND_UNIT, CompactKind::Unit as u32);
    assert_eq!(header::BITTENSOR_METAL_COMPACT_KIND_U8, CompactKind::U8 as u32);
    assert_eq!(header::BITTENSOR_METAL_COMPACT_KIND_U16, CompactKind::U16 as u32);
    assert_eq!(header::BITTENSOR_METAL_COMPACT_KIND_U32, CompactKind::U32 as u32);
    assert_eq!(header::BITTENSOR_METAL_COMPACT_KIND_U64, CompactKind::U64 as u32);
    assert_eq!(header::BITTENSOR_METAL_COMPACT_KIND_U128, CompactKind::U128 as u32);

    assert_eq!(header::BITTENSOR_METAL_RPC_DISPATCH_CLASS_NORMAL, u32::from(DISPATCH_CLASS_NORMAL));
    assert_eq!(
        header::BITTENSOR_METAL_RPC_DISPATCH_CLASS_OPERATIONAL,
        u32::from(DISPATCH_CLASS_OPERATIONAL)
    );
    assert_eq!(
        header::BITTENSOR_METAL_RPC_DISPATCH_CLASS_MANDATORY,
        u32::from(DISPATCH_CLASS_MANDATORY)
    );
    assert_eq!(DispatchClass::Normal as u32, header::BITTENSOR_METAL_RPC_DISPATCH_CLASS_NORMAL);
    assert_eq!(
        DispatchClass::Operational as u32,
        header::BITTENSOR_METAL_RPC_DISPATCH_CLASS_OPERATIONAL
    );
    assert_eq!(
        DispatchClass::Mandatory as u32,
        header::BITTENSOR_METAL_RPC_DISPATCH_CLASS_MANDATORY
    );

    assert_eq!(
        header::BITTENSOR_METAL_SUBTENSOR_VERSIONED_ORDER_SIGNING_FORM_RAW,
        SigningForm::Raw as u32
    );
    assert_eq!(
        header::BITTENSOR_METAL_SUBTENSOR_VERSIONED_ORDER_SIGNING_FORM_WRAPPED,
        SigningForm::Wrapped as u32
    );
    assert_eq!(
        header::BITTENSOR_METAL_SUBTENSOR_VERSIONED_ORDER_SIGNING_FORM_READABLE,
        SigningForm::Readable as u32
    );
    assert_eq!(header::BITTENSOR_METAL_SUBTENSOR_SIGNING_TRANSACTION_MORTALITY_IMMORTAL, 0);
    assert_eq!(header::BITTENSOR_METAL_SUBTENSOR_SIGNING_TRANSACTION_MORTALITY_MORTAL, 1);

    assert_eq!(header::BITTENSOR_METAL_EXTRINSIC_PART_ADDRESS, 0);
    assert_eq!(header::BITTENSOR_METAL_EXTRINSIC_PART_SIGNATURE, 1);
    assert_eq!(header::BITTENSOR_METAL_EXTRINSIC_PART_EXTENSION, 2);
    assert_eq!(header::BITTENSOR_METAL_EXTRINSIC_PART_CALL, 3);

    assert_eq!(header::BITTENSOR_METAL_RPC_BLOCK_NUMBER_OR_HASH_NUMBER, 0);
    assert_eq!(header::BITTENSOR_METAL_RPC_BLOCK_NUMBER_OR_HASH_HASH, 1);
    assert_eq!(header::BITTENSOR_METAL_RPC_BLOCK_NUMBER_OR_HASH_LATEST, 2);
    assert_eq!(header::BITTENSOR_METAL_RPC_BLOCK_NUMBER_OR_HASH_EARLIEST, 3);
    assert_eq!(header::BITTENSOR_METAL_RPC_BLOCK_NUMBER_OR_HASH_PENDING, 4);
    assert_eq!(header::BITTENSOR_METAL_RPC_BLOCK_NUMBER_OR_HASH_SAFE, 5);
    assert_eq!(header::BITTENSOR_METAL_RPC_BLOCK_NUMBER_OR_HASH_FINALIZED, 6);
    assert_eq!(header::BITTENSOR_METAL_RPC_RESPONSE_RESULT, 0);
    assert_eq!(header::BITTENSOR_METAL_RPC_RESPONSE_ERROR, 1);

    // Verify field offsets of the 11 core carrier structs.
    assert_eq!(
        offset_of!(header::BittensorMetalEd25519Seed, bytes),
        offset_of!(Ed25519Seed, bytes)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalSr25519MiniSecret, bytes),
        offset_of!(Sr25519MiniSecret, bytes)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalSr25519Keypair, bytes),
        offset_of!(Sr25519Keypair, bytes)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalSr25519SignInput, context),
        offset_of!(Sr25519SignInput, context)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalSr25519SignInput, message),
        offset_of!(Sr25519SignInput, message)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalSr25519SigningEntropy, bytes),
        offset_of!(Sr25519SigningEntropy, bytes)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalTimelockEncryptionEntropy, scalar_le),
        offset_of!(EncryptionEntropy, scalar_le)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalTimelockEncryptionEntropy, aes_key),
        offset_of!(EncryptionEntropy, aes_key)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalTimelockEncryptionEntropy, nonce),
        offset_of!(EncryptionEntropy, nonce)
    );
    assert_eq!(offset_of!(header::BittensorMetalUid, value), offset_of!(Uid, value));
    assert_eq!(offset_of!(header::BittensorMetalWeight, value), offset_of!(Weight, value));
    assert_eq!(
        offset_of!(header::BittensorMetalWeightConstraint, max_weight_limit),
        offset_of!(Constraint, max_weight_limit)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalWeightConstraint, min_allowed_weights),
        offset_of!(Constraint, min_allowed_weights)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalShieldEncryptSeed, m),
        offset_of!(ShieldEncryptSeed, encapsulation_seed)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalShieldEncryptSeed, nonce),
        offset_of!(ShieldEncryptSeed, nonce)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalEcdsaPrivateKey, bytes),
        offset_of!(EcdsaPrivateKey, bytes)
    );

    // Verify field offsets of the 7 FN-1 input structs.
    assert_eq!(
        offset_of!(header::BittensorMetalDrandPulse, public_key),
        offset_of!(DrandPulse, public_key)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalDrandPulse, signature),
        offset_of!(DrandPulse, signature)
    );
    assert_eq!(offset_of!(header::BittensorMetalDrandPulse, round), offset_of!(DrandPulse, round));
    assert_eq!(
        offset_of!(header::BittensorMetalDrandPulse, randomness),
        offset_of!(DrandPulse, randomness)
    );

    assert_eq!(
        offset_of!(header::BittensorMetalSubtensorSigningTransactionInput, account),
        offset_of!(SigningTransactionInput, account)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalSubtensorSigningTransactionInput, encoded_header),
        offset_of!(SigningTransactionInput, encoded_header)
    );
    assert_eq!(
        offset_of!(
            header::BittensorMetalSubtensorSigningTransactionInput,
            last_runtime_upgrade_proof_nodes
        ),
        offset_of!(SigningTransactionInput, last_runtime_upgrade_proof_nodes)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalSubtensorSigningTransactionInput, preimage_calls),
        offset_of!(SigningTransactionInput, preimage_calls)
    );

    assert_eq!(
        offset_of!(header::BittensorMetalMetadataProofInput, call),
        offset_of!(MetadataProofInput, call)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalMetadataProofInput, extension),
        offset_of!(MetadataProofInput, extension)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalMetadataProofInput, implicit),
        offset_of!(MetadataProofInput, implicit)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalMetadataProofInput, decimals),
        offset_of!(MetadataProofInput, decimals)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalMetadataProofInput, token_symbol),
        offset_of!(MetadataProofInput, token_symbol)
    );

    assert_eq!(
        offset_of!(header::BittensorMetalShieldProofInput, call),
        offset_of!(ShieldProofInput, call)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalShieldProofInput, extension),
        offset_of!(ShieldProofInput, extension)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalShieldProofInput, implicit),
        offset_of!(ShieldProofInput, implicit)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalShieldProofInput, outer_extension),
        offset_of!(ShieldProofInput, outer_extension)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalShieldProofInput, outer_implicit),
        offset_of!(ShieldProofInput, outer_implicit)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalShieldProofInput, decimals),
        offset_of!(ShieldProofInput, decimals)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalShieldProofInput, token_symbol),
        offset_of!(ShieldProofInput, token_symbol)
    );

    assert_eq!(
        offset_of!(header::BittensorMetalMetadataProofTypeInput, root_type_id),
        offset_of!(MetadataProofTypeInput, root_type_id)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalMetadataProofTypeInput, encoded_value),
        offset_of!(MetadataProofTypeInput, encoded_value)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalMetadataProofTypeInput, decimals),
        offset_of!(MetadataProofTypeInput, decimals)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalMetadataProofTypeInput, token_symbol),
        offset_of!(MetadataProofTypeInput, token_symbol)
    );

    assert_eq!(
        offset_of!(header::BittensorMetalRuntimeTransaction, call),
        offset_of!(RuntimeTransaction, call)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalRuntimeTransaction, extension),
        offset_of!(RuntimeTransaction, extension)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalRuntimeTransaction, implicit),
        offset_of!(RuntimeTransaction, implicit)
    );

    assert_eq!(
        offset_of!(header::BittensorMetalRpcBtauthRequest, method),
        offset_of!(BtauthRequest, method)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalRpcBtauthRequest, target),
        offset_of!(BtauthRequest, target)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalRpcBtauthRequest, body),
        offset_of!(BtauthRequest, body)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalRpcBtauthRequest, nonce_ns),
        offset_of!(BtauthRequest, nonce_ns)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalRpcBtauthRequest, sender),
        offset_of!(BtauthRequest, sender)
    );
    assert_eq!(
        offset_of!(header::BittensorMetalRpcBtauthRequest, receiver),
        offset_of!(BtauthRequest, receiver)
    );
}

#[test]
fn opaque_c_carriers_and_size_macros_match_actual_storage() {
    let pairs: [(&str, usize, usize); 66] = [
        ("SCALE_U128_BYTES", header::BITTENSOR_METAL_SCALE_U128_BYTES as usize, U128_BYTES),
        ("SCALE_U256_BYTES", header::BITTENSOR_METAL_SCALE_U256_BYTES as usize, U256_BYTES),
        (
            "SCALE_COMPACT_MAX_BYTES",
            header::BITTENSOR_METAL_SCALE_COMPACT_MAX_BYTES as usize,
            MAX_ENCODED_BYTES,
        ),
        (
            "CRYPTO_ACCOUNT_ID_BYTES",
            header::BITTENSOR_METAL_CRYPTO_ACCOUNT_ID_BYTES as usize,
            ss58::ACCOUNT_ID_BYTES,
        ),
        (
            "CRYPTO_HASH256_BYTES",
            header::BITTENSOR_METAL_CRYPTO_HASH256_BYTES as usize,
            BLAKE2_256_BYTES,
        ),
        (
            "CRYPTO_HASH128_BYTES",
            header::BITTENSOR_METAL_CRYPTO_HASH128_BYTES as usize,
            BLAKE2_128_BYTES,
        ),
        (
            "CRYPTO_HASH64_BYTES",
            header::BITTENSOR_METAL_CRYPTO_HASH64_BYTES as usize,
            TWOX_64_BYTES,
        ),
        (
            "CRYPTO_PUBLIC_KEY_BYTES",
            header::BITTENSOR_METAL_CRYPTO_PUBLIC_KEY_BYTES as usize,
            ed25519::PUBLIC_KEY_BYTES,
        ),
        (
            "CRYPTO_CHAIN_CODE_BYTES",
            header::BITTENSOR_METAL_CRYPTO_CHAIN_CODE_BYTES as usize,
            sr25519::CHAIN_CODE_BYTES,
        ),
        (
            "CRYPTO_SIGNATURE_BYTES",
            header::BITTENSOR_METAL_CRYPTO_SIGNATURE_BYTES as usize,
            ed25519::SIGNATURE_BYTES,
        ),
        (
            "CRYPTO_ECDSA_SIGNATURE_BYTES",
            header::BITTENSOR_METAL_CRYPTO_ECDSA_SIGNATURE_BYTES as usize,
            ecdsa::SIGNATURE_BYTES,
        ),
        (
            "CRYPTO_ECDSA_PRIVATE_KEY_BYTES",
            header::BITTENSOR_METAL_CRYPTO_ECDSA_PRIVATE_KEY_BYTES as usize,
            size_of::<EcdsaPrivateKey>(),
        ),
        (
            "CRYPTO_ED25519_SEED_BYTES",
            header::BITTENSOR_METAL_CRYPTO_ED25519_SEED_BYTES as usize,
            ed25519::SEED_BYTES,
        ),
        (
            "CRYPTO_MINI_SECRET_BYTES",
            header::BITTENSOR_METAL_CRYPTO_MINI_SECRET_BYTES as usize,
            sr25519::MINI_SECRET_BYTES,
        ),
        (
            "CRYPTO_SR25519_KEYPAIR_BYTES",
            header::BITTENSOR_METAL_CRYPTO_SR25519_KEYPAIR_BYTES as usize,
            sr25519::KEYPAIR_BYTES,
        ),
        (
            "CRYPTO_SR25519_SIGNING_ENTROPY_BYTES",
            header::BITTENSOR_METAL_CRYPTO_SR25519_SIGNING_ENTROPY_BYTES as usize,
            sr25519::ENTROPY_BYTES,
        ),
        (
            "CRYPTO_SS58_MAX_BYTES",
            header::BITTENSOR_METAL_CRYPTO_SS58_MAX_BYTES as usize,
            ss58::MAX_ADDRESS_BYTES,
        ),
        (
            "CRYPTO_MNEMONIC_MAX_BYTES",
            header::BITTENSOR_METAL_CRYPTO_MNEMONIC_MAX_BYTES as usize,
            bip39::MAX_MNEMONIC_BYTES,
        ),
        (
            "CRYPTO_MNEMONIC_ENTROPY_MAX_BYTES",
            header::BITTENSOR_METAL_CRYPTO_MNEMONIC_ENTROPY_MAX_BYTES as usize,
            bip39::MAX_ENTROPY_BYTES,
        ),
        (
            "TIMELOCK_PUBLIC_KEY_BYTES",
            header::BITTENSOR_METAL_TIMELOCK_PUBLIC_KEY_BYTES as usize,
            g2::COMPRESSED_BYTES,
        ),
        (
            "TIMELOCK_SIGNATURE_BYTES",
            header::BITTENSOR_METAL_TIMELOCK_SIGNATURE_BYTES as usize,
            FP_BYTES,
        ),
        (
            "TIMELOCK_RANDOMNESS_BYTES",
            header::BITTENSOR_METAL_TIMELOCK_RANDOMNESS_BYTES as usize,
            size_of::<DrandRandomness>(),
        ),
        ("TIMELOCK_SCALAR_BYTES", header::BITTENSOR_METAL_TIMELOCK_SCALAR_BYTES as usize, FR_BYTES),
        (
            "TIMELOCK_AES_KEY_BYTES",
            header::BITTENSOR_METAL_TIMELOCK_AES_KEY_BYTES as usize,
            aes_gcm::KEY_BYTES,
        ),
        (
            "TIMELOCK_NONCE_BYTES",
            header::BITTENSOR_METAL_TIMELOCK_NONCE_BYTES as usize,
            aes_gcm::NONCE_BYTES,
        ),
        (
            "SHIELD_ENCAPSULATION_KEY_BYTES",
            header::BITTENSOR_METAL_SHIELD_ENCAPSULATION_KEY_BYTES as usize,
            shield_kem::ENCAPSULATION_KEY_BYTES,
        ),
        (
            "SHIELD_DECAPSULATION_KEY_BYTES",
            header::BITTENSOR_METAL_SHIELD_DECAPSULATION_KEY_BYTES as usize,
            shield_kem::DECAPSULATION_KEY_BYTES,
        ),
        (
            "SHIELD_NONCE_BYTES",
            header::BITTENSOR_METAL_SHIELD_NONCE_BYTES as usize,
            shield_aead::NONCE_BYTES,
        ),
        (
            "SHIELD_SEED_BYTES",
            header::BITTENSOR_METAL_SHIELD_SEED_BYTES as usize,
            shield_kem::SEED_BYTES,
        ),
        (
            "METADATA_HASH_BYTES",
            header::BITTENSOR_METAL_METADATA_HASH_BYTES as usize,
            BLAKE2_256_BYTES,
        ),
        (
            "RUNTIME_SIGNING_MESSAGE_MAX_BYTES",
            header::BITTENSOR_METAL_RUNTIME_SIGNING_MESSAGE_MAX_BYTES as usize,
            MAX_SIGNING_MESSAGE_BYTES,
        ),
        (
            "SUBTENSOR_CALL_PREIMAGE_RELATION_BYTES",
            header::BITTENSOR_METAL_SUBTENSOR_CALL_PREIMAGE_RELATION_BYTES as usize,
            size_of::<CallPreimageRelation>(),
        ),
        (
            "SUBTENSOR_CALL_PREIMAGE_RELATION_ALIGNMENT",
            header::BITTENSOR_METAL_SUBTENSOR_CALL_PREIMAGE_RELATION_ALIGNMENT as usize,
            align_of::<CallPreimageRelation>(),
        ),
        (
            "SUBTENSOR_VERSIONED_ORDER_BYTES",
            header::BM_EVAL_SUBTENSOR_VERSIONED_ORDER_BYTES as usize,
            VERSIONED_ORDER_BYTES,
        ),
        (
            "SUBTENSOR_VERSIONED_ORDER_ALIGNMENT",
            header::BM_EVAL_SUBTENSOR_VERSIONED_ORDER_ALIGNMENT as usize,
            VERSIONED_ORDER_ALIGNMENT,
        ),
        (
            "SUBTENSOR_VERSIONED_ORDER_MULTISIGNATURE_ENCODED_BYTES",
            header::BITTENSOR_METAL_SUBTENSOR_VERSIONED_ORDER_MULTISIGNATURE_ENCODED_BYTES as usize,
            MULTISIGNATURE_BYTES,
        ),
        (
            "EVM_PUBLIC_KEY_BYTES",
            header::BITTENSOR_METAL_EVM_PUBLIC_KEY_BYTES as usize,
            EVM_PUBLIC_KEY_BYTES,
        ),
        (
            "BITTENSOR_METAL_CRYPTO_MLDSA65_SEED_BYTES",
            header::BITTENSOR_METAL_CRYPTO_MLDSA65_SEED_BYTES as usize,
            crypto::mldsa::SEED_BYTES,
        ),
        (
            "BITTENSOR_METAL_CRYPTO_MLDSA65_RANDOMNESS_BYTES",
            header::BITTENSOR_METAL_CRYPTO_MLDSA65_RANDOMNESS_BYTES as usize,
            crypto::mldsa::RND_BYTES,
        ),
        (
            "BITTENSOR_METAL_CRYPTO_MLDSA65_PUBLIC_KEY_BYTES",
            header::BITTENSOR_METAL_CRYPTO_MLDSA65_PUBLIC_KEY_BYTES as usize,
            crypto::mldsa::PUBLIC_KEY_BYTES,
        ),
        (
            "BITTENSOR_METAL_CRYPTO_MLDSA65_SECRET_KEY_BYTES",
            header::BITTENSOR_METAL_CRYPTO_MLDSA65_SECRET_KEY_BYTES as usize,
            crypto::mldsa::SECRET_KEY_BYTES,
        ),
        (
            "BITTENSOR_METAL_CRYPTO_MLDSA65_SIGNATURE_BYTES",
            header::BITTENSOR_METAL_CRYPTO_MLDSA65_SIGNATURE_BYTES as usize,
            crypto::mldsa::SIGNATURE_BYTES,
        ),
        (
            "BITTENSOR_METAL_CRYPTO_MLDSA65_TR_BYTES",
            header::BITTENSOR_METAL_CRYPTO_MLDSA65_TR_BYTES as usize,
            crypto::mldsa::TR_BYTES,
        ),
        (
            "BITTENSOR_METAL_CRYPTO_MLDSA65_MU_BYTES",
            header::BITTENSOR_METAL_CRYPTO_MLDSA65_MU_BYTES as usize,
            crypto::mldsa::MU_BYTES,
        ),
        (
            "BITTENSOR_METAL_CRYPTO_FALCON_SEED_BYTES",
            header::BITTENSOR_METAL_CRYPTO_FALCON_SEED_BYTES as usize,
            crypto::falcon::SEED_BYTES,
        ),
        (
            "BITTENSOR_METAL_CRYPTO_FALCON512_PUBLIC_KEY_BYTES",
            header::BITTENSOR_METAL_CRYPTO_FALCON512_PUBLIC_KEY_BYTES as usize,
            crypto::falcon::PUBLIC_KEY_BYTES_512,
        ),
        (
            "BITTENSOR_METAL_CRYPTO_FALCON512_SECRET_KEY_BYTES",
            header::BITTENSOR_METAL_CRYPTO_FALCON512_SECRET_KEY_BYTES as usize,
            crypto::falcon::SECRET_KEY_BYTES_512,
        ),
        (
            "BITTENSOR_METAL_CRYPTO_FALCON512_SIGNATURE_BYTES",
            header::BITTENSOR_METAL_CRYPTO_FALCON512_SIGNATURE_BYTES as usize,
            crypto::falcon::SIGNATURE_BYTES_512,
        ),
        (
            "BITTENSOR_METAL_CRYPTO_FALCON1024_PUBLIC_KEY_BYTES",
            header::BITTENSOR_METAL_CRYPTO_FALCON1024_PUBLIC_KEY_BYTES as usize,
            crypto::falcon::PUBLIC_KEY_BYTES_1024,
        ),
        (
            "BITTENSOR_METAL_CRYPTO_FALCON1024_SECRET_KEY_BYTES",
            header::BITTENSOR_METAL_CRYPTO_FALCON1024_SECRET_KEY_BYTES as usize,
            crypto::falcon::SECRET_KEY_BYTES_1024,
        ),
        (
            "BITTENSOR_METAL_CRYPTO_FALCON1024_SIGNATURE_BYTES",
            header::BITTENSOR_METAL_CRYPTO_FALCON1024_SIGNATURE_BYTES as usize,
            crypto::falcon::SIGNATURE_BYTES_1024,
        ),
        (
            "BITTENSOR_METAL_SHIELD_MAX_CIPHERTEXT_BYTES",
            header::BITTENSOR_METAL_SHIELD_MAX_CIPHERTEXT_BYTES as usize,
            shield::ciphertext::MAX_CIPHERTEXT_BYTES,
        ),
        (
            "BITTENSOR_METAL_SHIELD_MAX_CALL_BYTES",
            header::BITTENSOR_METAL_SHIELD_MAX_CALL_BYTES as usize,
            shield::ciphertext::MAX_CALL_BYTES,
        ),
        (
            "BITTENSOR_METAL_SUBTENSOR_HASHED_COMMITMENT_BYTES",
            header::BITTENSOR_METAL_SUBTENSOR_HASHED_COMMITMENT_BYTES as usize,
            subtensor::authorization::hashed::COMMITMENT_BYTES,
        ),
        (
            "BITTENSOR_METAL_SUBTENSOR_HASHED_DESCRIPTOR_BYTES",
            header::BITTENSOR_METAL_SUBTENSOR_HASHED_DESCRIPTOR_BYTES as usize,
            subtensor::authorization::hashed::DESCRIPTOR_BYTES,
        ),
        (
            "BITTENSOR_METAL_SUBTENSOR_HASHED_SIGNER_ADDRESS_BYTES",
            header::BITTENSOR_METAL_SUBTENSOR_HASHED_SIGNER_ADDRESS_BYTES as usize,
            subtensor::authorization::hashed::SIGNER_ADDRESS_BYTES,
        ),
        (
            "BITTENSOR_METAL_SUBTENSOR_HASHED_MESSAGE_ENVELOPE_BYTES",
            header::BITTENSOR_METAL_SUBTENSOR_HASHED_MESSAGE_ENVELOPE_BYTES as usize,
            subtensor::authorization::message::ENVELOPE_BYTES,
        ),
        (
            "BITTENSOR_METAL_SUBTENSOR_HASHED_RECEIVING_ADDRESS_BYTES",
            header::BITTENSOR_METAL_SUBTENSOR_HASHED_RECEIVING_ADDRESS_BYTES as usize,
            subtensor::authorization::receiving::HASHED_ADDRESS_BYTES,
        ),
        (
            "BITTENSOR_METAL_SUBTENSOR_PQ_COMMITMENT_BYTES",
            header::BITTENSOR_METAL_SUBTENSOR_PQ_COMMITMENT_BYTES as usize,
            subtensor::authorization::pq_descriptor::COMMITMENT_BYTES,
        ),
        (
            "BITTENSOR_METAL_SUBTENSOR_PQ_DESCRIPTOR_BYTES",
            header::BITTENSOR_METAL_SUBTENSOR_PQ_DESCRIPTOR_BYTES as usize,
            subtensor::authorization::pq_descriptor::DESCRIPTOR_BYTES,
        ),
        (
            "BITTENSOR_METAL_SUBTENSOR_PQ_RECEIVING_ADDRESS_BYTES",
            header::BITTENSOR_METAL_SUBTENSOR_PQ_RECEIVING_ADDRESS_BYTES as usize,
            subtensor::authorization::receiving::PQ_ADDRESS_BYTES,
        ),
        (
            "BITTENSOR_METAL_SUBTENSOR_MLDSA65_SIGNER_ADDRESS_BYTES",
            header::BITTENSOR_METAL_SUBTENSOR_MLDSA65_SIGNER_ADDRESS_BYTES as usize,
            subtensor::authorization::mldsa::SIGNER_ADDRESS_BYTES,
        ),
        (
            "BITTENSOR_METAL_SUBTENSOR_FALCON512_SIGNER_ADDRESS_BYTES",
            header::BITTENSOR_METAL_SUBTENSOR_FALCON512_SIGNER_ADDRESS_BYTES as usize,
            subtensor::authorization::falcon::SIGNER_ADDRESS_BYTES_512,
        ),
        (
            "BITTENSOR_METAL_SUBTENSOR_FALCON1024_SIGNER_ADDRESS_BYTES",
            header::BITTENSOR_METAL_SUBTENSOR_FALCON1024_SIGNER_ADDRESS_BYTES as usize,
            subtensor::authorization::falcon::SIGNER_ADDRESS_BYTES_1024,
        ),
        (
            "BITTENSOR_METAL_SUBTENSOR_EVM_ALIAS_STORAGE_KEY_BYTES",
            header::BITTENSOR_METAL_SUBTENSOR_EVM_ALIAS_STORAGE_KEY_BYTES as usize,
            subtensor::evm_aliases::STORAGE_KEY_BYTES,
        ),
        (
            "BITTENSOR_METAL_RPC_BTAUTH_HASHED_SIGNATURE_BYTES",
            header::BITTENSOR_METAL_RPC_BTAUTH_HASHED_SIGNATURE_BYTES as usize,
            subtensor::authorization::message::ENVELOPE_BYTES,
        ),
    ];
    for (name, c_value, rust_value) in pairs {
        assert_eq!(c_value, rust_value, "{name}");
    }

    // Verify all 11 unified cursor typedef sizes and alignments (align 8 across 32/64-bit).
    assert_eq!(size_of::<header::BittensorMetalValueCursor>(), VALUE_CURSOR_BYTES);
    assert_eq!(align_of::<header::BittensorMetalValueCursor>(), 8);
    assert_eq!(size_of::<header::BittensorMetalValueEncoderCursor>(), VALUE_ENCODER_CURSOR_BYTES);
    assert_eq!(align_of::<header::BittensorMetalValueEncoderCursor>(), 8);
    assert_eq!(size_of::<header::BittensorMetalTypePathCursor>(), TYPE_PATH_CURSOR_BYTES);
    assert_eq!(align_of::<header::BittensorMetalTypePathCursor>(), 8);
    assert_eq!(size_of::<header::BittensorMetalExtrinsicCursor>(), EXTRINSIC_CURSOR_BYTES);
    assert_eq!(align_of::<header::BittensorMetalExtrinsicCursor>(), 8);
    assert_eq!(
        size_of::<header::BittensorMetalMetadataProofTransactionExtensionCursor>(),
        PROOF_EXTENSION_CURSOR_BYTES
    );
    assert_eq!(align_of::<header::BittensorMetalMetadataProofTransactionExtensionCursor>(), 8);
    assert_eq!(
        size_of::<header::BittensorMetalSubtensorCallPreimageCursor>(),
        CALL_PREIMAGE_CURSOR_BYTES
    );
    assert_eq!(align_of::<header::BittensorMetalSubtensorCallPreimageCursor>(), 8);
    assert_eq!(
        size_of::<header::BittensorMetalSubtensorCallPreimageRelation>(),
        header::BITTENSOR_METAL_SUBTENSOR_CALL_PREIMAGE_RELATION_BYTES as usize
    );
    assert_eq!(
        align_of::<header::BittensorMetalSubtensorCallPreimageRelation>(),
        header::BITTENSOR_METAL_SUBTENSOR_CALL_PREIMAGE_RELATION_ALIGNMENT as usize
    );
    assert_eq!(
        size_of::<header::BittensorMetalSubtensorCallPreimageValueCursor>(),
        CALL_PREIMAGE_VALUE_CURSOR_BYTES
    );
    assert_eq!(align_of::<header::BittensorMetalSubtensorCallPreimageValueCursor>(), 8);
    assert_eq!(
        size_of::<header::BittensorMetalSubtensorVersionedOrderValueCursor>(),
        VERSIONED_ORDER_VALUE_CURSOR_BYTES
    );
    assert_eq!(align_of::<header::BittensorMetalSubtensorVersionedOrderValueCursor>(), 8);
    assert_eq!(
        size_of::<header::BittensorMetalShieldTransactionValueCursor>(),
        SHIELD_TRANSACTION_VALUE_CURSOR_BYTES
    );
    assert_eq!(align_of::<header::BittensorMetalShieldTransactionValueCursor>(), 8);
    assert_eq!(
        size_of::<header::BittensorMetalSubtensorCallPreimageTypePathCursor>(),
        CALL_PREIMAGE_TYPE_PATH_CURSOR_BYTES
    );
    assert_eq!(align_of::<header::BittensorMetalSubtensorCallPreimageTypePathCursor>(), 8);
    assert_eq!(
        size_of::<header::BittensorMetalShieldTransactionTypePathCursor>(),
        SHIELD_TRANSACTION_TYPE_PATH_CURSOR_BYTES
    );
    assert_eq!(align_of::<header::BittensorMetalShieldTransactionTypePathCursor>(), 8);

    // Opaque workspace-backed handles stay incomplete (zero-sized in bindgen).
    assert_eq!(size_of::<header::BittensorMetalMetadata>(), 0);
    assert_eq!(size_of::<header::BittensorMetalMetadataProofTransaction>(), 0);
    assert_eq!(size_of::<header::BittensorMetalMetadataProofValueCursor>(), 0);
    assert_eq!(size_of::<header::BittensorMetalSubtensorSigningTransaction>(), 0);
    assert_eq!(size_of::<header::BittensorMetalSubtensorVersionedOrder>(), 0);
    assert_eq!(size_of::<header::BittensorMetalShieldTransaction>(), 0);
    assert_eq!(size_of::<header::BittensorMetalShieldEncryptedTransaction>(), 0);
}

#[test]
fn scale_and_version_macros_match_their_items() {
    assert_eq!(header::BITTENSOR_METAL_SCALE_U128_BYTES as usize, U128_BYTES);
    assert_eq!(header::BITTENSOR_METAL_SCALE_U256_BYTES as usize, U256_BYTES);
    assert_eq!(header::BITTENSOR_METAL_SCALE_COMPACT_MAX_BYTES as usize, MAX_ENCODED_BYTES);
    assert_eq!(
        (header::BITTENSOR_METAL_FALSE, header::BITTENSOR_METAL_TRUE),
        (u32::from(false), u32::from(true))
    );
    let mut version = Slice { ptr: std::ptr::null(), len: 0 };
    // SAFETY: the out-pointer comes from a live exclusive reference.
    let status = unsafe { bittensor_metal_version(Some(NonNull::from(&mut version))) };
    assert_eq!(status, Status::Ok);
    // SAFETY: a successful call lends `len` static bytes.
    let text = unsafe { std::slice::from_raw_parts(version.ptr, version.len) };
    let macro_text = CStr::from_bytes_with_nul(header::BITTENSOR_METAL_VERSION_STRING)
        .expect("a C string")
        .to_bytes();
    assert_eq!(text, macro_text);
    let parts = format!(
        "{}.{}.{}",
        header::BITTENSOR_METAL_VERSION_MAJOR,
        header::BITTENSOR_METAL_VERSION_MINOR,
        header::BITTENSOR_METAL_VERSION_PATCH
    );
    assert_eq!(text, parts.as_bytes());
}
