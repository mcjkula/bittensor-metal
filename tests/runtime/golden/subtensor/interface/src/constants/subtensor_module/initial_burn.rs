//! The constant `SubtensorModule::InitialBurn`.

use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The value of the constant `SubtensorModule::InitialBurn`, decoded from the metadata.
pub const VALUE: TaoBalance = TaoBalance { value: 100_000_000 };
