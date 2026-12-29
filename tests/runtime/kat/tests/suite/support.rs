//! Shared helpers for the runtime KAT suite: hex decoding, pinned metadata opening,
//! golden header reading, and synthetic scale-info registries and compiler models.

use std::fs::File;
use std::io::Read as _;
use std::path::Path;

use bittensor_c::status::Status;
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::decode::{QueryError, census};
use bittensor_metadata::depth::Depth;
use bittensor_metadata::registry::{PortableType, Primitive, TypeDef, TypeId, portable};
use bittensor_metadata::value::Resolver;
use bittensor_runtime_compiler::header::{self, Target, render};
use bittensor_runtime_compiler::model::analysis::{self, MaximumSize};
use bittensor_runtime_compiler::model::operation::Operation;
use bittensor_runtime_compiler::model::{Identity, Model, PathOwnership, Type, inhabited, paths};
use bittensor_runtime_compiler::table::Table;
use bittensor_scale::compact;

/// Sentinel byte that untouched caller outputs retain on failure.
pub(crate) const UNTOUCHED: u8 = 0xA5;

/// Wire index of `bool`.
pub(crate) const WIRE_BOOL: u8 = 0;

/// Wire index of `char`.
pub(crate) const WIRE_CHAR: u8 = 1;

/// Wire index of `str`.
pub(crate) const WIRE_STR: u8 = 2;

/// Wire index of `u8`.
pub(crate) const WIRE_U8: u8 = 3;

/// Wire index of `u32`.
pub(crate) const WIRE_U32: u8 = 5;

/// Wire tag of a composite type definition.
const DEF_COMPOSITE: u8 = 0;

/// Wire tag of a variant type definition.
const DEF_VARIANT: u8 = 1;

/// Wire tag of a sequence type definition.
const DEF_SEQUENCE: u8 = 2;

/// Wire tag of an array type definition.
const DEF_ARRAY: u8 = 3;

/// Wire tag of a tuple type definition.
const DEF_TUPLE: u8 = 4;

/// Wire tag of a primitive type definition.
const DEF_PRIMITIVE: u8 = 5;

/// Wire tag of a compact type definition.
const DEF_COMPACT: u8 = 6;

/// Wire tag of a bit-sequence type definition.
const DEF_BIT_SEQUENCE: u8 = 7;

/// Longest SCALE compact encoding of a `u32`.
const COMPACT_U32_BYTES: usize = 5;

/// Maximum golden header size accepted when reading from disk.
const MAX_HEADER_BYTES: u64 = 4 * 1024 * 1024;

/// A synthetic composite or variant field specification.
#[derive(Clone, Copy)]
pub(crate) struct SpecField<'text> {
    /// Optional field name.
    pub name: Option<&'text str>,
    /// Target type id.
    pub ty: u32,
}

/// A synthetic enum variant specification.
#[derive(Clone, Copy)]
pub(crate) struct SpecVariant<'text> {
    /// Variant name.
    pub name: &'text str,
    /// SCALE wire index.
    pub index: u8,
    /// Variant fields.
    pub fields: &'text [SpecField<'text>],
}

/// A synthetic scale-info type definition.
#[derive(Clone)]
pub(crate) enum SpecDef<'text> {
    /// Fixed-length array.
    Array {
        /// Number of elements.
        len: u32,
        /// Element type id.
        ty: u32,
    },
    /// Bit sequence.
    BitSequence {
        /// Storage word type id.
        store: u32,
        /// Bit ordering marker type id.
        order: u32,
    },
    /// Compact wrapper.
    Compact {
        /// Inner type id.
        ty: u32,
    },
    /// Composite record.
    Composite {
        /// Fields in SCALE order.
        fields: Vec<SpecField<'text>>,
    },
    /// Primitive by wire tag.
    Primitive {
        /// SCALE primitive wire tag.
        index: u8,
    },
    /// Counted sequence.
    Sequence {
        /// Element type id.
        ty: u32,
    },
    /// Tuple of type ids.
    Tuple {
        /// Element type ids.
        items: Vec<u32>,
    },
    /// Tagged enum.
    Variant {
        /// Declared variants.
        variants: Vec<SpecVariant<'text>>,
    },
}

