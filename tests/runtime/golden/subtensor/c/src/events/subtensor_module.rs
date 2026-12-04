//! The events of the `SubtensorModule` pallet.

use core::ptr::NonNull;

use c::slice::Slice;
use c::status::Status;
use runtime_interface::events::subtensor_module::{self, Event};

use crate::events::subtensor_module::alternatives_0::{
    BulkBalancesSet, BulkNeuronsRegistered, NetworkAdded, NetworkRemoved, NeuronRegistered,
    RootWeightsSet, StakeAdded, StakeMoved, StakeRemoved, WeightsSet,
};
use crate::events::subtensor_module::alternatives_1::{
    ActivityCutoffSet, AdjustmentIntervalSet, AlphaSigmoidSteepnessSet, DifficultySet, KappaSet,
    MaxAllowedUidsSet, MaxRegistrationsPerBlockSet, MaxWeightLimitSet, RegistrationPerIntervalSet,
    RhoSet,
};
use crate::events::subtensor_module::alternatives_2::{
    AxonServed, BondsMovingAverageSet, BondsPenaltySet, BondsResetOnSet, ImmunityPeriodSet,
    MaxAllowedValidatorsSet, MinAllowedWeightSet, ScalingLawPowerSet, ValidatorPruneLenSet,
    WeightsSetRateLimitSet,
};
use crate::events::subtensor_module::alternatives_3::{
    BurnSet, DefaultTakeSet, DelegateAdded, MaxBurnSet, MaxDifficultySet, MinBurnSet,
    MinDifficultySet, PrometheusServed, ServingRateLimitSet, WeightsVersionKeySet,
};
use crate::events::subtensor_module::alternatives_4::{
    AdminFreezeWindowSet, ChildKeyTakeSet, MaxChildKeyTakeSet, MaxEpochsPerBlockSet,
    MinChildKeyTakePerSubnetSet, MinChildKeyTakeSet, OwnerHyperparamRateLimitSet,
    TxChildKeyTakeRateLimitSet, TxDelegateTakeRateLimitSet, TxRateLimitSet,
};
use crate::events::subtensor_module::alternatives_5::{
    AdjustmentAlphaSet, Faucet, NetworkRateLimitSet, PowRegistrationAllowed,
    RaoRecycledForRegistrationSet, RegistrationAllowed, StakeThresholdSet, SubnetOwnerCutSet,
    Sudid, TempoSet,
};
use crate::events::subtensor_module::alternatives_6::{
    HotkeySwapped, MaxDelegateTakeSet, MinDelegateTakeSet, NetworkImmunityPeriodSet,
    NetworkLockCostReductionIntervalSet, NetworkMinLockCostSet, StartCallDelaySet, SubnetLimitSet,
    TakeDecreased, TakeIncreased,
};
use crate::events::subtensor_module::alternatives_7::{
    AllBalanceUnstakedAndTransferredToNewColdkey, ArbitrationPeriodExtended, ChainIdentitySet,
    ColdkeySwapAnnounced, ColdkeySwapDisputed, ColdkeySwapReset, ColdkeySwapped, SetChildren,
    SetChildrenScheduled, SubnetIdentitySet,
};
use crate::events::subtensor_module::alternatives_8::{
    BatchWeightsCompleted, ColdkeySwapAnnouncementDelaySet, ColdkeySwapReannouncementDelaySet,
    Crv3WeightsCommitted, DissolveNetworkScheduleDurationSet, DissolveNetworkScheduled,
    SubnetIdentityRemoved, WeightsBatchRevealed, WeightsCommitted, WeightsRevealed,
};
use crate::events::subtensor_module::alternatives_9::{
    AlphaBurned, AlphaRecycled, BatchWeightItemFailed, Crv3WeightsRevealed, EvmKeyAssociated,
    FirstEmissionBlockNumberSet, StakeSwapped, StakeTransferred, SubnetOwnerHotkeySet,
    TransferToggle,
};
use crate::events::subtensor_module::alternatives_10::{
    AutoStakeAdded, CommitRevealEnabled, CommitRevealPeriodsSet, CommitRevealVersionSet,
    HotkeySwappedOnSubnet, SubnetLeaseCreated, SubnetLeaseTerminated, SymbolUpdated,
    TimelockedWeightsCommitted, TimelockedWeightsRevealed,
};
use crate::events::subtensor_module::alternatives_11::{
    AutoStakeDestinationSet, BasketClaimed, BasketDeposited, BasketHoldingConverted,
    BasketStakedIn, IncentiveAlphaEmittedToMiners, MinAllowedUidsSet, MinNonImmuneUidsSet,
    RootClaimed, VotingPowerTrackingEnabled,
};
use crate::events::subtensor_module::alternatives_12::{
    AddStakeBurn, BurnHalfLifeSet, BurnIncreaseMultSet, ColdkeySwapCleared,
    NetworkDissolveCleanupCompleted, SubnetLeaseDividendsDistributed, TransactionFeePaidWithAlpha,
    VotingPowerEmaAlphaSet, VotingPowerTrackingDisableScheduled, VotingPowerTrackingDisabled,
};
use crate::events::subtensor_module::alternatives_13::{
    ActivityCutoffFactorMilliSet, AutoParentDelegationEnabledSet, EpochDeferred, EpochSkipped,
    EpochTriggered, LockMoved, PerpetualLockUpdated, StakeLocked, StakeUnlocked,
    SubnetOwnerChanged,
};
use crate::events::subtensor_module::alternatives_14::{
    BasketAlphaWrittenOff, BetaBaselineStamped, CollateralLocked, LiquidAlphaConsensusModeSet,
    MinCollateralSet, NetworkRegistrationQueued, RejectLockedAlphaUpdated,
    SharePoolDenominatorReconciled, StakeAndHotkeyTransferred, SubnetLeaseDividendSkipped,
};
use crate::events::subtensor_module::alternatives_15::{
    BasketClaimDustSkipped, BasketSwapped, EpochConsensusSet, GammaMinted, HotkeySwapStakeRetained,
    NetworkRegistrationCancelled, NullUidsPruningProgress, RejectStakingHotkeyGrowthUpdated,
    SubnetEmissionWeightsSet, TaoUsdPriceFed,
};
use crate::events::subtensor_module::alternatives_16::{
    GammaDepositClosed, GammaDepositDailySpendCapSet, GammaDepositSpenderSet, GammaEmissionMinted,
    GammaMoved, GammaSpendSkipped, GammaSpent, ServiceRemoved, ServiceSet, SubnetGammaEmissionSet,
};
use crate::events::subtensor_module::alternatives_17::{
    GammaDeposited, GammaTransferred, GammaWithdrawn, HotkeyDisassociated,
    MaxTimelockedCommitsPerHotkeySet, MechWeightDelegateSet,
};
use crate::{decode, status};

