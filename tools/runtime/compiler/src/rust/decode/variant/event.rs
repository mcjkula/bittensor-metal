//! Pallet events with admitted variant fields.

use metadata::depth::Depth;
use metadata::registry::TypeId;

use crate::growth;
use crate::header::layout::{Field, FieldType, Scalar, Struct};
use crate::header::{Output, Target};
use crate::model::operation::OperationKind;
use crate::rust::decode::variant::event::distinct::Alternatives;
use crate::rust::decode::variant::event::payload::Payload;
use crate::rust::decode::variant::{self, Variant};
use crate::rust::import::{Reference, Root};
use crate::rust::layout::Layouts;
use crate::rust::source::{Package, Source};
use crate::rust::{self, RenderError, decode, export, naming};

pub mod borrowed;
mod distinct;
pub(crate) mod geometry;
mod large;
pub mod outer;
mod payload;
pub mod record;
pub mod result;
pub mod tagged;
pub(crate) mod text;
mod tuple;

pub(crate) use payload::Lower;

/// The events of the generated runtime.
const EVENTS: &str = "events";

/// A generated event decoder and its C export.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// The metadata type of this pallet's event.
    id: TypeId,
    /// The pallet that owns the event.
    pallet: String,
    /// The decoder's module.
    module: Vec<String>,
    /// The distinct named variants.
    variants: Vec<Variant>,
    /// The resolved C payloads.
    payload: EventPayload,
    /// The frozen C declaration and symbol.
    output: Output,
}

/// The fixed payload forms of an event.
#[derive(Debug, Clone, PartialEq, Eq)]
enum EventPayload {
    /// Every variant has the same fields.
    Shared(Payload),
    /// Each variant has its own fields or no fields.
    Distinct(Vec<Option<Payload>>),
}

impl Event {
    /// Adds the fixed layouts used by this event's readers.
    pub(crate) fn layouts(&self, output: &mut Vec<usize>) -> Result<(), RenderError> {
        match &self.payload {
            EventPayload::Shared(payload) => payload.layouts(output),
            EventPayload::Distinct(payloads) => {
                for payload in payloads.iter().flatten() {
                    payload.layouts(output)?;
                }
                Ok(())
            }
        }
    }

    /// Reports whether this event borrows an admitted cursor of `name`.
    pub(crate) fn borrows(&self, name: &str) -> bool {
        match &self.payload {
            EventPayload::Shared(_) => false,
            EventPayload::Distinct(payloads) => {
                payloads.iter().flatten().any(|payload| payload.borrows(name))
            }
        }
    }

    /// Returns the C export function name.
    pub(crate) fn function(&self) -> &str {
        &self.output.function
    }

    /// Names an item of this pallet's generated event module.
    fn reference(&self, root: Root, name: &str) -> Reference {
        let mut path = self.module.clone();
        path.push(String::from(name));
        Reference { root, path }
    }

    /// Names this event's native variants and the C carrier.
    fn alternatives<'source>(
        &'source self,
        payloads: &'source [Option<Payload>],
    ) -> Alternatives<'source> {
        Alternatives {
            module: &self.module,
            name: "Event",
            mirror: "EventRecord",
            variants: &self.variants,
            payloads,
        }
    }
}

