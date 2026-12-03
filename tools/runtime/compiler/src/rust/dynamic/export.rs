//! The Rust text of the C side of the inputs of dynamic size.
//!
//! The C package's `input` module, the `#[repr(C)]` twin of each struct of a header input with
//! its conversion to the native input, and the export of each call.
use metadata::depth::Depth;

use crate::growth;
use crate::rust::dynamic::native::{self, Site};
use crate::rust::dynamic::{
    self, Composite, Dynamic, Encoding, Form, InputKind, InputOperation, InputRoot, Member, Variant,
};
use crate::rust::import::{Reference, Root};
use crate::rust::layout::{Element, Layouts};
use crate::rust::source::{Package, Source};
use crate::rust::{self, RenderError, export, extension};

mod text;

/// One assertion of a twin's layout: the value it expects and what it says.
struct Assertion {
    /// The expected value.
    expected: String,
    /// What it says after the C name.
    message: String,
}

/// Where a conversion reads a member of a twin.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Read {
    /// The member itself, at this place expression.
    Place(String),
    /// A reference to the member, held by this binding.
    Reference(String),
}

/// Writes the C package's `input` module, the twin of every composite of `dynamic` and the
/// export of every operation into `package`.
pub fn write(
    package: &mut Package,
    dynamic: &Dynamic,
    layouts: &Layouts,
) -> Result<(), RenderError> {
    if dynamic.operations.is_empty() {
        return Ok(());
    }
    let support = package.module(&[String::from(native::INPUT)])?;
    support.doc = String::from(
        "The inputs of dynamic size the C caller lends: their sequences, their conversion to the native inputs, and the encoding that admits them.",
    );
    support.items.text(&text::C_INPUT.replace("SOUNDNESS:", export::SAFETY_TAG))?;
    let mut operations = dynamic
        .operations
        .iter()
        .filter(|operation| matches!(operation.root, InputRoot::Composite(_)))
        .peekable();
    for (index, composite) in dynamic.composites.iter().enumerate() {
        let kind = if operations
            .peek()
            .is_some_and(|operation| operation.root == InputRoot::Composite(index))
        {
            operations.next().map(|operation| &operation.kind)
        } else {
            None
        };
        let module = package.module(&composite.path.module)?;
        let _: bool = module.locals.insert(composite.path.name.clone());
        let extension = matches!(kind, Some(InputKind::Extension(_)));
        if extension
            && composite
                .members
                .iter()
                .any(|member| matches!(member.encoding.form(), Form::Composite(_)))
        {
            let _: bool = module.traits.insert(native::input(Root::Local, "Mirror"));
        }
        let writer = &mut module.items;
        match &composite.variants {
            Some(variants) => {
                write_enum_twin(writer, dynamic, layouts, composite, variants)?;
                write_enum_conversion(writer, dynamic, composite, variants, index)?;
            }
            None => {
                write_twin(writer, dynamic, layouts, composite)?;
                if let Some(InputKind::Extension(maximum)) = kind {
                    write_extension_conversion(writer, dynamic, composite, index, *maximum)?;
                } else {
                    conversion_head(writer, dynamic, composite, index)?;
                    let fields = write_native_fields(writer, composite)?;
                    writer.text("        Ok(")?;
                    write_native_value(writer, dynamic, index, &fields)?;
                    writer.text(")\n    }\n}\n\n")?;
                }
            }
        }
    }
    for operation in &dynamic.operations {
        if matches!(operation.kind, InputKind::Extension(_)) {
            extension::write_typed_export(package, operation)?;
        } else {
            write_operation(package, operation)?;
        }
    }
    Ok(())
}

