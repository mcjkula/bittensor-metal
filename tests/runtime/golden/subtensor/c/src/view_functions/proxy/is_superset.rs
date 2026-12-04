//! The view function `Proxy::is_superset`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::view_functions::proxy::is_superset;

use crate::input::{self, Mirror};
use crate::registry::subtensor_runtime_common::proxy::proxy_type::ProxyType;
use crate::{decode, status};

/// The C layout of the input of `Proxy::is_superset`
/// (`BittensorMetalNodeSubtensorProxyIsSupersetInput`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Input {
    /// The field `to_check`, of type `subtensor_runtime_common::proxy::ProxyType`.
    to_check: ProxyType,
    /// The field `against`, of type `subtensor_runtime_common::proxy::ProxyType`.
    against: ProxyType,
}

const _: () = assert!(
    size_of::<Input>() == 2,
    "`BittensorMetalNodeSubtensorProxyIsSupersetInput` is 2 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 1,
    "`BittensorMetalNodeSubtensorProxyIsSupersetInput` is aligned to 1"
);

impl Mirror for Input {
    type Native<'call> = is_superset::Input;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let to_check = unsafe { self.to_check.native(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let against = unsafe { self.against.native(lent) }?;
        Ok(is_superset::Input { to_check, against })
    }
}

/// Writes the encoded inputs of `Proxy::is_superset` to `output`, and the length of the
/// encoding to `output_written`.
///
/// # Safety
///
/// `inputs`, when not null, is valid for a read of one [`Input`], and each sequence it lends is
/// valid for reads of its items; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_view_function_proxy_is_superset_encode(
    inputs: Option<NonNull<Input>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(inputs, output, output_written) })
}
/// Decodes the result of `Proxy::is_superset`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_view_function_proxy_is_superset_decode(
    encoded: Slice,
    output_value: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe { decode::read_scalar(encoded, output_value, is_superset::decode) })
}
