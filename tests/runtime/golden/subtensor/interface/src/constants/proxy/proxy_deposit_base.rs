//! The constant `Proxy::ProxyDepositBase`.

use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The value of the constant `Proxy::ProxyDepositBase`, decoded from the metadata.
pub const VALUE: TaoBalance = TaoBalance { value: 60_000_000 };
