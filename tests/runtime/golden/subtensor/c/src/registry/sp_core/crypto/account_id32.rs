//! The type `sp_core::crypto::AccountId32`.

use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;

/// The C representation of an optional `sp_core::crypto::AccountId32`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OptionalAccountId32 {
    /// The SCALE variant index.
    pub kind: u8,
    /// The payload bytes, all zero for tag zero.
    pub value: AccountId32,
}

const _: () = assert!(
    size_of::<OptionalAccountId32>() == 33 && align_of::<OptionalAccountId32>() == 1,
    "the tag and its aligned payload"
);

impl From<Option<AccountId32>> for OptionalAccountId32 {
    fn from(value: Option<AccountId32>) -> Self {
        let (kind, value) = match value {
            Some(value) => (1, value),
            None => (0, AccountId32 { value: [0; 32] }),
        };
        Self { kind, value }
    }
}
