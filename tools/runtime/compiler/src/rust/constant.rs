//! The Rust text of the constants: each value decoded at generation as a `const` of the
//! interface, and the C export that writes it.
use metadata::depth::Depth;

use crate::rust::decode::{optional, padding};
use crate::rust::import::{Reference, Root};
use crate::rust::layout::{self, Element, Layouts};
use crate::rust::literal::Literal;
use crate::rust::operation::{Constant, ConstantKind};
use crate::rust::source::{Package, Source};
use crate::rust::{self, RenderError, export, structure};

/// The digits from which a decimal literal is grouped.
const GROUPED_DIGITS: usize = 5;

/// The digits of one group of a decimal literal.
const GROUP_DIGITS: usize = 3;

/// Writes the interface module of `constant` into `package`.
pub fn write_interface(
    package: &mut Package,
    layouts: &Layouts,
    constant: &Constant,
) -> Result<(), RenderError> {
    let (element, literal, optional) = match &constant.value {
        ConstantKind::Unit => return Ok(()),
        ConstantKind::Scalar { scalar, literal } => {
            (Element::Scalar(*scalar), Some(literal), false)
        }
        ConstantKind::Layout { index, literal } => (Element::Layout(*index), Some(literal), false),
        ConstantKind::Optional { element, literal } => (element.clone(), literal.as_ref(), true),
    };
    let module = package.module(&constant.module)?;
    module.doc = format!("The constant `{}`.", constant.source);
    let _: bool = module.locals.insert(String::from("VALUE"));
    let writer = &mut module.items;
    writer.doc(
        "",
        "///",
        &format!("The value of the constant `{}`, decoded from the metadata.", constant.source),
    )?;
    writer.text("pub const VALUE: ")?;
    if optional {
        writer.text("Option<")?;
    }
    match element {
        Element::Scalar(scalar) => writer.text(layout::scalar_type(scalar))?,
        Element::Layout(index) => structure::write_name(writer, &constant.module, layouts, index)?,
    }
    if optional {
        writer.text(">")?;
    }
    writer.text(" = ")?;
    if let Some(literal) = literal {
        if optional {
            writer.text("Some(")?;
        }
        write_literal(writer, &constant.module, layouts, literal, Depth::ROOT)?;
        if optional {
            writer.text(")")?;
        }
    } else {
        writer.text("None")?;
    }
    writer.text(";\n")
}

/// Writes the C module of `constant` into `package`.
pub fn write_export(
    package: &mut Package,
    layouts: &Layouts,
    constant: &Constant,
) -> Result<(), RenderError> {
    match &constant.value {
        ConstantKind::Optional { element, literal: _ } => {
            optional::write_mirror(package, layouts, element)?;
        }
        ConstantKind::Layout { index, literal: _ } => {
            padding::write(package, layouts, *index)?;
        }
        ConstantKind::Unit | ConstantKind::Scalar { scalar: _, literal: _ } => {}
    }
    let module = package.module(&constant.module)?;
    module.doc = format!("The C export of the constant `{}`.", constant.source);
    let _: bool = module.locals.insert(constant.c_function.clone());
    let writer = &mut module.items;
    let function = &constant.c_function;
    let mut ty = Source::EMPTY;
    match &constant.value {
        ConstantKind::Unit => {
            let doc = format!(
                "Returns [`Status::Ok`]: the constant `{}` holds no byte.",
                constant.source
            );
            writer.doc("", "///", &doc)?;
            writer.line(format_args!(
                "#[unsafe(no_mangle)]\npub const extern \"C\" fn {function}() -> "
            ))?;
            writer.name(export::status())?;
            writer.text(" {\n    ")?;
            writer.name(Reference::new(Root::Local, &["status", "from_result"]))?;
            return writer.text("(Ok(()))\n}\n");
        }
        ConstantKind::Scalar { scalar, literal: _ } => ty.text(layout::scalar_type(*scalar))?,
        ConstantKind::Layout { index, literal: _ } => {
            padding::write_name(&mut ty, &constant.module, layouts, *index)?;
        }
        ConstantKind::Optional { element, literal: _ } => {
            ty.name(optional::mirror(layouts, element)?)?
        }
    }
    let doc = format!(
        "Writes the constant `{}` to `output_value`.\n\n# Safety\n\n`output_value`, when not null, is valid for a write of one value.",
        constant.source
    );
    writer.doc("", "///", &doc)?;
    writer.line(format_args!(
        "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {function}(output_value: "
    ))?;
    export::write_pointer(writer, &ty)?;
    writer.text(") -> ")?;
    writer.name(export::status())?;
    writer.text(" {\n")?;
    export::write_safety(writer, &[" the caller guarantees the output pointer."])?;
    writer.text("    ")?;
    writer.name(Reference::new(Root::Local, &["status", "from_result"]))?;
    writer.text("(unsafe { write_value(output_value) })\n}\n\n")?;
    write_export_value(writer, layouts, constant, &ty)
}

