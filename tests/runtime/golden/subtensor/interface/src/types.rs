//! Generated runtime scale-info types with verbatim names and native Rust carriers.

pub use bittensor_runtime::era::Era;
pub use bittensor_subtensor::weights::NetUid;
pub use bittensor_subtensor::weights::NetUidStorageIndex;

/// 32-byte Substrate account identifier (`sp_core::crypto::AccountId32`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AccountId32(pub [u8; 32]);

impl AccountId32 {
    /// Returns the underlying `32`-byte array.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

impl From<[u8; 32]> for AccountId32 {
    fn from(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }
}

impl From<AccountId32> for [u8; 32] {
    fn from(value: AccountId32) -> Self {
        value.0
    }
}

/// 20-byte Ethereum address (`primitive_types::H160`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct H160(pub [u8; 20]);

impl H160 {
    /// Returns the underlying `20`-byte array.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 20] {
        &self.0
    }
}

impl From<[u8; 20]> for H160 {
    fn from(bytes: [u8; 20]) -> Self {
        Self(bytes)
    }
}

impl From<H160> for [u8; 20] {
    fn from(value: H160) -> Self {
        value.0
    }
}

/// 32-byte hash (`primitive_types::H256`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct H256(pub [u8; 32]);

impl H256 {
    /// Returns the underlying `32`-byte array.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

impl From<[u8; 32]> for H256 {
    fn from(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }
}

impl From<H256> for [u8; 32] {
    fn from(value: H256) -> Self {
        value.0
    }
}

/// 256-bit little-endian unsigned integer (`primitive_types::U256`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct U256(pub [u8; 32]);

impl U256 {
    /// Returns the underlying `32`-byte array.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

impl PartialOrd for U256 {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for U256 {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.0.iter().rev().cmp(other.0.iter().rev())
    }
}

impl From<[u8; 32]> for U256 {
    fn from(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }
}

impl From<U256> for [u8; 32] {
    fn from(value: U256) -> Self {
        value.0
    }
}

pub use crate::calls::RuntimeCall;
pub use crate::calls::admin_utils::Call as AdminUtilsCall;
pub use crate::calls::balances::Call as BalancesCall;
pub use crate::calls::base_fee::Call as BaseFeeCall;
pub use crate::calls::commitments::Call as CommitmentsCall;
pub use crate::calls::contracts::PalletCall as ContractsCall;
pub use crate::calls::crowdloan::Call as CrowdloanCall;
pub use crate::calls::drand::Call as DrandCall;
pub use crate::calls::ethereum::Call as EthereumCall;
pub use crate::calls::evm::PalletCall as EvmCall;
pub use crate::calls::grandpa::Call as GrandpaCall;
pub use crate::calls::hashed_accounts::Call as HashedAccountsCall;
pub use crate::calls::lending::Call as LendingCall;
pub use crate::calls::limit_orders::Call as LimitOrdersCall;
pub use crate::calls::mev_shield::Call as ShieldCall;
pub use crate::calls::multisig::Call as MultisigCall;
pub use crate::calls::pq_keys::Call as PqKeysCall;
pub use crate::calls::preimage::Call as PreimageCall;
pub use crate::calls::proxy::Call as SubtensorProxyCall;
pub use crate::calls::safe_mode::Call as SafeModeCall;
pub use crate::calls::scheduler::Call as SchedulerCall;
pub use crate::calls::subtensor_module::Call as SubtensorCall;
pub use crate::calls::sudo::Call as SudoCall;
pub use crate::calls::swap::Call as SubtensorSwapCall;
pub use crate::calls::system::Call as SystemCall;
pub use crate::calls::timestamp::Call as TimestampCall;
pub use crate::calls::utility::Call as SubtensorUtilityCall;

/// `frame_system::AccountInfo`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AccountInfo {
    pub nonce: u32,
    pub consumers: u32,
    pub providers: u32,
    pub sufficients: u32,
    pub data: crate::types::AccountData,
}

/// `pallet_balances::types::AccountData`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AccountData {
    pub free: crate::types::TaoBalance,
    pub reserved: crate::types::TaoBalance,
    pub frozen: crate::types::TaoBalance,
    pub flags: crate::types::ExtraFlags,
}

/// `subtensor_runtime_common::currency::TaoBalance`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TaoBalance(pub u64);

impl From<u64> for TaoBalance {
    fn from(value: u64) -> Self {
        Self(value)
    }
}

impl From<TaoBalance> for u64 {
    fn from(value: TaoBalance) -> Self {
        value.0
    }
}

/// `pallet_balances::types::ExtraFlags`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ExtraFlags(pub u128);

impl From<u128> for ExtraFlags {
    fn from(value: u128) -> Self {
        Self(value)
    }
}

impl From<ExtraFlags> for u128 {
    fn from(value: ExtraFlags) -> Self {
        value.0
    }
}

/// `frame_support::dispatch::PerDispatchClass`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PerDispatchClassWeight {
    pub normal: crate::types::Weight,
    pub operational: crate::types::Weight,
    pub mandatory: crate::types::Weight,
}

/// `sp_weights::weight_v2::Weight`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Weight {
    pub ref_time: u64,
    pub proof_size: u64,
}

/// `sp_runtime::generic::digest::Digest`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Digest<'a> {
    pub logs: &'a [crate::types::DigestItem<'a>],
}

/// `sp_runtime::generic::digest::Digest`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DigestView<'a> {
    pub logs: crate::cursor::Cursor<'a, crate::types::DigestItem<'a>>,
}

/// `sp_runtime::generic::digest::DigestItem`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DigestItem<'a> {
    PreRuntime([u8; 4], &'a [u8]),
    Consensus([u8; 4], &'a [u8]),
    Seal([u8; 4], &'a [u8]),
    Other(&'a [u8]),
    RuntimeEnvironmentUpdated,
}

/// `frame_system::EventRecord`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventRecord<'a> {
    pub phase: crate::types::Phase,
    pub event: crate::types::RuntimeEvent<'a>,
    pub topics: crate::cursor::Cursor<'a, crate::types::H256>,
}

/// `node_subtensor_runtime::RuntimeEvent`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeEvent<'a> {
    System(crate::types::SystemEvent),
    Grandpa(crate::types::GrandpaEvent<'a>),
    Balances(crate::types::BalancesEvent),
    TransactionPayment(crate::types::TransactionPaymentEvent),
    SubtensorModule(crate::types::SubtensorEvent<'a>),
    Utility(crate::types::SubtensorUtilityEvent),
    Sudo(crate::types::SudoEvent),
    Multisig(crate::types::MultisigEvent),
    Preimage(crate::types::PreimageEvent),
    Scheduler(crate::types::SchedulerEvent),
    Proxy(crate::types::SubtensorProxyEvent),
    Commitments(crate::types::CommitmentsEvent),
    AdminUtils(crate::types::AdminUtilsEvent<'a>),
    SafeMode(crate::types::SafeModeEvent),
    Ethereum(crate::types::EthereumEvent<'a>),
    Evm(crate::types::EvmEvent<'a>),
    BaseFee(crate::types::BaseFeeEvent),
    Drand(crate::types::DrandEvent<'a>),
    Crowdloan(crate::types::CrowdloanEvent),
    Swap(crate::types::SubtensorSwapEvent),
    Contracts(crate::types::ContractsEvent<'a>),
    MevShield(crate::types::ShieldEvent),
    LimitOrders(crate::types::LimitOrdersEvent),
    HashedAccounts(crate::types::HashedAccountsEvent),
    PqKeys(crate::types::PqKeysEvent),
    Lending(crate::types::LendingEvent),
}

/// `frame_system::pallet::Event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemEvent {
    ExtrinsicSuccess {
        dispatch_info: crate::types::DispatchEventInfo,
    },
    ExtrinsicFailed {
        dispatch_error: crate::types::DispatchError,
        dispatch_info: crate::types::DispatchEventInfo,
    },
    CodeUpdated,
    NewAccount {
        account: crate::types::AccountId32,
    },
    KilledAccount {
        account: crate::types::AccountId32,
    },
    Remarked {
        sender: crate::types::AccountId32,
        hash: crate::types::H256,
    },
    UpgradeAuthorized {
        code_hash: crate::types::H256,
        check_version: bool,
    },
    RejectedInvalidAuthorizedUpgrade {
        code_hash: crate::types::H256,
        error: crate::types::DispatchError,
    },
}

/// `frame_system::DispatchEventInfo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DispatchEventInfo {
    pub weight: crate::types::Weight,
    pub class: crate::types::DispatchClass,
    pub pays_fee: crate::types::Pays,
}

/// `frame_support::dispatch::DispatchClass`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum DispatchClass {
    Normal = 0,
    Operational = 1,
    Mandatory = 2,
}

/// `frame_support::dispatch::Pays`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Pays {
    Yes = 0,
    No = 1,
}

/// `sp_runtime::DispatchError`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DispatchError {
    Other,
    CannotLookup,
    BadOrigin,
    Module(crate::types::ModuleError),
    ConsumerRemaining,
    NoProviders,
    TooManyConsumers,
    Token(crate::types::TokenError),
    Arithmetic(crate::types::ArithmeticError),
    Transactional(crate::types::TransactionalError),
    Exhausted,
    Corruption,
    Unavailable,
    RootNotAllowed,
    Trie(crate::types::TrieError),
}

/// `sp_runtime::ModuleError`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ModuleError {
    pub index: u8,
    pub error: [u8; 4],
}

/// `sp_runtime::TokenError`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TokenError {
    FundsUnavailable = 0,
    OnlyProvider = 1,
    BelowMinimum = 2,
    CannotCreate = 3,
    UnknownAsset = 4,
    Frozen = 5,
    Unsupported = 6,
    CannotCreateHold = 7,
    NotExpendable = 8,
    Blocked = 9,
}

/// `sp_arithmetic::ArithmeticError`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ArithmeticError {
    Underflow = 0,
    Overflow = 1,
    DivisionByZero = 2,
}

/// `sp_runtime::TransactionalError`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TransactionalError {
    LimitReached = 0,
    NoLayer = 1,
}

/// `sp_runtime::proving_trie::TrieError`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TrieError {
    InvalidStateRoot = 0,
    IncompleteDatabase = 1,
    ValueAtIncompleteKey = 2,
    DecoderError = 3,
    InvalidHash = 4,
    DuplicateKey = 5,
    ExtraneousNode = 6,
    ExtraneousValue = 7,
    ExtraneousHashReference = 8,
    InvalidChildReference = 9,
    ValueMismatch = 10,
    IncompleteProof = 11,
    RootMismatch = 12,
    DecodeError = 13,
}

/// `pallet_grandpa::pallet::Event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrandpaEvent<'a> {
    NewAuthorities {
        authority_set: crate::cursor::Cursor<'a, (crate::types::PqAuthorityId<'a>, u64)>,
    },
    Paused,
    Resumed,
}

/// `subtensor_pq_consensus::PqAuthorityId`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PqAuthorityId<'a> {
    Legacy([u8; 32]),
    Pq { scheme: crate::types::ConsensusSchemeId, public: &'a [u8] },
}

/// `subtensor_pq_consensus::ConsensusSchemeId`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ConsensusSchemeId {
    SlhDsaShake128S = 1,
    MlDsa44 = 2,
    MlDsa65 = 3,
    MlDsa87 = 4,
}

/// `pallet_balances::pallet::Event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BalancesEvent {
    Endowed {
        account: crate::types::AccountId32,
        free_balance: crate::types::TaoBalance,
    },
    DustLost {
        account: crate::types::AccountId32,
        amount: crate::types::TaoBalance,
    },
    Transfer {
        from: crate::types::AccountId32,
        to: crate::types::AccountId32,
        amount: crate::types::TaoBalance,
    },
    BalanceSet {
        who: crate::types::AccountId32,
        free: crate::types::TaoBalance,
    },
    Reserved {
        who: crate::types::AccountId32,
        amount: crate::types::TaoBalance,
    },
    Unreserved {
        who: crate::types::AccountId32,
        amount: crate::types::TaoBalance,
    },
    ReserveRepatriated {
        from: crate::types::AccountId32,
        to: crate::types::AccountId32,
        amount: crate::types::TaoBalance,
        destination_status: crate::types::BalanceStatus,
    },
    Deposit {
        who: crate::types::AccountId32,
        amount: crate::types::TaoBalance,
    },
    Withdraw {
        who: crate::types::AccountId32,
        amount: crate::types::TaoBalance,
    },
    Slashed {
        who: crate::types::AccountId32,
        amount: crate::types::TaoBalance,
    },
    Minted {
        who: crate::types::AccountId32,
        amount: crate::types::TaoBalance,
    },
    Burned {
        who: crate::types::AccountId32,
        amount: crate::types::TaoBalance,
    },
    Suspended {
        who: crate::types::AccountId32,
        amount: crate::types::TaoBalance,
    },
    Restored {
        who: crate::types::AccountId32,
        amount: crate::types::TaoBalance,
    },
    Upgraded {
        who: crate::types::AccountId32,
    },
    Issued {
        amount: crate::types::TaoBalance,
    },
    Rescinded {
        amount: crate::types::TaoBalance,
    },
    Locked {
        who: crate::types::AccountId32,
        amount: crate::types::TaoBalance,
    },
    Unlocked {
        who: crate::types::AccountId32,
        amount: crate::types::TaoBalance,
    },
    Frozen {
        who: crate::types::AccountId32,
        amount: crate::types::TaoBalance,
    },
    Thawed {
        who: crate::types::AccountId32,
        amount: crate::types::TaoBalance,
    },
    TotalIssuanceForced {
        old: crate::types::TaoBalance,
        new: crate::types::TaoBalance,
    },
}

/// `frame_support::traits::tokens::misc::BalanceStatus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum BalanceStatus {
    Free = 0,
    Reserved = 1,
}

/// `pallet_transaction_payment::pallet::Event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionPaymentEvent {
    TransactionFeePaid {
        who: crate::types::AccountId32,
        actual_fee: crate::types::TaoBalance,
        tip: crate::types::TaoBalance,
    },
}

