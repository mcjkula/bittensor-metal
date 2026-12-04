//! The type `SubtensorModule` pallet error.

use crate::fixed::{self, DecodeError};

/// An error of the `SubtensorModule` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// The upstream `RootNetworkDoesNotExist` variant.
    RootNetworkDoesNotExist = 0,
    /// The upstream `InvalidIpType` variant.
    InvalidIpType = 1,
    /// The upstream `InvalidIpAddress` variant.
    InvalidIpAddress = 2,
    /// The upstream `InvalidPort` variant.
    InvalidPort = 3,
    /// The upstream `HotKeyNotRegisteredInSubNet` variant.
    HotKeyNotRegisteredInSubNet = 4,
    /// The upstream `HotKeyAccountNotExists` variant.
    HotKeyAccountNotExists = 5,
    /// The upstream `HotKeyNotRegisteredInNetwork` variant.
    HotKeyNotRegisteredInNetwork = 6,
    /// The upstream `NonAssociatedColdKey` variant.
    NonAssociatedColdKey = 7,
    /// The upstream `NotEnoughStake` variant.
    NotEnoughStake = 8,
    /// The upstream `NotEnoughStakeToWithdraw` variant.
    NotEnoughStakeToWithdraw = 9,
    /// The upstream `NotEnoughStakeToSetWeights` variant.
    NotEnoughStakeToSetWeights = 10,
    /// The upstream `NotEnoughStakeToSetChildkeys` variant.
    NotEnoughStakeToSetChildkeys = 11,
    /// The upstream `NotEnoughBalanceToStake` variant.
    NotEnoughBalanceToStake = 12,
    /// The upstream `BalanceWithdrawalError` variant.
    InvalidBalanceWithdrawal = 13,
    /// The upstream `ZeroBalanceAfterWithdrawn` variant.
    ZeroBalanceAfterWithdrawn = 14,
    /// The upstream `NeuronNoValidatorPermit` variant.
    NeuronNoValidatorPermit = 15,
    /// The upstream `WeightVecNotEqualSize` variant.
    WeightVecNotEqualSize = 16,
    /// The upstream `DuplicateUids` variant.
    DuplicateUids = 17,
    /// The upstream `UidVecContainInvalidOne` variant.
    UidVecContainInvalidOne = 18,
    /// The upstream `WeightVecLengthIsLow` variant.
    WeightVecLengthIsLow = 19,
    /// The upstream `TooManyRegistrationsThisBlock` variant.
    TooManyRegistrationsThisBlock = 20,
    /// The upstream `HotKeyAlreadyRegisteredInSubNet` variant.
    HotKeyAlreadyRegisteredInSubNet = 21,
    /// The upstream `NewHotKeyIsSameWithOld` variant.
    NewHotKeyIsSameWithOld = 22,
    /// The upstream `NewHotKeyNotCleanForRootSwap` variant.
    NewHotKeyNotCleanForRootSwap = 23,
    /// The upstream `InvalidWorkBlock` variant.
    InvalidWorkBlock = 24,
    /// The upstream `InvalidDifficulty` variant.
    InvalidDifficulty = 25,
    /// The upstream `InvalidSeal` variant.
    InvalidSeal = 26,
    /// The upstream `MaxWeightExceeded` variant.
    MaxWeightExceeded = 27,
    /// The upstream `HotKeyAlreadyDelegate` variant.
    HotKeyAlreadyDelegate = 28,
    /// The upstream `SettingWeightsTooFast` variant.
    SettingWeightsTooFast = 29,
    /// The upstream `IncorrectWeightVersionKey` variant.
    IncorrectWeightVersionKey = 30,
    /// The upstream `ServingRateLimitExceeded` variant.
    ServingRateLimitExceeded = 31,
    /// The upstream `UidsLengthExceedUidsInSubNet` variant.
    UidsLengthExceedUidsInSubNet = 32,
    /// The upstream `NetworkTxRateLimitExceeded` variant.
    NetworkTxRateLimitExceeded = 33,
    /// The upstream `DelegateTxRateLimitExceeded` variant.
    DelegateTxRateLimitExceeded = 34,
    /// The upstream `HotKeySetTxRateLimitExceeded` variant.
    HotKeySetTxRateLimitExceeded = 35,
    /// The upstream `StakingRateLimitExceeded` variant.
    StakingRateLimitExceeded = 36,
    /// The upstream `SubNetRegistrationDisabled` variant.
    SubNetRegistrationDisabled = 37,
    /// The upstream `TooManyRegistrationsThisInterval` variant.
    TooManyRegistrationsThisInterval = 38,
    /// The upstream `TransactorAccountShouldBeHotKey` variant.
    TransactorAccountShouldBeHotKey = 39,
    /// The upstream `FaucetDisabled` variant.
    FaucetDisabled = 40,
    /// The upstream `NotSubnetOwner` variant.
    NotSubnetOwner = 41,
    /// The upstream `RegistrationNotPermittedOnRootSubnet` variant.
    RegistrationNotPermittedOnRootSubnet = 42,
    /// The upstream `StakeTooLowForRoot` variant.
    StakeTooLowForRoot = 43,
    /// The upstream `AllNetworksInImmunity` variant.
    AllNetworksInImmunity = 44,
    /// The upstream `NotEnoughBalanceToPaySwapHotKey` variant.
    NotEnoughBalanceToPaySwapHotKey = 45,
    /// The upstream `NotRootSubnet` variant.
    NotRootSubnet = 46,
    /// The upstream `CanNotSetRootNetworkWeights` variant.
    CanNotSetRootNetworkWeights = 47,
    /// The upstream `NoNeuronIdAvailable` variant.
    NoNeuronIdAvailable = 48,
    /// The upstream `DelegateTakeTooLow` variant.
    DelegateTakeTooLow = 49,
    /// The upstream `DelegateTakeTooHigh` variant.
    DelegateTakeTooHigh = 50,
    /// The upstream `NoWeightsCommitFound` variant.
    NoWeightsCommitFound = 51,
    /// The upstream `InvalidRevealCommitHashNotMatch` variant.
    InvalidRevealCommitHashNotMatch = 52,
    /// The upstream `CommitRevealEnabled` variant.
    CommitRevealEnabled = 53,
    /// The upstream `CommitRevealDisabled` variant.
    CommitRevealDisabled = 54,
    /// The upstream `LiquidAlphaDisabled` variant.
    LiquidAlphaDisabled = 55,
    /// The upstream `AlphaHighTooLow` variant.
    AlphaHighTooLow = 56,
    /// The upstream `AlphaLowOutOfRange` variant.
    AlphaLowOutOfRange = 57,
    /// The upstream `ColdKeyAlreadyAssociated` variant.
    ColdKeyAlreadyAssociated = 58,
    /// The upstream `NotEnoughBalanceToPaySwapColdKey` variant.
    NotEnoughBalanceToPaySwapColdKey = 59,
    /// The upstream `InvalidChild` variant.
    InvalidChild = 60,
    /// The upstream `DuplicateChild` variant.
    DuplicateChild = 61,
    /// The upstream `ProportionOverflow` variant.
    ProportionOverflow = 62,
    /// The upstream `TooManyChildren` variant.
    TooManyChildren = 63,
    /// The upstream `TxRateLimitExceeded` variant.
    TxRateLimitExceeded = 64,
    /// The upstream `ColdkeySwapAnnouncementNotFound` variant.
    ColdkeySwapAnnouncementNotFound = 65,
    /// The upstream `ColdkeySwapTooEarly` variant.
    ColdkeySwapTooEarly = 66,
    /// The upstream `ColdkeySwapReannouncedTooEarly` variant.
    ColdkeySwapReannouncedTooEarly = 67,
    /// The upstream `AnnouncedColdkeyHashDoesNotMatch` variant.
    AnnouncedColdkeyHashDoesNotMatch = 68,
    /// The upstream `ColdkeySwapAlreadyDisputed` variant.
    ColdkeySwapAlreadyDisputed = 69,
    /// The upstream `NewColdKeyIsHotkey` variant.
    NewColdKeyIsHotkey = 70,
    /// The upstream `InvalidChildkeyTake` variant.
    InvalidChildkeyTake = 71,
    /// The upstream `TxChildkeyTakeRateLimitExceeded` variant.
    TxChildkeyTakeRateLimitExceeded = 72,
    /// The upstream `InvalidIdentity` variant.
    InvalidIdentity = 73,
    /// The upstream `MechanismDoesNotExist` variant.
    MechanismDoesNotExist = 74,
    /// The upstream `StakeUnavailable` variant.
    StakeUnavailable = 75,
    /// The upstream `SubnetNotExists` variant.
    SubnetNotExists = 76,
    /// The upstream `TooManyUnrevealedCommits` variant.
    TooManyUnrevealedCommits = 77,
    /// The upstream `ExpiredWeightCommit` variant.
    ExpiredWeightCommit = 78,
    /// The upstream `RevealTooEarly` variant.
    RevealTooEarly = 79,
    /// The upstream `InputLengthsUnequal` variant.
    InputLengthsUnequal = 80,
    /// The upstream `CommittingWeightsTooFast` variant.
    CommittingWeightsTooFast = 81,
    /// The upstream `AmountTooLow` variant.
    AmountTooLow = 82,
    /// The upstream `InsufficientLiquidity` variant.
    InsufficientLiquidity = 83,
    /// The upstream `SlippageTooHigh` variant.
    SlippageTooHigh = 84,
    /// The upstream `TransferDisallowed` variant.
    TransferDisallowed = 85,
    /// The upstream `ActivityCutoffTooLow` variant.
    ActivityCutoffTooLow = 86,
    /// The upstream `CallDisabled` variant.
    CallDisabled = 87,
    /// The upstream `FirstEmissionBlockNumberAlreadySet` variant.
    FirstEmissionBlockNumberAlreadySet = 88,
    /// The upstream `NeedWaitingMoreBlocksToStarCall` variant.
    NeedWaitingMoreBlocksToStarCall = 89,
    /// The upstream `NotEnoughAlphaOutToRecycle` variant.
    NotEnoughAlphaOutToRecycle = 90,
    /// The upstream `CannotBurnOrRecycleOnRootSubnet` variant.
    CannotBurnOrRecycleOnRootSubnet = 91,
    /// The upstream `UnableToRecoverPublicKey` variant.
    UnableToRecoverPublicKey = 92,
    /// The upstream `InvalidRecoveredPublicKey` variant.
    InvalidRecoveredPublicKey = 93,
    /// The upstream `SubtokenDisabled` variant.
    SubtokenDisabled = 94,
    /// The upstream `HotKeySwapOnSubnetIntervalNotPassed` variant.
    HotKeySwapOnSubnetIntervalNotPassed = 95,
    /// The upstream `KeepStakeBlockedByCollateral` variant.
    KeepStakeBlockedByCollateral = 96,
    /// The upstream `SameNetuid` variant.
    SameNetuid = 97,
    /// The upstream `InsufficientTaoBalance` variant.
    InsufficientTaoBalance = 98,
    /// The upstream `InvalidLeaseBeneficiary` variant.
    InvalidLeaseBeneficiary = 99,
    /// The upstream `LeaseCannotEndInThePast` variant.
    LeaseCannotEndInThePast = 100,
    /// The upstream `LeaseNetuidNotFound` variant.
    LeaseNetuidNotFound = 101,
    /// The upstream `LeaseDoesNotExist` variant.
    LeaseDoesNotExist = 102,
    /// The upstream `LeaseHasNoEndBlock` variant.
    LeaseHasNoEndBlock = 103,
    /// The upstream `LeaseHasNotEnded` variant.
    LeaseHasNotEnded = 104,
    /// The upstream `Overflow` variant.
    Overflow = 105,
    /// The upstream `BeneficiaryDoesNotOwnHotkey` variant.
    BeneficiaryDoesNotOwnHotkey = 106,
    /// The upstream `ExpectedBeneficiaryOrigin` variant.
    ExpectedBeneficiaryOrigin = 107,
    /// The upstream `AdminActionProhibitedDuringWeightsWindow` variant.
    AdminActionProhibitedDuringWeightsWindow = 108,
    /// The upstream `SymbolDoesNotExist` variant.
    SymbolDoesNotExist = 109,
    /// The upstream `SymbolAlreadyInUse` variant.
    SymbolAlreadyInUse = 110,
    /// The upstream `IncorrectCommitRevealVersion` variant.
    IncorrectCommitRevealVersion = 111,
    /// The upstream `InvalidRevealRound` variant.
    InvalidRevealRound = 112,
    /// The upstream `RevealPeriodTooLarge` variant.
    RevealPeriodTooLarge = 113,
    /// The upstream `RevealPeriodTooSmall` variant.
    RevealPeriodTooSmall = 114,
    /// The upstream `InvalidValue` variant.
    InvalidValue = 115,
    /// The upstream `SubnetLimitReached` variant.
    SubnetLimitReached = 116,
    /// The upstream `CannotAffordLockCost` variant.
    CannotAffordLockCost = 117,
    /// The upstream `EvmKeyAssociateRateLimitExceeded` variant.
    EvmKeyAssociateRateLimitExceeded = 118,
    /// The upstream `EvmKeyAssociationLimitExceeded` variant.
    EvmKeyAssociationLimitExceeded = 119,
    /// The upstream `SameAutoStakeHotkeyAlreadySet` variant.
    SameAutoStakeHotkeyAlreadySet = 120,
    /// The upstream `UidMapCouldNotBeCleared` variant.
    UidMapCouldNotBeCleared = 121,
    /// The upstream `TrimmingWouldExceedMaxImmunePercentage` variant.
    TrimmingWouldExceedMaxImmunePercentage = 122,
    /// The upstream `ChildParentInconsistency` variant.
    ChildParentInconsistency = 123,
    /// The upstream `InvalidRootClaimThreshold` variant.
    InvalidRootClaimThreshold = 124,
    /// The upstream `TooManyUIDsPerMechanism` variant.
    TooManyUiDsPerMechanism = 125,
    /// The upstream `VotingPowerTrackingNotEnabled` variant.
    VotingPowerTrackingNotEnabled = 126,
    /// The upstream `InvalidVotingPowerEmaAlpha` variant.
    InvalidVotingPowerEmaAlpha = 127,
    /// The upstream `Deprecated` variant.
    Deprecated = 128,
    /// The upstream `SubnetBuybackRateLimitExceeded` variant.
    SubnetBuybackRateLimitExceeded = 129,
    /// The upstream `NetworkDissolveAlreadyQueued` variant.
    NetworkDissolveAlreadyQueued = 130,
    /// The upstream `AddStakeBurnRateLimitExceeded` variant.
    AddStakeBurnRateLimitExceeded = 131,
    /// The upstream `ColdkeySwapAnnounced` variant.
    ColdkeySwapAnnounced = 132,
    /// The upstream `ColdkeySwapDisputed` variant.
    ColdkeySwapDisputed = 133,
    /// The upstream `ColdkeySwapClearTooEarly` variant.
    ColdkeySwapClearTooEarly = 134,
    /// The upstream `DisabledTemporarily` variant.
    DisabledTemporarily = 135,
    /// The upstream `RegistrationPriceLimitExceeded` variant.
    RegistrationPriceLimitExceeded = 136,
    /// The upstream `LockHotkeyMismatch` variant.
    LockHotkeyMismatch = 137,
    /// The upstream `InsufficientStakeForLock` variant.
    InsufficientStakeForLock = 138,
    /// The upstream `NoExistingLock` variant.
    NoExistingLock = 139,
    /// The upstream `ActiveLockExists` variant.
    ActiveLockExists = 140,
    /// The upstream `CannotUseSystemAccount` variant.
    CannotUseSystemAccount = 141,
    /// The upstream `UnlockAmountTooHigh` variant.
    UnlockAmountTooHigh = 142,
    /// The upstream `WaitingForDissolvedSubnetCleanup` variant.
    WaitingForDissolvedSubnetCleanup = 143,
    /// The upstream `TempoOutOfBounds` variant.
    TempoOutOfBounds = 144,
    /// The upstream `ActivityCutoffFactorMilliOutOfBounds` variant.
    ActivityCutoffFactorMilliOutOfBounds = 145,
    /// The upstream `EpochTriggerAlreadyPending` variant.
    EpochTriggerAlreadyPending = 146,
    /// The upstream `AutoEpochAlreadyImminent` variant.
    AutoEpochAlreadyImminent = 147,
    /// The upstream `DynamicTempoBlockedByCommitReveal` variant.
    DynamicTempoBlockedByCommitReveal = 148,
    /// The upstream `AccountRejectsLockedAlpha` variant.
    AccountRejectsLockedAlpha = 149,
    /// The upstream `LockIdOverFlow` variant.
    LockIdOverFlow = 150,
    /// The upstream `StartCallNotReady` variant.
    StartCallNotReady = 151,
    /// The upstream `InsufficientAlphaBalance` variant.
    InsufficientAlphaBalance = 152,
    /// The upstream `ColdkeyCollateralIncomplete` variant.
    ColdkeyCollateralIncomplete = 153,
    /// The upstream `ColdkeyCollateralPositionsFull` variant.
    ColdkeyCollateralPositionsFull = 154,
    /// The upstream `BasketHasNoWeights` variant.
    BasketHasNoWeights = 155,
    /// The upstream `RootStakeLocked` variant.
    RootStakeLocked = 156,
    /// The upstream `BetaBasketSeedInProgress` variant.
    BetaBasketSeedInProgress = 157,
    /// The upstream `RootWeightSettingDisabled` variant.
    RootWeightSettingDisabled = 158,
    /// The upstream `RootClaimTooHeavy` variant.
    RootClaimTooHeavy = 159,
    /// The upstream `RootWeightCapExceeded` variant.
    RootWeightCapExceeded = 160,
    /// The upstream `BasketDepositPending` variant.
    BasketDepositPending = 161,
    /// The upstream `InvalidBatchLength` variant.
    InvalidBatchLength = 162,
    /// The upstream `TooManyStakingHotkeys` variant.
    TooManyStakingHotkeys = 163,
    /// The upstream `ColdkeySwapTooHeavy` variant.
    ColdkeySwapTooHeavy = 164,
    /// The upstream `BasketConcentrationCapExceeded` variant.
    BasketConcentrationCapExceeded = 165,
    /// The upstream `BasketTradingDisabled` variant.
    BasketTradingDisabled = 166,
    /// The upstream `BasketTradingFrozen` variant.
    BasketTradingFrozen = 167,
    /// The upstream `BasketTurnoverBudgetExceeded` variant.
    BasketTurnoverBudgetExceeded = 168,
    /// The upstream `BasketSameSubnet` variant.
    BasketSameSubnet = 169,
    /// The upstream `BasketLiquidityCapExceeded` variant.
    BasketLiquidityCapExceeded = 170,
    /// The upstream `BasketMinOutNotMet` variant.
    BasketMinOutNotMet = 171,
    /// The upstream `BasketSwapBatchEmpty` variant.
    BasketSwapBatchEmpty = 172,
    /// The upstream `CommitPayloadTooLarge` variant.
    CommitPayloadTooLarge = 173,
    /// The upstream `CommitQueueFull` variant.
    CommitQueueFull = 174,
    /// The upstream `AccountRejectsStakingHotkeyGrowth` variant.
    AccountRejectsStakingHotkeyGrowth = 175,
    /// The upstream `EmissionWeightsLengthMismatch` variant.
    EmissionWeightsLengthMismatch = 176,
    /// The upstream `EmissionWeightIndexOutOfRange` variant.
    EmissionWeightIndexOutOfRange = 177,
    /// The upstream `EmissionWeightIndexDuplicated` variant.
    EmissionWeightIndexDuplicated = 178,
    /// The upstream `EmissionWeightsDoNotSumToOne` variant.
    EmissionWeightsDoNotSumToOne = 179,
    /// The upstream `BurnEmissionMustBeZero` variant.
    BurnEmissionMustBeZero = 180,
    /// The upstream `RecycleEmissionMustBeZero` variant.
    RecycleEmissionMustBeZero = 181,
    /// The upstream `OwnerEmissionAboveMaximum` variant.
    OwnerEmissionAboveMaximum = 182,
    /// The upstream `LeasedSubnetOwnerCutBelowMinimum` variant.
    LeasedSubnetOwnerCutBelowMinimum = 183,
    /// The upstream `ValidatorEmissionAboveMaximum` variant.
    ValidatorEmissionAboveMaximum = 184,
    /// The upstream `ValidatorEmissionTooLowToPreserveRoot` variant.
    ValidatorEmissionTooLowToPreserveRoot = 185,
    /// The upstream `MinerEmissionBelowMinimum` variant.
    MinerEmissionBelowMinimum = 186,
    /// The upstream `EmissionWeightsNotSettableOnRoot` variant.
    EmissionWeightsNotSettableOnRoot = 187,
    /// The upstream `ColdkeySwapDestinationReserved` variant.
    ColdkeySwapDestinationReserved = 188,
    /// The upstream `ColdkeySwapDestinationReservationNotFound` variant.
    ColdkeySwapDestinationReservationNotFound = 189,
    /// The upstream `HotkeyOwnerPolicyViolation` variant.
    HotkeyOwnerPolicyViolation = 190,
    /// The upstream `TaoUsdPriceUnavailable` variant.
    TaoUsdPriceUnavailable = 191,
    /// The upstream `GammaDisabled` variant.
    GammaDisabled = 192,
    /// The upstream `TooManyGammaDeposits` variant.
    TooManyGammaDeposits = 193,
    /// The upstream `GammaDepositDoesNotExist` variant.
    GammaDepositDoesNotExist = 194,
    /// The upstream `GammaDepositNotEmpty` variant.
    GammaDepositNotEmpty = 195,
    /// The upstream `GammaDepositSpenderMismatch` variant.
    GammaDepositSpenderMismatch = 196,
    /// The upstream `GammaDepositDailySpendCapMismatch` variant.
    GammaDepositDailySpendCapMismatch = 197,
    /// The upstream `NotGammaDepositSpender` variant.
    NotGammaDepositSpender = 198,
    /// The upstream `InsufficientGammaBalance` variant.
    InsufficientGammaBalance = 199,
    /// The upstream `GammaDepositDailySpendCapExceeded` variant.
    GammaDepositDailySpendCapExceeded = 200,
    /// The upstream `BurnRecycleEmissionAboveMaximum` variant.
    BurnRecycleEmissionAboveMaximum = 201,
    /// The upstream `EmissionSlotsNotAscending` variant.
    EmissionSlotsNotAscending = 202,
    /// The upstream `GammaEmissionAboveMaximum` variant.
    GammaEmissionAboveMaximum = 203,
    /// The upstream `GammaEmissionTargetNotWhitelisted` variant.
    GammaEmissionTargetNotWhitelisted = 204,
    /// The upstream `TooManyGammaShares` variant.
    TooManyGammaShares = 205,
    /// The upstream `GammaEmissionNotSettableOnLeasedSubnet` variant.
    GammaEmissionNotSettableOnLeasedSubnet = 206,
    /// The upstream `ServiceDoesNotExist` variant.
    ServiceDoesNotExist = 207,
    /// The upstream `NotMechWeightDelegate` variant.
    NotMechWeightDelegate = 208,
    /// The upstream `TooManyWeightsForNullMechanism` variant.
    TooManyWeightsForNullMechanism = 209,
    /// The upstream `HotkeyStillInUse` variant.
    HotkeyStillInUse = 210,
}

