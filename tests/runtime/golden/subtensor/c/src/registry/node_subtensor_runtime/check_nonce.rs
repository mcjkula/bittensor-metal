//! The type `node_subtensor_runtime.check_nonce.CheckNonce`.

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::node_subtensor_runtime::check_nonce;

use crate::input::Mirror;

/// The C layout of the input of `node_subtensor_runtime.check_nonce.CheckNonce`
/// (`BittensorMetalNodeSubtensorNodeSubtensorRuntimeCheckNonceCheckNonce`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct CheckNonce {
    /// The field `value`, of type `Compact<u32>`.
    value: u32,
}

const _: () = assert!(
    size_of::<CheckNonce>() == 4,
    "`BittensorMetalNodeSubtensorNodeSubtensorRuntimeCheckNonceCheckNonce` is 4 bytes"
);
const _: () = assert!(
    align_of::<CheckNonce>() == 4,
    "`BittensorMetalNodeSubtensorNodeSubtensorRuntimeCheckNonceCheckNonce` is aligned to 4"
);

impl Mirror for CheckNonce {
    type Native<'call> = check_nonce::CheckNonce;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let value = self.value;
        Ok(check_nonce::CheckNonce { value })
    }
}
