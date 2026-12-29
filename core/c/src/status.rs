//! The status every export returns, its names, and the library version.

use core::ffi::{CStr, c_char};
use core::ptr;

use crate::range::{ExtentError, RangesError};
use crate::slice::PointerError;

/// Number of statuses the header defines.
pub const STATUS_COUNT: usize = 77;

/// The NUL-terminated version string: the workspace version and the header's `BT_VERSION_STRING`.
const VERSION_BYTES: &[u8] = concat!(env!("CARGO_PKG_VERSION"), "\0").as_bytes();

const _: () = assert!(
    CStr::from_bytes_with_nul(VERSION_BYTES).is_ok(),
    "CARGO_PKG_VERSION must be valid NUL-terminated C text without interior NULs",
);

/// Outcome of an export, frozen as the header's `BT_STATUS_` values grouped by subsystem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Status {
    /// The call succeeded and wrote every out-parameter.
    Ok = 0,
    /// An argument is null, out of its domain or names no value.
    InvalidArgument = 1,
    /// A writable range overlaps another range of the same call.
    OverlappingRanges = 2,
    /// An output buffer is shorter than the result.
    OutputTooSmall = 3,
    /// The scratch buffer is shorter than the operation needs.
    InsufficientScratch = 4,
    /// The metadata workspace is shorter than the metadata needs.
    InsufficientWorkspace = 5,
    /// A buffer or pointer lacks the alignment its type requires.
    MisalignedBuffer = 6,
    /// The cursor or handle has already been used up.
    Consumed = 7,

    /// SCALE input ends before the value does.
    ScaleEndOfInput = 10,
    /// SCALE input is not a canonical encoding of the value.
    ScaleMalformed = 11,

    /// A key, signature, mnemonic or other cryptographic input is malformed.
    CryptoMalformed = 20,
    /// A derivation path holds a soft junction where only hard ones apply.
    CryptoSoftKeyInPath = 21,
    /// The signature does not verify.
    CryptoVerificationFailed = 22,
    /// The multisig signatories are not sorted.
    CryptoSignatoriesOutOfOrder = 23,
    /// The multisig signatories repeat an account.
    CryptoDuplicateSignatory = 24,

    /// The drand round is not one the timelock accepts.
    TimelockInvalidRound = 30,
    /// A timelock ciphertext or key is malformed.
    TimelockMalformed = 31,
    /// The drand signature does not verify.
    TimelockVerificationFailed = 32,
    /// The timelock ciphertext does not authenticate.
    TimelockAuthenticationFailed = 33,
    /// The decrypted identity does not match the ciphertext.
    TimelockFullIdentMismatch = 34,
    /// A timelock field or group operation has no result.
    TimelockArithmeticFailed = 35,
    /// A timelock scalar is out of range.
    TimelockInvalidScalar = 36,

    /// The shield encapsulation key is invalid.
    ShieldInvalidKey = 40,
    /// The shield ciphertext is malformed.
    ShieldCiphertextMalformed = 41,
    /// The shield ciphertext does not authenticate.
    ShieldAuthenticationFailed = 42,
    /// The shield key does not hash to the expected key hash.
    ShieldKeyHashMismatch = 43,
    /// The shield key is past its validity.
    ShieldKeyExpired = 44,
    /// The shield nonce does not match the transaction.
    ShieldNonceMismatch = 45,
    /// The shield validity does not match the transaction.
    ShieldValidityMismatch = 46,

    /// The metadata bytes are not valid metadata.
    MetadataMalformed = 50,
    /// The metadata version is not one the library supports.
    MetadataUnsupportedVersion = 51,
    /// The metadata does not hash to the expected digest.
    MetadataHashMismatch = 52,
    /// The metadata has no such pallet, item or object.
    MetadataUnknownObject = 53,
    /// The type is not a variant type.
    MetadataTypeNotVariant = 54,
    /// The variant type has no such variant.
    MetadataUnknownVariant = 55,
    /// The metadata proof holds no value for the storage key.
    MetadataStorageAbsent = 56,
    /// The metadata nests types deeper than the library allows.
    MetadataNestingTooDeep = 57,
    /// The metadata proof lacks a node the value needs.
    MetadataProofIncomplete = 58,

    /// The metadata has no such call.
    RuntimeUnknownCall = 60,
    /// The metadata has no such storage entry.
    RuntimeUnknownStorageEntry = 61,
    /// The metadata has no such runtime API method.
    RuntimeUnknownApiMethod = 62,
    /// The metadata has no such constant.
    RuntimeUnknownConstant = 63,
    /// The metadata has no such type.
    RuntimeUnknownType = 64,
    /// The metadata has no such view function.
    RuntimeUnknownViewFunction = 65,
    /// The metadata has no such transaction extension.
    RuntimeUnknownTransactionExtension = 66,
    /// The storage key hasher does not reveal the key.
    RuntimeOpaqueStorageKey = 67,
    /// A value does not have the shape of the type it encodes.
    RuntimeEncodeMismatch = 68,
    /// Bytes do not decode as the type the metadata gives them.
    RuntimeDecodeMalformed = 69,
    /// The extrinsic version is not one the library supports.
    RuntimeUnsupportedExtrinsicVersion = 70,
    /// A runtime value nests deeper than the library allows.
    RuntimeNestingTooDeep = 71,
    /// The handle was made from other metadata.
    RuntimeMetadataMismatch = 72,

    /// An EVM input is malformed or out of range.
    EvmInvalidInput = 80,
    /// An EVM signature is invalid.
    EvmInvalidSignature = 81,
    /// An EVM transaction encoding is malformed.
    EvmTransactionMalformed = 82,
    /// The EVM transaction type is not one the library supports.
    EvmUnsupportedTransactionType = 83,

    /// The JSON-RPC text is not valid JSON.
    RpcJsonMalformed = 90,
    /// The JSON-RPC text nests deeper than the parser allows.
    RpcNestingTooDeep = 91,
    /// The JSON-RPC response answers another request id.
    RpcIdMismatch = 92,
    /// The JSON-RPC response is not a valid envelope.
    RpcInvalidEnvelope = 93,
    /// The JSON-RPC result does not have the expected form.
    RpcResultMalformed = 94,

    /// The weight uids and values differ in length.
    SubtensorWeightVecNotEqualSize = 100,
    /// The weight uids repeat a uid.
    SubtensorDuplicateUids = 101,
    /// A weight exceeds the maximum the subnet allows.
    SubtensorMaxWeightExceeded = 102,
    /// The weights are fewer than the subnet requires.
    SubtensorWeightVecLengthIsLow = 103,
    /// The mechanism id is not valid for the subnet.
    SubtensorInvalidMechanism = 104,
    /// The netuid is not a valid subnet id.
    SubtensorInvalidNetuid = 105,
    /// The block hash does not match the one signed.
    SubtensorBlockHashMismatch = 106,
    /// The era birth block does not match the one signed.
    SubtensorEraBirthMismatch = 107,
    /// The genesis hash does not match the one signed.
    SubtensorGenesisHashMismatch = 108,
    /// The call preimage was built from other metadata.
    SubtensorCallPreimageMetadataMismatch = 109,
    /// The call preimage does not lead to the root call.
    SubtensorCallPreimageRootMismatch = 110,
    /// The call preimage is not part of the call.
    SubtensorCallPreimageUnrelated = 111,
    /// The call preimage is given twice.
    SubtensorCallPreimageDuplicate = 112,
    /// Two call preimages share one hash.
    SubtensorCallPreimageHashCollision = 113,
    /// The versioned order is invalid.
    SubtensorVersionedOrderInvalid = 114,
    /// The versioned order names another signer.
    SubtensorVersionedOrderSignerMismatch = 115,
    /// The versioned order variant is not one the library supports.
    SubtensorUnsupportedVersionedOrderVariant = 116,
}

