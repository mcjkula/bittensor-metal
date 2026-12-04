//! The constant `SubtensorModule::InitialMinTransfer`.

use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The value of the constant `SubtensorModule::InitialMinTransfer`, decoded from the metadata.
pub const VALUE: TaoBalance = TaoBalance { value: 100_000 };
