//! Per-pallet error decoders.

/// Decodes a `System` pallet error.
pub fn system(encoded: &[u8]) -> Result<crate::types::SystemError, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_161)
}

/// Decodes a `Grandpa` pallet error.
pub fn grandpa(encoded: &[u8]) -> Result<crate::types::GrandpaError, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_476)
}

/// Decodes a `Balances` pallet error.
pub fn balances(encoded: &[u8]) -> Result<crate::types::BalancesError, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_495)
}

/// Decodes a `SubtensorModule` pallet error.
pub fn subtensor_module(
    encoded: &[u8],
) -> Result<crate::types::SubtensorError, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_592)
}

/// Decodes a `Utility` pallet error.
pub fn utility(
    encoded: &[u8],
) -> Result<crate::types::SubtensorUtilityError, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_593)
}

/// Decodes a `Sudo` pallet error.
pub fn sudo(encoded: &[u8]) -> Result<crate::types::SudoError, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_594)
}

/// Decodes a `Multisig` pallet error.
pub fn multisig(encoded: &[u8]) -> Result<crate::types::MultisigError, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_598)
}

/// Decodes a `Preimage` pallet error.
pub fn preimage(encoded: &[u8]) -> Result<crate::types::PreimageError, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_607)
}

/// Decodes a `Scheduler` pallet error.
pub fn scheduler(
    encoded: &[u8],
) -> Result<crate::types::SchedulerError, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_615)
}

/// Decodes a `Proxy` pallet error.
pub fn proxy(
    encoded: &[u8],
) -> Result<crate::types::SubtensorProxyError, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_624)
}

/// Decodes a `Commitments` pallet error.
pub fn commitments(
    encoded: &[u8],
) -> Result<crate::types::CommitmentsError, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_637)
}

/// Decodes a `AdminUtils` pallet error.
pub fn admin_utils(
    encoded: &[u8],
) -> Result<crate::types::AdminUtilsError, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_648)
}

/// Decodes a `SafeMode` pallet error.
pub fn safe_mode(encoded: &[u8]) -> Result<crate::types::SafeModeError, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_650)
}

/// Decodes a `Ethereum` pallet error.
pub fn ethereum(encoded: &[u8]) -> Result<crate::types::EthereumError, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_666)
}

/// Decodes a `EVM` pallet error.
pub fn evm(encoded: &[u8]) -> Result<crate::types::EvmError, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_669)
}

/// Decodes a `Drand` pallet error.
pub fn drand(encoded: &[u8]) -> Result<crate::types::DrandError, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_670)
}

/// Decodes a `Crowdloan` pallet error.
pub fn crowdloan(
    encoded: &[u8],
) -> Result<crate::types::CrowdloanError, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_673)
}

/// Decodes a `Swap` pallet error.
pub fn swap(encoded: &[u8]) -> Result<crate::types::SubtensorSwapError, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_677)
}

/// Decodes a `Contracts` pallet error.
pub fn contracts(
    encoded: &[u8],
) -> Result<crate::types::ContractsError, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_697)
}

/// Decodes a `MevShield` pallet error.
pub fn mev_shield(encoded: &[u8]) -> Result<crate::types::ShieldError, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_699)
}

/// Decodes a `LimitOrders` pallet error.
pub fn limit_orders(
    encoded: &[u8],
) -> Result<crate::types::LimitOrdersError, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_709)
}

/// Decodes a `HashedAccounts` pallet error.
pub fn hashed_accounts(
    encoded: &[u8],
) -> Result<crate::types::HashedAccountsError, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_714)
}

/// Decodes a `PqKeys` pallet error.
pub fn pq_keys(encoded: &[u8]) -> Result<crate::types::PqKeysError, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_717)
}

/// Decodes a `Lending` pallet error.
pub fn lending(encoded: &[u8]) -> Result<crate::types::LendingError, crate::error::DecodeError> {
    crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_737)
}