/// Writes the private admission and value-publication helper of a constant export.
fn write_export_value(
    writer: &mut Source,
    layouts: &Layouts,
    constant: &Constant,
    ty: &Source,
) -> Result<(), RenderError> {
    writer.doc(
        "",
        "///",
        "Admits `output_value` and writes the decoded constant.\n\n# Safety\n\n`output_value`, when not null, is valid for a write of one value.",
    )?;
    writer.text("unsafe fn write_value(output_value: ")?;
    export::write_pointer(writer, ty)?;
    writer.text(") -> Result<(), ")?;
    writer.name(export::status())?;
    writer.text("> {\n")?;
    let write = if matches!(
        constant.value,
        ConstantKind::Layout { index: _, literal: _ }
            | ConstantKind::Optional { element: _, literal: _ }
    ) {
        export::write_aligned_admission(writer, "output_value")?;
        "write"
    } else {
        export::write_admission(writer, "output_value")?;
        "write_unaligned"
    };
    export::write_safety(
        writer,
        &[" the pointer is admitted, and the caller guarantees the write."],
    )?;
    writer.line(format_args!("    unsafe {{ output_value.{write}("))?;
    let mut value = constant.module.clone();
    value.push(String::from("VALUE"));
    match &constant.value {
        ConstantKind::Optional { element, literal: _ } => {
            writer.name(optional::mirror(layouts, element)?)?;
            writer.text("::from(")?;
            writer.name(Reference { root: Root::Interface, path: value })?;
            writer.text(")")?;
        }
        ConstantKind::Layout { index, literal: _ } if padding::needed(layouts, *index)? => {
            padding::write_name(writer, &constant.module, layouts, *index)?;
            writer.text("::from(")?;
            writer.name(Reference { root: Root::Interface, path: value })?;
            writer.text(")")?;
        }
        ConstantKind::Unit
        | ConstantKind::Scalar { scalar: _, literal: _ }
        | ConstantKind::Layout { index: _, literal: _ } => {
            writer.name(Reference { root: Root::Interface, path: value })?;
        }
    }
    writer.text(") };\n    Ok(())\n}\n")
}

/// Writes `literal`, a value of a layout field or a constant `depth` below the constant's, as
/// Rust.
fn write_literal(
    writer: &mut Source,
    current: &[String],
    layouts: &Layouts,
    literal: &Literal,
    depth: Depth,
) -> Result<(), RenderError> {
    match literal {
        Literal::Unsigned(value) => writer.text(&grouped(&format!("{value}"))),
        Literal::Signed(value) => match value.checked_abs() {
            Some(magnitude) if *value < 0 => {
                writer.text(&format!("-{}", grouped(&format!("{magnitude}"))))
            }
            Some(_) | None => writer.text(&grouped(&format!("{value}"))),
        },
        Literal::Bytes(bytes) => {
            let items: Vec<String> = bytes.iter().map(|byte| format!("0x{byte:02X}")).collect();
            writer.line(format_args!("[{}]", items.join(", ")))
        }
        Literal::Array(values) => {
            writer.text("[")?;
            for (index, value) in values.iter().enumerate() {
                if index > 0 {
                    writer.text(", ")?;
                }
                write_literal(writer, current, layouts, value, depth)?;
            }
            writer.text("]")
        }
        Literal::Layout { index, fields } => {
            let layout = layouts.get(*index)?;
            structure::write_name(writer, current, layouts, *index)?;
            writer.text(" { ")?;
            let below = depth.descend().map_err(rust::too_deep)?;
            // reason: a decoded layout holds one value per field, in order.
            for (position, (field, value)) in layout.fields.iter().zip(fields).enumerate() {
                if position > 0 {
                    writer.text(", ")?;
                }
                writer.line(format_args!("{}: ", field.name))?;
                write_literal(writer, current, layouts, value, below)?;
            }
            writer.text(" }")
        }
    }
}

/// Returns the decimal `digits`, grouped in threes by `_` when they are many.
pub(crate) fn grouped(digits: &str) -> String {
    if digits.len() < GROUPED_DIGITS {
        return String::from(digits);
    }
    let mut writer = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && digits.len().saturating_sub(index).is_multiple_of(GROUP_DIGITS) {
            writer.push('_');
        }
        writer.push(digit);
    }
    writer
}
