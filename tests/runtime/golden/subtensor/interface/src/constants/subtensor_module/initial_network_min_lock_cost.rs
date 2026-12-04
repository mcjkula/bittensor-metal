//! The constant `SubtensorModule::InitialNetworkMinLockCost`.

use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The value of the constant `SubtensorModule::InitialNetworkMinLockCost`, decoded from the
/// metadata.
pub const VALUE: TaoBalance = TaoBalance { value: 1_000_000_000_000 };
