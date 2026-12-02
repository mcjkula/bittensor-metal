//! The value node a cursor publishes: the header's `BittensorMetalCursorNode` and the value,
//! primitive and bit sequence it holds.
//!
//! Every byte of a node is a field, padding included, so a written node is zero-initialized with
//! only its active fields set.

use core::mem::{MaybeUninit, offset_of};
use core::ptr::{self, NonNull};
use core::{fmt, slice};

use metadata::cursor::{Node, Shape};
use metadata::registry::bits::{BitOrder, BitStore};
use metadata::value::{self, CompactKind, Scalar};

use crate::range::Separated;
use crate::slice::{MutSlice, Slice};
use crate::status::Status;

/// Whether addresses are 64 bits wide; the header has a 64-bit and a 32-bit layout.
const WIDE: bool = size_of::<usize>() == size_of::<u64>();

/// Bytes of a value's primitive payload: the widest primitive, a 256-bit integer.
const PRIMITIVE_BYTES: usize = value::BYTES_256;

/// Bytes between the bit length and the borrowed bits of a bit sequence: none where an address
/// is four bytes wide.
const BIT_SEQUENCE_GAP: usize = if WIDE { 4 } else { 0 };

/// Bytes of `BittensorMetalBitSequence`.
const BIT_SEQUENCE_BYTES: usize = if WIDE { 32 } else { 20 };

/// Offset of the borrowed bits in `BittensorMetalBitSequence`.
const BIT_SEQUENCE_BYTES_OFFSET: usize = if WIDE { 16 } else { 12 };

/// Bytes of `BittensorMetalBitSequenceFormat`.
const BIT_SEQUENCE_FORMAT_BYTES: usize = 2;

/// Bytes of `BittensorMetalValueNode`.
const VALUE_BYTES: usize = 40;

/// Offset of the first union of `BittensorMetalValueNode`.
const DETAIL_OFFSET: usize = 5;

/// Offset of the second union of `BittensorMetalValueNode`.
const PAYLOAD_OFFSET: usize = 8;

/// Bytes of `BittensorMetalCursorNode`.
const NODE_BYTES: usize = if WIDE { 112 } else { 80 };

/// Offset of the type id in `BittensorMetalCursorNode`.
const NODE_TYPE_ID_OFFSET: usize = if WIDE { 104 } else { 72 };

/// Bytes after a node's depth, up to its alignment.
const NODE_TAIL: usize = 3;

/// `BITTENSOR_METAL_VALUE_KIND_COMPOSITE`.
pub(crate) const KIND_COMPOSITE: u8 = 0;

/// `BITTENSOR_METAL_VALUE_KIND_VARIANT`.
pub(crate) const KIND_VARIANT: u8 = 1;

/// `BITTENSOR_METAL_VALUE_KIND_SEQUENCE`.
pub(crate) const KIND_SEQUENCE: u8 = 2;

/// `BITTENSOR_METAL_VALUE_KIND_ARRAY`.
pub(crate) const KIND_ARRAY: u8 = 3;

/// `BITTENSOR_METAL_VALUE_KIND_TUPLE`.
pub(crate) const KIND_TUPLE: u8 = 4;

/// `BITTENSOR_METAL_VALUE_KIND_PRIMITIVE`.
pub(crate) const KIND_PRIMITIVE: u8 = 5;

/// `BITTENSOR_METAL_VALUE_KIND_COMPACT`.
pub(crate) const KIND_COMPACT: u8 = 6;

/// `BITTENSOR_METAL_VALUE_KIND_BIT_SEQUENCE`.
pub(crate) const KIND_BIT_SEQUENCE: u8 = 7;

/// `BITTENSOR_METAL_PRIMITIVE_KIND_BOOL`.
pub(crate) const PRIMITIVE_BOOL: u8 = 0;

/// `BITTENSOR_METAL_PRIMITIVE_KIND_STRING`.
pub(crate) const PRIMITIVE_STRING: u8 = 1;

/// `BITTENSOR_METAL_PRIMITIVE_KIND_U8`.
pub(crate) const PRIMITIVE_U8: u8 = 2;

/// `BITTENSOR_METAL_PRIMITIVE_KIND_U16`.
pub(crate) const PRIMITIVE_U16: u8 = 3;

/// `BITTENSOR_METAL_PRIMITIVE_KIND_U32`.
pub(crate) const PRIMITIVE_U32: u8 = 4;

/// `BITTENSOR_METAL_PRIMITIVE_KIND_U64`.
pub(crate) const PRIMITIVE_U64: u8 = 5;

/// `BITTENSOR_METAL_PRIMITIVE_KIND_U128`.
pub(crate) const PRIMITIVE_U128: u8 = 6;

/// `BITTENSOR_METAL_PRIMITIVE_KIND_U256`.
pub(crate) const PRIMITIVE_U256: u8 = 7;

/// `BITTENSOR_METAL_PRIMITIVE_KIND_I8`.
pub(crate) const PRIMITIVE_I8: u8 = 8;