/// `pallet_subtensor::pallet::Event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubtensorEvent<'a> {
    NetworkAdded(crate::types::NetUid, u16),
    NetworkRemoved(crate::types::NetUid),
    StakeAdded(
        crate::types::AccountId32,
        crate::types::AccountId32,
        crate::types::TaoBalance,
        crate::types::AlphaBalance,
        crate::types::NetUid,
        u64,
    ),
    StakeRemoved(
        crate::types::AccountId32,
        crate::types::AccountId32,
        crate::types::TaoBalance,
        crate::types::AlphaBalance,
        crate::types::NetUid,
        u64,
    ),
    StakeMoved(
        crate::types::AccountId32,
        crate::types::AccountId32,
        crate::types::NetUid,
        crate::types::AccountId32,
        crate::types::NetUid,
        crate::types::TaoBalance,
    ),
    WeightsSet(crate::types::NetUidStorageIndex, u16),
    RootWeightsSet(u16),
    NeuronRegistered(crate::types::NetUid, u16, crate::types::AccountId32),
    BulkNeuronsRegistered(u16, u16),
    BulkBalancesSet(u16, u16),
    MaxAllowedUidsSet(crate::types::NetUid, u16),
    MaxWeightLimitSet(crate::types::NetUid, u16),
    DifficultySet(crate::types::NetUid, u64),
    AdjustmentIntervalSet(crate::types::NetUid, u16),
    RegistrationPerIntervalSet(crate::types::NetUid, u16),
    MaxRegistrationsPerBlockSet(crate::types::NetUid, u16),
    ActivityCutoffSet(crate::types::NetUid, u16),
    RhoSet(crate::types::NetUid, u16),
    AlphaSigmoidSteepnessSet(crate::types::NetUid, i16),
    KappaSet(crate::types::NetUid, u16),
    MinAllowedWeightSet(crate::types::NetUid, u16),
    ValidatorPruneLenSet(crate::types::NetUid, u64),
    ScalingLawPowerSet(crate::types::NetUid, u16),
    WeightsSetRateLimitSet(crate::types::NetUid, u64),
    ImmunityPeriodSet(crate::types::NetUid, u16),
    BondsMovingAverageSet(crate::types::NetUid, u64),
    BondsPenaltySet(crate::types::NetUid, u16),
    BondsResetOnSet(crate::types::NetUid, bool),
    MaxAllowedValidatorsSet(crate::types::NetUid, u16),
    AxonServed(crate::types::NetUid, crate::types::AccountId32),
    PrometheusServed(crate::types::NetUid, crate::types::AccountId32),
    DelegateAdded(crate::types::AccountId32, crate::types::AccountId32, crate::types::PerU16),
    DefaultTakeSet(crate::types::PerU16),
    WeightsVersionKeySet(crate::types::NetUid, u64),
    MinDifficultySet(crate::types::NetUid, u64),
    MaxDifficultySet(crate::types::NetUid, u64),
    ServingRateLimitSet(crate::types::NetUid, u64),
    BurnSet(crate::types::NetUid, crate::types::TaoBalance),
    MaxBurnSet(crate::types::NetUid, crate::types::TaoBalance),
    MinBurnSet(crate::types::NetUid, crate::types::TaoBalance),
    MaxEpochsPerBlockSet(u8),
    TxRateLimitSet(u64),
    TxDelegateTakeRateLimitSet(u64),
    TxChildKeyTakeRateLimitSet(u64),
    AdminFreezeWindowSet(u16),
    OwnerHyperparamRateLimitSet(u16),
    MinChildKeyTakeSet(crate::types::PerU16),
    MinChildKeyTakePerSubnetSet(crate::types::NetUid, crate::types::PerU16),
    MaxChildKeyTakeSet(crate::types::PerU16),
    ChildKeyTakeSet(crate::types::AccountId32, crate::types::PerU16),
    Sudid(Result<(), crate::types::DispatchError>),
    RegistrationAllowed(crate::types::NetUid, bool),
    PowRegistrationAllowed(crate::types::NetUid, bool),
    TempoSet(crate::types::NetUid, u16),
    RaoRecycledForRegistrationSet(crate::types::NetUid, crate::types::TaoBalance),
    StakeThresholdSet(u64),
    AdjustmentAlphaSet(crate::types::NetUid, u64),
    Faucet(crate::types::AccountId32, u64),
    SubnetOwnerCutSet(u16),
    NetworkRateLimitSet(u64),
    NetworkImmunityPeriodSet(u64),
    StartCallDelaySet(u64),
    NetworkMinLockCostSet(crate::types::TaoBalance),
    SubnetLimitSet(u16),
    NetworkLockCostReductionIntervalSet(u64),
    TakeDecreased(crate::types::AccountId32, crate::types::AccountId32, crate::types::PerU16),
    TakeIncreased(crate::types::AccountId32, crate::types::AccountId32, crate::types::PerU16),
    HotkeySwapped {
        coldkey: crate::types::AccountId32,
        old_hotkey: crate::types::AccountId32,
        new_hotkey: crate::types::AccountId32,
    },
    MaxDelegateTakeSet(crate::types::PerU16),
    MinDelegateTakeSet(crate::types::PerU16),
    ColdkeySwapAnnounced {
        who: crate::types::AccountId32,
        new_coldkey_hash: crate::types::H256,
    },
    ColdkeySwapReset {
        who: crate::types::AccountId32,
    },
    ColdkeySwapped {
        old_coldkey: crate::types::AccountId32,
        new_coldkey: crate::types::AccountId32,
    },
    ColdkeySwapDisputed {
        coldkey: crate::types::AccountId32,
    },
    AllBalanceUnstakedAndTransferredToNewColdkey {
        current_coldkey: crate::types::AccountId32,
        new_coldkey: crate::types::AccountId32,
        total_balance: crate::types::TaoBalance,
    },
    ArbitrationPeriodExtended {
        coldkey: crate::types::AccountId32,
    },
    SetChildrenScheduled(
        crate::types::AccountId32,
        crate::types::NetUid,
        u64,
        crate::cursor::Cursor<'a, (u64, crate::types::AccountId32)>,
    ),
    SetChildren(
        crate::types::AccountId32,
        crate::types::NetUid,
        crate::cursor::Cursor<'a, (u64, crate::types::AccountId32)>,
    ),
    ChainIdentitySet(crate::types::AccountId32),
    SubnetIdentitySet(crate::types::NetUid),
    SubnetIdentityRemoved(crate::types::NetUid),
    DissolveNetworkScheduled {
        account: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        execution_block: u32,
    },
    ColdkeySwapAnnouncementDelaySet(u32),
    ColdkeySwapReannouncementDelaySet(u32),
    DissolveNetworkScheduleDurationSet(u32),
    Crv3WeightsCommitted(
        crate::types::AccountId32,
        crate::types::NetUidStorageIndex,
        crate::types::H256,
    ),
    WeightsCommitted(
        crate::types::AccountId32,
        crate::types::NetUidStorageIndex,
        crate::types::H256,
    ),
    WeightsRevealed(
        crate::types::AccountId32,
        crate::types::NetUidStorageIndex,
        crate::types::H256,
    ),
    WeightsBatchRevealed(
        crate::types::AccountId32,
        crate::types::NetUid,
        crate::cursor::Cursor<'a, crate::types::H256>,
    ),
    BatchWeightsCompleted(
        crate::cursor::Cursor<'a, crate::types::NetUid>,
        crate::types::AccountId32,
    ),
    BatchCompletedWithErrors,
    BatchWeightItemFailed(crate::types::NetUid, crate::types::DispatchError),
    StakeTransferred(
        crate::types::AccountId32,
        crate::types::AccountId32,
        crate::types::AccountId32,
        crate::types::NetUid,
        crate::types::NetUid,
        crate::types::TaoBalance,
    ),
    StakeSwapped(
        crate::types::AccountId32,
        crate::types::AccountId32,
        crate::types::NetUid,
        crate::types::NetUid,
        crate::types::TaoBalance,
    ),
    TransferToggle(crate::types::NetUid, bool),
    SubnetOwnerHotkeySet(crate::types::NetUid, crate::types::AccountId32),
    FirstEmissionBlockNumberSet(crate::types::NetUid, u64),
    AlphaRecycled(
        crate::types::AccountId32,
        crate::types::AccountId32,
        crate::types::AlphaBalance,
        crate::types::NetUid,
    ),
    AlphaBurned(
        crate::types::AccountId32,
        crate::types::AccountId32,
        crate::types::AlphaBalance,
        crate::types::NetUid,
    ),
    EvmKeyAssociated {
        netuid: crate::types::NetUid,
        hotkey: crate::types::AccountId32,
        evm_key: crate::types::H160,
        block_associated: u64,
    },
    Crv3WeightsRevealed(crate::types::NetUid, crate::types::AccountId32),
    CommitRevealPeriodsSet(crate::types::NetUid, u64),
    CommitRevealEnabled(crate::types::NetUid, bool),
    HotkeySwappedOnSubnet {
        coldkey: crate::types::AccountId32,
        old_hotkey: crate::types::AccountId32,
        new_hotkey: crate::types::AccountId32,
        netuid: crate::types::NetUid,
    },
    SubnetLeaseCreated {
        beneficiary: crate::types::AccountId32,
        lease_id: u32,
        netuid: crate::types::NetUid,
        end_block: Option<u32>,
    },
    SubnetLeaseTerminated {
        beneficiary: crate::types::AccountId32,
        netuid: crate::types::NetUid,
    },
    SymbolUpdated {
        netuid: crate::types::NetUid,
        symbol: &'a [u8],
    },
    CommitRevealVersionSet(u16),
    TimelockedWeightsCommitted(
        crate::types::AccountId32,
        crate::types::NetUidStorageIndex,
        crate::types::H256,
        u64,
    ),
    TimelockedWeightsRevealed(crate::types::NetUidStorageIndex, crate::types::AccountId32),
    AutoStakeAdded {
        netuid: crate::types::NetUid,
        destination: crate::types::AccountId32,
        hotkey: crate::types::AccountId32,
        owner: crate::types::AccountId32,
        incentive: crate::types::AlphaBalance,
    },
    IncentiveAlphaEmittedToMiners {
        netuid: crate::types::NetUidStorageIndex,
        emissions: crate::cursor::Cursor<'a, crate::types::AlphaBalance>,
    },
    MinAllowedUidsSet(crate::types::NetUid, u16),
    AutoStakeDestinationSet {
        coldkey: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        hotkey: crate::types::AccountId32,
    },
    MinNonImmuneUidsSet(crate::types::NetUid, u16),
    RootClaimed {
        coldkey: crate::types::AccountId32,
        tao: crate::types::TaoBalance,
    },
    BasketDeposited {
        hotkey: crate::types::AccountId32,
        tao: crate::types::TaoBalance,
        shares: u64,
    },
    BasketStakedIn {
        hotkey: crate::types::AccountId32,
        coldkey: crate::types::AccountId32,
        tao: crate::types::TaoBalance,
        value: crate::types::TaoBalance,
        shares: u64,
    },
    BasketClaimed {
        hotkey: crate::types::AccountId32,
        coldkey: crate::types::AccountId32,
        tao: crate::types::TaoBalance,
    },
    BasketHoldingConverted {
        hotkey: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        tao: crate::types::TaoBalance,
    },
    VotingPowerTrackingEnabled {
        netuid: crate::types::NetUid,
    },
    VotingPowerTrackingDisableScheduled {
        netuid: crate::types::NetUid,
        disable_at_block: u64,
    },
    VotingPowerTrackingDisabled {
        netuid: crate::types::NetUid,
    },
    VotingPowerEmaAlphaSet {
        netuid: crate::types::NetUid,
        alpha: u64,
    },
    SubnetLeaseDividendsDistributed {
        lease_id: u32,
        contributor: crate::types::AccountId32,
        alpha: crate::types::AlphaBalance,
    },
    AddStakeBurn {
        netuid: crate::types::NetUid,
        hotkey: crate::types::AccountId32,
        amount: crate::types::TaoBalance,
        alpha: crate::types::AlphaBalance,
    },
    NetworkDissolveCleanupCompleted {
        netuid: crate::types::NetUid,
    },
    ColdkeySwapCleared {
        who: crate::types::AccountId32,
    },
    TransactionFeePaidWithAlpha {
        who: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        alpha_fee: crate::types::AlphaBalance,
        tao_amount: crate::types::TaoBalance,
    },
    BurnHalfLifeSet {
        netuid: crate::types::NetUid,
        burn_half_life: u16,
    },
    BurnIncreaseMultSet {
        netuid: crate::types::NetUid,
        burn_increase_mult: crate::types::SubstrateFixedU128,
    },
    AutoParentDelegationEnabledSet {
        hotkey: crate::types::AccountId32,
        enabled: bool,
    },
    StakeLocked {
        coldkey: crate::types::AccountId32,
        hotkey: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        amount: crate::types::AlphaBalance,
    },
    StakeUnlocked {
        coldkey: crate::types::AccountId32,
        hotkey: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        amount: crate::types::AlphaBalance,
    },
    LockMoved {
        coldkey: crate::types::AccountId32,
        origin_hotkey: crate::types::AccountId32,
        destination_hotkey: crate::types::AccountId32,
        netuid: crate::types::NetUid,
    },
    ActivityCutoffFactorMilliSet {
        netuid: crate::types::NetUid,
        factor_milli: u32,
    },
    EpochTriggered {
        netuid: crate::types::NetUid,
        by: crate::types::AccountId32,
        fires_at: u64,
    },
    EpochDeferred {
        netuid: crate::types::NetUid,
        from_block: u64,
        to_block: u64,
    },
    EpochSkipped {
        netuid: crate::types::NetUid,
        block: u64,
    },
    SubnetOwnerChanged {
        netuid: crate::types::NetUid,
        old_coldkey: crate::types::AccountId32,
        new_coldkey: crate::types::AccountId32,
    },
    PerpetualLockUpdated {
        coldkey: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        enabled: bool,
    },
    NetworkRegistrationQueued {
        coldkey: crate::types::AccountId32,
        hotkey: crate::types::AccountId32,
        mechid: u16,
        identity: Option<crate::types::SubnetIdentityV3<'a>>,
        lock_amount: crate::types::TaoBalance,
        median_subnet_alpha_price: crate::types::SubstrateFixedU128,
        registration_block: u64,
    },
    RejectLockedAlphaUpdated {
        coldkey: crate::types::AccountId32,
        enabled: bool,
    },
    StakeAndHotkeyTransferred {
        origin_coldkey: crate::types::AccountId32,
        destination_coldkey: crate::types::AccountId32,
        origin_hotkey: crate::types::AccountId32,
        destination_hotkey: crate::types::AccountId32,
        origin_netuid: crate::types::NetUid,
        destination_netuid: crate::types::NetUid,
        amount: crate::types::TaoBalance,
    },
    CollateralLocked {
        netuid: crate::types::NetUid,
        hotkey: crate::types::AccountId32,
        locked: crate::types::AlphaBalance,
        total_locked: crate::types::AlphaBalance,
    },
    MinCollateralSet {
        netuid: crate::types::NetUid,
        hotkey: crate::types::AccountId32,
        min_locked: crate::types::AlphaBalance,
    },
    LiquidAlphaConsensusModeSet(crate::types::NetUid, crate::types::ConsensusMode),
    BetaBaselineStamped {
        hotkey: crate::types::AccountId32,
    },
    BasketAlphaWrittenOff {
        hotkey: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        alpha: crate::types::AlphaBalance,
    },
    SubnetLeaseDividendSkipped {
        lease_id: u32,
        contributor: crate::types::AccountId32,
        alpha: crate::types::AlphaBalance,
    },
    SharePoolDenominatorReconciled {
        hotkey: crate::types::AccountId32,
        netuid: crate::types::NetUid,
    },
    BasketSwapped {
        hotkey: crate::types::AccountId32,
        origin_netuid: crate::types::NetUid,
        destination_netuid: crate::types::NetUid,
        alpha_sold: crate::types::AlphaBalance,
        tao_mid: crate::types::TaoBalance,
        alpha_bought: crate::types::AlphaBalance,
    },
    BasketClaimDustSkipped {
        hotkey: crate::types::AccountId32,
        coldkey: crate::types::AccountId32,
        rows: u32,
        forfeited_tao_est: crate::types::TaoBalance,
    },
    NetworkRegistrationCancelled {
        coldkey: crate::types::AccountId32,
        hotkey: crate::types::AccountId32,
        lock_id: u32,
        error: crate::types::DispatchError,
    },
    EpochConsensusSet(crate::types::NetUid, crate::types::EpochConsensus),
    NullUidsPruningProgress {
        netuid: crate::types::NetUid,
        target: u16,
        remaining: u16,
        removed: u16,
        cleared_commits: u32,
    },
    RejectStakingHotkeyGrowthUpdated {
        coldkey: crate::types::AccountId32,
        enabled: bool,
    },
    HotkeySwapStakeRetained {
        coldkey: crate::types::AccountId32,
        old_hotkey: crate::types::AccountId32,
        new_hotkey: crate::types::AccountId32,
        netuid: crate::types::NetUid,
    },
    SubnetEmissionWeightsSet {
        netuid: crate::types::NetUid,
        weights: crate::cursor::Cursor<'a, u64>,
    },
    TaoUsdPriceFed {
        price: u64,
    },
    GammaMinted {
        netuid: crate::types::NetUid,
        coldkey: crate::types::AccountId32,
        hotkey: crate::types::AccountId32,
        daily_spend_cap: Option<crate::types::GammaBalance>,
        tao: crate::types::TaoBalance,
        alpha: crate::types::AlphaBalance,
        value: crate::types::TaoBalance,
        gamma: crate::types::GammaBalance,
    },
    GammaMoved {
        netuid: crate::types::NetUid,
        coldkey: crate::types::AccountId32,
        origin_hotkey: crate::types::AccountId32,
        destination_hotkey: crate::types::AccountId32,
        amount: crate::types::GammaBalance,
    },
    GammaDepositClosed {
        netuid: crate::types::NetUid,
        coldkey: crate::types::AccountId32,
        hotkey: crate::types::AccountId32,
    },
    GammaDepositSpenderSet {
        netuid: crate::types::NetUid,
        coldkey: crate::types::AccountId32,
        hotkey: crate::types::AccountId32,
        spender: crate::types::AccountId32,
    },
    GammaDepositDailySpendCapSet {
        netuid: crate::types::NetUid,
        coldkey: crate::types::AccountId32,
        hotkey: crate::types::AccountId32,
        daily_spend_cap: Option<crate::types::GammaBalance>,
    },
    GammaSpent {
        netuid: crate::types::NetUid,
        hotkey: crate::types::AccountId32,
        service: crate::types::AccountId32,
        amount: crate::types::GammaBalance,
    },
    GammaSpendSkipped {
        netuid: crate::types::NetUid,
        hotkey: crate::types::AccountId32,
        spender: crate::types::AccountId32,
        amount: crate::types::GammaBalance,
        reference: [u8; 32],
        reason: crate::types::DispatchError,
    },
    ServiceSet {
        netuid: crate::types::NetUid,
        hotkey: crate::types::AccountId32,
        url: &'a [u8],
    },
    ServiceRemoved {
        netuid: crate::types::NetUid,
        hotkey: crate::types::AccountId32,
    },
    SubnetGammaEmissionSet {
        netuid: crate::types::NetUid,
        shares: crate::cursor::Cursor<'a, (crate::types::NetUid, u64)>,
    },
    GammaEmissionMinted {
        netuid: crate::types::NetUid,
        target: crate::types::NetUid,
        coldkey: crate::types::AccountId32,
        hotkey: crate::types::AccountId32,
        alpha_sold: crate::types::AlphaBalance,
        tao: crate::types::TaoBalance,
        alpha: crate::types::AlphaBalance,
        value: crate::types::TaoBalance,
        gamma: crate::types::GammaBalance,
    },
    MaxTimelockedCommitsPerHotkeySet(crate::types::NetUid, u8),
    MechWeightDelegateSet {
        netuid: crate::types::NetUid,
        mecid: crate::types::MechId,
        hotkey: crate::types::AccountId32,
        delegate: Option<crate::types::AccountId32>,
    },
    GammaDeposited {
        netuid: crate::types::NetUid,
        coldkey: crate::types::AccountId32,
        hotkey: crate::types::AccountId32,
        daily_spend_cap: Option<crate::types::GammaBalance>,
        amount: crate::types::GammaBalance,
    },
    GammaWithdrawn {
        netuid: crate::types::NetUid,
        coldkey: crate::types::AccountId32,
        hotkey: crate::types::AccountId32,
        amount: crate::types::GammaBalance,
    },
    GammaTransferred {
        netuid: crate::types::NetUid,
        origin_coldkey: crate::types::AccountId32,
        destination_coldkey: crate::types::AccountId32,
        origin_hotkey: Option<crate::types::AccountId32>,
        destination_hotkey: Option<crate::types::AccountId32>,
        amount: crate::types::GammaBalance,
    },
    HotkeyDisassociated {
        coldkey: crate::types::AccountId32,
        hotkey: crate::types::AccountId32,
    },
    PoolLiquidityTaxBpsSet {
        bps: u16,
    },
    PoolLiquidityTaxed {
        netuid: crate::types::NetUid,
        start_block: u64,
        end_block: u64,
        tao_burned: crate::types::TaoBalance,
        alpha_burned: crate::types::AlphaBalance,
    },
    StakerYieldHalfLifeBlocksSet {
        blocks: u64,
    },
    TaoRemovalModeSet {
        mode: crate::types::TaoRemovalMode,
    },
    StakerYieldSample {
        netuid: crate::types::NetUid,
        paid: crate::types::AlphaBalance,
        stake: crate::types::AlphaBalance,
        instant_bps: u32,
        ema_bps: u32,
    },
    LendingBuyLongLockReduced {
        coldkey: crate::types::AccountId32,
        hotkey: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        amount: crate::types::AlphaBalance,
    },
    SubnetOwnerRemark {
        netuid: crate::types::NetUid,
        owner: crate::types::AccountId32,
        remark: &'a [u8],
    },
    BasketRedeemed {
        hotkey: crate::types::AccountId32,
        coldkey: crate::types::AccountId32,
        shares: u64,
        tao: crate::types::TaoBalance,
        remaining_shares: u64,
    },
    ColdkeySwapAllowedFromSet {
        destination_coldkey: crate::types::AccountId32,
        source_coldkey: Option<crate::types::AccountId32>,
    },
}

/// `subtensor_runtime_common::currency::AlphaBalance`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AlphaBalance(pub u64);

impl From<u64> for AlphaBalance {
    fn from(value: u64) -> Self {
        Self(value)
    }
}

impl From<AlphaBalance> for u64 {
    fn from(value: AlphaBalance) -> Self {
        value.0
    }
}

/// `sp_arithmetic::per_things::PerU16`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PerU16(pub u16);

impl From<u16> for PerU16 {
    fn from(value: u16) -> Self {
        Self(value)
    }
}

impl From<PerU16> for u16 {
    fn from(value: PerU16) -> Self {
        value.0
    }
}

/// `substrate_fixed::FixedU128`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SubstrateFixedU128 {
    pub bits: u128,
}

/// `pallet_subtensor::pallet::SubnetIdentityV3`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SubnetIdentityV3<'a> {
    pub subnet_name: &'a [u8],
    pub github_repo: &'a [u8],
    pub subnet_contact: &'a [u8],
    pub subnet_url: &'a [u8],
    pub discord: &'a [u8],
    pub description: &'a [u8],
    pub logo_url: &'a [u8],
    pub additional: &'a [u8],
}

/// `pallet_subtensor::pallet::ConsensusMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ConsensusMode {
    Current = 0,
    Previous = 1,
    Auto = 2,
}

/// `pallet_subtensor::pallet::EpochConsensus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum EpochConsensus {
    Yuma = 0,
    Null = 1,
}

/// `subtensor_runtime_common::currency::GammaBalance`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GammaBalance(pub u64);

impl From<u64> for GammaBalance {
    fn from(value: u64) -> Self {
        Self(value)
    }
}

impl From<GammaBalance> for u64 {
    fn from(value: GammaBalance) -> Self {
        value.0
    }
}

/// `subtensor_runtime_common::MechId`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MechId(pub u8);

impl From<u8> for MechId {
    fn from(value: u8) -> Self {
        Self(value)
    }
}

impl From<MechId> for u8 {
    fn from(value: MechId) -> Self {
        value.0
    }
}

/// `pallet_subtensor::pallet::TaoRemovalMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TaoRemovalMode {
    Burn = 0,
    Recycle = 1,
}

/// `pallet_subtensor_utility::pallet::Event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubtensorUtilityEvent {
    BatchInterrupted { index: u32, error: crate::types::DispatchError },
    BatchCompleted,
    BatchCompletedWithErrors,
    ItemCompleted,
    ItemFailed { error: crate::types::DispatchError },
    DispatchedAs { result: Result<(), crate::types::DispatchError> },
    IfElseMainSuccess,
    IfElseFallbackCalled { main_error: crate::types::DispatchError },
}

/// `pallet_sudo::pallet::Event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SudoEvent {
    Sudid { sudo_result: Result<(), crate::types::DispatchError> },
    KeyChanged { old: Option<crate::types::AccountId32>, new: crate::types::AccountId32 },
    KeyRemoved,
    SudoAsDone { sudo_result: Result<(), crate::types::DispatchError> },
}

/// `pallet_multisig::pallet::Event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultisigEvent {
    NewMultisig {
        approving: crate::types::AccountId32,
        multisig: crate::types::AccountId32,
        call_hash: [u8; 32],
    },
    MultisigApproval {
        approving: crate::types::AccountId32,
        timepoint: crate::types::Timepoint,
        multisig: crate::types::AccountId32,
        call_hash: [u8; 32],
    },
    MultisigExecuted {
        approving: crate::types::AccountId32,
        timepoint: crate::types::Timepoint,
        multisig: crate::types::AccountId32,
        call_hash: [u8; 32],
        result: Result<(), crate::types::DispatchError>,
    },
    MultisigCancelled {
        cancelling: crate::types::AccountId32,
        timepoint: crate::types::Timepoint,
        multisig: crate::types::AccountId32,
        call_hash: [u8; 32],
    },
    DepositPoked {
        who: crate::types::AccountId32,
        call_hash: [u8; 32],
        old_deposit: crate::types::TaoBalance,
        new_deposit: crate::types::TaoBalance,
    },
}

/// `pallet_multisig::Timepoint`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Timepoint {
    pub height: u32,
    pub index: u32,
}

/// `pallet_preimage::pallet::Event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreimageEvent {
    Noted { hash: crate::types::H256 },
    Requested { hash: crate::types::H256 },
    Cleared { hash: crate::types::H256 },
}

/// `pallet_scheduler::pallet::Event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchedulerEvent {
    Scheduled {
        when: u32,
        index: u32,
    },
    Canceled {
        when: u32,
        index: u32,
    },
    Dispatched {
        task: (u32, u32),
        id: Option<[u8; 32]>,
        result: Result<(), crate::types::DispatchError>,
    },
    RetrySet {
        task: (u32, u32),
        id: Option<[u8; 32]>,
        period: u32,
        retries: u8,
    },
    RetryCancelled {
        task: (u32, u32),
        id: Option<[u8; 32]>,
    },
    CallUnavailable {
        task: (u32, u32),
        id: Option<[u8; 32]>,
    },
    PeriodicFailed {
        task: (u32, u32),
        id: Option<[u8; 32]>,
    },
    RetryFailed {
        task: (u32, u32),
        id: Option<[u8; 32]>,
    },
    PermanentlyOverweight {
        task: (u32, u32),
        id: Option<[u8; 32]>,
    },
    AgendaIncomplete {
        when: u32,
    },
}

/// `pallet_subtensor_proxy::pallet::Event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubtensorProxyEvent {
    ProxyExecuted {
        result: Result<(), crate::types::DispatchError>,
    },
    PureCreated {
        pure: crate::types::AccountId32,
        who: crate::types::AccountId32,
        proxy_type: crate::types::ProxyType,
        disambiguation_index: u16,
    },
    PureKilled {
        pure: crate::types::AccountId32,
        spawner: crate::types::AccountId32,
        proxy_type: crate::types::ProxyType,
        disambiguation_index: u16,
    },
    Announced {
        real: crate::types::AccountId32,
        proxy: crate::types::AccountId32,
        call_hash: crate::types::H256,
    },
    ProxyAdded {
        delegator: crate::types::AccountId32,
        delegatee: crate::types::AccountId32,
        proxy_type: crate::types::ProxyType,
        delay: u32,
    },
    ProxyRemoved {
        delegator: crate::types::AccountId32,
        delegatee: crate::types::AccountId32,
        proxy_type: crate::types::ProxyType,
        delay: u32,
    },
    DepositPoked {
        who: crate::types::AccountId32,
        kind: crate::types::DepositKind,
        old_deposit: crate::types::TaoBalance,
        new_deposit: crate::types::TaoBalance,
    },
    RealPaysFeeSet {
        real: crate::types::AccountId32,
        delegate: crate::types::AccountId32,
        pays_fee: bool,
    },
}

/// `subtensor_runtime_common::proxy::ProxyType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ProxyType {
    Any = 0,
    Owner = 1,
    NonCritical = 2,
    NonTransfer = 3,
    Senate = 4,
    NonFungible = 5,
    Triumvirate = 6,
    Governance = 7,
    Staking = 8,
    Registration = 9,
    Transfer = 10,
    SmallTransfer = 11,
    RootWeights = 12,
    ChildKeys = 13,
    SudoUncheckedSetCode = 14,
    SwapHotkey = 15,
    SubnetLeaseBeneficiary = 16,
    RootClaim = 17,
    BasketTrading = 18,
    Validate = 19,
    Weights = 20,
    Lock = 21,
    GammaSpend = 22,
    Lending = 23,
}

/// `pallet_subtensor_proxy::DepositKind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum DepositKind {
    Proxies = 0,
    Announcements = 1,
}

/// `pallet_commitments::pallet::Event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitmentsEvent {
    Commitment {
        netuid: crate::types::NetUid,
        who: crate::types::AccountId32,
    },
    TimelockCommitment {
        netuid: crate::types::NetUid,
        who: crate::types::AccountId32,
        reveal_round: u64,
    },
    CommitmentRevealed {
        netuid: crate::types::NetUid,
        who: crate::types::AccountId32,
    },
    CommitmentRevealFailed {
        netuid: crate::types::NetUid,
        who: crate::types::AccountId32,
        reveal_round: u64,
        error: crate::types::RevealFailure,
    },
    CommitmentBurned {
        netuid: crate::types::NetUid,
        mecid: crate::types::MechId,
        channel: u8,
        hotkey: crate::types::AccountId32,
        coldkey: crate::types::AccountId32,
        tao: crate::types::TaoBalance,
        alpha_recycled: crate::types::AlphaBalance,
        new_price: crate::types::TaoBalance,
        seq: u64,
        content_hash: [u8; 32],
    },
    ChannelCommitmentRevealed {
        netuid: crate::types::NetUid,
        mecid: crate::types::MechId,
        channel: u8,
        hotkey: crate::types::AccountId32,
    },
}

/// `pallet_commitments::types::RevealFailure`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum RevealFailure {
    SignatureDeserialize = 0,
    CiphertextDeserialize = 1,
    Decrypt = 2,
    EmptyPlaintext = 3,
    PulseExpired = 4,
    RoundMismatch = 5,
}

/// `pallet_admin_utils::pallet::Event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdminUtilsEvent<'a> {
    PrecompileUpdated {
        precompile_id: crate::types::PrecompileEnum,
        enabled: bool,
    },
    Yuma3EnableToggled {
        netuid: crate::types::NetUid,
        enabled: bool,
    },
    BondsResetToggled {
        netuid: crate::types::NetUid,
        enabled: bool,
    },
    BurnHalfLifeSet {
        netuid: crate::types::NetUid,
        burn_half_life: u16,
    },
    BurnIncreaseMultSet {
        netuid: crate::types::NetUid,
        burn_increase_mult: crate::types::SubstrateFixedU128,
    },
    SubnetEmissionEnabledSet {
        netuid: crate::types::NetUid,
        enabled: bool,
    },
    CollateralLockShareSet {
        netuid: crate::types::NetUid,
        lock_share: u16,
    },
    CollateralDrainRatioSet {
        netuid: crate::types::NetUid,
        drain_ratio: crate::types::SubstrateFixedU128,
    },
    BasketConcentrationCapSet {
        cap: u16,
    },
    BasketTradingToggled {
        enabled: bool,
    },
    BasketTradingFrozenSet {
        hotkey: crate::types::AccountId32,
        frozen: bool,
    },
    BasketDailyTurnoverCapSet {
        cap: u16,
    },
    BasketLiquidityCapSet {
        cap: u16,
    },
    BasketClaimDustSet {
        row_cap_rao: u64,
        row_bps: u16,
        slice_rao: u64,
        forfeit_cap_rao: u64,
    },
    BasketMinTradeTaoSet {
        min_trade_rao: u64,
    },
    HashedAccountsToggled {
        enabled: bool,
    },
    TaoUsdPriceOracleSet {
        oracle: Option<crate::types::AccountId32>,
    },
    SubnetGammaEnabledSet {
        netuid: crate::types::NetUid,
        enabled: bool,
    },
    GammaEnabledSet {
        enabled: bool,
    },
    HashedAccountRegistrationDepositSet {
        value: crate::types::TaoBalance,
    },
    SubnetGammaEmissionWhitelistedSet {
        netuid: crate::types::NetUid,
        whitelisted: bool,
    },
    BasketTradeMaxSlippageBpsSet {
        bps: u16,
    },
    BasketTradeRefillBlocksSet {
        blocks: u64,
    },
    BasketTradePriceReferenceSet {
        reference: crate::types::BasketTradePriceReference,
    },
    SubnetEmissionWeightsRateLimitSet {
        rate_limit: u64,
    },
    PqAuthorityRegistered {
        account: crate::types::AccountId32,
        aura: crate::types::PqAuthorityId<'a>,
        grandpa: crate::types::PqAuthorityId<'a>,
    },
    PqConsensusActivated {
        aura_from_slot: crate::types::Slot,
        grandpa_from_set_id: u64,
        grandpa_change_delay: u32,
    },
    PqConsensusActivationCancelled,
    PqConsensusForceActivated {
        aura_from_slot: crate::types::Slot,
        grandpa_from_set_id: u64,
        grandpa_change_delay: u32,
        median_last_finalized: u32,
    },
    PqAuthorityRegistrationsCleared,
    PqAuthorityRemoved {
        aura: crate::types::PqAuthorityId<'a>,
    },
    CommitBurnConfigSet {
        netuid: crate::types::NetUid,
        mecid: crate::types::MechId,
        channel: u8,
    },
    FlowDecayRateSet {
        blocks: u64,
    },
    FlowMaturityRateSet {
        value: u64,
    },
    FlowCoverCapBpsSet {
        value: u64,
    },
    FlowShortMinHoldSet {
        value: u64,
    },
    FlowPendingCoverBpsSet {
        value: u64,
    },
    FlowBurnBonusBpsSet {
        value: u64,
    },
    FlowGateTemperatureSet {
        value: crate::types::SubstrateFixedU128,
    },
    FlowPriceMaturityLambdaSet {
        value: crate::types::SubstrateFixedU128,
    },
    PriceGateEnabledSet {
        enabled: bool,
    },
    FlowLockBonusBpsSet {
        value: u64,
    },
    FlowPriceLiquidityKSet {
        value: u64,
    },
}

