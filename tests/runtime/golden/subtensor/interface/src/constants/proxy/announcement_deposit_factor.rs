//! The constant `Proxy::AnnouncementDepositFactor`.

use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The value of the constant `Proxy::AnnouncementDepositFactor`, decoded from the metadata.
pub const VALUE: TaoBalance = TaoBalance { value: 68_000_000 };
