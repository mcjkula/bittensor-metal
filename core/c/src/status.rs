//! The status every export returns, its names, and the library version.

use core::ptr::NonNull;

use crate::range::{ExtentError, RangesError};
use crate::slice::{self, PointerError, Slice};

/// Number of statuses the header defines.
const STATUS_COUNT: usize = 81;

/// Every status, at the index of its value.
const STATUSES: [Status; STATUS_COUNT] = [
    Status::Ok,
    Status::InvalidArgument,
    Status::OverlappingRanges,
    Status::OutputTooSmall,
    Status::InsufficientScratch,
    Status::InsufficientWorkspace,
    Status::MetadataHashMismatch,
    Status::ScaleEndOfInput,
    Status::ScaleMalformed,
    Status::CryptoMalformed,
    Status::CryptoSoftKeyInPath,
    Status::TimelockInvalidRound,
    Status::TimelockMalformed,
    Status::TimelockVerificationFailed,
    Status::TimelockAuthenticationFailed,
    Status::TimelockFullIdentMismatch,
    Status::TimelockArithmeticFailed,
    Status::ShieldInvalidKey,
    Status::ShieldCiphertextMalformed,
    Status::ShieldAuthenticationFailed,
    Status::ShieldKeyHashMismatch,
    Status::MetadataMalformed,
    Status::RuntimeUnknownCall,
    Status::RuntimeUnknownStorageEntry,
    Status::RuntimeUnknownApiMethod,
    Status::RuntimeUnknownConstant,
    Status::RuntimeUnknownType,
    Status::RuntimeEncodeMismatch,
    Status::RuntimeDecodeMalformed,
    Status::EvmInvalidInput,
    Status::EvmInvalidSignature,
    Status::EvmTransactionMalformed,
    Status::RpcJsonMalformed,
    Status::RpcNestingTooDeep,
    Status::RpcIdMismatch,
    Status::RpcInvalidEnvelope,
    Status::RpcResultMalformed,
    Status::RuntimeUnknownViewFunction,
    Status::CryptoVerificationFailed,
    Status::RuntimeUnsupportedExtrinsicVersion,
    Status::MetadataUnsupportedVersion,
    Status::MetadataUnknownObject,
    Status::EvmUnsupportedTransactionType,
    Status::MisalignedBuffer,
    Status::SubtensorWeightVecNotEqualSize,
    Status::SubtensorDuplicateUids,
    Status::SubtensorMaxWeightExceeded,
    Status::SubtensorWeightVecLengthIsLow,
    Status::SubtensorInvalidMechanism,
    Status::CryptoSignatoriesOutOfOrder,
    Status::CryptoDuplicateSignatory,
    Status::RuntimeInvalidEraPeriod,
    Status::SubtensorInvalidNetuid,
    Status::TimelockInvalidScalar,
    Status::RuntimeUnknownTransactionExtension,
    Status::RuntimeOpaqueStorageKey,
    Status::MetadataTypeNotVariant,
    Status::MetadataUnknownVariant,
    Status::MetadataProofEncodingMismatch,
    Status::MetadataStorageAbsent,
    Status::MetadataNestingTooDeep,
    Status::RuntimeNestingTooDeep,
    Status::MetadataTooLarge,
    Status::MetadataTypeHeaderTooLarge,
    Status::MetadataProofIncomplete,
    Status::RuntimeMetadataMismatch,
    Status::SubtensorBlockHashMismatch,
    Status::SubtensorEraBirthMismatch,
    Status::Consumed,
    Status::SubtensorCallPreimageMetadataMismatch,
    Status::SubtensorCallPreimageRootMismatch,
    Status::SubtensorCallPreimageUnrelated,
    Status::SubtensorCallPreimageDuplicate,
    Status::SubtensorCallPreimageHashCollision,
    Status::SubtensorVersionedOrderInvalid,
    Status::SubtensorVersionedOrderSignerMismatch,
    Status::SubtensorUnsupportedVersionedOrderVariant,
    Status::SubtensorGenesisHashMismatch,
    Status::ShieldKeyExpired,
    Status::ShieldNonceMismatch,
    Status::ShieldValidityMismatch,
];

