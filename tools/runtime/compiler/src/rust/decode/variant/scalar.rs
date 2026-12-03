//! Owned variants with a common fixed-width integer payload.

use metadata::registry::variant::{self, Variants};
use metadata::registry::{TypeDef, TypeId};

use crate::header::layout::{Field, FieldType, Scalar, Struct};
use crate::model::Model;
use crate::rust::decode::variant::Variant;
use crate::rust::import::Root;
use crate::rust::naming::{self, ItemPath};
use crate::rust::source::{Package, Source};
use crate::rust::{self, RenderError, decode, layout, package};
use crate::{cast, growth, names};

/// The largest checked match in this scalar variant family.
const MAX_ARMS: u32 = 4;

/// A metadata tag with or without the common payload.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Arm {
    /// The metadata declaration of this tag.
    variant: Variant,
    /// Whether this tag reads the common fields.
    carries_fields: bool,
}

const _: () = assert!(size_of::<Arm>() == 64, "the SCALE tag and its payload presence");

/// An owned enum and the homogeneous C union behind its decoded tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Record {
    /// The native enum name and module.
    native: ItemPath,
    /// The C carrier name and module.
    foreign: ItemPath,
    /// The frozen C typedef.
    c_name: String,
    /// The scalar type of all fields and the field names in C order.
    payload: Payload,
    /// Every declared tag.
    arms: Vec<Arm>,
}

const _: () = assert!(size_of::<Record>() == 176, "the type names, common fields and arms");

impl Record {
    /// The native enum with its prefix reader.
    pub(crate) const fn native(&self) -> &ItemPath {
        &self.native
    }

    /// The initialized C tag and payload.
    pub(crate) const fn foreign(&self) -> &ItemPath {
        &self.foreign
    }

    /// The typedef of the decoded representation.
    pub(crate) fn c_name(&self) -> &str {
        &self.c_name
    }

    /// The size and alignment of the frozen C carrier.
    pub(crate) fn layout(&self) -> Result<(u32, u32), RenderError> {
        let width = u32::try_from(self.payload.fields.len())
            .map_err(|_failure| RenderError::SizeOverflow)?;
        let alignment = layout::scalar_bytes(self.payload.scalar);
        let words = width.checked_add(1).ok_or(RenderError::SizeOverflow)?;
        let bytes = words.checked_mul(alignment).ok_or(RenderError::SizeOverflow)?;
        Ok((bytes, alignment))
    }
}

/// The representation shared by every nonempty tag.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Payload {
    /// The common scalar of the fields.
    scalar: Scalar,
    /// The names of the fields in SCALE order.
    fields: Vec<String>,
}

const _: () = assert!(size_of::<Payload>() == 32, "the scalar and its field names");

