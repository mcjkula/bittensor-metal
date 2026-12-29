//! The layout declarations of the C target: structs, aliases, fields, and field types.

use bittensor_metadata::registry::{Primitive, TypeId};

/// A primitive that C holds in one scalar of at most eight bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scalar {
    /// `BtBool`, one byte validated to `0` or `1`.
    Bool,
    /// `char`, a Unicode scalar value in four bytes.
    Char,
    /// `u8`.
    U8,
    /// `u16`.
    U16,
    /// `u32`.
    U32,
    /// `u64`.
    U64,
    /// `i8`.
    I8,
    /// `i16`.
    I16,
    /// `i32`.
    I32,
    /// `i64`.
    I64,
}

impl Scalar {
    /// Returns the scalar of `primitive`, or `None` for a string or an integer wider than eight
    /// bytes.
    pub const fn of(primitive: Primitive) -> Option<Self> {
        match primitive {
            Primitive::Bool => Some(Self::Bool),
            Primitive::Char => Some(Self::Char),
            Primitive::U8 => Some(Self::U8),
            Primitive::U16 => Some(Self::U16),
            Primitive::U32 => Some(Self::U32),
            Primitive::U64 => Some(Self::U64),
            Primitive::I8 => Some(Self::I8),
            Primitive::I16 => Some(Self::I16),
            Primitive::I32 => Some(Self::I32),
            Primitive::I64 => Some(Self::I64),
            Primitive::Str
            | Primitive::U128
            | Primitive::U256
            | Primitive::I128
            | Primitive::I256 => None,
        }
    }

    /// Returns the C type of the scalar.
    pub const fn c_name(self) -> &'static str {
        match self {
            Self::Bool => "BtBool",
            Self::U8 => "uint8_t",
            Self::Char | Self::U32 => "uint32_t",
            Self::U16 => "uint16_t",
            Self::U64 => "uint64_t",
            Self::I8 => "int8_t",
            Self::I16 => "int16_t",
            Self::I32 => "int32_t",
            Self::I64 => "int64_t",
        }
    }

    /// Returns the Rust primitive type name mirroring this scalar.
    pub const fn rust_name(self) -> &'static str {
        match self {
            Self::Bool | Self::U8 => "u8",
            Self::Char | Self::U32 => "u32",
            Self::U16 => "u16",
            Self::U64 => "u64",
            Self::I8 => "i8",
            Self::I16 => "i16",
            Self::I32 => "i32",
            Self::I64 => "i64",
        }
    }
}

/// What a pointer field points at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PointerTarget {
    /// A declaration of the target or of the base header.
    Named(String),
    /// A scalar.
    Scalar(Scalar),
    /// A value of zero bytes.
    Void,
}

/// The type of one C field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldType {
    /// Opaque 8-byte-aligned byte storage: `BT_ALIGN(8) uint8_t storage[N];`.
    AlignedStorage(u32),
    /// An anonymous struct of fields.
    Fields(Vec<Field>),
    /// A declaration of the target or of the base header.
    Named(String),
    /// A pointer to constant data: to one value, or to the first of `len` values.
    Pointer {
        /// What it points at.
        target: PointerTarget,
        /// Whether it points at a sequence.
        many: bool,
    },
    /// A scalar.
    Scalar(Scalar),
    /// `size_t`.
    Size,
    /// `BtSlice`.
    Slice,
    /// An anonymous union of alternatives.
    UnionFields(Vec<Field>),
}

/// One C field, with the upstream name it was derived from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    /// The C name.
    pub name: String,
    /// The C type.
    pub ty: FieldType,
    /// The array length, when the field is an array.
    pub array_len: Option<u32>,
    /// The upstream name, when it differs from a fixed C name.
    pub source: Option<String>,
}

/// The cursor facts of a decoded sequence cursor declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    /// The `PascalCase` base of the names derived from the view.
    pub base_pascal: String,
    /// The `snake_case` base of the functions derived from the view.
    pub base_snake: String,
    /// The item type a cursor yields.
    pub item_type: String,
    /// The function that advances the cursor.
    pub next_function: String,
    /// The declaration of a cursor's dynamic item, if any.
    pub item_value_type: Option<String>,
}

/// One C `typedef <target> <name>;` alias (used for deduplicated fieldless enums).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alias {
    /// The C alias name.
    pub name: String,
    /// The underlying C type (such as `uint8_t`).
    pub target: String,
    /// The upstream scale-info path or operation it was derived from.
    pub source: String,
    /// The scale-info type id it lays out.
    pub type_id: Option<TypeId>,
}

/// One C struct declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
    /// The C name.
    pub name: String,
    /// The fields; none makes the struct opaque.
    pub fields: Vec<Field>,
    /// The upstream path or operation it was derived from.
    pub source: String,
    /// The type it lays out, when it lays out one.
    pub type_id: Option<TypeId>,
    /// The model index of that type.
    pub type_index: Option<u32>,
    /// The cursor facts, for a decoded sequence cursor.
    pub view: Option<View>,
    /// Whether an input reaches the declaration.
    pub is_input: bool,
}

const _: () = assert!(size_of::<Field>() == 88, "a name, a type, an extent and a source");
const _: () = assert!(size_of::<Struct>() == 216, "a declaration with its view");
