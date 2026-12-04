//! The admitted record layout of `SystemBlockWeight`.

use runtime_interface::results::system_block_weight;

use crate::results::sp_weights_weight_v2_weight_fields::Weight;

/// The fields of `SystemBlockWeight`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct SystemBlockWeight {
    /// The `normal` field.
    pub normal: Weight,
    /// The `operational` field.
    pub operational: Weight,
    /// The `mandatory` field.
    pub mandatory: Weight,
}

const _: () = assert!(
    align_of::<SystemBlockWeight>() == align_of::<u64>()
        && size_of::<SystemBlockWeight>()
            == size_of::<Weight>() + size_of::<Weight>() + size_of::<Weight>(),
    "the frozen C product has consecutive aligned fields"
);

impl From<system_block_weight::SystemBlockWeight> for SystemBlockWeight {
    fn from(value: system_block_weight::SystemBlockWeight) -> Self {
        Self {
            normal: Weight::from(value.normal),
            operational: Weight::from(value.operational),
            mandatory: Weight::from(value.mandatory),
        }
    }
}
