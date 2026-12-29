//! Where an encoder is in the type of the value it encodes: the type expected next and the
//! aggregates still open around it.

use bittensor_scale::compact;

use crate::cursor::Shape;
use crate::decode::open::MetadataView;
use crate::decode::table::TypeSummary;
use crate::depth::{self, Depth, DepthError};
use crate::encoder::cursor::Trust;
use crate::encoder::{self, EncodeError, Input};
use crate::registry::bits::BitSequenceDef;
use crate::registry::variant::{IndexedVariants, Variants};
use crate::registry::wire::ViewError;
use crate::registry::{Primitive, TypeDef, TypeId, TypeKind};
use crate::value::{self, Resolver as _};
use crate::{cast, query};

/// Aggregates an encoder keeps open: one per level below the root.
pub(crate) const FRAMES: usize = cast::widen_u8_to_usize(depth::MAX_TYPE_NESTING);

/// Bytes after a one-byte field of a [`Position`] up to the alignment of its `u32` fields.
const PAD_BYTES: usize = size_of::<u32>() - size_of::<u8>();

/// Which aggregate a value opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BranchKind {
    /// A composite.
    Composite,
    /// An enum variant.
    Variant,
    /// A sequence.
    Sequence,
    /// An array.
    Array,
    /// A tuple.
    Tuple,
}

/// A value checked against the expected type and ready to be written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Push {
    /// The type of the value.
    pub type_id: TypeId,
    /// Number of children the value opens.
    pub child_count: usize,
    /// Encoded byte length of this push.
    pub encoded_len: usize,
    /// The aggregate the value opens, if it is one.
    pub branch_kind: Option<BranchKind>,
}

/// An aggregate still open: its type, the index of its next child and its choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub(crate) struct Frame {
    /// The type of the aggregate.
    pub type_id: TypeId,
    /// Index of the next child.
    pub next_child: u32,
    /// The length of a sequence or the index of a variant.
    pub choice: u32,
}

/// The type expected next and the aggregates around it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub(crate) struct Position {
    /// One when a type is expected, zero once the value is complete.
    pub present: u8,
    /// Zero bytes up to the alignment of the type, so a copy writes no indeterminate byte to
    /// the memory a caller owns.
    pub gap: [u8; PAD_BYTES],
    /// The type expected next.
    pub pending: TypeId,
    /// The open aggregates, from the root.
    pub frames: [Frame; FRAMES],
    /// Number of open aggregates.
    pub frame_count: u8,
    /// Zero bytes up to the alignment, as `gap`.
    pub tail: [u8; PAD_BYTES],
}

const _: () = assert!(
    size_of::<Frame>() == 12
        && align_of::<Frame>() == 4
        && size_of::<Position>() == 780
        && align_of::<Position>() == 4,
    "an encoder position has a fixed 32-bit-aligned layout",
);

impl Position {
    /// Returns a position expecting `first`, or a complete one.
    pub(crate) const fn new(first: Option<TypeId>) -> Self {
        let mut position = Self {
            present: 0,
            gap: [0; PAD_BYTES],
            pending: TypeId::new(0),
            frames: [Frame { type_id: TypeId::new(0), next_child: 0, choice: 0 }; FRAMES],
            frame_count: 0,
            tail: [0; PAD_BYTES],
        };
        position.start(first);
        position
    }

    /// Returns the type expected next, or `None` once the value is complete.
    pub(crate) const fn expected_type(&self) -> Result<Option<TypeId>, EncodeError> {
        match self.present {
            0 => Ok(None),
            1 => Ok(Some(self.pending)),
            _ => Err(EncodeError::InvalidCursor),
        }
    }

    /// Returns whether the value is complete.
    pub(crate) const fn done(&self) -> Result<bool, EncodeError> {
        match self.expected_type() {
            Ok(pending) => Ok(pending.is_none() && self.frame_count == 0),
            Err(failure) => Err(failure),
        }
    }

    /// Returns whether the next value is the root of a field.
    pub(crate) const fn at_root(&self) -> Result<bool, EncodeError> {
        match self.expected_type() {
            Ok(pending) => Ok(self.frame_count == 0 && pending.is_some()),
            Err(failure) => Err(failure),
        }
    }