/// Writes the C type of the member that encodes as `encoding` at `site`.
fn write_member_type(
    writer: &mut Source,
    dynamic: &Dynamic,
    layouts: &Layouts,
    encoding: &Encoding,
    site: &Site<'_>,
) -> Result<(), RenderError> {
    match encoding {
        Encoding::Value(form) => write_type(writer, dynamic, layouts, form, site, Depth::ROOT),
        Encoding::Optional(form) => {
            writer.name(native::input(Root::Local, "Optional"))?;
            writer.text("<")?;
            write_type(writer, dynamic, layouts, form, site, Depth::ROOT)?;
            writer.text(">")
        }
    }
}

/// Writes the C type of the field that holds `encoding`, `depth` below a member, at `site`.
fn write_type(
    writer: &mut Source,
    dynamic: &Dynamic,
    layouts: &Layouts,
    encoding: &Form,
    site: &Site<'_>,
    depth: Depth,
) -> Result<(), RenderError> {
    match encoding {
        Form::Fixed(_)
        | Form::Array { element: _, len: _ }
        | Form::Compact { element: _, access: _ } => {
            let interface = Site { root: Root::Interface, current: site.current };
            native::write_type(writer, dynamic, layouts, encoding, &interface, depth)
        }
        Form::Elements(inner) | Form::Items(inner) => {
            writer.name(native::input(Root::Local, "Sequence"))?;
            writer.text("<")?;
            write_type(
                writer,
                dynamic,
                layouts,
                inner,
                site,
                depth.descend().map_err(rust::too_deep)?,
            )?;
            writer.text(">")
        }
        Form::Utf8 => {
            writer.name(native::input(Root::Local, "Sequence"))?;
            writer.text("<u8>")
        }
        Form::Era => writer.name(Reference::new(Root::Local, &["extensions", "EraBytes"])),
        Form::Composite(index) => native::write_name(writer, dynamic, *index, site),
    }
}

/// Writes the `#[repr(C)]` twin of `composite` and the assertions that pin it to its C
/// declaration.
fn write_twin(
    writer: &mut Source,
    dynamic: &Dynamic,
    layouts: &Layouts,
    composite: &Composite,
) -> Result<(), RenderError> {
    let name = &composite.path.name;
    let doc =
        format!("The C layout of the input of {} (`{}`).", composite.source, composite.c_name);
    writer.doc("", "///", &doc)?;
    writer.text("#[derive(Debug, Clone, Copy)]\n#[repr(C)]\n")?;
    writer.line(format_args!("pub struct {name} {{\n"))?;
    let site = Site { root: Root::Local, current: &composite.path.module };
    for member in &composite.members {
        writer.doc(
            "    ",
            "///",
            &format!("The field `{}`, of type `{}`.", member.source, member.ty),
        )?;
        writer.line(format_args!("    {}: ", member.name))?;
        write_member_type(writer, dynamic, layouts, &member.encoding, &site)?;
        writer.text(",\n")?;
    }
    writer.text("}\n\n")?;
    write_assertions(writer, composite)
}

/// Writes the assertions that pin the twin of `composite` to its C declaration.
fn write_assertions(writer: &mut Source, composite: &Composite) -> Result<(), RenderError> {
    let subject = format!("`{}`", composite.c_name);
    write_layout(writer, &composite.path.name, &subject, composite.layout)
}

/// Writes the assertions that pin the type `name` to the C size and alignment `layout`, where
/// a pointer is 4 bytes and then 8, of `subject`.
fn write_layout(
    writer: &mut Source,
    name: &str,
    subject: &str,
    layout: [(u32, u32); 2],
) -> Result<(), RenderError> {
    let [(narrow_size, narrow_align), (wide_size, wide_align)] = layout;
    let size = if narrow_size == wide_size {
        Assertion { expected: format!("{wide_size}"), message: format!("is {wide_size} bytes") }
    } else {
        Assertion {
            expected: by_pointer(narrow_size, wide_size),
            message: format!(
                "is {wide_size} bytes where a pointer is 8, and {narrow_size} where it is 4"
            ),
        }
    };
    let align = if narrow_align == wide_align {
        Assertion {
            expected: format!("{wide_align}"),
            message: format!("is aligned to {wide_align}"),
        }
    } else {
        Assertion {
            expected: by_pointer(narrow_align, wide_align),
            message: format!(
                "is aligned to {wide_align} where a pointer is 8, and to {narrow_align} where it is 4"
            ),
        }
    };
    for (function, assertion) in [("size_of", size), ("align_of", align)] {
        let Assertion { expected, message } = assertion;
        writer.line(format_args!("const _: () = assert!(\n    {function}::<{name}>() == {expected},\n    \"{subject} {message}\"\n);\n"))?;
    }
    writer.text("\n")
}

