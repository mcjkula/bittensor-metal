//! Checked C encoder for `BittensorMetalNodeSubtensorEthereumRuntimeRpcApiCreateInput`.

use crate::extrinsic::call::standalone::{Argument, Standalone};
use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// The checked encoder for `BittensorMetalNodeSubtensorEthereumRuntimeRpcApiCreateInput`.
pub(crate) const ENCODER: Standalone<0> = Standalone::new(
    crate::extrinsic::call::width(248, 280),
    8,
    [],
    &[
        Argument::new(0, visit_input_1085_field_0),
        Argument::new(crate::extrinsic::call::width(20, 24), visit_input_1085_field_1),
        Argument::new(crate::extrinsic::call::width(32, 40), visit_input_1085_field_2),
        Argument::new(crate::extrinsic::call::width(64, 72), visit_input_1085_field_3),
        Argument::new(crate::extrinsic::call::width(96, 104), visit_input_1085_field_4),
        Argument::new(crate::extrinsic::call::width(136, 144), visit_input_1085_field_5),
        Argument::new(crate::extrinsic::call::width(176, 184), visit_input_1085_field_6),
        Argument::new(crate::extrinsic::call::width(216, 224), visit_input_1085_field_7),
        Argument::new(crate::extrinsic::call::width(220, 232), visit_input_1085_field_8),
        Argument::new(crate::extrinsic::call::width(232, 256), visit_input_1085_field_9),
    ],
);

/// Visits a C argument of `BittensorMetalNodeSubtensorEthereumRuntimeRpcApiCreateInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1085_field_0(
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

/// Visits a C argument of `BittensorMetalNodeSubtensorEthereumRuntimeRpcApiCreateInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1085_field_1(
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

/// Visits a C argument of `BittensorMetalNodeSubtensorEthereumRuntimeRpcApiCreateInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1085_field_2(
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

/// Visits a C argument of `BittensorMetalNodeSubtensorEthereumRuntimeRpcApiCreateInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1085_field_3(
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

/// Visits a C argument of `BittensorMetalNodeSubtensorEthereumRuntimeRpcApiCreateInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1085_field_4(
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

/// Visits a C argument of `BittensorMetalNodeSubtensorEthereumRuntimeRpcApiCreateInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1085_field_5(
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

/// Visits a C argument of `BittensorMetalNodeSubtensorEthereumRuntimeRpcApiCreateInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1085_field_6(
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

/// Visits a C argument of `BittensorMetalNodeSubtensorEthereumRuntimeRpcApiCreateInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1085_field_7(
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

/// Visits a C argument of `BittensorMetalNodeSubtensorEthereumRuntimeRpcApiCreateInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1085_field_8(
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

/// Visits a C argument of `BittensorMetalNodeSubtensorEthereumRuntimeRpcApiCreateInput`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_input_1085_field_9(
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
