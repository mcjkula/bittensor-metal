//! The type `sp_runtime.generic.block.Block`.

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_runtime::generic::block;

use crate::input::{Mirror, Sequence};
use crate::registry::fp_self_contained::unchecked_extrinsic::UncheckedExtrinsic;
use crate::registry::sp_runtime::generic::header::Header;

/// The C layout of the input of `sp_runtime.generic.block.Block`
/// (`BittensorMetalNodeSubtensorSpRuntimeGenericBlockBlock`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Block {
    /// The field `header`, of type `sp_runtime::generic::header::Header`.
    header: Header,
    /// The field `extrinsics`, of type
    /// `Vec<fp_self_contained::unchecked_extrinsic::UncheckedExtrinsic>`.
    extrinsics: Sequence<UncheckedExtrinsic>,
}

const _: () = assert!(
    size_of::<Block>() == if cfg!(target_pointer_width = "64") { 136 } else { 116 },
    "`BittensorMetalNodeSubtensorSpRuntimeGenericBlockBlock` is 136 bytes where a pointer is 8, and 116 where it is 4"
);
const _: () = assert!(
    align_of::<Block>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorSpRuntimeGenericBlockBlock` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Block {
    type Native<'call> = block::Block<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let header = unsafe { self.header.native(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        unsafe { self.extrinsics.admit(lent) }?;
        Ok(block::Block { header, extrinsics: &self.extrinsics })
    }
}
