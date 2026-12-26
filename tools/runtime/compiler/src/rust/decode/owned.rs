//! Owned result records assembled from the existing fixed, compact and tag readers.

extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};

use metadata::registry::{TypeDef, TypeId};

use crate::header::Target;
use crate::header::layout::{self, FieldType, Scalar, Struct};
use crate::model::Model;
use crate::model::operation::{Operation, OperationKind};
use crate::rust::decode::variant::{self, scalar};
use crate::rust::decode::{optional, record};
use crate::rust::dynamic::Dynamic;
use crate::rust::import::Root;
use crate::rust::layout::{Element, Layouts};
use crate::rust::naming::{self, ItemPath, TypeNames};
use crate::rust::sequence::OwnedItem;
use crate::rust::sequence::compact::{self, Compact};
use crate::rust::{self, RenderError, operation, runtime_input, storage};
use crate::{cast, growth, names};

pub(crate) mod emit;
mod field;
mod option;

/// A fieldless variant with a named place in the generated registry.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Tag {
    /// The path of the enum.
    path: ItemPath,
    /// The tags and their native spellings.
    variants: Vec<variant::Variant>,
    /// The enum already emitted for encoding and shared with this decoder.
    reused: bool,
}

/// A field of a decoded record and its representation under C.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Encoding {
    Fixed(Element),
    Compact(Box<Compact>),
    CompactRecord(Box<record::Carrier>),
    Tag(Box<Tag>),
    Optional(Element),
}

/// A named field at its naturally aligned C offset.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Field {
    name: String,
    encoding: Encoding,
    offset: u32,
    padding: u32,
}

const _: () = assert!(size_of::<Field>() == 56, "the name, encoding and C offsets");

/// The layout and SCALE order of an owned result.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Record {
    path: ItemPath,
    foreign: ItemPath,
    c_name: String,
    fields: Vec<Field>,
    size: u32,
    align: u32,
    tail_padding: u32,
}

const _: () = assert!(size_of::<Record>() == 160, "the paths, C name, fields and layout");

/// The owned shapes emitted by the result operations.
#[derive(Debug, Clone, PartialEq, Eq)]
enum ResultKind {
    Record(Record),
    Variant(scalar::Record),
    Optional(Box<option::OptionalRecord>),
}

const _: () = assert!(size_of::<ResultKind>() == 176, "the owned result and its selected layout");

impl ResultKind {
    /// The name by which the header shares this decoded layout.
    fn c_name(&self) -> &str {
        match self {
            Self::Record(record) => &record.c_name,
            Self::Variant(record) => record.c_name(),
            Self::Optional(record) => &record.c_name,
        }
    }

    /// The scale-info type with the prefix reader.
    fn native(&self) -> &ItemPath {
        match self {
            Self::Record(record) => &record.path,
            Self::Variant(record) => record.native(),
            Self::Optional(record) => &record.record.path,
        }
    }

    /// The carrier written by the C export.
    fn foreign(&self) -> &ItemPath {
        match self {
            Self::Record(record) => &record.foreign,
            Self::Variant(record) => record.foreign(),
            Self::Optional(record) => &record.foreign,
        }
    }
}

/// A runtime or storage operation returning an owned record.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Output {
    record: usize,
    kind: OperationKind,
    module: Vec<String>,
    namespace: String,
    source: String,
    function: String,
}

const _: () = assert!(size_of::<Output>() == 112, "the record index, family and operation names");

/// Owned records admitted against the frozen C layouts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Records {
    records: Vec<ResultKind>,
    outputs: Vec<Output>,
}

impl Records {
    /// Reuses an admitted record with the same C declaration and native owner.
    pub(crate) fn item(&self, name: &str, path: &ItemPath) -> Option<OwnedItem> {
        for value in &self.records {
            let record = match value {
                ResultKind::Record(record) => record,
                ResultKind::Optional(option) => &option.record,
                ResultKind::Variant(_) => continue,
            };
            if record.c_name != name || &record.path != path {
                continue;
            }
            return Some(OwnedItem::new(
                record.path.reference(Root::Local),
                record.foreign.reference(Root::Local),
            ));
        }
        None
    }

