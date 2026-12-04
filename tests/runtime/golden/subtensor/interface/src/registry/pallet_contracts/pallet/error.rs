//! The type `Contracts` pallet error.

use crate::fixed::{self, DecodeError};

/// An error of the `Contracts` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// The upstream `InvalidSchedule` variant.
    InvalidSchedule = 0,
    /// The upstream `InvalidCallFlags` variant.
    InvalidCallFlags = 1,
    /// The upstream `OutOfGas` variant.
    OutOfGas = 2,
    /// The upstream `OutputBufferTooSmall` variant.
    OutputBufferTooSmall = 3,
    /// The upstream `TransferFailed` variant.
    InvalidTransfer = 4,
    /// The upstream `MaxCallDepthReached` variant.
    MaxCallDepthReached = 5,
    /// The upstream `ContractNotFound` variant.
    ContractNotFound = 6,
    /// The upstream `CodeTooLarge` variant.
    CodeTooLarge = 7,
    /// The upstream `CodeNotFound` variant.
    CodeNotFound = 8,
    /// The upstream `CodeInfoNotFound` variant.
    CodeInfoNotFound = 9,
    /// The upstream `OutOfBounds` variant.
    OutOfBounds = 10,
    /// The upstream `DecodingFailed` variant.
    InvalidDecoding = 11,
    /// The upstream `ContractTrapped` variant.
    ContractTrapped = 12,
    /// The upstream `ValueTooLarge` variant.
    ValueTooLarge = 13,
    /// The upstream `TerminatedWhileReentrant` variant.
    TerminatedWhileReentrant = 14,
    /// The upstream `InputForwarded` variant.
    InputForwarded = 15,
    /// The upstream `RandomSubjectTooLong` variant.
    RandomSubjectTooLong = 16,
    /// The upstream `TooManyTopics` variant.
    TooManyTopics = 17,
    /// The upstream `NoChainExtension` variant.
    NoChainExtension = 18,
    /// The upstream `XCMDecodeFailed` variant.
    InvalidXcmDecode = 19,
    /// The upstream `DuplicateContract` variant.
    DuplicateContract = 20,
    /// The upstream `TerminatedInConstructor` variant.
    TerminatedInConstructor = 21,
    /// The upstream `ReentranceDenied` variant.
    ReentranceDenied = 22,
    /// The upstream `StateChangeDenied` variant.
    StateChangeDenied = 23,
    /// The upstream `StorageDepositNotEnoughFunds` variant.
    StorageDepositNotEnoughFunds = 24,
    /// The upstream `StorageDepositLimitExhausted` variant.
    StorageDepositLimitExhausted = 25,
    /// The upstream `CodeInUse` variant.
    CodeInUse = 26,
    /// The upstream `ContractReverted` variant.
    ContractReverted = 27,
    /// The upstream `CodeRejected` variant.
    CodeRejected = 28,
    /// The upstream `Indeterministic` variant.
    Indeterministic = 29,
    /// The upstream `MigrationInProgress` variant.
    MigrationInProgress = 30,
    /// The upstream `NoMigrationPerformed` variant.
    NoMigrationPerformed = 31,
    /// The upstream `MaxDelegateDependenciesReached` variant.
    MaxDelegateDependenciesReached = 32,
    /// The upstream `DelegateDependencyNotFound` variant.
    DelegateDependencyNotFound = 33,
    /// The upstream `DelegateDependencyAlreadyExists` variant.
    DelegateDependencyAlreadyExists = 34,
    /// The upstream `CannotAddSelfAsDelegateDependency` variant.
    CannotAddSelfAsDelegateDependency = 35,
    /// The upstream `OutOfTransientStorage` variant.
    OutOfTransientStorage = 36,
}

const _: () = assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1, "one SCALE tag byte");

impl Kind {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::InvalidSchedule,
            1 => Self::InvalidCallFlags,
            2 => Self::OutOfGas,
            3 => Self::OutputBufferTooSmall,
            4 => Self::InvalidTransfer,
            5 => Self::MaxCallDepthReached,
            6 => Self::ContractNotFound,
            7 => Self::CodeTooLarge,
            8 => Self::CodeNotFound,
            9 => Self::CodeInfoNotFound,
            10 => Self::OutOfBounds,
            11 => Self::InvalidDecoding,
            12 => Self::ContractTrapped,
            13 => Self::ValueTooLarge,
            14 => Self::TerminatedWhileReentrant,
            15 => Self::InputForwarded,
            16 => Self::RandomSubjectTooLong,
            17 => Self::TooManyTopics,
            18 => Self::NoChainExtension,
            19 => Self::InvalidXcmDecode,
            20 => Self::DuplicateContract,
            21 => Self::TerminatedInConstructor,
            22 => Self::ReentranceDenied,
            23 => Self::StateChangeDenied,
            24 => Self::StorageDepositNotEnoughFunds,
            25 => Self::StorageDepositLimitExhausted,
            26 => Self::CodeInUse,
            27 => Self::ContractReverted,
            28 => Self::CodeRejected,
            29 => Self::Indeterministic,
            30 => Self::MigrationInProgress,
            31 => Self::NoMigrationPerformed,
            32 => Self::MaxDelegateDependenciesReached,
            33 => Self::DelegateDependencyNotFound,
            34 => Self::DelegateDependencyAlreadyExists,
            35 => Self::CannotAddSelfAsDelegateDependency,
            36 => Self::OutOfTransientStorage,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
