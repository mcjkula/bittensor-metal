//! The C export of the call `AdminUtils::sudo_set_tao_usd_price_oracle`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::admin_utils::sudo_set_tao_usd_price_oracle;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;

use crate::input::{self, Mirror, Optional};
use crate::status;

/// The C layout of the input of the arguments of the call
/// `AdminUtils::sudo_set_tao_usd_price_oracle`.
///
/// C type: `BittensorMetalNodeSubtensorAdminUtilsSudoSetTaoUsdPriceOracleArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `oracle`, of type `Option`.
    oracle: Optional<AccountId32>,
}

const _: () = assert!(
    size_of::<Arguments>() == 33,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetTaoUsdPriceOracleArguments` is 33 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 1,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetTaoUsdPriceOracleArguments` is aligned to 1"
);

impl Mirror for Arguments {
    type Native<'call> = sudo_set_tao_usd_price_oracle::Arguments;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let oracle = unsafe { self.oracle.get() }?.copied();
        Ok(sudo_set_tao_usd_price_oracle::Arguments { oracle })
    }
}

/// Writes the encoded call `AdminUtils::sudo_set_tao_usd_price_oracle` to `output`, and the
/// length of the encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_admin_utils_sudo_set_tao_usd_price_oracle_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