const _: () = assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1, "one SCALE tag byte");

impl Kind {
    /// Reads the variant at the front of `input`.
    #[expect(clippy::too_many_lines, reason = "one arm for each SubtensorModule::Kind variant")]
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::RootNetworkDoesNotExist,
            1 => Self::InvalidIpType,
            2 => Self::InvalidIpAddress,
            3 => Self::InvalidPort,
            4 => Self::HotKeyNotRegisteredInSubNet,
            5 => Self::HotKeyAccountNotExists,
            6 => Self::HotKeyNotRegisteredInNetwork,
            7 => Self::NonAssociatedColdKey,
            8 => Self::NotEnoughStake,
            9 => Self::NotEnoughStakeToWithdraw,
            10 => Self::NotEnoughStakeToSetWeights,
            11 => Self::NotEnoughStakeToSetChildkeys,
            12 => Self::NotEnoughBalanceToStake,
            13 => Self::InvalidBalanceWithdrawal,
            14 => Self::ZeroBalanceAfterWithdrawn,
            15 => Self::NeuronNoValidatorPermit,
            16 => Self::WeightVecNotEqualSize,
            17 => Self::DuplicateUids,
            18 => Self::UidVecContainInvalidOne,
            19 => Self::WeightVecLengthIsLow,
            20 => Self::TooManyRegistrationsThisBlock,
            21 => Self::HotKeyAlreadyRegisteredInSubNet,
            22 => Self::NewHotKeyIsSameWithOld,
            23 => Self::NewHotKeyNotCleanForRootSwap,
            24 => Self::InvalidWorkBlock,
            25 => Self::InvalidDifficulty,
            26 => Self::InvalidSeal,
            27 => Self::MaxWeightExceeded,
            28 => Self::HotKeyAlreadyDelegate,
            29 => Self::SettingWeightsTooFast,
            30 => Self::IncorrectWeightVersionKey,
            31 => Self::ServingRateLimitExceeded,
            32 => Self::UidsLengthExceedUidsInSubNet,
            33 => Self::NetworkTxRateLimitExceeded,
            34 => Self::DelegateTxRateLimitExceeded,
            35 => Self::HotKeySetTxRateLimitExceeded,
            36 => Self::StakingRateLimitExceeded,
            37 => Self::SubNetRegistrationDisabled,
            38 => Self::TooManyRegistrationsThisInterval,
            39 => Self::TransactorAccountShouldBeHotKey,
            40 => Self::FaucetDisabled,
            41 => Self::NotSubnetOwner,
            42 => Self::RegistrationNotPermittedOnRootSubnet,
            43 => Self::StakeTooLowForRoot,
            44 => Self::AllNetworksInImmunity,
            45 => Self::NotEnoughBalanceToPaySwapHotKey,
            46 => Self::NotRootSubnet,
            47 => Self::CanNotSetRootNetworkWeights,
            48 => Self::NoNeuronIdAvailable,
            49 => Self::DelegateTakeTooLow,
            50 => Self::DelegateTakeTooHigh,
            51 => Self::NoWeightsCommitFound,
            52 => Self::InvalidRevealCommitHashNotMatch,
            53 => Self::CommitRevealEnabled,
            54 => Self::CommitRevealDisabled,
            55 => Self::LiquidAlphaDisabled,
            56 => Self::AlphaHighTooLow,
            57 => Self::AlphaLowOutOfRange,
            58 => Self::ColdKeyAlreadyAssociated,
            59 => Self::NotEnoughBalanceToPaySwapColdKey,
            60 => Self::InvalidChild,
            61 => Self::DuplicateChild,
            62 => Self::ProportionOverflow,
            63 => Self::TooManyChildren,
            64 => Self::TxRateLimitExceeded,
            65 => Self::ColdkeySwapAnnouncementNotFound,
            66 => Self::ColdkeySwapTooEarly,
            67 => Self::ColdkeySwapReannouncedTooEarly,
            68 => Self::AnnouncedColdkeyHashDoesNotMatch,
            69 => Self::ColdkeySwapAlreadyDisputed,
            70 => Self::NewColdKeyIsHotkey,
            71 => Self::InvalidChildkeyTake,
            72 => Self::TxChildkeyTakeRateLimitExceeded,
            73 => Self::InvalidIdentity,
            74 => Self::MechanismDoesNotExist,
            75 => Self::StakeUnavailable,
            76 => Self::SubnetNotExists,
            77 => Self::TooManyUnrevealedCommits,
            78 => Self::ExpiredWeightCommit,
            79 => Self::RevealTooEarly,
            80 => Self::InputLengthsUnequal,
            81 => Self::CommittingWeightsTooFast,
            82 => Self::AmountTooLow,
            83 => Self::InsufficientLiquidity,
            84 => Self::SlippageTooHigh,
            85 => Self::TransferDisallowed,
            86 => Self::ActivityCutoffTooLow,
            87 => Self::CallDisabled,
            88 => Self::FirstEmissionBlockNumberAlreadySet,
            89 => Self::NeedWaitingMoreBlocksToStarCall,
            90 => Self::NotEnoughAlphaOutToRecycle,
            91 => Self::CannotBurnOrRecycleOnRootSubnet,
            92 => Self::UnableToRecoverPublicKey,
            93 => Self::InvalidRecoveredPublicKey,
            94 => Self::SubtokenDisabled,
            95 => Self::HotKeySwapOnSubnetIntervalNotPassed,
            96 => Self::KeepStakeBlockedByCollateral,
            97 => Self::SameNetuid,
            98 => Self::InsufficientTaoBalance,
            99 => Self::InvalidLeaseBeneficiary,
            100 => Self::LeaseCannotEndInThePast,
            101 => Self::LeaseNetuidNotFound,
            102 => Self::LeaseDoesNotExist,
            103 => Self::LeaseHasNoEndBlock,
            104 => Self::LeaseHasNotEnded,
            105 => Self::Overflow,
            106 => Self::BeneficiaryDoesNotOwnHotkey,
            107 => Self::ExpectedBeneficiaryOrigin,
            108 => Self::AdminActionProhibitedDuringWeightsWindow,
            109 => Self::SymbolDoesNotExist,
            110 => Self::SymbolAlreadyInUse,
            111 => Self::IncorrectCommitRevealVersion,
            112 => Self::InvalidRevealRound,
            113 => Self::RevealPeriodTooLarge,
            114 => Self::RevealPeriodTooSmall,
            115 => Self::InvalidValue,
            116 => Self::SubnetLimitReached,
            117 => Self::CannotAffordLockCost,
            118 => Self::EvmKeyAssociateRateLimitExceeded,
            119 => Self::EvmKeyAssociationLimitExceeded,
            120 => Self::SameAutoStakeHotkeyAlreadySet,
            121 => Self::UidMapCouldNotBeCleared,
            122 => Self::TrimmingWouldExceedMaxImmunePercentage,
            123 => Self::ChildParentInconsistency,
            124 => Self::InvalidRootClaimThreshold,
            125 => Self::TooManyUiDsPerMechanism,
            126 => Self::VotingPowerTrackingNotEnabled,
            127 => Self::InvalidVotingPowerEmaAlpha,
            128 => Self::Deprecated,
            129 => Self::SubnetBuybackRateLimitExceeded,
            130 => Self::NetworkDissolveAlreadyQueued,
            131 => Self::AddStakeBurnRateLimitExceeded,
            132 => Self::ColdkeySwapAnnounced,
            133 => Self::ColdkeySwapDisputed,
            134 => Self::ColdkeySwapClearTooEarly,
            135 => Self::DisabledTemporarily,
            136 => Self::RegistrationPriceLimitExceeded,
            137 => Self::LockHotkeyMismatch,
            138 => Self::InsufficientStakeForLock,
            139 => Self::NoExistingLock,
            140 => Self::ActiveLockExists,
            141 => Self::CannotUseSystemAccount,
            142 => Self::UnlockAmountTooHigh,
            143 => Self::WaitingForDissolvedSubnetCleanup,
            144 => Self::TempoOutOfBounds,
            145 => Self::ActivityCutoffFactorMilliOutOfBounds,
            146 => Self::EpochTriggerAlreadyPending,
            147 => Self::AutoEpochAlreadyImminent,
            148 => Self::DynamicTempoBlockedByCommitReveal,
            149 => Self::AccountRejectsLockedAlpha,
            150 => Self::LockIdOverFlow,
            151 => Self::StartCallNotReady,
            152 => Self::InsufficientAlphaBalance,
            153 => Self::ColdkeyCollateralIncomplete,
            154 => Self::ColdkeyCollateralPositionsFull,
            155 => Self::BasketHasNoWeights,
            156 => Self::RootStakeLocked,
            157 => Self::BetaBasketSeedInProgress,
            158 => Self::RootWeightSettingDisabled,
            159 => Self::RootClaimTooHeavy,
            160 => Self::RootWeightCapExceeded,
            161 => Self::BasketDepositPending,
            162 => Self::InvalidBatchLength,
            163 => Self::TooManyStakingHotkeys,
            164 => Self::ColdkeySwapTooHeavy,
            165 => Self::BasketConcentrationCapExceeded,
            166 => Self::BasketTradingDisabled,
            167 => Self::BasketTradingFrozen,
            168 => Self::BasketTurnoverBudgetExceeded,
            169 => Self::BasketSameSubnet,
            170 => Self::BasketLiquidityCapExceeded,
            171 => Self::BasketMinOutNotMet,
            172 => Self::BasketSwapBatchEmpty,
            173 => Self::CommitPayloadTooLarge,
            174 => Self::CommitQueueFull,
            175 => Self::AccountRejectsStakingHotkeyGrowth,
            176 => Self::EmissionWeightsLengthMismatch,
            177 => Self::EmissionWeightIndexOutOfRange,
            178 => Self::EmissionWeightIndexDuplicated,
            179 => Self::EmissionWeightsDoNotSumToOne,
            180 => Self::BurnEmissionMustBeZero,
            181 => Self::RecycleEmissionMustBeZero,
            182 => Self::OwnerEmissionAboveMaximum,
            183 => Self::LeasedSubnetOwnerCutBelowMinimum,
            184 => Self::ValidatorEmissionAboveMaximum,
            185 => Self::ValidatorEmissionTooLowToPreserveRoot,
            186 => Self::MinerEmissionBelowMinimum,
            187 => Self::EmissionWeightsNotSettableOnRoot,
            188 => Self::ColdkeySwapDestinationReserved,
            189 => Self::ColdkeySwapDestinationReservationNotFound,
            190 => Self::HotkeyOwnerPolicyViolation,
            191 => Self::TaoUsdPriceUnavailable,
            192 => Self::GammaDisabled,
            193 => Self::TooManyGammaDeposits,
            194 => Self::GammaDepositDoesNotExist,
            195 => Self::GammaDepositNotEmpty,
            196 => Self::GammaDepositSpenderMismatch,
            197 => Self::GammaDepositDailySpendCapMismatch,
            198 => Self::NotGammaDepositSpender,
            199 => Self::InsufficientGammaBalance,
            200 => Self::GammaDepositDailySpendCapExceeded,
            201 => Self::BurnRecycleEmissionAboveMaximum,
            202 => Self::EmissionSlotsNotAscending,
            203 => Self::GammaEmissionAboveMaximum,
            204 => Self::GammaEmissionTargetNotWhitelisted,
            205 => Self::TooManyGammaShares,
            206 => Self::GammaEmissionNotSettableOnLeasedSubnet,
            207 => Self::ServiceDoesNotExist,
            208 => Self::NotMechWeightDelegate,
            209 => Self::TooManyWeightsForNullMechanism,
            210 => Self::HotkeyStillInUse,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}
