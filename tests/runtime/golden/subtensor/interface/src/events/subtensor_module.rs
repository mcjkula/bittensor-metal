//! The events of the `SubtensorModule` pallet.

use crate::events::subtensor_module::payloads_0::{
    NetworkAdded, NetworkRemoved, NeuronRegistered, RootWeightsSet, StakeAdded, StakeMoved,
    StakeRemoved, WeightsSet,
};
use crate::events::subtensor_module::payloads_1::{
    AdjustmentIntervalSet, BulkBalancesSet, BulkNeuronsRegistered, DifficultySet,
    MaxAllowedUidsSet, MaxRegistrationsPerBlockSet, MaxWeightLimitSet, RegistrationPerIntervalSet,
};
use crate::events::subtensor_module::payloads_2::{
    ActivityCutoffSet, AlphaSigmoidSteepnessSet, KappaSet, MinAllowedWeightSet, RhoSet,
    ScalingLawPowerSet, ValidatorPruneLenSet, WeightsSetRateLimitSet,
};
use crate::events::subtensor_module::payloads_3::{
    AxonServed, BondsMovingAverageSet, BondsPenaltySet, BondsResetOnSet, DelegateAdded,
    ImmunityPeriodSet, MaxAllowedValidatorsSet, PrometheusServed,
};
use crate::events::subtensor_module::payloads_4::{
    BurnSet, DefaultTakeSet, MaxBurnSet, MaxDifficultySet, MinBurnSet, MinDifficultySet,
    ServingRateLimitSet, WeightsVersionKeySet,
};
use crate::events::subtensor_module::payloads_5::{
    AdminFreezeWindowSet, MaxEpochsPerBlockSet, MinChildKeyTakePerSubnetSet, MinChildKeyTakeSet,
    OwnerHyperparamRateLimitSet, TxChildKeyTakeRateLimitSet, TxDelegateTakeRateLimitSet,
    TxRateLimitSet,
};
use crate::events::subtensor_module::payloads_6::{
    ChildKeyTakeSet, MaxChildKeyTakeSet, PowRegistrationAllowed, RaoRecycledForRegistrationSet,
    RegistrationAllowed, StakeThresholdSet, Sudid, TempoSet,
};
use crate::events::subtensor_module::payloads_7::{
    AdjustmentAlphaSet, Faucet, NetworkImmunityPeriodSet, NetworkMinLockCostSet,
    NetworkRateLimitSet, StartCallDelaySet, SubnetLimitSet, SubnetOwnerCutSet,
};
use crate::events::subtensor_module::payloads_8::{
    ColdkeySwapAnnounced, ColdkeySwapReset, HotkeySwapped, MaxDelegateTakeSet, MinDelegateTakeSet,
    NetworkLockCostReductionIntervalSet, TakeDecreased, TakeIncreased,
};
use crate::events::subtensor_module::payloads_9::{
    AllBalanceUnstakedAndTransferredToNewColdkey, ArbitrationPeriodExtended, ChainIdentitySet,
    ColdkeySwapDisputed, ColdkeySwapped, SetChildren, SetChildrenScheduled, SubnetIdentitySet,
};
use crate::events::subtensor_module::payloads_10::{
    ColdkeySwapAnnouncementDelaySet, ColdkeySwapReannouncementDelaySet, Crv3WeightsCommitted,
    DissolveNetworkScheduleDurationSet, DissolveNetworkScheduled, SubnetIdentityRemoved,
    WeightsCommitted, WeightsRevealed,
};
use crate::events::subtensor_module::payloads_11::{
    BatchWeightItemFailed, BatchWeightsCompleted, StakeSwapped, StakeTransferred,
    SubnetOwnerHotkeySet, TransferToggle, WeightsBatchRevealed,
};
use crate::events::subtensor_module::payloads_12::{
    AlphaBurned, AlphaRecycled, CommitRevealEnabled, CommitRevealPeriodsSet, Crv3WeightsRevealed,
    EvmKeyAssociated, FirstEmissionBlockNumberSet, HotkeySwappedOnSubnet,
};
use crate::events::subtensor_module::payloads_13::{
    AutoStakeAdded, CommitRevealVersionSet, IncentiveAlphaEmittedToMiners, SubnetLeaseCreated,
    SubnetLeaseTerminated, SymbolUpdated, TimelockedWeightsCommitted, TimelockedWeightsRevealed,
};
use crate::events::subtensor_module::payloads_14::{
    AutoStakeDestinationSet, BasketClaimed, BasketDeposited, BasketHoldingConverted,
    BasketStakedIn, MinAllowedUidsSet, MinNonImmuneUidsSet, RootClaimed,
};
use crate::events::subtensor_module::payloads_15::{
    AddStakeBurn, ColdkeySwapCleared, NetworkDissolveCleanupCompleted,
    SubnetLeaseDividendsDistributed, VotingPowerEmaAlphaSet, VotingPowerTrackingDisableScheduled,
    VotingPowerTrackingDisabled, VotingPowerTrackingEnabled,
};
use crate::events::subtensor_module::payloads_16::{
    ActivityCutoffFactorMilliSet, AutoParentDelegationEnabledSet, BurnHalfLifeSet,
    BurnIncreaseMultSet, LockMoved, StakeLocked, StakeUnlocked, TransactionFeePaidWithAlpha,
};
use crate::events::subtensor_module::payloads_17::{
    EpochDeferred, EpochSkipped, EpochTriggered, NetworkRegistrationQueued, PerpetualLockUpdated,
    RejectLockedAlphaUpdated, StakeAndHotkeyTransferred, SubnetOwnerChanged,
};
use crate::events::subtensor_module::payloads_18::{
    BasketAlphaWrittenOff, BasketSwapped, BetaBaselineStamped, CollateralLocked,
    LiquidAlphaConsensusModeSet, MinCollateralSet, SharePoolDenominatorReconciled,
    SubnetLeaseDividendSkipped,
};
use crate::events::subtensor_module::payloads_19::{
    BasketClaimDustSkipped, EpochConsensusSet, HotkeySwapStakeRetained,
    NetworkRegistrationCancelled, NullUidsPruningProgress, RejectStakingHotkeyGrowthUpdated,
    SubnetEmissionWeightsSet, TaoUsdPriceFed,
};
use crate::events::subtensor_module::payloads_20::{
    GammaDepositClosed, GammaDepositDailySpendCapSet, GammaDepositSpenderSet, GammaMinted,
    GammaMoved, GammaSpendSkipped, GammaSpent, ServiceSet,
};
use crate::events::subtensor_module::payloads_21::{
    GammaDeposited, GammaEmissionMinted, GammaTransferred, GammaWithdrawn,
    MaxTimelockedCommitsPerHotkeySet, MechWeightDelegateSet, ServiceRemoved,
    SubnetGammaEmissionSet,
};
use crate::events::subtensor_module::payloads_22::HotkeyDisassociated;
use crate::fixed::{self, DecodeError};