/// `BITTENSOR_METAL_PRIMITIVE_KIND_I16`.
pub(crate) const PRIMITIVE_I16: u8 = 9;

/// `BITTENSOR_METAL_PRIMITIVE_KIND_I32`.
pub(crate) const PRIMITIVE_I32: u8 = 10;

/// `BITTENSOR_METAL_PRIMITIVE_KIND_I64`.
pub(crate) const PRIMITIVE_I64: u8 = 11;

/// `BITTENSOR_METAL_PRIMITIVE_KIND_I128`.
pub(crate) const PRIMITIVE_I128: u8 = 12;

/// `BITTENSOR_METAL_PRIMITIVE_KIND_I256`.
pub(crate) const PRIMITIVE_I256: u8 = 13;

/// `BITTENSOR_METAL_PRIMITIVE_KIND_CHAR`.
pub(crate) const PRIMITIVE_CHAR: u8 = 14;

/// `BITTENSOR_METAL_COMPACT_KIND_UNIT`.
pub(crate) const COMPACT_UNIT: u8 = 0;

/// `BITTENSOR_METAL_COMPACT_KIND_U8`.
pub(crate) const COMPACT_U8: u8 = 1;

/// `BITTENSOR_METAL_COMPACT_KIND_U16`.
pub(crate) const COMPACT_U16: u8 = 2;

/// `BITTENSOR_METAL_COMPACT_KIND_U32`.
pub(crate) const COMPACT_U32: u8 = 3;

/// `BITTENSOR_METAL_COMPACT_KIND_U64`.
pub(crate) const COMPACT_U64: u8 = 4;

/// `BITTENSOR_METAL_COMPACT_KIND_U128`.
pub(crate) const COMPACT_U128: u8 = 5;

/// `BITTENSOR_METAL_BIT_STORE_U8`: the width in bits.
pub(crate) const STORE_U8: u8 = 8;

/// `BITTENSOR_METAL_BIT_STORE_U16`.
pub(crate) const STORE_U16: u8 = 16;

/// `BITTENSOR_METAL_BIT_STORE_U32`.
pub(crate) const STORE_U32: u8 = 32;

/// `BITTENSOR_METAL_BIT_STORE_U64`.
pub(crate) const STORE_U64: u8 = 64;

/// `BITTENSOR_METAL_BIT_ORDER_LSB0`.
pub(crate) const ORDER_LSB0: u8 = 0;

/// `BITTENSOR_METAL_BIT_ORDER_MSB0`.
pub(crate) const ORDER_MSB0: u8 = 1;

/// An absent name or bytes: a null pointer and no length.
const ABSENT: Slice = Slice { ptr: ptr::null(), len: 0 };

/// The zeroed primitive, from which a primitive payload is set.
const ZERO_PRIMITIVE: Primitive = Primitive { u256: [0; value::BYTES_256] };

/// The header's `BittensorMetalBitSequenceFormat`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct BitSequenceFormat {
    /// Bits of a store: 8, 16, 32 or 64.
    pub store: u8,
    /// `BITTENSOR_METAL_BIT_ORDER_LSB0` or `BITTENSOR_METAL_BIT_ORDER_MSB0`.
    pub order: u8,
}

const _: () = assert!(
    size_of::<BitSequenceFormat>() == BIT_SEQUENCE_FORMAT_BYTES
        && align_of::<BitSequenceFormat>() == 1,
    "BittensorMetalBitSequenceFormat layout",
);

/// The header's `BittensorMetalBitSequence`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct BitSequence {
    /// The type of the store.
    pub bit_store_type: u32,
    /// The type of the order.
    pub bit_order_type: u32,
    /// Number of bits.
    pub bit_len: u32,
    /// The alignment gap before `bytes`, kept zero.
    pub gap: [u8; BIT_SEQUENCE_GAP],
    /// The stored bits.
    pub bytes: Slice,
}

const _: () = assert!(
    size_of::<BitSequence>() == BIT_SEQUENCE_BYTES
        && align_of::<BitSequence>() == align_of::<usize>()
        && offset_of!(BitSequence, bytes) == BIT_SEQUENCE_BYTES_OFFSET,
    "BittensorMetalBitSequence layout",
);

/// The header's `BittensorMetalPrimitive`: the primitive the kind selects.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Primitive {
    /// A `bool`, 0 or 1.
    pub boolean: u8,
    /// A `str`, borrowed.
    pub string: Slice,
    /// A `u8`.
    pub u8: u8,
    /// A `u16`.
    pub u16: u16,
    /// A `u32`.
    pub u32: u32,
    /// A `u64`.
    pub u64: u64,
    /// A `u128`, little-endian.
    pub u128: [u8; value::BYTES_128],
    /// A `u256`, little-endian.
    pub u256: [u8; value::BYTES_256],
    /// An `i8`.
    pub i8: i8,
    /// An `i16`.
    pub i16: i16,
    /// An `i32`.
    pub i32: i32,
    /// An `i64`.
    pub i64: i64,
    /// An `i128`, little-endian two's complement.
    pub i128: [u8; value::BYTES_128],
    /// An `i256`, little-endian two's complement.
    pub i256: [u8; value::BYTES_256],
    /// A `char`, as its Unicode scalar.
    pub character: u32,
    /// A bit sequence.
    pub bit_sequence: BitSequence,
}