/// `pallet_admin_utils::pallet::PrecompileEnum`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PrecompileEnum {
    BalanceTransfer = 0,
    Staking = 1,
    Subnet = 2,
    Metagraph = 3,
    Neuron = 4,
    UidLookup = 5,
    Alpha = 6,
    Crowdloan = 7,
    Proxy = 8,
    Leasing = 9,
    AddressMapping = 10,
    VotingPower = 11,
    AccountBalance = 12,
    Scheduler = 13,
    Drand = 14,
    Timestamp = 15,
    RuntimeConfiguration = 16,
    PrecompileRegistry = 17,
    Gamma = 18,
}

/// `pallet_subtensor::pallet::BasketTradePriceReference`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum BasketTradePriceReference {
    SpotOnly = 0,
    StrictestEmaAndSpot = 1,
}

/// `sp_consensus_slots::Slot`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Slot(pub u64);

impl From<u64> for Slot {
    fn from(value: u64) -> Self {
        Self(value)
    }
}

impl From<Slot> for u64 {
    fn from(value: Slot) -> Self {
        value.0
    }
}

/// `pallet_safe_mode::pallet::Event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SafeModeEvent {
    Entered { until: u32 },
    Extended { until: u32 },
    Exited { reason: crate::types::SafeModeExitReason },
    DepositPlaced { account: crate::types::AccountId32, amount: crate::types::TaoBalance },
    DepositReleased { account: crate::types::AccountId32, amount: crate::types::TaoBalance },
    DepositSlashed { account: crate::types::AccountId32, amount: crate::types::TaoBalance },
    CannotDeposit,
    CannotRelease,
}

/// `pallet_safe_mode::pallet::ExitReason`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SafeModeExitReason {
    Timeout = 0,
    Force = 1,
}

/// `pallet_ethereum::pallet::Event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EthereumEvent<'a> {
    Executed {
        from: crate::types::H160,
        to: crate::types::H160,
        transaction_hash: crate::types::H256,
        exit_reason: crate::types::EvmCoreExitReason<'a>,
        extra_data: &'a [u8],
    },
}

/// `evm_core::error::ExitReason`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvmCoreExitReason<'a> {
    Succeed(crate::types::ExitSucceed),
    Error(crate::types::ExitError<'a>),
    Revert(crate::types::ExitRevert),
    Fatal(crate::types::ExitFatal<'a>),
}

/// `evm_core::error::ExitSucceed`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ExitSucceed {
    Stopped = 0,
    Returned = 1,
    Suicided = 2,
}

/// `evm_core::error::ExitError`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitError<'a> {
    StackUnderflow,
    StackOverflow,
    InvalidJump,
    InvalidRange,
    DesignatedInvalid,
    CallTooDeep,
    CreateCollision,
    CreateContractLimit,
    InvalidCode(crate::types::Opcode),
    OutOfOffset,
    OutOfGas,
    OutOfFund,
    PcUnderflow,
    CreateEmpty,
    Other(&'a str),
    MaxNonce,
}

/// `evm_core::opcode::Opcode`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Opcode(pub u8);

impl From<u8> for Opcode {
    fn from(value: u8) -> Self {
        Self(value)
    }
}

impl From<Opcode> for u8 {
    fn from(value: Opcode) -> Self {
        value.0
    }
}

/// `evm_core::error::ExitRevert`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ExitRevert {
    Reverted = 0,
}

/// `evm_core::error::ExitFatal`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitFatal<'a> {
    NotSupported,
    UnhandledInterrupt,
    CallErrorAsFatal(crate::types::ExitError<'a>),
    Other(&'a str),
}

/// `pallet_evm::pallet::Event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvmEvent<'a> {
    Log { log: crate::types::Log<'a> },
    Created { address: crate::types::H160 },
    CreatedFailed { address: crate::types::H160 },
    Executed { address: crate::types::H160 },
    ExecutedFailed { address: crate::types::H160 },
}

/// `ethereum::log::Log`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Log<'a> {
    pub address: crate::types::H160,
    pub topics: crate::cursor::Cursor<'a, crate::types::H256>,
    pub data: &'a [u8],
}

/// `pallet_base_fee::pallet::Event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaseFeeEvent {
    NewBaseFeePerGas { fee: crate::types::U256 },
    BaseFeeOverflow,
    NewElasticity { elasticity: crate::types::Permill },
}

/// `sp_arithmetic::per_things::Permill`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Permill(pub u32);

impl From<u32> for Permill {
    fn from(value: u32) -> Self {
        Self(value)
    }
}

impl From<Permill> for u32 {
    fn from(value: Permill) -> Self {
        value.0
    }
}

/// `pallet_drand::pallet::Event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrandEvent<'a> {
    BeaconConfigChanged,
    NewPulse { rounds: crate::cursor::Cursor<'a, u64> },
    SetOldestStoredRound(u64),
}

/// `pallet_crowdloan::pallet::Event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrowdloanEvent {
    Created {
        crowdloan_id: u32,
        creator: crate::types::AccountId32,
        end: u32,
        cap: crate::types::TaoBalance,
    },
    Contributed {
        crowdloan_id: u32,
        contributor: crate::types::AccountId32,
        amount: crate::types::TaoBalance,
    },
    Withdrew {
        crowdloan_id: u32,
        contributor: crate::types::AccountId32,
        amount: crate::types::TaoBalance,
    },
    PartiallyRefunded {
        crowdloan_id: u32,
    },
    AllRefunded {
        crowdloan_id: u32,
    },
    Finalized {
        crowdloan_id: u32,
    },
    Dissolved {
        crowdloan_id: u32,
    },
    MinContributionUpdated {
        crowdloan_id: u32,
        new_min_contribution: crate::types::TaoBalance,
    },
    EndUpdated {
        crowdloan_id: u32,
        new_end: u32,
    },
    CapUpdated {
        crowdloan_id: u32,
        new_cap: crate::types::TaoBalance,
    },
    MaxContributionUpdated {
        crowdloan_id: u32,
        new_max_contribution: Option<crate::types::TaoBalance>,
    },
}

/// `pallet_subtensor_swap::pallet::pallet::Event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubtensorSwapEvent {
    FeeRateSet { netuid: crate::types::NetUid, rate: u16 },
    DefaultFeeRateSet { rate: u16 },
}

/// `pallet_contracts::pallet::Event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContractsEvent<'a> {
    Instantiated {
        deployer: crate::types::AccountId32,
        contract: crate::types::AccountId32,
    },
    Terminated {
        contract: crate::types::AccountId32,
        beneficiary: crate::types::AccountId32,
    },
    CodeStored {
        code_hash: crate::types::H256,
        deposit_held: crate::types::TaoBalance,
        uploader: crate::types::AccountId32,
    },
    ContractEmitted {
        contract: crate::types::AccountId32,
        data: &'a [u8],
    },
    CodeRemoved {
        code_hash: crate::types::H256,
        deposit_released: crate::types::TaoBalance,
        remover: crate::types::AccountId32,
    },
    ContractCodeUpdated {
        contract: crate::types::AccountId32,
        new_code_hash: crate::types::H256,
        old_code_hash: crate::types::H256,
    },
    Called {
        caller: crate::types::Origin,
        contract: crate::types::AccountId32,
    },
    DelegateCalled {
        contract: crate::types::AccountId32,
        code_hash: crate::types::H256,
    },
    StorageDepositTransferredAndHeld {
        from: crate::types::AccountId32,
        to: crate::types::AccountId32,
        amount: crate::types::TaoBalance,
    },
    StorageDepositTransferredAndReleased {
        from: crate::types::AccountId32,
        to: crate::types::AccountId32,
        amount: crate::types::TaoBalance,
    },
}

/// `pallet_contracts::Origin`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    Root,
    Signed(crate::types::AccountId32),
}

/// `pallet_shield::pallet::Event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShieldEvent {
    EncryptedSubmitted { id: crate::types::H256, who: crate::types::AccountId32 },
    ExtrinsicStored { index: u32, who: crate::types::AccountId32 },
    ExtrinsicDecodeFailed { index: u32 },
    ExtrinsicDispatchFailed { index: u32, error: crate::types::DispatchError },
    ExtrinsicDispatched { index: u32 },
    ExtrinsicExpired { index: u32 },
    ExtrinsicPostponed { index: u32 },
    MaxPendingExtrinsicsNumberSet { value: u32 },
    OnInitializeWeightSet { value: u64 },
    ExtrinsicLifetimeSet { value: u32 },
    MaxExtrinsicWeightSet { value: u64 },
    ExtrinsicWeightExceeded { index: u32 },
}

/// `pallet_limit_orders::pallet::Event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LimitOrdersEvent {
    OrderExecuted {
        order_id: crate::types::H256,
        signer: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        order_type: crate::types::OrderType,
        amount_in: u64,
        amount_out: u64,
    },
    OrderSkipped {
        order_id: crate::types::H256,
        reason: crate::types::DispatchError,
    },
    OrderCancelled {
        order_id: crate::types::H256,
        signer: crate::types::AccountId32,
    },
    GroupExecutionSummary {
        netuid: crate::types::NetUid,
        net_side: crate::types::OrderSide,
        net_amount: u64,
        actual_out: u64,
        executed_count: u32,
    },
    LimitOrdersPalletStatusChanged {
        enabled: bool,
    },
    LinkedOutputRecorded {
        order_id: crate::types::H256,
        signer: crate::types::AccountId32,
        asset: crate::types::LinkedAsset,
        total: u64,
        expires_at: u64,
    },
    LinkedOutputConsumed {
        provider: crate::types::H256,
        consumer: crate::types::H256,
        amount: u64,
        undrawn: u64,
    },
    LinkedOutputPruned {
        order_id: crate::types::H256,
        total: u64,
    },
    OrderApproved {
        order_id: crate::types::H256,
        signer: crate::types::AccountId32,
        nonce: u64,
    },
}

/// `pallet_limit_orders::OrderType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum OrderType {
    LimitBuy = 0,
    TakeProfit = 1,
    StopLoss = 2,
}

/// `pallet_limit_orders::OrderSide`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum OrderSide {
    Buy = 0,
    Sell = 1,
}

/// `pallet_limit_orders::v2::LinkedAsset`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkedAsset {
    Tao,
    Alpha { netuid: crate::types::NetUid, hotkey: crate::types::AccountId32 },
}

/// `pallet_hashed_accounts::pallet::Event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HashedAccountsEvent {
    Registered {
        account: crate::types::AccountId32,
        sponsor: crate::types::AccountId32,
        deposit: crate::types::TaoBalance,
    },
    RegisteredMlDsa {
        account: crate::types::AccountId32,
        sponsor: crate::types::AccountId32,
        deposit: crate::types::TaoBalance,
    },
    DerivedProtected {
        account: crate::types::AccountId32,
        sponsor: crate::types::AccountId32,
        deposit: crate::types::TaoBalance,
    },
}

/// `pallet_pq_keys::pallet::Event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PqKeysEvent {
    PqKeyBound {
        account: crate::types::AccountId32,
        scheme: crate::types::PqScheme,
    },
    PqH160Bound {
        address: crate::types::H160,
        account: crate::types::AccountId32,
        scheme: crate::types::PqScheme,
    },
    EcFreezeChanged {
        frozen: bool,
    },
    PqCommitmentBound {
        account: crate::types::AccountId32,
        commitment: crate::types::KeyCommitment,
    },
    PqH160CommitmentBound {
        address: crate::types::H160,
        account: crate::types::AccountId32,
        commitment: crate::types::KeyCommitment,
    },
    PqKeyRevealed {
        account: crate::types::AccountId32,
        scheme: crate::types::PqScheme,
    },
    PqH160KeyRevealed {
        address: crate::types::H160,
        account: crate::types::AccountId32,
        scheme: crate::types::PqScheme,
    },
    PqKeyRecovered {
        account: crate::types::AccountId32,
        scheme: crate::types::PqScheme,
    },
    PqH160Recovered {
        address: crate::types::H160,
        account: crate::types::AccountId32,
        scheme: crate::types::PqScheme,
    },
    AccountMigrated {
        account: crate::types::AccountId32,
        scheme: crate::types::Scheme,
        initial_commitment: [u8; 32],
    },
    H160Migrated {
        address: crate::types::H160,
        account: crate::types::AccountId32,
        scheme: crate::types::Scheme,
        initial_commitment: [u8; 32],
    },
}

/// `pallet_pq_keys::PqScheme`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PqScheme {
    MlDsa65 = 0,
    SlhDsaShake128S = 1,
    MlDsa44 = 2,
}

/// `pallet_pq_keys::KeyCommitment`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyCommitment {
    pub alg: crate::types::KeyAlg,
    pub hash: crate::types::H256,
}

/// `pallet_pq_keys::KeyAlg`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum KeyAlg {
    P384Rolling = 0,
    MlDsa65 = 1,
    SlhDsaShake128S = 2,
    MlDsa44 = 3,
}

/// `subtensor_hashed::Scheme`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Scheme {
    Sr25519 = 1,
    Ed25519 = 3,
}

/// `pallet_lending::pallet::Event`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LendingEvent {
    IsShortingEnabledSet {
        enabled: bool,
    },
    ShortParamsSet {
        old: crate::types::ShortParams,
        new: crate::types::ShortParams,
    },
    LendingParamsSet {
        old: crate::types::LendingParams,
        new: crate::types::LendingParams,
    },
    PositionOpened {
        who: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        q: u64,
        proceeds: u64,
        collateral: u64,
    },
    PositionClosed {
        who: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        alpha: u64,
        cost: u64,
        refund: u64,
    },
    InterestCharged {
        who: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        tao: u64,
        rate_bps: u32,
    },
    ShortDefaulted {
        who: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        alpha_bought: u64,
        tao_spent: u64,
        tao_to_pool: u64,
        residual_alpha: u64,
        residual_burned: u64,
    },
    ShortExpired {
        who: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        alpha_bought: u64,
        tao_spent: u64,
        refund: u64,
    },
    ShortOverdue {
        who: crate::types::AccountId32,
        netuid: crate::types::NetUid,
    },
    ShortSettledOnDissolution {
        who: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        price: crate::types::SubstrateFixedU128,
        paid: u64,
        refund: u64,
    },
    PositionRekeyed {
        old: crate::types::AccountId32,
        new: crate::types::AccountId32,
        netuid: crate::types::NetUid,
    },
    IsLongingEnabledSet {
        enabled: bool,
    },
    IsBuyLongingEnabledSet {
        enabled: bool,
    },
    BuyLongOpened {
        who: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        lifted_tao: u64,
        lifted_alpha: u64,
        collateral_locked: u64,
        alpha_bought: u64,
    },
    BuyLongClosed {
        who: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        lifted_tao: u64,
        alpha_sold: u64,
        collateral_returned: u64,
        interest_burned: u64,
    },
    BuyLongDefaulted {
        who: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        lifted_tao: u64,
        lifted_alpha: u64,
        alpha_kept: u64,
        alpha_refunded: u64,
        tao_burned: u64,
    },
    BuyLongExpired {
        who: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        lifted_tao: u64,
        lifted_alpha: u64,
        alpha_kept: u64,
        alpha_refunded: u64,
        tao_burned: u64,
    },
    LongParamsSet {
        old: crate::types::LongParams,
        new: crate::types::LongParams,
    },
    ShortFundingSet {
        kind: crate::types::ShortKind,
    },
    ShortYieldPerRootProportionSet {
        old: u32,
        new: u32,
    },
    LongYieldPerRootProportionSet {
        old: u32,
        new: u32,
    },
    ShortLifted {
        who: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        lifted_tao: u64,
        lifted_alpha: u64,
    },
    ShortLiftReturned {
        who: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        lifted_tao: u64,
        alpha_returned: u64,
    },
    CollateralReturnedToOwnerHotkey {
        who: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        hotkey: crate::types::AccountId32,
        owner_hotkey: crate::types::AccountId32,
        alpha: u64,
    },
    CollateralReturnRefused {
        who: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        hotkey: crate::types::AccountId32,
    },
    LongOpened {
        who: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        lifted_tao: u64,
        lifted_alpha: u64,
        collateral: u64,
    },
    LongClosed {
        who: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        lifted_tao: u64,
        lifted_alpha: u64,
        interest_burned: u64,
        collateral_returned: u64,
    },
    LongInterestCharged {
        who: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        burned: u64,
        alpha_sold: u64,
        rate_bps: u32,
    },
    LongDefaulted {
        who: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        lifted_tao: u64,
        lifted_alpha: u64,
        alpha_kept: u64,
        alpha_refunded: u64,
        tao_burned: u64,
    },
    LongExpired {
        who: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        lifted_tao: u64,
        lifted_alpha: u64,
        alpha_kept: u64,
        alpha_refunded: u64,
        tao_burned: u64,
    },
    LongSettledOnDissolution {
        who: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        price: crate::types::SubstrateFixedU128,
        paid: u64,
        refund: u64,
    },
    ShortSqueezeBurned {
        who: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        tao: u64,
    },
    ShortRootCollateralLocked {
        who: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        hotkey: crate::types::AccountId32,
        locked: u64,
    },
    ShortRootCollateralDrawn {
        who: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        hotkey: crate::types::AccountId32,
        drawn: u64,
    },
    ShortRootCollateralReleased {
        who: crate::types::AccountId32,
        netuid: crate::types::NetUid,
        hotkey: crate::types::AccountId32,
        released: u64,
    },
    MaxPositionsPerHolderSet {
        limit: u32,
    },
}

/// `pallet_lending::params::ShortParams`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShortParams {
    pub cover_bps: u32,
    pub max_short_share_bps: u32,
    pub max_short_duration_blocks: u32,
}

/// `pallet_lending::params::LendingParams`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LendingParams {
    pub min_notional: u64,
    pub apr_bps: u32,
    pub yield_margin_bps: u32,
    pub rate_cap_bps: u32,
    pub charge_interval_blocks: u32,
}

/// `pallet_lending::params::LongParams`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LongParams {
    pub dump_cover_bps: u32,
    pub max_long_share_bps: u32,
    pub max_long_duration_blocks: u32,
    pub apr_bps: u32,
    pub rate_cap_bps: u32,
}

/// `pallet_lending::types::ShortKind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ShortKind {
    Lift = 0,
    Mint = 1,
}

/// `frame_system::Phase`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    ApplyExtrinsic(u32),
    Finalization,
    Initialization,
}

/// `frame_system::LastRuntimeUpgradeInfo`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LastRuntimeUpgradeInfo<'a> {
    pub spec_version: u32,
    pub spec_name: &'a str,
}

/// `frame_system::CodeUpgradeAuthorization`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CodeUpgradeAuthorization {
    pub code_hash: crate::types::H256,
    pub check_version: bool,
}

/// `frame_system::limits::BlockWeights`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BlockWeights {
    pub base_block: crate::types::Weight,
    pub max_block: crate::types::Weight,
    pub per_class: crate::types::PerDispatchClassWeightsPerClass,
}

/// `frame_support::dispatch::PerDispatchClass`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PerDispatchClassWeightsPerClass {
    pub normal: crate::types::WeightsPerClass,
    pub operational: crate::types::WeightsPerClass,
    pub mandatory: crate::types::WeightsPerClass,
}

/// `frame_system::limits::WeightsPerClass`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WeightsPerClass {
    pub base_extrinsic: crate::types::Weight,
    pub max_extrinsic: Option<crate::types::Weight>,
    pub max_total: Option<crate::types::Weight>,
    pub reserved: Option<crate::types::Weight>,
}

/// `frame_system::limits::BlockLength`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BlockLength {
    pub max: crate::types::PerDispatchClassU32,
}

/// `frame_support::dispatch::PerDispatchClass`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PerDispatchClassU32 {
    pub normal: u32,
    pub operational: u32,
    pub mandatory: u32,
}

/// `sp_weights::RuntimeDbWeight`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RuntimeDbWeight {
    pub read: u64,
    pub write: u64,
}

/// `sp_version::RuntimeVersion`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RuntimeVersion<'a> {
    pub spec_name: &'a str,
    pub impl_name: &'a str,
    pub authoring_version: u32,
    pub spec_version: u32,
    pub impl_version: u32,
    pub apis: crate::cursor::Cursor<'a, ([u8; 8], u32)>,
    pub transaction_version: u32,
    pub system_version: u8,
}

/// `frame_system::pallet::Error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SystemError {
    InvalidSpecName = 0,
    SpecVersionNeedsToIncrease = 1,
    FailedToExtractRuntimeVersion = 2,
    NonDefaultComposite = 3,
    NonZeroRefCount = 4,
    CallFiltered = 5,
    MultiBlockMigrationsOngoing = 6,
    NothingAuthorized = 7,
    Unauthorized = 8,
}

/// `sp_consensus_grandpa::EquivocationProof`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpConsensusGrandpaEquivocationProof<'a> {
    pub set_id: u64,
    pub equivocation: crate::types::SpConsensusGrandpaEquivocation<'a>,
}

/// `sp_consensus_grandpa::Equivocation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpConsensusGrandpaEquivocation<'a> {
    Prevote(crate::types::FinalityGrandpaEquivocation<'a>),
    Precommit(crate::types::FinalityGrandpaEquivocation<'a>),
}

/// `finality_grandpa::Equivocation`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FinalityGrandpaEquivocation<'a> {
    pub round_number: u64,
    pub identity: crate::types::PqAuthorityId<'a>,
    pub first: (crate::types::Prevote, crate::types::AuthoritySignature<'a>),
    pub second: (crate::types::Prevote, crate::types::AuthoritySignature<'a>),
}

/// `finality_grandpa::Prevote`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Prevote {
    pub target_hash: crate::types::H256,
    pub target_number: u32,
}

/// `sp_consensus_grandpa::AuthoritySignature`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthoritySignature<'a> {
    Legacy(crate::types::SpConsensusGrandpaSignature),
    Slh(&'a [u8]),
    Ml(crate::types::PqAuthoritySignature<'a>),
}

/// `sp_consensus_grandpa::app::Signature`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpConsensusGrandpaSignature(pub [u8; 64]);

impl From<[u8; 64]> for SpConsensusGrandpaSignature {
    fn from(value: [u8; 64]) -> Self {
        Self(value)
    }
}

impl From<SpConsensusGrandpaSignature> for [u8; 64] {
    fn from(value: SpConsensusGrandpaSignature) -> Self {
        value.0
    }
}

/// `subtensor_pq_consensus::PqAuthoritySignature`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PqAuthoritySignature<'a> {
    pub scheme: crate::types::ConsensusSchemeId,
    pub signature: &'a [u8],
}

/// `finality_grandpa::Precommit`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Precommit {
    pub target_hash: crate::types::H256,
    pub target_number: u32,
}

