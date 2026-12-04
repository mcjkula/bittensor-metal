//! Checked C encoder for `BittensorMetalNodeSubtensorSudoSudoArguments`.

use crate::extrinsic::call::standalone::{Argument, Standalone};
use crate::extrinsic::call::{Depth, EncodeError, Encoder};

/// The checked encoder for `BittensorMetalNodeSubtensorSudoSudoArguments`.
pub(crate) const ENCODER: Standalone<2> = Standalone::new(
    crate::extrinsic::call::width(4, 8),
    crate::extrinsic::call::width(4, 8),
    [12, 0],
    &[Argument::new(0, visit_call_12_0_argument_0)],
);

/// Visits a C argument of `BittensorMetalNodeSubtensorSudoSudoArguments`.
///
/// # Safety
///
/// The caller initializes the C argument and lends all referenced objects.
unsafe fn visit_call_12_0_argument_0(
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
