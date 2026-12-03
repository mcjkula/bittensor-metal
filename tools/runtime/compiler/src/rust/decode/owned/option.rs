//! Publication of an option of an owned composite.

use crate::rust::RenderError;
use crate::rust::decode::owned::Record;
use crate::rust::import::Root;
use crate::rust::naming::ItemPath;
use crate::rust::source::{Package, Source};

/// An owned composite with the frozen C tag-and-union layout of its option.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OptionalRecord {
    pub record: Record,
    pub foreign: ItemPath,
    pub c_name: String,
}

const _: () = assert!(size_of::<OptionalRecord>() == 232, "the C option and its record");

/// Writes the option after the payload's named declaration.
pub(crate) fn write_mirror(
    package: &mut Package,
    option: &OptionalRecord,
) -> Result<(), RenderError> {
    let module = package.module(&option.foreign.module)?;
    module.doc = format!("The C layout `{}`.", option.c_name);
    let name = &option.foreign.name;
    if !module.locals.insert(name.clone()) || !module.locals.insert(String::from("Payload")) {
        return Ok(());
    }
    let writer = &mut module.items;
    let mirror = option.record.foreign.reference(Root::Local);
    let bytes = option.record.size;
    writer.text("/// The C union storage for the present or absent record.\n#[repr(C)]\npub union Payload {\n    /// The initialized record for the present tag.\n    some: ")?;
    writer.name(mirror)?;
    writer.line(format_args!(",\n    /// The zeroed payload storage for the absent tag.\n    none: [u8; {bytes}],\n}}\n\n"))?;
    let align = option.record.align;
    writer.line(format_args!("const _: () = assert!(size_of::<Payload>() == {bytes} && align_of::<Payload>() == {align}, \"the frozen union bytes\");\n\n"))?;
    let size = bytes.checked_add(align).ok_or(RenderError::SizeOverflow)?;
    let padding = align.checked_sub(1).ok_or(RenderError::Malformed)?;
    writer.doc("", "///", &format!("The frozen C carrier `{}`.", option.c_name))?;
    writer.line(format_args!(
        "#[repr(C)]\npub struct {name} {{\n    /// The SCALE option tag.\n    pub kind: u8,\n"
    ))?;
    if padding != 0 {
        writer.line(format_args!(
            "    /// The initialized bytes before the C union.\n    pub padding: [u8; {padding}],\n"
        ))?;
    }
    writer.text("    /// The payload of the active tag.\n    pub value: Payload,\n}\n\n")?;
    writer.line(format_args!("const _: () = assert!(size_of::<{name}>() == {size} && align_of::<{name}>() == {align} && core::mem::offset_of!({name}, value) == {align}, \"the tag and aligned aggregate\");\n\n"))?;
    write_conversion(writer, option, padding)
}

/// Constructs the active payload or its zeroed storage before publication.
fn write_conversion(
    writer: &mut Source,
    option: &OptionalRecord,
    padding: u32,
) -> Result<(), RenderError> {
    let native = option.record.path.reference(Root::Interface);
    let name = &option.foreign.name;
    let bytes = option.record.size;
    writer.text("impl From<Option<")?;
    writer.name(native.clone())?;
    writer.line(format_args!(">> for {name} {{\n    fn from(value: Option<"))?;
    writer.name(native)?;
    writer.text(">) -> Self {\n        let (kind, value) = match value {\n            Some(record) => (1, Payload { some: ")?;
    writer.name(option.record.foreign.reference(Root::Local))?;
    writer.line(format_args!("::from(record) }}),\n            None => (0, Payload {{ none: [0; {bytes}] }}),\n        }};\n        Self {{ kind, "))?;
    if padding != 0 {
        writer.line(format_args!("padding: [0; {padding}], "))?;
    }
    writer.text("value }\n    }\n}\n")
}