/// Writes the `#[repr(C)]` twin of the enum `composite`, of `variants`: its kind and the union
/// of the fields of the variants that carry data, each a struct of its own when it has more
/// than one.
fn write_enum_twin(
    writer: &mut Source,
    dynamic: &Dynamic,
    layouts: &Layouts,
    composite: &Composite,
    variants: &[Variant],
) -> Result<(), RenderError> {
    let name = &composite.path.name;
    let doc =
        format!("The C layout of the input of {} (`{}`).", composite.source, composite.c_name);
    writer.doc("", "///", &doc)?;
    writer.text("#[derive(Debug, Clone, Copy)]\n#[repr(C)]\n")?;
    writer.line(format_args!(
        "pub struct {name} {{\n    /// The index of the variant.\n    kind: u8,\n"
    ))?;
    let carrying: Vec<&Variant> =
        variants.iter().filter(|variant| variant.alternative.is_some()).collect();
    if !carrying.is_empty() {
        writer.line(format_args!(
            "    /// The fields of the variant.\n    value: {name}Variants,\n"
        ))?;
    }
    writer.text("}\n\n")?;
    write_assertions(writer, composite)?;
    if carrying.is_empty() {
        return Ok(());
    }
    let site = Site { root: Root::Local, current: &composite.path.module };
    writer.doc(
        "",
        "///",
        &format!("The fields of each variant of [`{name}`] that carries data."),
    )?;
    writer.line(format_args!("#[derive(Clone, Copy)]\n#[repr(C)]\nunion {name}Variants {{\n"))?;
    for variant in &carrying {
        let alternative = variant.alternative.as_deref().ok_or(RenderError::Malformed)?;
        writer.doc("    ", "///", &format!("The fields of the variant `{}`.", variant.source))?;
        writer.line(format_args!("    {alternative}: "))?;
        match variant.members.as_slice() {
            [member] => write_member_type(writer, dynamic, layouts, &member.encoding, &site)?,
            _ => writer.line(format_args!("{name}{}", variant.name))?,
        }
        writer.text(",\n")?;
    }
    writer.text("}\n\n")?;
    writer.text("impl ")?;
    let fmt = Reference::new(Root::Core, &["fmt"]);
    writer.name(fmt.clone())?;
    writer.line(format_args!("::Debug for {name}Variants {{\n    fn fmt(&self, f: &mut "))?;
    writer.name(fmt.clone())?;
    writer.text("::Formatter<'_>) -> ")?;
    writer.name(fmt)?;
    writer.text("::Result")?;
    writer.line(format_args!(" {{\n        f.write_str(\"{name}Variants\")\n    }}\n}}\n\n"))?;
    let union_layout = composite.layout.map(|(size, align)| (size.saturating_sub(align), align));
    let union_subject = format!("The union of `{}`", composite.c_name);
    write_layout(writer, &format!("{name}Variants"), &union_subject, union_layout)?;
    for variant in carrying.iter().filter(|variant| variant.members.len() > 1) {
        write_variant_payload_struct(writer, dynamic, layouts, composite, variant, &site)?;
    }
    Ok(())
}