/// Resolves the fields of each tag against the common C payload and the frozen union order.
pub(crate) fn lower(
    model: &Model<'_>,
    id: TypeId,
    carrier: &Struct,
    native: &ItemPath,
    foreign: ItemPath,
) -> Result<Option<Record>, RenderError> {
    let ty = model.require(id).map_err(RenderError::Model)?;
    let TypeDef::Variant(variants) = ty.source.type_def else { return Ok(None) };
    if variants.len() > MAX_ARMS {
        return Ok(None);
    }
    let [kind, value] = carrier.fields.as_slice() else { return Ok(None) };
    let FieldType::UnionFields(alternatives) = &value.ty else { return Ok(None) };
    if kind.name != "kind" || kind.ty != FieldType::Scalar(Scalar::U8) || kind.array_len.is_some() {
        return Ok(None);
    }
    if value.array_len.is_some() {
        return Ok(None);
    }
    let Some(payload) = common_payload(model, &variants, alternatives)? else {
        return Ok(None);
    };
    let mut arms = Vec::new();
    for variant in variants.iter() {
        let variant = variant.map_err(|_fault| RenderError::Malformed)?;
        let name = naming::variant_name(model, &carrier.source, &ty.path, &variant, &variants)?;
        let named = Variant { name, source: naming::text(variant.name), index: variant.index };
        let arm = Arm { variant: named, carries_fields: !variant.fields.is_empty() };
        growth::push(&mut arms, arm, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    Ok(Some(Record {
        native: native.clone(),
        foreign,
        c_name: carrier.name.clone(),
        payload,
        arms,
    }))
}

/// Matches the same integer fields of every nonempty arm.
fn common_payload(
    model: &Model<'_>,
    variants: &Variants<'_>,
    alternatives: &[Field],
) -> Result<Option<Payload>, RenderError> {
    let mut payload = None;
    let mut remaining = alternatives.iter();
    let mut fieldless = false;
    for variant in variants.iter() {
        let variant = variant.map_err(|_fault| RenderError::Malformed)?;
        if variant.fields.is_empty() {
            fieldless = true;
            continue;
        }
        let Some(alternative) = remaining.next() else { return Ok(None) };
        let FieldType::Fields(fields) = &alternative.ty else { return Ok(None) };
        if alternative.array_len.is_some()
            || alternative.source.as_deref() != Some(naming::text(variant.name).as_str())
        {
            return Ok(None);
        }
        let Some(current) = match_fields(model, &variant, fields)? else { return Ok(None) };
        if payload.as_ref().is_some_and(|previous| *previous != current) {
            return Ok(None);
        }
        payload = Some(current);
    }
    if remaining.next().is_some() || !fieldless {
        return Ok(None);
    }
    Ok(payload)
}

/// Checks that the SCALE payload and the C struct use the same naturally aligned integers.
fn match_fields(
    model: &Model<'_>,
    variant: &variant::Variant<'_>,
    fields: &[Field],
) -> Result<Option<Payload>, RenderError> {
    let count = cast::widen_u32_to_usize(variant.fields.len());
    if fields.len() != count || !(1..=2).contains(&count) {
        return Ok(None);
    }
    let Some(FieldType::Scalar(scalar @ (Scalar::U32 | Scalar::U64))) =
        fields.first().map(|field| &field.ty)
    else {
        return Ok(None);
    };
    let mut names = Vec::new();
    // reason: the field counts agree, and the C declaration preserves SCALE order.
    for (source, foreign) in variant.fields.iter().zip(fields) {
        let source = source.map_err(|_fault| RenderError::Malformed)?;
        let ty = model.require(source.ty).map_err(RenderError::Model)?;
        let name = source.name.unwrap_or(b"value");
        let matches_scale = matches!(ty.source.type_def, TypeDef::Primitive(primitive) if Scalar::of(primitive) == Some(*scalar));
        let matches_c = foreign.array_len.is_none() && foreign.ty == FieldType::Scalar(*scalar);
        if !matches_scale
            || !matches_c
            || names::c_field_identifier(name).map_err(RenderError::Name)? != foreign.name
        {
            return Ok(None);
        }
        growth::push(&mut names, naming::field_name(name)?, rust::MAX_ITEMS)
            .map_err(RenderError::Growth)?;
    }
    Ok(Some(Payload { scalar: *scalar, fields: names }))
}

/// Writes the native enum and its checked prefix reader.
pub(crate) fn write_native(package: &mut Package, record: &Record) -> Result<(), RenderError> {
    let name = &record.native.name;
    let description = format!("The SCALE variants of `{name}`.");
    package::registry_docs(package, &record.native.module, &description)?;
    let module = package.module(&record.native.module)?;
    if !module.locals.insert(name.clone()) {
        if module.locals.contains("read") && module.locals.insert(format!("{name}::read")) {
            let writer = &mut module.items;
            writer.text("\n")?;
            write_read(writer, record)?;
        }
        return Ok(());
    }
    let writer = &mut module.items;
    let ty = layout::scalar_type(record.payload.scalar);
    writer.doc("", "///", &description)?;
    writer
        .line(format_args!("#[derive(Debug, Clone, Copy, PartialEq, Eq)]\npub enum {name} {{\n"))?;
    for arm in &record.arms {
        let variant = &arm.variant;
        writer.doc("    ", "///", &format!("The upstream `{}` variant.", variant.source))?;
        if arm.carries_fields {
            writer.line(format_args!("    {} {{\n", variant.name))?;
            for field in &record.payload.fields {
                writer.doc("        ", "///", &format!("The upstream `{field}` field."))?;
                writer.line(format_args!("        {field}: {ty},\n"))?;
            }
            writer.text("    },\n")?;
        } else {
            writer.line(format_args!("    {},\n", variant.name))?;
        }
    }
    writer.text("}\n\n")?;
    write_read(writer, record)
}

/// Reads the tag, then the fields only for an inhabited payload arm.
fn write_read(writer: &mut Source, record: &Record) -> Result<(), RenderError> {
    let name = &record.native.name;
    writer.line(format_args!("impl {name} {{\n"))?;
    writer.doc("    ", "///", "Reads the SCALE tag and its payload.")?;
    writer.text("    pub fn read(input: &[u8]) -> Result<(Self, &[u8]), ")?;
    writer.name(decode::error(Root::Local))?;
    writer.text("> {\n        let (tag, rest) = ")?;
    decode::write_scalar(writer, Root::Local, Scalar::U8)?;
    writer.text("(input)?;\n        match tag {\n")?;
    for arm in &record.arms {
        let variant = &arm.variant;
        let tag = variant.index;
        let variant_name = &variant.name;
        if arm.carries_fields {
            writer.line(format_args!("            {tag} => {{\n"))?;
            for field in &record.payload.fields {
                writer.line(format_args!("                let ({field}, rest) = "))?;
                decode::write_scalar(writer, Root::Local, record.payload.scalar)?;
                writer.text("(rest)?;\n")?;
            }
            let fields = record.payload.fields.join(", ");
            writer.line(format_args!(
                "                Ok((Self::{variant_name} {{ {fields} }}, rest))\n            }}\n"
            ))?;
        } else {
            writer
                .line(format_args!("            {tag} => Ok((Self::{variant_name}, rest)),\n"))?;
        }
    }
    writer.text("            _ => Err(")?;
    writer.name(decode::error(Root::Local))?;
    writer.text("::InvalidTag),\n        }\n    }\n}\n")
}

/// Writes the initialized tag and homogeneous union represented by the C declaration.
pub(crate) fn write_carrier(package: &mut Package, record: &Record) -> Result<(), RenderError> {
    let module = package.module(&record.foreign.module)?;
    module.doc = format!("The C layout `{}`.", record.c_name);
    let name = &record.foreign.name;
    if !module.locals.insert(name.clone()) {
        return Ok(());
    }
    let writer = &mut module.items;
    let count = record.payload.fields.len();
    let (size, align) = record.layout()?;
    let gap = align.saturating_sub(1);
    let ty = layout::scalar_type(record.payload.scalar);
    writer.doc("", "///", &format!("The frozen C carrier `{}`.", record.c_name))?;
    writer.line(format_args!("#[repr(C)]\npub struct {name} {{\n    /// The SCALE tag.\n    pub kind: u8,\n    /// The initialized alignment bytes.\n    pub padding: [u8; {gap}],\n    /// The payload in C field order, zero when inactive.\n    pub value: [{ty}; {count}],\n}}\n\n"))?;
    let layout_assertion = format!(
        "const _: () = assert!(size_of::<{name}>() == {size} && align_of::<{name}>() == {align} && core::mem::offset_of!({name}, value) == {align}, \"the C tag and aligned payload\");\n\n"
    );
    writer.text(&layout_assertion)?;
    write_conversion(writer, record, gap)
}

/// Converts one fully decoded value to the initialized C tag and payload.
fn write_conversion(writer: &mut Source, record: &Record, gap: u32) -> Result<(), RenderError> {
    let native = record.native.reference(Root::Interface);
    writer.text("impl From<")?;
    writer.name(native.clone())?;
    writer.line(format_args!("> for {} {{\n    fn from(decoded: ", record.foreign.name))?;
    writer.name(native.clone())?;
    writer.text(") -> Self {\n        let (kind, value) = match decoded {\n")?;
    let fields = record.payload.fields.join(", ");
    for arm in &record.arms {
        let name = &arm.variant.name;
        let tag = arm.variant.index;
        writer.text("            ")?;
        writer.name(native.clone())?;
        if arm.carries_fields {
            writer.line(format_args!("::{name} {{ {fields} }} => ({tag}, [{fields}]),\n"))?;
        } else {
            writer.line(format_args!(
                "::{name} => ({tag}, [0; {}]),\n",
                record.payload.fields.len()
            ))?;
        }
    }
    writer.line(format_args!(
        "        }};\n        Self {{ kind, padding: [0; {gap}], value }}\n    }}\n}}\n"
    ))
}
