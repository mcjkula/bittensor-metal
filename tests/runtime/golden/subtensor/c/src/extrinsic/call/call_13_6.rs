//! Checked C encoder for `BittensorMetalNodeSubtensorMultisigAsMultiSafeArguments`.

use crate::extrinsic::call::standalone::{Argument, Standalone};
use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// The checked encoder for `BittensorMetalNodeSubtensorMultisigAsMultiSafeArguments`.
pub(crate) const ENCODER: Standalone<2> = Standalone::new(
    crate::extrinsic::call::width(48, 64),
    8,
    [13, 6],
    &[
        Argument::new(0, visit_call_13_6_argument_0),
        Argument::new(crate::extrinsic::call::width(4, 8), visit_call_13_6_argument_1),
        Argument::new(crate::extrinsic::call::width(12, 24), visit_call_13_6_argument_2),
        Argument::new(crate::extrinsic::call::width(24, 40), visit_call_13_6_argument_3),
        Argument::new(crate::extrinsic::call::width(32, 48), visit_call_13_6_argument_4),
    ],
);

/// Visits a C argument of `BittensorMetalNodeSubtensorMultisigAsMultiSafeArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_13_6_argument_0(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u16>(input)?;
    }
    Ok(())
}

/// Visits a C argument of `BittensorMetalNodeSubtensorMultisigAsMultiSafeArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_13_6_argument_1(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type7::visit(input, depth, encoder)?;
    }
    Ok(())
}

/// Visits a C argument of `BittensorMetalNodeSubtensorMultisigAsMultiSafeArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_13_6_argument_2(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type8::visit(input, depth, encoder)?;
    }
    Ok(())
}

/// Visits a C argument of `BittensorMetalNodeSubtensorMultisigAsMultiSafeArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_13_6_argument_3(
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

/// Visits a C argument of `BittensorMetalNodeSubtensorMultisigAsMultiSafeArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_13_6_argument_4(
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
