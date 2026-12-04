//! The constant `Crowdloan::MinimumDeposit`.

use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The value of the constant `Crowdloan::MinimumDeposit`, decoded from the metadata.
pub const VALUE: TaoBalance = TaoBalance { value: 10_000_000_000 };