/// One synthetic portable type entry in wire form.
pub(crate) struct SpecType<'text> {
    /// Type identifier.
    pub id: u32,
    /// Scale-info path segments.
    pub path: Vec<&'text str>,
    /// Type definition.
    pub def: SpecDef<'text>,
}

/// A synthetic registry of wire-encoded portable types that implements [`Resolver`].
pub(crate) struct WireRegistry {
    /// Wire-encoded portable types indexed by slot.
    wires: Vec<Vec<u8>>,
    /// Type ids corresponding to each wire entry.
    ids: Vec<u32>,
    /// Exclusive upper bound on valid type ids.
    type_count: u32,
}

impl WireRegistry {
    /// Encodes `specs` into their SCALE portable-type wire representation.
    pub(crate) fn from_specs(specs: &[SpecType<'_>]) -> Self {
        let mut wires = Vec::with_capacity(specs.len());
        let mut ids = Vec::with_capacity(specs.len());
        let mut max_id = 0_u32;
        for spec in specs {
            wires.push(encode_portable_type(spec));
            ids.push(spec.id);
            if spec.id >= max_id {
                max_id = spec.id.checked_add(1).unwrap();
            }
        }
        Self { wires, ids, type_count: max_id }
    }

    /// Builds a [`Model`] from this registry and `operations`, computing fixed sizes, recursion,
    /// maximum sizes, inhabitation, and path ownership.
    pub(crate) fn build_model<'wire>(
        &'wire self,
        runtime_name: &'wire [u8],
        spec_version: u32,
        transaction_version: u32,
        outer_call: u32,
        operations: Vec<Operation<'wire>>,
    ) -> Model<'wire> {
        let (mut types, position) = self.decode_model_types();
        populate_recursion_and_inhabitation(&mut types, &position);
        for ty in &mut types {
            ty.fixed_size = self.compute_fixed_len(ty.source.type_id, Depth::ROOT);
        }
        paths::classify(&mut types, &position).unwrap();
        let mut model = Model {
            identity: Identity {
                runtime_name,
                metadata_hash: [0; 32],
                spec_version,
                transaction_version,
            },
            operations,
            types,
            position,
            outer_call: TypeId::new(outer_call),
        };
        populate_max_sizes(&mut model);
        model
    }

    /// Decodes every portable type into initial [`Type`] entries and its id-to-slot table.
    fn decode_model_types(&self) -> (Vec<Type<'_>>, Vec<Option<u32>>) {
        let mut types = Vec::with_capacity(self.wires.len());
        let mut position = vec![None; usize::try_from(self.type_count).unwrap()];
        for (slot, wire) in self.wires.iter().enumerate() {
            let (source, rest) = portable::decode_portable_type(wire, self.type_count).unwrap();
            assert_eq!(rest, &[]);
            let path: Vec<&[u8]> = source.path.into_iter().map(Result::unwrap).collect();
            let id_slot = usize::try_from(source.type_id.get()).unwrap();
            position[id_slot] = Some(u32::try_from(slot).unwrap());
            types.push(Type {
                source,
                path,
                fixed_size: None,
                max_size: None,
                recursive: false,
                inhabited: true,
                path_ownership: PathOwnership::Anonymous,
                reachable_from_input: true,
            });
        }
        (types, position)
    }

    /// Computes fixed encoded size if bounded within metadata depth, or `None` if dynamic or deep.
    fn compute_fixed_len(&self, id: TypeId, depth: Depth) -> Option<u32> {
        let def = self.type_def(id).ok()?;
        match def {
            TypeDef::Primitive(primitive) => primitive_fixed_len(primitive),
            TypeDef::Sequence(_) | TypeDef::BitSequence(_) | TypeDef::Variant(_) => None,
            TypeDef::Compact(inner) => {
                let next = depth.descend().ok()?;
                let inner_size = self.compute_fixed_len(inner, next)?;
                if inner_size == 0 { Some(0) } else { None }
            }
            TypeDef::Array { len, ty } => {
                if len == 0 {
                    return Some(0);
                }
                let next = depth.descend().ok()?;
                let element = self.compute_fixed_len(ty, next)?;
                element.checked_mul(len)
            }
            TypeDef::Composite(fields) => {
                let next = depth.descend().ok()?;
                let mut total: u32 = 0;
                for field in &fields {
                    let field = field.ok()?;
                    total = total.checked_add(self.compute_fixed_len(field.ty, next)?)?;
                }
                Some(total)
            }
            TypeDef::Tuple(items) => {
                if items.is_empty() {
                    return Some(0);
                }
                let next = depth.descend().ok()?;
                let mut total: u32 = 0;
                for item in &items {
                    let item = item.ok()?;
                    total = total.checked_add(self.compute_fixed_len(item, next)?)?;
                }
                Some(total)
            }
        }
    }
}