mod alternatives_0;
mod alternatives_1;
mod alternatives_10;
mod alternatives_11;
mod alternatives_12;
mod alternatives_13;
mod alternatives_14;
mod alternatives_15;
mod alternatives_16;
mod alternatives_17;
mod alternatives_2;
mod alternatives_3;
mod alternatives_4;
mod alternatives_5;
mod alternatives_6;
mod alternatives_7;
mod alternatives_8;
mod alternatives_9;

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
union Payload {
    /// The `NetworkAdded` payload.
    network_added: NetworkAdded,
    /// The `NetworkRemoved` payload.
    network_removed: NetworkRemoved,
    /// The `StakeAdded` payload.
    stake_added: StakeAdded,
    /// The `StakeRemoved` payload.
    stake_removed: StakeRemoved,
    /// The `StakeMoved` payload.
    stake_moved: StakeMoved,
    /// The `WeightsSet` payload.
    weights_set: WeightsSet,
    /// The `RootWeightsSet` payload.
    root_weights_set: RootWeightsSet,
    /// The `NeuronRegistered` payload.
    neuron_registered: NeuronRegistered,
    /// The `BulkNeuronsRegistered` payload.
    bulk_neurons_registered: BulkNeuronsRegistered,
    /// The `BulkBalancesSet` payload.
    bulk_balances_set: BulkBalancesSet,
    /// The `MaxAllowedUidsSet` payload.
    max_allowed_uids_set: MaxAllowedUidsSet,
    /// The `MaxWeightLimitSet` payload.
    max_weight_limit_set: MaxWeightLimitSet,
    /// The `DifficultySet` payload.
    difficulty_set: DifficultySet,
    /// The `AdjustmentIntervalSet` payload.
    adjustment_interval_set: AdjustmentIntervalSet,
    /// The `RegistrationPerIntervalSet` payload.
    registration_per_interval_set: RegistrationPerIntervalSet,
    /// The `MaxRegistrationsPerBlockSet` payload.
    max_registrations_per_block_set: MaxRegistrationsPerBlockSet,
    /// The `ActivityCutoffSet` payload.
    activity_cutoff_set: ActivityCutoffSet,
    /// The `RhoSet` payload.
    rho_set: RhoSet,
    /// The `AlphaSigmoidSteepnessSet` payload.
    alpha_sigmoid_steepness_set: AlphaSigmoidSteepnessSet,
    /// The `KappaSet` payload.
    kappa_set: KappaSet,
    /// The `MinAllowedWeightSet` payload.
    min_allowed_weight_set: MinAllowedWeightSet,
    /// The `ValidatorPruneLenSet` payload.
    validator_prune_len_set: ValidatorPruneLenSet,
    /// The `ScalingLawPowerSet` payload.
    scaling_law_power_set: ScalingLawPowerSet,
    /// The `WeightsSetRateLimitSet` payload.
    weights_set_rate_limit_set: WeightsSetRateLimitSet,
    /// The `ImmunityPeriodSet` payload.
    immunity_period_set: ImmunityPeriodSet,
    /// The `BondsMovingAverageSet` payload.
    bonds_moving_average_set: BondsMovingAverageSet,
    /// The `BondsPenaltySet` payload.
    bonds_penalty_set: BondsPenaltySet,
    /// The `BondsResetOnSet` payload.
    bonds_reset_on_set: BondsResetOnSet,
    /// The `MaxAllowedValidatorsSet` payload.
    max_allowed_validators_set: MaxAllowedValidatorsSet,
    /// The `AxonServed` payload.
    axon_served: AxonServed,
    /// The `PrometheusServed` payload.
    prometheus_served: PrometheusServed,
    /// The `DelegateAdded` payload.
    delegate_added: DelegateAdded,
    /// The `DefaultTakeSet` payload.
    default_take_set: DefaultTakeSet,
    /// The `WeightsVersionKeySet` payload.
    weights_version_key_set: WeightsVersionKeySet,
    /// The `MinDifficultySet` payload.
    min_difficulty_set: MinDifficultySet,
    /// The `MaxDifficultySet` payload.
    max_difficulty_set: MaxDifficultySet,
    /// The `ServingRateLimitSet` payload.
    serving_rate_limit_set: ServingRateLimitSet,
    /// The `BurnSet` payload.
    burn_set: BurnSet,
    /// The `MaxBurnSet` payload.
    max_burn_set: MaxBurnSet,
    /// The `MinBurnSet` payload.
    min_burn_set: MinBurnSet,
    /// The `MaxEpochsPerBlockSet` payload.
    max_epochs_per_block_set: MaxEpochsPerBlockSet,
    /// The `TxRateLimitSet` payload.
    tx_rate_limit_set: TxRateLimitSet,
    /// The `TxDelegateTakeRateLimitSet` payload.
    tx_delegate_take_rate_limit_set: TxDelegateTakeRateLimitSet,
    /// The `TxChildKeyTakeRateLimitSet` payload.
    tx_child_key_take_rate_limit_set: TxChildKeyTakeRateLimitSet,
    /// The `AdminFreezeWindowSet` payload.
    admin_freeze_window_set: AdminFreezeWindowSet,
    /// The `OwnerHyperparamRateLimitSet` payload.
    owner_hyperparam_rate_limit_set: OwnerHyperparamRateLimitSet,
    /// The `MinChildKeyTakeSet` payload.
    min_child_key_take_set: MinChildKeyTakeSet,
    /// The `MinChildKeyTakePerSubnetSet` payload.
    min_child_key_take_per_subnet_set: MinChildKeyTakePerSubnetSet,
    /// The `MaxChildKeyTakeSet` payload.
    max_child_key_take_set: MaxChildKeyTakeSet,
    /// The `ChildKeyTakeSet` payload.
    child_key_take_set: ChildKeyTakeSet,
    /// The `Sudid` payload.
    sudid: Sudid,
    /// The `RegistrationAllowed` payload.
    registration_allowed: RegistrationAllowed,
    /// The `PowRegistrationAllowed` payload.
    pow_registration_allowed: PowRegistrationAllowed,
    /// The `TempoSet` payload.
    tempo_set: TempoSet,
    /// The `RAORecycledForRegistrationSet` payload.
    rao_recycled_for_registration_set: RaoRecycledForRegistrationSet,
    /// The `StakeThresholdSet` payload.
    stake_threshold_set: StakeThresholdSet,
    /// The `AdjustmentAlphaSet` payload.
    adjustment_alpha_set: AdjustmentAlphaSet,
    /// The `Faucet` payload.
    faucet: Faucet,
    /// The `SubnetOwnerCutSet` payload.
    subnet_owner_cut_set: SubnetOwnerCutSet,
    /// The `NetworkRateLimitSet` payload.
    network_rate_limit_set: NetworkRateLimitSet,
    /// The `NetworkImmunityPeriodSet` payload.
    network_immunity_period_set: NetworkImmunityPeriodSet,
    /// The `StartCallDelaySet` payload.
    start_call_delay_set: StartCallDelaySet,
    /// The `NetworkMinLockCostSet` payload.
    network_min_lock_cost_set: NetworkMinLockCostSet,
    /// The `SubnetLimitSet` payload.
    subnet_limit_set: SubnetLimitSet,
    /// The `NetworkLockCostReductionIntervalSet` payload.
    network_lock_cost_reduction_interval_set: NetworkLockCostReductionIntervalSet,
    /// The `TakeDecreased` payload.
    take_decreased: TakeDecreased,
    /// The `TakeIncreased` payload.
    take_increased: TakeIncreased,
    /// The `HotkeySwapped` payload.
    hotkey_swapped: HotkeySwapped,
    /// The `MaxDelegateTakeSet` payload.
    max_delegate_take_set: MaxDelegateTakeSet,
    /// The `MinDelegateTakeSet` payload.
    min_delegate_take_set: MinDelegateTakeSet,
    /// The `ColdkeySwapAnnounced` payload.
    coldkey_swap_announced: ColdkeySwapAnnounced,
    /// The `ColdkeySwapReset` payload.
    coldkey_swap_reset: ColdkeySwapReset,
    /// The `ColdkeySwapped` payload.
    coldkey_swapped: ColdkeySwapped,
    /// The `ColdkeySwapDisputed` payload.
    coldkey_swap_disputed: ColdkeySwapDisputed,
    /// The `AllBalanceUnstakedAndTransferredToNewColdkey` payload.
    all_balance_unstaked_and_transferred_to_new_coldkey:
        AllBalanceUnstakedAndTransferredToNewColdkey,
    /// The `ArbitrationPeriodExtended` payload.
    arbitration_period_extended: ArbitrationPeriodExtended,
    /// The `SetChildrenScheduled` payload.
    set_children_scheduled: SetChildrenScheduled,
    /// The `SetChildren` payload.
    set_children: SetChildren,
    /// The `ChainIdentitySet` payload.
    chain_identity_set: ChainIdentitySet,
    /// The `SubnetIdentitySet` payload.
    subnet_identity_set: SubnetIdentitySet,
    /// The `SubnetIdentityRemoved` payload.
    subnet_identity_removed: SubnetIdentityRemoved,
    /// The `DissolveNetworkScheduled` payload.
    dissolve_network_scheduled: DissolveNetworkScheduled,
    /// The `ColdkeySwapAnnouncementDelaySet` payload.
    coldkey_swap_announcement_delay_set: ColdkeySwapAnnouncementDelaySet,
    /// The `ColdkeySwapReannouncementDelaySet` payload.
    coldkey_swap_reannouncement_delay_set: ColdkeySwapReannouncementDelaySet,
    /// The `DissolveNetworkScheduleDurationSet` payload.
    dissolve_network_schedule_duration_set: DissolveNetworkScheduleDurationSet,
    /// The `CRV3WeightsCommitted` payload.
    crv3_weights_committed: Crv3WeightsCommitted,
    /// The `WeightsCommitted` payload.
    weights_committed: WeightsCommitted,
    /// The `WeightsRevealed` payload.
    weights_revealed: WeightsRevealed,
    /// The `WeightsBatchRevealed` payload.
    weights_batch_revealed: WeightsBatchRevealed,
    /// The `BatchWeightsCompleted` payload.
    batch_weights_completed: BatchWeightsCompleted,
    /// The `BatchWeightItemFailed` payload.
    batch_weight_item_failed: BatchWeightItemFailed,
    /// The `StakeTransferred` payload.
    stake_transferred: StakeTransferred,
    /// The `StakeSwapped` payload.
    stake_swapped: StakeSwapped,
    /// The `TransferToggle` payload.
    transfer_toggle: TransferToggle,
    /// The `SubnetOwnerHotkeySet` payload.
    subnet_owner_hotkey_set: SubnetOwnerHotkeySet,
    /// The `FirstEmissionBlockNumberSet` payload.
    first_emission_block_number_set: FirstEmissionBlockNumberSet,
    /// The `AlphaRecycled` payload.
    alpha_recycled: AlphaRecycled,
    /// The `AlphaBurned` payload.
    alpha_burned: AlphaBurned,
    /// The `EvmKeyAssociated` payload.
    evm_key_associated: EvmKeyAssociated,
    /// The `CRV3WeightsRevealed` payload.
    crv3_weights_revealed: Crv3WeightsRevealed,
    /// The `CommitRevealPeriodsSet` payload.
    commit_reveal_periods_set: CommitRevealPeriodsSet,
    /// The `CommitRevealEnabled` payload.
    commit_reveal_enabled: CommitRevealEnabled,
    /// The `HotkeySwappedOnSubnet` payload.
    hotkey_swapped_on_subnet: HotkeySwappedOnSubnet,
    /// The `SubnetLeaseCreated` payload.
    subnet_lease_created: SubnetLeaseCreated,
    /// The `SubnetLeaseTerminated` payload.
    subnet_lease_terminated: SubnetLeaseTerminated,
    /// The `SymbolUpdated` payload.
    symbol_updated: SymbolUpdated,
    /// The `CommitRevealVersionSet` payload.
    commit_reveal_version_set: CommitRevealVersionSet,
    /// The `TimelockedWeightsCommitted` payload.
    timelocked_weights_committed: TimelockedWeightsCommitted,
    /// The `TimelockedWeightsRevealed` payload.
    timelocked_weights_revealed: TimelockedWeightsRevealed,
    /// The `AutoStakeAdded` payload.
    auto_stake_added: AutoStakeAdded,
    /// The `IncentiveAlphaEmittedToMiners` payload.
    incentive_alpha_emitted_to_miners: IncentiveAlphaEmittedToMiners,
    /// The `MinAllowedUidsSet` payload.
    min_allowed_uids_set: MinAllowedUidsSet,
    /// The `AutoStakeDestinationSet` payload.
    auto_stake_destination_set: AutoStakeDestinationSet,
    /// The `MinNonImmuneUidsSet` payload.
    min_non_immune_uids_set: MinNonImmuneUidsSet,
    /// The `RootClaimed` payload.
    root_claimed: RootClaimed,
    /// The `BasketDeposited` payload.
    basket_deposited: BasketDeposited,
    /// The `BasketStakedIn` payload.
    basket_staked_in: BasketStakedIn,
    /// The `BasketClaimed` payload.
    basket_claimed: BasketClaimed,
    /// The `BasketHoldingConverted` payload.
    basket_holding_converted: BasketHoldingConverted,
    /// The `VotingPowerTrackingEnabled` payload.
    voting_power_tracking_enabled: VotingPowerTrackingEnabled,
    /// The `VotingPowerTrackingDisableScheduled` payload.
    voting_power_tracking_disable_scheduled: VotingPowerTrackingDisableScheduled,
    /// The `VotingPowerTrackingDisabled` payload.
    voting_power_tracking_disabled: VotingPowerTrackingDisabled,
    /// The `VotingPowerEmaAlphaSet` payload.
    voting_power_ema_alpha_set: VotingPowerEmaAlphaSet,
    /// The `SubnetLeaseDividendsDistributed` payload.
    subnet_lease_dividends_distributed: SubnetLeaseDividendsDistributed,
    /// The `AddStakeBurn` payload.
    add_stake_burn: AddStakeBurn,
    /// The `NetworkDissolveCleanupCompleted` payload.
    network_dissolve_cleanup_completed: NetworkDissolveCleanupCompleted,
    /// The `ColdkeySwapCleared` payload.
    coldkey_swap_cleared: ColdkeySwapCleared,
    /// The `TransactionFeePaidWithAlpha` payload.
    transaction_fee_paid_with_alpha: TransactionFeePaidWithAlpha,
    /// The `BurnHalfLifeSet` payload.
    burn_half_life_set: BurnHalfLifeSet,
    /// The `BurnIncreaseMultSet` payload.
    burn_increase_mult_set: BurnIncreaseMultSet,
    /// The `AutoParentDelegationEnabledSet` payload.
    auto_parent_delegation_enabled_set: AutoParentDelegationEnabledSet,
    /// The `StakeLocked` payload.
    stake_locked: StakeLocked,
    /// The `StakeUnlocked` payload.
    stake_unlocked: StakeUnlocked,
    /// The `LockMoved` payload.
    lock_moved: LockMoved,
    /// The `ActivityCutoffFactorMilliSet` payload.
    activity_cutoff_factor_milli_set: ActivityCutoffFactorMilliSet,
    /// The `EpochTriggered` payload.
    epoch_triggered: EpochTriggered,
    /// The `EpochDeferred` payload.
    epoch_deferred: EpochDeferred,
    /// The `EpochSkipped` payload.
    epoch_skipped: EpochSkipped,
    /// The `SubnetOwnerChanged` payload.
    subnet_owner_changed: SubnetOwnerChanged,
    /// The `PerpetualLockUpdated` payload.
    perpetual_lock_updated: PerpetualLockUpdated,
    /// The `NetworkRegistrationQueued` payload.
    network_registration_queued: NetworkRegistrationQueued,
    /// The `RejectLockedAlphaUpdated` payload.
    reject_locked_alpha_updated: RejectLockedAlphaUpdated,
    /// The `StakeAndHotkeyTransferred` payload.
    stake_and_hotkey_transferred: StakeAndHotkeyTransferred,
    /// The `CollateralLocked` payload.
    collateral_locked: CollateralLocked,
    /// The `MinCollateralSet` payload.
    min_collateral_set: MinCollateralSet,
    /// The `LiquidAlphaConsensusModeSet` payload.
    liquid_alpha_consensus_mode_set: LiquidAlphaConsensusModeSet,
    /// The `BetaBaselineStamped` payload.
    beta_baseline_stamped: BetaBaselineStamped,
    /// The `BasketAlphaWrittenOff` payload.
    basket_alpha_written_off: BasketAlphaWrittenOff,
    /// The `SubnetLeaseDividendSkipped` payload.
    subnet_lease_dividend_skipped: SubnetLeaseDividendSkipped,
    /// The `SharePoolDenominatorReconciled` payload.
    share_pool_denominator_reconciled: SharePoolDenominatorReconciled,
    /// The `BasketSwapped` payload.
    basket_swapped: BasketSwapped,
    /// The `BasketClaimDustSkipped` payload.
    basket_claim_dust_skipped: BasketClaimDustSkipped,
    /// The `NetworkRegistrationCancelled` payload.
    network_registration_cancelled: NetworkRegistrationCancelled,
    /// The `EpochConsensusSet` payload.
    epoch_consensus_set: EpochConsensusSet,
    /// The `NullUidsPruningProgress` payload.
    null_uids_pruning_progress: NullUidsPruningProgress,
    /// The `RejectStakingHotkeyGrowthUpdated` payload.
    reject_staking_hotkey_growth_updated: RejectStakingHotkeyGrowthUpdated,
    /// The `HotkeySwapStakeRetained` payload.
    hotkey_swap_stake_retained: HotkeySwapStakeRetained,
    /// The `SubnetEmissionWeightsSet` payload.
    subnet_emission_weights_set: SubnetEmissionWeightsSet,
    /// The `TaoUsdPriceFed` payload.
    tao_usd_price_fed: TaoUsdPriceFed,
    /// The `GammaMinted` payload.
    gamma_minted: GammaMinted,
    /// The `GammaMoved` payload.
    gamma_moved: GammaMoved,
    /// The `GammaDepositClosed` payload.
    gamma_deposit_closed: GammaDepositClosed,
    /// The `GammaDepositSpenderSet` payload.
    gamma_deposit_spender_set: GammaDepositSpenderSet,
    /// The `GammaDepositDailySpendCapSet` payload.
    gamma_deposit_daily_spend_cap_set: GammaDepositDailySpendCapSet,
    /// The `GammaSpent` payload.
    gamma_spent: GammaSpent,
    /// The `GammaSpendSkipped` payload.
    gamma_spend_skipped: GammaSpendSkipped,
    /// The `ServiceSet` payload.
    service_set: ServiceSet,
    /// The `ServiceRemoved` payload.
    service_removed: ServiceRemoved,
    /// The `SubnetGammaEmissionSet` payload.
    subnet_gamma_emission_set: SubnetGammaEmissionSet,
    /// The `GammaEmissionMinted` payload.
    gamma_emission_minted: GammaEmissionMinted,
    /// The `MaxTimelockedCommitsPerHotkeySet` payload.
    max_timelocked_commits_per_hotkey_set: MaxTimelockedCommitsPerHotkeySet,
    /// The `MechWeightDelegateSet` payload.
    mech_weight_delegate_set: MechWeightDelegateSet,
    /// The `GammaDeposited` payload.
    gamma_deposited: GammaDeposited,
    /// The `GammaWithdrawn` payload.
    gamma_withdrawn: GammaWithdrawn,
    /// The `GammaTransferred` payload.
    gamma_transferred: GammaTransferred,
    /// The `HotkeyDisassociated` payload.
    hotkey_disassociated: HotkeyDisassociated,
    /// The initialized storage for the fieldless variants.
    inactive: [u8; if size_of::<usize>() == 4 { 264 } else { 432 }],
}