/// `sp_core::Void`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Void {}

/// `sp_runtime::multiaddress::MultiAddress`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiAddress<'a> {
    Id(crate::types::AccountId32),
    Index,
    Raw(&'a [u8]),
    Address32([u8; 32]),
    Address20([u8; 20]),
}

/// `pallet_balances::types::AdjustmentDirection`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum AdjustmentDirection {
    Increase = 0,
    Decrease = 1,
}

/// `sp_arithmetic::per_things::Percent`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Percent(pub u8);

impl From<u8> for Percent {
    fn from(value: u8) -> Self {
        Self(value)
    }
}

impl From<Percent> for u8 {
    fn from(value: Percent) -> Self {
        value.0
    }
}

/// `node_subtensor_runtime::OriginCaller`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OriginCaller {
    System(crate::types::DispatchRawOrigin),
    Ethereum(crate::types::EthereumRawOrigin),
}

/// `frame_support::dispatch::RawOrigin`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DispatchRawOrigin {
    Root,
    Signed(crate::types::AccountId32),
    None,
    Authorized,
}

/// `pallet_ethereum::RawOrigin`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EthereumRawOrigin {
    EthereumTransaction(crate::types::H160),
}

/// `pallet_commitments::types::CommitmentInfo`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CommitmentInfo<'a> {
    pub fields: &'a [crate::types::Data<'a>],
}

/// `pallet_commitments::types::CommitmentInfo`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CommitmentInfoView<'a> {
    pub fields: crate::cursor::Cursor<'a, crate::types::Data<'a>>,
}

/// `pallet_commitments::types::Data`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Data<'a> {
    None,
    Raw0,
    Raw1([u8; 1]),
    Raw2([u8; 2]),
    Raw3([u8; 3]),
    Raw4([u8; 4]),
    Raw5([u8; 5]),
    Raw6([u8; 6]),
    Raw7([u8; 7]),
    Raw8([u8; 8]),
    Raw9([u8; 9]),
    Raw10([u8; 10]),
    Raw11([u8; 11]),
    Raw12([u8; 12]),
    Raw13([u8; 13]),
    Raw14([u8; 14]),
    Raw15([u8; 15]),
    Raw16([u8; 16]),
    Raw17([u8; 17]),
    Raw18([u8; 18]),
    Raw19([u8; 19]),
    Raw20([u8; 20]),
    Raw21([u8; 21]),
    Raw22([u8; 22]),
    Raw23([u8; 23]),
    Raw24([u8; 24]),
    Raw25([u8; 25]),
    Raw26([u8; 26]),
    Raw27([u8; 27]),
    Raw28([u8; 28]),
    Raw29([u8; 29]),
    Raw30([u8; 30]),
    Raw31([u8; 31]),
    Raw32([u8; 32]),
    Raw33([u8; 33]),
    Raw34([u8; 34]),
    Raw35([u8; 35]),
    Raw36([u8; 36]),
    Raw37([u8; 37]),
    Raw38([u8; 38]),
    Raw39([u8; 39]),
    Raw40([u8; 40]),
    Raw41([u8; 41]),
    Raw42([u8; 42]),
    Raw43([u8; 43]),
    Raw44([u8; 44]),
    Raw45([u8; 45]),
    Raw46([u8; 46]),
    Raw47([u8; 47]),
    Raw48([u8; 48]),
    Raw49([u8; 49]),
    Raw50([u8; 50]),
    Raw51([u8; 51]),
    Raw52([u8; 52]),
    Raw53([u8; 53]),
    Raw54([u8; 54]),
    Raw55([u8; 55]),
    Raw56([u8; 56]),
    Raw57([u8; 57]),
    Raw58([u8; 58]),
    Raw59([u8; 59]),
    Raw60([u8; 60]),
    Raw61([u8; 61]),
    Raw62([u8; 62]),
    Raw63([u8; 63]),
    Raw64([u8; 64]),
    Raw65([u8; 65]),
    Raw66([u8; 66]),
    Raw67([u8; 67]),
    Raw68([u8; 68]),
    Raw69([u8; 69]),
    Raw70([u8; 70]),
    Raw71([u8; 71]),
    Raw72([u8; 72]),
    Raw73([u8; 73]),
    Raw74([u8; 74]),
    Raw75([u8; 75]),
    Raw76([u8; 76]),
    Raw77([u8; 77]),
    Raw78([u8; 78]),
    Raw79([u8; 79]),
    Raw80([u8; 80]),
    Raw81([u8; 81]),
    Raw82([u8; 82]),
    Raw83([u8; 83]),
    Raw84([u8; 84]),
    Raw85([u8; 85]),
    Raw86([u8; 86]),
    Raw87([u8; 87]),
    Raw88([u8; 88]),
    Raw89([u8; 89]),
    Raw90([u8; 90]),
    Raw91([u8; 91]),
    Raw92([u8; 92]),
    Raw93([u8; 93]),
    Raw94([u8; 94]),
    Raw95([u8; 95]),
    Raw96([u8; 96]),
    Raw97([u8; 97]),
    Raw98([u8; 98]),
    Raw99([u8; 99]),
    Raw100([u8; 100]),
    Raw101([u8; 101]),
    Raw102([u8; 102]),
    Raw103([u8; 103]),
    Raw104([u8; 104]),
    Raw105([u8; 105]),
    Raw106([u8; 106]),
    Raw107([u8; 107]),
    Raw108([u8; 108]),
    Raw109([u8; 109]),
    Raw110([u8; 110]),
    Raw111([u8; 111]),
    Raw112([u8; 112]),
    Raw113([u8; 113]),
    Raw114([u8; 114]),
    Raw115([u8; 115]),
    Raw116([u8; 116]),
    Raw117([u8; 117]),
    Raw118([u8; 118]),
    Raw119([u8; 119]),
    Raw120([u8; 120]),
    Raw121([u8; 121]),
    Raw122([u8; 122]),
    Raw123([u8; 123]),
    Raw124([u8; 124]),
    Raw125([u8; 125]),
    Raw126([u8; 126]),
    Raw127([u8; 127]),
    Raw128([u8; 128]),
    BlakeTwo256([u8; 32]),
    Sha256([u8; 32]),
    Keccak256([u8; 32]),
    ShaThree256([u8; 32]),
    TimelockEncrypted { encrypted: &'a [u8], reveal_round: u64 },
    ResetBondsFlag,
    BigRaw(&'a [u8]),
    TimelockRevealFailed { encrypted: &'a [u8], reveal_round: u64 },
}

/// `sp_consensus_grandpa::app::Public`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SpConsensusGrandpaPublic(pub [u8; 32]);

impl From<[u8; 32]> for SpConsensusGrandpaPublic {
    fn from(value: [u8; 32]) -> Self {
        Self(value)
    }
}

impl From<SpConsensusGrandpaPublic> for [u8; 32] {
    fn from(value: SpConsensusGrandpaPublic) -> Self {
        value.0
    }
}

/// `pallet_subtensor::pallet::RecycleOrBurnEnum`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum RecycleOrBurnEnum {
    Burn = 0,
    Recycle = 1,
}

/// `substrate_fixed::FixedI128`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FixedI128 {
    pub bits: i128,
}

/// `pallet_subtensor::subnets::emission_weights::EmissionSlot`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmissionSlot {
    Burn,
    Recycle,
    Owner,
    Validator,
    Miner,
    Gamma { netuid: crate::types::NetUid },
}

/// `sp_arithmetic::fixed_point::FixedU128`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FixedPointFixedU128(pub u128);

impl From<u128> for FixedPointFixedU128 {
    fn from(value: u128) -> Self {
        Self(value)
    }
}

impl From<FixedPointFixedU128> for u128 {
    fn from(value: FixedPointFixedU128) -> Self {
        value.0
    }
}

/// `ethereum::transaction::TransactionV3`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionV3<'a> {
    Legacy(crate::types::LegacyTransaction<'a>),
    Eip2930(crate::types::Eip2930Transaction<'a>),
    Eip1559(crate::types::Eip1559Transaction<'a>),
    Eip7702(crate::types::Eip7702Transaction<'a>),
}

/// `ethereum::transaction::TransactionV3`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionV3View<'a> {
    Legacy(crate::types::LegacyTransaction<'a>),
    Eip2930(crate::types::Eip2930TransactionView<'a>),
    Eip1559(crate::types::Eip1559TransactionView<'a>),
    Eip7702(crate::types::Eip7702TransactionView<'a>),
}

/// `ethereum::transaction::legacy::LegacyTransaction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LegacyTransaction<'a> {
    pub nonce: crate::types::U256,
    pub gas_price: crate::types::U256,
    pub gas_limit: crate::types::U256,
    pub action: crate::types::TransactionAction,
    pub value: crate::types::U256,
    pub input: &'a [u8],
    pub signature: crate::types::LegacyTransactionSignature,
}

/// `ethereum::transaction::legacy::TransactionAction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionAction {
    Call(crate::types::H160),
    Create,
}

/// `ethereum::transaction::legacy::TransactionSignature`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LegacyTransactionSignature {
    pub v: crate::types::TransactionRecoveryId,
    pub r: crate::types::H256,
    pub s: crate::types::H256,
}

/// `ethereum::transaction::legacy::TransactionRecoveryId`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TransactionRecoveryId(pub u64);

impl From<u64> for TransactionRecoveryId {
    fn from(value: u64) -> Self {
        Self(value)
    }
}

impl From<TransactionRecoveryId> for u64 {
    fn from(value: TransactionRecoveryId) -> Self {
        value.0
    }
}

/// `ethereum::transaction::eip2930::EIP2930Transaction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Eip2930Transaction<'a> {
    pub chain_id: u64,
    pub nonce: crate::types::U256,
    pub gas_price: crate::types::U256,
    pub gas_limit: crate::types::U256,
    pub action: crate::types::TransactionAction,
    pub value: crate::types::U256,
    pub input: &'a [u8],
    pub access_list: &'a [crate::types::AccessListItem<'a>],
    pub signature: crate::types::Eip2930TransactionSignature,
}

/// `ethereum::transaction::eip2930::EIP2930Transaction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Eip2930TransactionView<'a> {
    pub chain_id: u64,
    pub nonce: crate::types::U256,
    pub gas_price: crate::types::U256,
    pub gas_limit: crate::types::U256,
    pub action: crate::types::TransactionAction,
    pub value: crate::types::U256,
    pub input: &'a [u8],
    pub access_list: crate::cursor::Cursor<'a, crate::types::AccessListItemView<'a>>,
    pub signature: crate::types::Eip2930TransactionSignature,
}

/// `ethereum::transaction::eip2930::AccessListItem`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AccessListItem<'a> {
    pub address: crate::types::H160,
    pub storage_keys: &'a [crate::types::H256],
}

/// `ethereum::transaction::eip2930::AccessListItem`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AccessListItemView<'a> {
    pub address: crate::types::H160,
    pub storage_keys: crate::cursor::Cursor<'a, crate::types::H256>,
}

/// `ethereum::transaction::eip2930::TransactionSignature`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Eip2930TransactionSignature {
    pub odd_y_parity: bool,
    pub r: crate::types::H256,
    pub s: crate::types::H256,
}

/// `ethereum::transaction::eip1559::EIP1559Transaction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Eip1559Transaction<'a> {
    pub chain_id: u64,
    pub nonce: crate::types::U256,
    pub max_priority_fee_per_gas: crate::types::U256,
    pub max_fee_per_gas: crate::types::U256,
    pub gas_limit: crate::types::U256,
    pub action: crate::types::TransactionAction,
    pub value: crate::types::U256,
    pub input: &'a [u8],
    pub access_list: &'a [crate::types::AccessListItem<'a>],
    pub signature: crate::types::Eip2930TransactionSignature,
}

/// `ethereum::transaction::eip1559::EIP1559Transaction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Eip1559TransactionView<'a> {
    pub chain_id: u64,
    pub nonce: crate::types::U256,
    pub max_priority_fee_per_gas: crate::types::U256,
    pub max_fee_per_gas: crate::types::U256,
    pub gas_limit: crate::types::U256,
    pub action: crate::types::TransactionAction,
    pub value: crate::types::U256,
    pub input: &'a [u8],
    pub access_list: crate::cursor::Cursor<'a, crate::types::AccessListItemView<'a>>,
    pub signature: crate::types::Eip2930TransactionSignature,
}

/// `ethereum::transaction::eip7702::EIP7702Transaction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Eip7702Transaction<'a> {
    pub chain_id: u64,
    pub nonce: crate::types::U256,
    pub max_priority_fee_per_gas: crate::types::U256,
    pub max_fee_per_gas: crate::types::U256,
    pub gas_limit: crate::types::U256,
    pub destination: crate::types::TransactionAction,
    pub value: crate::types::U256,
    pub data: &'a [u8],
    pub access_list: &'a [crate::types::AccessListItem<'a>],
    pub authorization_list: &'a [crate::types::AuthorizationListItem],
    pub signature: crate::types::Eip2930TransactionSignature,
}

/// `ethereum::transaction::eip7702::EIP7702Transaction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Eip7702TransactionView<'a> {
    pub chain_id: u64,
    pub nonce: crate::types::U256,
    pub max_priority_fee_per_gas: crate::types::U256,
    pub max_fee_per_gas: crate::types::U256,
    pub gas_limit: crate::types::U256,
    pub destination: crate::types::TransactionAction,
    pub value: crate::types::U256,
    pub data: &'a [u8],
    pub access_list: crate::cursor::Cursor<'a, crate::types::AccessListItemView<'a>>,
    pub authorization_list: crate::cursor::Cursor<'a, crate::types::AuthorizationListItem>,
    pub signature: crate::types::Eip2930TransactionSignature,
}

/// `ethereum::transaction::eip7702::AuthorizationListItem`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AuthorizationListItem {
    pub chain_id: u64,
    pub address: crate::types::H160,
    pub nonce: crate::types::U256,
    pub signature: crate::types::MalleableTransactionSignature,
}

/// `ethereum::transaction::eip2930::MalleableTransactionSignature`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MalleableTransactionSignature {
    pub odd_y_parity: bool,
    pub r: crate::types::H256,
    pub s: crate::types::H256,
}

/// `pallet_drand::types::PulsesPayload`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PulsesPayload<'a> {
    pub block_number: u32,
    pub pulses: &'a [crate::types::Pulse<'a>],
    pub public: crate::types::MultiSigner,
}

/// `sp_runtime::MultiSigner`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiSigner {
    Ed25519([u8; 32]),
    Sr25519([u8; 32]),
    Ecdsa([u8; 33]),
}

/// `pallet_drand::types::Pulse`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Pulse<'a> {
    pub round: u64,
    pub randomness: &'a [u8],
    pub signature: &'a [u8],
}

/// `subtensor_runtime_common::pq_signature::SubtensorSignature`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubtensorSignature<'a> {
    Ed25519([u8; 64]),
    Sr25519([u8; 64]),
    Ecdsa([u8; 65]),
    PqMlDsa65 {
        signer: crate::types::AccountId32,
        sig: &'a [u8],
    },
    P384Rolling {
        pubkey: [u8; 49],
        sig: [u8; 96],
        next: crate::types::H256,
    },
    PqSlhDsaShake128S {
        signer: crate::types::AccountId32,
        sig: &'a [u8],
    },
    PqMlDsa65Reveal {
        signer: crate::types::AccountId32,
        pubkey: &'a [u8],
        sig: &'a [u8],
    },
    P384RollingTransition {
        pubkey: [u8; 49],
        sig: [u8; 96],
        next_alg: u8,
        next_hash: crate::types::H256,
    },
    PqMlDsa44 {
        signer: crate::types::AccountId32,
        sig: &'a [u8],
    },
}

/// `pallet_drand::types::BeaconConfigurationPayload`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BeaconConfigurationPayload<'a> {
    pub block_number: u32,
    pub config: crate::types::BeaconConfiguration<'a>,
    pub public: crate::types::MultiSigner,
}

/// `pallet_drand::types::BeaconConfiguration`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BeaconConfiguration<'a> {
    pub public_key: &'a [u8],
    pub period: u32,
    pub genesis_time: u32,
    pub hash: &'a [u8],
    pub group_hash: &'a [u8],
    pub scheme_id: &'a [u8],
    pub metadata: crate::types::Metadata<'a>,
}

/// `pallet_drand::types::Metadata`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Metadata<'a> {
    pub beacon_id: &'a [u8],
}

/// `pallet_subtensor_swap::pallet::TickIndex`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TickIndex(pub i32);

impl From<i32> for TickIndex {
    fn from(value: i32) -> Self {
        Self(value)
    }
}

impl From<TickIndex> for i32 {
    fn from(value: TickIndex) -> Self {
        value.0
    }
}

/// `pallet_subtensor_swap::pallet::PositionId`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PositionId(pub u128);

impl From<u128> for PositionId {
    fn from(value: u128) -> Self {
        Self(value)
    }
}

impl From<PositionId> for u128 {
    fn from(value: PositionId) -> Self {
        value.0
    }
}

/// `pallet_contracts::wasm::Determinism`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Determinism {
    Enforced = 0,
    Relaxed = 1,
}

/// `pallet_limit_orders::SignedOrder`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignedOrder<'a> {
    pub order: crate::types::VersionedOrder<'a>,
    pub signature: crate::types::OrderSignature,
    pub partial_fill: Option<u64>,
}

/// `pallet_limit_orders::VersionedOrder`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VersionedOrder<'a> {
    V1(crate::types::Order<'a>),
    V2(crate::types::OrderV2<'a>),
    Authorized { nonce: u64, terms: crate::types::OrderTerms<'a> },
}

/// `pallet_limit_orders::Order`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order<'a> {
    pub signer: crate::types::AccountId32,
    pub hotkey: crate::types::AccountId32,
    pub netuid: crate::types::NetUid,
    pub order_type: crate::types::OrderType,
    pub amount: u64,
    pub limit_price: u64,
    pub expiry: u64,
    pub fee_rate: crate::types::Perbill,
    pub fee_recipient: crate::types::AccountId32,
    pub relayer: Option<&'a [crate::types::AccountId32]>,
    pub max_slippage: Option<crate::types::Perbill>,
    pub chain_id: u64,
    pub partial_fills_enabled: bool,
}

/// `sp_arithmetic::per_things::Perbill`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Perbill(pub u32);

impl From<u32> for Perbill {
    fn from(value: u32) -> Self {
        Self(value)
    }
}

impl From<Perbill> for u32 {
    fn from(value: Perbill) -> Self {
        value.0
    }
}

/// `pallet_limit_orders::v2::OrderV2`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrderV2<'a> {
    pub signer: crate::types::AccountId32,
    pub hotkey: crate::types::AccountId32,
    pub netuid: crate::types::NetUid,
    pub order_type: crate::types::OrderType,
    pub amount: crate::types::OrderAmount,
    pub limit_price: u64,
    pub expiry: u64,
    pub fee_rate: crate::types::Perbill,
    pub fee_recipient: crate::types::AccountId32,
    pub relayer: Option<&'a [crate::types::AccountId32]>,
    pub max_slippage: Option<crate::types::Perbill>,
    pub chain_id: u64,
    pub partial_fills_enabled: bool,
    pub has_linked_order: bool,
}

/// `pallet_limit_orders::v2::OrderAmount`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderAmount {
    Fixed(u64),
    LinkedPercentage { provider: crate::types::H256, pct: crate::types::Perbill },
}

/// `pallet_limit_orders::OrderTerms`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderTerms<'a> {
    V1(crate::types::Order<'a>),
    V2(crate::types::OrderV2<'a>),
}

/// `pallet_limit_orders::authorization::OrderSignature`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderSignature {
    Ed25519([u8; 64]),
    Sr25519([u8; 64]),
    Ecdsa([u8; 65]),
    AccountApproved,
}

/// `subtensor_hashed::RegistrationDescriptor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistrationDescriptor {
    Classical(crate::types::SubtensorHashedDescriptor),
    MlDsa65(crate::types::MldsaDescriptor),
    Falcon(crate::types::MldsaDescriptor),
}

/// `subtensor_hashed::Descriptor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubtensorHashedDescriptor {
    pub version: u8,
    pub scheme: crate::types::Scheme,
    pub initial_commitment: [u8; 32],
}

/// `subtensor_hashed::mldsa::Descriptor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MldsaDescriptor {
    pub version: u8,
    pub algorithm: u8,
    pub initial_commitment: [u8; 64],
}

/// `pallet_hashed_accounts::mldsa::DerivedDescriptor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DerivedDescriptor<'a> {
    Multisig {
        threshold: u16,
        signatories: &'a [crate::types::AccountId32],
    },
    Derivative {
        parent: crate::types::AccountId32,
        index: u16,
    },
    PureProxy {
        spawner: crate::types::AccountId32,
        proxy_type: &'a [u8],
        index: u16,
        height: u32,
        extrinsic_index: u32,
    },
}

/// `pallet_hashed_accounts::mldsa::DerivedDescriptor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DerivedDescriptorView<'a> {
    Multisig {
        threshold: u16,
        signatories: crate::cursor::Cursor<'a, crate::types::AccountId32>,
    },
    Derivative {
        parent: crate::types::AccountId32,
        index: u16,
    },
    PureProxy {
        spawner: crate::types::AccountId32,
        proxy_type: &'a [u8],
        index: u16,
        height: u32,
        extrinsic_index: u32,
    },
}

/// `pallet_pq_keys::proof::SeedStatement`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SeedStatement {
    LedgerEd25519Bip32 = 0,
}

/// `pallet_pq_keys::RecoveryTarget`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoveryTarget {
    Native(crate::types::AccountId32),
    H160(crate::types::H160),
}

/// `sp_runtime::generic::block::Block`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SpRuntimeBlock<'a> {
    pub header: crate::types::SpRuntimeHeader<'a>,
    pub extrinsics: &'a [crate::types::FpSelfContainedUncheckedExtrinsic<'a>],
}

/// `sp_runtime::generic::header::Header`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SpRuntimeHeader<'a> {
    pub parent_hash: crate::types::H256,
    pub number: u32,
    pub state_root: crate::types::H256,
    pub extrinsics_root: crate::types::H256,
    pub digest: crate::types::Digest<'a>,
}

/// `sp_runtime::generic::header::Header`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SpRuntimeHeaderView<'a> {
    pub parent_hash: crate::types::H256,
    pub number: u32,
    pub state_root: crate::types::H256,
    pub extrinsics_root: crate::types::H256,
    pub digest: crate::types::DigestView<'a>,
}

/// `fp_self_contained::unchecked_extrinsic::UncheckedExtrinsic`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FpSelfContainedUncheckedExtrinsic<'a>(pub crate::types::SpRuntimeUncheckedExtrinsic<'a>);

impl<'a> From<crate::types::SpRuntimeUncheckedExtrinsic<'a>>
    for FpSelfContainedUncheckedExtrinsic<'a>
{
    fn from(value: crate::types::SpRuntimeUncheckedExtrinsic<'a>) -> Self {
        Self(value)
    }
}