/// Emits the C payload struct of a multi-field variant.
fn write_variant_payload_struct(
    writer: &mut Source,
    dynamic: &Dynamic,
    layouts: &Layouts,
    composite: &Composite,
    variant: &Variant,
    site: &Site<'_>,
) -> Result<(), RenderError> {
    let name = &composite.path.name;
    let payload_doc = format!("The fields of the variant `{}` of [`{name}`].", variant.source);
    writer.doc("", "///", &payload_doc)?;
    writer.line(format_args!(
        "#[derive(Debug, Clone, Copy)]\n#[repr(C)]\nstruct {name}{} {{\n",
        variant.name
    ))?;
    for member in &variant.members {
        let doc = format!("The field `{}`, of type `{}`.", member.source, member.ty);
        writer.doc("    ", "///", &doc)?;
        writer.line(format_args!("    {}: ", member.name))?;
        write_member_type(writer, dynamic, layouts, &member.encoding, site)?;
        writer.text(",\n")?;
    }
    writer.text("}\n\n")?;
    let subject = format!("The fields of `{}` in `{}`", variant.source, composite.c_name);
    write_layout(writer, &format!("{name}{}", variant.name), &subject, variant.layout)
}

/// Writes the conversion of the twin of the enum `composite`, at `index`, of `variants`, to
/// its native input: the kind first, then the fields of the variant it selects.
fn write_enum_conversion(
    writer: &mut Source,
    dynamic: &Dynamic,
    composite: &Composite,
    variants: &[Variant],
    index: usize,
) -> Result<(), RenderError> {
    conversion_head(writer, dynamic, composite, index)?;
    writer.text("        match self.kind {\n")?;
    for variant in variants {
        let kind = variant.index;
        let alternative = match (&variant.alternative, variant.members.as_slice()) {
            (None, []) => {
                writer.line(format_args!("            {kind} => Ok("))?;
                writer.name(native::reference(dynamic, index, Root::Interface)?)?;
                writer.line(format_args!("::{}),\n", variant.name))?;
                continue;
            }
            (Some(alternative), [_, ..]) => alternative,
            (None, [_, ..]) | (Some(_), []) => return Err(RenderError::Malformed),
        };
        writer.line(format_args!("            {kind} => {{\n"))?;
        let reason = format!(
            " the kind selects the variant `{}`, whose fields the union holds.",
            variant.source
        );
        export::write_safety(writer, &[&reason])?;
        writer.line(format_args!(
            "                let payload = unsafe {{ &self.value.{alternative} }};\n"
        ))?;
        let fields = match variant.members.as_slice() {
            [member] => {
                let place = Read::Reference(String::from("payload"));
                vec![initializer(writer, member, &place, "                ")?]
            }
            members => {
                let mut fields = Vec::new();
                for member in members {
                    let place = Read::Place(format!("payload.{}", member.name));
                    let field = initializer(writer, member, &place, "                ")?;
                    growth::push(&mut fields, field, rust::MAX_ITEMS)
                        .map_err(RenderError::Growth)?;
                }
                fields
            }
        };
        writer.text("                Ok(")?;
        writer.name(native::reference(dynamic, index, Root::Interface)?)?;
        writer.line(format_args!(
            "::{} {{ {} }})\n            }}\n",
            variant.name,
            fields.join(", ")
        ))?;
    }
    writer.text("            _ => Err(")?;
    writer.name(native::input(Root::Interface, "EncodeError"))?;
    writer.text("::InvalidValue),\n        }\n    }\n}\n\n")
}

/// Returns the expression of `wide` where a pointer is 8 bytes and `narrow` where it is 4.
fn by_pointer(narrow: u32, wide: u32) -> String {
    format!("if cfg!(target_pointer_width = \"64\") {{ {wide} }} else {{ {narrow} }}")
}

/// Returns whether converting `member` reads a lent buffer.
const fn lends(member: &Member) -> bool {
    match member.encoding.form() {
        Form::Fixed(_)
        | Form::Array { element: _, len: _ }
        | Form::Compact { element: _, access: _ }
        | Form::Era => false,
        Form::Utf8 | Form::Elements(_) | Form::Items(_) | Form::Composite(_) => true,
    }
}

