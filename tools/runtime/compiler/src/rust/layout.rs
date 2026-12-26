//! The fixed layouts of the Rust target, each the `#[repr(C)]` twin of a C struct.
//!
//! A fixed type with a path takes the fields of its C declaration, and each anonymous struct among
//! them becomes a layout named for its position.
extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};

use metadata::depth::Depth;

use crate::header::Target;
use crate::header::layout::{Field, FieldType, Scalar};
use crate::model::Model;
use crate::names::Case;
use crate::rust::member::{self, Member};
use crate::rust::naming::{self, ItemPath, TypeNames};
use crate::rust::{self, RenderError};
use crate::{cast, growth};

pub(crate) mod abi;

/// What one element of a layout field holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Element {
    /// A scalar of C's width; a `bool` is a byte and a `char` four.
    Scalar(Scalar),
    /// Another layout, by its index in [`Layouts::items`].
    Layout(usize),
}

/// One field of a layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutField {
    /// The Rust name.
    pub name: String,
    /// The upstream name, for its doc comment.
    pub source: String,
    /// The upstream type, for its doc comment.
    pub ty: String,
    /// What each element holds.
    pub element: Element,
    /// The number of elements, when the field is an array.
    pub len: Option<u32>,
}

const _: () = assert!(size_of::<LayoutField>() == 96, "two names, a type, an element and a length");

/// Where a layout is declared and what it mirrors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    /// Where it is declared.
    pub path: ItemPath,
    /// The scale-info path or the position it lays out, for its doc comment.
    pub source: String,
    /// The C struct it mirrors, or nothing for an anonymous struct.
    pub c_name: String,
}

/// One `#[repr(C)]` struct of fixed size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    /// Where it is declared.
    pub path: ItemPath,
    /// The scale-info path or the position it lays out, for its doc comment.
    pub source: String,
    /// The C struct it mirrors.
    pub c_name: String,
    /// The fields, in C order.
    pub fields: Vec<LayoutField>,
    /// The bytes of its SCALE encoding.
    pub encoded_bytes: u32,
    /// Its C size.
    pub size: u32,
    /// Its C alignment.
    pub align: u32,
    /// Whether a field holds a `bool` or a `char`, whose bytes encoding checks.
    pub checked: bool,
}

const _: () = assert!(size_of::<Layout>() == 136, "a place, two names, fields and four facts");

/// The fixed layouts of one runtime, each after the layouts it holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layouts {
    /// The layouts.
    items: Vec<Layout>,
    /// The index of each layout by the name of the C struct it mirrors.
    by_c_name: BTreeMap<String, usize>,
    /// The declared item paths, detecting anonymous nested-struct collisions.
    by_path: BTreeSet<ItemPath>,
}

impl Layouts {
    /// An empty layout table.
    pub const EMPTY: Self =
        Self { items: Vec::new(), by_c_name: BTreeMap::new(), by_path: BTreeSet::new() };

    /// Returns the layouts, each after the layouts it holds.
    pub fn items(&self) -> &[Layout] {
        &self.items
    }

    /// Returns the number of declared layouts.
    pub(crate) fn len(&self) -> usize {
        self.items.len()
    }

    /// Returns whether each layout is held by a layout of `roots`, or is one, by index.
    pub fn reached(&self, roots: &[usize]) -> Result<Vec<bool>, RenderError> {
        let mut reached = vec![false; self.items.len()];
        let mut pending = Vec::from(roots);
        // Bound: each layout index is marked and expanded at most once.
        while let Some(index) = pending.pop() {
            let mark = reached.get_mut(index).ok_or(RenderError::Malformed)?;
            if *mark {
                continue;
            }
            *mark = true;
            for field in &self.get(index)?.fields {
                if let Element::Layout(held) = field.element {
                    growth::push(&mut pending, held, rust::MAX_ITEMS)
                        .map_err(RenderError::Growth)?;
                }
            }
        }
        Ok(reached)
    }

    /// Returns the index of the layout that mirrors the C struct `c_name`.
    pub fn index(&self, c_name: &str) -> Option<usize> {
        self.by_c_name.get(c_name).copied()
    }

    /// Returns the layout at `index`.
    pub fn get(&self, index: usize) -> Result<&Layout, RenderError> {
        self.items.get(index).ok_or(RenderError::Malformed)
    }