impl<'a> From<FpSelfContainedUncheckedExtrinsic<'a>>
    for crate::types::SpRuntimeUncheckedExtrinsic<'a>
{
    fn from(value: FpSelfContainedUncheckedExtrinsic<'a>) -> Self {
        value.0
    }
}

/// `node_subtensor_runtime::check_mortality::CheckMortality`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckMortality(pub crate::types::Era);

impl From<crate::types::Era> for CheckMortality {
    fn from(value: crate::types::Era) -> Self {
        Self(value)
    }
}

impl From<CheckMortality> for crate::types::Era {
    fn from(value: CheckMortality) -> Self {
        value.0
    }
}

/// `node_subtensor_runtime::check_nonce::CheckNonce`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CheckNonce(pub u32);

impl From<u32> for CheckNonce {
    fn from(value: u32) -> Self {
        Self(value)
    }
}

impl From<CheckNonce> for u32 {
    fn from(value: CheckNonce) -> Self {
        value.0
    }
}

/// `pallet_transaction_payment::ChargeTransactionPayment`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ChargeTransactionPayment(pub crate::types::TaoBalance);

impl From<crate::types::TaoBalance> for ChargeTransactionPayment {
    fn from(value: crate::types::TaoBalance) -> Self {
        Self(value)
    }
}

impl From<ChargeTransactionPayment> for crate::types::TaoBalance {
    fn from(value: ChargeTransactionPayment) -> Self {
        value.0
    }
}

/// `frame_metadata_hash_extension::CheckMetadataHash`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckMetadataHash {
    pub mode: crate::types::Mode,
}

/// `frame_metadata_hash_extension::Mode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Mode {
    Disabled = 0,
    Enabled = 1,
}

/// `sp_runtime::generic::unchecked_extrinsic::UncheckedExtrinsic`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SpRuntimeUncheckedExtrinsic<'a>(pub &'a [u8]);

impl<'a> From<&'a [u8]> for SpRuntimeUncheckedExtrinsic<'a> {
    fn from(value: &'a [u8]) -> Self {
        Self(value)
    }
}

impl<'a> From<SpRuntimeUncheckedExtrinsic<'a>> for &'a [u8] {
    fn from(value: SpRuntimeUncheckedExtrinsic<'a>) -> Self {
        value.0
    }
}

/// `pallet_grandpa::StoredState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoredState {
    Live,
    PendingPause { scheduled_at: u32, delay: u32 },
    Paused,
    PendingResume { scheduled_at: u32, delay: u32 },
}

/// `pallet_grandpa::StoredPendingChange`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StoredPendingChange<'a> {
    pub scheduled_at: u32,
    pub delay: u32,
    pub next_authorities: crate::cursor::Cursor<'a, (crate::types::PqAuthorityId<'a>, u64)>,
    pub forced: Option<u32>,
}

/// `pallet_grandpa::pallet::Error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum GrandpaError {
    PauseFailed = 0,
    ResumeFailed = 1,
    ChangePending = 2,
    TooSoon = 3,
    InvalidKeyOwnershipProof = 4,
    InvalidEquivocationProof = 5,
    DuplicateOffenceReport = 6,
}

/// `pallet_balances::types::BalanceLock`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BalanceLock {
    pub id: [u8; 8],
    pub amount: crate::types::TaoBalance,
    pub reasons: crate::types::Reasons,
}

/// `pallet_balances::types::Reasons`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Reasons {
    Fee = 0,
    Misc = 1,
    All = 2,
}

/// `pallet_balances::types::ReserveData`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReserveData {
    pub id: [u8; 8],
    pub amount: crate::types::TaoBalance,
}

/// `frame_support::traits::tokens::misc::IdAmount`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdAmountRuntimeHoldReason {
    pub id: crate::types::RuntimeHoldReason,
    pub amount: crate::types::TaoBalance,
}

/// `node_subtensor_runtime::RuntimeHoldReason`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeHoldReason {
    Preimage(crate::types::PreimageHoldReason),
    SafeMode(crate::types::SafeModeHoldReason),
    Contracts(crate::types::ContractsHoldReason),
}

/// `pallet_preimage::pallet::HoldReason`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PreimageHoldReason {
    Preimage = 0,
}

/// `pallet_safe_mode::pallet::HoldReason`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SafeModeHoldReason {
    EnterOrExtend = 0,
}

/// `pallet_contracts::pallet::HoldReason`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ContractsHoldReason {
    CodeUploadDepositReserve = 0,
    StorageDepositReserve = 1,
}

/// `frame_support::traits::tokens::misc::IdAmount`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdAmountRuntimeFreezeReason {
    pub id: crate::types::RuntimeFreezeReason,
    pub amount: crate::types::TaoBalance,
}

/// `node_subtensor_runtime::RuntimeFreezeReason`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeFreezeReason {}

/// `pallet_balances::pallet::Error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum BalancesError {
    VestingBalance = 0,
    LiquidityRestrictions = 1,
    InsufficientBalance = 2,
    ExistentialDeposit = 3,
    Expendability = 4,
    ExistingVestingSchedule = 5,
    DeadAccount = 6,
    TooManyReserves = 7,
    TooManyHolds = 8,
    TooManyFreezes = 9,
    IssuanceDeactivated = 10,
    DeltaZero = 11,
}

/// `pallet_transaction_payment::Releases`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Releases {
    V1Ancient = 0,
    V2 = 1,
}

/// `pallet_subtensor::staking::deferred_dividends::DeferredBasketState`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DeferredBasketState {
    pub generation: u64,
    pub rate: crate::types::FixedI128,
    pub debt_count: u32,
}

/// `pallet_subtensor::staking::deferred_dividends::DeferredBasketDebt`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DeferredBasketDebt {
    pub generation: u64,
    pub amount: crate::types::FixedI128,
}

/// `pallet_subtensor::staking::deferred_dividends::DeferredBasketConversion`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DeferredBasketConversion {
    pub shares_per_alpha: crate::types::FixedI128,
    pub cash_per_alpha: crate::types::FixedI128,
    pub debt_count: u32,
}

/// `share_pool::SafeFloat`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SafeFloat {
    pub mantissa: u128,
    pub exponent: i64,
}

/// `pallet_subtensor::staking::lock::LockState`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LockState {
    pub locked_mass: crate::types::AlphaBalance,
    pub conviction: crate::types::SubstrateFixedU128,
    pub last_update: u64,
}

/// `pallet_subtensor::coinbase::credited_flow::Unmatured`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Unmatured {
    pub last: (crate::types::SubstrateFixedU128, crate::types::SubstrateFixedU128),
    pub withheld: crate::types::SubstrateFixedU128,
    pub covers: crate::types::SubstrateFixedU128,
    pub new_covers: u64,
}

/// `pallet_subtensor::RateLimitKey`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RateLimitKey {
    SetSnOwnerHotkey(crate::types::NetUid),
    OwnerHyperparamUpdate(crate::types::NetUid, crate::types::Hyperparameter),
    NetworkLastRegistered,
    LastTxBlock(crate::types::AccountId32),
    LastTxBlockChildKeyTake(crate::types::AccountId32),
    LastTxBlockDelegateTake(crate::types::AccountId32),
    AddStakeBurn(crate::types::NetUid),
    SubnetOwnerRemark(crate::types::NetUid),
}

/// `pallet_subtensor::utils::rate_limiting::Hyperparameter`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Hyperparameter {
    Unknown = 0,
    ServingRateLimit = 1,
    MaxDifficulty = 2,
    AdjustmentAlpha = 3,
    MaxWeightLimit = 4,
    ImmunityPeriod = 5,
    MinAllowedWeights = 6,
    Kappa = 7,
    Rho = 8,
    ActivityCutoff = 9,
    PowRegistrationAllowed = 10,
    MinBurn = 11,
    MaxBurn = 12,
    BondsMovingAverage = 13,
    BondsPenalty = 14,
    CommitRevealEnabled = 15,
    LiquidAlphaEnabled = 16,
    AlphaValues = 17,
    WeightCommitInterval = 18,
    TransferEnabled = 19,
    AlphaSigmoidSteepness = 20,
    Yuma3Enabled = 21,
    BondsResetEnabled = 22,
    ImmuneNeuronLimit = 23,
    RecycleOrBurn = 24,
    MaxAllowedUids = 25,
    BurnHalfLife = 26,
    BurnIncreaseMult = 27,
    SubnetEmissionEnabled = 28,
    MinChildkeyTake = 29,
    ActivityCutoffFactorMilli = 30,
    TriggerEpoch = 31,
    CollateralLockShare = 32,
    CollateralDrainRatio = 33,
    LiquidAlphaConsensusMode = 34,
    EpochConsensus = 35,
    BurnRegistrationAllowed = 36,
    MinDifficulty = 37,
    Difficulty = 38,
    EmissionWeights = 39,
    SubnetGammaEnabled = 40,
    CommitBurn = 41,
}

/// `pallet_subtensor::pallet::SubnetLifecycleState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SubnetLifecycleState {
    Registered = 0,
    Started = 1,
    PendingDissolution = 2,
    Dissolving = 3,
}

/// `pallet_subtensor::subnets::dissolution::DissolveCleanupStatus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DissolveCleanupStatus<'a> {
    pub netuid: crate::types::NetUid,
    pub phase: crate::types::DissolveCleanupPhase,
    pub last_key: Option<&'a [u8]>,
    pub subnet_total_alpha_value: Option<u128>,
    pub subnet_distributed_tao: Option<u128>,
}

/// `pallet_subtensor::subnets::dissolution::DissolveCleanupPhase`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum DissolveCleanupPhase {
    SubnetRootDividendsRootClaimable = 0,
    SubnetRootDividendsRootClaimed = 1,
    AlphaInOutStakesGetTotalAlphaValue = 2,
    AlphaInOutStakesSettleStakes = 3,
    AlphaInOutStakesAlpha = 4,
    AlphaInOutStakesHotkeyTotals = 5,
    AlphaInOutStakesLocks = 6,
    AlphaInOutStakesDecayingLocks = 7,
    AlphaInOutStakes = 8,
    ProtocolLiquidity = 9,
    PurgeNetuid = 10,
    NetworkIsNetworkMember = 11,
    NetworkParameters = 12,
    NetworkMapParameters = 13,
    NetworkUpdateWeightsOnRoot = 14,
    NetworkChildkeyTake = 15,
    NetworkChildkeys = 16,
    NetworkParentkeys = 17,
    NetworkLastHotkeyEmissionOnNetuid = 18,
    NetworkTotalHotkeyAlphaLastEpoch = 19,
    NetworkTransactionKeyLastBlock = 20,
    NetworkLock = 21,
    NetworkDecayingLock = 22,
    SubnetBasketHoldingsToRoot = 23,
    NetworkPendingBasketDeposits = 24,
    NetworkAlphaAssetCounters = 25,
}

/// `pallet_subtensor::subnets::subnet::NetworkRegistrationInfo`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NetworkRegistrationInfo<'a> {
    pub coldkey: crate::types::AccountId32,
    pub hotkey: crate::types::AccountId32,
    pub mechid: u16,
    pub identity: Option<crate::types::SubnetIdentityV3<'a>>,
    pub lock_amount: crate::types::TaoBalance,
    pub median_subnet_alpha_price: crate::types::SubstrateFixedU128,
    pub registration_block: u64,
    pub lock_id: u32,
}

/// `pallet_subtensor::pallet::AxonInfo`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AxonInfo {
    pub block: u64,
    pub version: u32,
    pub ip: u128,
    pub port: u16,
    pub ip_type: u8,
    pub protocol: u8,
    pub placeholder1: u8,
    pub placeholder2: u8,
}

/// `pallet_subtensor::pallet::NeuronCertificate`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NeuronCertificate<'a> {
    pub public_key: &'a [u8],
    pub algorithm: u8,
}

/// `pallet_subtensor::pallet::PrometheusInfo`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PrometheusInfo {
    pub block: u64,
    pub version: u32,
    pub ip: u128,
    pub port: u16,
    pub ip_type: u8,
}

/// `pallet_subtensor::pallet::ServiceInfo`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ServiceInfo<'a> {
    pub url: &'a [u8],
}

/// `pallet_subtensor::pallet::ChainIdentityV2`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ChainIdentityV2<'a> {
    pub name: &'a [u8],
    pub url: &'a [u8],
    pub github_repo: &'a [u8],
    pub image: &'a [u8],
    pub discord: &'a [u8],
    pub description: &'a [u8],
    pub additional: &'a [u8],
}

/// `pallet_subtensor::staking::claim_root::RootClaimHotkeyWork`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RootClaimHotkeyWork {
    pub rows: u32,
    pub queued: u32,
    pub new_rows: u32,
}

/// `pallet_subtensor::pallet::BetaBaselineOf`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BetaBaselineOf {
    pub price_divisor: crate::types::SubstrateFixedU128,
    pub rate0: crate::types::FixedI128,
    pub tr_splice: crate::types::SubstrateFixedU128,
    pub first_block: u64,
}

/// `pallet_subtensor::pallet::BetaIndexSnapshotOf`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BetaIndexSnapshotOf {
    pub bag_level: crate::types::SubstrateFixedU128,
    pub stake_level: crate::types::SubstrateFixedU128,
    pub block: u64,
}

/// `pallet_subtensor::pallet::BetaIndexSweepOf`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BetaIndexSweepOf<'a> {
    pub cursor: &'a [u8],
    pub weight_sum: u128,
    pub rel_bag_sum: crate::types::SubstrateFixedU128,
    pub rel_stake_sum: crate::types::SubstrateFixedU128,
}

/// `pallet_subtensor::pallet::BetaIndexFundSampleOf`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BetaIndexFundSampleOf {
    pub nav: u64,
    pub display: crate::types::SubstrateFixedU128,
    pub stake: crate::types::SubstrateFixedU128,
}

/// `pallet_subtensor::subnets::leasing::SubnetLease`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubnetLease {
    pub beneficiary: crate::types::AccountId32,
    pub coldkey: crate::types::AccountId32,
    pub hotkey: crate::types::AccountId32,
    pub emissions_share: crate::types::Percent,
    pub end_block: Option<u32>,
    pub netuid: crate::types::NetUid,
    pub cost: crate::types::TaoBalance,
}

/// `pallet_subtensor::pallet::MinerCollateralState`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MinerCollateralState {
    pub locked: crate::types::AlphaBalance,
    pub drain_ratio: crate::types::SubstrateFixedU128,
    pub min_locked: crate::types::AlphaBalance,
    pub earned: crate::types::AlphaBalance,
}

/// `pallet_subtensor::pallet::PendingMechWeightDelegateMove`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PendingMechWeightDelegateMove {
    pub uid: u16,
    pub destination: crate::types::AccountId32,
    pub delegate: Option<crate::types::AccountId32>,
}

/// `pallet_subtensor::pallet::GammaDeposit`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GammaDeposit {
    pub coldkey: crate::types::AccountId32,
    pub balance: crate::types::GammaBalance,
    pub daily_spend_cap: Option<crate::types::GammaDailySpendCap>,
}

/// `pallet_subtensor::pallet::GammaDailySpendCap`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GammaDailySpendCap {
    pub cap: crate::types::GammaBalance,
    pub bucket: (crate::types::GammaBalance, u64),
}

/// `pallet_subtensor::pallet::TaoUsdPriceState`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TaoUsdPriceState {
    pub accepted: u64,
    pub feed: u64,
    pub fed_at: u64,
}

/// `frame_support::PalletId`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PalletId(pub [u8; 8]);

impl From<[u8; 8]> for PalletId {
    fn from(value: [u8; 8]) -> Self {
        Self(value)
    }
}

impl From<PalletId> for [u8; 8] {
    fn from(value: PalletId) -> Self {
        value.0
    }
}

/// `pallet_subtensor::pallet::Error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SubtensorError {
    RootNetworkDoesNotExist = 0,
    InvalidIpType = 1,
    InvalidIpAddress = 2,
    InvalidPort = 3,
    HotKeyNotRegisteredInSubNet = 4,
    HotKeyAccountNotExists = 5,
    HotKeyNotRegisteredInNetwork = 6,
    NonAssociatedColdKey = 7,
    NotEnoughStake = 8,
    NotEnoughStakeToWithdraw = 9,
    NotEnoughStakeToSetWeights = 10,
    NotEnoughStakeToSetChildkeys = 11,
    NotEnoughBalanceToStake = 12,
    BalanceWithdrawalError = 13,
    ZeroBalanceAfterWithdrawn = 14,
    NeuronNoValidatorPermit = 15,
    WeightVecNotEqualSize = 16,
    DuplicateUids = 17,
    UidVecContainInvalidOne = 18,
    WeightVecLengthIsLow = 19,
    TooManyRegistrationsThisBlock = 20,
    HotKeyAlreadyRegisteredInSubNet = 21,
    NewHotKeyIsSameWithOld = 22,
    NewHotKeyNotCleanForRootSwap = 23,
    InvalidWorkBlock = 24,
    InvalidDifficulty = 25,
    InvalidSeal = 26,
    MaxWeightExceeded = 27,
    HotKeyAlreadyDelegate = 28,
    SettingWeightsTooFast = 29,
    IncorrectWeightVersionKey = 30,
    ServingRateLimitExceeded = 31,
    UidsLengthExceedUidsInSubNet = 32,
    NetworkTxRateLimitExceeded = 33,
    DelegateTxRateLimitExceeded = 34,
    HotKeySetTxRateLimitExceeded = 35,
    StakingRateLimitExceeded = 36,
    SubNetRegistrationDisabled = 37,
    TooManyRegistrationsThisInterval = 38,
    TransactorAccountShouldBeHotKey = 39,
    FaucetDisabled = 40,
    NotSubnetOwner = 41,
    RegistrationNotPermittedOnRootSubnet = 42,
    StakeTooLowForRoot = 43,
    AllNetworksInImmunity = 44,
    NotEnoughBalanceToPaySwapHotKey = 45,
    NotRootSubnet = 46,
    CanNotSetRootNetworkWeights = 47,
    NoNeuronIdAvailable = 48,
    DelegateTakeTooLow = 49,
    DelegateTakeTooHigh = 50,
    NoWeightsCommitFound = 51,
    InvalidRevealCommitHashNotMatch = 52,
    CommitRevealEnabled = 53,
    CommitRevealDisabled = 54,
    LiquidAlphaDisabled = 55,
    AlphaHighTooLow = 56,
    AlphaLowOutOfRange = 57,
    ColdKeyAlreadyAssociated = 58,
    NotEnoughBalanceToPaySwapColdKey = 59,
    InvalidChild = 60,
    DuplicateChild = 61,
    ProportionOverflow = 62,
    TooManyChildren = 63,
    TxRateLimitExceeded = 64,
    ColdkeySwapAnnouncementNotFound = 65,
    ColdkeySwapTooEarly = 66,
    ColdkeySwapReannouncedTooEarly = 67,
    AnnouncedColdkeyHashDoesNotMatch = 68,
    ColdkeySwapAlreadyDisputed = 69,
    NewColdKeyIsHotkey = 70,
    InvalidChildkeyTake = 71,
    TxChildkeyTakeRateLimitExceeded = 72,
    InvalidIdentity = 73,
    MechanismDoesNotExist = 74,
    StakeUnavailable = 75,
    SubnetNotExists = 76,
    TooManyUnrevealedCommits = 77,
    ExpiredWeightCommit = 78,
    RevealTooEarly = 79,
    InputLengthsUnequal = 80,
    CommittingWeightsTooFast = 81,
    AmountTooLow = 82,
    InsufficientLiquidity = 83,
    SlippageTooHigh = 84,
    TransferDisallowed = 85,
    ActivityCutoffTooLow = 86,
    CallDisabled = 87,
    FirstEmissionBlockNumberAlreadySet = 88,
    NeedWaitingMoreBlocksToStarCall = 89,
    NotEnoughAlphaOutToRecycle = 90,
    CannotBurnOrRecycleOnRootSubnet = 91,
    UnableToRecoverPublicKey = 92,
    InvalidRecoveredPublicKey = 93,
    SubtokenDisabled = 94,
    HotKeySwapOnSubnetIntervalNotPassed = 95,
    KeepStakeBlockedByCollateral = 96,
    SameNetuid = 97,
    InsufficientTaoBalance = 98,
    InvalidLeaseBeneficiary = 99,
    LeaseCannotEndInThePast = 100,
    LeaseNetuidNotFound = 101,
    LeaseDoesNotExist = 102,
    LeaseHasNoEndBlock = 103,
    LeaseHasNotEnded = 104,
    Overflow = 105,
    BeneficiaryDoesNotOwnHotkey = 106,
    ExpectedBeneficiaryOrigin = 107,
    AdminActionProhibitedDuringWeightsWindow = 108,
    SymbolDoesNotExist = 109,
    SymbolAlreadyInUse = 110,
    IncorrectCommitRevealVersion = 111,
    InvalidRevealRound = 112,
    RevealPeriodTooLarge = 113,
    RevealPeriodTooSmall = 114,
    InvalidValue = 115,
    SubnetLimitReached = 116,
    CannotAffordLockCost = 117,
    EvmKeyAssociateRateLimitExceeded = 118,
    EvmKeyAssociationLimitExceeded = 119,
    SameAutoStakeHotkeyAlreadySet = 120,
    UidMapCouldNotBeCleared = 121,
    TrimmingWouldExceedMaxImmunePercentage = 122,
    ChildParentInconsistency = 123,
    InvalidRootClaimThreshold = 124,
    TooManyUiDsPerMechanism = 125,
    VotingPowerTrackingNotEnabled = 126,
    InvalidVotingPowerEmaAlpha = 127,
    Deprecated = 128,
    SubnetBuybackRateLimitExceeded = 129,
    NetworkDissolveAlreadyQueued = 130,
    AddStakeBurnRateLimitExceeded = 131,
    ColdkeySwapAnnounced = 132,
    ColdkeySwapDisputed = 133,
    ColdkeySwapClearTooEarly = 134,
    DisabledTemporarily = 135,
    RegistrationPriceLimitExceeded = 136,
    LockHotkeyMismatch = 137,
    InsufficientStakeForLock = 138,
    NoExistingLock = 139,
    ActiveLockExists = 140,
    CannotUseSystemAccount = 141,
    UnlockAmountTooHigh = 142,
    WaitingForDissolvedSubnetCleanup = 143,
    TempoOutOfBounds = 144,
    ActivityCutoffFactorMilliOutOfBounds = 145,
    EpochTriggerAlreadyPending = 146,
    AutoEpochAlreadyImminent = 147,
    DynamicTempoBlockedByCommitReveal = 148,
    AccountRejectsLockedAlpha = 149,
    LockIdOverFlow = 150,
    StartCallNotReady = 151,
    InsufficientAlphaBalance = 152,
    ColdkeyCollateralIncomplete = 153,
    ColdkeyCollateralPositionsFull = 154,
    BasketHasNoWeights = 155,
    RootStakeLocked = 156,
    BetaBasketSeedInProgress = 157,
    RootWeightSettingDisabled = 158,
    RootClaimTooHeavy = 159,
    RootWeightCapExceeded = 160,
    BasketDepositPending = 161,
    InvalidBatchLength = 162,
    TooManyStakingHotkeys = 163,
    ColdkeySwapTooHeavy = 164,
    BasketConcentrationCapExceeded = 165,
    BasketTradingDisabled = 166,
    BasketTradingFrozen = 167,
    BasketTurnoverBudgetExceeded = 168,
    BasketSameSubnet = 169,
    BasketLiquidityCapExceeded = 170,
    BasketMinOutNotMet = 171,
    BasketSwapBatchEmpty = 172,
    CommitPayloadTooLarge = 173,
    CommitQueueFull = 174,
    AccountRejectsStakingHotkeyGrowth = 175,
    EmissionWeightsLengthMismatch = 176,
    EmissionWeightIndexOutOfRange = 177,
    EmissionWeightIndexDuplicated = 178,
    EmissionWeightsDoNotSumToOne = 179,
    BurnEmissionMustBeZero = 180,
    RecycleEmissionMustBeZero = 181,
    OwnerEmissionAboveMaximum = 182,
    LeasedSubnetOwnerCutBelowMinimum = 183,
    ValidatorEmissionAboveMaximum = 184,
    ValidatorEmissionTooLowToPreserveRoot = 185,
    MinerEmissionBelowMinimum = 186,
    EmissionWeightsNotSettableOnRoot = 187,
    ColdkeySwapDestinationReserved = 188,
    ColdkeySwapDestinationReservationNotFound = 189,
    HotkeyOwnerPolicyViolation = 190,
    TaoUsdPriceUnavailable = 191,
    GammaDisabled = 192,
    TooManyGammaDeposits = 193,
    GammaDepositDoesNotExist = 194,
    GammaDepositNotEmpty = 195,
    GammaDepositSpenderMismatch = 196,
    GammaDepositDailySpendCapMismatch = 197,
    NotGammaDepositSpender = 198,
    InsufficientGammaBalance = 199,
    GammaDepositDailySpendCapExceeded = 200,
    BurnRecycleEmissionAboveMaximum = 201,
    EmissionSlotsNotAscending = 202,
    GammaEmissionAboveMaximum = 203,
    GammaEmissionTargetNotWhitelisted = 204,
    TooManyGammaShares = 205,
    GammaEmissionNotSettableOnLeasedSubnet = 206,
    ServiceDoesNotExist = 207,
    NotMechWeightDelegate = 208,
    TooManyWeightsForNullMechanism = 209,
    HotkeyStillInUse = 210,
    NewColdKeyIsSameWithOld = 211,
    ColdkeySwapDestinationHasLendingPositions = 212,
    LendingSwapNotFilled = 213,
    BasketSellAllowanceExceeded = 214,
    InvalidPoolLiquidityTaxBps = 215,
    InvalidStakerYieldHalfLife = 216,
    SubnetOwnerRemarkTooLong = 217,
    ColdkeySwapDestinationNotAllowed = 218,
}

