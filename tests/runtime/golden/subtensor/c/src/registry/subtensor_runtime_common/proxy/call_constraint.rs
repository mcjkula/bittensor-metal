//! The type `subtensor_runtime_common.proxy.CallConstraint`.

use runtime_interface::registry::subtensor_runtime_common::proxy::call_constraint::CallConstraint;

use crate::sequence::Cursor;

/// The fixed C fields of the `ParamLessThan` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ParamLessThan {
    /// The `param_name` field of this event.
    pub param_name: Cursor<16>,
    /// The `limit` field of this event.
    pub limit: [u8; 16],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 24 } else { 64 }],
}

const _: () = assert!(
    size_of::<ParamLessThan>() == if size_of::<usize>() == 4 { 60 } else { 120 }
        && align_of::<ParamLessThan>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// The fixed C fields of the `NestedCallMustBe` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct NestedCallMustBe {
    /// The `param_name` field of this event.
    pub param_name: Cursor<16>,
    /// The `pallet_name` field of this event.
    pub pallet_name: Cursor<16>,
    /// The `call_name` field of this event.
    pub call_name: Cursor<16>,
}

const _: () = assert!(
    size_of::<NestedCallMustBe>() == if size_of::<usize>() == 4 { 60 } else { 120 }
        && align_of::<NestedCallMustBe>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `ParamLessThan` payload.
    pub param_less_than: ParamLessThan,
    /// The `NestedCallMustBe` payload.
    pub nested_call_must_be: NestedCallMustBe,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; if size_of::<usize>() == 4 { 60 } else { 120 }],
}

const _: () = assert!(
    size_of::<Payload>() == if size_of::<usize>() == 4 { 60 } else { 120 }
        && align_of::<Payload>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct CallConstraintRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 3 } else { 7 }],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<CallConstraintRecord>() == if size_of::<usize>() == 4 { 64 } else { 128 }
        && align_of::<CallConstraintRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 }
        && core::mem::offset_of!(CallConstraintRecord, value)
            == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the tag and aligned payload"
);

impl From<CallConstraint<'_>> for CallConstraintRecord {
    fn from(event: CallConstraint<'_>) -> Self {
        let (kind, value) = match event {
            CallConstraint::ParamLessThan { param_name, limit } => (
                0,
                Payload {
                    param_less_than: ParamLessThan {
                        param_name: Cursor::<16>::start_counted(&param_name.remaining()),
                        limit,
                        padding: [0; if size_of::<usize>() == 4 { 24 } else { 64 }],
                    },
                },
            ),
            CallConstraint::NestedCallMustBe { param_name, pallet_name, call_name } => (
                1,
                Payload {
                    nested_call_must_be: NestedCallMustBe {
                        param_name: Cursor::<16>::start_counted(&param_name.remaining()),
                        pallet_name: Cursor::<16>::start_counted(&pallet_name.remaining()),
                        call_name: Cursor::<16>::start_counted(&call_name.remaining()),
                    },
                },
            ),
        };
        Self { kind, padding: [0; if size_of::<usize>() == 4 { 3 } else { 7 }], value }
    }
}