/// The version string: the workspace version and the header's `BITTENSOR_METAL_VERSION_STRING`.
#[expect(
    clippy::disallowed_macros,
    reason = "derives the library version string from Cargo.toml rather than duplicating it"
)]
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Outcome of an export, frozen as the header's `BITTENSOR_METAL_STATUS_` values.
///
/// A new outcome is appended; no value is renumbered or renamed.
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
    /// The metadata does not hash to the expected digest.
    MetadataHashMismatch = 6,
    /// SCALE input ends before the value does.
    ScaleEndOfInput = 7,
    /// SCALE input is not a canonical encoding of the value.
    ScaleMalformed = 8,
    /// A key, signature, mnemonic or other cryptographic input is malformed.
    CryptoMalformed = 9,
    /// A derivation path holds a soft junction where only hard ones apply.
    CryptoSoftKeyInPath = 10,
    /// The drand round is not one the timelock accepts.
    TimelockInvalidRound = 11,
    /// A timelock ciphertext or key is malformed.
    TimelockMalformed = 12,
    /// The drand signature does not verify.
    TimelockVerificationFailed = 13,
    /// The timelock ciphertext does not authenticate.
    TimelockAuthenticationFailed = 14,
    /// The decrypted identity does not match the ciphertext.
    TimelockFullIdentMismatch = 15,
    /// A timelock field or group operation has no result.
    TimelockArithmeticFailed = 16,
    /// The shield encapsulation key is invalid.
    ShieldInvalidKey = 17,
    /// The shield ciphertext is malformed.
    ShieldCiphertextMalformed = 18,
    /// The shield ciphertext does not authenticate.
    ShieldAuthenticationFailed = 19,
    /// The shield key does not hash to the expected key hash.
    ShieldKeyHashMismatch = 20,
    /// The metadata bytes are not valid metadata.
    MetadataMalformed = 21,
    /// The metadata has no such call.
    RuntimeUnknownCall = 22,
    /// The metadata has no such storage entry.
    RuntimeUnknownStorageEntry = 23,
    /// The metadata has no such runtime API method.
    RuntimeUnknownApiMethod = 24,
    /// The metadata has no such constant.
    RuntimeUnknownConstant = 25,
    /// The metadata has no such type.
    RuntimeUnknownType = 26,
    /// A value does not have the shape of the type it encodes.
    RuntimeEncodeMismatch = 27,
    /// Bytes do not decode as the type the metadata gives them.
    RuntimeDecodeMalformed = 28,
    /// An EVM input is malformed or out of range.
    EvmInvalidInput = 29,
    /// An EVM signature is invalid.
    EvmInvalidSignature = 30,
    /// An EVM transaction encoding is malformed.
    EvmTransactionMalformed = 31,
    /// The JSON-RPC text is not valid JSON.
    RpcJsonMalformed = 32,
    /// The JSON-RPC text nests deeper than the parser allows.
    RpcNestingTooDeep = 33,
    /// The JSON-RPC response answers another request id.
    RpcIdMismatch = 34,
    /// The JSON-RPC response is not a valid envelope.
    RpcInvalidEnvelope = 35,
    /// The JSON-RPC result does not have the expected form.
    RpcResultMalformed = 36,
    /// The metadata has no such view function.
    RuntimeUnknownViewFunction = 37,
    /// The signature does not verify.
    CryptoVerificationFailed = 38,
    /// The extrinsic version is not one the library supports.
    RuntimeUnsupportedExtrinsicVersion = 39,
    /// The metadata version is not one the library supports.
    MetadataUnsupportedVersion = 40,
    /// The metadata has no such pallet, item or object.
    MetadataUnknownObject = 41,
    /// The EVM transaction type is not one the library supports.
    EvmUnsupportedTransactionType = 42,
    /// A buffer or pointer lacks the alignment its type requires.
    MisalignedBuffer = 43,
    /// The weight uids and values differ in length.
    SubtensorWeightVecNotEqualSize = 44,
    /// The weight uids repeat a uid.
    SubtensorDuplicateUids = 45,
    /// A weight exceeds the maximum the subnet allows.
    SubtensorMaxWeightExceeded = 46,
    /// The weights are fewer than the subnet requires.
    SubtensorWeightVecLengthIsLow = 47,
    /// The mechanism id is not valid for the subnet.
    SubtensorInvalidMechanism = 48,
    /// The multisig signatories are not sorted.
    CryptoSignatoriesOutOfOrder = 49,
    /// The multisig signatories repeat an account.
    CryptoDuplicateSignatory = 50,
    /// The mortal era period is out of range.
    RuntimeInvalidEraPeriod = 51,
    /// The netuid is not a valid subnet id.
    SubtensorInvalidNetuid = 52,
    /// A timelock scalar is out of range.
    TimelockInvalidScalar = 53,
    /// The metadata has no such transaction extension.
    RuntimeUnknownTransactionExtension = 54,
    /// The storage key hasher does not reveal the key.
    RuntimeOpaqueStorageKey = 55,
    /// The type is not a variant type.
    MetadataTypeNotVariant = 56,
    /// The variant type has no such variant.
    MetadataUnknownVariant = 57,
    /// The metadata proof does not encode the expected bytes.
    MetadataProofEncodingMismatch = 58,
    /// The metadata proof holds no value for the storage key.
    MetadataStorageAbsent = 59,
    /// The metadata nests types deeper than the library allows.
    MetadataNestingTooDeep = 60,
    /// A runtime value nests deeper than the library allows.
    RuntimeNestingTooDeep = 61,
    /// The metadata is larger than the library accepts.
    MetadataTooLarge = 62,
    /// A metadata type header is larger than the library accepts.
    MetadataTypeHeaderTooLarge = 63,
    /// The metadata proof lacks a node the value needs.
    MetadataProofIncomplete = 64,
    /// The handle was made from other metadata.
    RuntimeMetadataMismatch = 65,
    /// The block hash does not match the one signed.
    SubtensorBlockHashMismatch = 66,
    /// The era birth block does not match the one signed.
    SubtensorEraBirthMismatch = 67,
    /// The cursor or handle has already been used up.
    Consumed = 68,
    /// The call preimage was built from other metadata.
    SubtensorCallPreimageMetadataMismatch = 69,
    /// The call preimage does not lead to the root call.
    SubtensorCallPreimageRootMismatch = 70,
    /// The call preimage is not part of the call.
    SubtensorCallPreimageUnrelated = 71,
    /// The call preimage is given twice.
    SubtensorCallPreimageDuplicate = 72,
    /// Two call preimages share one hash.
    SubtensorCallPreimageHashCollision = 73,
    /// The versioned order is invalid.
    SubtensorVersionedOrderInvalid = 74,
    /// The versioned order names another signer.
    SubtensorVersionedOrderSignerMismatch = 75,
    /// The versioned order variant is not one the library supports.
    SubtensorUnsupportedVersionedOrderVariant = 76,
    /// The genesis hash does not match the one signed.
    SubtensorGenesisHashMismatch = 77,
    /// The shield key is past its validity.
    ShieldKeyExpired = 78,
    /// The shield nonce does not match the transaction.
    ShieldNonceMismatch = 79,
    /// The shield validity does not match the transaction.
    ShieldValidityMismatch = 80,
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
        usize::try_from(value)
            .ok()
            .and_then(|index| STATUSES.get(index))
            .copied()
            .ok_or(StatusError::UnknownStatus)
    }
}

