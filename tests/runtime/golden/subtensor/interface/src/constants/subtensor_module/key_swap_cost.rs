//! The constant `SubtensorModule::KeySwapCost`.

use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The value of the constant `SubtensorModule::KeySwapCost`, decoded from the metadata.
pub const VALUE: TaoBalance = TaoBalance { value: 100_000_000 };
