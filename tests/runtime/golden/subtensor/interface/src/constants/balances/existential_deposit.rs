//! The constant `Balances::ExistentialDeposit`.

use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The value of the constant `Balances::ExistentialDeposit`, decoded from the metadata.
pub const VALUE: TaoBalance = TaoBalance { value: 500 };
