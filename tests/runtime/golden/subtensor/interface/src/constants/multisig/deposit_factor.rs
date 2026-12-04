//! The constant `Multisig::DepositFactor`.

use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The value of the constant `Multisig::DepositFactor`, decoded from the metadata.
pub const VALUE: TaoBalance = TaoBalance { value: 32_000_000 };
