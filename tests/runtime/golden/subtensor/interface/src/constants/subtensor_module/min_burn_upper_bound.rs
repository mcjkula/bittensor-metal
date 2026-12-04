//! The constant `SubtensorModule::MinBurnUpperBound`.

use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The value of the constant `SubtensorModule::MinBurnUpperBound`, decoded from the metadata.
pub const VALUE: TaoBalance = TaoBalance { value: 1_000_000_000 };
