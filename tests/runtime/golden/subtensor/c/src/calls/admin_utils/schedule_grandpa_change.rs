//! The C export of the call `AdminUtils::schedule_grandpa_change`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::admin_utils::schedule_grandpa_change;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_consensus_grandpa::app::public::Public;

use crate::input::{self, Mirror, Optional, Sequence};
use crate::status;

/// The C layout of the input of `AdminUtils.schedule_grandpa_change.next_authorities`.
///
/// C type:
/// `BittensorMetalNodeSubtensorAdminUtilsScheduleGrandpaChangeNextAuthoritiesInputItem`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct NextAuthoritiesInputItem {
    /// The field `field_0`, of type `sp_consensus_grandpa::app::Public`.
    field_0: Public,
    /// The field `field_1`, of type `u64`.
    field_1: u64,
}

const _: () = assert!(
    size_of::<NextAuthoritiesInputItem>() == 40,
    "`BittensorMetalNodeSubtensorAdminUtilsScheduleGrandpaChangeNextAuthoritiesInputItem` is 40 bytes"
);
const _: () = assert!(
    align_of::<NextAuthoritiesInputItem>() == 8,
    "`BittensorMetalNodeSubtensorAdminUtilsScheduleGrandpaChangeNextAuthoritiesInputItem` is aligned to 8"
);

impl Mirror for NextAuthoritiesInputItem {
    type Native<'call> = schedule_grandpa_change::NextAuthoritiesInputItem;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let field_0 = self.field_0;
        let field_1 = self.field_1;
        Ok(schedule_grandpa_change::NextAuthoritiesInputItem { field_0, field_1 })
    }
}

/// The C layout of the input of the arguments of the call
/// `AdminUtils::schedule_grandpa_change`.
///
/// C type: `BittensorMetalNodeSubtensorAdminUtilsScheduleGrandpaChangeArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `next_authorities`, of type `Vec<(sp_consensus_grandpa::app::Public, u64)>`.
    next_authorities: Sequence<NextAuthoritiesInputItem>,
    /// The field `in_blocks`, of type `u32`.
    in_blocks: u32,
    /// The field `forced`, of type `Option`.
    forced: Optional<u32>,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 32 } else { 20 },
    "`BittensorMetalNodeSubtensorAdminUtilsScheduleGrandpaChangeArguments` is 32 bytes where a pointer is 8, and 20 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorAdminUtilsScheduleGrandpaChangeArguments` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Arguments {
    type Native<'call> = schedule_grandpa_change::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        unsafe { self.next_authorities.admit(lent) }?;
        let in_blocks = self.in_blocks;
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let forced = unsafe { self.forced.get() }?.copied();
        Ok(schedule_grandpa_change::Arguments {
            next_authorities: &self.next_authorities,
            in_blocks,
            forced,
        })
    }
}

/// Writes the encoded call `AdminUtils::schedule_grandpa_change` to `output`, and the length of
/// the encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_admin_utils_schedule_grandpa_change_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
