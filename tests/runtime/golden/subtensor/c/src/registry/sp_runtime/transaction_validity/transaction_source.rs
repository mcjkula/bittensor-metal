//! The type `sp_runtime.transaction_validity.TransactionSource`.

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_runtime::transaction_validity::transaction_source;

use crate::input::Mirror;

/// The C layout of the input of `sp_runtime.transaction_validity.TransactionSource`
/// (`BittensorMetalNodeSubtensorSpRuntimeTransactionValidityTransactionSource`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct TransactionSource {
    /// The index of the variant.
    kind: u8,
}

const _: () = assert!(
    size_of::<TransactionSource>() == 1,
    "`BittensorMetalNodeSubtensorSpRuntimeTransactionValidityTransactionSource` is 1 bytes"
);
const _: () = assert!(
    align_of::<TransactionSource>() == 1,
    "`BittensorMetalNodeSubtensorSpRuntimeTransactionValidityTransactionSource` is aligned to 1"
);

impl Mirror for TransactionSource {
    type Native<'call> = transaction_source::TransactionSource;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        match self.kind {
            0 => Ok(transaction_source::TransactionSource::InBlock),
            1 => Ok(transaction_source::TransactionSource::Local),
            2 => Ok(transaction_source::TransactionSource::External),
            _ => Err(EncodeError::InvalidValue),
        }
    }
}
