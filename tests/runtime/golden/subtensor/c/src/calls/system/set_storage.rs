//! The C export of the call `System::set_storage`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::system::set_storage;
use runtime_interface::input::{EncodeError, Lend};

use crate::input::{self, Mirror, Sequence};
use crate::status;

/// The C layout of the input of `System.set_storage.items`
/// (`BittensorMetalNodeSubtensorSystemSetStorageItemsInputItem`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct ItemsInputItem {
    /// The field `field_0`, of type `Vec<u8>`.
    field_0: Sequence<u8>,
    /// The field `field_1`, of type `Vec<u8>`.
    field_1: Sequence<u8>,
}

const _: () = assert!(
    size_of::<ItemsInputItem>() == if cfg!(target_pointer_width = "64") { 32 } else { 16 },
    "`BittensorMetalNodeSubtensorSystemSetStorageItemsInputItem` is 32 bytes where a pointer is 8, and 16 where it is 4"
);
const _: () = assert!(
    align_of::<ItemsInputItem>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorSystemSetStorageItemsInputItem` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for ItemsInputItem {
    type Native<'call> = set_storage::ItemsInputItem<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let field_0 = unsafe { self.field_0.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let field_1 = unsafe { self.field_1.view(lent) }?;
        Ok(set_storage::ItemsInputItem { field_0, field_1 })
    }
}

/// The C layout of the input of the arguments of the call `System::set_storage`
/// (`BittensorMetalNodeSubtensorSystemSetStorageArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `items`, of type `Vec<(Vec<u8>, Vec<u8>)>`.
    items: Sequence<ItemsInputItem>,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 16 } else { 8 },
    "`BittensorMetalNodeSubtensorSystemSetStorageArguments` is 16 bytes where a pointer is 8, and 8 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorSystemSetStorageArguments` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Arguments {
    type Native<'call> = set_storage::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        unsafe { self.items.admit(lent) }?;
        Ok(set_storage::Arguments { items: &self.items })
    }
}

/// Writes the encoded call `System::set_storage` to `output`, and the length of the encoding to
/// `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_system_set_storage_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