    /// Returns the scalar variant already admitted for this C declaration.
    pub(crate) fn scalar(&self, c_name: &str) -> Option<&scalar::Record> {
        self.records
            .iter()
            .filter_map(|value| match value {
                ResultKind::Variant(record) if record.c_name() == c_name => Some(record),
                ResultKind::Record(_) | ResultKind::Variant(_) | ResultKind::Optional(_) => None,
            })
            .next()
    }

    /// Returns the number of generated exports.
    pub(crate) const fn len(&self) -> usize {
        self.outputs.len()
    }

    /// Returns the C export function names emitted for owned records.
    pub(crate) fn functions(&self) -> impl Iterator<Item = &str> {
        self.outputs.iter().map(|output| output.function.as_str())
    }

    /// Returns the fixed prefix readers needed by the records.
    pub(crate) fn layouts(&self) -> impl Iterator<Item = usize> {
        let fields = self.records.iter().filter_map(|value| match value {
            ResultKind::Record(record) => Some(&record.fields),
            ResultKind::Optional(record) => Some(&record.record.fields),
            ResultKind::Variant(_) => None,
        });
        fields.flatten().filter_map(|field| match &field.encoding {
            Encoding::Fixed(Element::Layout(index))
            | Encoding::Optional(Element::Layout(index)) => Some(*index),
            Encoding::Compact(carrier) => match carrier.element() {
                Element::Layout(index) => Some(*index),
                Element::Scalar(_) => None,
            },
            Encoding::Fixed(Element::Scalar(_))
            | Encoding::Optional(Element::Scalar(_))
            | Encoding::CompactRecord(_)
            | Encoding::Tag(_) => None,
        })
    }
}

