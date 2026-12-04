//! The constant `Contracts::CodeHashLockupDepositPercent`.

use crate::registry::sp_arithmetic::per_things::perbill::Perbill;

/// The value of the constant `Contracts::CodeHashLockupDepositPercent`, decoded from the
/// metadata.
pub const VALUE: Perbill = Perbill { value: 300_000_000 };
