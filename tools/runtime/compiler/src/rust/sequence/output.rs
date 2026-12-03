//! Decoders whose dynamic C output consists of exactly one sequence cursor.

extern crate alloc;

use alloc::collections::{BTreeMap, BTreeSet};

use metadata::depth::{self, Depth};
use metadata::registry::{Primitive, TypeDef, TypeId};

use crate::growth;
use crate::header::Target;
use crate::header::layout::{Field, FieldType, Struct};
use crate::model::operation::OperationKind;
use crate::model::{Model, Type};
use crate::rust::{self, RenderError, decode, naming, registry, runtime_input, sequence};

pub(crate) mod emit;
mod item;

/// The operations and their reachable wire definitions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outputs {
    /// One output for every operation that opens a sequence view.
    operations: Vec<Output>,
    /// The original type ids needed by sequence validation.
    registry_ids: BTreeSet<TypeId>,
    /// The admitted readers of acyclic variant items.
    items: Vec<item::Item>,
}

/// One output and its sequence cursor.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Output {
    /// Its path in both packages.
    module: Vec<String>,
    /// The upstream operation.
    source: String,
    /// The C export.
    function: String,
    /// How the lowered operation decodes its sequence.
    encoding: Encoding,
    /// The type index plus one, as used by the cursor's next export.
    tag: u32,
    /// One member per enclosing C struct, from the result to the cursor.
    members: Vec<Member>,
}

const _: () = assert!(size_of::<Output>() == 112, "the names and carrier of one sequence result");

/// The native decoder of a C sequence result.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Encoding {
    /// A transparent sequence of primitive bytes.
    Bytes,
    /// A SCALE option whose present value holds one byte sequence.
    OptionalBytes,
    /// A counted sequence of one derived variant item.
    Variant(TypeId),
    /// A value validated against the shared static registry.
    Registry {
        /// The original root type validated by the walker.
        root: TypeId,
        /// An array's length, or a compact count from input.
        length: Option<u32>,
    },
}

/// A C struct whose single field contains the cursor or another enclosing struct.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Member {
    /// The Rust name of the struct.
    view: String,
    /// The Rust name of its field.
    field: String,
}

const _: () = assert!(size_of::<Member>() == 48, "the view and field names");

/// The complete layout enclosing a cursor.
struct Carrier {
    /// The model index plus one.
    tag: u32,
    /// What the terminal sequence encodes.
    repetition: Repetition,
    /// Structs enclosing the cursor in the C result.
    members: Vec<Member>,
}

/// How the type at the cursor encodes its elements.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Repetition {
    /// A compact count followed by primitive bytes in the available depth.
    Bytes,
    /// The type and budget of one element of a prefixed sequence.
    Sequence { item: TypeId, depth: Option<Depth> },
    /// An array of known length.
    Array(u32),
}

/// Selects dynamic storage, runtime API and view function outputs by their definitions and
/// frozen C layout.
pub fn lower(model: &Model<'_>, target: &Target<'_>) -> Result<Option<Outputs>, RenderError> {
    let mut operations = Vec::new();
    let mut registry_ids = BTreeSet::new();
    let mut items = BTreeMap::new();
    // reason: the C target has one set of names per model operation, in order.
    for (operation, names) in model.operations.iter().zip(&target.operations) {
        let family = match operation.kind() {
            OperationKind::Storage => "storage",
            OperationKind::ViewFunction => "view_functions",
            OperationKind::RuntimeApi => "runtime_apis",
            OperationKind::Call
            | OperationKind::Constant
            | OperationKind::Event
            | OperationKind::PalletError
            | OperationKind::CustomValue
            | OperationKind::Extrinsic
            | OperationKind::Extension => continue,
        };
        let root = operation.output().ok_or(RenderError::Malformed)?;
        let ty = model.require(root).map_err(RenderError::Model)?;
        if ty.fixed_size.is_some() {
            continue;
        }
        let decoder = names.output.as_ref().ok_or(RenderError::Malformed)?;
        let layout = declaration(target, &decoder.ty).ok_or(RenderError::Malformed)?;
        let optional = optional_bytes(model, target, ty, layout)?;
        let (carrier, encoding) = if let Some(carrier) = optional {
            (carrier, Encoding::OptionalBytes)
        } else {
            let Some(carrier) = carrier(model, target, ty, layout, Depth::ROOT)? else { continue };
            let encoding =
                encoding(model, root, carrier.repetition, &mut registry_ids, &mut items)?;
            (carrier, encoding)
        };
        let module = if operation.kind() == OperationKind::RuntimeApi {
            runtime_input::module_path(operation)?
        } else {
            rust::operation::module_path(family, operation)?
        };
        let output = Output {
            module,
            source: rust::operation::source(operation),
            function: decoder.function.clone(),
            encoding,
            tag: carrier.tag,
            members: carrier.members,
        };
        growth::push(&mut operations, output, rust::MAX_ITEMS).map_err(RenderError::Growth)?;
    }
    if operations.is_empty() {
        return Ok(None);
    }
    let items: Vec<_> = items.into_values().collect();
    Ok(Some(Outputs { operations, registry_ids, items }))
}