const _: () = assert!(size_of::<Status>() == size_of::<u32>(), "a status crosses as a u32");

/// Reasons a `u32` is not a status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusError {
    /// The value names no status.
    UnknownStatus,
}

impl TryFrom<u32> for Status {
    type Error = StatusError;

    fn try_from(value: u32) -> Result<Self, StatusError> {
        Self::parse(value).ok_or(StatusError::UnknownStatus)
    }
}

impl Status {
    /// Converts a raw `BtStatus` integer into a [`Status`], or `None` when unassigned.
    #[must_use]
    #[expect(clippy::too_many_lines, reason = "one arm per frozen status of include/bittensor.h")]
    pub const fn parse(value: u32) -> Option<Self> {
        match value {
            0 => Some(Self::Ok),
            1 => Some(Self::InvalidArgument),
            2 => Some(Self::OverlappingRanges),
            3 => Some(Self::OutputTooSmall),
            4 => Some(Self::InsufficientScratch),
            5 => Some(Self::InsufficientWorkspace),
            6 => Some(Self::MisalignedBuffer),
            7 => Some(Self::Consumed),
            10 => Some(Self::ScaleEndOfInput),
            11 => Some(Self::ScaleMalformed),
            20 => Some(Self::CryptoMalformed),
            21 => Some(Self::CryptoSoftKeyInPath),
            22 => Some(Self::CryptoVerificationFailed),
            23 => Some(Self::CryptoSignatoriesOutOfOrder),
            24 => Some(Self::CryptoDuplicateSignatory),
            30 => Some(Self::TimelockInvalidRound),
            31 => Some(Self::TimelockMalformed),
            32 => Some(Self::TimelockVerificationFailed),
            33 => Some(Self::TimelockAuthenticationFailed),
            34 => Some(Self::TimelockFullIdentMismatch),
            35 => Some(Self::TimelockArithmeticFailed),
            36 => Some(Self::TimelockInvalidScalar),
            40 => Some(Self::ShieldInvalidKey),
            41 => Some(Self::ShieldCiphertextMalformed),
            42 => Some(Self::ShieldAuthenticationFailed),
            43 => Some(Self::ShieldKeyHashMismatch),
            44 => Some(Self::ShieldKeyExpired),
            45 => Some(Self::ShieldNonceMismatch),
            46 => Some(Self::ShieldValidityMismatch),
            50 => Some(Self::MetadataMalformed),
            51 => Some(Self::MetadataUnsupportedVersion),
            52 => Some(Self::MetadataHashMismatch),
            53 => Some(Self::MetadataUnknownObject),
            54 => Some(Self::MetadataTypeNotVariant),
            55 => Some(Self::MetadataUnknownVariant),
            56 => Some(Self::MetadataStorageAbsent),
            57 => Some(Self::MetadataNestingTooDeep),
            58 => Some(Self::MetadataProofIncomplete),
            60 => Some(Self::RuntimeUnknownCall),
            61 => Some(Self::RuntimeUnknownStorageEntry),
            62 => Some(Self::RuntimeUnknownApiMethod),
            63 => Some(Self::RuntimeUnknownConstant),
            64 => Some(Self::RuntimeUnknownType),
            65 => Some(Self::RuntimeUnknownViewFunction),
            66 => Some(Self::RuntimeUnknownTransactionExtension),
            67 => Some(Self::RuntimeOpaqueStorageKey),
            68 => Some(Self::RuntimeEncodeMismatch),
            69 => Some(Self::RuntimeDecodeMalformed),
            70 => Some(Self::RuntimeUnsupportedExtrinsicVersion),
            71 => Some(Self::RuntimeNestingTooDeep),
            72 => Some(Self::RuntimeMetadataMismatch),
            80 => Some(Self::EvmInvalidInput),
            81 => Some(Self::EvmInvalidSignature),
            82 => Some(Self::EvmTransactionMalformed),
            83 => Some(Self::EvmUnsupportedTransactionType),
            90 => Some(Self::RpcJsonMalformed),
            91 => Some(Self::RpcNestingTooDeep),
            92 => Some(Self::RpcIdMismatch),
            93 => Some(Self::RpcInvalidEnvelope),
            94 => Some(Self::RpcResultMalformed),
            100 => Some(Self::SubtensorWeightVecNotEqualSize),
            101 => Some(Self::SubtensorDuplicateUids),
            102 => Some(Self::SubtensorMaxWeightExceeded),
            103 => Some(Self::SubtensorWeightVecLengthIsLow),
            104 => Some(Self::SubtensorInvalidMechanism),
            105 => Some(Self::SubtensorInvalidNetuid),
            106 => Some(Self::SubtensorBlockHashMismatch),
            107 => Some(Self::SubtensorEraBirthMismatch),
            108 => Some(Self::SubtensorGenesisHashMismatch),
            109 => Some(Self::SubtensorCallPreimageMetadataMismatch),
            110 => Some(Self::SubtensorCallPreimageRootMismatch),
            111 => Some(Self::SubtensorCallPreimageUnrelated),
            112 => Some(Self::SubtensorCallPreimageDuplicate),
            113 => Some(Self::SubtensorCallPreimageHashCollision),
            114 => Some(Self::SubtensorVersionedOrderInvalid),
            115 => Some(Self::SubtensorVersionedOrderSignerMismatch),
            116 => Some(Self::SubtensorUnsupportedVersionedOrderVariant),
            _ => None,
        }
    }

