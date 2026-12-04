//! The constant `SubtensorModule::InitialIssuance`.

use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The value of the constant `SubtensorModule::InitialIssuance`, decoded from the metadata.
pub const VALUE: TaoBalance = TaoBalance { value: 0 };
