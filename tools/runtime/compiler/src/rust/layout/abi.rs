//! C size, alignment and field offsets of generated C declarations.

extern crate alloc;

use alloc::collections::BTreeMap;

use crate::header::Target;
use crate::header::layout::{Field, FieldType, Struct};
use crate::rust::layout::{Element, Layouts};
use crate::rust::{RenderError, dynamic};

/// The size and alignment of a C carrier for one pointer width.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Layout {
    /// The size, including trailing padding.
    pub bytes: u32,
    /// The alignment of the carrier.
    pub align: u32,
}

impl Layout {
    /// The layout of an empty aggregate.
    pub(crate) const EMPTY: Self = Self { bytes: 0, align: 1 };

    /// Places the next field and keeps the greatest field alignment.
    pub(crate) fn push(&mut self, field: Self) -> Result<(), RenderError> {
        self.bytes = place(self.bytes, field)?;
        self.align = self.align.max(field.align);
        Ok(())
    }

    /// Returns the aggregate's size including trailing padding.
    pub(crate) fn padded(self) -> Result<u32, RenderError> {
        round(self.bytes, self.align)
    }
}

/// The C declarations and fixed layouts used by the encoder.
pub(crate) struct Declarations<'target, 'metadata> {
    /// The generated C header declarations.
    target: &'target Target<'metadata>,
    /// The already lowered fixed declarations.
    fixed: &'target Layouts,
    /// All dynamic, fixed, and view declarations indexed by C name.
    by_name: BTreeMap<&'target str, &'target Struct>,
    /// Memoized C layouts keyed by `(c_name, pointer_width)`.
    cache: BTreeMap<(&'target str, u32), Layout>,
}

impl<'target, 'metadata> Declarations<'target, 'metadata> {
    /// Builds an indexed and memoized layout resolver for `target` and `fixed`.
    pub(crate) fn new(target: &'target Target<'metadata>, fixed: &'target Layouts) -> Self {
        let mut by_name = BTreeMap::new();
        for item in target.dynamic_types.iter().chain(&target.fixed_types).chain(&target.view_types)
        {
            let _ = by_name.entry(item.name.as_str()).or_insert(item);
        }
        Self { target, fixed, by_name, cache: BTreeMap::new() }
    }

    /// Returns the generated C header declarations.
    pub(crate) const fn target(&self) -> &'target Target<'metadata> {
        self.target
    }

    /// Finds an input declaration by its C name.
    pub(crate) fn named(&self, name: &str) -> Result<&'target Struct, RenderError> {
        self.by_name.get(name).copied().ok_or(RenderError::Malformed)
    }

    /// Returns the layout of the declaration of `name`.
    pub(crate) fn declaration(&mut self, name: &str, width: u32) -> Result<Layout, RenderError> {
        if let Some(index) = self.fixed.index(name) {
            let item = self.fixed.get(index)?;
            return Ok(Layout { bytes: item.size, align: item.align });
        }
        if let Some(&cached) = self.cache.get(&(name, width)) {
            return Ok(cached);
        }
        let item = self.named(name)?;
        let layout = self.fields(&item.fields, width)?;
        let _ = self.cache.insert((item.name.as_str(), width), layout);
        Ok(layout)
    }

    /// Returns the layout of a struct that contains `fields`.
    pub(crate) fn fields(&mut self, fields: &[Field], width: u32) -> Result<Layout, RenderError> {
        let mut layout = Layout::EMPTY;
        for field in fields {
            layout.push(self.field(field, width)?)?;
        }
        Ok(Layout { bytes: layout.padded()?, align: layout.align })
    }

    /// Returns the layout of `field` including any C array around its elements.
    pub(crate) fn field(&mut self, field: &Field, width: u32) -> Result<Layout, RenderError> {
        let mut layout = self.element(&field.ty, width)?;
        layout.bytes = layout
            .bytes
            .checked_mul(field.array_len.unwrap_or(1))
            .ok_or(RenderError::SizeOverflow)?;
        Ok(layout)
    }

    /// Returns each field's offset for 32-bit and 64-bit C.
    pub(crate) fn offsets(&mut self, fields: &[Field]) -> Result<Vec<[u32; 2]>, RenderError> {
        let mut ends: [u32; 2] = [0; 2];
        let mut offsets = Vec::new();
        for field in fields {
            let [narrow, wide] = ends;
            let narrow_layout = self.field(field, dynamic::NARROW_POINTER)?;
            let wide_layout = self.field(field, dynamic::WIDE_POINTER)?;
            let offset = [round(narrow, narrow_layout.align)?, round(wide, wide_layout.align)?];
            crate::growth::push(&mut offsets, offset, crate::rust::MAX_ITEMS)
                .map_err(RenderError::Growth)?;
            ends = [place(narrow, narrow_layout)?, place(wide, wide_layout)?];
        }
        Ok(offsets)
    }

    /// Returns the layout of one occurrence of a C field type.
    fn element(&mut self, ty: &FieldType, width: u32) -> Result<Layout, RenderError> {
        match ty {
            FieldType::Named(name) => self.declaration(name, width),
            FieldType::Fields(fields) => self.fields(fields, width),
            FieldType::Pointer { target: _, many: _ } | FieldType::Size => {
                Ok(Layout { bytes: width, align: width })
            }
            FieldType::Slice => {
                let bytes = width.checked_mul(2).ok_or(RenderError::SizeOverflow)?;
                Ok(Layout { bytes, align: width })
            }
            FieldType::Scalar(scalar) => {
                let (bytes, align) = self.fixed.element_layout(&Element::Scalar(*scalar))?;
                Ok(Layout { bytes, align })
            }
            FieldType::UnionFields(fields) => {
                let mut bytes: u32 = 0;
                let mut align: u32 = 1;
                for field in fields {
                    let member = self.field(field, width)?;
                    bytes = bytes.max(member.bytes);
                    align = align.max(member.align);
                }
                Ok(Layout { bytes: round(bytes, align)?, align })
            }
        }
    }
}

/// Returns the end of a field after `bytes` bytes.
fn place(bytes: u32, field: Layout) -> Result<u32, RenderError> {
    round(bytes, field.align)?.checked_add(field.bytes).ok_or(RenderError::SizeOverflow)
}

/// Rounds a C layout offset up to its alignment.
fn round(bytes: u32, align: u32) -> Result<u32, RenderError> {
    bytes.checked_next_multiple_of(align).ok_or(RenderError::SizeOverflow)
}

/// Emits a layout constant when the C ABIs differ in pointer width.
pub(crate) fn choose(values: [u32; 2]) -> String {
    choose_with(values, "")
}

/// Emits a layout constant where the width function has a module qualifier.
pub(crate) fn choose_with(values: [u32; 2], module: &str) -> String {
    let [narrow, wide] = values;
    if narrow == wide { format!("{narrow}") } else { format!("{module}width({narrow}, {wide})") }
}
