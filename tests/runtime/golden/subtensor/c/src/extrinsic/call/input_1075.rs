//! Checked C encoder for
//! `BittensorMetalNodeSubtensorTransactionPaymentCallApiQueryCallFeeDetailsInput`.

use crate::extrinsic::call::standalone::{Argument, Standalone};
use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// The checked encoder for `BittensorMetalNodeSubtensorTransactionPaymentCallApiQueryCallFeeDetailsInput`.
pub(crate) const ENCODER: Standalone<0> = Standalone::new(
    crate::extrinsic::call::width(8, 16),
    crate::extrinsic::call::width(4, 8),
    [],
    &[
        Argument::new(0, visit_input_1075_field_0),
        Argument::new(crate::extrinsic::call::width(4, 8), visit_input_1075_field_1),
    ],
);

/// Visits a C argument of `BittensorMetalNodeSubtensorTransactionPaymentCallApiQueryCallFeeDetailsInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1075_field_0(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.indirect(
            input,
            crate::extrinsic::call::width(312, 336),
            depth,
            crate::extrinsic::call::type0::visit,
        )?;
    }
    Ok(())
}

/// Visits a C argument of `BittensorMetalNodeSubtensorTransactionPaymentCallApiQueryCallFeeDetailsInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1075_field_1(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u32>(input)?;
    }
    Ok(())
}