/// Writes the head of the conversion of the twin of `composite`, at `index`, up to its body.
fn conversion_head(
    writer: &mut Source,
    dynamic: &Dynamic,
    composite: &Composite,
    index: usize,
) -> Result<(), RenderError> {
    let name = &composite.path.name;
    let lent = if composite.all_members().into_iter().any(lends) { "lent" } else { "_lent" };
    writer.text("impl ")?;
    writer.name(native::input(Root::Local, "Mirror"))?;
    writer.line(format_args!(" for {name} {{\n    type Native<'call> = "))?;
    writer.name(native::reference(dynamic, index, Root::Interface)?)?;
    if native::lends(dynamic, index)? {
        writer.text("<'call>")?;
    }
    writer.line(format_args!(
        ";\n\n    unsafe fn native<'call>(\n        &'call self,\n        {lent}: &mut dyn "
    ))?;
    writer.name(native::input(Root::Interface, "Lend"))?;
    writer.text(",\n    ) -> Result<Self::Native<'call>, ")?;
    writer.name(native::input(Root::Interface, "EncodeError"))?;
    writer.text("> {\n")
}

/// Writes the statement that converts `member`, read at `place`, indented by `indent`, and
/// returns its field initializer.
fn initializer(
    writer: &mut Source,
    member: &Member,
    place: &Read,
    indent: &str,
) -> Result<String, RenderError> {
    let field = &member.name;
    let (place, copy, reference) = match place {
        Read::Place(place) => (place.as_str(), place.clone(), format!("&{place}")),
        Read::Reference(place) => (place.as_str(), format!("*{place}"), place.clone()),
    };
    let inner = match &member.encoding {
        Encoding::Value(form) => form,
        Encoding::Optional(form) => {
            return optional_initializer(writer, field, form, place, indent);
        }
    };
    match inner {
        Form::Fixed(element) => {
            writer.line(format_args!("{indent}let {field} = {copy};\n"))?;
            check(writer, element, field, indent)?;
        }
        Form::Array { element, len: _ } => {
            writer.line(format_args!("{indent}let {field} = {copy};\n"))?;
            check_each(writer, element, &format!("&{field}"), indent)?;
        }
        Form::Compact { element: _, access: _ } => {
            writer.line(format_args!("{indent}let {field} = {copy};\n"))?;
        }
        Form::Utf8 => {
            safety(writer)?;
            writer.line(format_args!("{indent}let {field} = "))?;
            string_conversion(writer, place)?;
            writer.text(";\n")?;
        }
        Form::Elements(item) => {
            safety(writer)?;
            writer
                .line(format_args!("{indent}let {field} = unsafe {{ {place}.view(lent) }}?;\n"))?;
            if let Form::Fixed(element) = &**item {
                check_each(writer, element, field, indent)?;
            }
        }
        Form::Items(_) => {
            safety(writer)?;
            writer.line(format_args!("{indent}unsafe {{ {place}.admit(lent) }}?;\n"))?;
            return Ok(format!("{field}: {reference}"));
        }
        Form::Era => {
            export::write_safety(writer, &[" the input initializes the selected Era payload."])?;
            writer.line(format_args!("{indent}let {field} = unsafe {{ {place}.era() }};\n"))?;
        }
        Form::Composite(_) => {
            safety(writer)?;
            writer.line(format_args!(
                "{indent}let {field} = unsafe {{ {place}.native(lent) }}?;\n"
            ))?;
        }
    }
    Ok(field.clone())
}

/// Writes the conversion of admitted bytes into a UTF-8 string.
fn string_conversion(writer: &mut Source, place: &str) -> Result<(), RenderError> {
    writer.name(native::input(Root::Interface, "check_utf8"))?;
    writer.line(format_args!("(unsafe {{ {place}.view(lent) }}?)?"))
}