/// Resolves owned variable-width result records against their SCALE fields and C declarations.
pub(crate) fn lower(
    model: &Model<'_>,
    target: &Target<'_>,
    layouts: &Layouts,
    names: &TypeNames,
    compact: &record::Records,
    dynamic: &Dynamic,
    lowered: &BTreeSet<String>,
) -> Result<Records, RenderError> {
    let views_by_name = target.view_types.iter().map(|view| (view.name.as_str(), view)).collect();
    let context = Lowering { model, target, views_by_name, layouts, names, compact, dynamic };
    let mut result = Records { records: Vec::new(), outputs: Vec::new() };
    // reason: target operations preserve the model's order and count.
    for (operation, named) in model.operations.iter().zip(&target.operations) {
        let kind = operation.kind();
        if !matches!(
            kind,
            OperationKind::Storage | OperationKind::RuntimeApi | OperationKind::ViewFunction
        ) {
            continue;
        }
        let id = operation.output().ok_or(RenderError::Malformed)?;
        let decoder = named.output.as_ref().ok_or(RenderError::Malformed)?;
        if lowered.contains(&decoder.function) {
            continue;
        }
        let record = match result.records.iter().position(|record| record.c_name() == decoder.ty) {
            Some(index) => index,
            None => {
                let Some(record) = context.value(id, &decoder.ty)? else { continue };
                let index = result.records.len();
                growth::push(&mut result.records, record, rust::MAX_ITEMS)
                    .map_err(RenderError::Growth)?;
                index
            }
        };
        let output = Output {
            record,
            kind,
            module: module_path(kind, operation)?,
            namespace: naming::text(operation.name.namespace),
            source: operation::source(operation),
            function: decoder.function.clone(),
        };
        growth::push(&mut result.outputs, output, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    Ok(result)
}

/// Looks up matching descriptions without rederiving C or native names.
struct Lowering<'lower, 'metadata, 'target> {
    model: &'lower Model<'metadata>,
    target: &'lower Target<'target>,
    views_by_name: BTreeMap<&'lower str, &'lower Struct>,
    layouts: &'lower Layouts,
    names: &'lower TypeNames,
    compact: &'lower record::Records,
    dynamic: &'lower Dynamic,
}

impl Lowering<'_, '_, '_> {
    /// Resolves a record or scalar variant by its C definition.
    fn value(&self, id: TypeId, c_name: &str) -> Result<Option<ResultKind>, RenderError> {
        let Some(view) = self.view(id, c_name) else { return Ok(None) };
        if let Some(record) = self.optional(id, view)? {
            return Ok(Some(ResultKind::Optional(Box::new(record))));
        }
        let Some(path) = self.path(id)? else { return Ok(None) };
        let mut path = path.clone();
        if self.dynamic.composites.iter().any(|input| input.path == path) {
            path.module.push(String::from("view"));
            path.name.push_str("View");
        }
        let foreign = self.foreign(&path.name, c_name)?;
        if let Some(variant) = scalar::lower(self.model, id, view, &path, foreign.clone())? {
            return Ok(Some(ResultKind::Variant(variant)));
        }
        let Some(fields) = self.fields(id, view)? else { return Ok(None) };
        self.record(&path, view, foreign, fields).map(|record| Some(ResultKind::Record(record)))
    }

    /// Names the C carrier in the results package.
    fn foreign(&self, name: &str, c_name: &str) -> Result<ItemPath, RenderError> {
        let short = c_name
            .strip_prefix(&self.target.runtime_name.type_prefix)
            .ok_or(RenderError::Malformed)?;
        Ok(ItemPath {
            module: vec![String::from("results"), naming::module_name(short.as_bytes())?],
            name: String::from(name),
        })
    }

    /// Matches the metadata and C fields of a variable-width composite.
    fn fields(&self, id: TypeId, view: &Struct) -> Result<Option<Vec<Field>>, RenderError> {
        let ty = self.model.require(id).map_err(RenderError::Model)?;
        let TypeDef::Composite(fields) = ty.source.type_def else { return Ok(None) };
        let count = cast::widen_u32_to_usize(fields.len());
        if ty.fixed_size.is_some() || ty.recursive || count == 0 {
            return Ok(None);
        }
        if view.fields.len() != count {
            return Ok(None);
        }
        let mut decoded = Vec::new();
        let mut seen = BTreeSet::new();
        // reason: the C struct and SCALE composite have the same number of fields.
        for (source, c_field) in fields.iter().zip(&view.fields) {
            let source = source.map_err(|_fault| RenderError::Malformed)?;
            let Some(name) = source.name else { return Ok(None) };
            if names::c_field_identifier(name).map_err(RenderError::Name)? != c_field.name {
                return Ok(None);
            }
            let Some(encoding) = self.encoding(source.ty, c_field)? else { return Ok(None) };
            let field_name = naming::field_name(name)?;
            if !seen.insert(field_name.clone()) {
                return Err(RenderError::ImportCollision);
            }
            let field = Field { name: field_name, encoding, offset: 0, padding: 0 };
            growth::push(&mut decoded, field, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
        }
        Ok(Some(decoded))
    }

    /// Resolves an option of a bounded record of fixed and compact fields.
    fn optional(
        &self,
        id: TypeId,
        view: &Struct,
    ) -> Result<Option<option::OptionalRecord>, RenderError> {
        let Some(FieldType::Named(name)) = optional::c_payload(&self.target.view_types, &view.name)
        else {
            return Ok(None);
        };
        let Some(child) = optional::payload(self.model, id)? else { return Ok(None) };
        let Some(path) = self.path(child)? else { return Ok(None) };
        let Some(payload) = self.view(child, name) else { return Ok(None) };
        let Some(fields) = self.fields(child, payload)? else { return Ok(None) };
        let has_compact = fields.iter().any(|field| matches!(field.encoding, Encoding::Compact(_)));
        let supported = fields
            .iter()
            .all(|field| matches!(field.encoding, Encoding::Fixed(_) | Encoding::Compact(_)));
        if !(has_compact && supported) {
            return Ok(None);
        }
        let foreign = self.foreign(&format!("Optional{}", path.name), &view.name)?;
        let carrier = self.foreign(&path.name, name)?;
        let record = self.record(path, payload, carrier, fields)?;
        Ok(Some(option::OptionalRecord { record, foreign, c_name: view.name.clone() }))
    }

    /// Pins the C layout of the admitted fields.
    fn record(
        &self,
        path: &ItemPath,
        view: &Struct,
        foreign: ItemPath,
        mut fields: Vec<Field>,
    ) -> Result<Record, RenderError> {
        let (size, align, tail_padding) = field::layout(self.layouts, &mut fields)?;
        Ok(Record {
            path: path.clone(),
            foreign,
            c_name: view.name.clone(),
            fields,
            size,
            align,
            tail_padding,
        })
    }

    /// Returns the named prefix reader whose layout matches the field.
    fn encoding(&self, id: TypeId, field: &layout::Field) -> Result<Option<Encoding>, RenderError> {
        if field.array_len.is_some() {
            return Ok(None);
        }
        let ty = self.model.require(id).map_err(RenderError::Model)?;
        if let FieldType::Scalar(scalar) = field.ty
            && matches!(ty.source.type_def, TypeDef::Primitive(primitive) if Scalar::of(primitive) == Some(scalar))
        {
            return Ok(Some(Encoding::Fixed(Element::Scalar(scalar))));
        }
        let FieldType::Named(name) = &field.ty else { return Ok(None) };
        if let Some(index) = self.layouts.index(name)
            && self
                .target
                .fixed_types
                .iter()
                .any(|decl| decl.name == *name && decl.type_id == Some(id))
        {
            let layout = self.layouts.get(index)?;
            return Ok(if layout.encoded_bytes == layout.size {
                Some(Encoding::Fixed(Element::Layout(index)))
            } else {
                None
            });
        }
        if let Some(carrier) = self.compact.carrier(self.layouts, id, name)? {
            return Ok(Some(Encoding::CompactRecord(Box::new(carrier))));
        }
        if let Some(element) = optional::element(self.model, self.target, self.layouts, id, name)? {
            return Ok(Some(Encoding::Optional(element)));
        }
        if matches!(ty.source.type_def, TypeDef::Compact(_)) && self.view(id, name).is_some() {
            return Ok(compact::lower_named(self.target, self.layouts, name)?
                .map(|carrier| Encoding::Compact(Box::new(carrier))));
        }
        self.tag(id, name)
    }

    /// Reuses the one-byte fieldless variant reader for a nested tag.
    fn tag(&self, id: TypeId, name: &str) -> Result<Option<Encoding>, RenderError> {
        let Some(view) = self.view(id, name) else { return Ok(None) };
        let [kind] = view.fields.as_slice() else { return Ok(None) };
        if kind.name != "kind"
            || kind.array_len.is_some()
            || kind.ty != FieldType::Scalar(Scalar::U8)
        {
            return Ok(None);
        }
        let Some(path) = self.path(id)? else { return Ok(None) };
        let Some(variants) = variant::fieldless(self.model, id, &view.source)? else {
            return Ok(None);
        };
        let reused = self.dynamic.composites.iter().any(|composite| composite.path == *path);
        Ok(Some(Encoding::Tag(Box::new(Tag { path: path.clone(), variants, reused }))))
    }

    /// Returns a declaration derived for this exact metadata type.
    fn view(&self, id: TypeId, name: &str) -> Option<&Struct> {
        let canonical = self.model.canonical_id(id);
        self.views_by_name.get(name).copied().filter(|ty| ty.type_id == Some(canonical))
    }

    /// Returns the owning registry path when the type has one.
    fn path(&self, id: TypeId) -> Result<Option<&ItemPath>, RenderError> {
        let _ = self.model.type_index(id).ok_or(RenderError::Malformed)?;
        Ok(self.names.for_id(self.model, id))
    }
}

/// Returns the operation's module in both packages.
fn module_path(kind: OperationKind, operation: &Operation<'_>) -> Result<Vec<String>, RenderError> {
    match kind {
        OperationKind::Storage => operation::module_path(storage::STORAGE, operation),
        OperationKind::ViewFunction => operation::module_path(operation::VIEW_FUNCTIONS, operation),
        OperationKind::Call
        | OperationKind::Constant
        | OperationKind::CustomValue
        | OperationKind::Event
        | OperationKind::Extension
        | OperationKind::Extrinsic
        | OperationKind::PalletError
        | OperationKind::RuntimeApi => runtime_input::module_path(operation),
    }
}
