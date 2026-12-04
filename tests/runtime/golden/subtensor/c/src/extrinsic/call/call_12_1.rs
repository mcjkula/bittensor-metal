//! Checked C encoder for `BittensorMetalNodeSubtensorSudoSudoUncheckedWeightArguments`.

use crate::extrinsic::call::standalone::{Argument, Standalone};
use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// The checked encoder for `BittensorMetalNodeSubtensorSudoSudoUncheckedWeightArguments`.
pub(crate) const ENCODER: Standalone<2> = Standalone::new(
    24,
    8,
    [12, 1],
    &[Argument::new(0, visit_call_12_1_argument_0), Argument::new(8, visit_call_12_1_argument_1)],
);

/// Visits a C argument of `BittensorMetalNodeSubtensorSudoSudoUncheckedWeightArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_12_1_argument_0(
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

/// Visits a C argument of `BittensorMetalNodeSubtensorSudoSudoUncheckedWeightArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_12_1_argument_1(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type5::visit(input, depth, encoder)?;
    }
    Ok(())
}