const _: () = assert!(
    size_of::<Primitive>() == PRIMITIVE_BYTES && align_of::<Primitive>() == align_of::<u64>(),
    "BittensorMetalPrimitive layout",
);

/// The first anonymous union of `BittensorMetalValueNode`: the detail the kind selects.
#[derive(Clone, Copy)]
#[repr(C)]
pub union KindDetail {
    /// The primitive kind, for a primitive.
    pub primitive: u8,
    /// The compact kind, for a compact.
    pub compact_kind: u8,
    /// The variant index, for an enum value.
    pub variant_index: u8,
    /// The store and order, for a bit sequence.
    pub bit_sequence_format: BitSequenceFormat,
}

const _: () = assert!(
    size_of::<KindDetail>() == BIT_SEQUENCE_FORMAT_BYTES && align_of::<KindDetail>() == 1,
    "the first union of BittensorMetalValueNode",
);

/// The second anonymous union of `BittensorMetalValueNode`: the payload the kind selects.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The primitive, for a primitive or a bit sequence.
    pub primitive_value: Primitive,
    /// The integer, little-endian, for a compact.
    pub compact_le: [u8; value::BYTES_128],
}

const _: () = assert!(
    size_of::<Payload>() == PRIMITIVE_BYTES && align_of::<Payload>() == align_of::<u64>(),
    "the second union of BittensorMetalValueNode",
);

/// The header's `BittensorMetalValueNode`: a value's kind, children and payload.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct ValueNode {
    /// Number of children.
    pub child_count: u32,
    /// The value kind.
    pub kind: u8,
    /// The detail the kind selects.
    pub detail: KindDetail,
    /// The alignment gap before the payload, kept zero.
    pub gap: u8,
    /// The payload the kind selects.
    pub payload: Payload,
}

const _: () = assert!(
    size_of::<ValueNode>() == VALUE_BYTES
        && align_of::<ValueNode>() == align_of::<u64>()
        && offset_of!(ValueNode, detail) == DETAIL_OFFSET
        && offset_of!(ValueNode, payload) == PAYLOAD_OFFSET,
    "BittensorMetalValueNode layout",
);

/// The header's `BittensorMetalCursorNode`: one value a cursor visits.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct CursorNode {
    /// The value.
    pub value: ValueNode,
    /// The value's own encoding, up to its first child.
    pub encoded: Slice,
    /// The name of the field that holds it; null when absent.
    pub field_name: Slice,
    /// The type name of that field; null when absent.
    pub type_name: Slice,
    /// The variant name of an enum value; null when absent.
    pub variant_name: Slice,
    /// The type of the value.
    pub type_id: u32,
    /// Levels between the root and the value.
    pub depth: u8,
    /// The bytes up to the node's alignment, kept zero.
    pub tail: [u8; NODE_TAIL],
}

const _: () = assert!(
    size_of::<CursorNode>() == NODE_BYTES
        && align_of::<CursorNode>() == align_of::<u64>()
        && offset_of!(CursorNode, encoded) == VALUE_BYTES
        && offset_of!(CursorNode, type_id) == NODE_TYPE_ID_OFFSET,
    "BittensorMetalCursorNode layout",
);

/// The header's `BittensorMetalCursorNodeMutSlice`: room for nodes the caller lends.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct CursorNodeMutSlice {
    /// The first node, or null when `len` is zero.
    pub ptr: *mut CursorNode,
    /// Number of nodes.
    pub len: usize,
}

const _: () = assert!(
    size_of::<CursorNodeMutSlice>() == size_of::<Slice>()
        && align_of::<CursorNodeMutSlice>() == align_of::<usize>(),
    "BittensorMetalCursorNodeMutSlice layout",
);

impl fmt::Debug for Primitive {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Primitive").finish_non_exhaustive()
    }
}

impl fmt::Debug for KindDetail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("KindDetail").finish_non_exhaustive()
    }
}

impl fmt::Debug for Payload {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Payload").finish_non_exhaustive()
    }
}

impl CursorNode {
    /// The zeroed node, which a call publishes when the value is complete.
    pub const ZERO: Self = Self {
        value: ValueNode {
            child_count: 0,
            kind: 0,
            detail: KindDetail { bit_sequence_format: BitSequenceFormat { store: 0, order: 0 } },
            gap: 0,
            payload: Payload { primitive_value: ZERO_PRIMITIVE },
        },
        encoded: ABSENT,
        field_name: ABSENT,
        type_name: ABSENT,
        variant_name: ABSENT,
        type_id: 0,
        depth: 0,
        tail: [0; NODE_TAIL],
    };
}

