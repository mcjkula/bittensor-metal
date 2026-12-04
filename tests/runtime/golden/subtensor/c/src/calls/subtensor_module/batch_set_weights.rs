//! The C export of the call `SubtensorModule::batch_set_weights`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::subtensor_module::batch_set_weights;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::input::{self, Mirror, Sequence};
use crate::status;

/// The C layout of the input of `SubtensorModule.batch_set_weights.weights`
/// (`BittensorMetalNodeSubtensorSubtensorModuleBatchSetWeightsWeightsInputItemItem`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct WeightsInputItemItem {
    /// The field `field_0`, of type `Compact<u16>`.
    field_0: u16,
    /// The field `field_1`, of type `Compact<u16>`.
    field_1: u16,
}

const _: () = assert!(
    size_of::<WeightsInputItemItem>() == 4,
    "`BittensorMetalNodeSubtensorSubtensorModuleBatchSetWeightsWeightsInputItemItem` is 4 bytes"
);
const _: () = assert!(
    align_of::<WeightsInputItemItem>() == 2,
    "`BittensorMetalNodeSubtensorSubtensorModuleBatchSetWeightsWeightsInputItemItem` is aligned to 2"
);

impl Mirror for WeightsInputItemItem {
    type Native<'call> = batch_set_weights::WeightsInputItemItem;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let field_0 = self.field_0;
        let field_1 = self.field_1;
        Ok(batch_set_weights::WeightsInputItemItem { field_0, field_1 })
    }
}

/// The C layout of the input of the arguments of the call `SubtensorModule::batch_set_weights`.
///
/// C type: `BittensorMetalNodeSubtensorSubtensorModuleBatchSetWeightsArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `netuids`, of type `Vec<Compact<subtensor_runtime_common::NetUid>>`.
    netuids: Sequence<NetUid>,
    /// The field `weights`, of type `Vec<Vec<(Compact<u16>, Compact<u16>)>>`.
    weights: Sequence<Sequence<WeightsInputItemItem>>,
    /// The field `version_keys`, of type `Vec<Compact<u64>>`.
    version_keys: Sequence<u64>,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 48 } else { 24 },
    "`BittensorMetalNodeSubtensorSubtensorModuleBatchSetWeightsArguments` is 48 bytes where a pointer is 8, and 24 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorSubtensorModuleBatchSetWeightsArguments` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Arguments {
    type Native<'call> = batch_set_weights::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let netuids = unsafe { self.netuids.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        unsafe { self.weights.admit(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let version_keys = unsafe { self.version_keys.view(lent) }?;
        Ok(batch_set_weights::Arguments { netuids, weights: &self.weights, version_keys })
    }
}

/// Writes the encoded call `SubtensorModule::batch_set_weights` to `output`, and the length of
/// the encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_subtensor_module_batch_set_weights_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
