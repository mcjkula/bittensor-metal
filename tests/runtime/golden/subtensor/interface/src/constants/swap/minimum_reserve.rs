//! The constant `Swap::MinimumReserve`.

use crate::registry::non_zero_u64::NonZeroU64;

/// The value of the constant `Swap::MinimumReserve`, decoded from the metadata.
pub const VALUE: NonZeroU64 = NonZeroU64 { value: 1_000_000 };
