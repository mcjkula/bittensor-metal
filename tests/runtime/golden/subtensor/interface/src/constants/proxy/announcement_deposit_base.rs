//! The constant `Proxy::AnnouncementDepositBase`.

use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The value of the constant `Proxy::AnnouncementDepositBase`, decoded from the metadata.
pub const VALUE: TaoBalance = TaoBalance { value: 36_000_000 };
