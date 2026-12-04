//! Checked C encoder for `BittensorMetalNodeSubtensorProxyCheckPermissionsInput`.

use crate::extrinsic::call::standalone::{Argument, Standalone};
use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// The checked encoder for `BittensorMetalNodeSubtensorProxyCheckPermissionsInput`.
pub(crate) const ENCODER: Standalone<32> = Standalone::new(
    crate::extrinsic::call::width(8, 16),
    crate::extrinsic::call::width(4, 8),
    [
        24, 9, 215, 131, 70, 114, 122, 14, 245, 140, 15, 160, 59, 175, 163, 35, 203, 197, 20, 136,
        217, 42, 26, 167, 19, 123, 3, 191, 181, 14, 252, 23,
    ],
    &[
        Argument::new(0, visit_input_678_field_0),
        Argument::new(crate::extrinsic::call::width(4, 8), visit_input_678_field_1),
    ],
);

/// Visits a C argument of `BittensorMetalNodeSubtensorProxyCheckPermissionsInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_678_field_0(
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

/// Visits a C argument of `BittensorMetalNodeSubtensorProxyCheckPermissionsInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_678_field_1(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type35::visit(input, depth, encoder)?;
    }
    Ok(())
}