impl Outputs {
    /// Names the module of the stored reader of `id` when it returns its payload.
    pub(crate) fn payload_module(&self, id: TypeId) -> Option<&str> {
        self.item(id)?.payload_module()
    }

    /// Returns the original type ids needed by sequence validation.
    pub(crate) const fn registry_ids(&self) -> &BTreeSet<TypeId> {
        &self.registry_ids
    }

    /// Reports whether any sequence output walks the shared static registry.
    pub(crate) fn has_registry(&self) -> bool {
        !self.registry_ids.is_empty()
    }

    /// Finds an emitted metadata root for a sequence of the same item type.
    pub(crate) fn sequence_registry(&self, model: &Model<'_>, item: TypeId) -> Option<TypeId> {
        for output in &self.operations {
            let Encoding::Registry { root, length: None } = &output.encoding else { continue };
            let definition = model.type_by_id(*root)?.source.type_def;
            if definition == TypeDef::Sequence(item) {
                return Some(*root);
            }
        }
        None
    }

    /// Returns the number of generated exports.
    pub fn count(&self) -> usize {
        self.operations.len()
    }

    /// Returns the C export function names emitted for sequence outputs.
    pub(crate) fn functions(&self) -> impl Iterator<Item = &str> {
        self.operations.iter().map(|output| output.function.as_str())
    }

    /// Reports whether a result uses a generated variant item reader.
    pub(crate) const fn has_items(&self) -> bool {
        !self.items.is_empty()
    }

    /// Reports whether any result has a presence tag before its bytes.
    pub(crate) fn has_optional_bytes(&self) -> bool {
        self.operations.iter().any(|output| output.encoding == Encoding::OptionalBytes)
    }

    /// Reports whether a generated reader can reject a tag or a fixed payload.
    pub(crate) fn has_item_error(&self) -> bool {
        self.has_items() || self.has_optional_bytes()
    }

    /// Reports whether a derived reader needs the typed fixed array decoder.
    pub(crate) fn reads_array(&self) -> bool {
        self.items.iter().any(item::Item::reads_array)
    }

    /// Returns the stored reader of `id`.
    fn item(&self, id: TypeId) -> Option<&item::Item> {
        self.items.iter().find(|reader| reader.id() == id)
    }
}

/// Chooses a typed reader or records the closure needed by the metadata walker.
fn encoding(
    model: &Model<'_>,
    root: TypeId,
    repetition: Repetition,
    registry_ids: &mut BTreeSet<TypeId>,
    items: &mut BTreeMap<TypeId, item::Item>,
) -> Result<Encoding, RenderError> {
    let length = match repetition {
        Repetition::Bytes => return Ok(Encoding::Bytes),
        Repetition::Sequence { item, depth } => {
            let ty = model.require(item).map_err(RenderError::Model)?;
            if let Some(depth) = depth
                && let Some(plan) = item::lower(model, ty, depth)?
            {
                let _: &mut item::Item = items.entry(item).or_insert(plan);
                return Ok(Encoding::Variant(item));
            }
            None
        }
        Repetition::Array(length) => Some(length),
    };
    registry_ids.extend(registry::reachable(model, &[root])?);
    Ok(Encoding::Registry { root, length })
}

/// Finds a declared decoded view by its frozen C name.
fn declaration<'target>(target: &'target Target<'_>, name: &str) -> Option<&'target Struct> {
    target.view_types.iter().find(|view| view.name == name)
}

/// Returns the tag of a byte cursor whose complete layout is the cursor at offset zero.
pub(crate) fn byte_cursor(
    model: &Model<'_>,
    target: &Target<'_>,
    id: TypeId,
    layout: &Struct,
) -> Result<Option<u32>, RenderError> {
    let ty = model.require(id).map_err(RenderError::Model)?;
    let Some(carrier) = carrier(model, target, ty, layout, Depth::ROOT)? else { return Ok(None) };
    if carrier.repetition == Repetition::Bytes { Ok(Some(carrier.tag)) } else { Ok(None) }
}

