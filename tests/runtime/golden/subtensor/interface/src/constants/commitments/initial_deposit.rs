//! The constant `Commitments::InitialDeposit`.

use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The value of the constant `Commitments::InitialDeposit`, decoded from the metadata.
pub const VALUE: TaoBalance = TaoBalance { value: 0 };
