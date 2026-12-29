//! Per-pallet event decoders.

/// Decodes a `System` pallet event.
pub fn system(encoded: &[u8]) -> Result<crate::types::SystemEvent, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_23)
}

/// Decodes a `Grandpa` pallet event.
pub fn grandpa<'a>(
    encoded: &'a [u8],
) -> Result<crate::types::GrandpaEvent<'a>, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_33)
}

/// Decodes a `Balances` pallet event.
pub fn balances(encoded: &[u8]) -> Result<crate::types::BalancesEvent, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_37)
}

/// Decodes a `TransactionPayment` pallet event.
pub fn transaction_payment(
    encoded: &[u8],
) -> Result<crate::types::TransactionPaymentEvent, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_39)
}

/// Decodes a `SubtensorModule` pallet event.
pub fn subtensor_module<'a>(
    encoded: &'a [u8],
) -> Result<crate::types::SubtensorEvent<'a>, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_40)
}

/// Decodes a `Utility` pallet event.
pub fn utility(
    encoded: &[u8],
) -> Result<crate::types::SubtensorUtilityEvent, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_81)
}

/// Decodes a `Sudo` pallet event.
pub fn sudo(encoded: &[u8]) -> Result<crate::types::SudoEvent, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_82)
}

/// Decodes a `Multisig` pallet event.
pub fn multisig(encoded: &[u8]) -> Result<crate::types::MultisigEvent, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_83)
}

/// Decodes a `Preimage` pallet event.
pub fn preimage(encoded: &[u8]) -> Result<crate::types::PreimageEvent, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_85)
}

/// Decodes a `Scheduler` pallet event.
pub fn scheduler(
    encoded: &[u8],
) -> Result<crate::types::SchedulerEvent, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_86)
}

/// Decodes a `Proxy` pallet event.
pub fn proxy(
    encoded: &[u8],
) -> Result<crate::types::SubtensorProxyEvent, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_89)
}

/// Decodes a `Commitments` pallet event.
pub fn commitments(
    encoded: &[u8],
) -> Result<crate::types::CommitmentsEvent, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_92)
}

/// Decodes a `AdminUtils` pallet event.
pub fn admin_utils(
    encoded: &[u8],
) -> Result<crate::types::AdminUtilsEvent, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_94)
}

/// Decodes a `SafeMode` pallet event.
pub fn safe_mode(encoded: &[u8]) -> Result<crate::types::SafeModeEvent, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_97)
}

/// Decodes a `Ethereum` pallet event.
pub fn ethereum<'a>(
    encoded: &'a [u8],
) -> Result<crate::types::EthereumEvent<'a>, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_99)
}

/// Decodes a `EVM` pallet event.
pub fn evm<'a>(encoded: &'a [u8]) -> Result<crate::types::EvmEvent<'a>, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_108)
}

/// Decodes a `BaseFee` pallet event.
pub fn base_fee(encoded: &[u8]) -> Result<crate::types::BaseFeeEvent, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_110)
}

/// Decodes a `Drand` pallet event.
pub fn drand<'a>(
    encoded: &'a [u8],
) -> Result<crate::types::DrandEvent<'a>, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_114)
}

/// Decodes a `Crowdloan` pallet event.
pub fn crowdloan(
    encoded: &[u8],
) -> Result<crate::types::CrowdloanEvent, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_115)
}

/// Decodes a `Swap` pallet event.
pub fn swap(encoded: &[u8]) -> Result<crate::types::SubtensorSwapEvent, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_117)
}

/// Decodes a `Contracts` pallet event.
pub fn contracts<'a>(
    encoded: &'a [u8],
) -> Result<crate::types::ContractsEvent<'a>, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_118)
}

/// Decodes a `MevShield` pallet event.
pub fn mev_shield(encoded: &[u8]) -> Result<crate::types::ShieldEvent, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_121)
}

/// Decodes a `LimitOrders` pallet event.
pub fn limit_orders(
    encoded: &[u8],
) -> Result<crate::types::LimitOrdersEvent, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_122)
}

/// Decodes a `HashedAccounts` pallet event.
pub fn hashed_accounts(
    encoded: &[u8],
) -> Result<crate::types::HashedAccountsEvent, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_126)
}
