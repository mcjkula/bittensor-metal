//! The constant `System::DbWeight`.

use crate::registry::sp_weights::runtime_db_weight::RuntimeDbWeight;

/// The value of the constant `System::DbWeight`, decoded from the metadata.
pub const VALUE: RuntimeDbWeight = RuntimeDbWeight { read: 25_000_000, write: 100_000_000 };
