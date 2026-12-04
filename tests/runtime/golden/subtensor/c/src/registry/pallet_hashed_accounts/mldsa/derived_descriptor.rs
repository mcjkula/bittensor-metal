//! The type `pallet_hashed_accounts.mldsa.DerivedDescriptor`.

use runtime_interface::registry::pallet_hashed_accounts::mldsa::derived_descriptor::DerivedDescriptor;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;

use crate::sequence::Cursor;

/// The fixed C fields of the `Multisig` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Multisig {
    /// The `threshold` field of this event.
    pub threshold: u16,
    /// The initialized bytes before `signatories`.
    pub padding_signatories: [u8; if size_of::<usize>() == 4 { 2 } else { 6 }],
    /// The `signatories` field of this event.
    pub signatories: Cursor<157>,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 40],
}

const _: () = assert!(
    size_of::<Multisig>() == if size_of::<usize>() == 4 { 64 } else { 88 }
        && align_of::<Multisig>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// The fixed C fields of the `Derivative` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Derivative {
    /// The `parent` field of this event.
    pub parent: AccountId32,
    /// The `index` field of this event.
    pub index: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 30 } else { 54 }],
}

const _: () = assert!(
    size_of::<Derivative>() == if size_of::<usize>() == 4 { 64 } else { 88 }
        && align_of::<Derivative>() == 2,
    "the initialized payload"
);

/// The fixed C fields of the `PureProxy` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct PureProxy {
    /// The `spawner` field of this event.
    pub spawner: AccountId32,
    /// The `proxy_type` field of this event.
    pub proxy_type: Cursor<16>,
    /// The `index` field of this event.
    pub index: u16,
    /// The initialized bytes before `height`.
    pub padding_height: [u8; 2],
    /// The `height` field of this event.
    pub height: u32,
    /// The `extrinsic_index` field of this event.
    pub extrinsic_index: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 0 } else { 4 }],
}

const _: () = assert!(
    size_of::<PureProxy>() == if size_of::<usize>() == 4 { 64 } else { 88 }
        && align_of::<PureProxy>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Multisig` payload.
    pub multisig: Multisig,
    /// The `Derivative` payload.
    pub derivative: Derivative,
    /// The `PureProxy` payload.
    pub pure_proxy: PureProxy,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; if size_of::<usize>() == 4 { 64 } else { 88 }],
}

const _: () = assert!(
    size_of::<Payload>() == if size_of::<usize>() == 4 { 64 } else { 88 }
        && align_of::<Payload>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct DerivedDescriptorRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 3 } else { 7 }],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<DerivedDescriptorRecord>() == if size_of::<usize>() == 4 { 68 } else { 96 }
        && align_of::<DerivedDescriptorRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 }
        && core::mem::offset_of!(DerivedDescriptorRecord, value)
            == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the tag and aligned payload"
);

impl From<DerivedDescriptor<'_>> for DerivedDescriptorRecord {
    fn from(event: DerivedDescriptor<'_>) -> Self {
        let (kind, value) = match event {
            DerivedDescriptor::Multisig { threshold, signatories } => (
                0,
                Payload {
                    multisig: Multisig {
                        threshold,
                        padding_signatories: [0; if size_of::<usize>() == 4 { 2 } else { 6 }],
                        signatories: Cursor::<157>::start_counted(&signatories.remaining()),
                        padding: [0; 40],
                    },
                },
            ),
            DerivedDescriptor::Derivative { parent, index } => (
                1,
                Payload {
                    derivative: Derivative {
                        parent,
                        index,
                        padding: [0; if size_of::<usize>() == 4 { 30 } else { 54 }],
                    },
                },
            ),
            DerivedDescriptor::PureProxy {
                spawner,
                proxy_type,
                index,
                height,
                extrinsic_index,
            } => (
                2,
                Payload {
                    pure_proxy: PureProxy {
                        spawner,
                        proxy_type: Cursor::<16>::start_counted(&proxy_type.remaining()),
                        index,
                        padding_height: [0; 2],
                        height,
                        extrinsic_index,
                        padding: [0; if size_of::<usize>() == 4 { 0 } else { 4 }],
                    },
                },
            ),
        };
        Self { kind, padding: [0; if size_of::<usize>() == 4 { 3 } else { 7 }], value }
    }
}