/// Writes the statement that checks the `bool` or `char` `element` held by `value`.
fn check(
    writer: &mut Source,
    element: &Element,
    value: &str,
    indent: &str,
) -> Result<(), RenderError> {
    let Some((function, ty)) = native::checked(element) else { return Ok(()) };
    writer.line(format_args!("{indent}let _: {ty} = "))?;
    writer.name(native::input(Root::Interface, function))?;
    writer.line(format_args!("({value})?;\n"))
}

/// Writes the statements that check each `bool` or `char` `element` of `values`.
fn check_each(
    writer: &mut Source,
    element: &Element,
    values: &str,
    indent: &str,
) -> Result<(), RenderError> {
    if native::checked(element).is_none() {
        return Ok(());
    }
    writer.line(format_args!("{indent}for value in {values} {{\n"))?;
    check(writer, element, "*value", &format!("{indent}    "))?;
    writer.line(format_args!("{indent}}}\n"))
}

/// Writes the statement that converts the optional member `field` of `form`, read at `place`,
/// indented by `indent`, and returns its field initializer.
fn optional_initializer(
    writer: &mut Source,
    field: &str,
    form: &Form,
    place: &str,
    indent: &str,
) -> Result<String, RenderError> {
    export::write_safety(
        writer,
        &[" the caller of the export initializes the value of each `Some`."],
    )?;
    let get = format!("unsafe {{ {place}.get() }}?");
    let open = format!(
        "{indent}let {field} = match {get} {{\n{indent}    None => None,\n{indent}    Some(inner) => {{\n"
    );
    match form {
        Form::Fixed(element) => {
            writer.line(format_args!("{indent}let {field} = {get}.copied();\n"))?;
            if native::checked(element).is_some() {
                writer.line(format_args!("{indent}if let Some(value) = {field} {{\n"))?;
                check(writer, element, "value", &format!("{indent}    "))?;
                writer.line(format_args!("{indent}}}\n"))?;
            }
            return Ok(String::from(field));
        }
        Form::Array { element, len: _ } => {
            writer.line(format_args!("{indent}let {field} = {get}.copied();\n"))?;
            if native::checked(element).is_some() {
                writer.line(format_args!("{indent}if let Some(values) = {field} {{\n"))?;
                check_each(writer, element, "&values", &format!("{indent}    "))?;
                writer.line(format_args!("{indent}}}\n"))?;
            }
            return Ok(String::from(field));
        }
        Form::Compact { element: _, access: _ } => {
            return writer
                .line(format_args!("{indent}let {field} = {get}.copied();\n"))
                .map(|()| String::from(field));
        }
        Form::Elements(item) => {
            writer.text(&open)?;
            safety(writer)?;
            writer.line(format_args!(
                "{indent}        let values = unsafe {{ inner.view(lent) }}?;\n"
            ))?;
            if let Form::Fixed(element) = &**item {
                check_each(writer, element, "values", &format!("{indent}        "))?;
            }
            writer.line(format_args!("{indent}        Some(values)\n"))?;
        }
        Form::Utf8 => {
            writer.text(&open)?;
            safety(writer)?;
            writer.text("Some(")?;
            string_conversion(writer, "inner")?;
            writer.text(")\n")?;
        }
        Form::Items(_) => {
            writer.text(&open)?;
            safety(writer)?;
            writer.text("unsafe { inner.admit(lent) }?;\nSome::<&dyn ")?;
            writer.name(native::input(Root::Interface, "Items"))?;
            writer.text("<_>>(inner)\n")?;
        }
        Form::Era => {
            writer.text(&open)?;
            export::write_safety(writer, &[" the input initializes the selected Era payload."])?;
            writer.text("Some(unsafe { inner.era() })\n")?;
        }
        Form::Composite(_) => {
            writer.text(&open)?;
            safety(writer)?;
            writer.text("Some(unsafe { inner.native(lent) }?)\n")?;
        }
    }
    writer.line(format_args!("{indent}    }}\n{indent}}};\n"))?;
    Ok(String::from(field))
}

