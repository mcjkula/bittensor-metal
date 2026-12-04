//! The type `fp_self_contained.unchecked_extrinsic.UncheckedExtrinsic`.

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::fp_self_contained;

use crate::input::Mirror;
use crate::registry::sp_runtime::generic;

/// The C layout of the input of `fp_self_contained.unchecked_extrinsic.UncheckedExtrinsic`.
///
/// C type: `BittensorMetalNodeSubtensorFpSelfContainedUncheckedExtrinsicUncheckedExtrinsic`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct UncheckedExtrinsic {
    /// The field `value`, of type
    /// `sp_runtime::generic::unchecked_extrinsic::UncheckedExtrinsic`.
    value: generic::unchecked_extrinsic::UncheckedExtrinsic,
}

const _: () = assert!(
    size_of::<UncheckedExtrinsic>() == if cfg!(target_pointer_width = "64") { 16 } else { 8 },
    "`BittensorMetalNodeSubtensorFpSelfContainedUncheckedExtrinsicUncheckedExtrinsic` is 16 bytes where a pointer is 8, and 8 where it is 4"
);
const _: () = assert!(
    align_of::<UncheckedExtrinsic>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorFpSelfContainedUncheckedExtrinsicUncheckedExtrinsic` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for UncheckedExtrinsic {
    type Native<'call> = fp_self_contained::unchecked_extrinsic::UncheckedExtrinsic<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let value = unsafe { self.value.native(lent) }?;
        Ok(fp_self_contained::unchecked_extrinsic::UncheckedExtrinsic { value })
    }
}
