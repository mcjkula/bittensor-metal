//! The C admission and status conversion of generated decoders.

use crate::rust::decode::value::OutputKind;
use crate::rust::source::Package;
use crate::rust::{Interface, RenderError, export, sequence};

mod text;

/// The module of the shared C decoding routines.
pub const DECODE: &str = "decode";

/// Writes the shared parts of the C decoders.
pub fn write(package: &mut Package, interface: &Interface) -> Result<(), RenderError> {
    let storage = &interface.fixed_outputs;
    let views = interface.sequence_outputs.is_some();
    let module = package.module(&[String::from(DECODE)])?;
    module.doc = String::from("Admission and statuses of decoded outputs.");
    let scalars = storage.iter().any(|output| matches!(output.kind(), OutputKind::Scalar(_)));
    let tagged = !interface.fieldless_outputs.is_empty()
        || !interface.events.is_empty()
        || !interface.nested_results.is_empty();
    let records = interface.compact_records.needs_decode() || interface.owned_records.len() != 0;
    let layouts = records
        || tagged
        || storage.iter().any(|output| {
            matches!(
                output.kind(),
                OutputKind::Layout(_) | OutputKind::Optional(_) | OutputKind::OptionalUnit
            )
        });
    let units = storage.iter().any(|output| *output.kind() == OutputKind::Unit);
    let fixed_output = scalars || layouts;
    if fixed_output || views {
        module.items.text("use core::ptr::NonNull;\n\nuse c::range::{self, Extent};\n")?;
    }
    if scalars || layouts {
        module.items.text("use c::slice::{self, Slice};\n")?;
    } else if units || views {
        module.items.text("use c::slice::Slice;\n")?;
    }
    module.items.text("use c::status::Status;\n")?;
    if units {
        module.items.text("use runtime_interface::fixed::{DecodeError, DecodedUnit};\n")?;
    } else if scalars || layouts {
        module.items.text("use runtime_interface::fixed::DecodeError;\n")?;
    }
    if views {
        module.items.text("use runtime_interface::sequence::output::SequenceError;\n")?;
    }
    module.items.text("\n")?;
    if fixed_output || units {
        module.items.text(text::STATUS)?;
    }
    if views {
        let typed = interface
            .sequence_outputs
            .as_ref()
            .is_some_and(sequence::output::Outputs::has_item_error);
        let item = if typed { "\n        | SequenceError::Item(_)" } else { "" };
        module.items.text(&text::SEQUENCE_STATUS.replace("ITEM_FAILURE", item))?;
    }
    if scalars || layouts || views {
        module.items.text(&text::OUTPUT.replace("SOUNDNESS:", export::SAFETY_TAG))?;
    }
    if scalars || layouts {
        module.items.text(&text::FIXED.replace("SOUNDNESS:", export::SAFETY_TAG))?;
    }
    if scalars {
        module.items.text(&text::SCALAR.replace("SOUNDNESS:", export::SAFETY_TAG))?;
    }
    if layouts {
        module.items.text(&text::LAYOUT.replace("SOUNDNESS:", export::SAFETY_TAG))?;
    }
    if units {
        module.items.text(&text::UNIT.replace("SOUNDNESS:", export::SAFETY_TAG))?;
    }
    Ok(())
}