/// Writes the conversion and scratch encoding of a by-value extension.
fn write_extension_conversion(
    writer: &mut Source,
    dynamic: &Dynamic,
    composite: &Composite,
    index: usize,
    maximum: [u32; 2],
) -> Result<(), RenderError> {
    let [value, implicit] = maximum;
    writer.text("impl ")?;
    writer.name(Reference::new(Root::Local, &[extension::EXTENSIONS, "EncodeExtension"]))?;
    writer.line(format_args!("<{value}, {implicit}> for {} {{\n", composite.path.name))?;
    writer.line(format_args!(
        "    unsafe fn encode(&self, value_output: &mut [u8; {value}], implicit_output: &mut [u8; {implicit}]) -> Result<[usize; 2], "
    ))?;
    writer.name(native::input(Root::Interface, "EncodeError"))?;
    writer.text("> {\n")?;
    if composite.members.iter().any(lends) {
        writer.text("        let lent = &mut ")?;
        writer.name(native::input(Root::Interface, "Exclusive"))?;
        writer.text(";\n")?;
    }
    let fields = write_native_fields(writer, composite)?;
    writer.text("        let input = ")?;
    write_native_value(writer, dynamic, index, &fields)?;
    writer.text(";\n        input.encode(value_output, implicit_output)\n    }\n}\n\n")?;
    let name = &composite.path.name;
    writer.line(format_args!("impl {name} {{\n"))?;
    for (part, bound) in [("value", value), ("implicit", implicit)] {
        if bound == 0 {
            continue;
        }
        let member = composite
            .members
            .iter()
            .find(|item| item.source == part)
            .ok_or(RenderError::Malformed)?;
        write_part_conversion(writer, dynamic, member, index, bound)?;
    }
    writer.text("}\n\n")
}

/// Reads only the selected value of a C transaction extension.
fn write_part_conversion(
    writer: &mut Source,
    dynamic: &Dynamic,
    member: &Member,
    index: usize,
    maximum: u32,
) -> Result<(), RenderError> {
    let part = &member.source;
    let description = if part == "value" { "explicit" } else { "implicit" };
    let argument = native::part_argument(member, maximum, &member.name);
    writer.line(format_args!(
        "    /// Encodes only the {description} value.\n    ///\n    /// # Safety\n\
         /// The caller initializes the {description} value and lends every object it references.\n\
         pub(crate) unsafe fn encode_{part}(input: *const Self, output: &mut [u8; {maximum}]) -> Result<usize, "
    ))?;
    writer.name(native::input(Root::Interface, "EncodeError"))?;
    writer.text("> {\n")?;
    if lends(member) {
        writer.text("        let lent = &mut ")?;
        writer.name(native::input(Root::Interface, "Exclusive"))?;
        writer.text(";\n")?;
    }
    export::write_safety(writer, &[" the caller initializes and lends the selected value."])?;
    writer.line(format_args!(
        "        let field = unsafe {{ &raw const (*input).{} }};\n",
        member.name
    ))?;
    export::write_safety(writer, &[" the selected C field is initialized and may be unaligned."])?;
    writer.text("        let raw = unsafe { field.read_unaligned() };\n")?;
    let _: String = initializer(writer, member, &Read::Place(String::from("raw")), "        ")?;
    writer.text("        ")?;
    writer.name(native::reference(dynamic, index, Root::Interface)?)?;
    writer.line(format_args!("::encode_{part}({argument}, output)\n    }}\n"))
}

