//! The C export of the call `AdminUtils::sudo_set_subnet_emission_weights_v2`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::admin_utils::sudo_set_subnet_emission_weights_v2;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::input::{self, Mirror, Sequence};
use crate::registry::pallet_subtensor::subnets::emission_weights::emission_slot::EmissionSlot;
use crate::status;

/// The C layout of the input of `AdminUtils.sudo_set_subnet_emission_weights_v2.split`.
///
/// C type:
/// `BittensorMetalNodeSubtensorAdminUtilsSudoSetSubnetEmissionWeightsV2SplitInputItemsItem`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct SplitInputItemsItem {
    /// The field `field_0`, of type
    /// `pallet_subtensor::subnets::emission_weights::EmissionSlot`.
    field_0: EmissionSlot,
    /// The field `field_1`, of type `u64`.
    field_1: u64,
}

const _: () = assert!(
    size_of::<SplitInputItemsItem>() == 16,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetSubnetEmissionWeightsV2SplitInputItemsItem` is 16 bytes"
);
const _: () = assert!(
    align_of::<SplitInputItemsItem>() == 8,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetSubnetEmissionWeightsV2SplitInputItemsItem` is aligned to 8"
);

impl Mirror for SplitInputItemsItem {
    type Native<'call> = sudo_set_subnet_emission_weights_v2::SplitInputItemsItem;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let field_0 = unsafe { self.field_0.native(lent) }?;
        let field_1 = self.field_1;
        Ok(sudo_set_subnet_emission_weights_v2::SplitInputItemsItem { field_0, field_1 })
    }
}

/// The C layout of the input of the arguments of the call
/// `AdminUtils::sudo_set_subnet_emission_weights_v2`.
///
/// C type: `BittensorMetalNodeSubtensorAdminUtilsSudoSetSubnetEmissionWeightsV2Arguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    netuid: NetUid,
    /// The field `split`, of type `bounded_collections::bounded_vec::BoundedVec`.
    split: Sequence<SplitInputItemsItem>,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 24 } else { 12 },
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetSubnetEmissionWeightsV2Arguments` is 24 bytes where a pointer is 8, and 12 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetSubnetEmissionWeightsV2Arguments` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Arguments {
    type Native<'call> = sudo_set_subnet_emission_weights_v2::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let netuid = self.netuid;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        unsafe { self.split.admit(lent) }?;
        Ok(sudo_set_subnet_emission_weights_v2::Arguments { netuid, split: &self.split })
    }
}

/// Writes the encoded call `AdminUtils::sudo_set_subnet_emission_weights_v2` to `output`, and
/// the length of the encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_admin_utils_sudo_set_subnet_emission_weights_v2_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