/// Lowers pallet events whose variant fields have fixed C layouts.
pub(crate) fn lower(lower: &Lower<'_, '_>, target: &Target<'_>) -> Result<Vec<Event>, RenderError> {
    let mut events = Vec::new();
    // reason: the C target names the operations of this same admitted model in order.
    for (operation, named) in lower.model.operations.iter().zip(&target.operations) {
        if operation.kind() != OperationKind::Event {
            continue;
        }
        let id = operation.output().ok_or(RenderError::Malformed)?;
        let output = named.output.as_ref().ok_or(RenderError::Malformed)?;
        let carrier = target
            .view_types
            .iter()
            .find(|view| view.name == output.ty)
            .ok_or(RenderError::Malformed)?;
        let Some((payload, variants)) = fields(lower, id, carrier)? else { continue };
        let event = Event {
            id,
            pallet: naming::text(operation.name.namespace),
            module: vec![String::from(EVENTS), naming::module_name(operation.name.namespace)?],
            variants,
            payload,
            output: output.clone(),
        };
        growth::push(&mut events, event, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    Ok(events)
}

/// Returns the shared payload of the entire C union and the matching metadata tags.
fn fields(
    lower: &Lower<'_, '_>,
    id: TypeId,
    carrier: &Struct,
) -> Result<Option<(EventPayload, Vec<Variant>)>, RenderError> {
    let Some(tagged::VariantPayloads { payloads, variants }) =
        tagged::variants(lower, id, carrier, Depth::ROOT)?
    else {
        return Ok(None);
    };
    let payload = match payloads.as_slice() {
        [Some(first), rest @ ..]
            if first.is_padding_free() && rest.iter().all(|item| item.as_ref() == Some(first)) =>
        {
            EventPayload::Shared(first.clone())
        }
        _ => EventPayload::Distinct(payloads),
    };
    Ok(Some((payload, variants)))
}

/// Returns the alternatives of a C tag-and-union carrier.
fn alternatives(carrier: &Struct) -> Option<&[Field]> {
    let [kind, value] = carrier.fields.as_slice() else { return None };
    if !is_tag(kind) || value.array_len.is_some() {
        return None;
    }
    let FieldType::UnionFields(alternatives) = &value.ty else { return None };
    Some(alternatives)
}

/// Checks the C representation of a variant tag.
fn is_tag(field: &Field) -> bool {
    field.name == "kind" && field.ty == FieldType::Scalar(Scalar::U8) && field.array_len.is_none()
}

/// Writes the native event and decoder for each supported pallet.
pub fn write_interface(
    package: &mut Package,
    layouts: &Layouts,
    events: &[Event],
) -> Result<(), RenderError> {
    for event in events {
        match &event.payload {
            EventPayload::Shared(payload) => payload.write_interface(package, layouts)?,
            EventPayload::Distinct(payloads) => {
                for payload in payloads.iter().flatten() {
                    payload.write_interface(package, layouts)?;
                }
            }
        }
        let module = module(package, event)?;
        let _: bool = module.locals.insert(String::from("Event"));
        let _: bool = module.locals.insert(String::from("decode"));
        let _: bool = module.locals.insert(String::from("read"));
        match &event.payload {
            EventPayload::Shared(payload) => {
                let _: bool = module.locals.insert(String::from("Kind"));
                let writer = &mut module.items;
                let doc = format!("The SCALE event tags of `{}`.", event.pallet);
                variant::write_kind(writer, "Kind", &event.pallet, &doc, &event.variants)?;
                write_shared(writer, event, payload, layouts)?;
            }
            EventPayload::Distinct(payloads) => {
                let alternatives = event.alternatives(payloads);
                let doc = format!("The events of the `{}` pallet.", event.pallet);
                if large::partitioned(&alternatives) {
                    let ranges = large::write_types(package, &alternatives, layouts, &doc)?;
                    let writer = &mut package.module(alternatives.module)?.items;
                    distinct::write_complete(writer, &alternatives)?;
                    large::write_selector(writer, &alternatives, &ranges, "pub ")?;
                } else {
                    let writer = &mut module.items;
                    distinct::write_native(writer, &alternatives, layouts, &doc)?;
                    distinct::write_complete(writer, &alternatives)?;
                    distinct::read_variants(writer, &alternatives, layouts, "pub ")?;
                }
            }
        }
    }
    Ok(())
}

/// Writes the layout shared by all event variants and its complete SCALE decoder.
fn write_shared(
    writer: &mut Source,
    event: &Event,
    payload: &Payload,
    layouts: &Layouts,
) -> Result<(), RenderError> {
    let align = payload.align;
    let size = payload.size.add(align)?;
    let padding = align.subtract(geometry::Extent::ONE)?;
    writer.doc("", "///", &format!("The events of the `{}` pallet.", event.pallet))?;
    writer.text("#[derive(Debug, Clone, Copy, PartialEq, Eq)]\n#[repr(C)]\npub struct Event {\n    /// The event variant.\n    pub kind: Kind,\n")?;
    if !padding.is_zero() {
        writer.doc("    ", "///", "The initialized bytes before the aligned event fields.")?;
        writer.line(format_args!("    pub padding: [u8; {padding}],\n"))?;
    }
    for field in &payload.fields {
        let name = field.name();
        writer.doc("    ", "///", &format!("The `{name}` field of the selected event."))?;
        writer.line(format_args!("    pub {name}: "))?;
        field.write_type(writer, layouts, Root::Local)?;
        writer.text(",\n")?;
    }
    writer.line(format_args!("}}\n\nconst _: () = assert!(size_of::<Event>() == {size} && align_of::<Event>() == {align}, \"the tag and the common C payload\");\n\n"))?;
    writer.doc("", "///", "Decodes the complete SCALE event.")?;
    writer.text("pub fn decode(encoded: &[u8]) -> Result<Event, ")?;
    writer.name(decode::error(Root::Local))?;
    writer.text("> {\n    ")?;
    writer.name(Reference::new(Root::Local, &["fixed", "complete"]))?;
    writer.text("(encoded, read)\n}\n\n")?;
    writer.doc("", "///", "Reads one event from the front of the SCALE encoding.")?;
    writer.text("pub fn read(input: &[u8]) -> Result<(Event, &[u8]), ")?;
    writer.name(decode::error(Root::Local))?;
    writer.text("> {\n    let (kind, rest) = Kind::read(input)?;\n")?;
    for field in &payload.fields {
        field.write_read(writer, layouts, "    ")?;
    }
    writer.text("    Ok((Event { kind, ")?;
    if !padding.is_zero() {
        writer.line(format_args!("padding: [0; {padding}], "))?;
    }
    let names: Vec<_> = payload.fields.iter().map(payload::Field::name).collect();
    writer.line(format_args!("{} }}, rest))\n}}\n", names.join(", ")))
}

/// Returns the pallet module and documents its scope.
fn module<'package>(
    package: &'package mut Package,
    event: &Event,
) -> Result<&'package mut rust::source::Module, RenderError> {
    package.module(&[String::from(EVENTS)])?.doc = String::from("Pallet event decoders.");
    let module = package.module(&event.module)?;
    module.doc = format!("The events of the `{}` pallet.", event.pallet);
    Ok(module)
}