pub mod payloads_0;
pub mod payloads_1;
pub mod payloads_10;
pub mod payloads_11;
pub mod payloads_12;
pub mod payloads_13;
pub mod payloads_14;
pub mod payloads_15;
pub mod payloads_16;
pub mod payloads_17;
pub mod payloads_18;
pub mod payloads_19;
pub mod payloads_2;
pub mod payloads_20;
pub mod payloads_21;
pub mod payloads_22;
pub mod payloads_3;
pub mod payloads_4;
pub mod payloads_5;
pub mod payloads_6;
pub mod payloads_7;
pub mod payloads_8;
pub mod payloads_9;
mod tags_0;
mod tags_112;
mod tags_128;
mod tags_144;
mod tags_16;
mod tags_160;
mod tags_176;
mod tags_32;
mod tags_48;
mod tags_64;
mod tags_80;
mod tags_96;

/// The events of the `SubtensorModule` pallet.
#[expect(
    clippy::large_enum_variant,
    reason = "crate::events::subtensor_module::read returns the decoded variant without allocation"
)]
#[derive(Debug, Clone, Copy)]
pub enum Event<'input> {
    /// The upstream `NetworkAdded` variant.
    NetworkAdded(NetworkAdded),
    /// The upstream `NetworkRemoved` variant.
    NetworkRemoved(NetworkRemoved),
    /// The upstream `StakeAdded` variant.
    StakeAdded(StakeAdded),
    /// The upstream `StakeRemoved` variant.
    StakeRemoved(StakeRemoved),
    /// The upstream `StakeMoved` variant.
    StakeMoved(StakeMoved),
    /// The upstream `WeightsSet` variant.
    WeightsSet(WeightsSet),
    /// The upstream `RootWeightsSet` variant.
    RootWeightsSet(RootWeightsSet),
    /// The upstream `NeuronRegistered` variant.
    NeuronRegistered(NeuronRegistered),
    /// The upstream `BulkNeuronsRegistered` variant.
    BulkNeuronsRegistered(BulkNeuronsRegistered),
    /// The upstream `BulkBalancesSet` variant.
    BulkBalancesSet(BulkBalancesSet),
    /// The upstream `MaxAllowedUidsSet` variant.
    MaxAllowedUidsSet(MaxAllowedUidsSet),
    /// The upstream `MaxWeightLimitSet` variant.
    MaxWeightLimitSet(MaxWeightLimitSet),
    /// The upstream `DifficultySet` variant.
    DifficultySet(DifficultySet),
    /// The upstream `AdjustmentIntervalSet` variant.
    AdjustmentIntervalSet(AdjustmentIntervalSet),
    /// The upstream `RegistrationPerIntervalSet` variant.
    RegistrationPerIntervalSet(RegistrationPerIntervalSet),
    /// The upstream `MaxRegistrationsPerBlockSet` variant.
    MaxRegistrationsPerBlockSet(MaxRegistrationsPerBlockSet),
    /// The upstream `ActivityCutoffSet` variant.
    ActivityCutoffSet(ActivityCutoffSet),
    /// The upstream `RhoSet` variant.
    RhoSet(RhoSet),
    /// The upstream `AlphaSigmoidSteepnessSet` variant.
    AlphaSigmoidSteepnessSet(AlphaSigmoidSteepnessSet),
    /// The upstream `KappaSet` variant.
    KappaSet(KappaSet),
    /// The upstream `MinAllowedWeightSet` variant.
    MinAllowedWeightSet(MinAllowedWeightSet),
    /// The upstream `ValidatorPruneLenSet` variant.
    ValidatorPruneLenSet(ValidatorPruneLenSet),
    /// The upstream `ScalingLawPowerSet` variant.
    ScalingLawPowerSet(ScalingLawPowerSet),
    /// The upstream `WeightsSetRateLimitSet` variant.
    WeightsSetRateLimitSet(WeightsSetRateLimitSet),
    /// The upstream `ImmunityPeriodSet` variant.
    ImmunityPeriodSet(ImmunityPeriodSet),
    /// The upstream `BondsMovingAverageSet` variant.
    BondsMovingAverageSet(BondsMovingAverageSet),
    /// The upstream `BondsPenaltySet` variant.
    BondsPenaltySet(BondsPenaltySet),
    /// The upstream `BondsResetOnSet` variant.
    BondsResetOnSet(BondsResetOnSet),
    /// The upstream `MaxAllowedValidatorsSet` variant.
    MaxAllowedValidatorsSet(MaxAllowedValidatorsSet),
    /// The upstream `AxonServed` variant.
    AxonServed(AxonServed),
    /// The upstream `PrometheusServed` variant.
    PrometheusServed(PrometheusServed),
    /// The upstream `DelegateAdded` variant.
    DelegateAdded(DelegateAdded),
    /// The upstream `DefaultTakeSet` variant.
    DefaultTakeSet(DefaultTakeSet),
    /// The upstream `WeightsVersionKeySet` variant.
    WeightsVersionKeySet(WeightsVersionKeySet),
    /// The upstream `MinDifficultySet` variant.
    MinDifficultySet(MinDifficultySet),
    /// The upstream `MaxDifficultySet` variant.
    MaxDifficultySet(MaxDifficultySet),
    /// The upstream `ServingRateLimitSet` variant.
    ServingRateLimitSet(ServingRateLimitSet),
    /// The upstream `BurnSet` variant.
    BurnSet(BurnSet),
    /// The upstream `MaxBurnSet` variant.
    MaxBurnSet(MaxBurnSet),
    /// The upstream `MinBurnSet` variant.
    MinBurnSet(MinBurnSet),
    /// The upstream `MaxEpochsPerBlockSet` variant.
    MaxEpochsPerBlockSet(MaxEpochsPerBlockSet),
    /// The upstream `TxRateLimitSet` variant.
    TxRateLimitSet(TxRateLimitSet),
    /// The upstream `TxDelegateTakeRateLimitSet` variant.
    TxDelegateTakeRateLimitSet(TxDelegateTakeRateLimitSet),
    /// The upstream `TxChildKeyTakeRateLimitSet` variant.
    TxChildKeyTakeRateLimitSet(TxChildKeyTakeRateLimitSet),
    /// The upstream `AdminFreezeWindowSet` variant.
    AdminFreezeWindowSet(AdminFreezeWindowSet),
    /// The upstream `OwnerHyperparamRateLimitSet` variant.
    OwnerHyperparamRateLimitSet(OwnerHyperparamRateLimitSet),
    /// The upstream `MinChildKeyTakeSet` variant.
    MinChildKeyTakeSet(MinChildKeyTakeSet),
    /// The upstream `MinChildKeyTakePerSubnetSet` variant.
    MinChildKeyTakePerSubnetSet(MinChildKeyTakePerSubnetSet),
    /// The upstream `MaxChildKeyTakeSet` variant.
    MaxChildKeyTakeSet(MaxChildKeyTakeSet),
    /// The upstream `ChildKeyTakeSet` variant.
    ChildKeyTakeSet(ChildKeyTakeSet),
    /// The upstream `Sudid` variant.
    Sudid(Sudid),
    /// The upstream `RegistrationAllowed` variant.
    RegistrationAllowed(RegistrationAllowed),
    /// The upstream `PowRegistrationAllowed` variant.
    PowRegistrationAllowed(PowRegistrationAllowed),
    /// The upstream `TempoSet` variant.
    TempoSet(TempoSet),
    /// The upstream `RAORecycledForRegistrationSet` variant.
    RaoRecycledForRegistrationSet(RaoRecycledForRegistrationSet),
    /// The upstream `StakeThresholdSet` variant.
    StakeThresholdSet(StakeThresholdSet),
    /// The upstream `AdjustmentAlphaSet` variant.
    AdjustmentAlphaSet(AdjustmentAlphaSet),
    /// The upstream `Faucet` variant.
    Faucet(Faucet),
    /// The upstream `SubnetOwnerCutSet` variant.
    SubnetOwnerCutSet(SubnetOwnerCutSet),
    /// The upstream `NetworkRateLimitSet` variant.
    NetworkRateLimitSet(NetworkRateLimitSet),
    /// The upstream `NetworkImmunityPeriodSet` variant.
    NetworkImmunityPeriodSet(NetworkImmunityPeriodSet),
    /// The upstream `StartCallDelaySet` variant.
    StartCallDelaySet(StartCallDelaySet),
    /// The upstream `NetworkMinLockCostSet` variant.
    NetworkMinLockCostSet(NetworkMinLockCostSet),
    /// The upstream `SubnetLimitSet` variant.
    SubnetLimitSet(SubnetLimitSet),
    /// The upstream `NetworkLockCostReductionIntervalSet` variant.
    NetworkLockCostReductionIntervalSet(NetworkLockCostReductionIntervalSet),
    /// The upstream `TakeDecreased` variant.
    TakeDecreased(TakeDecreased),
    /// The upstream `TakeIncreased` variant.
    TakeIncreased(TakeIncreased),
    /// The upstream `HotkeySwapped` variant.
    HotkeySwapped(HotkeySwapped),
    /// The upstream `MaxDelegateTakeSet` variant.
    MaxDelegateTakeSet(MaxDelegateTakeSet),
    /// The upstream `MinDelegateTakeSet` variant.
    MinDelegateTakeSet(MinDelegateTakeSet),
    /// The upstream `ColdkeySwapAnnounced` variant.
    ColdkeySwapAnnounced(ColdkeySwapAnnounced),
    /// The upstream `ColdkeySwapReset` variant.
    ColdkeySwapReset(ColdkeySwapReset),
    /// The upstream `ColdkeySwapped` variant.
    ColdkeySwapped(ColdkeySwapped),
    /// The upstream `ColdkeySwapDisputed` variant.
    ColdkeySwapDisputed(ColdkeySwapDisputed),
    /// The upstream `AllBalanceUnstakedAndTransferredToNewColdkey` variant.
    AllBalanceUnstakedAndTransferredToNewColdkey(AllBalanceUnstakedAndTransferredToNewColdkey),
    /// The upstream `ArbitrationPeriodExtended` variant.
    ArbitrationPeriodExtended(ArbitrationPeriodExtended),
    /// The upstream `SetChildrenScheduled` variant.
    SetChildrenScheduled(SetChildrenScheduled<'input>),
    /// The upstream `SetChildren` variant.
    SetChildren(SetChildren<'input>),
    /// The upstream `ChainIdentitySet` variant.
    ChainIdentitySet(ChainIdentitySet),
    /// The upstream `SubnetIdentitySet` variant.
    SubnetIdentitySet(SubnetIdentitySet),
    /// The upstream `SubnetIdentityRemoved` variant.
    SubnetIdentityRemoved(SubnetIdentityRemoved),
    /// The upstream `DissolveNetworkScheduled` variant.
    DissolveNetworkScheduled(DissolveNetworkScheduled),
    /// The upstream `ColdkeySwapAnnouncementDelaySet` variant.
    ColdkeySwapAnnouncementDelaySet(ColdkeySwapAnnouncementDelaySet),
    /// The upstream `ColdkeySwapReannouncementDelaySet` variant.
    ColdkeySwapReannouncementDelaySet(ColdkeySwapReannouncementDelaySet),
    /// The upstream `DissolveNetworkScheduleDurationSet` variant.
    DissolveNetworkScheduleDurationSet(DissolveNetworkScheduleDurationSet),
    /// The upstream `CRV3WeightsCommitted` variant.
    Crv3WeightsCommitted(Crv3WeightsCommitted),
    /// The upstream `WeightsCommitted` variant.
    WeightsCommitted(WeightsCommitted),
    /// The upstream `WeightsRevealed` variant.
    WeightsRevealed(WeightsRevealed),
    /// The upstream `WeightsBatchRevealed` variant.
    WeightsBatchRevealed(WeightsBatchRevealed<'input>),
    /// The upstream `BatchWeightsCompleted` variant.
    BatchWeightsCompleted(BatchWeightsCompleted<'input>),
    /// The upstream `BatchCompletedWithErrors` variant.
    BatchCompletedWithErrors,
    /// The upstream `BatchWeightItemFailed` variant.
    BatchWeightItemFailed(BatchWeightItemFailed),
    /// The upstream `StakeTransferred` variant.
    StakeTransferred(StakeTransferred),
    /// The upstream `StakeSwapped` variant.
    StakeSwapped(StakeSwapped),
    /// The upstream `TransferToggle` variant.
    TransferToggle(TransferToggle),
    /// The upstream `SubnetOwnerHotkeySet` variant.
    SubnetOwnerHotkeySet(SubnetOwnerHotkeySet),
    /// The upstream `FirstEmissionBlockNumberSet` variant.
    FirstEmissionBlockNumberSet(FirstEmissionBlockNumberSet),
    /// The upstream `AlphaRecycled` variant.
    AlphaRecycled(AlphaRecycled),
    /// The upstream `AlphaBurned` variant.
    AlphaBurned(AlphaBurned),
    /// The upstream `EvmKeyAssociated` variant.
    EvmKeyAssociated(EvmKeyAssociated),
    /// The upstream `CRV3WeightsRevealed` variant.
    Crv3WeightsRevealed(Crv3WeightsRevealed),
    /// The upstream `CommitRevealPeriodsSet` variant.
    CommitRevealPeriodsSet(CommitRevealPeriodsSet),
    /// The upstream `CommitRevealEnabled` variant.
    CommitRevealEnabled(CommitRevealEnabled),
    /// The upstream `HotkeySwappedOnSubnet` variant.
    HotkeySwappedOnSubnet(HotkeySwappedOnSubnet),
    /// The upstream `SubnetLeaseCreated` variant.
    SubnetLeaseCreated(SubnetLeaseCreated),
    /// The upstream `SubnetLeaseTerminated` variant.
    SubnetLeaseTerminated(SubnetLeaseTerminated),
    /// The upstream `SymbolUpdated` variant.
    SymbolUpdated(SymbolUpdated<'input>),
    /// The upstream `CommitRevealVersionSet` variant.
    CommitRevealVersionSet(CommitRevealVersionSet),
    /// The upstream `TimelockedWeightsCommitted` variant.
    TimelockedWeightsCommitted(TimelockedWeightsCommitted),
    /// The upstream `TimelockedWeightsRevealed` variant.
    TimelockedWeightsRevealed(TimelockedWeightsRevealed),
    /// The upstream `AutoStakeAdded` variant.
    AutoStakeAdded(AutoStakeAdded),
    /// The upstream `IncentiveAlphaEmittedToMiners` variant.
    IncentiveAlphaEmittedToMiners(IncentiveAlphaEmittedToMiners<'input>),
    /// The upstream `MinAllowedUidsSet` variant.
    MinAllowedUidsSet(MinAllowedUidsSet),
    /// The upstream `AutoStakeDestinationSet` variant.
    AutoStakeDestinationSet(AutoStakeDestinationSet),
    /// The upstream `MinNonImmuneUidsSet` variant.
    MinNonImmuneUidsSet(MinNonImmuneUidsSet),
    /// The upstream `RootClaimed` variant.
    RootClaimed(RootClaimed),
    /// The upstream `BasketDeposited` variant.
    BasketDeposited(BasketDeposited),
    /// The upstream `BasketStakedIn` variant.
    BasketStakedIn(BasketStakedIn),
    /// The upstream `BasketClaimed` variant.
    BasketClaimed(BasketClaimed),
    /// The upstream `BasketHoldingConverted` variant.
    BasketHoldingConverted(BasketHoldingConverted),
    /// The upstream `VotingPowerTrackingEnabled` variant.
    VotingPowerTrackingEnabled(VotingPowerTrackingEnabled),
    /// The upstream `VotingPowerTrackingDisableScheduled` variant.
    VotingPowerTrackingDisableScheduled(VotingPowerTrackingDisableScheduled),
    /// The upstream `VotingPowerTrackingDisabled` variant.
    VotingPowerTrackingDisabled(VotingPowerTrackingDisabled),
    /// The upstream `VotingPowerEmaAlphaSet` variant.
    VotingPowerEmaAlphaSet(VotingPowerEmaAlphaSet),
    /// The upstream `SubnetLeaseDividendsDistributed` variant.
    SubnetLeaseDividendsDistributed(SubnetLeaseDividendsDistributed),
    /// The upstream `AddStakeBurn` variant.
    AddStakeBurn(AddStakeBurn),
    /// The upstream `NetworkDissolveCleanupCompleted` variant.
    NetworkDissolveCleanupCompleted(NetworkDissolveCleanupCompleted),
    /// The upstream `ColdkeySwapCleared` variant.
    ColdkeySwapCleared(ColdkeySwapCleared),
    /// The upstream `TransactionFeePaidWithAlpha` variant.
    TransactionFeePaidWithAlpha(TransactionFeePaidWithAlpha),
    /// The upstream `BurnHalfLifeSet` variant.
    BurnHalfLifeSet(BurnHalfLifeSet),
    /// The upstream `BurnIncreaseMultSet` variant.
    BurnIncreaseMultSet(BurnIncreaseMultSet),
    /// The upstream `AutoParentDelegationEnabledSet` variant.
    AutoParentDelegationEnabledSet(AutoParentDelegationEnabledSet),
    /// The upstream `StakeLocked` variant.
    StakeLocked(StakeLocked),
    /// The upstream `StakeUnlocked` variant.
    StakeUnlocked(StakeUnlocked),
    /// The upstream `LockMoved` variant.
    LockMoved(LockMoved),
    /// The upstream `ActivityCutoffFactorMilliSet` variant.
    ActivityCutoffFactorMilliSet(ActivityCutoffFactorMilliSet),
    /// The upstream `EpochTriggered` variant.
    EpochTriggered(EpochTriggered),
    /// The upstream `EpochDeferred` variant.
    EpochDeferred(EpochDeferred),
    /// The upstream `EpochSkipped` variant.
    EpochSkipped(EpochSkipped),
    /// The upstream `SubnetOwnerChanged` variant.
    SubnetOwnerChanged(SubnetOwnerChanged),
    /// The upstream `PerpetualLockUpdated` variant.
    PerpetualLockUpdated(PerpetualLockUpdated),
    /// The upstream `NetworkRegistrationQueued` variant.
    NetworkRegistrationQueued(NetworkRegistrationQueued<'input>),
    /// The upstream `RejectLockedAlphaUpdated` variant.
    RejectLockedAlphaUpdated(RejectLockedAlphaUpdated),
    /// The upstream `StakeAndHotkeyTransferred` variant.
    StakeAndHotkeyTransferred(StakeAndHotkeyTransferred),
    /// The upstream `CollateralLocked` variant.
    CollateralLocked(CollateralLocked),
    /// The upstream `MinCollateralSet` variant.
    MinCollateralSet(MinCollateralSet),
    /// The upstream `LiquidAlphaConsensusModeSet` variant.
    LiquidAlphaConsensusModeSet(LiquidAlphaConsensusModeSet),
    /// The upstream `BetaBaselineStamped` variant.
    BetaBaselineStamped(BetaBaselineStamped),
    /// The upstream `BasketAlphaWrittenOff` variant.
    BasketAlphaWrittenOff(BasketAlphaWrittenOff),
    /// The upstream `SubnetLeaseDividendSkipped` variant.
    SubnetLeaseDividendSkipped(SubnetLeaseDividendSkipped),
    /// The upstream `SharePoolDenominatorReconciled` variant.
    SharePoolDenominatorReconciled(SharePoolDenominatorReconciled),
    /// The upstream `BasketSwapped` variant.
    BasketSwapped(BasketSwapped),
    /// The upstream `BasketClaimDustSkipped` variant.
    BasketClaimDustSkipped(BasketClaimDustSkipped),
    /// The upstream `NetworkRegistrationCancelled` variant.
    NetworkRegistrationCancelled(NetworkRegistrationCancelled),
    /// The upstream `EpochConsensusSet` variant.
    EpochConsensusSet(EpochConsensusSet),
    /// The upstream `NullUidsPruningProgress` variant.
    NullUidsPruningProgress(NullUidsPruningProgress),
    /// The upstream `RejectStakingHotkeyGrowthUpdated` variant.
    RejectStakingHotkeyGrowthUpdated(RejectStakingHotkeyGrowthUpdated),
    /// The upstream `HotkeySwapStakeRetained` variant.
    HotkeySwapStakeRetained(HotkeySwapStakeRetained),
    /// The upstream `SubnetEmissionWeightsSet` variant.
    SubnetEmissionWeightsSet(SubnetEmissionWeightsSet<'input>),
    /// The upstream `TaoUsdPriceFed` variant.
    TaoUsdPriceFed(TaoUsdPriceFed),
    /// The upstream `GammaMinted` variant.
    GammaMinted(GammaMinted),
    /// The upstream `GammaMoved` variant.
    GammaMoved(GammaMoved),
    /// The upstream `GammaDepositClosed` variant.
    GammaDepositClosed(GammaDepositClosed),
    /// The upstream `GammaDepositSpenderSet` variant.
    GammaDepositSpenderSet(GammaDepositSpenderSet),
    /// The upstream `GammaDepositDailySpendCapSet` variant.
    GammaDepositDailySpendCapSet(GammaDepositDailySpendCapSet),
    /// The upstream `GammaSpent` variant.
    GammaSpent(GammaSpent),
    /// The upstream `GammaSpendSkipped` variant.
    GammaSpendSkipped(GammaSpendSkipped),
    /// The upstream `ServiceSet` variant.
    ServiceSet(ServiceSet<'input>),
    /// The upstream `ServiceRemoved` variant.
    ServiceRemoved(ServiceRemoved),
    /// The upstream `SubnetGammaEmissionSet` variant.
    SubnetGammaEmissionSet(SubnetGammaEmissionSet<'input>),
    /// The upstream `GammaEmissionMinted` variant.
    GammaEmissionMinted(GammaEmissionMinted),
    /// The upstream `MaxTimelockedCommitsPerHotkeySet` variant.
    MaxTimelockedCommitsPerHotkeySet(MaxTimelockedCommitsPerHotkeySet),
    /// The upstream `MechWeightDelegateSet` variant.
    MechWeightDelegateSet(MechWeightDelegateSet),
    /// The upstream `GammaDeposited` variant.
    GammaDeposited(GammaDeposited),
    /// The upstream `GammaWithdrawn` variant.
    GammaWithdrawn(GammaWithdrawn),
    /// The upstream `GammaTransferred` variant.
    GammaTransferred(GammaTransferred),
    /// The upstream `HotkeyDisassociated` variant.
    HotkeyDisassociated(HotkeyDisassociated),
}

/// Decodes the complete SCALE event.
pub fn decode(encoded: &[u8]) -> Result<Event<'_>, DecodeError> {
    fixed::complete(encoded, read)
}

/// Reads one variant from the front of the input.
pub fn read(input: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0..=15 => tags_0::read(tag, rest),
        16..=31 => tags_16::read(tag, rest),
        32..=47 => tags_32::read(tag, rest),
        48..=63 => tags_48::read(tag, rest),
        64..=79 => tags_64::read(tag, rest),
        80..=95 => tags_80::read(tag, rest),
        96..=111 => tags_96::read(tag, rest),
        112..=127 => tags_112::read(tag, rest),
        128..=143 => tags_128::read(tag, rest),
        144..=159 => tags_144::read(tag, rest),
        160..=175 => tags_160::read(tag, rest),
        176..=191 => tags_176::read(tag, rest),
        _ => Err(DecodeError::InvalidTag),
    }
}
