//! The frozen union of the runtime's pallet events.

use runtime_interface::events::{hashed_accounts, preimage, swap, transaction_payment};

use crate::events::{
    admin_utils, balances, base_fee, commitments, contracts, crowdloan, drand, ethereum, evm,
    grandpa, limit_orders, mev_shield, multisig, proxy, safe_mode, scheduler, subtensor_module,
    sudo, system, utility,
};

/// The C storage shared by the pallet alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) union Payload {
    /// The `system` pallet's event.
    pub(crate) system: system::EventRecord,
    /// The `grandpa` pallet's event.
    pub(crate) grandpa: grandpa::EventRecord,
    /// The `balances` pallet's event.
    pub(crate) balances: balances::EventRecord,
    /// The `transaction_payment` pallet's event.
    pub(crate) transaction_payment: transaction_payment::Event,
    /// The `subtensor_module` pallet's event.
    pub(crate) subtensor_module: subtensor_module::EventRecord,
    /// The `utility` pallet's event.
    pub(crate) utility: utility::EventRecord,
    /// The `sudo` pallet's event.
    pub(crate) sudo: sudo::EventRecord,
    /// The `multisig` pallet's event.
    pub(crate) multisig: multisig::EventRecord,
    /// The `preimage` pallet's event.
    pub(crate) preimage: preimage::Event,
    /// The `scheduler` pallet's event.
    pub(crate) scheduler: scheduler::EventRecord,
    /// The `proxy` pallet's event.
    pub(crate) proxy: proxy::EventRecord,
    /// The `commitments` pallet's event.
    pub(crate) commitments: commitments::EventRecord,
    /// The `admin_utils` pallet's event.
    pub(crate) admin_utils: admin_utils::EventRecord,
    /// The `safe_mode` pallet's event.
    pub(crate) safe_mode: safe_mode::EventRecord,
    /// The `ethereum` pallet's event.
    pub(crate) ethereum: ethereum::EventRecord,
    /// The `evm` pallet's event.
    pub(crate) evm: evm::EventRecord,
    /// The `base_fee` pallet's event.
    pub(crate) base_fee: base_fee::EventRecord,
    /// The `drand` pallet's event.
    pub(crate) drand: drand::EventRecord,
    /// The `crowdloan` pallet's event.
    pub(crate) crowdloan: crowdloan::EventRecord,
    /// The `swap` pallet's event.
    pub(crate) swap: swap::Event,
    /// The `contracts` pallet's event.
    pub(crate) contracts: contracts::EventRecord,
    /// The `mev_shield` pallet's event.
    pub(crate) mev_shield: mev_shield::EventRecord,
    /// The `limit_orders` pallet's event.
    pub(crate) limit_orders: limit_orders::EventRecord,
    /// The `hashed_accounts` pallet's event.
    pub(crate) hashed_accounts: hashed_accounts::Event,
    /// The fully initialized storage before selecting a pallet.
    pub(crate) inactive: [u8; if size_of::<usize>() == 4 { 272 } else { 440 }],
}

const _: () = assert!(
    size_of::<Payload>() == if size_of::<usize>() == 4 { 272 } else { 440 }
        && align_of::<Payload>() == 8,
    "the frozen pallet union"
);
