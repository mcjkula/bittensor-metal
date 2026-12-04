//! The C export of the call `SubtensorModule::swap_basket_many`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::subtensor_module::swap_basket_many;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::input::{self, Mirror, Sequence};
use crate::status;

/// The C layout of the input of `SubtensorModule.swap_basket_many.legs`
/// (`BittensorMetalNodeSubtensorSubtensorModuleSwapBasketManyLegsInputItemsItem`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct LegsInputItemsItem {
    /// The field `field_0`, of type `subtensor_runtime_common::NetUid`.
    field_0: NetUid,
    /// The field `field_1`, of type `subtensor_runtime_common::NetUid`.
    field_1: NetUid,
    /// The field `field_2`, of type `subtensor_runtime_common::currency::AlphaBalance`.
    field_2: AlphaBalance,
    /// The field `field_3`, of type `u64`.
    field_3: u64,
}

const _: () = assert!(
    size_of::<LegsInputItemsItem>() == 24,
    "`BittensorMetalNodeSubtensorSubtensorModuleSwapBasketManyLegsInputItemsItem` is 24 bytes"
);
const _: () = assert!(
    align_of::<LegsInputItemsItem>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModuleSwapBasketManyLegsInputItemsItem` is aligned to 8"
);

impl Mirror for LegsInputItemsItem {
    type Native<'call> = swap_basket_many::LegsInputItemsItem;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let field_0 = self.field_0;
        let field_1 = self.field_1;
        let field_2 = self.field_2;
        let field_3 = self.field_3;
        Ok(swap_basket_many::LegsInputItemsItem { field_0, field_1, field_2, field_3 })
    }
}

/// The C layout of the input of the arguments of the call `SubtensorModule::swap_basket_many`.
///
/// C type: `BittensorMetalNodeSubtensorSubtensorModuleSwapBasketManyArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    hotkey: AccountId32,
    /// The field `legs`, of type `bounded_collections::bounded_vec::BoundedVec`.
    legs: Sequence<LegsInputItemsItem>,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 48 } else { 40 },
    "`BittensorMetalNodeSubtensorSubtensorModuleSwapBasketManyArguments` is 48 bytes where a pointer is 8, and 40 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorSubtensorModuleSwapBasketManyArguments` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Arguments {
    type Native<'call> = swap_basket_many::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let hotkey = self.hotkey;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        unsafe { self.legs.admit(lent) }?;
        Ok(swap_basket_many::Arguments { hotkey, legs: &self.legs })
    }
}

/// Writes the encoded call `SubtensorModule::swap_basket_many` to `output`, and the length of
/// the encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_subtensor_module_swap_basket_many_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
