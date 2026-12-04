//! The admitted record layout of `SystemBlockWeight`.

use crate::registry::sp_weights::weight_v2::weight::Weight;

/// The fields of `SystemBlockWeight`.
#[derive(Debug, Clone, Copy)]
pub struct SystemBlockWeight {
    /// The `normal` field.
    pub normal: Weight,
    /// The `operational` field.
    pub operational: Weight,
    /// The `mandatory` field.
    pub mandatory: Weight,
}
