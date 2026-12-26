//! Sequence views lowered from the C cursor declarations and their scale-info definitions.

extern crate alloc;

use alloc::collections::BTreeMap;

use metadata::registry::TypeDef;

use crate::header::Target;
use crate::header::function::{Declaration, Function};
use crate::header::layout::{Scalar, Struct, View};
use crate::model::{Model, Type};
use crate::names::{self, DefinitionKind, TypeName};
use crate::rust::import::Reference;
use crate::rust::layout::{Element, Layouts, Place};
use crate::rust::naming::{self, ItemPath};
use crate::rust::{self, RenderError, member};
use crate::{cast, growth};

pub mod borrowed;
pub mod compact;
pub mod export;
pub mod native;
pub mod output;
pub mod record;
pub mod uninhabited;
pub mod variant;

/// The module of sequence cursor exports.
pub const SEQUENCE: &str = "sequence";

/// A typed C sequence cursor and the layout of the item it decodes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sequence {
    /// The module of its next export, relative to the sequence module.
    pub module: String,
    /// The C function that advances the cursor.
    pub function: String,
    /// The C declaration the cursor mirrors.
    pub c_name: String,
    /// The upstream site of the sequence.
    pub source: String,
    /// The type tag encoded in the cursor.
    pub tag: u32,
    /// The count the cursor must hold when it walks an array.
    pub length: Option<u32>,
    /// What one item decodes to.
    pub item: Item,
}

/// What an item decoder reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    /// The item's encoding has a fixed size.
    Fixed(Element),
    /// The item is a compact unsigned integer.
    Compact(Box<compact::Compact>),
    /// The item borrows bytes from its encoded sequence.
    Borrowed(borrowed::Borrowed),
    /// The item is a tagged byte payload.
    Variant(variant::Variant),
    /// The item is a record that borrows its encoded fields.
    Record(Box<rust::decode::variant::event::record::Record>),
    /// The item is a tagged record that borrows its encoded fields.
    Tagged(Box<rust::decode::variant::event::tagged::Tagged>),
    /// The item reuses an owned record reader and projection.
    Owned(Box<OwnedItem>),
    /// The item is a counted sequence with an admitted child reader.
    Nested(Box<rust::decode::variant::event::borrowed::Borrowed>),
    /// The element type has no values, with the C storage extent on each word width.
    Uninhabited(uninhabited::Storage),
}

/// A previously admitted owned result used as a sequence item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnedItem {
    /// The native prefix reader's type.
    native: Reference,
    /// The C type receiving the decoded item.
    mirror: Reference,
}

impl OwnedItem {
    /// Names the two declarations of a record already emitted for a result.
    pub(crate) const fn new(native: Reference, mirror: Reference) -> Self {
        Self { native, mirror }
    }

    /// Names the native type and its prefix reader.
    pub(crate) fn native(&self) -> Reference {
        self.native.clone()
    }

    /// Names the initialized C carrier.
    pub(crate) fn mirror(&self) -> Reference {
        self.mirror.clone()
    }
}

impl Item {
    /// Returns the fixed layout held by the item, if any.
    pub const fn layout(&self) -> Option<usize> {
        let element = match self {
            Self::Fixed(element) => element,
            Self::Compact(compact) => compact.element(),
            Self::Borrowed(_)
            | Self::Variant(_)
            | Self::Record(_)
            | Self::Tagged(_)
            | Self::Nested(_)
            | Self::Owned(_)
            | Self::Uninhabited(_) => {
                return None;
            }
        };
        match element {
            Element::Scalar(_) => None,
            Element::Layout(index) => Some(*index),
        }
    }
}

/// Indexed C declarations used while lowering sequence item layouts.
struct Declarations<'target> {
    /// Function declarations indexed by C symbol name.
    functions: BTreeMap<&'target str, &'target Function>,
    /// Struct declarations indexed by C typedef name.
    structs: BTreeMap<&'target str, &'target Struct>,
}

impl<'target> Declarations<'target> {
    /// Builds name indices over `declarations`.
    fn new(declarations: &'target [Declaration]) -> Self {
        let mut functions = BTreeMap::new();
        let mut structs = BTreeMap::new();
        for declaration in declarations {
            match declaration {
                Declaration::Function(function) => {
                    let _: Option<&Function> = functions.insert(function.name.as_str(), function);
                }
                Declaration::Struct(record) => {
                    let _: Option<&Struct> = structs.insert(record.name.as_str(), record);
                }
            }
        }
        Self { functions, structs }
    }
}

