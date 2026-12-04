//! The constant `SubtensorModule::InitialMinBurn`.

use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The value of the constant `SubtensorModule::InitialMinBurn`, decoded from the metadata.
pub const VALUE: TaoBalance = TaoBalance { value: 500_000 };