/// `pallet_subtensor_utility::pallet::Error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SubtensorUtilityError {
    TooManyCalls = 0,
    InvalidDerivedAccount = 1,
    SafeDerivationFailed = 2,
}

/// `pallet_sudo::pallet::Error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SudoError {
    RequireSudo = 0,
}

/// `pallet_multisig::Multisig`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Multisig<'a> {
    pub when: crate::types::Timepoint,
    pub deposit: crate::types::TaoBalance,
    pub depositor: crate::types::AccountId32,
    pub approvals: crate::cursor::Cursor<'a, crate::types::AccountId32>,
}

/// `pallet_multisig::pallet::Error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum MultisigError {
    MinimumThreshold = 0,
    AlreadyApproved = 1,
    NoApprovalsNeeded = 2,
    TooFewSignatories = 3,
    TooManySignatories = 4,
    SignatoriesOutOfOrder = 5,
    SenderInSignatories = 6,
    NotFound = 7,
    NotOwner = 8,
    NoTimepoint = 9,
    WrongTimepoint = 10,
    UnexpectedTimepoint = 11,
    MaxWeightTooLow = 12,
    AlreadyStored = 13,
    SafeDerivationFailed = 14,
    InvalidSafeAccountId = 15,
    ThresholdTooHigh = 16,
}

/// `pallet_preimage::OldRequestStatus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OldRequestStatus {
    Unrequested {
        deposit: (crate::types::AccountId32, crate::types::TaoBalance),
        len: u32,
    },
    Requested {
        deposit: Option<(crate::types::AccountId32, crate::types::TaoBalance)>,
        count: u32,
        len: Option<u32>,
    },
}

/// `pallet_preimage::RequestStatus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestStatus {
    Unrequested {
        ticket: (crate::types::AccountId32, crate::types::HoldConsideration),
        len: u32,
    },
    Requested {
        maybe_ticket: Option<(crate::types::AccountId32, crate::types::HoldConsideration)>,
        count: u32,
        maybe_len: Option<u32>,
    },
}

/// `frame_support::traits::tokens::fungible::HoldConsideration`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HoldConsideration(pub crate::types::TaoBalance);

impl From<crate::types::TaoBalance> for HoldConsideration {
    fn from(value: crate::types::TaoBalance) -> Self {
        Self(value)
    }
}

impl From<HoldConsideration> for crate::types::TaoBalance {
    fn from(value: HoldConsideration) -> Self {
        value.0
    }
}

/// `pallet_preimage::pallet::Error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PreimageError {
    TooBig = 0,
    AlreadyNoted = 1,
    NotAuthorized = 2,
    NotNoted = 3,
    Requested = 4,
    NotRequested = 5,
    TooMany = 6,
    TooFew = 7,
}

/// `pallet_scheduler::Scheduled`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scheduled<'a> {
    pub maybe_id: Option<[u8; 32]>,
    pub priority: u8,
    pub call: crate::types::Bounded<'a>,
    pub maybe_periodic: Option<(u32, u32)>,
    pub origin: crate::types::OriginCaller,
}

/// `frame_support::traits::preimages::Bounded`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bounded<'a> {
    Legacy { hash: crate::types::H256 },
    Inline(&'a [u8]),
    Lookup { hash: crate::types::H256, len: u32 },
}

/// `pallet_scheduler::RetryConfig`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RetryConfig {
    pub total_retries: u8,
    pub remaining: u8,
    pub period: u32,
}

/// `pallet_scheduler::pallet::Error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SchedulerError {
    FailedToSchedule = 0,
    NotFound = 1,
    TargetBlockNumberInPast = 2,
    RescheduleNoChange = 3,
    Named = 4,
}

/// `pallet_subtensor_proxy::ProxyDefinition`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProxyDefinition {
    pub delegate: crate::types::AccountId32,
    pub proxy_type: crate::types::ProxyType,
    pub delay: u32,
}

/// `pallet_subtensor_proxy::Announcement`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Announcement {
    pub real: crate::types::AccountId32,
    pub call_hash: crate::types::H256,
    pub height: u32,
}

/// `pallet_subtensor_proxy::pallet::Error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SubtensorProxyError {
    TooMany = 0,
    NotFound = 1,
    NotProxy = 2,
    Unproxyable = 3,
    Duplicate = 4,
    NoPermission = 5,
    Unannounced = 6,
    NoSelfProxy = 7,
    AnnouncementDepositInvariantViolated = 8,
    InvalidDerivedAccountId = 9,
    AccountPolicyViolation = 10,
    SafeDerivationFailed = 11,
}

/// `pallet_commitments::types::Registration`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Registration<'a> {
    pub deposit: crate::types::TaoBalance,
    pub block: u32,
    pub info: crate::types::CommitmentInfoView<'a>,
}

/// `pallet_commitments::types::UsageTracker`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UsageTracker {
    pub last_epoch: u64,
    pub used_space: u64,
}

/// `pallet_commitments::CommitBurnParameters`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CommitBurnParameters {
    pub enabled: bool,
    pub burn: crate::types::TaoBalance,
    pub min_burn: crate::types::TaoBalance,
    pub max_burn: crate::types::TaoBalance,
    pub half_life: u16,
    pub increase_mult: crate::types::SubstrateFixedU128,
    pub last_update_block: u64,
}

/// `pallet_commitments::pallet::Error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum CommitmentsError {
    TooManyFieldsInCommitmentInfo = 0,
    AccountNotAllowedCommit = 1,
    SpaceLimitExceeded = 2,
    UnexpectedUnreserveLeftover = 3,
    TimelockRevealFailedNotAllowed = 4,
    MechanismDoesNotExist = 5,
    AccountNotAuthorized = 6,
    BurnPriceLimitExceeded = 7,
    FreeCommitmentDisabled = 8,
    ChannelMigrationPending = 9,
}

/// `pallet_admin_utils::PqAuthorityRegistration`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PqAuthorityRegistration<'a> {
    pub account: crate::types::AccountId32,
    pub aura: crate::types::PqAuthorityId<'a>,
    pub grandpa: crate::types::PqAuthorityId<'a>,
}

/// `pallet_admin_utils::pallet::Error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum AdminUtilsError {
    SubnetDoesNotExist = 0,
    MaxValidatorsLargerThanMaxUIds = 1,
    MaxAllowedUIdsLessThanCurrentUIds = 2,
    BondsMovingAverageMaxReached = 3,
    NegativeSigmoidSteepness = 4,
    ValueNotInBounds = 5,
    MinAllowedUidsGreaterThanCurrentUids = 6,
    MinAllowedUidsGreaterThanMaxAllowedUids = 7,
    MaxAllowedUidsLessThanMinAllowedUids = 8,
    MaxAllowedUidsGreaterThanDefaultMaxAllowedUids = 9,
    InvalidValue = 10,
    NotPermittedOnRootSubnet = 11,
    PowRegistrationDisabled = 12,
    Deprecated = 13,
    CollateralLockShareTooHigh = 14,
    CollateralDrainRatioOutOfBounds = 15,
    GrandpaChangeDelayMustBeZero = 16,
    InvalidPqProofOfPossession = 17,
    IncompletePqAuthoritySet = 18,
    DuplicatePqAuthority = 19,
    PqConsensusAlreadyActivated = 20,
    PqAuraSlotNotInFuture = 21,
    PqGrandpaSignalNotInFuture = 22,
    PqConsensusChangeAlreadySignaled = 23,
    PqConsensusAuthorityChangeForbidden = 24,
    PqGrandpaSetIdOverflow = 25,
}

/// `pallet_safe_mode::pallet::Error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SafeModeError {
    Entered = 0,
    Exited = 1,
    NotConfigured = 2,
    NoDeposit = 3,
    AlreadyDeposited = 4,
    CannotReleaseYet = 5,
    CurrencyError = 6,
}

/// `fp_rpc::TransactionStatus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransactionStatus<'a> {
    pub transaction_hash: crate::types::H256,
    pub transaction_index: u32,
    pub from: crate::types::H160,
    pub to: Option<crate::types::H160>,
    pub contract_address: Option<crate::types::H160>,
    pub logs: crate::cursor::Cursor<'a, crate::types::Log<'a>>,
    pub logs_bloom: crate::types::Bloom,
}

/// `ethbloom::Bloom`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bloom(pub [u8; 256]);

impl From<[u8; 256]> for Bloom {
    fn from(value: [u8; 256]) -> Self {
        Self(value)
    }
}

impl From<Bloom> for [u8; 256] {
    fn from(value: Bloom) -> Self {
        value.0
    }
}

/// `ethereum::receipt::ReceiptV4`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceiptV4<'a> {
    Legacy(crate::types::Eip658ReceiptData<'a>),
    Eip2930(crate::types::Eip658ReceiptData<'a>),
    Eip1559(crate::types::Eip658ReceiptData<'a>),
    Eip7702(crate::types::Eip658ReceiptData<'a>),
}

/// `ethereum::receipt::EIP658ReceiptData`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Eip658ReceiptData<'a> {
    pub status_code: u8,
    pub used_gas: crate::types::U256,
    pub logs_bloom: crate::types::Bloom,
    pub logs: crate::cursor::Cursor<'a, crate::types::Log<'a>>,
}

/// `ethereum::block::Block`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EthereumBlock<'a> {
    pub header: crate::types::EthereumHeader<'a>,
    pub transactions: crate::cursor::Cursor<'a, crate::types::TransactionV3View<'a>>,
    pub ommers: crate::cursor::Cursor<'a, crate::types::EthereumHeader<'a>>,
}

/// `ethereum::header::Header`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EthereumHeader<'a> {
    pub parent_hash: crate::types::H256,
    pub ommers_hash: crate::types::H256,
    pub beneficiary: crate::types::H160,
    pub state_root: crate::types::H256,
    pub transactions_root: crate::types::H256,
    pub receipts_root: crate::types::H256,
    pub logs_bloom: crate::types::Bloom,
    pub difficulty: crate::types::U256,
    pub number: crate::types::U256,
    pub gas_limit: crate::types::U256,
    pub gas_used: crate::types::U256,
    pub timestamp: u64,
    pub extra_data: &'a [u8],
    pub mix_hash: crate::types::H256,
    pub nonce: crate::types::H64,
}

/// `ethereum_types::hash::H64`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct H64(pub [u8; 8]);

impl From<[u8; 8]> for H64 {
    fn from(value: [u8; 8]) -> Self {
        Self(value)
    }
}

impl From<H64> for [u8; 8] {
    fn from(value: H64) -> Self {
        value.0
    }
}

/// `pallet_ethereum::pallet::Error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum EthereumError {
    InvalidSignature = 0,
    PreLogExists = 1,
}

/// `pallet_evm::CodeMetadata`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CodeMetadata {
    pub size: u64,
    pub hash: crate::types::H256,
}

/// `pallet_evm::pallet::Error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum EvmError {
    BalanceLow = 0,
    FeeOverflow = 1,
    PaymentOverflow = 2,
    WithdrawFailed = 3,
    GasPriceTooLow = 4,
    InvalidNonce = 5,
    GasLimitTooLow = 6,
    GasLimitTooHigh = 7,
    InvalidChainId = 8,
    InvalidSignature = 9,
    Reentrancy = 10,
    TransactionMustComeFromEoa = 11,
    Undefined = 12,
    NotAllowed = 13,
    CreateOriginNotAllowed = 14,
    AuthorizationListTooLarge = 15,
}

/// `pallet_drand::pallet::Error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum DrandError {
    NoneValue = 0,
    StorageOverflow = 1,
    DrandConnectionFailure = 2,
    UnverifiedPulse = 3,
    InvalidRoundNumber = 4,
    PulseVerificationError = 5,
}

/// `pallet_crowdloan::CrowdloanInfo`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CrowdloanInfo<'a> {
    pub creator: crate::types::AccountId32,
    pub deposit: crate::types::TaoBalance,
    pub min_contribution: crate::types::TaoBalance,
    pub end: u32,
    pub cap: crate::types::TaoBalance,
    pub funds_account: crate::types::AccountId32,
    pub raised: crate::types::TaoBalance,
    pub target_address: Option<crate::types::AccountId32>,
    pub call: Option<crate::types::Bounded<'a>>,
    pub finalized: bool,
    pub contributors_count: u32,
}

/// `pallet_crowdloan::pallet::Error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum CrowdloanError {
    DepositTooLow = 0,
    CapTooLow = 1,
    MinimumContributionTooLow = 2,
    CannotEndInPast = 3,
    BlockDurationTooShort = 4,
    BlockDurationTooLong = 5,
    InsufficientBalance = 6,
    Overflow = 7,
    InvalidCrowdloanId = 8,
    CapRaised = 9,
    ContributionPeriodEnded = 10,
    ContributionTooLow = 11,
    InvalidOrigin = 12,
    AlreadyFinalized = 13,
    AlreadyFinalizing = 14,
    ContributionPeriodNotEnded = 15,
    NoContribution = 16,
    CapNotRaised = 17,
    Underflow = 18,
    CallUnavailable = 19,
    NotReadyToDissolve = 20,
    DepositCannotBeWithdrawn = 21,
    MaxContributorsReached = 22,
    InvalidFinalizationConfig = 23,
    MaxContributionReached = 24,
    MaximumContributionTooLow = 25,
    MinimumContributionTooHigh = 26,
    FundsNotSettled = 27,
    FinalizationCallNotAllowed = 28,
    CallWeightExceeded = 29,
}

/// `pallet_subtensor_swap::pallet::balancer::Balancer`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Balancer {
    pub quote: crate::types::Perquintill,
}

/// `sp_arithmetic::per_things::Perquintill`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Perquintill(pub u64);

impl From<u64> for Perquintill {
    fn from(value: u64) -> Self {
        Self(value)
    }
}

impl From<Perquintill> for u64 {
    fn from(value: Perquintill) -> Self {
        value.0
    }
}

/// `NonZeroU64`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NonZeroU64(pub u64);

impl From<u64> for NonZeroU64 {
    fn from(value: u64) -> Self {
        Self(value)
    }
}

impl From<NonZeroU64> for u64 {
    fn from(value: NonZeroU64) -> Self {
        value.0
    }
}

/// `pallet_subtensor_swap::pallet::pallet::Error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SubtensorSwapError {
    FeeRateTooHigh = 0,
    InsufficientInputAmount = 1,
    InsufficientLiquidity = 2,
    PriceLimitExceeded = 3,
    InsufficientBalance = 4,
    InvalidTickRange = 5,
    InvalidLiquidityValue = 6,
    ReservesTooLow = 7,
    MechanismDoesNotExist = 8,
    SubtokenDisabled = 9,
    ReservesOutOfBalance = 10,
    SwapInputTooLarge = 11,
    Deprecated = 12,
}

/// `pallet_contracts::wasm::CodeInfo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CodeInfo {
    pub owner: crate::types::AccountId32,
    pub deposit: crate::types::TaoBalance,
    pub refcount: u64,
    pub determinism: crate::types::Determinism,
    pub code_len: u32,
}

/// `pallet_contracts::storage::ContractInfo`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ContractInfo<'a> {
    pub trie_id: &'a [u8],
    pub code_hash: crate::types::H256,
    pub storage_bytes: u32,
    pub storage_items: u32,
    pub storage_byte_deposit: crate::types::TaoBalance,
    pub storage_item_deposit: crate::types::TaoBalance,
    pub storage_base_deposit: crate::types::TaoBalance,
    pub delegate_dependencies:
        crate::cursor::Cursor<'a, (crate::types::H256, crate::types::TaoBalance)>,
}

/// `pallet_contracts::storage::DeletionQueueManager`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DeletionQueueManager {
    pub insert_counter: u32,
    pub delete_counter: u32,
}

/// `pallet_contracts::schedule::Schedule`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Schedule {
    pub limits: crate::types::Limits,
    pub instruction_weights: crate::types::InstructionWeights,
}

/// `pallet_contracts::schedule::Limits`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Limits {
    pub event_topics: u32,
    pub memory_pages: u32,
    pub subject_len: u32,
    pub payload_len: u32,
    pub runtime_memory: u32,
    pub validator_runtime_memory: u32,
    pub event_ref_time: u64,
}

/// `pallet_contracts::schedule::InstructionWeights`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InstructionWeights {
    pub base: u32,
}

/// `pallet_contracts::ApiVersion`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ApiVersion(pub u16);

impl From<u16> for ApiVersion {
    fn from(value: u16) -> Self {
        Self(value)
    }
}

impl From<ApiVersion> for u16 {
    fn from(value: ApiVersion) -> Self {
        value.0
    }
}

/// `pallet_contracts::pallet::Error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ContractsError {
    InvalidSchedule = 0,
    InvalidCallFlags = 1,
    OutOfGas = 2,
    OutputBufferTooSmall = 3,
    TransferFailed = 4,
    MaxCallDepthReached = 5,
    ContractNotFound = 6,
    CodeTooLarge = 7,
    CodeNotFound = 8,
    CodeInfoNotFound = 9,
    OutOfBounds = 10,
    DecodingFailed = 11,
    ContractTrapped = 12,
    ValueTooLarge = 13,
    TerminatedWhileReentrant = 14,
    InputForwarded = 15,
    RandomSubjectTooLong = 16,
    TooManyTopics = 17,
    NoChainExtension = 18,
    XcmDecodeFailed = 19,
    DuplicateContract = 20,
    TerminatedInConstructor = 21,
    ReentranceDenied = 22,
    StateChangeDenied = 23,
    StorageDepositNotEnoughFunds = 24,
    StorageDepositLimitExhausted = 25,
    CodeInUse = 26,
    ContractReverted = 27,
    CodeRejected = 28,
    Indeterministic = 29,
    MigrationInProgress = 30,
    NoMigrationPerformed = 31,
    MaxDelegateDependenciesReached = 32,
    DelegateDependencyNotFound = 33,
    DelegateDependencyAlreadyExists = 34,
    CannotAddSelfAsDelegateDependency = 35,
    OutOfTransientStorage = 36,
}

/// `pallet_shield::pallet::PendingExtrinsic`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PendingExtrinsic<'a> {
    pub who: crate::types::AccountId32,
    pub encrypted_call: &'a [u8],
    pub submitted_at: u32,
}

/// `pallet_shield::pallet::Error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ShieldError {
    BadEncKeyLen = 0,
    Unreachable = 1,
    TooManyPendingExtrinsics = 2,
    WeightExceedsAbsoluteMax = 3,
}

/// `pallet_limit_orders::OrderStatus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderStatus {
    Fulfilled,
    PartiallyFilled(u64),
    Cancelled,
}

/// `pallet_limit_orders::authorization::AccountOrderApprovals`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AccountOrderApprovals<'a> {
    pub highest_nonce: Option<u64>,
    pub orders: crate::cursor::Cursor<'a, (u64, crate::types::OrderApproval)>,
}

/// `pallet_limit_orders::authorization::OrderApproval`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrderApproval {
    pub id: crate::types::H256,
    pub commitment: [u8; 64],
    pub expiry: u64,
    pub status: Option<crate::types::OrderStatus>,
}

/// `pallet_limit_orders::v2::LinkedOutput`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkedOutput {
    pub signer: crate::types::AccountId32,
    pub asset: crate::types::LinkedAsset,
    pub total: u64,
    pub expires_at: u64,
}

/// `pallet_limit_orders::pallet::Error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum LimitOrdersError {
    InvalidSignature = 0,
    OrderAlreadyProcessed = 1,
    OrderCancelled = 2,
    OrderExpired = 3,
    PriceConditionNotMet = 4,
    Unauthorized = 5,
    SwapReturnedZero = 6,
    RootNetUidNotAllowed = 7,
    OrderNetUidMismatch = 8,
    LimitOrdersDisabled = 9,
    RelayerMissMatch = 10,
    PartialFillsNotEnabled = 11,
    IncorrectPartialFillAmount = 12,
    RelayerRequiredForPartialFill = 13,
    ChainIdMismatch = 14,
    PalletHotkeyNotRegistered = 15,
    ArithmeticOverflow = 16,
    DuplicateOrderInBatch = 17,
    ZeroShareInBatch = 18,
    NoLinkedOutput = 19,
    LinkedOutputSignerMismatch = 20,
    LinkedOutputAssetMismatch = 21,
    LinkedOutputExpired = 22,
    LinkedAmountResolvedToZero = 23,
    PartialFillNotSupportedForLinkedAmount = 24,
    PartialFillNotSupportedForProvider = 25,
    LinkedOutputNotPrunable = 26,
    OrderSignerFrozen = 27,
    OrderNonceUsed = 28,
    OrderNotApproved = 29,
    OrderBatchTooLarge = 30,
    InvalidAuthorizationMode = 31,
    TooManyApprovedOrders = 32,
    OrderAccountMissing = 33,
}

/// `pallet_hashed_accounts::AccountRecord`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccountRecord {
    pub descriptor: crate::types::SubtensorHashedDescriptor,
    pub generation: u64,
    pub commitment: [u8; 32],
}

/// `pallet_hashed_accounts::mldsa::MlDsaAccountRecord`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MlDsaAccountRecord {
    pub descriptor: crate::types::MldsaDescriptor,
    pub generation: u64,
    pub commitment: [u8; 64],
}

/// `pallet_hashed_accounts::mldsa::DerivedAuthorityRecord`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DerivedAuthorityRecord<'a> {
    pub descriptor: crate::types::DerivedDescriptorView<'a>,
    pub pq_dependencies: crate::cursor::Cursor<'a, crate::types::AccountId32>,
    pub depth: u8,
    pub nodes: u32,
}

/// `pallet_hashed_accounts::pallet::Error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum HashedAccountsError {
    Disabled = 0,
    UnsupportedDescriptor = 1,
    DescriptorMismatch = 2,
    NotRegistered = 3,
    WrongGeneration = 4,
    WrongCommitment = 5,
    InvalidNextCommitment = 6,
    GenerationExhausted = 7,
    InvalidSignature = 8,
    AliasCollision = 9,
    AuthenticationKindConflict = 10,
    InvalidDerivedAuthority = 11,
    DerivedAuthorityTooComplex = 12,
    RegistrationDepositTooHigh = 13,
}