const _: () = assert!(
    size_of::<Payload>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<Payload>() == 8,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct EventRecord {
    /// The SCALE variant index.
    kind: u8,
    /// The initialized bytes before the payload.
    padding: [u8; 7],
    /// The selected variant payload.
    value: Payload,
}

const _: () = assert!(
    size_of::<EventRecord>() == if size_of::<usize>() == 4 { 272 } else { 440 }
        && align_of::<EventRecord>() == 8
        && core::mem::offset_of!(EventRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<Event<'_>> for EventRecord {
    #[expect(
        clippy::too_many_lines,
        reason = "one arm for each runtime_interface::events::subtensor_module::Event variant"
    )]
    fn from(event: Event<'_>) -> Self {
        match event {
            Event::NetworkAdded(fields) => alternatives_0::publish_0(fields),
            Event::NetworkRemoved(fields) => alternatives_0::publish_1(fields),
            Event::StakeAdded(fields) => alternatives_0::publish_2(&fields),
            Event::StakeRemoved(fields) => alternatives_0::publish_3(&fields),
            Event::StakeMoved(fields) => alternatives_0::publish_4(&fields),
            Event::WeightsSet(fields) => alternatives_0::publish_5(fields),
            Event::RootWeightsSet(fields) => alternatives_0::publish_6(fields),
            Event::NeuronRegistered(fields) => alternatives_0::publish_7(&fields),
            Event::BulkNeuronsRegistered(fields) => alternatives_0::publish_8(fields),
            Event::BulkBalancesSet(fields) => alternatives_0::publish_9(fields),
            Event::MaxAllowedUidsSet(fields) => alternatives_1::publish_10(fields),
            Event::MaxWeightLimitSet(fields) => alternatives_1::publish_11(fields),
            Event::DifficultySet(fields) => alternatives_1::publish_12(fields),
            Event::AdjustmentIntervalSet(fields) => alternatives_1::publish_13(fields),
            Event::RegistrationPerIntervalSet(fields) => alternatives_1::publish_14(fields),
            Event::MaxRegistrationsPerBlockSet(fields) => alternatives_1::publish_15(fields),
            Event::ActivityCutoffSet(fields) => alternatives_1::publish_16(fields),
            Event::RhoSet(fields) => alternatives_1::publish_17(fields),
            Event::AlphaSigmoidSteepnessSet(fields) => alternatives_1::publish_18(fields),
            Event::KappaSet(fields) => alternatives_1::publish_19(fields),
            Event::MinAllowedWeightSet(fields) => alternatives_2::publish_20(fields),
            Event::ValidatorPruneLenSet(fields) => alternatives_2::publish_21(fields),
            Event::ScalingLawPowerSet(fields) => alternatives_2::publish_22(fields),
            Event::WeightsSetRateLimitSet(fields) => alternatives_2::publish_23(fields),
            Event::ImmunityPeriodSet(fields) => alternatives_2::publish_24(fields),
            Event::BondsMovingAverageSet(fields) => alternatives_2::publish_25(fields),
            Event::BondsPenaltySet(fields) => alternatives_2::publish_26(fields),
            Event::BondsResetOnSet(fields) => alternatives_2::publish_27(fields),
            Event::MaxAllowedValidatorsSet(fields) => alternatives_2::publish_28(fields),
            Event::AxonServed(fields) => alternatives_2::publish_29(&fields),
            Event::PrometheusServed(fields) => alternatives_3::publish_30(&fields),
            Event::DelegateAdded(fields) => alternatives_3::publish_31(&fields),
            Event::DefaultTakeSet(fields) => alternatives_3::publish_32(fields),
            Event::WeightsVersionKeySet(fields) => alternatives_3::publish_33(fields),
            Event::MinDifficultySet(fields) => alternatives_3::publish_34(fields),
            Event::MaxDifficultySet(fields) => alternatives_3::publish_35(fields),
            Event::ServingRateLimitSet(fields) => alternatives_3::publish_36(fields),
            Event::BurnSet(fields) => alternatives_3::publish_37(fields),
            Event::MaxBurnSet(fields) => alternatives_3::publish_38(fields),
            Event::MinBurnSet(fields) => alternatives_3::publish_39(fields),
            Event::MaxEpochsPerBlockSet(fields) => alternatives_4::publish_40(fields),
            Event::TxRateLimitSet(fields) => alternatives_4::publish_41(fields),
            Event::TxDelegateTakeRateLimitSet(fields) => alternatives_4::publish_42(fields),
            Event::TxChildKeyTakeRateLimitSet(fields) => alternatives_4::publish_43(fields),
            Event::AdminFreezeWindowSet(fields) => alternatives_4::publish_44(fields),
            Event::OwnerHyperparamRateLimitSet(fields) => alternatives_4::publish_45(fields),
            Event::MinChildKeyTakeSet(fields) => alternatives_4::publish_46(fields),
            Event::MinChildKeyTakePerSubnetSet(fields) => alternatives_4::publish_47(fields),
            Event::MaxChildKeyTakeSet(fields) => alternatives_4::publish_48(fields),
            Event::ChildKeyTakeSet(fields) => alternatives_4::publish_49(&fields),
            Event::Sudid(fields) => alternatives_5::publish_50(fields),
            Event::RegistrationAllowed(fields) => alternatives_5::publish_51(fields),
            Event::PowRegistrationAllowed(fields) => alternatives_5::publish_52(fields),
            Event::TempoSet(fields) => alternatives_5::publish_53(fields),
            Event::RaoRecycledForRegistrationSet(fields) => alternatives_5::publish_54(fields),
            Event::StakeThresholdSet(fields) => alternatives_5::publish_55(fields),
            Event::AdjustmentAlphaSet(fields) => alternatives_5::publish_56(fields),
            Event::Faucet(fields) => alternatives_5::publish_57(&fields),
            Event::SubnetOwnerCutSet(fields) => alternatives_5::publish_58(fields),
            Event::NetworkRateLimitSet(fields) => alternatives_5::publish_59(fields),
            Event::NetworkImmunityPeriodSet(fields) => alternatives_6::publish_60(fields),
            Event::StartCallDelaySet(fields) => alternatives_6::publish_61(fields),
            Event::NetworkMinLockCostSet(fields) => alternatives_6::publish_62(fields),
            Event::SubnetLimitSet(fields) => alternatives_6::publish_63(fields),
            Event::NetworkLockCostReductionIntervalSet(fields) => {
                alternatives_6::publish_64(fields)
            }
            Event::TakeDecreased(fields) => alternatives_6::publish_65(&fields),
            Event::TakeIncreased(fields) => alternatives_6::publish_66(&fields),
            Event::HotkeySwapped(fields) => alternatives_6::publish_67(&fields),
            Event::MaxDelegateTakeSet(fields) => alternatives_6::publish_68(fields),
            Event::MinDelegateTakeSet(fields) => alternatives_6::publish_69(fields),
            Event::ColdkeySwapAnnounced(fields) => alternatives_7::publish_70(&fields),
            Event::ColdkeySwapReset(fields) => alternatives_7::publish_71(&fields),
            Event::ColdkeySwapped(fields) => alternatives_7::publish_72(&fields),
            Event::ColdkeySwapDisputed(fields) => alternatives_7::publish_73(&fields),
            Event::AllBalanceUnstakedAndTransferredToNewColdkey(fields) => {
                alternatives_7::publish_74(&fields)
            }
            Event::ArbitrationPeriodExtended(fields) => alternatives_7::publish_75(&fields),
            Event::SetChildrenScheduled(fields) => alternatives_7::publish_76(&fields),
            Event::SetChildren(fields) => alternatives_7::publish_77(&fields),
            Event::ChainIdentitySet(fields) => alternatives_7::publish_78(&fields),
            Event::SubnetIdentitySet(fields) => alternatives_7::publish_79(fields),
            Event::SubnetIdentityRemoved(fields) => alternatives_8::publish_80(fields),
            Event::DissolveNetworkScheduled(fields) => alternatives_8::publish_81(&fields),
            Event::ColdkeySwapAnnouncementDelaySet(fields) => alternatives_8::publish_82(fields),
            Event::ColdkeySwapReannouncementDelaySet(fields) => alternatives_8::publish_83(fields),
            Event::DissolveNetworkScheduleDurationSet(fields) => alternatives_8::publish_84(fields),
            Event::Crv3WeightsCommitted(fields) => alternatives_8::publish_85(&fields),
            Event::WeightsCommitted(fields) => alternatives_8::publish_86(&fields),
            Event::WeightsRevealed(fields) => alternatives_8::publish_87(&fields),
            Event::WeightsBatchRevealed(fields) => alternatives_8::publish_88(&fields),
            Event::BatchWeightsCompleted(fields) => alternatives_8::publish_89(&fields),
            Event::BatchCompletedWithErrors => Self {
                kind: 90,
                padding: [0; 7],
                value: Payload { inactive: [0; if size_of::<usize>() == 4 { 264 } else { 432 }] },
            },
            Event::BatchWeightItemFailed(fields) => alternatives_9::publish_91(fields),
            Event::StakeTransferred(fields) => alternatives_9::publish_92(&fields),
            Event::StakeSwapped(fields) => alternatives_9::publish_93(&fields),
            Event::TransferToggle(fields) => alternatives_9::publish_94(fields),
            Event::SubnetOwnerHotkeySet(fields) => alternatives_9::publish_95(&fields),
            Event::FirstEmissionBlockNumberSet(fields) => alternatives_9::publish_96(fields),
            Event::AlphaRecycled(fields) => alternatives_9::publish_97(&fields),
            Event::AlphaBurned(fields) => alternatives_9::publish_98(&fields),
            Event::EvmKeyAssociated(fields) => alternatives_9::publish_99(&fields),
            Event::Crv3WeightsRevealed(fields) => alternatives_9::publish_100(&fields),
            Event::CommitRevealPeriodsSet(fields) => alternatives_10::publish_101(fields),
            Event::CommitRevealEnabled(fields) => alternatives_10::publish_102(fields),
            Event::HotkeySwappedOnSubnet(fields) => alternatives_10::publish_103(&fields),
            Event::SubnetLeaseCreated(fields) => alternatives_10::publish_104(&fields),
            Event::SubnetLeaseTerminated(fields) => alternatives_10::publish_105(&fields),
            Event::SymbolUpdated(fields) => alternatives_10::publish_106(&fields),
            Event::CommitRevealVersionSet(fields) => alternatives_10::publish_107(fields),
            Event::TimelockedWeightsCommitted(fields) => alternatives_10::publish_108(&fields),
            Event::TimelockedWeightsRevealed(fields) => alternatives_10::publish_109(&fields),
            Event::AutoStakeAdded(fields) => alternatives_10::publish_110(&fields),
            Event::IncentiveAlphaEmittedToMiners(fields) => alternatives_11::publish_111(&fields),
            Event::MinAllowedUidsSet(fields) => alternatives_11::publish_112(fields),
            Event::AutoStakeDestinationSet(fields) => alternatives_11::publish_113(&fields),
            Event::MinNonImmuneUidsSet(fields) => alternatives_11::publish_114(fields),
            Event::RootClaimed(fields) => alternatives_11::publish_115(&fields),
            Event::BasketDeposited(fields) => alternatives_11::publish_116(&fields),
            Event::BasketStakedIn(fields) => alternatives_11::publish_117(&fields),
            Event::BasketClaimed(fields) => alternatives_11::publish_118(&fields),
            Event::BasketHoldingConverted(fields) => alternatives_11::publish_119(&fields),
            Event::VotingPowerTrackingEnabled(fields) => alternatives_11::publish_120(fields),
            Event::VotingPowerTrackingDisableScheduled(fields) => {
                alternatives_12::publish_121(fields)
            }
            Event::VotingPowerTrackingDisabled(fields) => alternatives_12::publish_122(fields),
            Event::VotingPowerEmaAlphaSet(fields) => alternatives_12::publish_123(fields),
            Event::SubnetLeaseDividendsDistributed(fields) => alternatives_12::publish_124(&fields),
            Event::AddStakeBurn(fields) => alternatives_12::publish_125(&fields),
            Event::NetworkDissolveCleanupCompleted(fields) => alternatives_12::publish_126(fields),
            Event::ColdkeySwapCleared(fields) => alternatives_12::publish_127(&fields),
            Event::TransactionFeePaidWithAlpha(fields) => alternatives_12::publish_128(&fields),
            Event::BurnHalfLifeSet(fields) => alternatives_12::publish_129(fields),
            Event::BurnIncreaseMultSet(fields) => alternatives_12::publish_130(&fields),
            Event::AutoParentDelegationEnabledSet(fields) => alternatives_13::publish_131(&fields),
            Event::StakeLocked(fields) => alternatives_13::publish_132(&fields),
            Event::StakeUnlocked(fields) => alternatives_13::publish_133(&fields),
            Event::LockMoved(fields) => alternatives_13::publish_134(&fields),
            Event::ActivityCutoffFactorMilliSet(fields) => alternatives_13::publish_135(fields),
            Event::EpochTriggered(fields) => alternatives_13::publish_136(&fields),
            Event::EpochDeferred(fields) => alternatives_13::publish_137(&fields),
            Event::EpochSkipped(fields) => alternatives_13::publish_138(fields),
            Event::SubnetOwnerChanged(fields) => alternatives_13::publish_139(&fields),
            Event::PerpetualLockUpdated(fields) => alternatives_13::publish_140(&fields),
            Event::NetworkRegistrationQueued(fields) => alternatives_14::publish_141(&fields),
            Event::RejectLockedAlphaUpdated(fields) => alternatives_14::publish_142(&fields),
            Event::StakeAndHotkeyTransferred(fields) => alternatives_14::publish_143(&fields),
            Event::CollateralLocked(fields) => alternatives_14::publish_144(&fields),
            Event::MinCollateralSet(fields) => alternatives_14::publish_145(&fields),
            Event::LiquidAlphaConsensusModeSet(fields) => alternatives_14::publish_146(fields),
            Event::BetaBaselineStamped(fields) => alternatives_14::publish_147(&fields),
            Event::BasketAlphaWrittenOff(fields) => alternatives_14::publish_148(&fields),
            Event::SubnetLeaseDividendSkipped(fields) => alternatives_14::publish_149(&fields),
            Event::SharePoolDenominatorReconciled(fields) => alternatives_14::publish_150(&fields),
            Event::BasketSwapped(fields) => alternatives_15::publish_151(&fields),
            Event::BasketClaimDustSkipped(fields) => alternatives_15::publish_152(&fields),
            Event::NetworkRegistrationCancelled(fields) => alternatives_15::publish_153(&fields),
            Event::EpochConsensusSet(fields) => alternatives_15::publish_154(fields),
            Event::NullUidsPruningProgress(fields) => alternatives_15::publish_155(fields),
            Event::RejectStakingHotkeyGrowthUpdated(fields) => {
                alternatives_15::publish_156(&fields)
            }
            Event::HotkeySwapStakeRetained(fields) => alternatives_15::publish_157(&fields),
            Event::SubnetEmissionWeightsSet(fields) => alternatives_15::publish_158(&fields),
            Event::TaoUsdPriceFed(fields) => alternatives_15::publish_159(fields),
            Event::GammaMinted(fields) => alternatives_15::publish_160(&fields),
            Event::GammaMoved(fields) => alternatives_16::publish_161(&fields),
            Event::GammaDepositClosed(fields) => alternatives_16::publish_162(&fields),
            Event::GammaDepositSpenderSet(fields) => alternatives_16::publish_163(&fields),
            Event::GammaDepositDailySpendCapSet(fields) => alternatives_16::publish_164(&fields),
            Event::GammaSpent(fields) => alternatives_16::publish_165(&fields),
            Event::GammaSpendSkipped(fields) => alternatives_16::publish_166(&fields),
            Event::ServiceSet(fields) => alternatives_16::publish_167(&fields),
            Event::ServiceRemoved(fields) => alternatives_16::publish_168(&fields),
            Event::SubnetGammaEmissionSet(fields) => alternatives_16::publish_169(&fields),
            Event::GammaEmissionMinted(fields) => alternatives_16::publish_170(&fields),
            Event::MaxTimelockedCommitsPerHotkeySet(fields) => alternatives_17::publish_171(fields),
            Event::MechWeightDelegateSet(fields) => alternatives_17::publish_172(&fields),
            Event::GammaDeposited(fields) => alternatives_17::publish_173(&fields),
            Event::GammaWithdrawn(fields) => alternatives_17::publish_174(&fields),
            Event::GammaTransferred(fields) => alternatives_17::publish_175(&fields),
            Event::HotkeyDisassociated(fields) => alternatives_17::publish_176(&fields),
        }
    }
}
/// Decodes the complete SCALE event of the `SubtensorModule` pallet.
///
/// # Safety
///
/// A non-null nonempty input is valid for a read. A non-null destination holds one writable
/// event.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_event_subtensor_module_decode(
    encoded: Slice,
    output_value: Option<NonNull<EventRecord>>,
) -> Status {
    // SAFETY: the caller lends the input and the writable event.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the event.
///
/// # Safety
///
/// The caller lends the input and writable event.
unsafe fn decode_output(
    encoded: Slice,
    output_value: Option<NonNull<EventRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the input and the writable event.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            subtensor_module::decode(input).map(EventRecord::from)
        })
    }
}
