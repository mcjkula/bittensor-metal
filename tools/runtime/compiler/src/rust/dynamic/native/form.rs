//! Measurement and writing of the SCALE fields of native inputs.

use metadata::depth::Depth;

use crate::header::layout::Scalar;
use crate::rust::dynamic::native::{self, Statement};
use crate::rust::dynamic::{Dynamic, Encoding, Form};
use crate::rust::import::{Reference, Root};
use crate::rust::layout::{self, Element, Layouts};
use crate::rust::source::Source;
use crate::rust::{self, RenderError, structure};

/// Writes the statements that add the encoded bytes of the member that encodes as `encoding`
/// at `at` to `size`.
pub(crate) fn measure_member(
    writer: &mut Source,
    layouts: &Layouts,
    current: &[String],
    encoding: &Encoding,
    at: &Statement,
) -> Result<(), RenderError> {
    let form = match encoding {
        Encoding::Value(form) => return measure(writer, layouts, current, form, at, Depth::ROOT),
        Encoding::Optional(form) => form,
    };
    let indent = at.indent();
    let expression = &at.expression;
    let value = at.variable("value");
    let bound = if native::form_measure_reads(form) { value.as_str() } else { "_" };
    writer.line(format_args!("{indent}match {expression} {{\n{indent}    None => size = "))?;
    native::helper(writer, "add")?;
    writer.line(format_args!(
        "(size, 1)?,\n{indent}    Some({bound}) => {{\n{indent}        size = "
    ))?;
    native::helper(writer, "add")?;
    writer.text("(size, 1)?;\n")?;
    let arm = at.inner(String::new()).inner(value);
    measure(writer, layouts, current, form, &arm, Depth::ROOT)?;
    writer.line(format_args!("{indent}    }}\n{indent}}}\n"))
}

/// Writes the statements that add the encoded bytes of `encoding` at `at` to `size`.
fn measure(
    writer: &mut Source,
    layouts: &Layouts,
    current: &[String],
    encoding: &Form,
    at: &Statement,
    depth: Depth,
) -> Result<(), RenderError> {
    let inner_depth = depth.descend().map_err(rust::too_deep)?;
    let indent = at.indent();
    let expression = &at.expression;
    check(writer, encoding, at)?;
    writer.line(format_args!("{indent}size = "))?;
    native::helper(writer, "add")?;
    writer.text("(size, ")?;
    match encoding {
        Form::Fixed(element) => fixed_bytes(writer, layouts, current, element)?,
        Form::Array { element, len } => {
            native::helper(writer, "array_len")?;
            writer.line(format_args!("({len}, "))?;
            fixed_bytes(writer, layouts, current, element)?;
            writer.text(")?")?;
        }
        Form::Compact { element, access } => {
            native::helper(writer, "compact_len")?;
            writer.line(format_args!("(u128::from({}))", integer(element, expression, access)))?;
        }
        Form::Utf8 => {
            native::helper(writer, "elements_len")?;
            writer.line(format_args!("({expression}.len(), 1)?"))?;
        }
        Form::Elements(inner) => match &**inner {
            Form::Fixed(element) if native::checked(element).is_none() => {
                native::helper(writer, "elements_len")?;
                writer.line(format_args!("({expression}.len(), "))?;
                fixed_bytes(writer, layouts, current, element)?;
                writer.text(")?")?;
            }
            Form::Fixed(_)
            | Form::Array { element: _, len: _ }
            | Form::Compact { element: _, access: _ }
            | Form::Utf8
            | Form::Elements(_)
            | Form::Items(_)
            | Form::Composite(_)
            | Form::Era => {
                native::helper(writer, "prefix_len")?;
                writer.line(format_args!("({expression}.len())?)?;\n"))?;
                let item = at.variable("value");
                writer.line(format_args!("{indent}for {item} in {expression} {{\n"))?;
                measure(
                    writer,
                    layouts,
                    current,
                    inner,
                    &at.inner(format!("*{item}")),
                    inner_depth,
                )?;
                return writer.line(format_args!("{indent}}}\n"));
            }
        },
        Form::Items(inner) => {
            native::helper(writer, "prefix_len")?;
            writer.line(format_args!("({expression}.count())?)?;\n"))?;
            let index = at.variable("index");
            let item = at.variable("item");
            writer.line(format_args!("{indent}for {index} in 0..{expression}.count() {{\n{indent}    let {item} = {expression}.item({index}, lent)?;\n"))?;
            measure(writer, layouts, current, inner, &at.inner(item), inner_depth)?;
            return writer.line(format_args!("{indent}}}\n"));
        }
        Form::Era => writer.line(format_args!("{expression}.to_wire().1"))?,
        Form::Composite(_) => {
            writer.line(format_args!("{expression}.encoded_len(lent)?"))?;
        }
    }
    writer.text(")?;\n")
}