    /// Returns whether the open aggregates are exhausted, so that a value of `child_count`
    /// children completes the field.
    pub(crate) fn completes_after(
        &self,
        metadata: &MetadataView<'_, '_>,
        child_count: usize,
    ) -> Result<bool, EncodeError> {
        if child_count != 0 {
            return Ok(false);
        }
        for frame in self.open() {
            if cast::widen_u32_to_usize(frame.next_child) < child_count_of(metadata, *frame)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Checks `value` against the expected type and returns its encoded length and children.
    pub(crate) fn prepare_push(
        &self,
        metadata: &MetadataView<'_, '_>,
        value: &Input<'_>,
        sequence_length: usize,
        trust: Trust,
    ) -> Result<Push, EncodeError> {
        if trust == Trust::Unverified {
            let _: Option<TypeId> = self.validate_state(metadata)?;
        }
        let Some(type_id) = self.expected_type()? else { return Err(EncodeError::InvalidValue) };
        let summary = metadata.summary_of(type_id).map_err(encoder::looked_up)?;
        prepare_summary_push(metadata, type_id, &summary, value, sequence_length, self.frame_count)
    }

    /// Checks that each open aggregate's last child is the next aggregate or the expected type,
    /// and returns the expected type.
    pub(crate) fn validate_state(
        &self,
        metadata: &MetadataView<'_, '_>,
    ) -> Result<Option<TypeId>, EncodeError> {
        if usize::from(self.frame_count) > FRAMES {
            return Err(EncodeError::InvalidCursor);
        }
        let pending = self.expected_type()?;
        if self.frame_count == 0 {
            let unknown = pending.is_some_and(|type_id| metadata.summary_of(type_id).is_err());
            if unknown {
                return Err(EncodeError::InvalidCursor);
            }
            return Ok(pending);
        }
        let Some(current) = pending else { return Err(EncodeError::InvalidCursor) };
        let open = self.open();
        let after = open.iter().skip(1).map(|next| next.type_id).chain([current]);
        // reason: `after` holds one type for each open frame: the frames after it, then `current`.
        for (frame, expected) in open.iter().zip(after) {
            let Some(last) = frame.next_child.checked_sub(1) else {
                return Err(EncodeError::InvalidCursor);
            };
            if child_type(metadata, *frame, last) != Ok(expected) {
                return Err(EncodeError::InvalidCursor);
            }
        }
        Ok(pending)
    }

    /// Resets this position in place to expect `first`, clearing only the previously open frames.
    pub(crate) fn init_in_place(&mut self, first: Option<TypeId>) {
        let old = usize::from(self.frame_count).min(FRAMES);
        if let Some(used) = self.frames.get_mut(..old) {
            for slot in used {
                *slot = Frame { type_id: TypeId::new(0), next_child: 0, choice: 0 };
            }
        }
        self.gap = [0; PAD_BYTES];
        self.tail = [0; PAD_BYTES];
        self.start(first);
    }

    /// Restarts at `first`, or completes.
    pub(crate) const fn start(&mut self, first: Option<TypeId>) {
        match first {
            Some(type_id) => {
                self.present = 1;
                self.pending = type_id;
            }
            None => {
                self.present = 0;
                self.pending = TypeId::new(0);
            }
        }
        self.frame_count = 0;
    }

    /// Moves past `value`, which `push` admitted: into its first child, or to the next sibling.
    pub(crate) fn advance(
        &mut self,
        metadata: &MetadataView<'_, '_>,
        value: &Input<'_>,
        push: &Push,
    ) -> Result<(), EncodeError> {
        let Some(kind) = push.branch_kind else { return self.advance_sibling(metadata) };
        if push.child_count == 0 {
            return self.advance_sibling(metadata);
        }
        let index = usize::from(self.frame_count);
        if index >= FRAMES {
            return Err(EncodeError::NestingTooDeep);
        }
        let choice = match (kind, *value) {
            (BranchKind::Sequence, _) => {
                let Ok(length) = u32::try_from(push.child_count) else {
                    return Err(EncodeError::LengthOverflow);
                };
                length
            }
            (BranchKind::Variant, Shape::Variant(variant_index)) => u32::from(variant_index),
            (
                BranchKind::Variant | BranchKind::Composite | BranchKind::Array | BranchKind::Tuple,
                _,
            ) => 0,
        };
        let frame = Frame { type_id: push.type_id, next_child: 1, choice };
        let child = child_type(metadata, frame, 0)?;
        let Some(slot) = self.frames.get_mut(index) else {
            return Err(EncodeError::NestingTooDeep);
        };
        *slot = frame;
        self.frame_count = self.frame_count.saturating_add(1);
        self.start_child(child);
        Ok(())
    }

    /// Expects `child` within the current aggregate.
    const fn start_child(&mut self, child: TypeId) {
        self.present = 1;
        self.pending = child;
    }

    /// Returns the open aggregates.
    fn open(&self) -> &[Frame] {
        self.frames.get(..usize::from(self.frame_count)).unwrap_or(&[])
    }

    /// Moves to the next child of the innermost aggregate that has one, closing the others.
    fn advance_sibling(&mut self, metadata: &MetadataView<'_, '_>) -> Result<(), EncodeError> {
        let mut level = self.frame_count;
        // Bound: each pass decrements `level` by 1 until 0 or finds the next sibling.
        while let Some(top) = level.checked_sub(1) {
            let Some(&frame) = self.frames.get(usize::from(top)) else {
                return Err(EncodeError::InvalidCursor);
            };
            if cast::widen_u32_to_usize(frame.next_child) >= child_count_of(metadata, frame)? {
                level = top;
                continue;
            }
            let child = child_type(metadata, frame, frame.next_child)?;
            self.frame_count = level;
            let Some(slot) = self.frames.get_mut(usize::from(top)) else {
                return Err(EncodeError::InvalidCursor);
            };
            slot.next_child = frame.next_child.saturating_add(1);
            self.start_child(child);
            return Ok(());
        }
        self.start(None);
        Ok(())
    }
}

/// Validates `value` against `summary` and computes its children and encoded length in one pass.
fn prepare_summary_push(
    metadata: &MetadataView<'_, '_>,
    type_id: TypeId,
    summary: &TypeSummary,
    value: &Input<'_>,
    sequence_length: usize,
    frame_count: u8,
) -> Result<Push, EncodeError> {
    let (child_count, encoded_len, branch_kind) = match summary.kind {
        TypeKind::Composite => {
            if !matches!(*value, Shape::Composite) {
                return Err(EncodeError::InvalidValue);
            }
            (cast::widen_u32_to_usize(summary.data0), 0, Some(BranchKind::Composite))
        }
        TypeKind::Tuple => {
            if !matches!(*value, Shape::Tuple) {
                return Err(EncodeError::InvalidValue);
            }
            (cast::widen_u32_to_usize(summary.data0), 0, Some(BranchKind::Tuple))
        }
        TypeKind::Array => {
            if !matches!(*value, Shape::Array) {
                return Err(EncodeError::InvalidValue);
            }
            (cast::widen_u32_to_usize(summary.data0), 0, Some(BranchKind::Array))
        }
        TypeKind::Sequence => {
            if !matches!(*value, Shape::Sequence) {
                return Err(EncodeError::InvalidValue);
            }
            let _: u8 = require_depth(sequence_length, frame_count)?;
            let Ok(count) = u32::try_from(sequence_length) else {
                return Err(EncodeError::LengthOverflow);
            };
            (sequence_length, compact::byte_len(u128::from(count)), Some(BranchKind::Sequence))
        }
        TypeKind::Variant => {
            let Shape::Variant(index) = *value else { return Err(EncodeError::InvalidValue) };
            let indexed = indexed_variants_of(metadata, type_id, summary)?;
            let Some(children) = indexed.child_types(index).map_err(viewed)? else {
                return Err(EncodeError::InvalidValue);
            };
            (children.len(), 1, Some(BranchKind::Variant))
        }
        TypeKind::Primitive | TypeKind::Compact | TypeKind::BitSequence => {
            let len = leaf_encoded_len(metadata, summary, value, frame_count)?;
            (0, len, None)
        }
    };
    let _: u8 = require_depth(child_count, frame_count)?;
    Ok(Push { type_id, child_count, encoded_len, branch_kind })
}

/// Computes the encoded length of a primitive, compact, or bit-sequence leaf.
fn leaf_encoded_len(
    metadata: &MetadataView<'_, '_>,
    summary: &TypeSummary,
    value: &Input<'_>,
    frame_count: u8,
) -> Result<usize, EncodeError> {
    let type_count = metadata.type_count();
    match (summary.kind, *value) {
        (TypeKind::Primitive, Shape::Primitive(scalar)) => {
            let primitive = u8::try_from(summary.data0).ok().and_then(Primitive::try_from_index);
            let Some(primitive) = primitive else { return Err(EncodeError::Malformed) };
            encoder::primitive_len(primitive, &scalar)
        }
        (TypeKind::Compact, Shape::Compact(compact)) => {
            if summary.data0 >= type_count {
                return Err(EncodeError::Malformed);
            }
            let depth = Depth::try_from_level(frame_count).map_err(too_deep)?;
            let primitive = value::compact_primitive(metadata, TypeId::new(summary.data0), depth)
                .map_err(encoder::walked)?;
            encoder::compact_len(primitive, &compact)
        }
        (TypeKind::BitSequence, Shape::BitSequence(bits)) => {
            if summary.data0 >= type_count || summary.data1 >= type_count {
                return Err(EncodeError::Malformed);
            }
            let definition = BitSequenceDef {
                store_type: TypeId::new(summary.data0),
                order_type: TypeId::new(summary.data1),
            };
            let format =
                query::bit_sequence_format(metadata, definition).map_err(encoder::looked_up)?;
            encoder::bit_sequence_len(format, &bits)
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

/// Rejects opening a non-empty child frame once `frame_count` reaches [`FRAMES`], returning the
/// admitted `frame_count`.
const fn require_depth(child_count: usize, frame_count: u8) -> Result<u8, EncodeError> {
    if child_count != 0 && cast::widen_u8_to_usize(frame_count) == FRAMES {
        return Err(EncodeError::NestingTooDeep);
    }
    Ok(frame_count)
}

/// Resolves the indexed variants of an enum type from `summary`.
fn indexed_variants_of<'metadata>(
    metadata: &MetadataView<'metadata, '_>,
    type_id: TypeId,
    summary: &TypeSummary,
) -> Result<IndexedVariants<'metadata>, EncodeError> {
    let types = metadata.type_tables().map_err(encoder::looked_up)?;
    let TypeDef::Variant(Variants::Indexed(indexed)) =
        types.definition_of(type_id.index(), summary).map_err(encoder::looked_up)?
    else {
        return Err(EncodeError::Malformed);
    };
    Ok(indexed)
}

/// Returns how many children the open aggregate `frame` has.
fn child_count_of(metadata: &MetadataView<'_, '_>, frame: Frame) -> Result<usize, EncodeError> {
    let summary = metadata.summary_of(frame.type_id).map_err(encoder::looked_up)?;
    let count = match summary.kind {
        TypeKind::Composite | TypeKind::Tuple | TypeKind::Array => {
            cast::widen_u32_to_usize(summary.data0)
        }
        TypeKind::Sequence => cast::widen_u32_to_usize(frame.choice),
        TypeKind::Variant => {
            let indexed = indexed_variants_of(metadata, frame.type_id, &summary)?;
            let Ok(index) = u8::try_from(frame.choice) else { return Err(EncodeError::Malformed) };
            let Some(children) = indexed.child_types(index).map_err(viewed)? else {
                return Err(EncodeError::Malformed);
            };
            children.len()
        }
        TypeKind::Primitive | TypeKind::Compact | TypeKind::BitSequence => {
            return Err(EncodeError::Malformed);
        }
    };
    Ok(count)
}

/// Returns the type of child `child_index` of the open aggregate `frame`.
fn child_type(
    metadata: &MetadataView<'_, '_>,
    frame: Frame,
    child_index: u32,
) -> Result<TypeId, EncodeError> {
    let summary = metadata.summary_of(frame.type_id).map_err(encoder::looked_up)?;
    match summary.kind {
        TypeKind::Composite | TypeKind::Tuple => {
            if child_index >= summary.data0 {
                return Err(EncodeError::InvalidValue);
            }
            let Some(index) = cast::widen_u32_to_usize(summary.data1)
                .checked_add(cast::widen_u32_to_usize(child_index))
            else {
                return Err(EncodeError::Malformed);
            };
            metadata.cursor_child_type(index).map_err(encoder::looked_up)
        }
        TypeKind::Sequence => {
            if child_index >= frame.choice {
                return Err(EncodeError::InvalidValue);
            }
            if summary.data0 >= metadata.type_count() {
                return Err(EncodeError::Malformed);
            }
            Ok(TypeId::new(summary.data0))
        }
        TypeKind::Array => {
            if child_index >= summary.data0 {
                return Err(EncodeError::InvalidValue);
            }
            if summary.data1 >= metadata.type_count() {
                return Err(EncodeError::Malformed);
            }
            Ok(TypeId::new(summary.data1))
        }
        TypeKind::Variant => {
            let indexed = indexed_variants_of(metadata, frame.type_id, &summary)?;
            let Ok(index) = u8::try_from(frame.choice) else { return Err(EncodeError::Malformed) };
            let Some(children) = indexed.child_types(index).map_err(viewed)? else {
                return Err(EncodeError::Malformed);
            };
            children.get(cast::widen_u32_to_usize(child_index)).ok_or(EncodeError::InvalidValue)
        }
        TypeKind::Primitive | TypeKind::Compact | TypeKind::BitSequence => {
            Err(EncodeError::InvalidValue)
        }
    }
}

/// Maps an unreadable record to malformed metadata.
const fn viewed(_: ViewError) -> EncodeError {
    EncodeError::Malformed
}

/// Maps an exhausted budget to a value that nests too deep.
const fn too_deep(_: DepthError) -> EncodeError {
    EncodeError::NestingTooDeep
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use super::*;
    use crate::decode::census;
    use crate::decode::open::Metadata;
    use crate::registry::portable;
    use crate::value::Scalar;

    fn push_compact(value: usize, output: &mut Vec<u8>) {
        let mut buffer = [0_u8; compact::MAX_ENCODED_BYTES];
        let len = compact::encode_into(u128::try_from(value).unwrap(), &mut buffer).unwrap();
        output.extend_from_slice(&buffer[..len]);
    }

    #[test]
    fn shape_mismatch_at_depth_64_returns_invalid_value_not_nesting_too_deep() {
        let header_bytes = 5_usize;
        let (orig_count, types) =
            compact::decode::<u32>(&subtensor_metadata::METADATA[header_bytes..]).unwrap();
        let mut rest = types;
        for _ in 0..orig_count {
            (_, rest) = portable::decode_portable_type(rest, orig_count).unwrap();
        }
        let types_at = subtensor_metadata::METADATA.len() - types.len();
        let pallets_at = subtensor_metadata::METADATA.len() - rest.len();
        let base_count = usize::try_from(orig_count).unwrap();

        // Add a single-field composite wrapping itself (id = base_count) so we can descend 64
        // frames and still expect a 1-field Composite at depth 64.
        let mut bytes = Vec::with_capacity(subtensor_metadata::METADATA.len() + 32);
        bytes.extend_from_slice(&subtensor_metadata::METADATA[..header_bytes]);
        push_compact(base_count + 1, &mut bytes);
        bytes.extend_from_slice(&subtensor_metadata::METADATA[types_at..pallets_at]);
        push_compact(base_count, &mut bytes);
        bytes.extend_from_slice(&[0, 0, 0, 4, 0]);
        push_compact(base_count, &mut bytes);
        bytes.extend_from_slice(&[0, 0, 0]);
        bytes.extend_from_slice(&subtensor_metadata::METADATA[pallets_at..]);

        let mut work = alloc::vec![0_u8; census::workspace_len(&bytes).unwrap()];
        let metadata = Metadata::init(&bytes, &mut work).unwrap();
        let view = metadata.view();
        let cyclic = TypeId::new(orig_count);

        let mut position = Position::new(Some(cyclic));
        for _ in 0..FRAMES {
            let push = position.prepare_push(&view, &Shape::Composite, 0, Trust::Trusted).unwrap();
            assert_eq!(push.encoded_len, 0);
            position.advance(&view, &Shape::Composite, &push).unwrap();
        }
        assert_eq!(usize::from(position.frame_count), FRAMES);

        // Wrong shape at depth 64 must report InvalidValue, not NestingTooDeep.
        assert_eq!(
            position.prepare_push(&view, &Shape::Primitive(Scalar::U8(1)), 0, Trust::Trusted),
            Err(EncodeError::InvalidValue)
        );
        // Matching shape that tries to open a 65th frame must report NestingTooDeep.
        assert_eq!(
            position.prepare_push(&view, &Shape::Composite, 0, Trust::Trusted),
            Err(EncodeError::NestingTooDeep)
        );
    }
}