/// `pallet_pq_keys::BoundPqKey`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoundPqKey<'a> {
    pub scheme: crate::types::PqScheme,
    pub public: &'a [u8],
}

/// `pallet_pq_keys::H160IndexProgress`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum H160IndexProgress {
    Revealed(Option<crate::types::H160>),
    Rotating(Option<crate::types::H160>),
    Complete,
}

/// `pallet_pq_keys::pallet::Error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum PqKeysError {
    AlreadyBound = 0,
    MigrationLimitReached = 1,
    InvalidMigrationProof = 2,
    InvalidPublicKey = 3,
    InvalidPqSignature = 4,
    EcFrozen = 5,
    InvalidEthereumSignature = 6,
    IncompatibleEvmMapping = 7,
    UnboundH160 = 8,
    UnsupportedKeyAlgorithm = 9,
    InvalidKeyCommitment = 10,
    CommitmentMismatch = 11,
    RepeatedRollingCommitment = 12,
    RollingSignatureNotPrepared = 13,
    RevealAlreadyBound = 14,
    BindingNotAllowed = 15,
    AccountStateRequired = 16,
    SudoNotPqProtected = 17,
    MigrationNotActive = 18,
    InvalidRotatingDescriptor = 19,
    SudoKeyUnset = 20,
    BindingIndexRepairPending = 21,
}

/// `pallet_lending::types::Position`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub q: u64,
    pub proceeds: u64,
    pub collateral: u64,
    pub opened_at: u32,
    pub accrual: crate::types::Accrual,
    pub charge_by: u32,
    pub kind: crate::types::ShortKind,
    pub lifted_tao: u64,
    pub interest_base: Option<u64>,
}

/// `pallet_lending::types::Accrual`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Accrual {
    pub seen: crate::types::DebtSums,
    pub remainder: u128,
    pub due: u64,
}

/// `pallet_lending::math::DebtSums`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DebtSums {
    pub base: crate::types::U256,
    pub stretched: crate::types::U256,
    pub capped: crate::types::U256,
}

/// `pallet_lending::types::ShortRootLock`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShortRootLock {
    pub hotkey: crate::types::AccountId32,
    pub locked: u64,
}

/// `pallet_lending::types::LongPosition`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LongPosition {
    pub lifted_tao: u64,
    pub lifted_alpha: u64,
    pub collateral: u64,
    pub hotkey: crate::types::AccountId32,
    pub opened_at: u32,
    pub accrual: crate::types::LongAccrual,
    pub charge_by: u32,
}

/// `pallet_lending::types::LongAccrual`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LongAccrual {
    pub seen: crate::types::RateSums,
    pub remainder: u128,
}

/// `pallet_lending::math::RateSums`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RateSums {
    pub base: u128,
    pub cap: u128,
}

/// `pallet_lending::types::Side`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Side {
    Short = 0,
    Long = 1,
    BuyLong = 2,
}

/// `pallet_lending::types::DebtIndex`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DebtIndex {
    pub sums: crate::types::DebtSums,
    pub rates: crate::types::RateSums,
    pub at: u32,
}

/// `pallet_lending::types::BlockStartPool`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BlockStartPool {
    pub at: u32,
    pub tao: u64,
    pub alpha: u64,
    pub spot: crate::types::SubstrateFixedU128,
}

/// `pallet_lending::schedule::Lane`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Lane {
    Charge = 0,
    ShortEnd = 1,
    LongEnd = 2,
}

/// `pallet_lending::pallet::Error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum LendingError {
    ShortingDisabled = 0,
    DissolutionInProgress = 1,
    SubnetNotInEmission = 2,
    PositionExists = 3,
    TooManyPositions = 4,
    NoPosition = 5,
    InvalidAmount = 6,
    AlphaSupplyCap = 7,
    SlippageExceeded = 8,
    BelowMinNotional = 9,
    ShortInterestCapExceeded = 10,
    CoverageNotMet = 11,
    InsufficientBalance = 12,
    CloseInsolvent = 13,
    InvalidParams = 14,
    Overflow = 15,
    LongingDisabled = 16,
    LongInterestCapExceeded = 17,
    InsufficientStake = 18,
    BuyLongingDisabled = 19,
    BuyBackUnderfilled = 20,
    StableSubnetNotAllowed = 21,
}

/// `sp_runtime::ExtrinsicInclusionMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ExtrinsicInclusionMode {
    AllExtrinsics = 0,
    OnlyInherents = 1,
}

/// `sp_core::OpaqueMetadata`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OpaqueMetadata<'a>(pub &'a [u8]);

impl<'a> From<&'a [u8]> for OpaqueMetadata<'a> {
    fn from(value: &'a [u8]) -> Self {
        Self(value)
    }
}

impl<'a> From<OpaqueMetadata<'a>> for &'a [u8] {
    fn from(value: OpaqueMetadata<'a>) -> Self {
        value.0
    }
}

/// `sp_runtime::transaction_validity::TransactionValidityError`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransactionValidityError {
    Invalid(crate::types::InvalidTransaction),
    Unknown(crate::types::UnknownTransaction),
}

/// `sp_runtime::transaction_validity::InvalidTransaction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidTransaction {
    Call,
    Payment,
    Future,
    Stale,
    BadProof,
    AncientBirthBlock,
    ExhaustsResources,
    Custom(u8),
    BadMandatory,
    MandatoryValidation,
    BadSigner,
    IndeterminateImplicit,
    UnknownOrigin,
}

/// `sp_runtime::transaction_validity::UnknownTransaction`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnknownTransaction {
    CannotLookup,
    NoUnsignedValidator,
    Custom(u8),
}

/// `sp_inherents::InherentData`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InherentData<'a> {
    pub data: &'a [([u8; 8], &'a [u8])],
}

/// `sp_inherents::InherentData`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InherentDataView<'a> {
    pub data: crate::cursor::Cursor<'a, ([u8; 8], &'a [u8])>,
}

/// `sp_inherents::CheckInherentsResult`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CheckInherentsResult<'a> {
    pub okay: bool,
    pub fatal_error: bool,
    pub errors: crate::types::InherentDataView<'a>,
}

/// `sp_runtime::transaction_validity::TransactionSource`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TransactionSource {
    InBlock = 0,
    Local = 1,
    External = 2,
}

/// `sp_runtime::transaction_validity::ValidTransaction`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ValidTransaction<'a> {
    pub priority: u64,
    pub requires: crate::cursor::Cursor<'a, &'a [u8]>,
    pub provides: crate::cursor::Cursor<'a, &'a [u8]>,
    pub longevity: u64,
    pub propagate: bool,
}

/// `sp_consensus_slots::SlotDuration`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SlotDuration(pub u64);

impl From<u64> for SlotDuration {
    fn from(value: u64) -> Self {
        Self(value)
    }
}

impl From<SlotDuration> for u64 {
    fn from(value: SlotDuration) -> Self {
        value.0
    }
}

/// `sp_consensus_aura::sr25519::app_sr25519::Public`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AppSr25519Public(pub [u8; 32]);

impl From<[u8; 32]> for AppSr25519Public {
    fn from(value: [u8; 32]) -> Self {
        Self(value)
    }
}

impl From<AppSr25519Public> for [u8; 32] {
    fn from(value: AppSr25519Public) -> Self {
        value.0
    }
}

/// `sp_core::crypto::KeyTypeId`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KeyTypeId(pub [u8; 4]);

impl From<[u8; 4]> for KeyTypeId {
    fn from(value: [u8; 4]) -> Self {
        Self(value)
    }
}

impl From<KeyTypeId> for [u8; 4] {
    fn from(value: KeyTypeId) -> Self {
        value.0
    }
}

/// `sp_runtime::OpaqueValue`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OpaqueValue<'a>(pub &'a [u8]);

impl<'a> From<&'a [u8]> for OpaqueValue<'a> {
    fn from(value: &'a [u8]) -> Self {
        Self(value)
    }
}

impl<'a> From<OpaqueValue<'a>> for &'a [u8] {
    fn from(value: OpaqueValue<'a>) -> Self {
        value.0
    }
}

/// `pallet_transaction_payment::types::RuntimeDispatchInfo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeDispatchInfo {
    pub weight: crate::types::Weight,
    pub class: crate::types::DispatchClass,
    pub partial_fee: crate::types::TaoBalance,
}

/// `pallet_transaction_payment::types::FeeDetails`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FeeDetails {
    pub inclusion_fee: Option<crate::types::InclusionFee>,
    pub tip: crate::types::TaoBalance,
}

/// `pallet_transaction_payment::types::InclusionFee`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InclusionFee {
    pub base_fee: crate::types::TaoBalance,
    pub len_fee: crate::types::TaoBalance,
    pub adjusted_weight_fee: crate::types::TaoBalance,
}

/// `evm::backend::Basic`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Basic {
    pub balance: crate::types::U256,
    pub nonce: crate::types::U256,
}

/// `fp_evm::ExecutionInfoV2`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExecutionInfoV2Bytes<'a> {
    pub exit_reason: crate::types::EvmCoreExitReason<'a>,
    pub value: &'a [u8],
    pub used_gas: crate::types::UsedGas,
    pub weight_info: Option<crate::types::WeightInfo>,
    pub logs: crate::cursor::Cursor<'a, crate::types::Log<'a>>,
}

/// `fp_evm::UsedGas`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UsedGas {
    pub standard: crate::types::U256,
    pub effective: crate::types::U256,
}

/// `fp_evm::WeightInfo`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WeightInfo {
    pub ref_time_limit: Option<u64>,
    pub proof_size_limit: Option<u64>,
    pub ref_time_usage: Option<u64>,
    pub proof_size_usage: Option<u64>,
}

/// `fp_evm::ExecutionInfoV2`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExecutionInfoV2H160<'a> {
    pub exit_reason: crate::types::EvmCoreExitReason<'a>,
    pub value: crate::types::H160,
    pub used_gas: crate::types::UsedGas,
    pub weight_info: Option<crate::types::WeightInfo>,
    pub logs: crate::cursor::Cursor<'a, crate::types::Log<'a>>,
}

/// `pallet_contracts::primitives::ContractResult`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContractResultExecReturnValue<'a> {
    pub gas_consumed: crate::types::Weight,
    pub gas_required: crate::types::Weight,
    pub storage_deposit: crate::types::StorageDeposit,
    pub debug_message: &'a [u8],
    pub result: Result<crate::types::ExecReturnValue<'a>, crate::types::DispatchError>,
    pub events: Option<crate::cursor::Cursor<'a, crate::types::EventRecord<'a>>>,
}

/// `pallet_contracts::primitives::ExecReturnValue`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ExecReturnValue<'a> {
    pub flags: crate::types::ReturnFlags,
    pub data: &'a [u8],
}

/// `pallet_contracts_uapi::flags::ReturnFlags`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReturnFlags {
    pub bits: u32,
}

/// `pallet_contracts::primitives::StorageDeposit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageDeposit {
    Refund(crate::types::TaoBalance),
    Charge(crate::types::TaoBalance),
}

/// `pallet_contracts::primitives::Code`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Code<'a> {
    Upload(&'a [u8]),
    Existing(crate::types::H256),
}

/// `pallet_contracts::primitives::ContractResult`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContractResultInstantiateReturnValue<'a> {
    pub gas_consumed: crate::types::Weight,
    pub gas_required: crate::types::Weight,
    pub storage_deposit: crate::types::StorageDeposit,
    pub debug_message: &'a [u8],
    pub result: Result<crate::types::InstantiateReturnValue<'a>, crate::types::DispatchError>,
    pub events: Option<crate::cursor::Cursor<'a, crate::types::EventRecord<'a>>>,
}

/// `pallet_contracts::primitives::InstantiateReturnValue`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InstantiateReturnValue<'a> {
    pub result: crate::types::ExecReturnValue<'a>,
    pub account_id: crate::types::AccountId32,
}

/// `pallet_contracts::primitives::CodeUploadReturnValue`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CodeUploadReturnValue {
    pub code_hash: crate::types::H256,
    pub deposit: crate::types::TaoBalance,
}

/// `pallet_contracts::primitives::ContractAccessError`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ContractAccessError {
    DoesntExist = 0,
    KeyDecodingFailed = 1,
    MigrationInProgress = 2,
}

/// `pallet_subtensor::rpc_info::delegate_info::DelegateInfo`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DelegateInfo<'a> {
    pub delegate_ss58: crate::types::AccountId32,
    pub take: crate::types::PerU16,
    pub nominators: crate::cursor::Cursor<
        'a,
        (crate::types::AccountId32, crate::cursor::Cursor<'a, (crate::types::NetUid, u64)>),
    >,
    pub owner_ss58: crate::types::AccountId32,
    pub registrations: crate::cursor::Cursor<'a, crate::types::NetUid>,
    pub validator_permits: crate::cursor::Cursor<'a, crate::types::NetUid>,
    pub return_per_1000: u64,
    pub total_daily_return: u64,
}

/// `pallet_subtensor::rpc_info::neuron_info::NeuronInfo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NeuronInfo<'a> {
    pub hotkey: crate::types::AccountId32,
    pub coldkey: crate::types::AccountId32,
    pub uid: u16,
    pub netuid: crate::types::NetUid,
    pub active: bool,
    pub axon_info: crate::types::AxonInfo,
    pub prometheus_info: crate::types::PrometheusInfo,
    pub stake: crate::cursor::Cursor<'a, (crate::types::AccountId32, crate::types::AlphaBalance)>,
    pub rank: u16,
    pub emission: crate::types::AlphaBalance,
    pub incentive: crate::types::PerU16,
    pub consensus: crate::types::PerU16,
    pub trust: crate::types::PerU16,
    pub validator_trust: crate::types::PerU16,
    pub dividends: crate::types::PerU16,
    pub last_update: u64,
    pub validator_permit: bool,
    pub weights: crate::cursor::Cursor<'a, (u16, u16)>,
    pub bonds: crate::cursor::Cursor<'a, (u16, u16)>,
    pub pruning_score: u16,
}

/// `pallet_subtensor::rpc_info::neuron_info::NeuronInfoLite`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NeuronInfoLite<'a> {
    pub hotkey: crate::types::AccountId32,
    pub coldkey: crate::types::AccountId32,
    pub uid: u16,
    pub netuid: crate::types::NetUid,
    pub active: bool,
    pub axon_info: crate::types::AxonInfo,
    pub prometheus_info: crate::types::PrometheusInfo,
    pub stake: crate::cursor::Cursor<'a, (crate::types::AccountId32, crate::types::AlphaBalance)>,
    pub rank: u16,
    pub emission: crate::types::AlphaBalance,
    pub incentive: crate::types::PerU16,
    pub consensus: crate::types::PerU16,
    pub trust: crate::types::PerU16,
    pub validator_trust: crate::types::PerU16,
    pub dividends: crate::types::PerU16,
    pub last_update: u64,
    pub validator_permit: bool,
    pub pruning_score: u16,
}

/// `pallet_subtensor::rpc_info::subnet_info::SubnetInfo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubnetInfo<'a> {
    pub netuid: crate::types::NetUid,
    pub rho: u16,
    pub kappa: u16,
    pub difficulty: u64,
    pub immunity_period: u16,
    pub max_allowed_validators: u16,
    pub min_allowed_weights: u16,
    pub max_weights_limit: u16,
    pub scaling_law_power: u16,
    pub subnetwork_n: u16,
    pub max_allowed_uids: u16,
    pub blocks_since_last_step: u64,
    pub tempo: u16,
    pub network_modality: u16,
    pub network_connect: crate::cursor::Cursor<'a, [u16; 2]>,
    pub emission_values: u64,
    pub burn: crate::types::TaoBalance,
    pub owner: crate::types::AccountId32,
}

/// `pallet_subtensor::rpc_info::subnet_info::SubnetInfov2`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubnetInfov2<'a> {
    pub netuid: crate::types::NetUid,
    pub rho: u16,
    pub kappa: u16,
    pub difficulty: u64,
    pub immunity_period: u16,
    pub max_allowed_validators: u16,
    pub min_allowed_weights: u16,
    pub max_weights_limit: u16,
    pub scaling_law_power: u16,
    pub subnetwork_n: u16,
    pub max_allowed_uids: u16,
    pub blocks_since_last_step: u64,
    pub tempo: u16,
    pub network_modality: u16,
    pub network_connect: crate::cursor::Cursor<'a, [u16; 2]>,
    pub emission_value: u64,
    pub burn: crate::types::TaoBalance,
    pub owner: crate::types::AccountId32,
    pub identity: Option<crate::types::SubnetIdentityV3<'a>>,
}

/// `pallet_subtensor::rpc_info::subnet_info::SubnetHyperparams`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SubnetHyperparams {
    pub rho: u16,
    pub kappa: u16,
    pub immunity_period: u16,
    pub min_allowed_weights: u16,
    pub max_weights_limit: u16,
    pub tempo: u16,
    pub min_difficulty: u64,
    pub max_difficulty: u64,
    pub weights_version: u64,
    pub weights_rate_limit: u64,
    pub adjustment_interval: u16,
    pub activity_cutoff: u64,
    pub registration_allowed: bool,
    pub target_regs_per_interval: u16,
    pub min_burn: crate::types::TaoBalance,
    pub max_burn: crate::types::TaoBalance,
    pub bonds_moving_avg: u64,
    pub max_regs_per_block: u16,
    pub serving_rate_limit: u64,
    pub max_validators: u16,
    pub adjustment_alpha: u64,
    pub difficulty: u64,
    pub commit_reveal_period: u64,
    pub commit_reveal_weights_enabled: bool,
    pub alpha_high: u16,
    pub alpha_low: u16,
    pub liquid_alpha_enabled: bool,
}

/// `pallet_subtensor::rpc_info::subnet_info::SubnetHyperparamsV2`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SubnetHyperparamsV2 {
    pub rho: u16,
    pub kappa: u16,
    pub immunity_period: u16,
    pub min_allowed_weights: u16,
    pub max_weights_limit: u16,
    pub tempo: u16,
    pub min_difficulty: u64,
    pub max_difficulty: u64,
    pub weights_version: u64,
    pub weights_rate_limit: u64,
    pub adjustment_interval: u16,
    pub activity_cutoff: u64,
    pub registration_allowed: bool,
    pub target_regs_per_interval: u16,
    pub min_burn: crate::types::TaoBalance,
    pub max_burn: crate::types::TaoBalance,
    pub bonds_moving_avg: u64,
    pub max_regs_per_block: u16,
    pub serving_rate_limit: u64,
    pub max_validators: u16,
    pub adjustment_alpha: u64,
    pub difficulty: u64,
    pub commit_reveal_period: u64,
    pub commit_reveal_weights_enabled: bool,
    pub alpha_high: u16,
    pub alpha_low: u16,
    pub liquid_alpha_enabled: bool,
    pub alpha_sigmoid_steepness: crate::types::FixedI64,
    pub yuma_version: u16,
    pub subnet_is_active: bool,
    pub transfers_enabled: bool,
    pub bonds_reset_enabled: bool,
    pub user_liquidity_enabled: bool,
}

/// `substrate_fixed::FixedI64`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FixedI64 {
    pub bits: i64,
}

/// `pallet_subtensor::rpc_info::dynamic_info::DynamicInfo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DynamicInfo<'a> {
    pub netuid: crate::types::NetUid,
    pub owner_hotkey: crate::types::AccountId32,
    pub owner_coldkey: crate::types::AccountId32,
    pub subnet_name: crate::cursor::Cursor<'a, u8>,
    pub token_symbol: crate::cursor::Cursor<'a, u8>,
    pub tempo: u16,
    pub last_step: u64,
    pub blocks_since_last_step: u64,
    pub emission: u64,
    pub alpha_in: crate::types::AlphaBalance,
    pub alpha_out: crate::types::AlphaBalance,
    pub tao_in: crate::types::TaoBalance,
    pub alpha_out_emission: crate::types::AlphaBalance,
    pub alpha_in_emission: crate::types::AlphaBalance,
    pub tao_in_emission: crate::types::TaoBalance,
    pub pending_alpha_emission: crate::types::AlphaBalance,
    pub pending_root_emission: crate::types::TaoBalance,
    pub subnet_volume: u128,
    pub network_registered_at: u64,
    pub subnet_identity: Option<crate::types::SubnetIdentityV3<'a>>,
    pub moving_price: crate::types::FixedI128,
}

/// `pallet_subtensor::rpc_info::metagraph::Metagraph`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Metagraph<'a> {
    pub netuid: crate::types::NetUid,
    pub name: crate::cursor::Cursor<'a, u8>,
    pub symbol: crate::cursor::Cursor<'a, u8>,
    pub identity: Option<crate::types::SubnetIdentityV3<'a>>,
    pub network_registered_at: u64,
    pub owner_hotkey: crate::types::AccountId32,
    pub owner_coldkey: crate::types::AccountId32,
    pub block: u64,
    pub tempo: u16,
    pub last_step: u64,
    pub blocks_since_last_step: u64,
    pub subnet_emission: u64,
    pub alpha_in: crate::types::AlphaBalance,
    pub alpha_out: crate::types::AlphaBalance,
    pub tao_in: crate::types::TaoBalance,
    pub alpha_out_emission: crate::types::AlphaBalance,
    pub alpha_in_emission: crate::types::AlphaBalance,
    pub tao_in_emission: crate::types::TaoBalance,
    pub pending_alpha_emission: crate::types::AlphaBalance,
    pub pending_root_emission: crate::types::TaoBalance,
    pub subnet_volume: u128,
    pub moving_price: crate::types::FixedI128,
    pub rho: u16,
    pub kappa: u16,
    pub min_allowed_weights: u16,
    pub max_weights_limit: u16,
    pub weights_version: u64,
    pub weights_rate_limit: u64,
    pub activity_cutoff: u64,
    pub max_validators: u16,
    pub num_uids: u16,
    pub max_uids: u16,
    pub burn: crate::types::TaoBalance,
    pub difficulty: u64,
    pub registration_allowed: bool,
    pub pow_registration_allowed: bool,
    pub immunity_period: u16,
    pub min_difficulty: u64,
    pub max_difficulty: u64,
    pub min_burn: crate::types::TaoBalance,
    pub max_burn: crate::types::TaoBalance,
    pub adjustment_alpha: u64,
    pub adjustment_interval: u16,
    pub target_regs_per_interval: u16,
    pub max_regs_per_block: u16,
    pub serving_rate_limit: u64,
    pub commit_reveal_weights_enabled: bool,
    pub commit_reveal_period: u64,
    pub liquid_alpha_enabled: bool,
    pub alpha_high: u16,
    pub alpha_low: u16,
    pub bonds_moving_avg: u64,
    pub hotkeys: crate::cursor::Cursor<'a, crate::types::AccountId32>,
    pub coldkeys: crate::cursor::Cursor<'a, crate::types::AccountId32>,
    pub identities: crate::cursor::Cursor<'a, Option<crate::types::ChainIdentityV2<'a>>>,
    pub axons: crate::cursor::Cursor<'a, crate::types::AxonInfo>,
    pub active: crate::cursor::Cursor<'a, bool>,
    pub validator_permit: crate::cursor::Cursor<'a, bool>,
    pub pruning_score: crate::cursor::Cursor<'a, u16>,
    pub last_update: crate::cursor::Cursor<'a, u64>,
    pub emission: crate::cursor::Cursor<'a, crate::types::AlphaBalance>,
    pub dividends: crate::cursor::Cursor<'a, crate::types::PerU16>,
    pub incentives: crate::cursor::Cursor<'a, crate::types::PerU16>,
    pub consensus: crate::cursor::Cursor<'a, crate::types::PerU16>,
    pub trust: crate::cursor::Cursor<'a, crate::types::PerU16>,
    pub rank: crate::cursor::Cursor<'a, u16>,
    pub block_at_registration: crate::cursor::Cursor<'a, u64>,
    pub alpha_stake: crate::cursor::Cursor<'a, crate::types::AlphaBalance>,
    pub tao_stake: crate::cursor::Cursor<'a, crate::types::TaoBalance>,
    pub total_stake: crate::cursor::Cursor<'a, crate::types::TaoBalance>,
    pub tao_dividends_per_hotkey:
        crate::cursor::Cursor<'a, (crate::types::AccountId32, crate::types::TaoBalance)>,
    pub alpha_dividends_per_hotkey:
        crate::cursor::Cursor<'a, (crate::types::AccountId32, crate::types::AlphaBalance)>,
    pub collateral_locked: crate::cursor::Cursor<'a, crate::types::AlphaBalance>,
    pub collateral_min: crate::cursor::Cursor<'a, crate::types::AlphaBalance>,
    pub collateral_earned: crate::cursor::Cursor<'a, crate::types::AlphaBalance>,
}

