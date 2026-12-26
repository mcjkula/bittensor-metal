//! Decoded records whose C fields borrow their SCALE input.

extern crate alloc;

use alloc::collections::btree_map::Entry;
use alloc::collections::{BTreeMap, BTreeSet};

use metadata::depth::Depth;
use metadata::registry::{Primitive, TypeDef, TypeId};

use crate::header::Target;
use crate::header::layout::{Field, FieldType, Scalar};
use crate::model::Model;
use crate::model::operation::{Operation, OperationDefinition};
use crate::rust::dynamic::{Dynamic, Encoding, Form};
use crate::rust::import::{Reference, Root};
use crate::rust::layout::Element;
use crate::rust::naming::{self, ItemPath, TypeNames};
use crate::rust::sequence::{Item, Sequence, output};
use crate::rust::{self, RenderError, operation, runtime_input, storage};
use crate::{cast, growth, names};

pub(crate) mod emit;

/// An admitted record field and its C representation.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Kind {
    /// An integer written in the same width to C.
    Scalar(Scalar),
    /// A compact u32 whose C field is a full-width integer.
    CompactU32,
    /// UTF-8 exposed as a slice through offset-zero C fields.
    Text,
    /// A cursor over the bytes of a counted sequence.
    Bytes(u32),
    /// A counted typed cursor through offset-zero C fields.
    Items { module: String, tag: u32 },
}

/// One native record with a corresponding C declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Record {
    native: ItemPath,
    foreign: ItemPath,
    fields: Vec<(String, Kind)>,
    existing_native: bool,
}

const _: () =
    assert!(size_of::<Record>() == 128, "two paths, the decoded fields and their ownership");

impl Record {
    /// Names the record decoded directly from the input.
    pub(crate) fn native(&self, root: Root) -> Reference {
        let mut path = self.native.module.clone();
        path.push(self.native.name.clone());
        Reference { root, path }
    }

    /// Names the existing C projection of the record.
    pub(crate) fn mirror(&self) -> Reference {
        let mut path = self.foreign.module.clone();
        path.push(String::from("View"));
        Reference { root: Root::Local, path }
    }

    /// Returns how many counted byte fields this record holds.
    pub(crate) fn cursor_count(&self) -> Result<u32, RenderError> {
        u32::try_from(self.fields.len()).map_err(|_failure| RenderError::SizeOverflow)
    }

    /// Returns the native 64-bit Rust `(size, align)` of this borrowed record.
    pub(crate) fn native_layout(&self) -> Result<(u32, u32), RenderError> {
        let mut fields: Vec<(u32, u32)> = self
            .fields
            .iter()
            .map(|(_, kind)| match *kind {
                Kind::Scalar(scalar) => {
                    let bytes = rust::layout::scalar_bytes(scalar);
                    (bytes, bytes)
                }
                Kind::CompactU32 => (4, 4),
                Kind::Text => (16, 8),
                Kind::Bytes(_) | Kind::Items { module: _, tag: _ } => (24, 8),
            })
            .collect();
        fields.sort_unstable_by_key(|&(_, field_align)| core::cmp::Reverse(field_align));
        let mut size: u32 = 0;
        let mut align: u32 = 1;
        for (field_size, field_align) in fields {
            size = size
                .checked_next_multiple_of(field_align)
                .and_then(|aligned| aligned.checked_add(field_size))
                .ok_or(RenderError::SizeOverflow)?;
            align = align.max(field_align);
        }
        let padded = size.checked_next_multiple_of(align).ok_or(RenderError::SizeOverflow)?;
        Ok((padded, align))
    }

    /// Reports whether any field aligns to 64-bit pointers and thus carries a niche.
    pub(crate) fn has_pointer_align(&self) -> bool {
        self.fields.iter().any(|(_, kind)| {
            matches!(
                kind,
                Kind::Text
                    | Kind::Bytes(_)
                    | Kind::Items { module: _, tag: _ }
                    | Kind::Scalar(Scalar::U64 | Scalar::I64)
            )
        })
    }

