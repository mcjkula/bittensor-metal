//! The C alternatives of `Event`.

use runtime_interface::registry::primitive_types::h256;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;

use crate::registry::sp_runtime::dispatch_error::DispatchErrorRecord;

/// The fixed C fields of the `EncryptedSubmitted` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct EncryptedSubmitted {
    /// The `id` field of this event.
    pub id: h256::H256,
    /// The `who` field of this event.
    pub who: AccountId32,
}

const _: () = assert!(
    size_of::<EncryptedSubmitted>() == 64 && align_of::<EncryptedSubmitted>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `ExtrinsicStored` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ExtrinsicStored {
    /// The `index` field of this event.
    pub index: u32,
    /// The `who` field of this event.
    pub who: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 28],
}

const _: () = assert!(
    size_of::<ExtrinsicStored>() == 64 && align_of::<ExtrinsicStored>() == 4,
    "the initialized payload"
);

/// The fixed C fields of the `ExtrinsicDecodeFailed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ExtrinsicDecodeFailed {
    /// The `index` field of this event.
    pub index: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 60],
}

const _: () = assert!(
    size_of::<ExtrinsicDecodeFailed>() == 64 && align_of::<ExtrinsicDecodeFailed>() == 4,
    "the initialized payload"
);

/// The fixed C fields of the `ExtrinsicDispatchFailed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ExtrinsicDispatchFailed {
    /// The `index` field of this event.
    pub index: u32,
    /// The `error` field of this event.
    pub error: DispatchErrorRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 54],
}

const _: () = assert!(
    size_of::<ExtrinsicDispatchFailed>() == 64 && align_of::<ExtrinsicDispatchFailed>() == 4,
    "the initialized payload"
);

/// The fixed C fields of the `ExtrinsicDispatched` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ExtrinsicDispatched {
    /// The `index` field of this event.
    pub index: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 60],
}

const _: () = assert!(
    size_of::<ExtrinsicDispatched>() == 64 && align_of::<ExtrinsicDispatched>() == 4,
    "the initialized payload"
);

/// The fixed C fields of the `ExtrinsicExpired` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ExtrinsicExpired {
    /// The `index` field of this event.
    pub index: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 60],
}

const _: () = assert!(
    size_of::<ExtrinsicExpired>() == 64 && align_of::<ExtrinsicExpired>() == 4,
    "the initialized payload"
);

/// The fixed C fields of the `ExtrinsicPostponed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ExtrinsicPostponed {
    /// The `index` field of this event.
    pub index: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 60],
}

const _: () = assert!(
    size_of::<ExtrinsicPostponed>() == 64 && align_of::<ExtrinsicPostponed>() == 4,
    "the initialized payload"
);

/// The fixed C fields of the `MaxPendingExtrinsicsNumberSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct MaxPendingExtrinsicsNumberSet {
    /// The `value` field of this event.
    pub value: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 60],
}

const _: () = assert!(
    size_of::<MaxPendingExtrinsicsNumberSet>() == 64
        && align_of::<MaxPendingExtrinsicsNumberSet>() == 4,
    "the initialized payload"
);

/// The fixed C fields of the `OnInitializeWeightSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct OnInitializeWeightSet {
    /// The `value` field of this event.
    pub value: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 56],
}

const _: () = assert!(
    size_of::<OnInitializeWeightSet>() == 64 && align_of::<OnInitializeWeightSet>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `ExtrinsicLifetimeSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ExtrinsicLifetimeSet {
    /// The `value` field of this event.
    pub value: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 60],
}

const _: () = assert!(
    size_of::<ExtrinsicLifetimeSet>() == 64 && align_of::<ExtrinsicLifetimeSet>() == 4,
    "the initialized payload"
);
