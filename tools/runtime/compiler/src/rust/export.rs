//! The pieces every generated C export shares: its pointer parameters, their admission
//! through the `c` crate, and the status it returns.
use crate::rust::RenderError;
use crate::rust::import::{Reference, Root};
use crate::rust::source::Source;

/// The tag of a comment that says why an `unsafe` block is sound, kept out of this crate's own
/// comments.
pub const SAFETY_TAG: &str = "SAFETY:";

/// Returns the reference to the status every export returns.
pub fn status() -> Reference {
    Reference::new(Root::CInterface, &["status", "Status"])
}

/// Returns `reference`, an item of the interface, as the C package names it.
pub fn interface(reference: Reference) -> Reference {
    Reference { root: Root::Interface, path: reference.path }
}

/// Writes the type of a pointer parameter to one `ty`, which may be null.
pub fn write_pointer(writer: &mut Source, ty: &Source) -> Result<(), RenderError> {
    writer.text("Option<")?;
    writer.name(Reference::new(Root::Core, &["ptr", "NonNull"]))?;
    writer.text("<")?;
    writer.append(ty)?;
    writer.text(">>")
}

/// Writes the admission of the pointer parameter `binding` at any alignment, returning
/// `Err(Status::...)` on failure and rebinding it to the admitted pointer.
pub fn write_admission(writer: &mut Source, binding: &str) -> Result<(), RenderError> {
    writer.line(format_args!("    let {binding} = "))?;
    writer.name(Reference::new(Root::CInterface, &["slice"]))?;
    writer.line(format_args!("::unaligned({binding}).map_err("))?;
    writer.name(status())?;
    writer.text("::pointer)?;\n")
}

/// Writes admission of a naturally aligned C aggregate, returning `Err(Status::InvalidArgument)`.
pub fn write_aligned_admission(writer: &mut Source, binding: &str) -> Result<(), RenderError> {
    writer.line(format_args!("    let Ok({binding}) = "))?;
    writer.name(Reference::new(Root::CInterface, &["slice"]))?;
    writer.line(format_args!("::aligned({binding}) else {{ return Err("))?;
    writer.name(status())?;
    writer.text("::InvalidArgument) };\n")
}

/// Writes the comment that says why the `unsafe` block after it is sound, one line per entry
/// of `lines`.
pub fn write_safety(writer: &mut Source, lines: &[&str]) -> Result<(), RenderError> {
    let mut tag = SAFETY_TAG;
    for line in lines {
        writer.line(format_args!("    // {tag}{line}\n"))?;
        tag = "";
    }
    Ok(())
}