    /// Returns whether the record needs more than byte-sequence readers.
    fn has_values(&self) -> bool {
        self.fields.iter().any(|(_, kind)| !matches!(kind, Kind::Bytes(_)))
    }

    fn has_bytes(&self) -> bool {
        self.fields.iter().any(|(_, kind)| matches!(kind, Kind::Bytes(_)))
    }

    /// Returns whether the C layout has padding between and after fields.
    fn padded(&self) -> bool {
        self.fields.iter().any(|(_, kind)| matches!(kind, Kind::Items { module: _, tag: _ }))
    }
}

/// One operation that supplies the SCALE encoding of a record.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Output {
    record: TypeId,
    module: Vec<String>,
    function: String,
    source: String,
    embedded: Option<Vec<u8>>,
}

const _: () =
    assert!(size_of::<Output>() == 104, "the result id, names and optional original bytes");

/// Borrowed result types, by scale-info id, and the operations that return them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Records {
    records: BTreeMap<TypeId, Record>,
    outputs: Vec<Output>,
}

impl Records {
    /// Returns the existing C projection for a record of counted byte fields.
    pub(crate) fn bytes(&self, id: TypeId, name: &str) -> Option<&Record> {
        let record = self.records.get(&id)?;
        let bytes = record.fields.iter().all(|(_, kind)| matches!(kind, Kind::Bytes(_)));
        if bytes && record.foreign.name == name { Some(record) } else { None }
    }

    /// Returns the number of generated decoders.
    pub(crate) const fn len(&self) -> usize {
        self.outputs.len()
    }

    /// Returns the C export function names emitted for borrowed records.
    pub(crate) fn functions(&self) -> impl Iterator<Item = &str> {
        self.outputs.iter().map(|output| output.function.as_str())
    }

    /// Returns whether the cursor must also read a prefix of a record.
    pub(crate) fn uses_cursor(&self, name: &str) -> bool {
        self.records.values().any(|record| {
            record
                .fields
                .iter()
                .any(|(_, kind)| matches!(kind, Kind::Items { module, tag: _ } if module == name))
        })
    }
}

/// Matches the written fields of the C declaration with their scale-info readers.
pub(crate) fn lower(
    model: &Model<'_>,
    target: &Target<'_>,
    names: &TypeNames,
    sequences: &[Sequence],
    dynamic: &Dynamic,
    lowered: &BTreeSet<String>,
) -> Result<Records, RenderError> {
    let mut result = Records { records: BTreeMap::new(), outputs: Vec::new() };
    // reason: the C target holds one set of names per model operation, in order.
    for (operation, named) in model.operations.iter().zip(&target.operations) {
        let Some((id, embedded)) = input(operation) else { continue };
        let decoder = named.output.as_ref().ok_or(RenderError::Malformed)?;
        if lowered.contains(&decoder.function) {
            continue;
        }
        let record = match result.records.entry(id) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => {
                let Some(record) =
                    record(model, target, names, sequences, id, &decoder.ty, dynamic)?
                else {
                    continue;
                };
                entry.insert(record)
            }
        };
        if decoder.ty != record.foreign.name {
            continue;
        }
        let module = if embedded.is_some() {
            operation::module_path(operation::CONSTANTS, operation)?
        } else if matches!(
            operation.definition,
            OperationDefinition::Storage { parameters: _, output: _, prefix: _, hashers: _ }
        ) {
            operation::module_path(storage::STORAGE, operation)?
        } else {
            runtime_input::module_path(operation)?
        };
        let output = Output {
            record: id,
            module,
            function: decoder.function.clone(),
            source: operation::source(operation),
            embedded: embedded.map(Vec::from),
        };
        growth::push(&mut result.outputs, output, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    Ok(result)
}

/// Selects the sources of a borrowed result encoding.
fn input<'metadata>(operation: &Operation<'metadata>) -> Option<(TypeId, Option<&'metadata [u8]>)> {
    match operation.definition {
        OperationDefinition::Constant { output, value } => Some((output, Some(value))),
        OperationDefinition::RuntimeApi { parameters: _, output }
        | OperationDefinition::Storage { parameters: _, output, prefix: _, hashers: _ } => {
            Some((output, None))
        }
        OperationDefinition::Call { parameters: _, indices: _ }
        | OperationDefinition::CustomValue { output: _, value: _ }
        | OperationDefinition::Event { output: _ }
        | OperationDefinition::Extension { parameters: _, implicit_version: _ }
        | OperationDefinition::Extrinsic { supported_versions: _, parameters: _, tags: _ }
        | OperationDefinition::PalletError { output: _ }
        | OperationDefinition::ViewFunction { parameters: _, output: _, query_id: _ } => None,
    }
}