    /// Returns the C size and alignment of one element.
    pub fn element_layout(&self, element: &Element) -> Result<(u32, u32), RenderError> {
        match *element {
            Element::Scalar(scalar) => {
                let size = scalar_bytes(scalar);
                Ok((size, size))
            }
            Element::Layout(index) => {
                let layout = self.get(index)?;
                Ok((layout.size, layout.align))
            }
        }
    }

    /// Returns the bytes one element encodes to.
    pub fn element_bytes(&self, element: &Element) -> Result<u32, RenderError> {
        match *element {
            Element::Scalar(scalar) => Ok(scalar_bytes(scalar)),
            Element::Layout(index) => Ok(self.get(index)?.encoded_bytes),
        }
    }

    /// Returns whether encoding an element checks a `bool` or a `char`.
    pub fn element_checked(&self, element: &Element) -> Result<bool, RenderError> {
        match *element {
            Element::Scalar(scalar) => Ok(matches!(scalar, Scalar::Bool | Scalar::Char)),
            Element::Layout(index) => Ok(self.get(index)?.checked),
        }
    }

    /// Rolls back layouts declared at or after `len`, keeping all indices synchronized.
    pub(crate) fn truncate(&mut self, len: usize) {
        // Bound: removes at most `self.items.len() - len` items.
        while self.items.len() > len {
            if let Some(removed) = self.items.pop() {
                let _: bool = self.by_path.remove(&removed.path);
            }
        }
        self.by_c_name.retain(|_, index| *index < len);
    }

