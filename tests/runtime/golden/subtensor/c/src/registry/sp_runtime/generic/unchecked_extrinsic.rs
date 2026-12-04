//! The type `sp_runtime.generic.unchecked_extrinsic.UncheckedExtrinsic`.

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_runtime::generic::unchecked_extrinsic;

use crate::input::{Mirror, Sequence};

/// The C layout of the input of `sp_runtime.generic.unchecked_extrinsic.UncheckedExtrinsic`.
///
/// C type: `BittensorMetalNodeSubtensorSpRuntimeGenericUncheckedExtrinsicUncheckedExtrinsic`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct UncheckedExtrinsic {
    /// The field `value`, of type `Vec<u8>`.
    value: Sequence<u8>,
}

const _: () = assert!(
    size_of::<UncheckedExtrinsic>() == if cfg!(target_pointer_width = "64") { 16 } else { 8 },
    "`BittensorMetalNodeSubtensorSpRuntimeGenericUncheckedExtrinsicUncheckedExtrinsic` is 16 bytes where a pointer is 8, and 8 where it is 4"
);
const _: () = assert!(
    align_of::<UncheckedExtrinsic>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorSpRuntimeGenericUncheckedExtrinsicUncheckedExtrinsic` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for UncheckedExtrinsic {
    type Native<'call> = unchecked_extrinsic::UncheckedExtrinsic<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let value = unsafe { self.value.view(lent) }?;
        Ok(unchecked_extrinsic::UncheckedExtrinsic { value })
    }
}
