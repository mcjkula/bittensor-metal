//! Pallet call structs and the runtime outer [`RuntimeCall`] enum.

pub mod admin_utils;
pub mod balances;
pub mod base_fee;
pub mod commitments;
pub mod contracts;
pub mod crowdloan;
pub mod drand;
pub mod ethereum;
pub mod evm;
pub mod grandpa;
pub mod hashed_accounts;
pub mod lending;
pub mod limit_orders;
pub mod mev_shield;
pub mod multisig;
pub mod pq_keys;
pub mod preimage;
pub mod proxy;
pub mod safe_mode;
pub mod scheduler;
pub mod subtensor_module;
pub mod sudo;
pub mod swap;
pub mod system;
pub mod timestamp;
pub mod utility;

/// Runtime outer call enum covering every pallet and call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeCall<'a> {
    /// Calls of pallet `System` (index 0).
    System(system::Call<'a>),
    /// Calls of pallet `Timestamp` (index 2).
    Timestamp(timestamp::Call),
    /// Calls of pallet `Grandpa` (index 4).
    Grandpa(grandpa::Call<'a>),
    /// Calls of pallet `Balances` (index 5).
    Balances(balances::Call<'a>),
    /// Calls of pallet `SubtensorModule` (index 7).
    SubtensorModule(subtensor_module::Call<'a>),
    /// Calls of pallet `Utility` (index 11).
    Utility(utility::Call<'a>),
    /// Calls of pallet `Sudo` (index 12).
    Sudo(sudo::Call<'a>),
    /// Calls of pallet `Multisig` (index 13).
    Multisig(multisig::Call<'a>),
    /// Calls of pallet `Preimage` (index 14).
    Preimage(preimage::Call<'a>),
    /// Calls of pallet `Scheduler` (index 15).
    Scheduler(scheduler::Call<'a>),
    /// Calls of pallet `Proxy` (index 16).
    Proxy(proxy::Call<'a>),
    /// Calls of pallet `Commitments` (index 18).
    Commitments(commitments::Call<'a>),
    /// Calls of pallet `AdminUtils` (index 19).
    AdminUtils(admin_utils::Call<'a>),
    /// Calls of pallet `SafeMode` (index 20).
    SafeMode(safe_mode::Call),
    /// Calls of pallet `Ethereum` (index 21).
    Ethereum(ethereum::Call<'a>),
    /// Calls of pallet `Evm` (index 22).
    Evm(evm::PalletCall<'a>),
    /// Calls of pallet `BaseFee` (index 25).
    BaseFee(base_fee::Call),
    /// Calls of pallet `Drand` (index 26).
    Drand(drand::Call<'a>),
    /// Calls of pallet `Crowdloan` (index 27).
    Crowdloan(crowdloan::Call<'a>),
    /// Calls of pallet `Swap` (index 28).
    Swap(swap::Call),
    /// Calls of pallet `Contracts` (index 29).
    Contracts(contracts::PalletCall<'a>),
    /// Calls of pallet `MevShield` (index 30).
    MevShield(mev_shield::Call<'a>),
    /// Calls of pallet `LimitOrders` (index 32).
    LimitOrders(limit_orders::Call<'a>),
    /// Calls of pallet `HashedAccounts` (index 33).
    HashedAccounts(hashed_accounts::Call<'a>),
    /// Calls of pallet `PqKeys` (index 34).
    PqKeys(pq_keys::Call<'a>),
    /// Calls of pallet `Lending` (index 35).
    Lending(lending::Call),
}

impl<'a> RuntimeCall<'a> {
    /// Returns the SCALE-encoded byte length of this call.
    pub fn encoded_len(&self) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            crate::codec::encode::encode_type_162(
                self,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )
        })
    }

    /// Encodes this call into `out` and returns the number of bytes written.
    pub fn encode_into(&self, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            crate::codec::encode::encode_type_162(
                self,
                bittensor_metadata::depth::Depth::ROOT,
                sink,
            )
        })
    }
}
