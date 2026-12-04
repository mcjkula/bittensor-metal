//! The C export of the call `AdminUtils::sudo_set_basket_trade_price_reference`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::admin_utils::sudo_set_basket_trade_price_reference;
use runtime_interface::input::{EncodeError, Lend};

use crate::input::{self, Mirror};
use crate::registry::pallet_subtensor::pallet::basket_trade_price_reference::BasketTradePriceReference;
use crate::status;

/// The C layout of the input of the arguments of the call
/// `AdminUtils::sudo_set_basket_trade_price_reference`.
///
/// C type: `BittensorMetalNodeSubtensorAdminUtilsSudoSetBasketTradePriceReferenceArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `reference`, of type `pallet_subtensor::pallet::BasketTradePriceReference`.
    reference: BasketTradePriceReference,
}

const _: () = assert!(
    size_of::<Arguments>() == 1,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetBasketTradePriceReferenceArguments` is 1 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 1,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetBasketTradePriceReferenceArguments` is aligned to 1"
);

impl Mirror for Arguments {
    type Native<'call> = sudo_set_basket_trade_price_reference::Arguments;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let reference = unsafe { self.reference.native(lent) }?;
        Ok(sudo_set_basket_trade_price_reference::Arguments { reference })
    }
}

/// Writes the encoded call `AdminUtils::sudo_set_basket_trade_price_reference` to `output`, and
/// the length of the encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_admin_utils_sudo_set_basket_trade_price_reference_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
