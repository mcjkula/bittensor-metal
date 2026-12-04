//! The C export of the call `MevShield::announce_next_key`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::mev_shield::announce_next_key;
use runtime_interface::input::{EncodeError, Lend};

use crate::input::{self, Mirror, Optional, Sequence};
use crate::status;

/// The C layout of the input of the arguments of the call `MevShield::announce_next_key`
/// (`BittensorMetalNodeSubtensorMevShieldAnnounceNextKeyArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `enc_key`, of type `Option`.
    enc_key: Optional<Sequence<u8>>,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 24 } else { 12 },
    "`BittensorMetalNodeSubtensorMevShieldAnnounceNextKeyArguments` is 24 bytes where a pointer is 8, and 12 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorMevShieldAnnounceNextKeyArguments` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Arguments {
    type Native<'call> = announce_next_key::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let enc_key = match unsafe { self.enc_key.get() }? {
            None => None,
            Some(inner) => {
                // SAFETY: the caller of the export lends every buffer of the input for the call.
                let values = unsafe { inner.view(lent) }?;
                Some(values)
            }
        };
        Ok(announce_next_key::Arguments { enc_key })
    }
}

/// Writes the encoded call `MevShield::announce_next_key` to `output`, and the length of the
/// encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_mev_shield_announce_next_key_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
