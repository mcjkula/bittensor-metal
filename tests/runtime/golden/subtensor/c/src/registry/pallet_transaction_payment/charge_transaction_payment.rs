//! The type `pallet_transaction_payment.ChargeTransactionPayment`.

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::pallet_transaction_payment::charge_transaction_payment;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

use crate::input::Mirror;

/// The C layout of the input of `pallet_transaction_payment.ChargeTransactionPayment`.
///
/// C type: `BittensorMetalNodeSubtensorPalletTransactionPaymentChargeTransactionPayment`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct ChargeTransactionPayment {
    /// The field `value`, of type `Compact<subtensor_runtime_common::currency::TaoBalance>`.
    value: TaoBalance,
}

const _: () = assert!(
    size_of::<ChargeTransactionPayment>() == 8,
    "`BittensorMetalNodeSubtensorPalletTransactionPaymentChargeTransactionPayment` is 8 bytes"
);
const _: () = assert!(
    align_of::<ChargeTransactionPayment>() == 8,
    "`BittensorMetalNodeSubtensorPalletTransactionPaymentChargeTransactionPayment` is aligned to 8"
);

impl Mirror for ChargeTransactionPayment {
    type Native<'call> = charge_transaction_payment::ChargeTransactionPayment;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let value = self.value;
        Ok(charge_transaction_payment::ChargeTransactionPayment { value })
    }
}