/// Lowers the cursors of `target` whose items have an admitted layout in `model`.
pub fn lower(
    model: &Model<'_>,
    target: &Target<'_>,
    layouts: &mut Layouts,
    outputs: Option<&output::Outputs>,
) -> Result<Vec<Sequence>, RenderError> {
    let declarations = Declarations::new(&target.declarations);
    let mut sequences = Vec::new();
    for view in &target.view_types {
        let Some(cursor) = &view.view else { continue };
        let index = view.type_index.ok_or(RenderError::Malformed)?;
        let ty = model.types.get(cast::widen_u32_to_usize(index)).ok_or(RenderError::Malformed)?;
        if ty.recursive {
            continue;
        }
        let (child, length) = match ty.source.type_def {
            TypeDef::Sequence(child) => (child, None),
            TypeDef::Array { len, ty: child } => (child, Some(len)),
            TypeDef::BitSequence(_)
            | TypeDef::Compact(_)
            | TypeDef::Composite(_)
            | TypeDef::Primitive(_)
            | TypeDef::Tuple(_)
            | TypeDef::Variant(_) => continue,
        };
        let child = model.type_by_id(child).ok_or(RenderError::Malformed)?;
        let Some(item) = lower_item(model, target, &declarations, layouts, cursor, child, outputs)?
        else {
            continue;
        };
        let sequence = sequence(target, view, cursor, index, length, item)?;
        growth::push(&mut sequences, sequence, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    Ok(sequences)
}

/// Names the cursor for an admitted item.
fn sequence(
    target: &Target<'_>,
    view: &Struct,
    cursor: &View,
    index: u32,
    length: Option<u32>,
    item: Item,
) -> Result<Sequence, RenderError> {
    let stem = cursor
        .next_function
        .strip_prefix(target.runtime_name.file_stem.as_str())
        .and_then(|name| name.strip_prefix('_'))
        .and_then(|name| name.strip_suffix("_cursor_next"))
        .ok_or(RenderError::Malformed)?;
    Ok(Sequence {
        module: naming::module_name(stem.as_bytes())?,
        function: cursor.next_function.clone(),
        c_name: view.name.clone(),
        source: view.source.clone(),
        tag: tag(index)?,
        length,
        item,
    })
}

/// Lowers a supported item whose output has no unspecified padding.
fn lower_item(
    model: &Model<'_>,
    target: &Target<'_>,
    declarations: &Declarations<'_>,
    layouts: &mut Layouts,
    cursor: &View,
    child: &Type<'_>,
    outputs: Option<&output::Outputs>,
) -> Result<Option<Item>, RenderError> {
    if matches!(child.source.type_def, TypeDef::Compact(_)) {
        return Ok(compact::lower(target, layouts, cursor)?
            .map(|compact| Item::Compact(Box::new(compact))));
    }
    if !child.inhabited {
        return uninhabited::lower(target, layouts, cursor);
    }
    let Some(bytes) = child.fixed_size else {
        if let Some(module) =
            outputs.and_then(|outputs| outputs.payload_module(child.source.type_id))
        {
            return Ok(variant::lower(model, target, cursor, child.source.type_id, module)?
                .map(Item::Variant));
        }
        return Ok(borrowed::lower(model, target, cursor, child)?.map(Item::Borrowed));
    };
    if bytes == 0 {
        return Ok(None);
    }
    let element = item_layout(model, target, declarations, layouts, cursor, child, bytes)?;
    Ok(Some(Item::Fixed(element)))
}

/// Returns the layout of one fixed item.
fn item_layout(
    model: &Model<'_>,
    target: &Target<'_>,
    declarations: &Declarations<'_>,
    layouts: &mut Layouts,
    cursor: &View,
    child: &Type<'_>,
    bytes: u32,
) -> Result<Element, RenderError> {
    let item = declarations.functions.get(cursor.next_function.as_str()).and_then(|function| {
        function.parameters.iter().find(|parameter| parameter.name == "out_item")
    });
    let item = item.ok_or(RenderError::Malformed)?.type_name.as_str();
    if let Some(index) = layouts.index(item) {
        return Ok(Element::Layout(index));
    }
    if let TypeDef::Primitive(primitive) = child.source.type_def
        && let Some(scalar) = Scalar::of(primitive)
        && item == scalar.c_name()
    {
        return Ok(Element::Scalar(scalar));
    }
    let declaration = declarations.structs.get(item).copied().ok_or(RenderError::Malformed)?;
    let tail = cursor
        .base_snake
        .strip_prefix(target.runtime_name.file_stem.as_str())
        .and_then(|name| name.strip_prefix('_'))
        .ok_or(RenderError::Malformed)?;
    let path = ItemPath {
        module: vec![String::from(SEQUENCE), naming::module_name(tail.as_bytes())?],
        name: carrier_name(target, cursor)?,
    };
    let child = child.source.type_id;
    let members = member::carrier(model, child)?;
    let place = Place {
        path,
        source: format!("an item of the sequence `{}`", declaration.source),
        c_name: String::from(item),
    };
    layouts.declare(place, &declaration.fields, Some(bytes), &members).map(Element::Layout)
}

/// Returns a positional name for an anonymous item carrier.
fn carrier_name(target: &Target<'_>, cursor: &View) -> Result<String, RenderError> {
    let stem = cursor
        .base_pascal
        .strip_prefix(&target.runtime_name.type_prefix)
        .ok_or(RenderError::Malformed)?;
    let position = stem.strip_suffix("Value").unwrap_or(stem);
    let name = if position.is_empty() { stem } else { position };
    let request = TypeName { path: &[name.as_bytes()], kind: DefinitionKind::Composite };
    names::rust_types(&[request])
        .map_err(RenderError::RustName)?
        .pop()
        .ok_or(RenderError::Malformed)
}

/// Returns the nonzero tag of the sequence type at this model index.
pub(crate) fn tag(index: u32) -> Result<u32, RenderError> {
    index.checked_add(1).ok_or(RenderError::SizeOverflow)
}
