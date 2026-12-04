//! Checked C encoder for `BittensorMetalNodeSubtensorSchedulerScheduleNamedAfterArguments`.

use crate::extrinsic::call::standalone::{Argument, Standalone};
use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// The checked encoder for `BittensorMetalNodeSubtensorSchedulerScheduleNamedAfterArguments`.
pub(crate) const ENCODER: Standalone<2> = Standalone::new(
    crate::extrinsic::call::width(56, 64),
    crate::extrinsic::call::width(4, 8),
    [15, 5],
    &[
        Argument::new(0, visit_call_15_5_argument_0),
        Argument::new(32, visit_call_15_5_argument_1),
        Argument::new(36, visit_call_15_5_argument_2),
        Argument::new(48, visit_call_15_5_argument_3),
        Argument::new(crate::extrinsic::call::width(52, 56), visit_call_15_5_argument_4),
    ],
);

/// Visits a C argument of `BittensorMetalNodeSubtensorSchedulerScheduleNamedAfterArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_15_5_argument_0(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    let _: Depth = depth.enter(1)?;
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.raw_bytes(input, 32)?;
    }
    Ok(())
}

/// Visits a C argument of `BittensorMetalNodeSubtensorSchedulerScheduleNamedAfterArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_15_5_argument_1(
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

/// Visits a C argument of `BittensorMetalNodeSubtensorSchedulerScheduleNamedAfterArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_15_5_argument_2(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type9::visit(input, depth, encoder)?;
    }
    Ok(())
}

/// Visits a C argument of `BittensorMetalNodeSubtensorSchedulerScheduleNamedAfterArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_15_5_argument_3(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.scalar::<u8>(input)?;
    }
    Ok(())
}

/// Visits a C argument of `BittensorMetalNodeSubtensorSchedulerScheduleNamedAfterArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_15_5_argument_4(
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
