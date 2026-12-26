//! The Rust text of the native inputs of dynamic size.
//!
//! The interface's `input` module, and each struct of a header input as the native type that
//! holds it, with its encoder.
use metadata::decode::pallet::StorageHasher;
use metadata::depth::Depth;

use crate::growth;
use crate::header::layout::Scalar;
use crate::rust::dynamic::{
    Composite, Dynamic, Encoding, Form, InputKind, InputRoot, Member, Variant,
};
use crate::rust::import::{Reference, Root};
use crate::rust::layout::{self, Element, Layouts};
use crate::rust::source::{Package, Source};
use crate::rust::{self, RenderError, structure};

mod form;
mod text;

/// The module of each package that holds the support of the dynamic inputs.
pub const INPUT: &str = "input";

/// The lifetime of the buffers a native input lends.
const LIFETIME: &str = "'input";

/// The largest `Copy` receiver that `PlainStyle` passes by value.
const MAX_COPY_RECEIVER_BYTES: u32 = 16;

/// The indentation of the statements of an arm of a variant's encoder, in levels.
const VARIANT_INDENT: usize = 4;

/// Where generated text names items: the package of `root`, from the module `current`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Site<'site> {
    /// The package.
    pub root: Root,
    /// The module.
    pub current: &'site [String],
}

/// Where one statement of an encoder is written: the expression of what it encodes, and its
/// indentation in levels.
pub(crate) struct Statement {
    /// The expression of what it encodes.
    expression: String,
    /// Its indentation, in levels of four columns.
    indent: usize,
}

const _: () = assert!(size_of::<Statement>() == 32, "an expression and an indent");

/// One arm of the measure of an enum.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Arm<'variant> {
    /// The patterns of the variants it measures.
    patterns: Vec<String>,
    /// What it evaluates to.
    body: Source,
    /// The bindings of its patterns, with the encodings that determine their Rust types.
    bindings: Vec<&'variant Member>,
}

const _: () = assert!(size_of::<Arm<'_>>() == 72, "patterns, a body and its bindings");

impl Statement {
    /// Returns the indentation.
    fn indent(&self) -> String {
        "    ".repeat(self.indent)
    }

    /// Returns the statement of `expression` one loop deeper.
    const fn inner(&self, expression: String) -> Self {
        Self { expression, indent: self.indent.saturating_add(1) }
    }

    /// Returns the name of a loop variable `stem` at this depth.
    fn variable(&self, stem: &str) -> String {
        format!("{stem}{}", self.indent.saturating_sub(2))
    }
}

/// Writes the interface's `input` module and the native type and encoder of every composite of
/// `dynamic` into `package`.
pub fn write(
    package: &mut Package,
    dynamic: &Dynamic,
    layouts: &Layouts,
) -> Result<(), RenderError> {
    if dynamic.operations.is_empty() {
        return Ok(());
    }
    let support = package.module(&[String::from(INPUT)])?;
    support.doc = String::from(
        "The support of the encoders of dynamic size: their failures, the buffers an input lends, and the SCALE primitives they write through.",
    );
    support.items.text(text::INTERFACE_INPUT)?;
    let operations = dynamic
        .operations
        .iter()
        .filter(|operation| matches!(operation.root, InputRoot::Composite(_)));
    for operation in operations.clone() {
        operation.document(package)?;
    }
    let mut operations = operations.peekable();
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
        let declare = module.locals.insert(composite.path.name.clone());
        if matches!(kind, Some(InputKind::Extension(_)))
            && composite
                .members
                .iter()
                .any(|member| matches!(member.encoding.form(), Form::Composite(_)))
        {
            let _: bool = module.traits.insert(input(Root::Local, "Encode"));
        }
        let writer = &mut module.items;
        match &composite.variants {
            Some(variants) => {
                if declare {
                    write_enum(writer, dynamic, layouts, composite, variants)?;
                } else if variants.iter().any(|variant| !variant.members.is_empty()) {
                    return Err(RenderError::ImportCollision);
                }
                write_enum_encoder(writer, dynamic, layouts, composite, variants)?;
            }
            None => {
                if !declare {
                    return Err(RenderError::ImportCollision);
                }
                write_struct(writer, dynamic, layouts, composite)?;
                if let Some(InputKind::Extension(maximum)) = kind {
                    write_extension(writer, dynamic, layouts, composite, *maximum)?;
                } else {
                    write_encoder(writer, dynamic, layouts, composite, kind)?;
                }
            }
        }
    }
    Ok(())
}