/// Returns a presence tag and a padded carrier whose payload is one byte cursor.
fn optional_bytes(
    model: &Model<'_>,
    target: &Target<'_>,
    ty: &Type<'_>,
    layout: &Struct,
) -> Result<Option<Carrier>, RenderError> {
    let [kind, value] = layout.fields.as_slice() else { return Ok(None) };
    let FieldType::UnionFields(alternatives) = &value.ty else { return Ok(None) };
    let [some] = alternatives.as_slice() else { return Ok(None) };
    let FieldType::Fields(fields) = &some.ty else { return Ok(None) };
    let [field] = fields.as_slice() else { return Ok(None) };
    let FieldType::Named(name) = &field.ty else { return Ok(None) };
    let tag =
        kind.name == "kind" && kind.ty == FieldType::Scalar(crate::header::layout::Scalar::U8);
    let member = value.name == "value" && some.name == "some" && field.name == "value";
    if !tag || !member || [kind, value, some, field].iter().any(|part| part.array_len.is_some()) {
        return Ok(None);
    }
    let Some(id) = decode::optional::payload(model, ty.source.type_id)? else { return Ok(None) };
    let Some(nested) = declaration(target, name) else { return Ok(None) };
    let payload = model.require(id).map_err(RenderError::Model)?;
    let depth = Depth::ROOT.descend().map_err(rust::too_deep)?;
    Ok(carrier(model, target, payload, nested, depth)?
        .filter(|carrier| carrier.repetition == Repetition::Bytes))
}

/// Matches the chain of one-field C structs with the chain of scale-info fields.
fn carrier<'model, 'target, 'metadata>(
    model: &'model Model<'metadata>,
    target: &'target Target<'_>,
    mut ty: &'model Type<'metadata>,
    mut layout: &'target Struct,
    incoming: Depth,
) -> Result<Option<Carrier>, RenderError> {
    let mut members = Vec::new();
    for level in incoming.level()..=depth::MAX_TYPE_NESTING {
        if ty.recursive || !ty.inhabited {
            return Ok(None);
        }
        if is_cursor(layout) {
            let depth = Depth::try_from_level(level).map_err(rust::too_deep)?;
            return cursor(model, ty, layout, depth, members);
        }
        let [field] = layout.fields.as_slice() else { return Ok(None) };
        let FieldType::Named(name) = &field.ty else { return Ok(None) };
        if field.array_len.is_some() {
            return Ok(None);
        }
        let Some(id) = single_field(ty)? else { return Ok(None) };
        let Some(nested) = declaration(target, name) else { return Ok(None) };
        let view = if incoming.is_root() && members.is_empty() {
            String::from("View")
        } else {
            let stem = layout
                .name
                .strip_prefix(&target.runtime_name.type_prefix)
                .ok_or(RenderError::Malformed)?;
            naming::unreserved(String::from(stem))?
        };
        let field = naming::field_name(field.name.as_bytes())?;
        growth::push(&mut members, Member { view, field }, rust::MAX_ITEMS)
            .map_err(RenderError::Growth)?;
        ty = model.require(id).map_err(RenderError::Model)?;
        layout = nested;
    }
    Err(RenderError::NestingTooDeep)
}

/// Returns the sole encoded field of an enclosing type.
pub(crate) fn single_field(ty: &Type<'_>) -> Result<Option<TypeId>, RenderError> {
    match ty.source.type_def {
        TypeDef::Composite(fields) if fields.len() == 1 => {
            let Some(Ok(field)) = fields.iter().next() else { return Err(RenderError::Malformed) };
            Ok(Some(field.ty))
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

/// Resolves the terminal sequence or array and its frozen tag.
fn cursor(
    model: &Model<'_>,
    ty: &Type<'_>,
    layout: &Struct,
    depth: Depth,
    members: Vec<Member>,
) -> Result<Option<Carrier>, RenderError> {
    let repetition = match ty.source.type_def {
        TypeDef::Sequence(child) => {
            let item = model.require(child).map_err(RenderError::Model)?;
            match depth.descend() {
                Ok(_) if item.source.type_def == TypeDef::Primitive(Primitive::U8) => {
                    Repetition::Bytes
                }
                available => Repetition::Sequence { item: child, depth: available.ok() },
            }
        }
        TypeDef::Array { len, ty: _ } => Repetition::Array(len),
        TypeDef::Composite(_)
        | TypeDef::Tuple(_)
        | TypeDef::BitSequence(_)
        | TypeDef::Compact(_)
        | TypeDef::Primitive(_)
        | TypeDef::Variant(_) => return Ok(None),
    };
    let index = model.type_index(ty.source.type_id).ok_or(RenderError::Malformed)?;
    if layout.type_index != Some(index) {
        return Ok(None);
    }
    let tag = sequence::tag(index)?;
    Ok(Some(Carrier { tag, repetition, members }))
}

/// Checks the cursor tag declaration and its exact pointer-word layout.
pub(crate) fn is_cursor(view: &Struct) -> bool {
    let [count, storage] = view.fields.as_slice() else { return false };
    view.view.is_some() && word(count, "length", None) && word(storage, "storage", Some(4))
}

/// Checks the name, type and extent of one cursor field.
fn word(field: &Field, name: &str, length: Option<u32>) -> bool {
    field.name == name && field.ty == FieldType::Size && field.array_len == length
}