/// One potentially uninitialized [`CursorNode`] slot in a caller's batch scratch array.
#[repr(transparent)]
pub(crate) struct UninitCursorNode(
    #[expect(
        clippy::disallowed_types,
        reason = "caller-supplied CursorNode scratch may be uninitialized (docs/SAFETY.md)"
    )]
    MaybeUninit<CursorNode>,
);

const _: () = assert!(
    size_of::<UninitCursorNode>() == size_of::<CursorNode>(),
    "UninitCursorNode has the same size as CursorNode"
);

impl UninitCursorNode {
    /// Reinterprets an admitted, aligned, separated `CursorNode` staging slice as
    /// `&mut [UninitCursorNode]` without asserting that caller scratch bytes are initialized.
    ///
    /// # Safety
    ///
    /// `nodes` came from `metadata::value::staging` (non-null, aligned for `CursorNode`, whole
    /// multiple of `size_of::<CursorNode>()`, `<= isize::MAX`), and `separated` proves exclusive
    /// write access for `'call`.
    #[expect(
        clippy::disallowed_types,
        reason = "raw byte slice must accept uninitialized caller staging before aligning to UninitCursorNode (UNINIT-2)"
    )]
    pub(crate) unsafe fn slice_from_staging<'call>(
        nodes: MutSlice,
        separated: Separated,
    ) -> Result<&'call mut [Self], Status> {
        let Separated { .. } = separated;
        let _: Option<_> = nodes.extent().range().map_err(Status::extent)?;
        if !nodes.ptr.addr().is_multiple_of(align_of::<Self>())
            || !nodes.len.is_multiple_of(size_of::<Self>())
        {
            return Err(Status::MisalignedBuffer);
        }
        let count = nodes.len / size_of::<Self>();
        if count == 0 {
            return Ok(&mut []);
        }
        // SAFETY: `nodes` is non-null, spans `nodes.len` bytes within `isize::MAX`, is exclusively
        // lent for `'call`, and `MaybeUninit<u8>` accepts uninitialized bytes at alignment 1.
        let raw =
            unsafe { slice::from_raw_parts_mut(nodes.ptr.cast::<MaybeUninit<u8>>(), nodes.len) };
        // SAFETY: `UninitCursorNode` is `#[repr(transparent)]` over `MaybeUninit<CursorNode>`,
        // which accepts every byte state including uninitialized bytes.
        let (prefix, middle, suffix) = unsafe { raw.align_to_mut::<Self>() };
        if !prefix.is_empty() || !suffix.is_empty() || middle.len() != count {
            return Err(Status::MisalignedBuffer);
        }
        Ok(middle)
    }

    /// Writes `node` directly into this slot without reading any prior (possibly uninitialized)
    /// bytes or staging an 80-byte stack copy.
    pub(crate) fn replace(&mut self, node: &Node<'_>) {
        // SAFETY: `self` is aligned, exclusively borrowed, and writable for one `CursorNode`.
        unsafe { write_node_into(node, NonNull::from(self).cast::<CursorNode>()) };
    }
}

/// An admitted writable destination for one [`CursorNode`], used with
/// [`metadata::cursor::progress::Progress::next_node_into`].
pub(crate) struct NodeSlot(NonNull<CursorNode>);

impl NodeSlot {
    /// Wraps an admitted, aligned, writable, separated destination.
    ///
    /// # Safety
    ///
    /// `destination` is aligned and valid for writing one [`CursorNode`] and is separated from
    /// every buffer the node lends.
    pub(crate) const unsafe fn new(destination: NonNull<CursorNode>) -> Self {
        Self(destination)
    }

    /// Publishes `node`, or the zeroed node after exhaustion, into `slot` directly without staging
    /// an 80-byte `CursorNode` copy on the stack.
    pub(crate) fn write(node: Option<&Node<'_>>, slot: &mut Self) {
        let Some(present) = node else {
            // SAFETY: the constructor guarantees `slot.0` is aligned, writable and separated.
            unsafe { slot.0.write_bytes(0, 1) };
            return;
        };
        // SAFETY: the constructor guarantees `slot.0` is aligned, writable and separated.
        unsafe { write_node_into(present, slot.0) };
    }
}

/// Bytes occupied by `ValueNode::detail` and `ValueNode::gap`.
const DETAIL_AND_GAP_BYTES: usize = size_of::<[u8; 2]>() + size_of::<u8>();

/// Number of 8-byte words in `ValueNode::payload`.
const PAYLOAD_WORDS: usize = PRIMITIVE_BYTES / size_of::<u64>();

/// Offset of `ValueNode::payload` from the start of [`CursorNode`], in 8-byte words.
const PAYLOAD_WORD_OFFSET: usize =
    (offset_of!(CursorNode, value) + offset_of!(ValueNode, payload)) / size_of::<u64>();

