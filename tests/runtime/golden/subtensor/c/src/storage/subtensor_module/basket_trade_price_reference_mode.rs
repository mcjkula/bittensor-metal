//! The C storage interface of `SubtensorModule::BasketTradePriceReferenceMode`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::registry::pallet_subtensor::pallet::basket_trade_price_reference;
use runtime_interface::storage::subtensor_module::basket_trade_price_reference_mode;

use crate::{decode, status, storage};

/// The header's
/// `BittensorMetalNodeSubtensorPalletSubtensorPalletBasketTradePriceReferenceKind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct BasketTradePriceReference {
    /// The SCALE index of the decoded variant.
    pub kind: basket_trade_price_reference::BasketTradePriceReference,
}

const _: () = assert!(
    size_of::<BasketTradePriceReference>() == 1 && align_of::<BasketTradePriceReference>() == 1,
    "one C tag byte"
);

/// Decodes the entire SCALE encoding of the `SubtensorModule::BasketTradePriceReferenceMode`
/// stored value.
///
/// # Safety
///
/// The non-null, nonempty input is readable and remains stable. A non-null destination holds
/// one writable value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_basket_trade_price_reference_mode_decode(
    encoded: Slice,
    output_value: Option<NonNull<BasketTradePriceReference>>,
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
    output_value: Option<NonNull<BasketTradePriceReference>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the input and the writable destination.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            basket_trade_price_reference_mode::decode(input)
                .map(|kind| BasketTradePriceReference { kind })
        })
    }
}
/// Writes the storage key of `SubtensorModule::BasketTradePriceReferenceMode` and reports its
/// length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_basket_trade_price_reference_mode_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(
            basket_trade_price_reference_mode::encode_into,
            basket_trade_price_reference_mode::KEY.len(),
            output,
            output_written,
        )
    })
}
