//! Checked C encoder for `BittensorMetalNodeSubtensorEthereumRuntimeRpcApiCallInput`.

use crate::extrinsic::call::standalone::{Argument, Standalone};
use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// The checked encoder for `BittensorMetalNodeSubtensorEthereumRuntimeRpcApiCallInput`.
pub(crate) const ENCODER: Standalone<0> = Standalone::new(
    crate::extrinsic::call::width(264, 296),
    8,
    [],
    &[
        Argument::new(0, visit_input_1084_field_0),
        Argument::new(20, visit_input_1084_field_1),
        Argument::new(40, visit_input_1084_field_2),
        Argument::new(crate::extrinsic::call::width(48, 56), visit_input_1084_field_3),
        Argument::new(crate::extrinsic::call::width(80, 88), visit_input_1084_field_4),
        Argument::new(crate::extrinsic::call::width(112, 120), visit_input_1084_field_5),
        Argument::new(crate::extrinsic::call::width(152, 160), visit_input_1084_field_6),
        Argument::new(crate::extrinsic::call::width(192, 200), visit_input_1084_field_7),
        Argument::new(crate::extrinsic::call::width(232, 240), visit_input_1084_field_8),
        Argument::new(crate::extrinsic::call::width(236, 248), visit_input_1084_field_9),
        Argument::new(crate::extrinsic::call::width(248, 272), visit_input_1084_field_10),
    ],
);

/// Visits a C argument of `BittensorMetalNodeSubtensorEthereumRuntimeRpcApiCallInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1084_field_0(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type17::visit(input, depth, encoder)?;
    }
    Ok(())
}

/// Visits a C argument of `BittensorMetalNodeSubtensorEthereumRuntimeRpcApiCallInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1084_field_1(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type17::visit(input, depth, encoder)?;
    }
    Ok(())
}

/// Visits a C argument of `BittensorMetalNodeSubtensorEthereumRuntimeRpcApiCallInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1084_field_2(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type18::visit(input, depth, encoder)?;
    }
    Ok(())
}

/// Visits a C argument of `BittensorMetalNodeSubtensorEthereumRuntimeRpcApiCallInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1084_field_3(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type19::visit(input, depth, encoder)?;
    }
    Ok(())
}

/// Visits a C argument of `BittensorMetalNodeSubtensorEthereumRuntimeRpcApiCallInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1084_field_4(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type19::visit(input, depth, encoder)?;
    }
    Ok(())
}

/// Visits a C argument of `BittensorMetalNodeSubtensorEthereumRuntimeRpcApiCallInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1084_field_5(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type20::visit(input, depth, encoder)?;
    }
    Ok(())
}

/// Visits a C argument of `BittensorMetalNodeSubtensorEthereumRuntimeRpcApiCallInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1084_field_6(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type20::visit(input, depth, encoder)?;
    }
    Ok(())
}

/// Visits a C argument of `BittensorMetalNodeSubtensorEthereumRuntimeRpcApiCallInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1084_field_7(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type20::visit(input, depth, encoder)?;
    }
    Ok(())
}

/// Visits a C argument of `BittensorMetalNodeSubtensorEthereumRuntimeRpcApiCallInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1084_field_8(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        encoder.boolean(input)?;
    }
    Ok(())
}

/// Visits a C argument of `BittensorMetalNodeSubtensorEthereumRuntimeRpcApiCallInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1084_field_9(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type39::visit(input, depth, encoder)?;
    }
    Ok(())
}

/// Visits a C argument of `BittensorMetalNodeSubtensorEthereumRuntimeRpcApiCallInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1084_field_10(
    input: *const u8,
    depth: Depth,
    encoder: &mut Encoder<'_>,
) -> Result<(), EncodeError> {
    let _ = (input, depth, &encoder);
    // SAFETY: the caller initializes the selected C field and lends its pointees.
    unsafe {
        crate::extrinsic::call::type40::visit(input, depth, encoder)?;
    }
    Ok(())
}