/// `pallet_subtensor::rpc_info::show_subnet::SubnetState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubnetState<'a> {
    pub netuid: crate::types::NetUid,
    pub hotkeys: crate::cursor::Cursor<'a, crate::types::AccountId32>,
    pub coldkeys: crate::cursor::Cursor<'a, crate::types::AccountId32>,
    pub active: crate::cursor::Cursor<'a, bool>,
    pub validator_permit: crate::cursor::Cursor<'a, bool>,
    pub pruning_score: crate::cursor::Cursor<'a, u16>,
    pub last_update: crate::cursor::Cursor<'a, u64>,
    pub emission: crate::cursor::Cursor<'a, crate::types::AlphaBalance>,
    pub dividends: crate::cursor::Cursor<'a, crate::types::PerU16>,
    pub incentives: crate::cursor::Cursor<'a, crate::types::PerU16>,
    pub consensus: crate::cursor::Cursor<'a, crate::types::PerU16>,
    pub trust: crate::cursor::Cursor<'a, crate::types::PerU16>,
    pub rank: crate::cursor::Cursor<'a, u16>,
    pub block_at_registration: crate::cursor::Cursor<'a, u64>,
    pub alpha_stake: crate::cursor::Cursor<'a, crate::types::AlphaBalance>,
    pub tao_stake: crate::cursor::Cursor<'a, crate::types::TaoBalance>,
    pub total_stake: crate::cursor::Cursor<'a, crate::types::TaoBalance>,
    pub emission_history:
        crate::cursor::Cursor<'a, crate::cursor::Cursor<'a, crate::types::AlphaBalance>>,
}

/// `pallet_subtensor::rpc_info::metagraph::SelectiveMetagraph`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SelectiveMetagraph<'a> {
    pub netuid: crate::types::NetUid,
    pub name: Option<crate::cursor::Cursor<'a, u8>>,
    pub symbol: Option<crate::cursor::Cursor<'a, u8>>,
    pub identity: Option<Option<crate::types::SubnetIdentityV3<'a>>>,
    pub network_registered_at: Option<u64>,
    pub owner_hotkey: Option<crate::types::AccountId32>,
    pub owner_coldkey: Option<crate::types::AccountId32>,
    pub block: Option<u64>,
    pub tempo: Option<u16>,
    pub last_step: Option<u64>,
    pub blocks_since_last_step: Option<u64>,
    pub subnet_emission: Option<u64>,
    pub alpha_in: Option<crate::types::AlphaBalance>,
    pub alpha_out: Option<crate::types::AlphaBalance>,
    pub tao_in: Option<crate::types::TaoBalance>,
    pub alpha_out_emission: Option<crate::types::AlphaBalance>,
    pub alpha_in_emission: Option<crate::types::AlphaBalance>,
    pub tao_in_emission: Option<crate::types::TaoBalance>,
    pub pending_alpha_emission: Option<crate::types::AlphaBalance>,
    pub pending_root_emission: Option<crate::types::TaoBalance>,
    pub subnet_volume: Option<u128>,
    pub moving_price: Option<crate::types::FixedI128>,
    pub rho: Option<u16>,
    pub kappa: Option<u16>,
    pub min_allowed_weights: Option<u16>,
    pub max_weights_limit: Option<u16>,
    pub weights_version: Option<u64>,
    pub weights_rate_limit: Option<u64>,
    pub activity_cutoff: Option<u64>,
    pub max_validators: Option<u16>,
    pub num_uids: Option<u16>,
    pub max_uids: Option<u16>,
    pub burn: Option<crate::types::TaoBalance>,
    pub difficulty: Option<u64>,
    pub registration_allowed: Option<bool>,
    pub pow_registration_allowed: Option<bool>,
    pub immunity_period: Option<u16>,
    pub min_difficulty: Option<u64>,
    pub max_difficulty: Option<u64>,
    pub min_burn: Option<crate::types::TaoBalance>,
    pub max_burn: Option<crate::types::TaoBalance>,
    pub adjustment_alpha: Option<u64>,
    pub adjustment_interval: Option<u16>,
    pub target_regs_per_interval: Option<u16>,
    pub max_regs_per_block: Option<u16>,
    pub serving_rate_limit: Option<u64>,
    pub commit_reveal_weights_enabled: Option<bool>,
    pub commit_reveal_period: Option<u64>,
    pub liquid_alpha_enabled: Option<bool>,
    pub alpha_high: Option<u16>,
    pub alpha_low: Option<u16>,
    pub bonds_moving_avg: Option<u64>,
    pub hotkeys: Option<crate::cursor::Cursor<'a, crate::types::AccountId32>>,
    pub coldkeys: Option<crate::cursor::Cursor<'a, crate::types::AccountId32>>,
    pub identities: Option<crate::cursor::Cursor<'a, Option<crate::types::ChainIdentityV2<'a>>>>,
    pub axons: Option<crate::cursor::Cursor<'a, crate::types::AxonInfo>>,
    pub active: Option<crate::cursor::Cursor<'a, bool>>,
    pub validator_permit: Option<crate::cursor::Cursor<'a, bool>>,
    pub pruning_score: Option<crate::cursor::Cursor<'a, u16>>,
    pub last_update: Option<crate::cursor::Cursor<'a, u64>>,
    pub emission: Option<crate::cursor::Cursor<'a, crate::types::AlphaBalance>>,
    pub dividends: Option<crate::cursor::Cursor<'a, crate::types::PerU16>>,
    pub incentives: Option<crate::cursor::Cursor<'a, crate::types::PerU16>>,
    pub consensus: Option<crate::cursor::Cursor<'a, crate::types::PerU16>>,
    pub trust: Option<crate::cursor::Cursor<'a, crate::types::PerU16>>,
    pub rank: Option<crate::cursor::Cursor<'a, u16>>,
    pub block_at_registration: Option<crate::cursor::Cursor<'a, u64>>,
    pub alpha_stake: Option<crate::cursor::Cursor<'a, crate::types::AlphaBalance>>,
    pub tao_stake: Option<crate::cursor::Cursor<'a, crate::types::TaoBalance>>,
    pub total_stake: Option<crate::cursor::Cursor<'a, crate::types::TaoBalance>>,
    pub tao_dividends_per_hotkey:
        Option<crate::cursor::Cursor<'a, (crate::types::AccountId32, crate::types::TaoBalance)>>,
    pub alpha_dividends_per_hotkey:
        Option<crate::cursor::Cursor<'a, (crate::types::AccountId32, crate::types::AlphaBalance)>>,
    pub validators: Option<crate::cursor::Cursor<'a, u16>>,
    pub commitments: Option<
        crate::cursor::Cursor<'a, (crate::types::AccountId32, crate::cursor::Cursor<'a, u8>)>,
    >,
    pub collateral_locked: Option<crate::cursor::Cursor<'a, crate::types::AlphaBalance>>,
    pub collateral_min: Option<crate::cursor::Cursor<'a, crate::types::AlphaBalance>>,
    pub collateral_earned: Option<crate::cursor::Cursor<'a, crate::types::AlphaBalance>>,
}

/// `pallet_subtensor::rpc_info::subnet_info::HyperparamEntry`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HyperparamEntry<'a> {
    pub name: &'a [u8],
    pub value: crate::types::HyperparamValue,
}

/// `pallet_subtensor::rpc_info::subnet_info::HyperparamValue`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HyperparamValue {
    Bool(bool),
    U16(u16),
    U32(u32),
    U64(u64),
    U128(u128),
    TaoBalance(crate::types::TaoBalance),
    I32F32(crate::types::FixedI64),
    U64F64(crate::types::SubstrateFixedU128),
}

/// `pallet_subtensor::rpc_info::subnet_info::SubnetEmissionWeightsInfo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubnetEmissionWeightsInfo<'a> {
    pub netuid: crate::types::NetUid,
    pub weights: crate::cursor::Cursor<'a, u64>,
    pub burn: u64,
    pub recycle: u64,
    pub owner: u64,
    pub validator: u64,
    pub miner: u64,
    pub root_baseline_share: u64,
    pub root_share: u64,
    pub created_via_lease: bool,
}

/// `pallet_subtensor::rpc_info::subnet_info::SubnetEmissionWeightsInfoV2`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubnetEmissionWeightsInfoV2<'a> {
    pub netuid: crate::types::NetUid,
    pub weights: crate::cursor::Cursor<'a, u64>,
    pub burn: u64,
    pub recycle: u64,
    pub owner: u64,
    pub validator: u64,
    pub miner: u64,
    pub root_baseline_share: u64,
    pub root_share: u64,
    pub created_via_lease: bool,
    pub gamma_shares: crate::cursor::Cursor<'a, (crate::types::NetUid, u64)>,
}

/// `pallet_subtensor::rpc_info::flow_info::EmissionGateInfo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmissionGateInfo {
    pub netuid: crate::types::NetUid,
    pub raw_price: u128,
    pub unmatured_u: u128,
    pub initial_funding_u: u128,
    pub effective_price: u128,
    pub price_gate_mult: u128,
    pub flow_rank: u16,
    pub flow_gate_mult: u128,
    pub final_weight: u128,
}

/// `pallet_subtensor::rpc_info::flow_info::FlowParams`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FlowParams {
    pub start_block: Option<u64>,
    pub price_gate_enabled: bool,
    pub flow_gate_enabled: bool,
    pub price_maturity_lambda: u128,
    pub decay_rate: u64,
    pub maturity_rate: u64,
    pub bar_rank: u16,
    pub bar_quantile: u128,
    pub gate_exponent: u128,
    pub temperature: u128,
    pub burn_bonus_bps: u64,
    pub flow_lock_bonus_bps: u64,
    pub short_min_hold: u64,
    pub cover_cap_bps: u64,
    pub pending_cover_bps: u64,
}

/// `pallet_subtensor::rpc_info::stake_info::StakeInfo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StakeInfo {
    pub hotkey: crate::types::AccountId32,
    pub coldkey: crate::types::AccountId32,
    pub netuid: crate::types::NetUid,
    pub stake: crate::types::AlphaBalance,
    pub locked: u64,
    pub emission: crate::types::AlphaBalance,
    pub tao_emission: crate::types::TaoBalance,
    pub drain: u64,
    pub is_registered: bool,
}

/// `pallet_subtensor::rpc_info::stake_info::StakeAvailability`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StakeAvailability {
    pub total: crate::types::AlphaBalance,
    pub locked: crate::types::AlphaBalance,
    pub available: crate::types::AlphaBalance,
}

/// `pallet_subtensor::rpc_info::basket_info::BasketSummary`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BasketSummary<'a> {
    pub hotkey: crate::types::AccountId32,
    pub nav_tao: crate::types::TaoBalance,
    pub spot_nav_tao: crate::types::TaoBalance,
    pub shares: u64,
    pub deposited_tao: crate::types::TaoBalance,
    pub redeemed_tao: crate::types::TaoBalance,
    pub holdings: crate::cursor::Cursor<'a, crate::types::BasketHolding>,
}

/// `pallet_subtensor::rpc_info::basket_info::BasketHolding`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BasketHolding {
    pub netuid: crate::types::NetUid,
    pub alpha: crate::types::AlphaBalance,
    pub spot_tao: crate::types::TaoBalance,
    pub realizable_tao: crate::types::TaoBalance,
}

/// `pallet_subtensor::rpc_info::basket_info::BasketPosition`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BasketPosition {
    pub hotkey: crate::types::AccountId32,
    pub beta: u64,
    pub beta_total: u64,
    pub nav_tao: crate::types::TaoBalance,
    pub value_tao: crate::types::TaoBalance,
    pub spot_value_tao: crate::types::TaoBalance,
}

/// `pallet_subtensor::rpc_info::basket_info::BetaPricing`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BetaPricing {
    pub hotkey: crate::types::AccountId32,
    pub spot_price: crate::types::SubstrateFixedU128,
    pub display_price: crate::types::SubstrateFixedU128,
    pub stake_price: crate::types::SubstrateFixedU128,
    pub staker_yield: crate::types::SubstrateFixedU128,
    pub staker_twr: crate::types::SubstrateFixedU128,
    pub bag_index: crate::types::SubstrateFixedU128,
    pub stake_index: crate::types::SubstrateFixedU128,
    pub first_block: u64,
    pub provisional: bool,
    pub spot_nav_tao: crate::types::TaoBalance,
    pub shares: u64,
    pub display_shares: crate::types::SubstrateFixedU128,
}

/// `pallet_subtensor::rpc_info::basket_info::BetaPricingPage`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BetaPricingPage<'a> {
    pub pricing: crate::cursor::Cursor<'a, crate::types::BetaPricing>,
    pub next: Option<crate::types::AccountId32>,
}

/// `pallet_subtensor::rpc_info::basket_info::BetaPosition`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BetaPosition {
    pub hotkey: crate::types::AccountId32,
    pub beta: u64,
    pub display_beta: crate::types::SubstrateFixedU128,
    pub display_price: crate::types::SubstrateFixedU128,
    pub value_tao: crate::types::TaoBalance,
    pub spot_value_tao: crate::types::TaoBalance,
    pub provisional: bool,
}

/// `pallet_subtensor::rpc_info::basket_info::BasketTradingStatus`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BasketTradingStatus {
    pub enabled: bool,
    pub frozen: bool,
    pub refill_blocks: u64,
    pub tao_available: crate::types::TaoBalance,
    pub budget_tao: crate::types::TaoBalance,
}

/// `pallet_subtensor::rpc_info::basket_info::BasketClaimPreview`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BasketClaimPreview {
    pub hotkey: crate::types::AccountId32,
    pub owed_shares: u64,
    pub accrued_tao: crate::types::TaoBalance,
    pub redeemable_tao: crate::types::TaoBalance,
    pub forfeited_tao_est: crate::types::TaoBalance,
    pub rows: u32,
    pub rows_to_sell: u32,
    pub dust_rows: u32,
    pub swept: u32,
    pub flushed_credits: u32,
}

/// `pallet_subtensor::rpc_info::basket_info::BasketRedeemPreview`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BasketRedeemPreview {
    pub hotkey: crate::types::AccountId32,
    pub owed_shares: u64,
    pub shares: u64,
    pub gross_tao: crate::types::TaoBalance,
    pub redeemable_tao: crate::types::TaoBalance,
    pub forfeited_tao_est: crate::types::TaoBalance,
    pub rows: u32,
    pub rows_to_sell: u32,
    pub dust_rows: u32,
    pub swept: u32,
}

/// `pallet_subtensor::rpc_info::gamma_info::GammaDepositInfo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GammaDepositInfo {
    pub netuid: crate::types::NetUid,
    pub hotkey: crate::types::AccountId32,
    pub deposit: crate::types::GammaDeposit,
    pub spendable: crate::types::GammaBalance,
}

/// `subtensor_runtime_common::proxy::ProxyTypeInfo`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ProxyTypeInfo<'a> {
    pub name: &'a [u8],
    pub index: u8,
    pub deprecated: bool,
}

/// `subtensor_runtime_common::proxy::ProxyFilterInfo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProxyFilterInfo<'a> {
    pub proxy_type: u8,
    pub name: &'a [u8],
    pub deprecated: bool,
    pub filter_mode: crate::types::FilterMode<'a>,
}

/// `subtensor_runtime_common::proxy::FilterMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterMode<'a> {
    AllowAll,
    Allow(crate::cursor::Cursor<'a, crate::types::CallInfo<'a>>),
}

/// `subtensor_runtime_common::proxy::CallInfo`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CallInfo<'a> {
    pub pallet_name: &'a [u8],
    pub pallet_index: u8,
    pub call_name: &'a [u8],
    pub call_index: u8,
    pub constraint: Option<crate::types::CallConstraint<'a>>,
}

/// `subtensor_runtime_common::proxy::CallConstraint`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallConstraint<'a> {
    ParamLessThan { param_name: &'a [u8], limit: u128 },
    NestedCallMustBe { param_name: &'a [u8], pallet_name: &'a [u8], call_name: &'a [u8] },
}

/// `sp_consensus_babe::BabeConfiguration`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BabeConfiguration<'a> {
    pub slot_duration: u64,
    pub epoch_length: u64,
    pub c: (u64, u64),
    pub authorities: crate::cursor::Cursor<'a, (crate::types::SpConsensusBabePublic, u64)>,
    pub randomness: [u8; 32],
    pub allowed_slots: crate::types::AllowedSlots,
}

/// `sp_consensus_babe::app::Public`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SpConsensusBabePublic(pub [u8; 32]);

impl From<[u8; 32]> for SpConsensusBabePublic {
    fn from(value: [u8; 32]) -> Self {
        Self(value)
    }
}

impl From<SpConsensusBabePublic> for [u8; 32] {
    fn from(value: SpConsensusBabePublic) -> Self {
        value.0
    }
}

/// `sp_consensus_babe::AllowedSlots`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum AllowedSlots {
    PrimarySlots = 0,
    PrimaryAndSecondaryPlainSlots = 1,
    PrimaryAndSecondaryVrfSlots = 2,
}

/// `sp_consensus_babe::Epoch`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Epoch<'a> {
    pub epoch_index: u64,
    pub start_slot: crate::types::Slot,
    pub duration: u64,
    pub authorities: crate::cursor::Cursor<'a, (crate::types::SpConsensusBabePublic, u64)>,
    pub randomness: [u8; 32],
    pub config: crate::types::BabeEpochConfiguration,
}

/// `sp_consensus_babe::BabeEpochConfiguration`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BabeEpochConfiguration {
    pub c: (u64, u64),
    pub allowed_slots: crate::types::AllowedSlots,
}

/// `sp_consensus_babe::OpaqueKeyOwnershipProof`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OpaqueKeyOwnershipProof<'a>(pub &'a [u8]);

impl<'a> From<&'a [u8]> for OpaqueKeyOwnershipProof<'a> {
    fn from(value: &'a [u8]) -> Self {
        Self(value)
    }
}

impl<'a> From<OpaqueKeyOwnershipProof<'a>> for &'a [u8] {
    fn from(value: OpaqueKeyOwnershipProof<'a>) -> Self {
        value.0
    }
}

/// `sp_consensus_slots::EquivocationProof`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SpConsensusSlotsEquivocationProof<'a> {
    pub offender: crate::types::SpConsensusBabePublic,
    pub slot: crate::types::Slot,
    pub first_header: crate::types::SpRuntimeHeader<'a>,
    pub second_header: crate::types::SpRuntimeHeader<'a>,
}

/// `pallet_lending::views::ParamsView`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ParamsView {
    pub is_shorting_enabled: bool,
    pub short: crate::types::ShortParams,
    pub lending: crate::types::LendingParams,
}

/// `pallet_lending::views::MarketViewV1`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MarketViewV1 {
    pub pool_tao: u64,
    pub pool_alpha: u64,
    pub spot_price: crate::types::SubstrateFixedU128,
    pub synthetic_outstanding: u64,
    pub residual_alpha: u64,
    pub short_proceeds_total: u64,
    pub cap_room: u64,
    pub staker_yield_bps: u32,
    pub base_rate_bps: u32,
    pub long_lift_total: u64,
    pub long_cap_room: u64,
    pub long_base_rate_bps: u32,
    pub in_emission_set: bool,
    pub is_dissolving: bool,
}

/// `pallet_lending::views::MarketView`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MarketView {
    pub pool_tao: u64,
    pub pool_alpha: u64,
    pub spot_price: crate::types::SubstrateFixedU128,
    pub synthetic_outstanding: u64,
    pub residual_alpha: u64,
    pub short_proceeds_total: u64,
    pub cap_room: u64,
    pub staker_yield_bps: u32,
    pub base_rate_bps: u32,
    pub long_lift_total: u64,
    pub long_cap_room: u64,
    pub long_staker_yield_bps: u32,
    pub long_base_rate_bps: u32,
    pub in_emission_set: bool,
    pub is_dissolving: bool,
}

/// `pallet_lending::views::PositionView`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PositionView {
    pub netuid: crate::types::NetUid,
    pub position: crate::types::Position,
    pub custody: crate::types::AccountId32,
    pub notional: u64,
    pub rate_bps: u32,
    pub ends_from: u32,
    pub ends_by: u32,
}

/// `pallet_lending::views::OpenQuote`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OpenQuote {
    pub proceeds: u64,
    pub notional: u64,
    pub cover: u64,
    pub min_collateral: u64,
}

/// `pallet_lending::views::CloseQuote`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CloseQuote {
    pub interest: u64,
    pub cost: u64,
    pub refund: u64,
}

/// `pallet_lending::views::LongParamsView`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LongParamsView {
    pub is_longing_enabled: bool,
    pub is_buy_longing_enabled: bool,
    pub long: crate::types::LongParams,
}

/// `pallet_lending::views::LongPositionView`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LongPositionView {
    pub netuid: crate::types::NetUid,
    pub position: crate::types::LongPosition,
    pub sale_value: u64,
    pub rate_bps: u32,
    pub ends_from: u32,
    pub ends_by: u32,
}

/// `pallet_lending::views::LongOpenQuote`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LongOpenQuote {
    pub lifted_alpha: u64,
    pub required_alpha: u64,
}

/// `pallet_lending::views::LongCloseQuote`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LongCloseQuote {
    pub interest_burned: u64,
    pub alpha_sold: u64,
    pub lifted_tao: u64,
    pub lifted_alpha: u64,
    pub collateral_returned: u64,
}

/// `pallet_lending::views::BuyLongOpenQuote`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BuyLongOpenQuote {
    pub lifted_alpha: u64,
    pub required_alpha: u64,
    pub alpha_bought: u64,
}

/// `pallet_lending::views::BuyLongCloseQuote`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BuyLongCloseQuote {
    pub interest_burned: u64,
    pub interest_alpha_sold: u64,
    pub lifted_tao: u64,
    pub alpha_sold: u64,
    pub lifted_alpha: u64,
    pub collateral_returned: u64,
}

/// `pallet_subtensor_swap_runtime_api::SubnetPrice`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubnetPrice {
    pub netuid: crate::types::NetUid,
    pub price: u64,
}

/// `pallet_subtensor_swap_runtime_api::SimSwapResult`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SimSwapResult {
    pub tao_amount: crate::types::TaoBalance,
    pub alpha_amount: crate::types::AlphaBalance,
    pub tao_fee: crate::types::TaoBalance,
    pub alpha_fee: crate::types::AlphaBalance,
    pub tao_slippage: crate::types::TaoBalance,
    pub alpha_slippage: crate::types::AlphaBalance,
}

/// `stp_shield::shielded_tx::ShieldedTransaction`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShieldedTransaction<'a> {
    pub key_hash: [u8; 16],
    pub kem_ct: &'a [u8],
    pub aead_ct: &'a [u8],
    pub nonce: [u8; 24],
}