/// Computes recursion and inhabitation flags for every type in `types`.
fn populate_recursion_and_inhabitation(types: &mut [Type<'_>], position: &[Option<u32>]) {
    let count = types.len();
    let mut children = Vec::with_capacity(count);
    for ty in types.iter() {
        let mut edges = Vec::new();
        analysis::definition_children(&ty.source.type_def, &mut edges).unwrap();
        let mapped: Vec<u32> = edges
            .into_iter()
            .map(|child| position[usize::try_from(child.get()).unwrap()].unwrap())
            .collect();
        children.push(mapped);
    }
    let mut visited = vec![0_u32; count];
    let mut work = Vec::with_capacity(count);
    for (index, ty) in types.iter_mut().enumerate() {
        ty.recursive = analysis::type_recursive(
            &children,
            u32::try_from(index).unwrap(),
            &mut visited,
            &mut work,
        )
        .unwrap();
    }
    let table = Table { types, position };
    let mut inhabited_flags = Vec::with_capacity(count);
    for ty in types.iter() {
        let flag = inhabited::has_value(&table, ty.source.type_id, Depth::ROOT).unwrap_or(false);
        inhabited_flags.push(flag);
    }
    for (ty, flag) in types.iter_mut().zip(inhabited_flags) {
        ty.inhabited = flag;
    }
}

/// Computes bounded maximum encoded sizes for every type in `model`.
fn populate_max_sizes(model: &mut Model<'_>) {
    let count = model.types.len();
    let mut memo: Vec<Option<MaximumSize>> = vec![None; count];
    let mut max_sizes = Vec::with_capacity(count);
    {
        let table = Table { types: &model.types, position: &model.position };
        for ty in &model.types {
            let maximum =
                analysis::max_encoded_size(&table, ty.source.type_id, Depth::ROOT, &mut memo);
            let value = match maximum {
                Ok(size) => size.size,
                Err(_) => None,
            };
            max_sizes.push(value);
        }
    }
    for (ty, maximum) in model.types.iter_mut().zip(max_sizes) {
        ty.max_size = maximum;
    }
}

impl<'bytes> Resolver<'bytes> for &'bytes WireRegistry {
    fn portable_type(&self, id: TypeId) -> Result<PortableType<'bytes>, QueryError> {
        let Some(slot) = self.ids.iter().position(|&candidate| candidate == id.get()) else {
            return Err(QueryError::UnknownType);
        };
        let Ok((resolved, _)) = portable::decode_portable_type(&self.wires[slot], self.type_count)
        else {
            return Err(QueryError::Malformed);
        };
        Ok(resolved)
    }

    fn type_def(&self, id: TypeId) -> Result<TypeDef<'bytes>, QueryError> {
        Ok(self.portable_type(id)?.type_def)
    }

    fn cursor_base(&self) -> &'bytes [u8] {
        &[]
    }
}

/// Fixed wire width of a SCALE primitive, or `None` for strings.
const fn primitive_fixed_len(primitive: Primitive) -> Option<u32> {
    match primitive {
        Primitive::Bool | Primitive::U8 | Primitive::I8 => Some(1),
        Primitive::U16 | Primitive::I16 => Some(2),
        Primitive::Char | Primitive::U32 | Primitive::I32 => Some(4),
        Primitive::U64 | Primitive::I64 => Some(8),
        Primitive::U128 | Primitive::I128 => Some(16),
        Primitive::U256 | Primitive::I256 => Some(32),
        Primitive::Str => None,
    }
}