/// Writes `present` directly into `destination` without staging an 80-byte [`CursorNode`] or a
/// 40-byte [`ValueNode`] on the stack.
///
/// # Safety
///
/// `destination` is aligned and valid for writing one [`CursorNode`] and is separated from every
/// buffer `present` lends.
// reason: one shared out-of-line writer serves both `NodeSlot::write` and `CursorNode::replace`,
// keeping `next_node_into_dyn` small and avoiding 80-byte stack copies on Cortex-M33 (PR1/PR2/PR3).
#[inline(never)]
unsafe fn write_node_into(present: &Node<'_>, destination: NonNull<CursorNode>) {
    let base = destination.as_ptr().cast::<u8>();
    let value_base = base.wrapping_add(offset_of!(CursorNode, value));
    let payload_base = value_base.wrapping_add(offset_of!(ValueNode, payload));
    let child_count = u32::try_from(present.child_count).unwrap_or(u32::MAX);
    // SAFETY: `destination` is writable for `CursorNode`; each field offset lies within it.
    unsafe { write_node_field(value_base, offset_of!(ValueNode, child_count), child_count) };
    // SAFETY: as above; `detail` and `gap` occupy bytes 5..8 of `ValueNode`.
    unsafe {
        write_node_field(value_base, offset_of!(ValueNode, detail), [0_u8; DETAIL_AND_GAP_BYTES]);
    }
    const {
        assert!(
            (offset_of!(CursorNode, value) + offset_of!(ValueNode, payload))
                .is_multiple_of(align_of::<u64>())
                && PRIMITIVE_BYTES == PAYLOAD_WORDS * size_of::<u64>()
                && align_of::<CursorNode>() >= align_of::<u64>(),
            "CursorNode value payload is four 8-byte-aligned u64 words",
        );
    }
    if !matches!(present.value, Shape::Primitive(Scalar::U256(_) | Scalar::I256(_))) {
        let payload_words = destination
            .as_ptr()
            .cast::<u64>()
            .wrapping_add(PAYLOAD_WORD_OFFSET)
            .cast::<[u64; PAYLOAD_WORDS]>();
        // SAFETY: `destination` is `align_of::<u64>()`-aligned and `payload_words` points to
        // `PAYLOAD_WORDS` writable 8-byte words inside `ValueNode::payload`.
        unsafe { payload_words.write([0; PAYLOAD_WORDS]) };
    }
    // SAFETY: `value_base` and `payload_base` are writable inside `destination`.
    let kind = unsafe { write_node_shape(value_base, payload_base, present) };
    // SAFETY: as above.
    unsafe { write_node_field(value_base, offset_of!(ValueNode, kind), kind) };
    // SAFETY: `base` addresses `destination`, writable for all metadata fields.
    unsafe { write_node_metadata(base, present) };
}

/// Writes the shape-specific detail and payload bytes and returns the wire kind tag.
///
/// # Safety
///
/// `value_base` addresses `ValueNode` inside a writable [`CursorNode`] and `payload_base`
/// addresses its 32-byte payload.
#[inline]
unsafe fn write_node_shape(value_base: *mut u8, payload_base: *mut u8, present: &Node<'_>) -> u8 {
    match present.value {
        Shape::Composite => KIND_COMPOSITE,
        Shape::Variant(index) => {
            // SAFETY: `detail` holds `variant_index` at its first byte.
            unsafe { write_node_field(value_base, offset_of!(ValueNode, detail), index) };
            KIND_VARIANT
        }
        Shape::Sequence => KIND_SEQUENCE,
        Shape::Array => KIND_ARRAY,
        Shape::Tuple => KIND_TUPLE,
        Shape::Primitive(scalar) => {
            // SAFETY: `detail` holds `primitive` at its first byte.
            unsafe {
                write_node_field(
                    value_base,
                    offset_of!(ValueNode, detail),
                    primitive_kind(&scalar),
                );
            }
            // SAFETY: `payload_base` is zeroed beyond the active primitive.
            unsafe { write_scalar(payload_base, &scalar) };
            KIND_PRIMITIVE
        }
        Shape::Compact(compact) => {
            // SAFETY: `detail` holds `compact_kind` at its first byte.
            unsafe {
                write_node_field(
                    value_base,
                    offset_of!(ValueNode, detail),
                    compact_kind(compact.kind),
                );
            }
            // SAFETY: `payload_base` is zeroed and holds 16 bytes for `compact_le`.
            unsafe { write_node_field(payload_base, 0, compact.value.to_le_bytes()) };
            KIND_COMPACT
        }
        Shape::BitSequence(bits) => {
            let format = BitSequenceFormat {
                store: store_bits(bits.format.store),
                order: order_index(bits.format.order),
            };
            // SAFETY: `detail` holds `bit_sequence_format`.
            unsafe { write_node_field(value_base, offset_of!(ValueNode, detail), format) };
            let sequence = BitSequence {
                bit_store_type: bits.store_type.get(),
                bit_order_type: bits.order_type.get(),
                bit_len: bits.bit_len,
                gap: [0; BIT_SEQUENCE_GAP],
                bytes: borrowed(bits.bytes),
            };
            // SAFETY: `payload_base` is zeroed and holds `BitSequence`.
            unsafe { write_node_field(payload_base, 0, sequence) };
            KIND_BIT_SEQUENCE
        }
    }
}

