//! The C layout `BittensorMetalNodeSubtensorPalletTransactionPaymentTypesFeeDetails`.

use runtime_interface::registry::pallet_transaction_payment::fee_details;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

use crate::registry::pallet_transaction_payment::inclusion_fee::OptionalInclusionFee;

/// The frozen C layout `BittensorMetalNodeSubtensorPalletTransactionPaymentTypesFeeDetails`.
#[repr(C)]
pub struct FeeDetails {
    /// The decoded `inclusion_fee` field.
    pub inclusion_fee: OptionalInclusionFee,
    /// The decoded `tip` field.
    pub tip: TaoBalance,
}

const _: () = {
    assert!(
        size_of::<FeeDetails>() == 40 && align_of::<FeeDetails>() == 8,
        "the frozen C size and alignment"
    );
    assert!(core::mem::offset_of!(FeeDetails, inclusion_fee) == 0, "the frozen C offset");
    assert!(core::mem::offset_of!(FeeDetails, tip) == 32, "the frozen C offset");
};

impl From<fee_details::FeeDetails> for FeeDetails {
    fn from(value: fee_details::FeeDetails) -> Self {
        Self { inclusion_fee: OptionalInclusionFee::from(value.inclusion_fee), tip: value.tip }
    }
}
