//! The type `pallet_contracts.primitives.Code`.

use core::fmt;

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::pallet_contracts::primitives::code;
use runtime_interface::registry::primitive_types::h256;

use crate::input::{Mirror, Sequence};

/// The C layout of the input of `pallet_contracts.primitives.Code`
/// (`BittensorMetalNodeSubtensorPalletContractsPrimitivesCode`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Code {
    /// The index of the variant.
    kind: u8,
    /// The fields of the variant.
    value: CodeVariants,
}

const _: () = assert!(
    size_of::<Code>() == if cfg!(target_pointer_width = "64") { 40 } else { 36 },
    "`BittensorMetalNodeSubtensorPalletContractsPrimitivesCode` is 40 bytes where a pointer is 8, and 36 where it is 4"
);
const _: () = assert!(
    align_of::<Code>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorPalletContractsPrimitivesCode` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

/// The fields of each variant of [`Code`] that carries data.
#[derive(Clone, Copy)]
#[repr(C)]
union CodeVariants {
    /// The fields of the variant `Upload`.
    upload: Sequence<u8>,
    /// The fields of the variant `Existing`.
    existing: h256::H256,
}

impl fmt::Debug for CodeVariants {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CodeVariants")
    }
}

const _: () = assert!(
    size_of::<CodeVariants>() == 32,
    "The union of `BittensorMetalNodeSubtensorPalletContractsPrimitivesCode` is 32 bytes"
);
const _: () = assert!(
    align_of::<CodeVariants>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "The union of `BittensorMetalNodeSubtensorPalletContractsPrimitivesCode` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Code {
    type Native<'call> = code::Code<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        match self.kind {
            0 => {
                // SAFETY: the kind selects the variant `Upload`, whose fields the union holds.
                let payload = unsafe { &self.value.upload };
                // SAFETY: the caller of the export lends every buffer of the input for the call.
                let value = unsafe { payload.view(lent) }?;
                Ok(code::Code::Upload { value })
            }
            1 => {
                // SAFETY: the kind selects the variant `Existing`, whose fields the union holds.
                let payload = unsafe { &self.value.existing };
                let value = *payload;
                Ok(code::Code::Existing { value })
            }
            _ => Err(EncodeError::InvalidValue),
        }
    }
}