/// Writes the metadata slices, type id, depth and tail bytes of `present` into `base`.
///
/// # Safety
///
/// `base` addresses an aligned, writable [`CursorNode`] separated from `present`'s slices.
#[inline]
unsafe fn write_node_metadata(base: *mut u8, present: &Node<'_>) {
    // SAFETY: each field offset lies within `CursorNode`.
    unsafe { write_node_field(base, offset_of!(CursorNode, encoded), borrowed(present.encoded)) };
    let field_name = present.field_name.map(borrowed).unwrap_or(ABSENT);
    // SAFETY: as above.
    unsafe { write_node_field(base, offset_of!(CursorNode, field_name), field_name) };
    let type_name = present.type_name.map(borrowed).unwrap_or(ABSENT);
    // SAFETY: as above.
    unsafe { write_node_field(base, offset_of!(CursorNode, type_name), type_name) };
    let variant_name = present.variant_name.map(borrowed).unwrap_or(ABSENT);
    // SAFETY: as above.
    unsafe { write_node_field(base, offset_of!(CursorNode, variant_name), variant_name) };
    // SAFETY: as above.
    unsafe { write_node_field(base, offset_of!(CursorNode, type_id), present.type_id.get()) };
    // SAFETY: as above.
    unsafe { write_node_field(base, offset_of!(CursorNode, depth), present.depth) };
    // SAFETY: as above.
    unsafe { write_node_field(base, offset_of!(CursorNode, tail), [0_u8; NODE_TAIL]) };
}

/// Writes `scalar` into the zeroed 32-byte payload at `payload_base`.
///
/// # Safety
///
/// `payload_base` is writable for `PRIMITIVE_BYTES` bytes.
unsafe fn write_scalar(payload_base: *mut u8, scalar: &Scalar<'_>) {
    match *scalar {
        Scalar::Bool(flag) => {
            // SAFETY: the caller guarantees `payload_base` holds `PRIMITIVE_BYTES` bytes.
            unsafe { write_node_field(payload_base, 0, u8::from(flag)) };
        }
        Scalar::Str(text) => {
            // SAFETY: as above.
            unsafe { write_node_field(payload_base, 0, borrowed(text)) };
        }
        Scalar::U8(integer) => {
            // SAFETY: as above.
            unsafe { write_node_field(payload_base, 0, integer) };
        }
        Scalar::U16(integer) => {
            // SAFETY: as above.
            unsafe { write_node_field(payload_base, 0, integer) };
        }
        Scalar::U32(integer) => {
            // SAFETY: as above.
            unsafe { write_node_field(payload_base, 0, integer) };
        }
        Scalar::U64(integer) => {
            // SAFETY: as above.
            unsafe { write_node_field(payload_base, 0, integer) };
        }
        Scalar::U128(integer) | Scalar::I128(integer) => {
            // SAFETY: as above.
            unsafe { write_node_field(payload_base, 0, integer) };
        }
        Scalar::U256(integer) | Scalar::I256(integer) => {
            // SAFETY: as above.
            unsafe { write_node_field(payload_base, 0, integer) };
        }
        Scalar::I8(integer) => {
            // SAFETY: as above.
            unsafe { write_node_field(payload_base, 0, integer) };
        }
        Scalar::I16(integer) => {
            // SAFETY: as above.
            unsafe { write_node_field(payload_base, 0, integer) };
        }
        Scalar::I32(integer) => {
            // SAFETY: as above.
            unsafe { write_node_field(payload_base, 0, integer) };
        }
        Scalar::I64(integer) => {
            // SAFETY: as above.
            unsafe { write_node_field(payload_base, 0, integer) };
        }
        Scalar::Char(character) => {
            // SAFETY: as above.
            unsafe { write_node_field(payload_base, 0, u32::from(character)) };
        }
    }
}

/// Writes `value` at `offset` bytes from `base` inside an admitted [`CursorNode`].
///
/// # Safety
///
/// `base.wrapping_add(offset)` is writable for `size_of::<T>()` bytes.
unsafe fn write_node_field<T>(base: *mut u8, offset: usize, value: T) {
    // SAFETY: the caller guarantees `base + offset` is writable for `T`.
    unsafe { base.wrapping_add(offset).cast::<T>().write_unaligned(value) };
}

/// The slice that borrows `bytes`.
const fn borrowed(bytes: &[u8]) -> Slice {
    Slice { ptr: bytes.as_ptr(), len: bytes.len() }
}

