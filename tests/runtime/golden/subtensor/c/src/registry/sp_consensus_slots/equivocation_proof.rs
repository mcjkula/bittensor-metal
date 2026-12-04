//! The type `sp_consensus_slots.EquivocationProof`.

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_consensus_babe::app::public::Public;
use runtime_interface::registry::sp_consensus_slots::equivocation_proof;
use runtime_interface::registry::sp_consensus_slots::slot::Slot;

use crate::input::Mirror;
use crate::registry::sp_runtime::generic::header::Header;

/// The C layout of the input of `sp_consensus_slots.EquivocationProof`
/// (`BittensorMetalNodeSubtensorSpConsensusSlotsEquivocationProof`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct EquivocationProof {
    /// The field `offender`, of type `sp_consensus_babe::app::Public`.
    offender: Public,
    /// The field `slot`, of type `sp_consensus_slots::Slot`.
    slot: Slot,
    /// The field `first_header`, of type `sp_runtime::generic::header::Header`.
    first_header: Header,
    /// The field `second_header`, of type `sp_runtime::generic::header::Header`.
    second_header: Header,
}

const _: () = assert!(
    size_of::<EquivocationProof>() == if cfg!(target_pointer_width = "64") { 280 } else { 256 },
    "`BittensorMetalNodeSubtensorSpConsensusSlotsEquivocationProof` is 280 bytes where a pointer is 8, and 256 where it is 4"
);
const _: () = assert!(
    align_of::<EquivocationProof>() == 8,
    "`BittensorMetalNodeSubtensorSpConsensusSlotsEquivocationProof` is aligned to 8"
);

impl Mirror for EquivocationProof {
    type Native<'call> = equivocation_proof::EquivocationProof<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let offender = self.offender;
        let slot = self.slot;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let first_header = unsafe { self.first_header.native(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let second_header = unsafe { self.second_header.native(lent) }?;
        Ok(equivocation_proof::EquivocationProof { offender, slot, first_header, second_header })
    }
}
