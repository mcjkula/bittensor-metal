//! The constant `Contracts::DepositPerByte`.

use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The value of the constant `Contracts::DepositPerByte`, decoded from the metadata.
pub const VALUE: TaoBalance = TaoBalance { value: 30 };
