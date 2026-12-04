//! The constant `HashedAccounts::DerivedRegistrationDeposit`.

use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The value of the constant `HashedAccounts::DerivedRegistrationDeposit`, decoded from the
/// metadata.
pub const VALUE: TaoBalance = TaoBalance { value: 200_000_000 };