    /// The status of a caller buffer with no address interval.
    #[must_use]
    pub const fn extent(failure: ExtentError) -> Self {
        match failure {
            ExtentError::AddressOverflow | ExtentError::MissingPointer => Self::InvalidArgument,
        }
    }

    /// The status of the buffers of a call that are not admitted together.
    #[must_use]
    pub const fn ranges(failure: RangesError) -> Self {
        match failure {
            RangesError::InvalidExtent(extent) => Self::extent(extent),
            RangesError::UnexpectedOverlap => Self::OverlappingRanges,
        }
    }

    /// The status of an export whose steps return their failure status.
    #[must_use]
    pub const fn from_result(result: Result<(), Self>) -> Self {
        match result {
            Ok(()) => Self::Ok,
            Err(failure) => failure,
        }
    }

    /// The status of an out-parameter that is not admitted.
    #[must_use]
    pub const fn pointer(failure: PointerError) -> Self {
        match failure {
            PointerError::AddressOverflow | PointerError::MissingPointer => Self::InvalidArgument,
            PointerError::InvalidAlignment => Self::MisalignedBuffer,
        }
    }

    /// The header's NUL-terminated C identifier for the status.
    #[must_use]
    #[expect(clippy::too_many_lines, reason = "one arm per frozen status of include/bittensor.h")]
    pub const fn c_name(self) -> &'static CStr {
        match self {
            Self::Ok => c"BT_STATUS_OK",
            Self::InvalidArgument => c"BT_STATUS_INVALID_ARGUMENT",
            Self::OverlappingRanges => c"BT_STATUS_OVERLAPPING_RANGES",
            Self::OutputTooSmall => c"BT_STATUS_OUTPUT_TOO_SMALL",
            Self::InsufficientScratch => c"BT_STATUS_INSUFFICIENT_SCRATCH",
            Self::InsufficientWorkspace => c"BT_STATUS_INSUFFICIENT_WORKSPACE",
            Self::MisalignedBuffer => c"BT_STATUS_MISALIGNED_BUFFER",
            Self::Consumed => c"BT_STATUS_CONSUMED",
            Self::ScaleEndOfInput => c"BT_STATUS_SCALE_END_OF_INPUT",
            Self::ScaleMalformed => c"BT_STATUS_SCALE_MALFORMED",
            Self::CryptoMalformed => c"BT_STATUS_CRYPTO_MALFORMED",
            Self::CryptoSoftKeyInPath => c"BT_STATUS_CRYPTO_SOFT_KEY_IN_PATH",
            Self::CryptoVerificationFailed => c"BT_STATUS_CRYPTO_VERIFICATION_FAILED",
            Self::CryptoSignatoriesOutOfOrder => c"BT_STATUS_CRYPTO_SIGNATORIES_OUT_OF_ORDER",
            Self::CryptoDuplicateSignatory => c"BT_STATUS_CRYPTO_DUPLICATE_SIGNATORY",
            Self::TimelockInvalidRound => c"BT_STATUS_TIMELOCK_INVALID_ROUND",
            Self::TimelockMalformed => c"BT_STATUS_TIMELOCK_MALFORMED",
            Self::TimelockVerificationFailed => c"BT_STATUS_TIMELOCK_VERIFICATION_FAILED",
            Self::TimelockAuthenticationFailed => c"BT_STATUS_TIMELOCK_AUTHENTICATION_FAILED",
            Self::TimelockFullIdentMismatch => c"BT_STATUS_TIMELOCK_FULL_IDENT_MISMATCH",
            Self::TimelockArithmeticFailed => c"BT_STATUS_TIMELOCK_ARITHMETIC_FAILED",
            Self::TimelockInvalidScalar => c"BT_STATUS_TIMELOCK_INVALID_SCALAR",
            Self::ShieldInvalidKey => c"BT_STATUS_SHIELD_INVALID_KEY",
            Self::ShieldCiphertextMalformed => c"BT_STATUS_SHIELD_CIPHERTEXT_MALFORMED",
            Self::ShieldAuthenticationFailed => c"BT_STATUS_SHIELD_AUTHENTICATION_FAILED",
            Self::ShieldKeyHashMismatch => c"BT_STATUS_SHIELD_KEY_HASH_MISMATCH",
            Self::ShieldKeyExpired => c"BT_STATUS_SHIELD_KEY_EXPIRED",
            Self::ShieldNonceMismatch => c"BT_STATUS_SHIELD_NONCE_MISMATCH",
            Self::ShieldValidityMismatch => c"BT_STATUS_SHIELD_VALIDITY_MISMATCH",
            Self::MetadataMalformed => c"BT_STATUS_METADATA_MALFORMED",
            Self::MetadataUnsupportedVersion => c"BT_STATUS_METADATA_UNSUPPORTED_VERSION",
            Self::MetadataHashMismatch => c"BT_STATUS_METADATA_HASH_MISMATCH",
            Self::MetadataUnknownObject => c"BT_STATUS_METADATA_UNKNOWN_OBJECT",
            Self::MetadataTypeNotVariant => c"BT_STATUS_METADATA_TYPE_NOT_VARIANT",
            Self::MetadataUnknownVariant => c"BT_STATUS_METADATA_UNKNOWN_VARIANT",
            Self::MetadataStorageAbsent => c"BT_STATUS_METADATA_STORAGE_ABSENT",
            Self::MetadataNestingTooDeep => c"BT_STATUS_METADATA_NESTING_TOO_DEEP",
            Self::MetadataProofIncomplete => c"BT_STATUS_METADATA_PROOF_INCOMPLETE",
            Self::RuntimeUnknownCall => c"BT_STATUS_RUNTIME_UNKNOWN_CALL",
            Self::RuntimeUnknownStorageEntry => c"BT_STATUS_RUNTIME_UNKNOWN_STORAGE_ENTRY",
            Self::RuntimeUnknownApiMethod => c"BT_STATUS_RUNTIME_UNKNOWN_API_METHOD",
            Self::RuntimeUnknownConstant => c"BT_STATUS_RUNTIME_UNKNOWN_CONSTANT",
            Self::RuntimeUnknownType => c"BT_STATUS_RUNTIME_UNKNOWN_TYPE",
            Self::RuntimeUnknownViewFunction => c"BT_STATUS_RUNTIME_UNKNOWN_VIEW_FUNCTION",
            Self::RuntimeUnknownTransactionExtension => {
                c"BT_STATUS_RUNTIME_UNKNOWN_TRANSACTION_EXTENSION"
            }
            Self::RuntimeOpaqueStorageKey => c"BT_STATUS_RUNTIME_OPAQUE_STORAGE_KEY",
            Self::RuntimeEncodeMismatch => c"BT_STATUS_RUNTIME_ENCODE_MISMATCH",
            Self::RuntimeDecodeMalformed => c"BT_STATUS_RUNTIME_DECODE_MALFORMED",
            Self::RuntimeUnsupportedExtrinsicVersion => {
                c"BT_STATUS_RUNTIME_UNSUPPORTED_EXTRINSIC_VERSION"
            }
            Self::RuntimeNestingTooDeep => c"BT_STATUS_RUNTIME_NESTING_TOO_DEEP",
            Self::RuntimeMetadataMismatch => c"BT_STATUS_RUNTIME_METADATA_MISMATCH",
            Self::EvmInvalidInput => c"BT_STATUS_EVM_INVALID_INPUT",
            Self::EvmInvalidSignature => c"BT_STATUS_EVM_INVALID_SIGNATURE",
            Self::EvmTransactionMalformed => c"BT_STATUS_EVM_TRANSACTION_MALFORMED",
            Self::EvmUnsupportedTransactionType => c"BT_STATUS_EVM_UNSUPPORTED_TRANSACTION_TYPE",
            Self::RpcJsonMalformed => c"BT_STATUS_RPC_JSON_MALFORMED",
            Self::RpcNestingTooDeep => c"BT_STATUS_RPC_NESTING_TOO_DEEP",
            Self::RpcIdMismatch => c"BT_STATUS_RPC_ID_MISMATCH",
            Self::RpcInvalidEnvelope => c"BT_STATUS_RPC_INVALID_ENVELOPE",
            Self::RpcResultMalformed => c"BT_STATUS_RPC_RESULT_MALFORMED",
            Self::SubtensorWeightVecNotEqualSize => {
                c"BT_STATUS_SUBTENSOR_WEIGHT_VEC_NOT_EQUAL_SIZE"
            }
            Self::SubtensorDuplicateUids => c"BT_STATUS_SUBTENSOR_DUPLICATE_UIDS",
            Self::SubtensorMaxWeightExceeded => c"BT_STATUS_SUBTENSOR_MAX_WEIGHT_EXCEEDED",
            Self::SubtensorWeightVecLengthIsLow => c"BT_STATUS_SUBTENSOR_WEIGHT_VEC_LENGTH_IS_LOW",
            Self::SubtensorInvalidMechanism => c"BT_STATUS_SUBTENSOR_INVALID_MECHANISM",
            Self::SubtensorInvalidNetuid => c"BT_STATUS_SUBTENSOR_INVALID_NETUID",
            Self::SubtensorBlockHashMismatch => c"BT_STATUS_SUBTENSOR_BLOCK_HASH_MISMATCH",
            Self::SubtensorEraBirthMismatch => c"BT_STATUS_SUBTENSOR_ERA_BIRTH_MISMATCH",
            Self::SubtensorGenesisHashMismatch => c"BT_STATUS_SUBTENSOR_GENESIS_HASH_MISMATCH",
            Self::SubtensorCallPreimageMetadataMismatch => {
                c"BT_STATUS_SUBTENSOR_CALL_PREIMAGE_METADATA_MISMATCH"
            }
            Self::SubtensorCallPreimageRootMismatch => {
                c"BT_STATUS_SUBTENSOR_CALL_PREIMAGE_ROOT_MISMATCH"
            }
            Self::SubtensorCallPreimageUnrelated => c"BT_STATUS_SUBTENSOR_CALL_PREIMAGE_UNRELATED",
            Self::SubtensorCallPreimageDuplicate => c"BT_STATUS_SUBTENSOR_CALL_PREIMAGE_DUPLICATE",
            Self::SubtensorCallPreimageHashCollision => {
                c"BT_STATUS_SUBTENSOR_CALL_PREIMAGE_HASH_COLLISION"
            }
            Self::SubtensorVersionedOrderInvalid => c"BT_STATUS_SUBTENSOR_VERSIONED_ORDER_INVALID",
            Self::SubtensorVersionedOrderSignerMismatch => {
                c"BT_STATUS_SUBTENSOR_VERSIONED_ORDER_SIGNER_MISMATCH"
            }
            Self::SubtensorUnsupportedVersionedOrderVariant => {
                c"BT_STATUS_SUBTENSOR_UNSUPPORTED_VERSIONED_ORDER_VARIANT"
            }
        }
    }
}

