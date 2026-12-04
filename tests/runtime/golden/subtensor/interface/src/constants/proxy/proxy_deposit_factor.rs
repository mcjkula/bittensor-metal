//! The constant `Proxy::ProxyDepositFactor`.

use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The value of the constant `Proxy::ProxyDepositFactor`, decoded from the metadata.
pub const VALUE: TaoBalance = TaoBalance { value: 33_000_000 };