impl Status {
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

    /// The header's name of the status.
    #[must_use]
    #[expect(
        clippy::too_many_lines,
        reason = "one arm per frozen status of include/bittensor_metal.h"
    )]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Ok => "BITTENSOR_METAL_STATUS_OK",
            Self::InvalidArgument => "BITTENSOR_METAL_STATUS_INVALID_ARGUMENT",
            Self::OverlappingRanges => "BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES",
            Self::OutputTooSmall => "BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL",
            Self::InsufficientScratch => "BITTENSOR_METAL_STATUS_INSUFFICIENT_SCRATCH",
            Self::InsufficientWorkspace => "BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE",
            Self::MetadataHashMismatch => "BITTENSOR_METAL_STATUS_METADATA_HASH_MISMATCH",
            Self::ScaleEndOfInput => "BITTENSOR_METAL_STATUS_SCALE_END_OF_INPUT",
            Self::ScaleMalformed => "BITTENSOR_METAL_STATUS_SCALE_MALFORMED",
            Self::CryptoMalformed => "BITTENSOR_METAL_STATUS_CRYPTO_MALFORMED",
            Self::CryptoSoftKeyInPath => "BITTENSOR_METAL_STATUS_CRYPTO_SOFT_KEY_IN_PATH",
            Self::TimelockInvalidRound => "BITTENSOR_METAL_STATUS_TIMELOCK_INVALID_ROUND",
            Self::TimelockMalformed => "BITTENSOR_METAL_STATUS_TIMELOCK_MALFORMED",
            Self::TimelockVerificationFailed => {
                "BITTENSOR_METAL_STATUS_TIMELOCK_VERIFICATION_FAILED"
            }
            Self::TimelockAuthenticationFailed => {
                "BITTENSOR_METAL_STATUS_TIMELOCK_AUTHENTICATION_FAILED"
            }
            Self::TimelockFullIdentMismatch => {
                "BITTENSOR_METAL_STATUS_TIMELOCK_FULL_IDENT_MISMATCH"
            }
            Self::TimelockArithmeticFailed => "BITTENSOR_METAL_STATUS_TIMELOCK_ARITHMETIC_FAILED",
            Self::ShieldInvalidKey => "BITTENSOR_METAL_STATUS_SHIELD_INVALID_KEY",
            Self::ShieldCiphertextMalformed => "BITTENSOR_METAL_STATUS_SHIELD_CIPHERTEXT_MALFORMED",
            Self::ShieldAuthenticationFailed => {
                "BITTENSOR_METAL_STATUS_SHIELD_AUTHENTICATION_FAILED"
            }
            Self::ShieldKeyHashMismatch => "BITTENSOR_METAL_STATUS_SHIELD_KEY_HASH_MISMATCH",
            Self::MetadataMalformed => "BITTENSOR_METAL_STATUS_METADATA_MALFORMED",
            Self::RuntimeUnknownCall => "BITTENSOR_METAL_STATUS_RUNTIME_UNKNOWN_CALL",
            Self::RuntimeUnknownStorageEntry => {
                "BITTENSOR_METAL_STATUS_RUNTIME_UNKNOWN_STORAGE_ENTRY"
            }
            Self::RuntimeUnknownApiMethod => "BITTENSOR_METAL_STATUS_RUNTIME_UNKNOWN_API_METHOD",
            Self::RuntimeUnknownConstant => "BITTENSOR_METAL_STATUS_RUNTIME_UNKNOWN_CONSTANT",
            Self::RuntimeUnknownType => "BITTENSOR_METAL_STATUS_RUNTIME_UNKNOWN_TYPE",
            Self::RuntimeEncodeMismatch => "BITTENSOR_METAL_STATUS_RUNTIME_ENCODE_MISMATCH",
            Self::RuntimeDecodeMalformed => "BITTENSOR_METAL_STATUS_RUNTIME_DECODE_MALFORMED",
            Self::EvmInvalidInput => "BITTENSOR_METAL_STATUS_EVM_INVALID_INPUT",
            Self::EvmInvalidSignature => "BITTENSOR_METAL_STATUS_EVM_INVALID_SIGNATURE",
            Self::EvmTransactionMalformed => "BITTENSOR_METAL_STATUS_EVM_TRANSACTION_MALFORMED",
            Self::RpcJsonMalformed => "BITTENSOR_METAL_STATUS_RPC_JSON_MALFORMED",
            Self::RpcNestingTooDeep => "BITTENSOR_METAL_STATUS_RPC_NESTING_TOO_DEEP",
            Self::RpcIdMismatch => "BITTENSOR_METAL_STATUS_RPC_ID_MISMATCH",
            Self::RpcInvalidEnvelope => "BITTENSOR_METAL_STATUS_RPC_INVALID_ENVELOPE",
            Self::RpcResultMalformed => "BITTENSOR_METAL_STATUS_RPC_RESULT_MALFORMED",
            Self::RuntimeUnknownViewFunction => {
                "BITTENSOR_METAL_STATUS_RUNTIME_UNKNOWN_VIEW_FUNCTION"
            }
            Self::CryptoVerificationFailed => "BITTENSOR_METAL_STATUS_CRYPTO_VERIFICATION_FAILED",
            Self::RuntimeUnsupportedExtrinsicVersion => {
                "BITTENSOR_METAL_STATUS_RUNTIME_UNSUPPORTED_EXTRINSIC_VERSION"
            }
            Self::MetadataUnsupportedVersion => {
                "BITTENSOR_METAL_STATUS_METADATA_UNSUPPORTED_VERSION"
            }
            Self::MetadataUnknownObject => "BITTENSOR_METAL_STATUS_METADATA_UNKNOWN_OBJECT",
            Self::EvmUnsupportedTransactionType => {
                "BITTENSOR_METAL_STATUS_EVM_UNSUPPORTED_TRANSACTION_TYPE"
            }
            Self::MisalignedBuffer => "BITTENSOR_METAL_STATUS_MISALIGNED_BUFFER",
            Self::SubtensorWeightVecNotEqualSize => {
                "BITTENSOR_METAL_STATUS_SUBTENSOR_WEIGHT_VEC_NOT_EQUAL_SIZE"
            }
            Self::SubtensorDuplicateUids => "BITTENSOR_METAL_STATUS_SUBTENSOR_DUPLICATE_UIDS",
            Self::SubtensorMaxWeightExceeded => {
                "BITTENSOR_METAL_STATUS_SUBTENSOR_MAX_WEIGHT_EXCEEDED"
            }
            Self::SubtensorWeightVecLengthIsLow => {
                "BITTENSOR_METAL_STATUS_SUBTENSOR_WEIGHT_VEC_LENGTH_IS_LOW"
            }
            Self::SubtensorInvalidMechanism => "BITTENSOR_METAL_STATUS_SUBTENSOR_INVALID_MECHANISM",
            Self::CryptoSignatoriesOutOfOrder => {
                "BITTENSOR_METAL_STATUS_CRYPTO_SIGNATORIES_OUT_OF_ORDER"
            }
            Self::CryptoDuplicateSignatory => "BITTENSOR_METAL_STATUS_CRYPTO_DUPLICATE_SIGNATORY",
            Self::RuntimeInvalidEraPeriod => "BITTENSOR_METAL_STATUS_RUNTIME_INVALID_ERA_PERIOD",
            Self::SubtensorInvalidNetuid => "BITTENSOR_METAL_STATUS_SUBTENSOR_INVALID_NETUID",
            Self::TimelockInvalidScalar => "BITTENSOR_METAL_STATUS_TIMELOCK_INVALID_SCALAR",
            Self::RuntimeUnknownTransactionExtension => {
                "BITTENSOR_METAL_STATUS_RUNTIME_UNKNOWN_TRANSACTION_EXTENSION"
            }
            Self::RuntimeOpaqueStorageKey => "BITTENSOR_METAL_STATUS_RUNTIME_OPAQUE_STORAGE_KEY",
            Self::MetadataTypeNotVariant => "BITTENSOR_METAL_STATUS_METADATA_TYPE_NOT_VARIANT",
            Self::MetadataUnknownVariant => "BITTENSOR_METAL_STATUS_METADATA_UNKNOWN_VARIANT",
            Self::MetadataProofEncodingMismatch => {
                "BITTENSOR_METAL_STATUS_METADATA_PROOF_ENCODING_MISMATCH"
            }
            Self::MetadataStorageAbsent => "BITTENSOR_METAL_STATUS_METADATA_STORAGE_ABSENT",
            Self::MetadataNestingTooDeep => "BITTENSOR_METAL_STATUS_METADATA_NESTING_TOO_DEEP",
            Self::RuntimeNestingTooDeep => "BITTENSOR_METAL_STATUS_RUNTIME_NESTING_TOO_DEEP",
            Self::MetadataTooLarge => "BITTENSOR_METAL_STATUS_METADATA_TOO_LARGE",
            Self::MetadataTypeHeaderTooLarge => {
                "BITTENSOR_METAL_STATUS_METADATA_TYPE_HEADER_TOO_LARGE"
            }
            Self::MetadataProofIncomplete => "BITTENSOR_METAL_STATUS_METADATA_PROOF_INCOMPLETE",
            Self::RuntimeMetadataMismatch => "BITTENSOR_METAL_STATUS_RUNTIME_METADATA_MISMATCH",
            Self::SubtensorBlockHashMismatch => {
                "BITTENSOR_METAL_STATUS_SUBTENSOR_BLOCK_HASH_MISMATCH"
            }
            Self::SubtensorEraBirthMismatch => {
                "BITTENSOR_METAL_STATUS_SUBTENSOR_ERA_BIRTH_MISMATCH"
            }
            Self::Consumed => "BITTENSOR_METAL_STATUS_CONSUMED",
            Self::SubtensorCallPreimageMetadataMismatch => {
                "BITTENSOR_METAL_STATUS_SUBTENSOR_CALL_PREIMAGE_METADATA_MISMATCH"
            }
            Self::SubtensorCallPreimageRootMismatch => {
                "BITTENSOR_METAL_STATUS_SUBTENSOR_CALL_PREIMAGE_ROOT_MISMATCH"
            }
            Self::SubtensorCallPreimageUnrelated => {
                "BITTENSOR_METAL_STATUS_SUBTENSOR_CALL_PREIMAGE_UNRELATED"
            }
            Self::SubtensorCallPreimageDuplicate => {
                "BITTENSOR_METAL_STATUS_SUBTENSOR_CALL_PREIMAGE_DUPLICATE"
            }
            Self::SubtensorCallPreimageHashCollision => {
                "BITTENSOR_METAL_STATUS_SUBTENSOR_CALL_PREIMAGE_HASH_COLLISION"
            }
            Self::SubtensorVersionedOrderInvalid => {
                "BITTENSOR_METAL_STATUS_SUBTENSOR_VERSIONED_ORDER_INVALID"
            }
            Self::SubtensorVersionedOrderSignerMismatch => {
                "BITTENSOR_METAL_STATUS_SUBTENSOR_VERSIONED_ORDER_SIGNER_MISMATCH"
            }
            Self::SubtensorUnsupportedVersionedOrderVariant => {
                "BITTENSOR_METAL_STATUS_SUBTENSOR_UNSUPPORTED_VERSIONED_ORDER_VARIANT"
            }
            Self::SubtensorGenesisHashMismatch => {
                "BITTENSOR_METAL_STATUS_SUBTENSOR_GENESIS_HASH_MISMATCH"
            }
            Self::ShieldKeyExpired => "BITTENSOR_METAL_STATUS_SHIELD_KEY_EXPIRED",
            Self::ShieldNonceMismatch => "BITTENSOR_METAL_STATUS_SHIELD_NONCE_MISMATCH",
            Self::ShieldValidityMismatch => "BITTENSOR_METAL_STATUS_SHIELD_VALIDITY_MISMATCH",
        }
    }
}

