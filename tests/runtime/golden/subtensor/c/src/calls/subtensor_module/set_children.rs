//! The C export of the call `SubtensorModule::set_children`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::subtensor_module::set_children;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::input::{self, Mirror, Sequence};
use crate::status;

/// The C layout of the input of `SubtensorModule.set_children.children`
/// (`BittensorMetalNodeSubtensorSubtensorModuleSetChildrenChildrenInputItem`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct ChildrenInputItem {
    /// The field `field_0`, of type `u64`.
    field_0: u64,
    /// The field `field_1`, of type `sp_core::crypto::AccountId32`.
    field_1: AccountId32,
}

const _: () = assert!(
    size_of::<ChildrenInputItem>() == 40,
    "`BittensorMetalNodeSubtensorSubtensorModuleSetChildrenChildrenInputItem` is 40 bytes"
);
const _: () = assert!(
    align_of::<ChildrenInputItem>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModuleSetChildrenChildrenInputItem` is aligned to 8"
);

impl Mirror for ChildrenInputItem {
    type Native<'call> = set_children::ChildrenInputItem;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let field_0 = self.field_0;
        let field_1 = self.field_1;
        Ok(set_children::ChildrenInputItem { field_0, field_1 })
    }
}

/// The C layout of the input of the arguments of the call `SubtensorModule::set_children`
/// (`BittensorMetalNodeSubtensorSubtensorModuleSetChildrenArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    hotkey: AccountId32,
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    netuid: NetUid,
    /// The field `children`, of type `Vec<(u64, sp_core::crypto::AccountId32)>`.
    children: Sequence<ChildrenInputItem>,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 56 } else { 44 },
    "`BittensorMetalNodeSubtensorSubtensorModuleSetChildrenArguments` is 56 bytes where a pointer is 8, and 44 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorSubtensorModuleSetChildrenArguments` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Arguments {
    type Native<'call> = set_children::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let hotkey = self.hotkey;
        let netuid = self.netuid;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        unsafe { self.children.admit(lent) }?;
        Ok(set_children::Arguments { hotkey, netuid, children: &self.children })
    }
}

/// Writes the encoded call `SubtensorModule::set_children` to `output`, and the length of the
/// encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_subtensor_module_set_children_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
