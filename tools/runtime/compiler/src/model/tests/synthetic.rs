//! Portable types written in their wire form, so that a test reads them through the metadata
//! decoder as the compiler reads the pinned metadata.
use bittensor_metadata::registry::{TypeId, portable};
use bittensor_scale::compact;

use crate::model::{PathOwnership, Type};

/// A field to write.
#[derive(Clone, Copy)]
pub(crate) struct Field<'text> {
    /// Its name, if it has one.
    pub name: Option<&'text str>,
    /// Its type id.
    pub ty: u32,
}

/// A variant to write.
#[derive(Clone, Copy)]
pub(crate) struct Variant<'text> {
    /// Its name.
    pub name: &'text str,
    /// Its wire index.
    pub index: u8,
    /// Its fields.
    pub fields: &'text [Field<'text>],
}

/// A definition to write.
pub(crate) enum Definition<'text> {
    /// An array of `len` elements of `ty`.
    Array { len: u32, ty: u32 },
    /// A bit sequence of `store` elements in `order`.
    BitSequence { store: u32, order: u32 },
    /// A compact of `ty`.
    Compact { ty: u32 },
    /// A struct of fields.
    Composite { fields: &'text [Field<'text>] },
    /// A primitive, by its wire index.
    Primitive { index: u8 },
    /// A sequence of `ty`.
    Sequence { ty: u32 },
    /// A tuple of type ids.
    Tuple { items: &'text [u32] },
    /// An enum of variants.
    Variant { variants: &'text [Variant<'text>] },
}

/// Wire index of a composite definition.
const COMPOSITE: u8 = 0;
/// Wire index of a variant definition.
const VARIANT: u8 = 1;
/// Wire index of a sequence definition.
const SEQUENCE: u8 = 2;
/// Wire index of an array definition.
const ARRAY: u8 = 3;
/// Wire index of a tuple definition.
const TUPLE: u8 = 4;
/// Wire index of a primitive definition.
const PRIMITIVE: u8 = 5;
/// Wire index of a compact definition.
const COMPACT: u8 = 6;
/// Wire index of a bit sequence definition.
const BIT_SEQUENCE: u8 = 7;
/// Longest compact encoding of a `u32`.
const COMPACT_U32_BYTES: usize = 5;

/// Wire index of `bool`.
pub(crate) const BOOL: u8 = 0;
/// Wire index of `str`.
pub(crate) const STR: u8 = 2;
/// Wire index of `u8`.
pub(crate) const U8: u8 = 3;
/// Wire index of `u16`.
pub(crate) const U16: u8 = 4;
/// Wire index of `u32`.
pub(crate) const U32: u8 = 5;
/// Wire index of `u128`.
pub(crate) const U128: u8 = 7;
/// Wire index of `u256`.
pub(crate) const U256: u8 = 8;
/// Wire index of `i8`.
pub(crate) const I8: u8 = 9;
/// Wire index of `i32`.
pub(crate) const I32: u8 = 11;
/// Wire index of `i128`.
pub(crate) const I128: u8 = 13;
/// Wire index of `i256`.
pub(crate) const I256: u8 = 14;

fn push_compact(value: u32, output: &mut Vec<u8>) {
    let mut encoded = [0_u8; COMPACT_U32_BYTES];
    let len = compact::encode_into(u128::from(value), &mut encoded).unwrap();
    output.extend_from_slice(&encoded[..len]);
}

fn text(value: &str, output: &mut Vec<u8>) {
    push_compact(u32::try_from(value.len()).unwrap(), output);
    output.extend_from_slice(value.as_bytes());
}

fn fields(list: &[Field<'_>], output: &mut Vec<u8>) {
    push_compact(u32::try_from(list.len()).unwrap(), output);
    for &Field { name, ty } in list {
        match name {
            Some(name) => {
                output.push(1);
                text(name, output);
            }
            None => output.push(0),
        }
        push_compact(ty, output);
        output.push(0);
        push_compact(0, output);
    }
}

/// Returns the wire form of the portable type `id` at `path` with `definition`.
pub(crate) fn encode(id: u32, path: &[&str], definition: &Definition<'_>) -> Vec<u8> {
    let mut output = Vec::new();
    push_compact(id, &mut output);
    push_compact(u32::try_from(path.len()).unwrap(), &mut output);
    for segment in path {
        text(segment, &mut output);
    }
    push_compact(0, &mut output);
    match *definition {
        Definition::Composite { fields: list } => {
            output.push(COMPOSITE);
            fields(list, &mut output);
        }
        Definition::Variant { variants } => {
            output.push(VARIANT);
            push_compact(u32::try_from(variants.len()).unwrap(), &mut output);
            for &Variant { name, index, fields: members } in variants {
                text(name, &mut output);
                fields(members, &mut output);
                output.push(index);
                push_compact(0, &mut output);
            }
        }
        Definition::Sequence { ty } => {
            output.push(SEQUENCE);
            push_compact(ty, &mut output);
        }
        Definition::Array { len, ty } => {
            output.push(ARRAY);
            output.extend_from_slice(&len.to_le_bytes());
            push_compact(ty, &mut output);
        }
        Definition::Tuple { items } => {
            output.push(TUPLE);
            push_compact(u32::try_from(items.len()).unwrap(), &mut output);
            for &item in items {
                push_compact(item, &mut output);
            }
        }
        Definition::Primitive { index } => {
            output.push(PRIMITIVE);
            output.push(index);
        }
        Definition::Compact { ty } => {
            output.push(COMPACT);
            push_compact(ty, &mut output);
        }
        Definition::BitSequence { store, order } => {
            output.push(BIT_SEQUENCE);
            push_compact(store, &mut output);
            push_compact(order, &mut output);
        }
    }
    push_compact(0, &mut output);
    output
}

/// Reads `bytes` as one type of a registry of `type_count` types, before its facts are marked.
pub(crate) fn read(bytes: &[u8], type_count: u32, fixed_size: Option<u32>) -> Type<'_> {
    let (source, _rest) = portable::decode_portable_type(bytes, type_count).unwrap();
    let path = source.path.into_iter().map(Result::unwrap).collect();
    Type {
        source,
        path,
        fixed_size,
        max_size: None,
        recursive: false,
        inhabited: false,
        reachable_from_input: false,
        path_ownership: PathOwnership::Owner,
    }
}

/// Returns the identity mapping of `count` type ids onto model indices.
pub(crate) fn identity(count: u32) -> Vec<Option<u32>> {
    (0..count).map(Some).collect()
}

/// Returns the field `name` of type `ty`.
pub(crate) const fn field(name: Option<&str>, ty: u32) -> Field<'_> {
    Field { name, ty }
}

/// Returns the variant `name` at wire `index` with `fields`.
pub(crate) const fn variant<'text>(
    name: &'text str,
    index: u8,
    fields: &'text [Field<'text>],
) -> Variant<'text> {
    Variant { name, index, fields }
}

/// Returns the type id `index`.
pub(crate) const fn id(index: u32) -> TypeId {
    TypeId::new(index)
}