/// Lends the header's name of `status` through `out_name`.
///
/// On [`Status::Ok`] `out_name` lends static bytes that outlive every caller. A value that names no
/// status returns [`Status::InvalidArgument`] and leaves `out_name` as it was.
///
/// # Safety
///
/// `out_name`, when not null, must be valid for a write of one [`Slice`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_status_name(
    status: u32,
    output_name: Option<NonNull<Slice>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { write_status_name(status, output_name) })
}

/// [`bittensor_metal_status_name`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_status_name`].
unsafe fn write_status_name(
    status: u32,
    output_name: Option<NonNull<Slice>>,
) -> Result<(), Status> {
    let output_name = slice::aligned(output_name).map_err(Status::pointer)?;
    let Ok(status) = Status::try_from(status) else { return Err(Status::InvalidArgument) };
    // SAFETY: `output_name` is admitted: not null, aligned and inside the address space; the caller
    // guarantees it is valid for a write of one `Slice`.
    unsafe { output_name.write(Slice::lent(status.name().as_bytes())) };
    Ok(())
}

/// Lends the library version string through `output_version`.
///
/// On [`Status::Ok`] `output_version` lends static bytes that outlive every caller.
///
/// # Safety
///
/// `output_version`, when not null, must be valid for a write of one [`Slice`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_version(output_version: Option<NonNull<Slice>>) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { write_version(output_version) })
}

