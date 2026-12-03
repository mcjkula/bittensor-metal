//! Counted fields with an existing typed cursor or metadata reader.

use metadata::depth::Depth;
use metadata::registry::{TypeDef, TypeId};

use crate::header::layout::{FieldType, Struct};
use crate::model::Model;
use crate::rust::import::{Reference, Root};
use crate::rust::sequence::{self, Item, Sequence, output};
use crate::rust::source::{Package, Source};
use crate::rust::{self, RenderError};

/// A cursor over a counted field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Borrowed {
    /// The frozen cursor declaration.
    c_name: String,
    /// The reader of the sequence's encoded span.
    reader: Reader,
    /// The tag of the cursor in the C interface.
    tag: u32,
}

/// How the borrowed sequence is validated.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Reader {
    /// The module of an existing typed sequence.
    Typed(String),
    /// The shared static metadata registry containing a sequence of the same items.
    Registry { root: TypeId, depth: Depth },
}

impl Borrowed {
    /// Finds the existing counted cursor for this exact C and metadata field.
    pub(crate) fn lower(
        model: &Model<'_>,
        views: &[Struct],
        sequences: &[Sequence],
        name: &str,
        id: TypeId,
    ) -> Result<Option<Self>, RenderError> {
        let mut ty = model.require(id).map_err(RenderError::Model)?;
        let Some(mut view) = views.iter().find(|view| view.name == name) else { return Ok(None) };
        let mut depth = Depth::ROOT;
        // Bound: each pass descends one nesting level until MAX_TYPE_NESTING or a cursor.
        while !output::is_cursor(view) {
            let [field] = view.fields.as_slice() else { return Ok(None) };
            let FieldType::Named(nested_name) = &field.ty else { return Ok(None) };
            if field.name != "value" || field.array_len.is_some() || ty.recursive {
                return Ok(None);
            }
            let Some(inner) = output::single_field(ty)? else { return Ok(None) };
            let Some(nested) = views.iter().find(|candidate| candidate.name == *nested_name) else {
                return Ok(None);
            };
            depth = depth.descend().map_err(rust::too_deep)?;
            ty = model.require(inner).map_err(RenderError::Model)?;
            view = nested;
        }
        let Some(sequence) = sequences.iter().find(|sequence| sequence.c_name == view.name) else {
            return Ok(None);
        };
        if !matches!(
            sequence.item,
            Item::Fixed(_)
                | Item::Compact(_)
                | Item::Record(_)
                | Item::Tagged(_)
                | Item::Nested(_)
                | Item::Owned(_)
                | Item::Borrowed(sequence::borrowed::Borrowed::Bytes(_))
                | Item::Variant(_)
        ) {
            return Ok(None);
        }
        if !matches!(ty.source.type_def, TypeDef::Sequence(_) | TypeDef::Array { len: _, ty: _ })
            || view.type_index != model.type_index(ty.source.type_id)
        {
            return Ok(None);
        }
        Ok(Some(Self {
            c_name: view.name.clone(),
            reader: Reader::Typed(sequence.module.clone()),
            tag: sequence.tag,
        }))
    }

    /// Finds a compatible registry for an `EventRecord` sequence and derives its own cursor tag.
    pub(crate) fn lower_event_records(
        model: &Model<'_>,
        views: &[Struct],
        outputs: &output::Outputs,
        name: &str,
        id: TypeId,
        depth: Depth,
    ) -> Result<Option<Self>, RenderError> {
        let ty = model.require(id).map_err(RenderError::Model)?;
        let TypeDef::Sequence(item) = ty.source.type_def else { return Ok(None) };
        let child = model.require(item).map_err(RenderError::Model)?;
        if child.path.as_slice() != [b"frame_system".as_slice(), b"EventRecord"] {
            return Ok(None);
        }
        let index = model.type_index(id).ok_or(RenderError::Malformed)?;
        let Some(view) = views.iter().find(|view| view.name == name) else { return Ok(None) };
        if !output::is_cursor(view) || view.type_index != Some(index) {
            return Ok(None);
        }
        let Some(root) = outputs.sequence_registry(model, item) else { return Ok(None) };
        let reader = Reader::Registry { root, depth };
        Ok(Some(Self { c_name: String::from(name), reader, tag: sequence::tag(index)? }))
    }

    /// Returns the name of the existing C declaration.
    pub(crate) fn c_name(&self) -> &str {
        &self.c_name
    }

    /// Emits the shared prefix reader if this cursor uses the metadata walker.
    pub(crate) fn write_interface(&self, package: &mut Package) -> Result<(), RenderError> {
        if matches!(self.reader, Reader::Registry { root: _, depth: _ }) {
            output::emit::require_field(package)?;
        }
        Ok(())
    }

    /// Names the typed Rust cursor.
    pub(crate) fn native(&self, root: Root) -> Reference {
        match &self.reader {
            Reader::Typed(module) => Reference::new(root, &[sequence::SEQUENCE, module, "Cursor"]),
            Reader::Registry { root: _, depth: _ } => {
                Reference::new(root, &[sequence::SEQUENCE, "output", "DecodedSequence"])
            }
        }
    }

    /// Writes the appropriate prefix reader for a sequence field.
    pub(crate) fn write_read(&self, writer: &mut Source) -> Result<(), RenderError> {
        match &self.reader {
            Reader::Typed(_) => {
                writer.name(self.native(Root::Local))?;
                writer.text("::read_event(rest)?;\n")
            }
            Reader::Registry { root, depth } => {
                writer.name(Reference::new(
                    Root::Local,
                    &[sequence::SEQUENCE, "output", "read_field"],
                ))?;
                writer.text("(rest, &")?;
                writer.name(Reference::new(Root::Local, &["wire_registry", "REGISTRY"]))?;
                writer.text(", ")?;
                writer.name(Reference::new(Root::Metadata, &["registry", "TypeId"]))?;
                writer.line(format_args!("::new({}), {})?;\n", root.get(), depth.level()))
            }
        }
    }

    /// Writes the typed Rust cursor or the frozen C carrier.
    pub(crate) fn write_type(&self, writer: &mut Source, root: Root) -> Result<(), RenderError> {
        if root == Root::Local {
            writer.name(self.native(root))?;
            writer.text("<'input>")
        } else {
            writer.name(Reference::new(Root::Local, &[sequence::SEQUENCE, "Cursor"]))?;
            writer.line(format_args!("<{}>", self.tag))
        }
    }

    /// Writes the C carrier built from a fully admitted native cursor.
    pub(crate) fn write_value(&self, writer: &mut Source, name: &str) -> Result<(), RenderError> {
        writer.line(format_args!("{name}: "))?;
        self.write_projection(writer, name)?;
        writer.text(", ")
    }

    /// Writes the C cursor expression, including its borrowed bytes and tag.
    pub(crate) fn write_projection(
        &self,
        writer: &mut Source,
        name: &str,
    ) -> Result<(), RenderError> {
        writer.name(Reference::new(Root::Local, &[sequence::SEQUENCE, "Cursor"]))?;
        writer.line(format_args!("::<{}>::start_counted(&", self.tag))?;
        match &self.reader {
            Reader::Typed(_) => writer.line(format_args!("{name}.remaining())")),
            Reader::Registry { root: _, depth: _ } => {
                writer.line(format_args!("({name}.length, {name}.encoded))"))
            }
        }
    }
}
