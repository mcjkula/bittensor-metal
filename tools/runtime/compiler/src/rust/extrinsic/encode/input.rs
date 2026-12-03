//! Checked C operation inputs that require the recursive traversal.

use crate::rust::RenderError;
use crate::rust::dynamic::{self, Dynamic, InputKind, InputRoot};
use crate::rust::extrinsic::encode::{Encoder, standalone};

/// Visits the parameters of each checked runtime API and view input.
pub(crate) fn write(encoder: &mut Encoder<'_, '_>, dynamic: &Dynamic) -> Result<(), RenderError> {
    for operation in &dynamic.operations {
        let InputRoot::CheckedInput(index) = operation.root else { continue };
        let prefix = match &operation.kind {
            InputKind::RuntimeApi => &[][..],
            InputKind::ViewFunction(query) => query.as_slice(),
            InputKind::Call(_)
            | InputKind::Extension(_)
            | InputKind::Storage { prefix: _, hasher: _ } => return Err(RenderError::Malformed),
        };
        standalone::write_input(
            encoder,
            index,
            &dynamic::checked_input_name(index),
            &format!("input_{index}_field"),
            prefix,
        )?;
    }
    Ok(())
}
