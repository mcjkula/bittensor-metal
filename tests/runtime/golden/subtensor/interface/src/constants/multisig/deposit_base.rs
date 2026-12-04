//! The constant `Multisig::DepositBase`.

use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The value of the constant `Multisig::DepositBase`, decoded from the metadata.
pub const VALUE: TaoBalance = TaoBalance { value: 132_000_000 };