/// [`bittensor_metal_version`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_version`].
unsafe fn write_version(output_version: Option<NonNull<Slice>>) -> Result<(), Status> {
    let output_version = slice::aligned(output_version).map_err(Status::pointer)?;
    // SAFETY: `output_version` is admitted: not null, aligned and inside the address space; the
    // caller guarantees it is valid for a write of one `Slice`.
    unsafe { output_version.write(Slice::lent(VERSION.as_bytes())) };
    Ok(())
}

#[cfg(test)]
mod tests {
    use core::num::NonZero;
    use core::ptr;

    use super::*;

    /// A slice that no export writes: its pointer and length are markers.
    const MARKER: Slice = Slice { ptr: ptr::without_provenance(0xA5A5), len: 0xA5A5 };

    /// Calls `bittensor_metal_status_name` with an aligned slot and returns its status and slot.
    fn name(status: u32) -> (Status, Slice) {
        let mut slot = MARKER;
        // SAFETY: the out-pointer comes from a live exclusive reference.
        let result = unsafe { bittensor_metal_status_name(status, Some(NonNull::from(&mut slot))) };
        (result, slot)
    }

    /// The address one byte after `addr`, which is never aligned for a [`Slice`] when `addr` is.
    fn next(addr: NonZero<usize>) -> NonZero<usize> {
        addr.saturating_add(1)
    }