/// The `BITTENSOR_METAL_PRIMITIVE_KIND_*` of `scalar`.
const fn primitive_kind(scalar: &Scalar<'_>) -> u8 {
    match *scalar {
        Scalar::Bool(_) => PRIMITIVE_BOOL,
        Scalar::Str(_) => PRIMITIVE_STRING,
        Scalar::U8(_) => PRIMITIVE_U8,
        Scalar::U16(_) => PRIMITIVE_U16,
        Scalar::U32(_) => PRIMITIVE_U32,
        Scalar::U64(_) => PRIMITIVE_U64,
        Scalar::U128(_) => PRIMITIVE_U128,
        Scalar::U256(_) => PRIMITIVE_U256,
        Scalar::I8(_) => PRIMITIVE_I8,
        Scalar::I16(_) => PRIMITIVE_I16,
        Scalar::I32(_) => PRIMITIVE_I32,
        Scalar::I64(_) => PRIMITIVE_I64,
        Scalar::I128(_) => PRIMITIVE_I128,
        Scalar::I256(_) => PRIMITIVE_I256,
        Scalar::Char(_) => PRIMITIVE_CHAR,
    }
}

/// The `BITTENSOR_METAL_COMPACT_KIND_*` of `kind`.
const fn compact_kind(kind: CompactKind) -> u8 {
    match kind {
        CompactKind::Unit => COMPACT_UNIT,
        CompactKind::U8 => COMPACT_U8,
        CompactKind::U16 => COMPACT_U16,
        CompactKind::U32 => COMPACT_U32,
        CompactKind::U64 => COMPACT_U64,
        CompactKind::U128 => COMPACT_U128,
    }
}

/// The `BITTENSOR_METAL_BIT_STORE_*` of `store`: its width in bits.
const fn store_bits(store: BitStore) -> u8 {
    match store {
        BitStore::U8 => STORE_U8,
        BitStore::U16 => STORE_U16,
        BitStore::U32 => STORE_U32,
        BitStore::U64 => STORE_U64,
    }
}

/// The `BITTENSOR_METAL_BIT_ORDER_*` of `order`.
const fn order_index(order: BitOrder) -> u8 {
    match order {
        BitOrder::Lsb0 => ORDER_LSB0,
        BitOrder::Msb0 => ORDER_MSB0,
    }
}

#[cfg(test)]
mod tests {
    use metadata::registry::{TypeId, bits};
    use metadata::value::{self, Compact};

    use super::*;
    use crate::admission;

    /// The type of the node a test converts.
    const NODE_TYPE: u32 = 3;

    /// The type of the store of a test bit sequence.
    const STORE_TYPE: u32 = 7;

    /// The type of the order of a test bit sequence.
    const ORDER_TYPE: u32 = 8;

    /// The variant index of a test enum value.
    const VARIANT: u8 = 9;

    /// The primitive of a test primitive value.
    const PRIMITIVE: u64 = 42;

    /// The compact length prefix of one bit.
    const ONE_BIT: u8 = 4;

    /// The highest bit of a byte, the first bit of a most-significant-first store.
    const MSB: u8 = 0x80;

    /// The bits of the test bit sequence of the carrier test.
    static BIT_BYTES: [u8; 1] = [1];

