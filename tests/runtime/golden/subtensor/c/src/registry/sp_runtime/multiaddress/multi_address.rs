//! The type `sp_runtime.multiaddress.MultiAddress`.

use core::fmt;

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::sp_runtime::multiaddress::multi_address;

use crate::input::{Mirror, Sequence};

/// The C layout of the input of `sp_runtime.multiaddress.MultiAddress`
/// (`BittensorMetalNodeSubtensorSpRuntimeMultiaddressMultiAddress`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct MultiAddress {
    /// The index of the variant.
    kind: u8,
    /// The fields of the variant.
    value: MultiAddressVariants,
}

const _: () = assert!(
    size_of::<MultiAddress>() == if cfg!(target_pointer_width = "64") { 40 } else { 36 },
    "`BittensorMetalNodeSubtensorSpRuntimeMultiaddressMultiAddress` is 40 bytes where a pointer is 8, and 36 where it is 4"
);
const _: () = assert!(
    align_of::<MultiAddress>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorSpRuntimeMultiaddressMultiAddress` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

/// The fields of each variant of [`MultiAddress`] that carries data.
#[derive(Clone, Copy)]
#[repr(C)]
union MultiAddressVariants {
    /// The fields of the variant `Id`.
    id: AccountId32,
    /// The fields of the variant `Raw`.
    raw: Sequence<u8>,
    /// The fields of the variant `Address32`.
    address32: [u8; 32],
    /// The fields of the variant `Address20`.
    address20: [u8; 20],
}

impl fmt::Debug for MultiAddressVariants {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MultiAddressVariants")
    }
}

const _: () = assert!(
    size_of::<MultiAddressVariants>() == 32,
    "The union of `BittensorMetalNodeSubtensorSpRuntimeMultiaddressMultiAddress` is 32 bytes"
);
const _: () = assert!(
    align_of::<MultiAddressVariants>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "The union of `BittensorMetalNodeSubtensorSpRuntimeMultiaddressMultiAddress` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for MultiAddress {
    type Native<'call> = multi_address::MultiAddress<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        match self.kind {
            0 => {
                // SAFETY: the kind selects the variant `Id`, whose fields the union holds.
                let payload = unsafe { &self.value.id };
                let value = *payload;
                Ok(multi_address::MultiAddress::Id { value })
            }
            1 => Ok(multi_address::MultiAddress::Index),
            2 => {
                // SAFETY: the kind selects the variant `Raw`, whose fields the union holds.
                let payload = unsafe { &self.value.raw };
                // SAFETY: the caller of the export lends every buffer of the input for the call.
                let value = unsafe { payload.view(lent) }?;
                Ok(multi_address::MultiAddress::Raw { value })
            }
            3 => {
                // SAFETY: the kind selects the variant `Address32`, whose fields the union holds.
                let payload = unsafe { &self.value.address32 };
                let value = *payload;
                Ok(multi_address::MultiAddress::Address32 { value })
            }
            4 => {
                // SAFETY: the kind selects the variant `Address20`, whose fields the union holds.
                let payload = unsafe { &self.value.address20 };
                let value = *payload;
                Ok(multi_address::MultiAddress::Address20 { value })
            }
            _ => Err(EncodeError::InvalidValue),
        }
    }
}