/// Returns a static NUL-terminated C string naming `status`, or null when unassigned.
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI pure static-string getter declared in include/bittensor.h returns *const c_char
pub const extern "C" fn bt_status_name(status: u32) -> *const c_char {
    match Status::parse(status) {
        Some(value) => value.c_name().as_ptr(),
        None => ptr::null(),
    }
}

/// Returns the static NUL-terminated library version string (`BT_VERSION_STRING`).
#[unsafe(no_mangle)]
pub const extern "C" fn bt_version() -> *const c_char {
    VERSION_BYTES.as_ptr().cast::<c_char>()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every defined status paired with its frozen numeric code.
    const ALL: [(u32, Status); STATUS_COUNT] = [
        (0, Status::Ok),
        (1, Status::InvalidArgument),
        (2, Status::OverlappingRanges),
        (3, Status::OutputTooSmall),
        (4, Status::InsufficientScratch),
        (5, Status::InsufficientWorkspace),
        (6, Status::MisalignedBuffer),
        (7, Status::Consumed),
        (10, Status::ScaleEndOfInput),
        (11, Status::ScaleMalformed),
        (20, Status::CryptoMalformed),
        (21, Status::CryptoSoftKeyInPath),
        (22, Status::CryptoVerificationFailed),
        (23, Status::CryptoSignatoriesOutOfOrder),
        (24, Status::CryptoDuplicateSignatory),
        (30, Status::TimelockInvalidRound),
        (31, Status::TimelockMalformed),
        (32, Status::TimelockVerificationFailed),
        (33, Status::TimelockAuthenticationFailed),
        (34, Status::TimelockFullIdentMismatch),
        (35, Status::TimelockArithmeticFailed),
        (36, Status::TimelockInvalidScalar),
        (40, Status::ShieldInvalidKey),
        (41, Status::ShieldCiphertextMalformed),
        (42, Status::ShieldAuthenticationFailed),
        (43, Status::ShieldKeyHashMismatch),
        (44, Status::ShieldKeyExpired),
        (45, Status::ShieldNonceMismatch),
        (46, Status::ShieldValidityMismatch),
        (50, Status::MetadataMalformed),
        (51, Status::MetadataUnsupportedVersion),
        (52, Status::MetadataHashMismatch),
        (53, Status::MetadataUnknownObject),
        (54, Status::MetadataTypeNotVariant),
        (55, Status::MetadataUnknownVariant),
        (56, Status::MetadataStorageAbsent),
        (57, Status::MetadataNestingTooDeep),
        (58, Status::MetadataProofIncomplete),
        (60, Status::RuntimeUnknownCall),
        (61, Status::RuntimeUnknownStorageEntry),
        (62, Status::RuntimeUnknownApiMethod),
        (63, Status::RuntimeUnknownConstant),
        (64, Status::RuntimeUnknownType),
        (65, Status::RuntimeUnknownViewFunction),
        (66, Status::RuntimeUnknownTransactionExtension),
        (67, Status::RuntimeOpaqueStorageKey),
        (68, Status::RuntimeEncodeMismatch),
        (69, Status::RuntimeDecodeMalformed),
        (70, Status::RuntimeUnsupportedExtrinsicVersion),
        (71, Status::RuntimeNestingTooDeep),
        (72, Status::RuntimeMetadataMismatch),
        (80, Status::EvmInvalidInput),
        (81, Status::EvmInvalidSignature),
        (82, Status::EvmTransactionMalformed),
        (83, Status::EvmUnsupportedTransactionType),
        (90, Status::RpcJsonMalformed),
        (91, Status::RpcNestingTooDeep),
        (92, Status::RpcIdMismatch),
        (93, Status::RpcInvalidEnvelope),
        (94, Status::RpcResultMalformed),
        (100, Status::SubtensorWeightVecNotEqualSize),
        (101, Status::SubtensorDuplicateUids),
        (102, Status::SubtensorMaxWeightExceeded),
        (103, Status::SubtensorWeightVecLengthIsLow),
        (104, Status::SubtensorInvalidMechanism),
        (105, Status::SubtensorInvalidNetuid),
        (106, Status::SubtensorBlockHashMismatch),
        (107, Status::SubtensorEraBirthMismatch),
        (108, Status::SubtensorGenesisHashMismatch),
        (109, Status::SubtensorCallPreimageMetadataMismatch),
        (110, Status::SubtensorCallPreimageRootMismatch),
        (111, Status::SubtensorCallPreimageUnrelated),
        (112, Status::SubtensorCallPreimageDuplicate),
        (113, Status::SubtensorCallPreimageHashCollision),
        (114, Status::SubtensorVersionedOrderInvalid),
        (115, Status::SubtensorVersionedOrderSignerMismatch),
        (116, Status::SubtensorUnsupportedVersionedOrderVariant),
    ];

    #[test]
    fn status_values_and_names_match_frozen_ranges() {
        let mut count = 0_usize;
        for code in 0..=120_u32 {
            let pointer = bt_status_name(code);
            if let Ok(status) = Status::try_from(code) {
                count += 1;
                assert!(!pointer.is_null());
                // SAFETY: `bt_status_name` returns a static NUL-terminated C string for valid codes.
                let text = unsafe { CStr::from_ptr(pointer) };
                assert_eq!(text, status.c_name());
            } else {
                assert!(pointer.is_null(), "gap code {code} must return NULL");
            }
        }
        assert_eq!(count, STATUS_COUNT);
        for (expected, status) in ALL {
            #[expect(
                clippy::as_conversions,
                reason = "`as` reads the discriminant of a `#[repr(u32)]` enum"
            )]
            let discriminant = status as u32;
            assert_eq!(discriminant, expected);
            assert_eq!(Status::try_from(expected), Ok(status));
        }
        assert_eq!(Status::try_from(8), Err(StatusError::UnknownStatus));
        assert_eq!(Status::try_from(117), Err(StatusError::UnknownStatus));
        assert_eq!(Status::try_from(u32::MAX), Err(StatusError::UnknownStatus));
        assert!(bt_status_name(u32::MAX).is_null());
    }

    #[test]
    fn version_returns_the_static_c_string() {
        let pointer = bt_version();
        assert!(!pointer.is_null());
        // SAFETY: `bt_version` returns a static NUL-terminated C string.
        let text = unsafe { CStr::from_ptr(pointer) };
        assert_eq!(text, c"0.1.0");
    }

    #[test]
    fn admission_failures_map_to_the_frozen_statuses() {
        assert_eq!(Status::pointer(PointerError::AddressOverflow), Status::InvalidArgument);
        assert_eq!(Status::pointer(PointerError::InvalidAlignment), Status::MisalignedBuffer);
        assert_eq!(Status::pointer(PointerError::MissingPointer), Status::InvalidArgument);
        assert_eq!(Status::extent(ExtentError::AddressOverflow), Status::InvalidArgument);
        assert_eq!(Status::extent(ExtentError::MissingPointer), Status::InvalidArgument);
        assert_eq!(
            Status::ranges(RangesError::InvalidExtent(ExtentError::MissingPointer)),
            Status::InvalidArgument
        );
        assert_eq!(Status::ranges(RangesError::UnexpectedOverlap), Status::OverlappingRanges);
    }
}
