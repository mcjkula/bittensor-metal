//! The constant `Contracts::DefaultDepositLimit`.

use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The value of the constant `Contracts::DefaultDepositLimit`, decoded from the metadata.
pub const VALUE: TaoBalance = TaoBalance { value: 31_534_080 };
