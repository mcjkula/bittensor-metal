//! The type `node_subtensor_runtime.check_mortality.CheckMortality`.

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::node_subtensor_runtime::check_mortality;

use crate::extensions::EraBytes;
use crate::input::Mirror;

/// The C layout of the input of `node_subtensor_runtime.check_mortality.CheckMortality`.
///
/// C type: `BittensorMetalNodeSubtensorNodeSubtensorRuntimeCheckMortalityCheckMortality`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct CheckMortality {
    /// The field `value`, of type `sp_runtime::generic::era::Era`.
    value: EraBytes,
}

const _: () = assert!(
    size_of::<CheckMortality>() == 2,
    "`BittensorMetalNodeSubtensorNodeSubtensorRuntimeCheckMortalityCheckMortality` is 2 bytes"
);
const _: () = assert!(
    align_of::<CheckMortality>() == 1,
    "`BittensorMetalNodeSubtensorNodeSubtensorRuntimeCheckMortalityCheckMortality` is aligned to 1"
);

impl Mirror for CheckMortality {
    type Native<'call> = check_mortality::CheckMortality;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the input initializes the selected Era payload.
        let value = unsafe { self.value.era() };
        Ok(check_mortality::CheckMortality { value })
    }
}