    /// The bytes a slot lends.
    fn lent(slot: Slice) -> &'static [u8] {
        // SAFETY: every slot the tests read was written by an export, which lends static bytes.
        match unsafe { slot.bytes() } {
            Ok(bytes) => bytes,
            Err(_) => &[],
        }
    }

    #[test]
    fn status_values_are_frozen() {
        for (expected, status) in STATUSES.into_iter().enumerate() {
            #[expect(
                clippy::as_conversions,
                reason = "`as` reads the discriminant of a `#[repr(u32)]` enum"
            )]
            let value = status as u32;
            assert_eq!(usize::try_from(value), Ok(expected));
            assert_eq!(Status::try_from(value), Ok(status));
        }
    }

    #[test]
    fn values_past_the_last_status_name_none() {
        assert_eq!(Status::try_from(81), Err(StatusError::UnknownStatus));
        assert_eq!(Status::try_from(u32::MAX), Err(StatusError::UnknownStatus));
    }

    #[test]
    fn every_status_lends_its_header_name() {
        for value in 0..=80_u32 {
            let Ok(status) = Status::try_from(value) else { panic!("{value} names a status") };
            let (result, slot) = name(value);
            assert_eq!(result, Status::Ok);
            assert_eq!(lent(slot), status.name().as_bytes());
        }
        assert_eq!(lent(name(8).1), b"BITTENSOR_METAL_STATUS_SCALE_MALFORMED");
        assert_eq!(lent(name(80).1), b"BITTENSOR_METAL_STATUS_SHIELD_VALIDITY_MISMATCH");
    }

    #[test]
    fn an_unknown_status_leaves_the_slot_untouched() {
        let (result, slot) = name(81);
        assert_eq!(result, Status::InvalidArgument);
        assert_eq!((slot.ptr, slot.len), (MARKER.ptr, MARKER.len));
    }

    #[test]
    fn a_null_name_slot_is_an_invalid_argument() {
        // SAFETY: the export returns before it touches memory when the out-parameter is null.
        assert_eq!(unsafe { bittensor_metal_status_name(0, None) }, Status::InvalidArgument);
    }

    #[test]
    fn a_misaligned_name_slot_is_a_misaligned_buffer_and_untouched() {
        let mut backing = [MARKER; 2];
        let misaligned = NonNull::from(&mut backing).cast::<u8>().map_addr(next).cast::<Slice>();
        // SAFETY: the export rejects the misaligned pointer before it writes through it.
        let result = unsafe { bittensor_metal_status_name(0, Some(misaligned)) };
        assert_eq!(result, Status::MisalignedBuffer);
        assert_eq!(backing.map(|slot| (slot.ptr, slot.len)), [(MARKER.ptr, MARKER.len); 2]);
    }

    #[test]
    fn version_lends_the_header_version_string() {
        let mut slot = MARKER;
        // SAFETY: the out-pointer comes from a live exclusive reference.
        let result = unsafe { bittensor_metal_version(Some(NonNull::from(&mut slot))) };
        assert_eq!(result, Status::Ok);
        assert_eq!(lent(slot), b"0.1.0");
    }

    #[test]
    fn a_null_version_slot_is_an_invalid_argument() {
        // SAFETY: the export returns before it touches memory when the out-parameter is null.
        assert_eq!(unsafe { bittensor_metal_version(None) }, Status::InvalidArgument);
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