/// Admits a borrowed composite whose fields all lower to supported scalars, text, or cursors.
fn record(
    model: &Model<'_>,
    target: &Target<'_>,
    names: &TypeNames,
    sequences: &[Sequence],
    id: TypeId,
    c_name: &str,
    dynamic: &Dynamic,
) -> Result<Option<Record>, RenderError> {
    let Some(view) = target.view_types.iter().find(|view| view.name == c_name) else {
        return Ok(None);
    };
    let ty = model.require(id).map_err(RenderError::Model)?;
    let TypeDef::Composite(fields) = ty.source.type_def else { return Ok(None) };
    let count = cast::widen_u32_to_usize(fields.len());
    let matches_header = view.type_id == Some(model.canonical_id(id)) && view.fields.len() == count;
    if ty.recursive || !matches_header || count == 0 {
        return Ok(None);
    }
    let Some(native) = names.for_id(model, id) else { return Ok(None) };
    let mut decoded = Vec::new();
    let mut seen = BTreeSet::new();
    // reason: the two records have the same number of fields in declaration order.
    for (source, foreign) in fields.iter().zip(&view.fields) {
        let source = source.map_err(|_fault| RenderError::Malformed)?;
        let Some(raw_name) = source.name else { return Ok(None) };
        if names::c_field_identifier(raw_name).map_err(RenderError::Name)? != foreign.name {
            return Ok(None);
        }
        let name = naming::field_name(raw_name)?;
        if !seen.insert(name.clone()) {
            return Err(RenderError::ImportCollision);
        }
        let Some(kind) = field(model, target, sequences, source.ty, foreign)? else {
            return Ok(None);
        };
        growth::push(&mut decoded, (name, kind), rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    let borrows = decoded.iter().any(|(_, kind)| {
        matches!(kind, Kind::Bytes(_) | Kind::Text | Kind::Items { module: _, tag: _ })
    });
    if !borrows {
        return Ok(None);
    }
    let all_bytes = decoded.iter().all(|(_, kind)| matches!(kind, Kind::Bytes(_)));
    let existing_native = dynamic.composites.iter().find(|composite| composite.path == *native);
    if let Some(composite) = existing_native {
        let eligible =
            all_bytes && composite.variants.is_none() && composite.members.len() == count;
        if !eligible {
            return Ok(None);
        }
        // reason: both records have `count` fields.
        let same_fields = decoded.iter().zip(&composite.members).all(|((name, _), member)| {
            member.name == *name && matches!(&member.encoding,
                Encoding::Value(Form::Elements(item)) if **item == Form::Fixed(Element::Scalar(Scalar::U8)))
        });
        if !same_fields {
            return Ok(None);
        }
    }
    let stem =
        c_name.strip_prefix(&target.runtime_name.type_prefix).ok_or(RenderError::Malformed)?;
    let foreign = ItemPath {
        module: vec![String::from("results"), naming::module_name(stem.as_bytes())?],
        name: String::from(c_name),
    };
    Ok(Some(Record {
        native: native.clone(),
        foreign,
        fields: decoded,
        existing_native: existing_native.is_some(),
    }))
}

/// Resolves a leaf by descending the matching chains of one-field declarations.
fn field<'target>(
    model: &Model<'_>,
    target: &'target Target<'_>,
    sequences: &[Sequence],
    mut id: TypeId,
    mut foreign: &'target Field,
) -> Result<Option<Kind>, RenderError> {
    let mut depth = Depth::ROOT.descend().map_err(rust::too_deep)?;
    // Bound: each pass descends one nesting level until MAX_TYPE_NESTING or a leaf.
    loop {
        if foreign.array_len.is_some() {
            return Ok(None);
        }
        let ty = model.require(id).map_err(RenderError::Model)?;
        if ty.recursive || !ty.inhabited {
            return Ok(None);
        }
        let definition = ty.source.type_def;
        let FieldType::Named(name) = &foreign.ty else {
            return Ok(match (&foreign.ty, definition) {
                (
                    FieldType::Scalar(scalar @ (Scalar::U8 | Scalar::U32)),
                    TypeDef::Primitive(primitive),
                ) if Scalar::of(primitive) == Some(*scalar) => Some(Kind::Scalar(*scalar)),
                (FieldType::Scalar(Scalar::U32), TypeDef::Compact(inner))
                    if model.require(inner).map_err(RenderError::Model)?.source.type_def
                        == TypeDef::Primitive(Primitive::U32) =>
                {
                    Some(Kind::CompactU32)
                }
                (FieldType::Slice, TypeDef::Primitive(Primitive::Str)) => Some(Kind::Text),
                _ => None,
            });
        };
        let Some(view) = target.view_types.iter().find(|view| view.name == *name) else {
            return Ok(None);
        };
        if output::is_cursor(view) {
            if let Some(tag) = output::byte_cursor(model, target, id, view)? {
                let _: Depth = depth.descend().map_err(rust::too_deep)?;
                return Ok(Some(Kind::Bytes(tag)));
            }
            return items(model, sequences, id, name, &definition);
        }
        let [child] = view.fields.as_slice() else { return Ok(None) };
        if !matches!(definition, TypeDef::Primitive(Primitive::Str) | TypeDef::Compact(_)) {
            let Some(inner) = unnamed_single_field(ty)? else { return Ok(None) };
            id = inner;
            depth = depth.descend().map_err(rust::too_deep)?;
        }
        foreign = child;
    }
}

/// Returns the sole inner type of an unnamed single-field wrapper (`BoundedVec`, 1-tuple, etc.),
/// rejecting named-field domain structs so they keep their own native type.
fn unnamed_single_field(ty: &crate::model::Type<'_>) -> Result<Option<TypeId>, RenderError> {
    match ty.source.type_def {
        TypeDef::Composite(fields) if fields.len() == 1 => {
            let Some(Ok(field)) = fields.iter().next() else { return Err(RenderError::Malformed) };
            Ok(if field.name.is_none() { Some(field.ty) } else { None })
        }
        TypeDef::Tuple(items) if items.len() == 1 => {
            let Some(Ok(id)) = items.iter().next() else { return Err(RenderError::Malformed) };
            Ok(Some(id))
        }
        TypeDef::Composite(_)
        | TypeDef::Tuple(_)
        | TypeDef::Sequence(_)
        | TypeDef::Array { len: _, ty: _ }
        | TypeDef::BitSequence(_)
        | TypeDef::Compact(_)
        | TypeDef::Primitive(_)
        | TypeDef::Variant(_) => Ok(None),
    }
}

/// Finds the existing typed decoder for the counted sequence.
fn items(
    model: &Model<'_>,
    sequences: &[Sequence],
    id: TypeId,
    name: &str,
    definition: &TypeDef<'_>,
) -> Result<Option<Kind>, RenderError> {
    let TypeDef::Sequence(_) = definition else { return Ok(None) };
    let index = model.type_index(id).ok_or(RenderError::Malformed)?;
    let tag = rust::sequence::tag(index)?;
    let sequence = sequences.iter().find(|sequence| {
        sequence.c_name == name && sequence.tag == tag && matches!(sequence.item, Item::Fixed(_))
    });
    Ok(sequence.map(|sequence| Kind::Items { module: sequence.module.clone(), tag }))
}