/// Writes the field conversions shared by the C struct encoders.
fn write_native_fields(
    writer: &mut Source,
    composite: &Composite,
) -> Result<Vec<String>, RenderError> {
    let mut fields = Vec::new();
    for member in &composite.members {
        let place = Read::Place(format!("self.{}", member.name));
        let field = initializer(writer, member, &place, "        ")?;
        growth::push(&mut fields, field, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    Ok(fields)
}

/// Writes the native struct populated by the converted fields.
fn write_native_value(
    writer: &mut Source,
    dynamic: &Dynamic,
    index: usize,
    fields: &[String],
) -> Result<(), RenderError> {
    writer.name(native::reference(dynamic, index, Root::Interface)?)?;
    writer.line(format_args!(" {{ {} }}", fields.join(", ")))
}

/// Writes the comment that says why a conversion of a lent buffer is sound.
fn safety(writer: &mut Source) -> Result<(), RenderError> {
    export::write_safety(
        writer,
        &[" the caller of the export lends every buffer of the input for the call."],
    )
}

/// Writes the C export of `operation` into `package`.
fn write_operation(package: &mut Package, operation: &InputOperation) -> Result<(), RenderError> {
    operation.document(package)?;
    let module = package.module(&operation.module)?;
    if matches!(&operation.kind, InputKind::Call(_)) {
        module.doc = format!("The C export of the call `{}`.", operation.source);
    }
    let subject = match &operation.kind {
        InputKind::Call(_) => "the encoded call",
        InputKind::Storage { prefix: _, hasher: _ } => "the storage key of",
        InputKind::Extension(_) | InputKind::RuntimeApi | InputKind::ViewFunction(_) => {
            "the encoded inputs of"
        }
    };
    let parameter = operation.kind.parameter();
    let ty = operation.kind.type_name();
    let checked = match (&operation.kind, operation.root) {
        (InputKind::Call(indices), InputRoot::CheckedCall(_)) => {
            Some(dynamic::checked_call_name(*indices))
        }
        (_, InputRoot::CheckedInput(index)) => Some(dynamic::checked_input_name(index)),
        _ => None,
    };
    let argument = match operation.root {
        InputRoot::CheckedCall(_) => {
            String::from("its C argument struct, and each object it points to is valid for reads")
        }
        InputRoot::CheckedInput(_) => {
            String::from("its C input struct, and each object it points to is valid for reads")
        }
        InputRoot::Composite(_) => {
            format!("one [`{ty}`], and each sequence it lends is valid for reads of its items")
        }
    };
    let _: bool = module.locals.insert(operation.c_function.clone());
    let writer = &mut module.items;
    writer.doc(
        "",
        "///",
        &format!("Writes {subject} `{}` to `output`, and the length of the encoding to `output_written`.\n\n# Safety\n\n`{parameter}`, when not null, is valid for a read of {argument}; `output` is valid for writes of its length; `output_written`, when not null, is valid for a write of one `usize`.", operation.source),
    )?;
    writer.line(format_args!(
        "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {}(\n    {parameter}: ",
        operation.c_function
    ))?;
    let mut input = Source::EMPTY;
    input.text(if checked.is_some() { "u8" } else { ty })?;
    export::write_pointer(writer, &input)?;
    writer.text(",\n    output: ")?;
    writer.name(Reference::new(Root::CInterface, &["slice", "MutSlice"]))?;
    writer.text(",\n    output_written: ")?;
    let mut size = Source::EMPTY;
    size.text("usize")?;
    export::write_pointer(writer, &size)?;
    writer.text(",\n) -> ")?;
    writer.name(export::status())?;
    writer.text(" {\n")?;
    export::write_safety(
        writer,
        &[" the caller guarantees what `encode` requires of each pointer."],
    )?;
    writer.text("    ")?;
    writer.name(Reference::new(Root::Local, &["status", "from_result"]))?;
    writer.text("(unsafe { ")?;
    if let Some(name) = checked {
        writer.name(Reference::new(Root::Local, &["extrinsic", "call", &name, "ENCODER"]))?;
        writer.line(format_args!(".encode({parameter}, output, output_written) }})\n}}\n"))
    } else {
        writer.name(Reference::new(Root::Local, &[native::INPUT]))?;
        writer.line(format_args!("::encode({parameter}, output, output_written) }})\n}}\n"))
    }
}
