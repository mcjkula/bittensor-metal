//! The errors of the `SubtensorModule` pallet.

use core::ptr::NonNull;

use c::slice::Slice;
use c::status::Status;
use runtime_interface::errors::subtensor_module;
use runtime_interface::registry::pallet_subtensor::pallet::error::Kind;

use crate::{decode, status};

/// The header's `BittensorMetalNodeSubtensorPalletSubtensorPalletError`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct PalletError {
    /// The SCALE index of the decoded variant.
    pub kind: Kind,
}

const _: () =
    assert!(size_of::<PalletError>() == 1 && align_of::<PalletError>() == 1, "one C tag byte");

/// Decodes the entire SCALE encoding of the `SubtensorModule` pallet error.
///
/// # Safety
///
/// The non-null, nonempty input is readable and remains stable. A non-null destination holds
/// one writable value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_error_subtensor_module_decode(
    encoded: Slice,
    output_value: Option<NonNull<PalletError>>,
) -> Status {
    // SAFETY: the caller lends the input and the writable destination.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the variant.
///
/// # Safety
///
/// The caller lends the input and writable destination.
unsafe fn decode_output(
    encoded: Slice,
    output_value: Option<NonNull<PalletError>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the input and the writable destination.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            subtensor_module::decode(input).map(|kind| PalletError { kind })
        })
    }
}
