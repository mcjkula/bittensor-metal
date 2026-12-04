//! The C layout `BittensorMetalNodeSubtensorPalletTransactionPaymentTypesRuntimeDispatch`.

use runtime_interface::registry::frame_support::dispatch::dispatch_class::DispatchClass;
use runtime_interface::registry::pallet_transaction_payment::runtime_dispatch;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

use crate::results::sp_weights_weight_v2_weight_fields::Weight;

/// The frozen C layout
/// `BittensorMetalNodeSubtensorPalletTransactionPaymentTypesRuntimeDispatch`.
#[repr(C)]
pub struct RuntimeDispatch {
    /// The decoded `weight` field.
    pub weight: Weight,
    /// The decoded `class` field.
    pub class: DispatchClass,
    /// The initialized gap before `partial_fee`.
    pub padding_before_partial_fee: [u8; 7],
    /// The decoded `partial_fee` field.
    pub partial_fee: TaoBalance,
}

const _: () = {
    assert!(
        size_of::<RuntimeDispatch>() == 32 && align_of::<RuntimeDispatch>() == 8,
        "the frozen C size and alignment"
    );
    assert!(core::mem::offset_of!(RuntimeDispatch, weight) == 0, "the frozen C offset");
    assert!(core::mem::offset_of!(RuntimeDispatch, class) == 16, "the frozen C offset");
    assert!(core::mem::offset_of!(RuntimeDispatch, partial_fee) == 24, "the frozen C offset");
};

impl From<runtime_dispatch::RuntimeDispatch> for RuntimeDispatch {
    fn from(value: runtime_dispatch::RuntimeDispatch) -> Self {
        Self {
            weight: Weight::from(value.weight),
            class: value.class,
            padding_before_partial_fee: [0; 7],
            partial_fee: value.partial_fee,
        }
    }
}
