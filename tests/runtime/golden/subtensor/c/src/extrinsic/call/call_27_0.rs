//! Checked C encoder for `BittensorMetalNodeSubtensorCrowdloanCreateArguments`.

use crate::extrinsic::call::standalone::{Argument, Standalone};
use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// The checked encoder for `BittensorMetalNodeSubtensorCrowdloanCreateArguments`.
pub(crate) const ENCODER: Standalone<2> = Standalone::new(
    crate::extrinsic::call::width(72, 80),
    8,
    [27, 0],
    &[
        Argument::new(0, visit_call_27_0_argument_0),
        Argument::new(8, visit_call_27_0_argument_1),
        Argument::new(16, visit_call_27_0_argument_2),
        Argument::new(24, visit_call_27_0_argument_3),
        Argument::new(crate::extrinsic::call::width(28, 32), visit_call_27_0_argument_4),
        Argument::new(crate::extrinsic::call::width(32, 40), visit_call_27_0_argument_5),
    ],
);

/// Visits a C argument of `BittensorMetalNodeSubtensorCrowdloanCreateArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_27_0_argument_0(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type27::visit(input, depth, encoder)?;
    }
    Ok(())
}

/// Visits a C argument of `BittensorMetalNodeSubtensorCrowdloanCreateArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_27_0_argument_1(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type28::visit(input, depth, encoder)?;
    }
    Ok(())
}

/// Visits a C argument of `BittensorMetalNodeSubtensorCrowdloanCreateArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_27_0_argument_2(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type29::visit(input, depth, encoder)?;
    }
    Ok(())
}

/// Visits a C argument of `BittensorMetalNodeSubtensorCrowdloanCreateArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_27_0_argument_3(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.compact(u128::from(crate::extrinsic::call::read::<u32>(input)))?;
    }
    Ok(())
}

/// Visits a C argument of `BittensorMetalNodeSubtensorCrowdloanCreateArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_27_0_argument_4(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.indirect(
            input,
            crate::extrinsic::call::width(8, 16),
            depth,
            crate::extrinsic::call::type30::visit,
        )?;
    }
    Ok(())
}

/// Visits a C argument of `BittensorMetalNodeSubtensorCrowdloanCreateArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_27_0_argument_5(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type31::visit(input, depth, encoder)?;
    }
    Ok(())
}
