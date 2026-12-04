//! The type `sp_runtime.generic.digest.DigestItem`.

use core::fmt;

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_runtime::generic::digest::digest_item;

use crate::input::{Mirror, Sequence};

/// The C layout of the input of `sp_runtime.generic.digest.DigestItem`
/// (`BittensorMetalNodeSubtensorSpRuntimeGenericDigestDigestItem`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct DigestItem {
    /// The index of the variant.
    kind: u8,
    /// The fields of the variant.
    value: DigestItemVariants,
}

const _: () = assert!(
    size_of::<DigestItem>() == if cfg!(target_pointer_width = "64") { 32 } else { 16 },
    "`BittensorMetalNodeSubtensorSpRuntimeGenericDigestDigestItem` is 32 bytes where a pointer is 8, and 16 where it is 4"
);
const _: () = assert!(
    align_of::<DigestItem>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorSpRuntimeGenericDigestDigestItem` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

/// The fields of each variant of [`DigestItem`] that carries data.
#[derive(Clone, Copy)]
#[repr(C)]
union DigestItemVariants {
    /// The fields of the variant `PreRuntime`.
    pre_runtime: DigestItemPreRuntime,
    /// The fields of the variant `Consensus`.
    consensus: DigestItemConsensus,
    /// The fields of the variant `Seal`.
    seal: DigestItemSeal,
    /// The fields of the variant `Other`.
    other: Sequence<u8>,
}

impl fmt::Debug for DigestItemVariants {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DigestItemVariants")
    }
}

const _: () = assert!(
    size_of::<DigestItemVariants>() == if cfg!(target_pointer_width = "64") { 24 } else { 12 },
    "The union of `BittensorMetalNodeSubtensorSpRuntimeGenericDigestDigestItem` is 24 bytes where a pointer is 8, and 12 where it is 4"
);
const _: () = assert!(
    align_of::<DigestItemVariants>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "The union of `BittensorMetalNodeSubtensorSpRuntimeGenericDigestDigestItem` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

/// The fields of the variant `PreRuntime` of [`DigestItem`].
#[derive(Debug, Clone, Copy)]
#[repr(C)]
struct DigestItemPreRuntime {
    /// The field `field_0`, of type `[u8; 4]`.
    field_0: [u8; 4],
    /// The field `field_1`, of type `Vec<u8>`.
    field_1: Sequence<u8>,
}

const _: () = assert!(
    size_of::<DigestItemPreRuntime>() == if cfg!(target_pointer_width = "64") { 24 } else { 12 },
    "The fields of `PreRuntime` in `BittensorMetalNodeSubtensorSpRuntimeGenericDigestDigestItem` is 24 bytes where a pointer is 8, and 12 where it is 4"
);
const _: () = assert!(
    align_of::<DigestItemPreRuntime>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "The fields of `PreRuntime` in `BittensorMetalNodeSubtensorSpRuntimeGenericDigestDigestItem` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

/// The fields of the variant `Consensus` of [`DigestItem`].
#[derive(Debug, Clone, Copy)]
#[repr(C)]
struct DigestItemConsensus {
    /// The field `field_0`, of type `[u8; 4]`.
    field_0: [u8; 4],
    /// The field `field_1`, of type `Vec<u8>`.
    field_1: Sequence<u8>,
}

const _: () = assert!(
    size_of::<DigestItemConsensus>() == if cfg!(target_pointer_width = "64") { 24 } else { 12 },
    "The fields of `Consensus` in `BittensorMetalNodeSubtensorSpRuntimeGenericDigestDigestItem` is 24 bytes where a pointer is 8, and 12 where it is 4"
);
const _: () = assert!(
    align_of::<DigestItemConsensus>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "The fields of `Consensus` in `BittensorMetalNodeSubtensorSpRuntimeGenericDigestDigestItem` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

/// The fields of the variant `Seal` of [`DigestItem`].
#[derive(Debug, Clone, Copy)]
#[repr(C)]
struct DigestItemSeal {
    /// The field `field_0`, of type `[u8; 4]`.
    field_0: [u8; 4],
    /// The field `field_1`, of type `Vec<u8>`.
    field_1: Sequence<u8>,
}

const _: () = assert!(
    size_of::<DigestItemSeal>() == if cfg!(target_pointer_width = "64") { 24 } else { 12 },
    "The fields of `Seal` in `BittensorMetalNodeSubtensorSpRuntimeGenericDigestDigestItem` is 24 bytes where a pointer is 8, and 12 where it is 4"
);
const _: () = assert!(
    align_of::<DigestItemSeal>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "The fields of `Seal` in `BittensorMetalNodeSubtensorSpRuntimeGenericDigestDigestItem` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for DigestItem {
    type Native<'call> = digest_item::DigestItem<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        match self.kind {
            6 => {
                // SAFETY: the kind selects the variant `PreRuntime`, whose fields the union holds.
                let payload = unsafe { &self.value.pre_runtime };
                let field_0 = payload.field_0;
                // SAFETY: the caller of the export lends every buffer of the input for the call.
                let field_1 = unsafe { payload.field_1.view(lent) }?;
                Ok(digest_item::DigestItem::PreRuntime { field_0, field_1 })
            }
            4 => {
                // SAFETY: the kind selects the variant `Consensus`, whose fields the union holds.
                let payload = unsafe { &self.value.consensus };
                let field_0 = payload.field_0;
                // SAFETY: the caller of the export lends every buffer of the input for the call.
                let field_1 = unsafe { payload.field_1.view(lent) }?;
                Ok(digest_item::DigestItem::Consensus { field_0, field_1 })
            }
            5 => {
                // SAFETY: the kind selects the variant `Seal`, whose fields the union holds.
                let payload = unsafe { &self.value.seal };
                let field_0 = payload.field_0;
                // SAFETY: the caller of the export lends every buffer of the input for the call.
                let field_1 = unsafe { payload.field_1.view(lent) }?;
                Ok(digest_item::DigestItem::Seal { field_0, field_1 })
            }
            0 => {
                // SAFETY: the kind selects the variant `Other`, whose fields the union holds.
                let payload = unsafe { &self.value.other };
                // SAFETY: the caller of the export lends every buffer of the input for the call.
                let value = unsafe { payload.view(lent) }?;
                Ok(digest_item::DigestItem::Bytes { value })
            }
            8 => Ok(digest_item::DigestItem::RuntimeEnvironmentUpdated),
            _ => Err(EncodeError::InvalidValue),
        }
    }
}