    /// The bytes `slice` describes.
    fn named(slice: Slice) -> &'static [u8] {
        // SAFETY: every slice of a converted node borrows a static test input.
        unsafe { admission::input(slice) }.unwrap()
    }

    /// The bytes of `value`, padding and inactive union bytes included.
    fn bytes_of<T>(value: &T) -> &[u8] {
        // SAFETY: every byte of a node mirror is a field, so the value is initialized throughout.
        unsafe { slice::from_raw_parts(ptr::from_ref(value).cast(), size_of::<T>()) }
    }

    /// A node of `value` with names and two children.
    const fn node(value: &Shape<'static, value::BitSequence<'static>>) -> Node<'static> {
        Node {
            type_id: TypeId::new(NODE_TYPE),
            depth: 2,
            field_name: Some(b"field"),
            type_name: Some(b"Type"),
            variant_name: Some(b"variant"),
            child_count: 2,
            encoded: &[0],
            value: *value,
        }
    }

    /// Asserts that the payload of `converted` is the payload of `shape`, zero beyond it.
    fn check_payload(shape: &Shape<'static, value::BitSequence<'static>>, converted: &ValueNode) {
        // SAFETY: every union field is plain bytes.
        let detail = unsafe { converted.detail.variant_index };
        // SAFETY: as above.
        let payload = unsafe { converted.payload.primitive_value };
        match *shape {
            Shape::Composite | Shape::Sequence | Shape::Array | Shape::Tuple => {
                assert_eq!((detail, bytes_of(&payload)), (0, [0; PRIMITIVE_BYTES].as_slice()));
            }
            Shape::Variant(index) => assert_eq!(detail, index),
            // SAFETY: as above.
            Shape::Primitive(_) => assert_eq!(unsafe { payload.u64 }, PRIMITIVE),
            Shape::Compact(_) => {
                // SAFETY: as above.
                let compact = unsafe { converted.payload.compact_le };
                assert_eq!((detail, compact), (COMPACT_UNIT, [0; value::BYTES_128]));
            }
            Shape::BitSequence(_) => {
                // SAFETY: as above.
                let sequence = unsafe { payload.bit_sequence };
                assert_eq!((sequence.bit_len, named(sequence.bytes)), (1, BIT_BYTES.as_slice()));
                assert_eq!(sequence.gap, [0; BIT_SEQUENCE_GAP]);
            }
        }
    }

    /// The encoding of one set bit in `store` and `order`, and the node that converts it.
    fn one_bit(
        store: BitStore,
        order: BitOrder,
        encoded: &mut [u8; 9],
    ) -> (value::BitSequence<'_>, CursorNode) {
        encoded[0] = ONE_BIT;
        let first_set = if order == BitOrder::Lsb0 { 1 } else { store.byte_len() };
        encoded[first_set] = if order == BitOrder::Lsb0 { 1 } else { MSB };
        let encoded = &encoded[..=store.byte_len()];
        let definition = bits::BitSequenceDef {
            store_type: TypeId::new(STORE_TYPE),
            order_type: TypeId::new(ORDER_TYPE),
        };
        let format = bits::BitSequenceFormat { store, order };
        let (decoded, _) = value::decode_bit_sequence_format(format, definition, encoded).unwrap();
        let converted = cursor_node_of(&Node {
            type_id: TypeId::new(NODE_TYPE),
            depth: 0,
            field_name: None,
            type_name: None,
            variant_name: None,
            child_count: 0,
            encoded,
            value: Shape::BitSequence(decoded),
        });
        (decoded, converted)
    }

    fn cursor_node_of(node: &Node<'_>) -> CursorNode {
        #[expect(
            clippy::disallowed_types,
            reason = "tests UninitCursorNode initialization from uninit storage"
        )]
        let mut output = UninitCursorNode(MaybeUninit::uninit());
        output.replace(node);
        // SAFETY: `UninitCursorNode::replace` initialized every byte of `CursorNode`.
        unsafe { output.0.assume_init() }
    }

    #[test]
    fn value_node_carrier_covers_every_kind_and_inactive_union_bytes() {
        let bits = value::BitSequence {
            format: bits::BitSequenceFormat { store: BitStore::U8, order: BitOrder::Lsb0 },
            store_type: TypeId::new(STORE_TYPE),
            order_type: TypeId::new(ORDER_TYPE),
            bit_len: 1,
            bytes: &BIT_BYTES,
        };
        let shapes = [
            (Shape::Composite, KIND_COMPOSITE),
            (Shape::Variant(VARIANT), KIND_VARIANT),
            (Shape::Sequence, KIND_SEQUENCE),
            (Shape::Array, KIND_ARRAY),
            (Shape::Tuple, KIND_TUPLE),
            (Shape::Primitive(Scalar::U64(PRIMITIVE)), KIND_PRIMITIVE),
            (Shape::Compact(Compact { kind: CompactKind::Unit, value: 0 }), KIND_COMPACT),
            (Shape::BitSequence(bits), KIND_BIT_SEQUENCE),
        ];
        for (shape, kind) in shapes {
            let converted = cursor_node_of(&node(&shape));
            let value = converted.value;
            assert_eq!((value.kind, value.child_count, converted.depth), (kind, 2, 2));
            assert_eq!(converted.type_id, NODE_TYPE);
            assert_eq!(named(converted.field_name), b"field");
            assert_eq!(named(converted.type_name), b"Type");
            assert_eq!(named(converted.variant_name), b"variant");
            assert_eq!((value.gap, converted.tail), (0, [0; NODE_TAIL]));
            check_payload(&shape, &value);
        }
    }

    #[test]
    fn shared_value_node_conversion_publishes_every_decoded_bit_sequence_format() {
        let stores = [
            (BitStore::U8, STORE_U8),
            (BitStore::U16, STORE_U16),
            (BitStore::U32, STORE_U32),
            (BitStore::U64, STORE_U64),
        ];
        let orders = [(BitOrder::Lsb0, ORDER_LSB0), (BitOrder::Msb0, ORDER_MSB0)];
        for (store, expected_store) in stores {
            for (order, expected_order) in orders {
                let mut encoded = [0_u8; 9];
                let (decoded, converted) = one_bit(store, order, &mut encoded);
                assert_eq!(converted.value.kind, KIND_BIT_SEQUENCE);
                // SAFETY: the kind is a bit sequence, whose detail is its format.
                let published = unsafe { converted.value.detail.bit_sequence_format };
                assert_eq!((published.store, published.order), (expected_store, expected_order));
                // SAFETY: the kind is a bit sequence, whose payload is a primitive.
                let payload = unsafe { converted.value.payload.primitive_value };
                // SAFETY: the primitive of a bit sequence is the sequence.
                let sequence = unsafe { payload.bit_sequence };
                assert_eq!(sequence.bit_len, 1);
                assert_eq!(
                    (sequence.bytes.ptr, sequence.bytes.len),
                    (decoded.bytes.as_ptr(), decoded.bytes.len())
                );
                assert_eq!((converted.field_name.ptr, converted.field_name.len), (ptr::null(), 0));
            }
        }
    }
}