/// Reports whether `encoding` contains any `bool` or `char` scalar requiring validation before
/// writing directly without first measuring `encoded_len`.
pub(crate) fn needs_check(
    dynamic: &Dynamic,
    encoding: &Encoding,
    depth: Depth,
) -> Result<bool, RenderError> {
    item_needs_check(dynamic, encoding.form(), depth)
}

/// Reports whether `form` contains a checked scalar directly or nested in a composite/sequence.
fn item_needs_check(dynamic: &Dynamic, form: &Form, depth: Depth) -> Result<bool, RenderError> {
    let inner_depth = depth.descend().map_err(rust::too_deep)?;
    match form {
        Form::Fixed(element) | Form::Array { element, len: _ } => {
            Ok(native::checked(element).is_some())
        }
        Form::Elements(inner) | Form::Items(inner) => item_needs_check(dynamic, inner, inner_depth),
        Form::Composite(index) => {
            let composite = dynamic.composite(*index)?;
            for member in composite.all_members() {
                if item_needs_check(dynamic, member.encoding.form(), inner_depth)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        Form::Utf8 | Form::Compact { element: _, access: _ } | Form::Era => Ok(false),
    }
}

/// Writes pre-write validation statements for an extension member that contains checked scalars.
pub(crate) fn check_member(
    writer: &mut Source,
    dynamic: &Dynamic,
    encoding: &Encoding,
    at: &Statement,
) -> Result<(), RenderError> {
    let form = match encoding {
        Encoding::Value(form) => return check_item(writer, dynamic, form, at, Depth::ROOT),
        Encoding::Optional(form) => form,
    };
    let indent = at.indent();
    let expression = &at.expression;
    let value = at.variable("value");
    writer.line(format_args!("{indent}if let Some({value}) = {expression} {{\n"))?;
    let arm = at.inner(value);
    check_item(writer, dynamic, form, &arm, Depth::ROOT)?;
    writer.line(format_args!("{indent}}}\n"))
}

/// Writes pre-write validation statements for `form` at `at`.
fn check_item(
    writer: &mut Source,
    dynamic: &Dynamic,
    form: &Form,
    at: &Statement,
    depth: Depth,
) -> Result<(), RenderError> {
    let inner_depth = depth.descend().map_err(rust::too_deep)?;
    let indent = at.indent();
    let expression = &at.expression;
    match form {
        Form::Fixed(_) | Form::Array { element: _, len: _ } => check(writer, form, at),
        Form::Elements(inner) => {
            let item = at.variable("value");
            writer.line(format_args!("{indent}for {item} in {expression} {{\n"))?;
            check_item(writer, dynamic, inner, &at.inner(format!("*{item}")), inner_depth)?;
            writer.line(format_args!("{indent}}}\n"))
        }
        Form::Items(inner) => {
            let index = at.variable("index");
            let item = at.variable("item");
            writer.line(format_args!(
                "{indent}for {index} in 0..{expression}.count() {{\n{indent}    let {item} = {expression}.item({index}, &mut "
            ))?;
            writer.name(native::input(Root::Local, "Exclusive"))?;
            writer.text(")?;\n")?;
            check_item(writer, dynamic, inner, &at.inner(item), inner_depth)?;
            writer.line(format_args!("{indent}}}\n"))
        }
        Form::Composite(index) => {
            let _ = dynamic.composite(*index)?;
            writer.line(format_args!("{indent}let _: usize = {expression}.encoded_len(&mut "))?;
            writer.name(native::input(Root::Local, "Exclusive"))?;
            writer.text(")?;\n")
        }
        Form::Utf8 | Form::Compact { element: _, access: _ } | Form::Era => Ok(()),
    }
}

/// Writes the statements that check the `bool` or `char` values `encoding` at `at` holds.
fn check(writer: &mut Source, encoding: &Form, at: &Statement) -> Result<(), RenderError> {
    let indent = at.indent();
    let expression = &at.expression;
    match encoding {
        Form::Fixed(element) => {
            let Some((function, ty)) = native::checked(element) else { return Ok(()) };
            writer.line(format_args!("{indent}let _: {ty} = "))?;
            native::helper(writer, function)?;
            writer.line(format_args!("({expression})?;\n"))
        }
        Form::Array { element, len: _ } => {
            let Some((function, ty)) = native::checked(element) else { return Ok(()) };
            let item = at.variable("value");
            writer.line(format_args!(
                "{indent}for {item} in &{expression} {{\n{indent}    let _: {ty} = "
            ))?;
            native::helper(writer, function)?;
            writer.line(format_args!("(*{item})?;\n{indent}}}\n"))
        }
        Form::Utf8
        | Form::Compact { element: _, access: _ }
        | Form::Elements(_)
        | Form::Items(_)
        | Form::Composite(_)
        | Form::Era => Ok(()),
    }
}

/// Writes the bytes one fixed element encodes to.
fn fixed_bytes(
    writer: &mut Source,
    layouts: &Layouts,
    current: &[String],
    element: &Element,
) -> Result<(), RenderError> {
    match *element {
        Element::Scalar(scalar) => writer.line(format_args!("{}", layout::scalar_bytes(scalar))),
        Element::Layout(index) => {
            structure::write_name(writer, current, layouts, index)?;
            writer.text("::ENCODED_BYTES")
        }
    }
}

/// Returns the expression of the integer a compact of `element` encodes.
fn integer(element: &Element, expression: &str, access: &str) -> String {
    match element {
        Element::Scalar(_) => String::from(expression),
        Element::Layout(_) => format!("{}{access}", expression.trim_start_matches('*')),
    }
}

/// Writes the statements that write `encoding` at `at` to `rest`.
fn write_encoding(
    writer: &mut Source,
    encoding: &Form,
    at: &Statement,
    depth: Depth,
) -> Result<(), RenderError> {
    let inner_depth = depth.descend().map_err(rust::too_deep)?;
    let indent = at.indent();
    let expression = &at.expression;
    let assign = format!("{indent}rest = ");
    match encoding {
        Form::Fixed(Element::Scalar(_)) => {
            writer.text(&assign)?;
            native::helper(writer, "write_scalar")?;
            writer.line(format_args!("({expression}, rest)?;\n"))
        }
        Form::Fixed(Element::Layout(_)) => {
            writer.text(&assign)?;
            writer.line(format_args!(
                "{}.encode_into(rest).map_err(",
                expression.trim_start_matches('*')
            ))?;
            native::helper(writer, "short")?;
            writer.text(")?;\n")
        }
        Form::Array { element, len: _ } => write_array(writer, element, at, inner_depth),
        Form::Compact { element, access } => {
            writer.text(&assign)?;
            native::helper(writer, "write_compact")?;
            writer.line(format_args!(
                "(u128::from({}), rest)?;\n",
                integer(element, expression, access)
            ))
        }
        Form::Utf8 => {
            write_byte_sequence(writer, &assign, expression, &format!("{expression}.as_bytes()"))
        }
        Form::Elements(inner) if **inner == Form::Fixed(Element::Scalar(Scalar::U8)) => {
            write_byte_sequence(writer, &assign, expression, expression)
        }
        Form::Elements(inner) => {
            writer.text(&assign)?;
            native::helper(writer, "write_prefix")?;
            writer.line(format_args!("({expression}.len(), rest)?;\n"))?;
            let item = at.variable("value");
            writer.line(format_args!("{indent}for {item} in {expression} {{\n"))?;
            write_encoding(writer, inner, &at.inner(format!("*{item}")), inner_depth)?;
            writer.line(format_args!("{indent}}}\n"))
        }
        Form::Items(inner) => {
            writer.text(&assign)?;
            native::helper(writer, "write_prefix")?;
            writer.line(format_args!("({expression}.count(), rest)?;\n"))?;
            let index = at.variable("index");
            let item = at.variable("item");
            writer.line(format_args!("{indent}for {index} in 0..{expression}.count() {{\n{indent}    let {item} = {expression}.item({index}, &mut "))?;
            writer.name(native::input(Root::Local, "Exclusive"))?;
            writer.text(")?;\n")?;
            write_encoding(writer, inner, &at.inner(item), inner_depth)?;
            writer.line(format_args!("{indent}}}\n"))
        }
        Form::Era => {
            writer.text(&assign)?;
            writer.name(Reference::new(Root::Local, &["extensions", "write_era"]))?;
            writer.line(format_args!("({expression}, rest)?;\n"))
        }
        Form::Composite(_) => {
            writer.text(&assign)?;
            writer.line(format_args!("{expression}.write(rest)?;\n"))
        }
    }
}

/// Writes the length and the bytes of a byte sequence.
fn write_byte_sequence(
    writer: &mut Source,
    assign: &str,
    value: &str,
    bytes: &str,
) -> Result<(), RenderError> {
    writer.text(assign)?;
    native::helper(writer, "write_prefix")?;
    writer.line(format_args!("({value}.len(), rest)?;\n"))?;
    writer.text(assign)?;
    native::helper(writer, "write_bytes")?;
    writer.line(format_args!("({bytes}, rest)?;\n"))
}

/// Writes the statements that write the member that encodes as `encoding` at `at` to `rest`.
pub(crate) fn write_member(
    writer: &mut Source,
    encoding: &Encoding,
    at: &Statement,
) -> Result<(), RenderError> {
    let inner = match encoding {
        Encoding::Value(form) => return write_encoding(writer, form, at, Depth::ROOT),
        Encoding::Optional(form) => form,
    };
    let indent = at.indent();
    let expression = &at.expression;
    let value = at.variable("value");
    writer.line(format_args!("{indent}match {expression} {{\n{indent}    None => rest = "))?;
    native::helper(writer, "write_bytes")?;
    writer.line(format_args!(
        "(&[0], rest)?,\n{indent}    Some({value}) => {{\n{indent}        rest = "
    ))?;
    native::helper(writer, "write_bytes")?;
    writer.text("(&[1], rest)?;\n")?;
    let arm = at.inner(String::new()).inner(value);
    write_encoding(writer, inner, &arm, Depth::ROOT)?;
    writer.line(format_args!("{indent}    }}\n{indent}}}\n"))
}

/// Writes the statements that write the array of `element` at `at` to `rest`.
fn write_array(
    writer: &mut Source,
    element: &Element,
    at: &Statement,
    depth: Depth,
) -> Result<(), RenderError> {
    let indent = at.indent();
    let expression = at.expression.trim_start_matches('*');
    if *element == Element::Scalar(Scalar::U8) {
        writer.line(format_args!("{indent}rest = "))?;
        native::helper(writer, "write_bytes")?;
        return writer.line(format_args!("(&{expression}, rest)?;\n"));
    }
    let item = at.variable("value");
    writer.line(format_args!("{indent}for {item} in &{expression} {{\n"))?;
    let fixed = Form::Fixed(element.clone());
    write_encoding(writer, &fixed, &at.inner(format!("*{item}")), depth)?;
    writer.line(format_args!("{indent}}}\n"))
}
