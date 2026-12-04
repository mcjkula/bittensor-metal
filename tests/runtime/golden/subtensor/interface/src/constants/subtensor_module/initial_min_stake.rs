//! The constant `SubtensorModule::InitialMinStake`.

use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The value of the constant `SubtensorModule::InitialMinStake`, decoded from the metadata.
pub const VALUE: TaoBalance = TaoBalance { value: 2_000_000 };