    /// Lowers the C `fields` of a struct declared at `owner` into layout fields, each with the
    /// upstream type `members` gives it, declaring a positional layout for each anonymous struct
    /// among them, in the module of `owner`.
    pub fn fields(
        &mut self,
        owner: &ItemPath,
        owner_source: &str,
        fields: &[Field],
        members: &BTreeMap<String, Member>,
    ) -> Result<Vec<LayoutField>, RenderError> {
        let mut output = Vec::new();
        let mut seen_fields = BTreeSet::new();
        for field in fields {
            let source = match &field.source {
                Some(source) => source.clone(),
                None => field.name.clone(),
            };
            let name = naming::field_name(source.as_bytes())?;
            if !seen_fields.insert(name.clone()) {
                return Err(RenderError::ImportCollision);
            }
            let member = members.get(&source).ok_or(RenderError::Malformed)?;
            let element = match &field.ty {
                FieldType::Scalar(scalar) => Element::Scalar(*scalar),
                FieldType::Named(c_name) => {
                    Element::Layout(self.index(c_name).ok_or(RenderError::Malformed)?)
                }
                FieldType::Fields(nested) => {
                    let pascal = naming::spell(source.as_bytes(), Case::Pascal)?;
                    let suffix = if pascal == "Value" { "Fields" } else { &pascal };
                    let path = ItemPath {
                        module: owner.module.clone(),
                        name: format!("{}{suffix}", owner.name),
                    };
                    if path == *owner || self.by_path.contains(&path) {
                        return Err(RenderError::ImportCollision);
                    }
                    let position = format!("the field `{source}` of {owner_source}");
                    let place = Place { path, source: position, c_name: String::new() };
                    Element::Layout(self.declare(place, nested, None, &member.members)?)
                }
                FieldType::Pointer { target: _, many: _ }
                | FieldType::Size
                | FieldType::Slice
                | FieldType::UnionFields(_) => return Err(RenderError::Malformed),
            };
            let ty = member.ty.clone();
            let field = LayoutField { name, source, ty, element, len: field.array_len };
            growth::push(&mut output, field, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
        }
        Ok(output)
    }

    /// Declares the layout of the C `fields` at `place`, each field with the upstream type
    /// `members` gives it, and returns its index.
    pub fn declare(
        &mut self,
        place: Place,
        fields: &[Field],
        encoded_bytes: Option<u32>,
        members: &BTreeMap<String, Member>,
    ) -> Result<usize, RenderError> {
        let Place { path, source, c_name } = place;
        let fields = self.fields(&path, &source, fields, members)?;
        let mut encoded: u32 = 0;
        let mut size: u32 = 0;
        let mut align: u32 = 1;
        let mut checked = false;
        for field in &fields {
            let count = field.len.unwrap_or(1);
            let element_bytes = self.element_bytes(&field.element)?;
            let bytes = element_bytes.checked_mul(count).ok_or(RenderError::SizeOverflow)?;
            encoded = encoded.checked_add(bytes).ok_or(RenderError::SizeOverflow)?;
            let (element_size, element_align) = self.element_layout(&field.element)?;
            size = size.checked_next_multiple_of(element_align).ok_or(RenderError::SizeOverflow)?;
            let extent = element_size.checked_mul(count).ok_or(RenderError::SizeOverflow)?;
            size = size.checked_add(extent).ok_or(RenderError::SizeOverflow)?;
            align = align.max(element_align);
            checked |= self.element_checked(&field.element)?;
        }
        size = size.checked_next_multiple_of(align).ok_or(RenderError::SizeOverflow)?;
        if encoded_bytes.is_some_and(|expected| expected != encoded) {
            return Err(RenderError::SizeMismatch { source });
        }
        if self.by_path.contains(&path) {
            return Err(RenderError::ImportCollision);
        }
        let layout = Layout {
            path: path.clone(),
            source,
            c_name,
            fields,
            encoded_bytes: encoded,
            size,
            align,
            checked,
        };
        let index = self.items.len();
        growth::push(&mut self.items, layout, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
        let _: bool = self.by_path.insert(path);
        if let Some(inserted) = self.items.get(index)
            && !inserted.c_name.is_empty()
        {
            let _: Option<usize> = self.by_c_name.insert(inserted.c_name.clone(), index);
        }
        Ok(index)
    }
}

/// The bytes of a 32-bit scalar.
const WORD_BYTES: u32 = 4;

/// The bytes of a 64-bit scalar.
const DOUBLE_WORD_BYTES: u32 = 8;

/// Returns the bytes of a scalar, which are both its C width and its SCALE width.
pub const fn scalar_bytes(scalar: Scalar) -> u32 {
    match scalar {
        Scalar::Bool | Scalar::U8 | Scalar::I8 => 1,
        Scalar::U16 | Scalar::I16 => 2,
        Scalar::Char | Scalar::U32 | Scalar::I32 => WORD_BYTES,
        Scalar::U64 | Scalar::I64 => DOUBLE_WORD_BYTES,
    }
}

/// Returns the Rust type of a scalar: a `bool` is held as its byte and a `char` as its `u32`,
/// so every bit pattern C writes is a value.
pub const fn scalar_type(scalar: Scalar) -> &'static str {
    match scalar {
        Scalar::Bool | Scalar::U8 => "u8",
        Scalar::Char | Scalar::U32 => "u32",
        Scalar::U16 => "u16",
        Scalar::U64 => "u64",
        Scalar::I8 => "i8",
        Scalar::I16 => "i16",
        Scalar::I32 => "i32",
        Scalar::I64 => "i64",
    }
}

/// Returns the upstream name of a scalar, for doc comments.
pub const fn scalar_source(scalar: Scalar) -> &'static str {
    match scalar {
        Scalar::Bool => "bool",
        Scalar::Char => "char",
        Scalar::U8 => "u8",
        Scalar::U16 => "u16",
        Scalar::U32 => "u32",
        Scalar::U64 => "u64",
        Scalar::I8 => "i8",
        Scalar::I16 => "i16",
        Scalar::I32 => "i32",
        Scalar::I64 => "i64",
    }
}

/// Lowers the fixed declarations of `target` that lay out a type with a path of `model`, each at
/// the place `names` gives it.
pub fn lower(
    target: &Target<'_>,
    names: &TypeNames,
    model: &Model<'_>,
) -> Result<Layouts, RenderError> {
    let mut layouts =
        Layouts { items: Vec::new(), by_c_name: BTreeMap::new(), by_path: BTreeSet::new() };
    for declaration in &target.fixed_types {
        let Some(index) = declaration.type_index.map(cast::widen_u32_to_usize) else { continue };
        let Some(path) = names.get(index) else { continue };
        let ty = model.types.get(index).ok_or(RenderError::Malformed)?;
        let expected = ty.fixed_size.ok_or(RenderError::Malformed)?;
        let segments: Vec<String> = ty.path.iter().map(|segment| naming::text(segment)).collect();
        let members = member::fields(model, ty.source.type_id, Depth::ROOT)?;
        let place = Place {
            path: path.clone(),
            source: format!("`{}`", segments.join("::")),
            c_name: declaration.name.clone(),
        };
        let _: usize = layouts.declare(place, &declaration.fields, Some(expected), &members)?;
    }
    Ok(layouts)
}
