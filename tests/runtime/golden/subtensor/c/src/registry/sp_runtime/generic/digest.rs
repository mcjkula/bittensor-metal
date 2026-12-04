//! The types of the scale-info module `sp_runtime::generic::digest`.

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_runtime::generic::digest;

use crate::input::{Mirror, Sequence};
use crate::registry::sp_runtime::generic::digest::digest_item::DigestItem;

pub mod digest_item;
pub mod view;

/// The C layout of the input of `sp_runtime.generic.digest.Digest`
/// (`BittensorMetalNodeSubtensorSpRuntimeGenericDigestDigest`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Digest {
    /// The field `logs`, of type `Vec<sp_runtime::generic::digest::DigestItem>`.
    logs: Sequence<DigestItem>,
}

const _: () = assert!(
    size_of::<Digest>() == if cfg!(target_pointer_width = "64") { 16 } else { 8 },
    "`BittensorMetalNodeSubtensorSpRuntimeGenericDigestDigest` is 16 bytes where a pointer is 8, and 8 where it is 4"
);
const _: () = assert!(
    align_of::<Digest>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorSpRuntimeGenericDigestDigest` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Digest {
    type Native<'call> = digest::Digest<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        unsafe { self.logs.admit(lent) }?;
        Ok(digest::Digest { logs: &self.logs })
    }
}