/// Appends a SCALE compact `u32` to `output`.
pub(crate) fn push_compact(value: u32, output: &mut Vec<u8>) {
    let mut encoded = [0_u8; COMPACT_U32_BYTES];
    let len = compact::encode_into(u128::from(value), &mut encoded).unwrap();
    output.extend_from_slice(&encoded[..len]);
}

/// Appends a SCALE length-prefixed UTF-8 string to `output`.
fn push_text(value: &str, output: &mut Vec<u8>) {
    push_compact(u32::try_from(value.len()).unwrap(), output);
    output.extend_from_slice(value.as_bytes());
}

/// Appends a SCALE field list to `output`.
fn push_fields(list: &[SpecField<'_>], output: &mut Vec<u8>) {
    push_compact(u32::try_from(list.len()).unwrap(), output);
    for &SpecField { name, ty } in list {
        match name {
            Some(label) => {
                output.push(1);
                push_text(label, output);
            }
            None => output.push(0),
        }
        push_compact(ty, output);
        output.push(0);
        push_compact(0, output);
    }
}

/// Encodes one synthetic portable type in scale-info wire format.
fn encode_portable_type(spec: &SpecType<'_>) -> Vec<u8> {
    let mut output = Vec::new();
    push_compact(spec.id, &mut output);
    push_compact(u32::try_from(spec.path.len()).unwrap(), &mut output);
    for segment in &spec.path {
        push_text(segment, &mut output);
    }
    push_compact(0, &mut output);
    match &spec.def {
        SpecDef::Composite { fields } => {
            output.push(DEF_COMPOSITE);
            push_fields(fields, &mut output);
        }
        SpecDef::Variant { variants } => {
            output.push(DEF_VARIANT);
            push_compact(u32::try_from(variants.len()).unwrap(), &mut output);
            for variant in variants {
                push_text(variant.name, &mut output);
                push_fields(variant.fields, &mut output);
                output.push(variant.index);
                push_compact(0, &mut output);
            }
        }
        SpecDef::Sequence { ty } => {
            output.push(DEF_SEQUENCE);
            push_compact(*ty, &mut output);
        }
        SpecDef::Array { len, ty } => {
            output.push(DEF_ARRAY);
            output.extend_from_slice(&len.to_le_bytes());
            push_compact(*ty, &mut output);
        }
        SpecDef::Tuple { items } => {
            output.push(DEF_TUPLE);
            push_compact(u32::try_from(items.len()).unwrap(), &mut output);
            for &item in items {
                push_compact(item, &mut output);
            }
        }
        SpecDef::Primitive { index } => {
            output.push(DEF_PRIMITIVE);
            output.push(*index);
        }
        SpecDef::Compact { ty } => {
            output.push(DEF_COMPACT);
            push_compact(*ty, &mut output);
        }
        SpecDef::BitSequence { store, order } => {
            output.push(DEF_BIT_SEQUENCE);
            push_compact(*store, &mut output);
            push_compact(*order, &mut output);
        }
    }
    push_compact(0, &mut output);
    output
}

/// Copies every byte of `source` into an equal-length `destination` slice.
pub(crate) fn write_slice(destination: &mut [u8], source: &[u8]) {
    assert_eq!(destination.len(), source.len());
    for (slot, &byte) in destination.iter_mut().zip(source) {
        *slot = byte;
    }
}

/// Decodes an even-length hexadecimal string into bytes.
pub(crate) fn hex_bytes(text: &str) -> Vec<u8> {
    let (pairs, remainder) = text.as_bytes().as_chunks::<2>();
    assert_eq!(remainder, &[]);
    pairs
        .iter()
        .map(|pair| u8::from_str_radix(core::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

/// Opens the pinned Subtensor Metadata V16 into `workspace`.
pub(crate) fn open_subtensor(workspace: &mut Vec<u8>) -> Metadata<'_> {
    let required = census::workspace_len(subtensor_metadata::METADATA).unwrap();
    workspace.resize(required, 0);
    Metadata::init(subtensor_metadata::METADATA, workspace).unwrap()
}

/// Reads the tracked golden Subtensor C header through a bounded file read.
pub(crate) fn golden_header_text() -> String {
    let relative = Path::new("../golden/subtensor/bittensor_subtensor.h");
    let workspace = Path::new("tests/runtime/golden/subtensor/bittensor_subtensor.h");
    let file = match File::open(relative) {
        Ok(opened) => opened,
        Err(_) => File::open(workspace).unwrap(),
    };
    let mut text = String::new();
    let read = file.take(MAX_HEADER_BYTES + 1).read_to_string(&mut text).unwrap();
    assert!(u64::try_from(read).unwrap() <= MAX_HEADER_BYTES);
    text
}

/// Renders a C header string from a lowered `Target`.
pub(crate) fn render_header(target: &Target<'_>) -> String {
    let mut text = String::new();
    render::header(&mut text, target).unwrap();
    text
}

/// Lowers `model` to its C target and returns both target and rendered header text.
pub(crate) fn lower_and_render<'model>(model: &'model Model<'model>) -> (Target<'model>, String) {
    let target = header::lower(model).unwrap();
    let text = render_header(&target);
    (target, text)
}

/// Maps a generated C support encode result into its public [`Status`] error.
pub(crate) fn encode_status<T>(
    result: Result<T, bittensor_node_subtensor_c::support::EncodeError>,
) -> Result<T, Status> {
    result.map_err(bittensor_node_subtensor_c::support::EncodeError::to_status)
}

/// Maps a generated C support decode result into its public [`Status`] error.
pub(crate) fn decode_status<T>(
    result: Result<T, bittensor_node_subtensor_c::support::DecodeError>,
) -> Result<T, Status> {
    result.map_err(bittensor_node_subtensor_c::support::DecodeError::to_status)
}

/// Reads a value and asserts the input was consumed completely.
pub(crate) fn complete_fixed<
    T,
    F: FnOnce(&[u8]) -> Result<(T, &[u8]), bittensor_node_subtensor_c::support::DecodeError>,
>(
    input: &[u8],
    read: F,
) -> Result<T, Status> {
    let (value, rest) = decode_status(read(input))?;
    if !rest.is_empty() {
        return Err(Status::RuntimeDecodeMalformed);
    }
    Ok(value)
}

/// Returns the 16 synthetic portable types of the `forms` fixture.
pub(crate) fn forms_specs() -> Vec<SpecType<'static>> {
    vec![
        SpecType { id: 0, path: vec!["char"], def: SpecDef::Primitive { index: WIRE_CHAR } },
        SpecType { id: 1, path: vec!["Bits"], def: SpecDef::BitSequence { store: 2, order: 3 } },
        SpecType { id: 2, path: vec!["u8"], def: SpecDef::Primitive { index: WIRE_U8 } },
        SpecType {
            id: 3,
            path: vec!["bitvec", "order", "Lsb0"],
            def: SpecDef::Tuple { items: vec![] },
        },
        SpecType { id: 4, path: vec![], def: SpecDef::Sequence { ty: 5 } },
        SpecType { id: 5, path: vec![], def: SpecDef::Primitive { index: WIRE_U8 } },
        SpecType { id: 6, path: vec!["DynamicArray"], def: SpecDef::Array { len: 2, ty: 4 } },
        SpecType {
            id: 7,
            path: vec!["CompactAmount"],
            def: SpecDef::Composite { fields: vec![SpecField { name: Some("value"), ty: 9 }] },
        },
        SpecType { id: 8, path: vec!["NamedCompact"], def: SpecDef::Compact { ty: 7 } },
        SpecType { id: 9, path: vec![], def: SpecDef::Primitive { index: WIRE_U32 } },
        SpecType { id: 10, path: vec![], def: SpecDef::Array { len: 2, ty: 9 } },
        SpecType { id: 11, path: vec!["NestedArray"], def: SpecDef::Array { len: 2, ty: 10 } },
        SpecType { id: 12, path: vec![], def: SpecDef::Tuple { items: vec![] } },
        SpecType { id: 13, path: vec!["NamedUnit"], def: SpecDef::Composite { fields: vec![] } },
        SpecType { id: 14, path: vec![], def: SpecDef::Sequence { ty: 12 } },
        SpecType { id: 15, path: vec!["NamedUnitSequence"], def: SpecDef::Sequence { ty: 13 } },
    ]
}