/// Writes the frozen C decoder of each supported event.
pub fn write_exports(
    package: &mut Package,
    events: &[Event],
    layouts: &Layouts,
) -> Result<(), RenderError> {
    for event in events {
        if let EventPayload::Distinct(payloads) = &event.payload {
            for payload in payloads.iter().flatten() {
                payload.write_mirrors(package, layouts)?;
            }
        }
        let _: &mut rust::source::Module = module(package, event)?;
        let shared = match &event.payload {
            EventPayload::Shared(_) => true,
            EventPayload::Distinct(payloads) => {
                distinct::write_carrier(package, &event.alternatives(payloads), layouts)?;
                false
            }
        };
        let module = package.module(&event.module)?;
        let _: bool = module.locals.insert(event.output.function.clone());
        let writer = &mut module.items;
        writer.doc("", "///", &format!("Decodes the complete SCALE event of the `{}` pallet.\n\n# Safety\n\nA non-null nonempty input is valid for a read. A non-null destination holds one writable event.", event.pallet))?;
        let mut ty = Source::EMPTY;
        if shared {
            ty.name(event.reference(Root::Interface, "Event"))?;
        } else {
            ty.text("EventRecord")?;
        }
        writer.line(format_args!(
            "#[unsafe(no_mangle)]\npub unsafe extern \"C\" fn {}(encoded: ",
            event.output.function
        ))?;
        writer.name(Reference::new(Root::CInterface, &["slice", "Slice"]))?;
        writer.text(", output_value: ")?;
        export::write_pointer(writer, &ty)?;
        writer.text(") -> ")?;
        writer.name(export::status())?;
        writer.text(" {\n")?;
        export::write_safety(writer, &[" the caller lends the input and the writable event."])?;
        writer.text("    ")?;
        writer.name(Reference::new(Root::Local, &["status", "from_result"]))?;
        let decoder = event.reference(Root::Interface, "decode");
        if !shared {
            writer.text("(unsafe { decode_output(encoded, output_value) })\n}\n\n")?;
            writer.doc("", "///", "Admits the destination and decodes the event.\n\n# Safety\n\nThe caller lends the input and writable event.")?;
            writer.text("unsafe fn decode_output(encoded: ")?;
            writer.name(Reference::new(Root::CInterface, &["slice", "Slice"]))?;
            writer.text(", output_value: ")?;
            export::write_pointer(writer, &ty)?;
            writer.text(") -> Result<(), ")?;
            writer.name(export::status())?;
            writer.text("> {\n")?;
            export::write_safety(writer, &[" the caller lends the input and the writable event."])?;
            writer.text("    unsafe { ")?;
            writer.name(Reference::new(Root::Local, &[decode::export::DECODE, "read_layout"]))?;
            writer.text("(encoded, output_value, |input| ")?;
            writer.name(decoder)?;
            writer.text("(input).map(EventRecord::from)) }\n}\n")?;
        } else {
            writer.text("(unsafe { ")?;
            writer.name(Reference::new(Root::Local, &[decode::export::DECODE, "read_layout"]))?;
            writer.text("(encoded, output_value, ")?;
            writer.name(decoder)?;
            writer.text(") })\n}\n")?;
        }
    }
    Ok(())
}