/// Returns the reference to the item `name` of the `input` module of the package of `root`.
pub fn input(root: Root, name: &str) -> Reference {
    Reference::new(root, &[INPUT, name])
}

/// Returns the reference to the composite at `index`, in the package of `root`.
pub fn reference(dynamic: &Dynamic, index: usize, root: Root) -> Result<Reference, RenderError> {
    let composite = dynamic.composite(index)?;
    let mut path = composite.path.module.clone();
    path.push(composite.path.name.clone());
    Ok(Reference { root, path })
}

/// Returns whether the native type of the composite at `index` borrows a buffer.
pub fn lends(dynamic: &Dynamic, index: usize) -> Result<bool, RenderError> {
    composite_lends(dynamic, dynamic.composite(index)?)
}

/// Returns whether the native type of `encoding` borrows a buffer.
fn encoding_lends(dynamic: &Dynamic, encoding: &Form) -> Result<bool, RenderError> {
    match encoding {
        Form::Fixed(_)
        | Form::Array { element: _, len: _ }
        | Form::Compact { element: _, access: _ }
        | Form::Era => Ok(false),
        Form::Utf8 | Form::Elements(_) | Form::Items(_) => Ok(true),
        Form::Composite(index) => lends(dynamic, *index),
    }
}

/// Returns whether the native type of `composite` borrows a buffer.
fn composite_lends(dynamic: &Dynamic, composite: &Composite) -> Result<bool, RenderError> {
    for member in composite.all_members() {
        if encoding_lends(dynamic, member.encoding.form())? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Returns whether encoding `encoding` reads items one at a time.
const fn reads_items(encoding: &Form) -> bool {
    match encoding {
        Form::Items(_) | Form::Composite(_) => true,
        Form::Elements(inner) => matches!(**inner, Form::Items(_) | Form::Composite(_)),
        Form::Utf8
        | Form::Fixed(_)
        | Form::Array { element: _, len: _ }
        | Form::Compact { element: _, access: _ }
        | Form::Era => false,
    }
}

/// Returns whether the measure of `encoding` reads its value.
const fn measure_reads(encoding: &Encoding) -> bool {
    match encoding {
        Encoding::Value(form) => form_measure_reads(form),
        Encoding::Optional(_) => true,
    }
}

/// Returns whether the measure of `form` reads its value.
const fn form_measure_reads(form: &Form) -> bool {
    match form {
        Form::Fixed(element) | Form::Array { element, len: _ } => checked(element).is_some(),
        Form::Utf8
        | Form::Compact { element: _, access: _ }
        | Form::Elements(_)
        | Form::Items(_)
        | Form::Composite(_)
        | Form::Era => true,
    }
}

/// Writes the native type of the member that encodes as `encoding` into `writer` at `site`.
pub fn write_member_type(
    writer: &mut Source,
    dynamic: &Dynamic,
    layouts: &Layouts,
    encoding: &Encoding,
    site: &Site<'_>,
) -> Result<(), RenderError> {
    match encoding {
        Encoding::Value(form) => write_type(writer, dynamic, layouts, form, site, Depth::ROOT),
        Encoding::Optional(form) => {
            writer.text("Option<")?;
            write_type(writer, dynamic, layouts, form, site, Depth::ROOT)?;
            writer.text(">")
        }
    }
}

/// Writes the native type of `encoding`, `depth` below a member, into `writer` at `site`.
pub fn write_type(
    writer: &mut Source,
    dynamic: &Dynamic,
    layouts: &Layouts,
    encoding: &Form,
    site: &Site<'_>,
    depth: Depth,
) -> Result<(), RenderError> {
    let inner_depth = depth.descend().map_err(rust::too_deep)?;
    match encoding {
        Form::Fixed(element) | Form::Compact { element, access: _ } => {
            write_element(writer, layouts, element, site)
        }
        Form::Array { element, len } => {
            writer.text("[")?;
            write_element(writer, layouts, element, site)?;
            writer.line(format_args!("; {len}]"))
        }
        Form::Utf8 => writer.line(format_args!("&{LIFETIME} str")),
        Form::Elements(inner) => {
            writer.line(format_args!("&{LIFETIME} ["))?;
            write_type(writer, dynamic, layouts, inner, site, inner_depth)?;
            writer.text("]")
        }
        Form::Items(inner) => {
            writer.line(format_args!("&{LIFETIME} dyn "))?;
            writer.name(input(site.root, "Items"))?;
            writer.text("<")?;
            write_type(writer, dynamic, layouts, inner, site, inner_depth)?;
            writer.text(">")
        }
        Form::Era => writer.name(Reference::new(Root::Runtime, &["extrinsic", "era", "Era"])),
        Form::Composite(index) => {
            write_name(writer, dynamic, *index, site)?;
            if lends(dynamic, *index)? {
                writer.line(format_args!("<{LIFETIME}>"))?;
            }
            Ok(())
        }
    }
}

/// Writes the name of the composite at `index` into `writer` at `site`: bare when the composite is
/// declared in its module.
pub fn write_name(
    writer: &mut Source,
    dynamic: &Dynamic,
    index: usize,
    site: &Site<'_>,
) -> Result<(), RenderError> {
    let composite = dynamic.composite(index)?;
    if site.root == Root::Local && composite.path.module == site.current {
        return writer.text(&composite.path.name);
    }
    writer.name(reference(dynamic, index, site.root)?)
}

/// Writes the type of one scalar or layout into `writer` at `site`.
fn write_element(
    writer: &mut Source,
    layouts: &Layouts,
    element: &Element,
    site: &Site<'_>,
) -> Result<(), RenderError> {
    match *element {
        Element::Scalar(scalar) => writer.text(layout::scalar_type(scalar)),
        Element::Layout(index) if site.root == Root::Local => {
            structure::write_name(writer, site.current, layouts, index)
        }
        Element::Layout(index) => {
            let local = structure::reference(layouts, index)?;
            writer.name(Reference { root: site.root, path: local.path })
        }
    }
}

/// Writes the native struct of `composite`.
fn write_struct(
    writer: &mut Source,
    dynamic: &Dynamic,
    layouts: &Layouts,
    composite: &Composite,
) -> Result<(), RenderError> {
    writer.doc("", "///", &format!("The input of {}.", composite.source))?;
    writer.text("#[derive(Debug, Clone, Copy)]\n")?;
    let generics =
        if composite_lends(dynamic, composite)? { format!("<{LIFETIME}>") } else { String::new() };
    writer.line(format_args!("pub struct {}{generics} {{\n", composite.path.name))?;
    let site = Site { root: Root::Local, current: &composite.path.module };
    for member in &composite.members {
        writer.doc(
            "    ",
            "///",
            &format!("The field `{}`, of type `{}`.", member.source, member.ty),
        )?;
        writer.line(format_args!("    pub {}: ", member.name))?;
        write_member_type(writer, dynamic, layouts, &member.encoding, &site)?;
        writer.text(",\n")?;
    }
    writer.text("}\n\n")
}

/// Writes the native enum of `composite`, of `variants`.
fn write_enum(
    writer: &mut Source,
    dynamic: &Dynamic,
    layouts: &Layouts,
    composite: &Composite,
    variants: &[Variant],
) -> Result<(), RenderError> {
    writer.doc("", "///", &format!("The input of {}.", composite.source))?;
    writer.text("#[derive(Debug, Clone, Copy)]\n")?;
    let generics =
        if composite_lends(dynamic, composite)? { format!("<{LIFETIME}>") } else { String::new() };
    writer.line(format_args!("pub enum {}{generics} {{\n", composite.path.name))?;
    let site = Site { root: Root::Local, current: &composite.path.module };
    for variant in variants {
        writer.doc("    ", "///", &format!("The variant `{}`.", variant.source))?;
        if variant.members.is_empty() {
            writer.line(format_args!("    {},\n", variant.name))?;
            continue;
        }
        writer.line(format_args!("    {} {{\n", variant.name))?;
        for member in &variant.members {
            let doc = format!("The field `{}`, of type `{}`.", member.source, member.ty);
            writer.doc("        ", "///", &doc)?;
            writer.line(format_args!("        {}: ", member.name))?;
            write_member_type(writer, dynamic, layouts, &member.encoding, &site)?;
            writer.text(",\n")?;
        }
        writer.text("    },\n")?;
    }
    writer.text("}\n\n")
}

/// Returns the pattern that binds the fields of `variant`.
fn pattern(variant: &Variant) -> String {
    if variant.members.is_empty() {
        return format!("Self::{}", variant.name);
    }
    let names: Vec<&str> = variant.members.iter().map(|member| member.name.as_str()).collect();
    format!("Self::{} {{ {} }}", variant.name, names.join(", "))
}

/// Writes the encoder of the enum `composite`, of `variants`: its measure, then its write.
fn write_enum_encoder(
    writer: &mut Source,
    dynamic: &Dynamic,
    layouts: &Layouts,
    composite: &Composite,
    variants: &[Variant],
) -> Result<(), RenderError> {
    let reads =
        composite.all_members().into_iter().any(|member| reads_items(member.encoding.form()));
    let lent = if reads { "lent" } else { "_lent" };
    writer.text("impl ")?;
    writer.name(input(Root::Local, "Encode"))?;
    writer.line(format_args!(" for {}", composite.path.name))?;
    writer.text(if composite_lends(dynamic, composite)? { "<'_>" } else { "" })?;
    writer.line(format_args!(" {{\n    fn encoded_len(&self, {lent}: &mut dyn "))?;
    writer.name(input(Root::Local, "Lend"))?;
    writer.text(") -> Result<usize, ")?;
    writer.name(input(Root::Local, "EncodeError"))?;
    writer.text("> {\n")?;
    let mut arms: Vec<Arm<'_>> = Vec::new();
    for variant in variants {
        let arm = measure_arm(layouts, &composite.path.module, variant)?;
        match arms.iter_mut().find(|other| other.bindings == arm.bindings && other.body == arm.body)
        {
            Some(other) => other.patterns.extend(arm.patterns),
            None => growth::push(&mut arms, arm, rust::MAX_ITEMS).map_err(RenderError::Growth)?,
        }
    }
    match arms.as_slice() {
        [arm] if arm.bindings.is_empty() => {
            writer.text("        ")?;
            writer.append(&arm.body)?;
            writer.text("\n")?;
        }
        arms => {
            writer.text("        match *self {\n")?;
            for arm in arms {
                writer.line(format_args!("            {} => ", arm.patterns.join(" | ")))?;
                writer.append(&arm.body)?;
                writer.text(",\n")?;
            }
            writer.text("        }\n")?;
        }
    }
    writer.text("    }\n\n    fn write<'output>(\n        &self,\n        output: &'output mut [u8],\n    ) -> Result<&'output mut [u8], ")?;
    writer.name(input(Root::Local, "EncodeError"))?;
    write_variants(writer, variants)
}

/// Returns the arm of the measure of an enum that measures `variant`.
fn measure_arm<'variant>(
    layouts: &Layouts,
    current: &[String],
    variant: &'variant Variant,
) -> Result<Arm<'variant>, RenderError> {
    let mut parts = Vec::new();
    let mut bindings = Vec::new();
    for member in &variant.members {
        let name = member.name.as_str();
        let part = if measure_reads(&member.encoding) {
            growth::push(&mut bindings, member, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
            String::from(name)
        } else {
            format!("{name}: _")
        };
        growth::push(&mut parts, part, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    let pattern = if parts.is_empty() {
        format!("Self::{}", variant.name)
    } else {
        format!("Self::{} {{ {} }}", variant.name, parts.join(", "))
    };
    let mut body = Source::EMPTY;
    if variant.members.is_empty() {
        body.text("Ok(1)")?;
    } else {
        body.text("{\n                let mut size: usize = 1;\n")?;
        for member in &variant.members {
            let at = Statement { expression: member.name.clone(), indent: VARIANT_INDENT };
            form::measure_member(&mut body, layouts, current, &member.encoding, &at)?;
        }
        body.text("                Ok(size)\n            }")?;
    }
    Ok(Arm { patterns: vec![pattern], body, bindings })
}

/// Writes the body of the write of an enum of `variants`: its index, then its fields.
fn write_variants(writer: &mut Source, variants: &[Variant]) -> Result<(), RenderError> {
    writer.text("> {\n        match *self {\n")?;
    for variant in variants {
        let pattern = pattern(variant);
        let index = variant.index;
        if variant.members.is_empty() {
            writer.line(format_args!("            {pattern} => "))?;
            helper(writer, "write_bytes")?;
            writer.line(format_args!("(&[{index}], output),\n"))?;
            continue;
        }
        writer
            .line(format_args!("            {pattern} => {{\n                let mut rest = "))?;
        helper(writer, "write_bytes")?;
        writer.line(format_args!("(&[{index}], output)?;\n"))?;
        for member in &variant.members {
            let at = Statement { expression: member.name.clone(), indent: VARIANT_INDENT };
            form::write_member(writer, &member.encoding, &at)?;
        }
        writer.text("                Ok(rest)\n            }\n")?;
    }
    writer.text("        }\n    }\n}\n\n")
}

/// Writes the encoder of `composite`: its measure, then its write.
fn write_encoder(
    writer: &mut Source,
    dynamic: &Dynamic,
    layouts: &Layouts,
    composite: &Composite,
    kind: Option<&InputKind>,
) -> Result<(), RenderError> {
    let reads = composite.members.iter().any(|member| reads_items(member.encoding.form()));
    let lent = if reads { "lent" } else { "_lent" };
    writer.text("impl ")?;
    writer.name(input(Root::Local, "Encode"))?;
    writer.line(format_args!(" for {}", composite.path.name))?;
    writer.text(if composite_lends(dynamic, composite)? { "<'_>" } else { "" })?;
    writer.line(format_args!(" {{\n    fn encoded_len(&self, {lent}: &mut dyn "))?;
    writer.name(input(Root::Local, "Lend"))?;
    writer.text(") -> Result<usize, ")?;
    writer.name(input(Root::Local, "EncodeError"))?;
    writer.text("> {\n")?;
    let start = match kind {
        Some(InputKind::Call(indices)) => indices.len(),
        Some(InputKind::ViewFunction(prefix)) => prefix.len(),
        Some(InputKind::Storage { prefix, hasher }) => {
            prefix.len().checked_add(hasher.digest_len()).ok_or(RenderError::SizeOverflow)?
        }
        Some(InputKind::Extension(_) | InputKind::RuntimeApi) | None => 0,
    };
    writer.line(format_args!("        let mut size: usize = {start};\n"))?;
    for member in &composite.members {
        let at = Statement { expression: format!("self.{}", member.name), indent: 2 };
        form::measure_member(writer, layouts, &composite.path.module, &member.encoding, &at)?;
    }
    writer.text("        Ok(size)\n    }\n\n    fn write<'output>(\n        &self,\n        output: &'output mut [u8],\n    ) -> Result<&'output mut [u8], ")?;
    writer.name(input(Root::Local, "EncodeError"))?;
    writer.text("> {\n")?;
    write_encode_body(writer, composite, kind)?;
    writer.text("    }\n}\n\n")
}

/// Writes the prefix, fields and any storage digest of the encoded value.
fn write_encode_body(
    writer: &mut Source,
    composite: &Composite,
    kind: Option<&InputKind>,
) -> Result<(), RenderError> {
    let hasher = match kind {
        Some(InputKind::Storage { prefix: _, hasher }) if hasher.digest_len() != 0 => Some(*hasher),
        _ => None,
    };
    match kind {
        Some(InputKind::Call(_)) => {
            write_wire_prefix(writer, "PALLET_INDEX, CALL_INDEX", "mut rest")?
        }
        Some(InputKind::ViewFunction(prefix) | InputKind::Storage { prefix, hasher: _ }) => {
            let bytes: Vec<_> = prefix.iter().map(|byte| format!("0x{byte:02X}")).collect();
            let binding = if hasher.is_some() { "tail" } else { "mut rest" };
            write_wire_prefix(writer, &bytes.join(", "), binding)?;
        }
        Some(InputKind::Extension(_) | InputKind::RuntimeApi) | None => {
            writer.text("        let mut rest = output;\n")?
        }
    }
    if let Some(hasher) = hasher {
        writer.line(format_args!("        let (digest, encoded) = tail.split_at_mut_checked({}).ok_or(EncodeError::OutputTooSmall)?;\n", hasher.digest_len()))?;
        writer.text(
            "        let capacity = encoded.len();\n        let mut rest = &mut *encoded;\n",
        )?;
    }
    for member in &composite.members {
        let at = Statement { expression: format!("self.{}", member.name), indent: 2 };
        form::write_member(writer, &member.encoding, &at)?;
    }
    if let Some(hasher) = hasher {
        write_storage_digest(writer, hasher)?;
        writer.text("        Ok(remainder)\n")
    } else {
        writer.text("        Ok(rest)\n")
    }
}

/// Writes the digest preceding an encoded storage key part.
fn write_storage_digest(writer: &mut Source, hasher: StorageHasher) -> Result<(), RenderError> {
    writer.text("        let length = capacity.saturating_sub(rest.len());\n        let (key, remainder) = encoded.split_at_mut_checked(length).ok_or(EncodeError::OutputTooSmall)?;\n        let _: usize = ")?;
    writer.name(Reference::new(Root::Metadata, &["storage", "write_digest"]))?;
    writer.text("(key, ")?;
    writer.name(Reference::new(Root::Metadata, &["decode", "pallet", "StorageHasher"]))?;
    let variant = rust::storage::map::hasher_name(hasher);
    writer.line(format_args!("::{variant}, digest).ok_or(EncodeError::OutputTooSmall)?;\n"))
}

/// Writes the two parts of one extension to caller-provided scratch.
fn write_extension(
    writer: &mut Source,
    dynamic: &Dynamic,
    layouts: &Layouts,
    composite: &Composite,
    maximum: [u32; 2],
) -> Result<(), RenderError> {
    let [value, implicit] = maximum;
    writer.line(format_args!("impl {} {{\n", composite.path.name))?;
    let parts = [("value", value), ("implicit", implicit)];
    let site = Site { root: Root::Local, current: &composite.path.module };
    let mut wrote_part = false;
    for (part, bound) in parts {
        if bound != 0 {
            if wrote_part {
                writer.text("\n")?;
            }
            let member = extension_member(composite, part)?;
            extension_part(writer, dynamic, layouts, member, &site, bound)?;
            wrote_part = true;
        }
    }
    if wrote_part {
        writer.text("\n")?;
    }
    writer.doc(
        "    ",
        "///",
        "Writes the explicit and implicit encodings to scratch and returns their lengths.",
    )?;
    let receiver = if composite.layout.iter().all(|&(size, _)| size <= MAX_COPY_RECEIVER_BYTES) {
        "self"
    } else {
        "&self"
    };
    writer.line(format_args!(
        "    pub fn encode({receiver}, value_output: &mut [u8; {value}], implicit_output: &mut [u8; {implicit}]) -> Result<[usize; 2], "
    ))?;
    writer.name(input(Root::Local, "EncodeError"))?;
    writer.text("> {\n")?;
    for (part, bound) in parts {
        if bound == 0 {
            writer.line(format_args!(
                "        let _: &mut [u8; 0] = {part}_output;\n        let {part}_len = 0;\n"
            ))?;
        } else {
            let member = extension_member(composite, part)?;
            let argument = part_argument(member, bound, &format!("self.{part}"));
            writer.line(format_args!(
                "        let {part}_len = Self::encode_{part}({argument}, {part}_output)?;\n"
            ))?;
        }
    }
    writer.text("        Ok([value_len, implicit_len])\n    }\n}\n\n")
}

/// Returns the extension member named `part`.
fn extension_member<'field>(
    composite: &'field Composite,
    part: &str,
) -> Result<&'field Member, RenderError> {
    composite.members.iter().find(|field| field.source == part).ok_or(RenderError::Malformed)
}

/// Spells the native encoder argument of a selected extension field.
pub(crate) fn part_argument(member: &Member, bound: u32, value: &str) -> String {
    if !borrow_implicit(&member.source, bound) {
        return String::from(value);
    }
    if matches!(member.encoding, Encoding::Optional(_)) {
        return format!("{value}.as_ref()");
    }
    format!("&{value}")
}

/// Returns whether a large implicit extension value travels by reference.
fn borrow_implicit(part: &str, bound: u32) -> bool {
    part == "implicit" && bound > MAX_COPY_RECEIVER_BYTES
}

/// Writes the wire encoder for one part of a transaction extension.
fn extension_part(
    writer: &mut Source,
    dynamic: &Dynamic,
    layouts: &Layouts,
    member: &Member,
    site: &Site<'_>,
    bound: u32,
) -> Result<(), RenderError> {
    let part = &member.source;
    let meaning = if part == "value" { "explicit" } else { "implicit" };
    let borrowed = borrow_implicit(part, bound);
    writer.line(format_args!(
        "    /// Writes the {meaning} SCALE encoding.\n    pub fn encode_{part}({part}: "
    ))?;
    let expression = match (&member.encoding, borrowed) {
        (Encoding::Optional(form), true) => {
            writer.text("Option<&")?;
            write_type(writer, dynamic, layouts, form, site, Depth::ROOT)?;
            writer.text(">")?;
            format!("{part}.copied()")
        }
        (Encoding::Value(form), true) => {
            writer.text("&")?;
            write_type(writer, dynamic, layouts, form, site, Depth::ROOT)?;
            format!("*{part}")
        }
        (_, false) => {
            write_member_type(writer, dynamic, layouts, &member.encoding, site)?;
            part.clone()
        }
    };
    writer.line(format_args!(", output: &mut [u8; {bound}]) -> Result<usize, "))?;
    writer.name(input(Root::Local, "EncodeError"))?;
    writer.text("> {\n        let capacity = output.len();\n        let mut rest = output.as_mut_slice();\n")?;
    let at = Statement { expression, indent: 2 };
    if form::needs_check(dynamic, &member.encoding, Depth::ROOT)? {
        form::check_member(writer, dynamic, &member.encoding, &at)?;
    }
    form::write_member(writer, &member.encoding, &at)?;
    writer.text("        Ok(capacity.saturating_sub(rest.len()))\n    }\n")
}

/// Writes the operation prefix before any of its fields.
fn write_wire_prefix(writer: &mut Source, bytes: &str, binding: &str) -> Result<(), RenderError> {
    writer.line(format_args!("        let {binding} = "))?;
    helper(writer, "write_bytes")?;
    writer.line(format_args!("(&[{bytes}], output)?;\n"))
}

/// Writes the name of the `input` module's function `name` into `writer`.
fn helper(writer: &mut Source, name: &str) -> Result<(), RenderError> {
    writer.name(Reference::new(Root::Local, &[INPUT]))?;
    writer.line(format_args!("::{name}"))
}

/// Returns the function of the `input` module that checks `element`, when it is a `bool` or a
/// `char`.
pub const fn checked(element: &Element) -> Option<(&'static str, &'static str)> {
    match *element {
        Element::Scalar(Scalar::Bool) => Some(("check_bool", "bool")),
        Element::Scalar(Scalar::Char) => Some(("check_char", "char")),
        Element::Scalar(_) | Element::Layout(_) => None,
    }
}
