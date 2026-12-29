//! The extent of a value and whether it holds a type, found by one walk over its encoding.

use bittensor_scale::primitive;

use crate::cast;
use crate::decode::open::Metadata;
use crate::depth::{self, Depth};
use crate::registry::bits::BitSequenceDef;
use crate::registry::field::{self, Fields};
use crate::registry::{Primitive, TypeDef, TypeForm, TypeId, TypeIds, reference, wire};
use crate::value::{self, CursorDefinition, Resolver, WalkError};

/// Child frames the walk keeps: one per level from the root to the nesting limit.
const FRAMES: usize = cast::widen_u8_to_usize(depth::MAX_TYPE_NESTING) + 1;

/// Empty frame kind.
const KIND_NONE: u8 = 0;

/// Repeated element frame: `child_offset` is `TypeId::get`, `remaining` is remaining element count.
const KIND_REPEATED: u8 = 1;

/// Wire composite/variant fields relative to `resolver.cursor_base()`.
const KIND_WIRE_FIELDS: u8 = 2;

/// Proof composite/variant fields relative to `resolver.cursor_base()`.
const KIND_PROOF_FIELDS: u8 = 3;

/// Wire tuple type ids relative to `resolver.cursor_base()`.
const KIND_WIRE_TYPE_IDS: u8 = 4;

/// Proof tuple type references relative to `resolver.cursor_base()`.
const KIND_PROOF_TYPE_IDS: u8 = 5;

/// Indexed workspace children: `child_offset` is first child index, `remaining` is count.
const KIND_INDEXED: u8 = 6;

/// Detached composite fields for synthetic resolvers without a contiguous `cursor_base()`.
const KIND_DETACHED_FIELDS: u8 = 7;

/// Detached tuple items for synthetic resolvers without a contiguous `cursor_base()`.
const KIND_DETACHED_ITEMS: u8 = 8;

/// Detached variant fields for synthetic resolvers without a contiguous `cursor_base()`.
const KIND_DETACHED_VARIANT: u8 = 9;

/// Shift storing the variant index in the top byte of a detached variant frame's `remaining`.
const DETACHED_VARIANT_SHIFT: u32 = 24;

/// Mask extracting the child ordinal from a detached variant frame's `remaining`.
const DETACHED_INDEX_MASK: u32 = (1_u32 << DETACHED_VARIANT_SHIFT) - 1;

/// Words in [`HitSet::types`]; covers `type_id < 2048` in 256 bytes.
const HIT_TYPE_WORDS: usize = 32;

/// Bits per word in [`HitSet::types`].
const HIT_WORD_BITS: usize = 64;

/// Bytes per word in [`HitSet::types`].
const HIT_WORD_BYTES: usize = 8;

/// Open-addressed variant table capacity in [`HitSet`]; power of two (512 bytes).
const HIT_VARIANT_SLOTS: usize = 128;

/// Maximum distinct `(type_id, variant_index)` pairs held before falling back to per-leaf scans.
const MAX_HIT_VARIANTS: u16 = 96;

/// Empty slot sentinel in [`HitSet::variants`].
const EMPTY_VARIANT_SLOT: u32 = u32::MAX;

/// Multiplicative hash constant for `(type_id << 8) | variant_index`.
const VARIANT_HASH_MUL: u32 = 0x9E37_79B1;

/// Maximum `type_id` encodable in the top 24 bits of a packed variant key.
const MAX_VARIANT_KEY_TYPE: u32 = 1_u32 << 24;

/// A type a walk looks for, and the variant of it when it is an enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Target {
    /// The type looked for.
    pub ty: TypeId,
    /// The variant looked for; `None` matches the type itself.
    pub variant_index: Option<u8>,
}

/// Compact 8-byte walk frame; pairs with a `KIND_*` byte in a parallel array.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
struct Frame {
    /// Offset, child index, element `TypeId`, or parent `TypeId` depending on kind.
    child_offset: u32,
    /// Remaining byte length, element count, or next detached child index.
    remaining: u32,
}

const _: () = assert!(size_of::<Frame>() == 8, "walk Frame stays 8 bytes");

impl Frame {
    /// Empty frame.
    const EMPTY: Self = Self { child_offset: 0, remaining: 0 };

    /// Remaining slice in `base`.
    fn bytes(self, base: &[u8]) -> Option<&[u8]> {
        base.get(cast::widen_u32_to_usize(self.child_offset)..)?
            .get(..cast::widen_u32_to_usize(self.remaining))
    }

    /// Advances past a decoded item, leaving `after` bytes remaining.
    fn advance(&mut self, after: usize) -> Result<(), WalkError> {
        let Ok(after) = u32::try_from(after) else { return Err(WalkError::Malformed) };
        let Some(consumed) = self.remaining.checked_sub(after) else {
            return Err(WalkError::Malformed);
        };
        if consumed == 0 {
            return Err(WalkError::Malformed);
        }
        let Some(offset) = self.child_offset.checked_add(consumed) else {
            return Err(WalkError::Malformed);
        };
        self.child_offset = offset;
        self.remaining = after;
        Ok(())
    }
}

/// Compact bit-set and open-addressed variant table recording every proof leaf reached in one walk.
#[derive(Debug)]
pub(crate) struct HitSet {
    /// Bit set of reached whole type ids (`type_id < 2048`).
    types: [u64; HIT_TYPE_WORDS],
    /// Bit set of enum type ids with at least one recorded variant (`type_id < 2048`).
    variant_types: [u64; HIT_TYPE_WORDS],
    /// Open-addressed set of `(type_id << 8) | variant_index`.
    variants: [u32; HIT_VARIANT_SLOTS],
    /// Occupied entries in `variants`.
    variant_count: u16,
    /// Set when any type id or variant count exceeds the fixed table capacity.
    overflowed: bool,
}

impl HitSet {
    /// An empty hit set.
    pub(crate) const EMPTY: Self = Self {
        types: [0; HIT_TYPE_WORDS],
        variant_types: [0; HIT_TYPE_WORDS],
        variants: [EMPTY_VARIANT_SLOT; HIT_VARIANT_SLOTS],
        variant_count: 0,
        overflowed: false,
    };

    /// Returns whether any recorded entry exceeded the fixed capacity.
    pub(crate) const fn overflowed(&self) -> bool {
        self.overflowed
    }

    /// Returns whether `ty` has any recorded whole-type or variant hit.
    pub(crate) fn mentions_type(&self, ty: TypeId) -> bool {
        let index = ty.index();
        let word_index = index / HIT_WORD_BITS;
        let bit = u32::try_from(index % HIT_WORD_BITS).unwrap_or(0);
        match (self.types.get(word_index), self.variant_types.get(word_index)) {
            (Some(types), Some(variants)) => (types | variants).wrapping_shr(bit) & 1 != 0,
            _ => false,
        }
    }

    /// Returns whether `(ty, variant_index)` was recorded.
    pub(crate) fn contains(&self, ty: TypeId, variant_index: Option<u8>) -> bool {
        if self.has_type(ty) {
            return true;
        }
        let Some(index) = variant_index else { return false };
        self.has_variant(ty, index)
    }

    /// Records a reached type id (or whole enum type from a static type graph).
    pub(crate) fn record_type(&mut self, ty: TypeId) {
        let index = ty.index();
        let word_index = index / HIT_WORD_BITS;
        let bit = u32::try_from(index % HIT_WORD_BITS).unwrap_or(0);
        if let Some(word) = self.types.get_mut(word_index) {
            *word |= 1_u64.wrapping_shl(bit);
        } else {
            self.overflowed = true;
        }
    }

    /// Records a reached `(enum_type, variant_index)` pair.
    pub(crate) fn record_variant(&mut self, ty: TypeId, variant_index: u8) {
        let index = ty.index();
        let word_index = index / HIT_WORD_BITS;
        let bit = u32::try_from(index % HIT_WORD_BITS).unwrap_or(0);
        if let Some(word) = self.variant_types.get_mut(word_index) {
            *word |= 1_u64.wrapping_shl(bit);
        } else {
            self.overflowed = true;
        }
        if ty.get() >= MAX_VARIANT_KEY_TYPE {
            self.overflowed = true;
            return;
        }
        let key = (ty.get() << u8::BITS) | u32::from(variant_index);
        if key == EMPTY_VARIANT_SLOT {
            self.overflowed = true;
            return;
        }
        let mask = HIT_VARIANT_SLOTS - 1;
        let mut slot = cast::widen_u32_to_usize(key.wrapping_mul(VARIANT_HASH_MUL)) & mask;
        for _ in 0..HIT_VARIANT_SLOTS {
            let Some(entry) = self.variants.get_mut(slot) else {
                self.overflowed = true;
                return;
            };
            if *entry == key {
                return;
            }
            if *entry == EMPTY_VARIANT_SLOT {
                if self.variant_count >= MAX_HIT_VARIANTS {
                    self.overflowed = true;
                    return;
                }
                *entry = key;
                self.variant_count = self.variant_count.saturating_add(1);
                return;
            }
            slot = slot.wrapping_add(1) & mask;
        }
        self.overflowed = true;
    }

    /// Merges a byte-packed type bit set from `Reachability` into [`Self::types`].
    pub(crate) fn record_type_bits(&mut self, bits: &[u8]) {
        for (byte_index, &byte) in bits.iter().enumerate() {
            if byte == 0 {
                continue;
            }
            let word_index = byte_index / HIT_WORD_BYTES;
            let shift =
                u32::try_from(byte_index % HIT_WORD_BYTES).unwrap_or(0).wrapping_mul(u8::BITS);
            if let Some(word) = self.types.get_mut(word_index) {
                *word |= u64::from(byte).wrapping_shl(shift);
            } else {
                self.overflowed = true;
            }
        }
    }

    /// Returns whether `ty` is set in [`Self::types`].
    fn has_type(&self, ty: TypeId) -> bool {
        let index = ty.index();
        let word_index = index / HIT_WORD_BITS;
        let bit = u32::try_from(index % HIT_WORD_BITS).unwrap_or(0);
        self.types.get(word_index).is_some_and(|word| word.wrapping_shr(bit) & 1 != 0)
    }

    /// Returns whether `(ty, variant_index)` is in [`Self::variants`].
    fn has_variant(&self, ty: TypeId, variant_index: u8) -> bool {
        if ty.get() >= MAX_VARIANT_KEY_TYPE {
            return false;
        }
        let key = (ty.get() << u8::BITS) | u32::from(variant_index);
        if key == EMPTY_VARIANT_SLOT {
            return false;
        }
        let mask = HIT_VARIANT_SLOTS - 1;
        let mut slot = cast::widen_u32_to_usize(key.wrapping_mul(VARIANT_HASH_MUL)) & mask;
        for _ in 0..HIT_VARIANT_SLOTS {
            let Some(&entry) = self.variants.get(slot) else { return false };
            if entry == key {
                return true;
            }
            if entry == EMPTY_VARIANT_SLOT {
                return false;
            }
            slot = slot.wrapping_add(1) & mask;
        }
        false
    }
}

/// What a walk records as it visits a value.
enum Mode<'collect, 'metadata, 'bytes> {
    /// Only validate and advance over the value.
    Validate,
    /// Search for one target type or variant.
    Find {
        /// The target looked for.
        target: Target,
        /// Whether it has been seen.
        found: bool,
    },
    /// Record every reached type and variant into a [`HitSet`].
    Collect {
        /// The metadata providing zero-reachability bit sets.
        metadata: &'metadata Metadata<'bytes>,
        /// Destination set of reached types and variants.
        hits: &'collect mut HitSet,
    },
}

impl Mode<'_, '_, '_> {
    /// Returns whether the walk tracks reached types or variants.
    const fn tracks_hits(&self) -> bool {
        !matches!(self, Self::Validate)
    }

    /// Records a visited non-enum aggregate or bit-sequence type.
    fn record_aggregate(&mut self, ty: TypeId) {
        match self {
            Self::Validate => {}
            Self::Find { target, found } => {
                if target.ty == ty && target.variant_index.is_none() {
                    *found = true;
                }
            }
            Self::Collect { metadata: _, hits } => hits.record_type(ty),
        }
    }

    /// Records a visited enum variant.
    fn record_variant(&mut self, ty: TypeId, selected: u8) {
        match self {
            Self::Validate => {}
            Self::Find { target, found } => {
                if target.ty == ty && target.variant_index.is_none_or(|index| index == selected) {
                    *found = true;
                }
            }
            Self::Collect { metadata: _, hits } => hits.record_variant(ty, selected),
        }
    }
}

/// The state of one walk: the bytes left and its recording mode.
struct Visit<'resolver, 'input, 'collect, 'metadata, 'bytes, R: ?Sized> {
    /// The registry.
    resolver: &'resolver R,
    /// The bytes not yet walked.
    rest: &'input [u8],
    /// Validation, single-target search, or full hit collection.
    mode: Mode<'collect, 'metadata, 'bytes>,
}

impl<'bytes, R: Resolver<'bytes> + ?Sized> Visit<'_, '_, '_, '_, 'bytes, R> {
    /// Opens an indexed composite or tuple without re-parsing wire fields.
    fn enter_indexed(
        &mut self,
        ty: TypeId,
        start: usize,
        count: u32,
        depth: Depth,
    ) -> Result<(Frame, u8), WalkError> {
        if self.check_zero_sized(ty, depth)? {
            return Ok((Frame::EMPTY, KIND_NONE));
        }
        self.mode.record_aggregate(ty);
        if count == 0 {
            return Ok((Frame::EMPTY, KIND_NONE));
        }
        let Ok(child_offset) = u32::try_from(start) else { return Err(WalkError::Malformed) };
        Ok((Frame { child_offset, remaining: count }, KIND_INDEXED))
    }

    /// Opens the children of the composite, variant, sequence, array or tuple `ty`, reading a
    /// sequence length or a variant index.
    fn enter(
        &mut self,
        ty: TypeId,
        branch: &TypeDef<'bytes>,
        depth: Depth,
    ) -> Result<(Frame, u8), WalkError> {
        if self.check_zero_sized(ty, depth)? {
            return Ok((Frame::EMPTY, KIND_NONE));
        }
        let frame = match *branch {
            TypeDef::Sequence(element) => self.sequence(ty, element, depth)?,
            TypeDef::Array { len, ty: element } => self.array(ty, len, element, depth)?,
            TypeDef::Tuple(items) => {
                self.mode.record_aggregate(ty);
                self.frame_for_items(ty, &items)
            }
            TypeDef::Composite(fields) => {
                self.mode.record_aggregate(ty);
                self.frame_for_fields(ty, &fields, None)
            }
            TypeDef::Variant(variants) => {
                if variants.is_empty() {
                    return Err(WalkError::Malformed);
                }
                let (selected, after) = wire::byte(self.rest).map_err(value::viewed)?;
                self.rest = after;
                self.mode.record_variant(ty, selected);
                let Some(variant) = variants.by_index(selected).map_err(value::viewed)? else {
                    return Err(value::absent_variant(&variants));
                };
                self.frame_for_fields(ty, &variant.fields, Some(selected))
            }
            TypeDef::Primitive(_) | TypeDef::Compact(_) | TypeDef::BitSequence(_) => {
                (Frame::EMPTY, KIND_NONE)
            }
        };
        Ok(frame)
    }

    /// Handles a zero-sized type using precomputed reachability when available, returning whether
    /// traversal of its children can be skipped.
    fn check_zero_sized(&mut self, ty: TypeId, depth: Depth) -> Result<bool, WalkError> {
        if !self.resolver.zero_sized(ty, depth).map_err(value::sized)? {
            return Ok(false);
        }
        match &mut self.mode {
            Mode::Validate => Ok(true),
            Mode::Find { target, found } => {
                let reach = self.resolver.zero_reach(ty, target.ty).map_err(value::looked_up)?;
                if let Some(hit) = reach {
                    *found |= hit && target.variant_index.is_none();
                    return Ok(true);
                }
                Ok(false)
            }
            Mode::Collect { metadata, hits } => {
                if let Some(bits) = metadata.zero_contains_bits(ty).map_err(value::looked_up)? {
                    hits.record_type_bits(bits);
                    return Ok(true);
                }
                Ok(false)
            }
        }
    }

    /// Encodes `fields` as a compact base-relative frame, falling back to a detached frame for
    /// synthetic test resolvers without a contiguous `cursor_base()`.
    fn frame_for_fields(
        &self,
        ty: TypeId,
        fields: &Fields<'bytes>,
        variant_index: Option<u8>,
    ) -> (Frame, u8) {
        if fields.is_empty() {
            return (Frame::EMPTY, KIND_NONE);
        }
        let (kind, bound_ok) = match fields.context() {
            TypeForm::Registry(_) => (KIND_WIRE_FIELDS, self.resolver.type_bound().is_some()),
            TypeForm::Proof(_) => (KIND_PROOF_FIELDS, self.resolver.synthetic_start().is_some()),
        };
        if bound_ok
            && let Ok(offset) = wire::offset_in(self.resolver.cursor_base(), fields.bytes())
            && let (Ok(child_offset), Ok(remaining)) =
                (u32::try_from(offset), u32::try_from(fields.bytes().len()))
        {
            return (Frame { child_offset, remaining }, kind);
        }
        match variant_index {
            Some(index) => (
                Frame {
                    child_offset: ty.get(),
                    remaining: u32::from(index) << DETACHED_VARIANT_SHIFT,
                },
                KIND_DETACHED_VARIANT,
            ),
            None => (Frame { child_offset: ty.get(), remaining: 0 }, KIND_DETACHED_FIELDS),
        }
    }

    /// Encodes tuple `items` as a compact base-relative frame, falling back to a detached frame for
    /// synthetic test resolvers without a contiguous `cursor_base()`.
    fn frame_for_items(&self, ty: TypeId, items: &TypeIds<'bytes>) -> (Frame, u8) {
        if items.is_empty() {
            return (Frame::EMPTY, KIND_NONE);
        }
        let (kind, bound_ok) = match items.context() {
            TypeForm::Registry(_) => (KIND_WIRE_TYPE_IDS, self.resolver.type_bound().is_some()),
            TypeForm::Proof(_) => (KIND_PROOF_TYPE_IDS, self.resolver.synthetic_start().is_some()),
        };
        if bound_ok
            && let Ok(offset) = wire::offset_in(self.resolver.cursor_base(), items.bytes())
            && let (Ok(child_offset), Ok(remaining)) =
                (u32::try_from(offset), u32::try_from(items.bytes().len()))
        {
            return (Frame { child_offset, remaining }, kind);
        }
        (Frame { child_offset: ty.get(), remaining: 0 }, KIND_DETACHED_ITEMS)
    }

    /// Opens the elements of the sequence `ty`.
    fn sequence(
        &mut self,
        ty: TypeId,
        element: TypeId,
        depth: Depth,
    ) -> Result<(Frame, u8), WalkError> {
        let (count, after) = wire::length(self.rest).map_err(value::viewed)?;
        self.rest = after;
        if count == 0 {
            self.mode.record_aggregate(ty);
            return Ok((Frame::EMPTY, KIND_NONE));
        }
        let below = depth.descend().map_err(value::too_deep)?;
        if !self.mode.tracks_hits()
            && self.resolver.zero_sized(element, below).map_err(value::sized)?
        {
            return Ok((Frame::EMPTY, KIND_NONE));
        }
        if self.fixed_primitives(element, cast::widen_u32_to_usize(count))? {
            self.mode.record_aggregate(ty);
            return Ok((Frame::EMPTY, KIND_NONE));
        }
        let remaining = if self.mode.tracks_hits()
            && self.resolver.zero_sized(element, below).map_err(value::sized)?
        {
            1
        } else {
            count
        };
        self.mode.record_aggregate(ty);
        Ok((Frame { child_offset: element.get(), remaining }, KIND_REPEATED))
    }

    /// Opens the elements of the array `ty`.
    fn array(
        &mut self,
        ty: TypeId,
        len: u32,
        element: TypeId,
        depth: Depth,
    ) -> Result<(Frame, u8), WalkError> {
        if len == 0 {
            self.mode.record_aggregate(ty);
            return Ok((Frame::EMPTY, KIND_NONE));
        }
        let below = depth.descend().map_err(value::too_deep)?;
        if self.fixed_primitives(element, cast::widen_u32_to_usize(len))? {
            self.mode.record_aggregate(ty);
            return Ok((Frame::EMPTY, KIND_NONE));
        }
        let remaining =
            if self.resolver.zero_sized(element, below).map_err(value::sized)? { 1 } else { len };
        self.mode.record_aggregate(ty);
        Ok((Frame { child_offset: element.get(), remaining }, KIND_REPEATED))
    }

    /// Consumes `count` elements at once when `element` is a fixed-width primitive.
    fn fixed_primitives(&mut self, element: TypeId, count: usize) -> Result<bool, WalkError> {
        let (CursorDefinition::Primitive(primitive)
        | CursorDefinition::Standard(TypeDef::Primitive(primitive))) =
            self.resolver.cursor_definition(element).map_err(value::looked_up)?
        else {
            return Ok(false);
        };
        let Some(after) = skip_fixed_primitives(primitive, count, self.rest)? else {
            return Ok(false);
        };
        self.rest = after;
        Ok(true)
    }

    /// Reads the primitive, compact or bit sequence `ty`.
    ///
    /// Inline `Primitive` and `Compact` types are not RFC-0078 proof leaves, so only
    /// `BitSequence` records a proof-leaf hit.
    fn leaf(&mut self, ty: TypeId, leaf: Leaf, depth: Depth) -> Result<(), WalkError> {
        self.rest = match leaf {
            Leaf::Primitive(primitive) => value::decode_primitive(primitive, self.rest)?.1,
            Leaf::Compact(inner) => {
                value::decode_compact_inner(self.resolver, inner, self.rest, depth)?.1
            }
            Leaf::BitSequence(definition) => {
                let (_, after) =
                    value::decode_bit_sequence_inner(self.resolver, definition, self.rest)?;
                self.mode.record_aggregate(ty);
                after
            }
        };
        Ok(())
    }
}

/// Returns the next child type from a compact walk frame.
fn next_child_type<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    frame: &mut Frame,
    kind: u8,
) -> Result<Option<TypeId>, WalkError> {
    match kind {
        KIND_NONE => Ok(None),
        KIND_REPEATED => {
            let Some(left) = frame.remaining.checked_sub(1) else { return Ok(None) };
            frame.remaining = left;
            Ok(Some(TypeId::new(frame.child_offset)))
        }
        KIND_INDEXED => {
            let Some(left) = frame.remaining.checked_sub(1) else { return Ok(None) };
            let Ok(child_ty) =
                resolver.cursor_child_type(cast::widen_u32_to_usize(frame.child_offset))
            else {
                return Err(WalkError::Malformed);
            };
            frame.child_offset = frame.child_offset.checked_add(1).ok_or(WalkError::Malformed)?;
            frame.remaining = left;
            Ok(Some(child_ty))
        }
        KIND_WIRE_FIELDS => {
            if frame.remaining == 0 {
                return Ok(None);
            }
            let bytes = frame.bytes(resolver.cursor_base()).ok_or(WalkError::Malformed)?;
            let type_count = resolver.type_bound().ok_or(WalkError::Malformed)?;
            let (found, rest) = field::decode_cursor(bytes, type_count).map_err(value::viewed)?;
            frame.advance(rest.len())?;
            Ok(Some(found.ty))
        }
        KIND_PROOF_FIELDS => {
            if frame.remaining == 0 {
                return Ok(None);
            }
            let bytes = frame.bytes(resolver.cursor_base()).ok_or(WalkError::Malformed)?;
            let synthetic_start = resolver.synthetic_start().ok_or(WalkError::Malformed)?;
            let (found, rest) =
                field::decode_proof(bytes, synthetic_start).map_err(value::viewed)?;
            frame.advance(rest.len())?;
            Ok(Some(found.ty))
        }
        KIND_WIRE_TYPE_IDS => {
            if frame.remaining == 0 {
                return Ok(None);
            }
            let bytes = frame.bytes(resolver.cursor_base()).ok_or(WalkError::Malformed)?;
            let type_count = resolver.type_bound().ok_or(WalkError::Malformed)?;
            let (ty, rest) = wire::type_id(bytes, type_count).map_err(value::viewed)?;
            frame.advance(rest.len())?;
            Ok(Some(ty))
        }
        KIND_PROOF_TYPE_IDS => {
            if frame.remaining == 0 {
                return Ok(None);
            }
            let bytes = frame.bytes(resolver.cursor_base()).ok_or(WalkError::Malformed)?;
            let synthetic_start = resolver.synthetic_start().ok_or(WalkError::Malformed)?;
            let (ty, rest) = reference::type_id(bytes, synthetic_start).map_err(value::viewed)?;
            frame.advance(rest.len())?;
            Ok(Some(ty))
        }
        KIND_DETACHED_FIELDS | KIND_DETACHED_ITEMS | KIND_DETACHED_VARIANT => {
            next_detached_child(resolver, frame, kind)
        }
        _ => Err(WalkError::Malformed),
    }
}

/// Returns the next child type for synthetic resolvers whose wire slices do not live inside
/// `resolver.cursor_base()`.
// reason: keeps 3 detached test-resolver branches out of line from the hot compact walk loop.
#[cold]
#[inline(never)]
fn next_detached_child<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    frame: &mut Frame,
    kind: u8,
) -> Result<Option<TypeId>, WalkError> {
    let parent = TypeId::new(frame.child_offset);
    let definition = resolver.type_def(parent).map_err(value::looked_up)?;
    match (kind, definition) {
        (KIND_DETACHED_FIELDS, TypeDef::Composite(fields)) => {
            let index = cast::widen_u32_to_usize(frame.remaining);
            let Some(field) = fields.iter().nth(index) else { return Ok(None) };
            frame.remaining = frame.remaining.checked_add(1).ok_or(WalkError::Malformed)?;
            Ok(Some(field.map_err(value::viewed)?.ty))
        }
        (KIND_DETACHED_ITEMS, TypeDef::Tuple(items)) => {
            let index = cast::widen_u32_to_usize(frame.remaining);
            let Some(item) = items.iter().nth(index) else { return Ok(None) };
            frame.remaining = frame.remaining.checked_add(1).ok_or(WalkError::Malformed)?;
            Ok(Some(item.map_err(value::viewed)?))
        }
        (KIND_DETACHED_VARIANT, TypeDef::Variant(variants)) => {
            let Ok(variant_index) = u8::try_from(frame.remaining >> DETACHED_VARIANT_SHIFT) else {
                return Err(WalkError::Malformed);
            };
            let index = cast::widen_u32_to_usize(frame.remaining & DETACHED_INDEX_MASK);
            let Some(variant) = variants.by_index(variant_index).map_err(value::viewed)? else {
                return Err(value::absent_variant(&variants));
            };
            let Some(field) = variant.fields.iter().nth(index) else { return Ok(None) };
            let next_index = (frame.remaining & DETACHED_INDEX_MASK)
                .checked_add(1)
                .ok_or(WalkError::Malformed)?;
            if next_index > DETACHED_INDEX_MASK {
                return Err(WalkError::Malformed);
            }
            frame.remaining = (u32::from(variant_index) << DETACHED_VARIANT_SHIFT) | next_index;
            Ok(Some(field.map_err(value::viewed)?.ty))
        }
        _ => Err(WalkError::Malformed),
    }
}

/// A type without children.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Leaf {
    /// A primitive.
    Primitive(Primitive),
    /// A compact of the inner type.
    Compact(TypeId),
    /// A bit sequence.
    BitSequence(BitSequenceDef),
}

// laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
/// Walks one value of `ty` from the front of `input` within the budget `depth`, and returns
/// whether it holds `target` and the bytes after it.
pub fn contains_at_depth<'bytes, 'input, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    ty: TypeId,
    input: &'input [u8],
    target: Option<Target>,
    depth: Depth,
) -> Result<(bool, &'input [u8]), WalkError> {
    if let Some(dynamic) = resolver.as_dyn() {
        return contains_at_depth_inner(dynamic, ty, input, target, depth);
    }
    contains_at_depth_inner(resolver, ty, input, target, depth)
}

/// Walks one value of `ty` from the front of `input` within `depth`, recording every reached
/// proof type and enum variant into `hits`.
pub(crate) fn collect_at_depth<'bytes, 'input>(
    metadata: &Metadata<'bytes>,
    ty: TypeId,
    input: &'input [u8],
    hits: &mut HitSet,
    depth: Depth,
) -> Result<&'input [u8], WalkError> {
    let mut mode = Mode::Collect { metadata, hits };
    let dynamic: &dyn Resolver<'bytes> = metadata;
    core(dynamic, ty, input, &mut mode, depth)
}

/// Walks one value of `ty` from the front of `input` within `depth`.
// reason: keeps the 585-byte walk frame stack out of callers such as `ValueCursor::skip` and
// `runtime::extrinsic::cursor`, and collapses per-resolver copies into one symbol on Cortex-M33.
#[inline(never)]
fn contains_at_depth_inner<'bytes, 'input, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    ty: TypeId,
    input: &'input [u8],
    target: Option<Target>,
    depth: Depth,
) -> Result<(bool, &'input [u8]), WalkError> {
    let mut mode = match target {
        Some(target) => Mode::Find { target, found: false },
        None => Mode::Validate,
    };
    let rest = core(resolver, ty, input, &mut mode, depth)?;
    let found = match mode {
        Mode::Find { target: _, found } => found,
        Mode::Validate | Mode::Collect { metadata: _, hits: _ } => false,
    };
    Ok((found, rest))
}

/// Core iterative value walk shared by validation, target search, and hit-set collection.
fn core<'bytes, 'input, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    ty: TypeId,
    input: &'input [u8],
    mode: &mut Mode<'_, '_, 'bytes>,
    depth: Depth,
) -> Result<&'input [u8], WalkError> {
    let mut visit = Visit { resolver, rest: input, mode: core::mem::replace(mode, Mode::Validate) };
    let mut frames = [Frame::EMPTY; FRAMES];
    let mut kinds = [KIND_NONE; FRAMES];
    let mut frame_count: usize = 0;
    let mut current_ty = ty;
    let mut current_depth = depth;
    let start_level = usize::from(depth.level());
    // Bound: each pass enters one type of the value, bounded in depth by `frames` and in width by `input`.
    let outcome = loop {
        match step_type(&mut visit, current_ty, current_depth) {
            Ok((frame, kind)) if kind != KIND_NONE => {
                let (Some(fslot), Some(kslot)) =
                    (frames.get_mut(frame_count), kinds.get_mut(frame_count))
                else {
                    break Err(WalkError::NestingTooDeep);
                };
                *fslot = frame;
                *kslot = kind;
                frame_count = frame_count.saturating_add(1);
            }
            Ok(_) => {}
            Err(failure) => break Err(failure),
        }
        let next = match pop_next_child(resolver, &mut frames, &kinds, &mut frame_count) {
            Ok(next) => next,
            Err(failure) => break Err(failure),
        };
        let Some(child) = next else { break Ok(visit.rest) };
        current_ty = child;
        let Ok(level) = u8::try_from(start_level.saturating_add(frame_count)) else {
            break Err(WalkError::NestingTooDeep);
        };
        match Depth::try_from_level(level) {
            Ok(next_depth) => current_depth = next_depth,
            Err(failure) => break Err(value::too_deep(failure)),
        }
    };
    *mode = visit.mode;
    outcome
}

/// Processes one value node and returns any child frame it opens.
fn step_type<'bytes, R: Resolver<'bytes> + ?Sized>(
    visit: &mut Visit<'_, '_, '_, '_, 'bytes, R>,
    current_ty: TypeId,
    current_depth: Depth,
) -> Result<(Frame, u8), WalkError> {
    match visit.resolver.cursor_definition(current_ty).map_err(value::looked_up)? {
        CursorDefinition::Primitive(primitive)
        | CursorDefinition::Standard(TypeDef::Primitive(primitive)) => {
            visit.leaf(current_ty, Leaf::Primitive(primitive), current_depth)?;
            Ok((Frame::EMPTY, KIND_NONE))
        }
        CursorDefinition::IndexedComposite(children) | CursorDefinition::IndexedTuple(children) => {
            visit.enter_indexed(current_ty, children.start, children.count, current_depth)
        }
        CursorDefinition::Standard(TypeDef::Compact(inner)) => {
            visit.leaf(current_ty, Leaf::Compact(inner), current_depth)?;
            Ok((Frame::EMPTY, KIND_NONE))
        }
        CursorDefinition::Standard(TypeDef::BitSequence(definition)) => {
            visit.leaf(current_ty, Leaf::BitSequence(definition), current_depth)?;
            Ok((Frame::EMPTY, KIND_NONE))
        }
        CursorDefinition::Standard(branch) => visit.enter(current_ty, &branch, current_depth),
    }
}

/// Pops exhausted frames and returns the next child type to visit, if any.
fn pop_next_child<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    frames: &mut [Frame; FRAMES],
    kinds: &[u8; FRAMES],
    frame_count: &mut usize,
) -> Result<Option<TypeId>, WalkError> {
    // Bound: each pass decrements `frame_count` by 1 until 0 or returns a child.
    while let Some(top) = frame_count.checked_sub(1) {
        let (Some(frame), Some(&kind)) = (frames.get_mut(top), kinds.get(top)) else {
            return Err(WalkError::Malformed);
        };
        if let Some(child) = next_child_type(resolver, frame, kind)? {
            return Ok(Some(child));
        }
        *frame_count = top;
    }
    Ok(None)
}

// laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
/// Returns whether the whole of `bytes`, one value of `ty`, holds `target`.
pub fn contains<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    ty: TypeId,
    bytes: &[u8],
    target: Target,
) -> Result<bool, WalkError> {
    let (found, rest) = contains_at_depth(resolver, ty, bytes, Some(target), Depth::ROOT)?;
    if !rest.is_empty() {
        return Err(WalkError::Malformed);
    }
    Ok(found)
}

// laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
/// Returns the length of the value of `ty` at the front of `bytes`, within the budget `depth`.
pub fn encoded_len<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    ty: TypeId,
    bytes: &[u8],
    depth: Depth,
) -> Result<usize, WalkError> {
    if let Some(dynamic) = resolver.as_dyn() {
        return encoded_len_inner(dynamic, ty, bytes, depth);
    }
    encoded_len_inner(resolver, ty, bytes, depth)
}

/// Measures the encoded length directly over `resolver` without re-checking `as_dyn`.
// reason: prevents `ValueCursor::skip` (+2,460B stack) and `Decoder::signer_part` (+1,848B stack)
// from inlining `encoded_len` and its `[Children; 65]` frame stack.
#[inline(never)]
pub(crate) fn encoded_len_inner<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    ty: TypeId,
    bytes: &[u8],
    depth: Depth,
) -> Result<usize, WalkError> {
    let (_, rest) = contains_at_depth_inner(resolver, ty, bytes, None, depth)?;
    Ok(wire::consumed(bytes, rest))
}

// laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
/// Splits the value of `ty` at the front of `input` from the bytes after it, within the budget
/// `depth`.
pub fn decode_at_depth<'bytes, 'input, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    ty: TypeId,
    input: &'input [u8],
    depth: Depth,
) -> Result<(&'input [u8], &'input [u8]), WalkError> {
    let size = encoded_len(resolver, ty, input, depth)?;
    input.split_at_checked(size).ok_or(WalkError::Malformed)
}

// laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
/// Splits the value of `ty` at the front of `input` from the bytes after it.
pub fn decode<'bytes, 'input, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    ty: TypeId,
    input: &'input [u8],
) -> Result<(&'input [u8], &'input [u8]), WalkError> {
    decode_at_depth(resolver, ty, input, Depth::ROOT)
}

// laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
/// Checks that the whole of `bytes` is one value of `ty`.
pub fn validate<'bytes, R: Resolver<'bytes> + ?Sized>(
    resolver: &R,
    ty: TypeId,
    bytes: &[u8],
) -> Result<(), WalkError> {
    if encoded_len(resolver, ty, bytes, Depth::ROOT)? != bytes.len() {
        return Err(WalkError::Malformed);
    }
    Ok(())
}

/// Skips `count` values of a fixed-width primitive at once, or returns `None` for `str`.
pub(crate) fn skip_fixed_primitives(
    primitive: Primitive,
    count: usize,
    input: &[u8],
) -> Result<Option<&[u8]>, WalkError> {
    let Some(size) = primitive.encoded_len() else { return Ok(None) };
    let Some(len) = count.checked_mul(size) else { return Err(WalkError::Malformed) };
    let (values, rest) = wire::take(input, len).map_err(value::viewed)?;
    match primitive {
        Primitive::Bool => {
            if values.iter().any(|&byte| primitive::bool_from_byte(byte).is_none()) {
                return Err(WalkError::Malformed);
            }
        }
        Primitive::Char => {
            for &code in values.as_chunks::<{ size_of::<u32>() }>().0 {
                if char::from_u32(u32::from_le_bytes(code)).is_none() {
                    return Err(WalkError::Malformed);
                }
            }
        }
        Primitive::Str
        | Primitive::U8
        | Primitive::U16
        | Primitive::U32
        | Primitive::U64
        | Primitive::U128
        | Primitive::U256
        | Primitive::I8
        | Primitive::I16
        | Primitive::I32
        | Primitive::I64
        | Primitive::I128
        | Primitive::I256 => {}
    }
    Ok(Some(rest))
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use core::array;

    use super::*;
    use crate::decode::QueryError;
    use crate::registry::PortableType;
    use crate::registry::bits::{BitOrder, BitSequenceFormat, BitStore};
    use crate::registry::path::Path;
    use crate::registry::sequence::Counted;
    use crate::registry::variant::{Variant, Variants};
    use crate::value::tests::Table;
    use crate::value::{self, CompactKind, Scalar};

    /// The wire path `bitvec::order::Lsb0`.
    const LSB0: &[u8] = b"\x18bitvec\x14order\x10Lsb0";

    /// Wire variants `None` at 0 and `Some(1)` at 1.
    const OPTION: &[u8] = b"\x10None\x00\x00\x00\x10Some\x04\x00\x04\x00\x00\x01\x00";

    /// A table over [`missing`] whose type 1 is absent.
    struct Missing<'bytes>(Table<'bytes>);

    impl<'bytes> Resolver<'bytes> for Missing<'bytes> {
        fn portable_type(&self, id: TypeId) -> Result<PortableType<'bytes>, QueryError> {
            self.0.portable_type(shifted(id)?)
        }

        fn type_def(&self, id: TypeId) -> Result<TypeDef<'bytes>, QueryError> {
            self.0.type_def(shifted(id)?)
        }

        fn cursor_base(&self) -> &'bytes [u8] {
            &[]
        }
    }

    fn id(index: u32) -> TypeId {
        TypeId::new(index)
    }

    fn at(level: u8) -> Depth {
        Depth::try_from_level(level).unwrap()
    }

    fn targeting(index: u32) -> Target {
        Target { ty: id(index), variant_index: None }
    }

    /// Returns `index` less one.
    fn below(index: u32) -> u32 {
        index.checked_sub(1).unwrap()
    }

    /// Returns `len` less one.
    fn below_len(len: usize) -> usize {
        len.checked_sub(1).unwrap()
    }

    /// The unit tuple at 0, an array of four units at 1, and one-element arrays of the type
    /// below from 2 to one past the nesting limit.
    fn zero_sized<'bytes>() -> [TypeDef<'bytes>; 66] {
        array::from_fn(|index| match u32::try_from(index).unwrap() {
            0 => TypeDef::Tuple(TypeIds::from_parts(0, &[], TypeForm::Registry(0))),
            1 => TypeDef::Array { len: 4, ty: id(0) },
            above => TypeDef::Array { len: 1, ty: id(below(above)) },
        })
    }

    /// `leaf` at 0, one-element arrays of the type below from 1, the bit-sequence store and
    /// order at 100 and 101, and pairs of the leaf and of type 2 at 102 and 103.
    fn ladder_over<'bytes>(leaf: &TypeDef<'bytes>) -> [TypeDef<'bytes>; 104] {
        array::from_fn(|index| match u32::try_from(index).unwrap() {
            0 => *leaf,
            100 => TypeDef::Primitive(Primitive::U8),
            101 => TypeDef::Tuple(TypeIds::from_parts(0, &[], TypeForm::Registry(0))),
            102 => TypeDef::Array { len: 2, ty: id(0) },
            103 => TypeDef::Array { len: 2, ty: id(2) },
            above => TypeDef::Array { len: 1, ty: id(below(above)) },
        })
    }

    /// Writes `parts` one after another at the front of `output` and returns their length.
    fn concatenate(parts: &[&[u8]], output: &mut [u8]) -> usize {
        let mut len = 0;
        for &byte in parts.iter().copied().flatten() {
            output[len] = byte;
            len = len.checked_add(1).unwrap();
        }
        len
    }

    /// Requires a pair of `value` leaves to be found exactly, and the leaf and pair ladders to
    /// stop at their depth limits.
    fn check_leaf_depths(table: &Table<'_>, value: &[u8]) {
        let mut storage = [0_u8; 9];
        let len = concatenate(&[value, value, &[0xA5]], &mut storage);
        let trailed = &storage[..len];
        let (found, rest) =
            contains_at_depth(table, id(102), trailed, Some(targeting(102)), Depth::ROOT).unwrap();
        assert!(found);
        assert_eq!(rest, &[0xA5]);
        assert_eq!(contains(table, id(102), trailed, targeting(102)), Err(WalkError::Malformed));
        let short = &trailed[..value.len()];
        assert_eq!(
            contains_at_depth(table, id(102), short, Some(targeting(102)), Depth::ROOT),
            Err(WalkError::Malformed)
        );
        let pair = &storage[..below_len(len)];
        assert_eq!(contains_at_depth(table, id(103), pair, None, at(60)).unwrap().1, &[]);
        assert_eq!(contains_at_depth(table, id(103), pair, None, at(61)).unwrap().1, &[]);
        assert_eq!(
            contains_at_depth(table, id(103), pair, None, at(62)),
            Err(WalkError::NestingTooDeep)
        );
        let (leaf_found, leaf_rest) =
            contains_at_depth(table, id(1), value, Some(targeting(1)), at(63)).unwrap();
        assert!(leaf_found);
        assert_eq!(leaf_rest, &[0_u8; 0]);
        assert_eq!(
            contains_at_depth(table, id(1), value, Some(targeting(1)), at(64)),
            Err(WalkError::NestingTooDeep)
        );
        validate(table, id(63), value).unwrap();
        validate(table, id(64), value).unwrap();
        assert_eq!(validate(table, id(65), value), Err(WalkError::NestingTooDeep));
    }

    #[test]
    fn proof_access_traverses_fixed_unit_arrays_without_input_bytes() {
        let definitions = zero_sized();
        let table = Table::new(&definitions);
        validate(&table, id(1), &[]).unwrap();
        assert_eq!(contains(&table, id(1), &[], targeting(1)), Ok(true));
        assert_eq!(contains(&table, id(1), &[], targeting(0)), Ok(true));
        assert_eq!(validate(&table, id(1), &[0]), Err(WalkError::Malformed));
    }

    #[test]
    fn proof_access_obeys_the_exact_depth_boundary_for_zero_byte_wrappers() {
        let definitions = zero_sized();
        let table = Table::new(&definitions);
        let limit = u32::from(depth::MAX_TYPE_NESTING);
        let past = limit.checked_add(1).unwrap();
        validate(&table, id(limit), &[]).unwrap();
        assert_eq!(contains(&table, id(limit), &[], targeting(limit)), Ok(true));
        assert_eq!(validate(&table, id(past), &[]), Err(WalkError::NestingTooDeep));
        assert_eq!(contains(&table, id(past), &[], targeting(0)), Err(WalkError::NestingTooDeep));
    }

    #[test]
    fn char_leaves_obey_depth_63_64_and_65() {
        let definitions = ladder_over(&TypeDef::Primitive(Primitive::Char));
        let table = Table::new(&definitions);
        check_leaf_depths(&table, &[0, 0, 0, 0]);
        assert_eq!(validate(&table, id(1), &[0, 0xD8, 0, 0]), Err(WalkError::Malformed));
    }

    #[test]
    fn bit_sequence_leaves_obey_depth_63_64_and_65() {
        let leaf =
            TypeDef::BitSequence(BitSequenceDef { store_type: id(100), order_type: id(101) });
        let definitions = ladder_over(&leaf);
        let table = Table {
            definitions: &definitions,
            base: &[],
            count: None,
            path: Some((id(101), Path::from_parts(3, LSB0, ()))),
        };
        check_leaf_depths(&table, &[0]);
    }

    #[test]
    fn fixed_borrowed_primitives_consume_exact_spans() {
        let mut one = [0_u8; 32];
        one[0] = 1;
        let negative = [0xFF_u8; 32];
        let vectors: [(Primitive, &[u8]); 15] = [
            (Primitive::Bool, &[1]),
            (Primitive::Char, &[0x41, 0, 0, 0]),
            (Primitive::Str, b"\x08ab"),
            (Primitive::U8, &one[..1]),
            (Primitive::U16, &one[..2]),
            (Primitive::U32, &one[..4]),
            (Primitive::U64, &one[..8]),
            (Primitive::U128, &one[..16]),
            (Primitive::U256, &one[..32]),
            (Primitive::I8, &negative[..1]),
            (Primitive::I16, &negative[..2]),
            (Primitive::I32, &negative[..4]),
            (Primitive::I64, &negative[..8]),
            (Primitive::I128, &negative[..16]),
            (Primitive::I256, &negative[..32]),
        ];
        for (primitive, encoded) in vectors {
            let expected = if primitive == Primitive::Str { None } else { Some(encoded.len()) };
            assert_eq!(primitive.encoded_len(), expected);
            for length in 0..encoded.len() {
                assert_eq!(
                    value::decode_primitive(primitive, &encoded[..length]),
                    Err(WalkError::Malformed)
                );
            }
            let mut storage = [0_u8; 33];
            let len = concatenate(&[encoded, &[0xA5]], &mut storage);
            let trailed = &storage[..len];
            let (decoded, rest) = value::decode_primitive(primitive, trailed).unwrap();
            assert_eq!(rest, &[0xA5]);
            if let Scalar::Str(text) = decoded {
                assert_eq!(text, b"ab");
                assert_eq!(text.as_ptr(), trailed[1..].as_ptr());
            }
        }
    }

    #[test]
    fn fixed_borrowed_values_preserve_rejected_input() {
        let rejected: [(Primitive, &[u8]); 5] = [
            (Primitive::Bool, &[2]),
            (Primitive::Char, &[0, 0xD8, 0, 0]),
            (Primitive::Char, &[0, 0, 0x11, 0]),
            (Primitive::Char, &[0, 0, 0x20, 0]),
            (Primitive::Str, &[4, 0xFF]),
        ];
        for (primitive, encoded) in rejected {
            assert_eq!(value::decode_primitive(primitive, encoded), Err(WalkError::Malformed));
        }
        for primitive in
            [Primitive::U8, Primitive::U16, Primitive::U32, Primitive::U64, Primitive::U128]
        {
            let (_, rest) = value::decode_compact_primitive(Some(primitive), &[0, 0xA5]).unwrap();
            assert_eq!(rest, &[0xA5]);
            for malformed in [&[][..], &[1, 0], &[2, 0, 0], &[3]] {
                assert_eq!(
                    value::decode_compact_primitive(Some(primitive), malformed),
                    Err(WalkError::Malformed)
                );
            }
        }
        let (unit, rest) = value::decode_compact_primitive(None, &[0xA5]).unwrap();
        assert_eq!(unit.kind, CompactKind::Unit);
        assert_eq!(rest, &[0xA5]);
    }

    /// Requires one bit in `store` and `order` to decode in place and every shorter or
    /// noncanonical form to be rejected.
    fn check_bit_sequence_format(store: BitStore, order: BitOrder) {
        let definition = BitSequenceDef { store_type: id(7), order_type: id(8) };
        let format = BitSequenceFormat { store, order };
        let mut wire = [0_u8; 10];
        wire[0] = 4;
        let set = if order == BitOrder::Lsb0 { 1 } else { store.byte_len() };
        wire[set] = if order == BitOrder::Lsb0 { 1 } else { 0x80 };
        let length = store.byte_len().checked_add(1).unwrap();
        wire[length] = 0xA5;
        for short in 0..length {
            assert_eq!(
                value::decode_bit_sequence_format(format, definition, &wire[..short]),
                Err(WalkError::Malformed)
            );
        }
        let (bits, rest) =
            value::decode_bit_sequence_format(format, definition, &wire[..=length]).unwrap();
        assert_eq!(bits.bit_len, 1);
        assert_eq!(bits.bytes.as_ptr(), wire[1..].as_ptr());
        assert_eq!(rest, &[0xA5]);
        wire[1..length].fill(0xFF);
        assert_eq!(
            value::decode_bit_sequence_format(format, definition, &wire[..length]),
            Err(WalkError::Malformed)
        );
    }

    #[test]
    fn fixed_borrowed_bit_sequences_and_aggregate_values_preserve_failed_input() {
        for store in [BitStore::U8, BitStore::U16, BitStore::U32, BitStore::U64] {
            check_bit_sequence_format(store, BitOrder::Lsb0);
            check_bit_sequence_format(store, BitOrder::Msb0);
        }
        let definitions = zero_sized();
        let table = Table::new(&definitions);
        let input = [0xA5];
        assert_eq!(decode(&table, id(65), &input), Err(WalkError::NestingTooDeep));
        let (wire, rest) = decode(&table, id(1), &input).unwrap();
        assert_eq!(wire, &[0_u8; 0]);
        assert_eq!(wire.as_ptr(), input.as_ptr());
        assert_eq!(rest, &input);
    }

    /// A sequence of 1 at 0, nothing at 1, an empty array of 1 at 2, a pair of 1 at 3 and an
    /// option of 1 at 4.
    fn missing<'bytes>() -> [TypeDef<'bytes>; 4] {
        [
            TypeDef::Sequence(id(1)),
            TypeDef::Array { len: 0, ty: id(1) },
            TypeDef::Array { len: 2, ty: id(1) },
            TypeDef::Variant(Variants::Wire(Counted::<Variant<'_>>::from_parts(2, OPTION, 5))),
        ]
    }

    fn shifted(id: TypeId) -> Result<TypeId, QueryError> {
        match id.get() {
            0 => Ok(id),
            2..=4 => Ok(TypeId::new(below(id.get()))),
            _ => Err(QueryError::UnknownType),
        }
    }

    #[test]
    fn proof_occurrence_empty_containers_do_not_resolve_absent_children() {
        let definitions = missing();
        let resolver = Missing(Table::new(&definitions));
        validate(&resolver, id(0), &[0]).unwrap();
        validate(&resolver, id(2), &[]).unwrap();
        validate(&resolver, id(4), &[0]).unwrap();
    }

    #[test]
    fn proof_occurrence_requires_definitions_for_present_children() {
        let definitions = missing();
        let resolver = Missing(Table::new(&definitions));
        assert_eq!(decode(&resolver, id(0), &[4]), Err(WalkError::UnknownType));
        assert_eq!(validate(&resolver, id(3), &[]), Err(WalkError::UnknownType));
        assert_eq!(validate(&resolver, id(4), &[1]), Err(WalkError::UnknownType));
    }

    #[test]
    fn contains_keeps_inline_primitive_and_compact_targets_absent() {
        // 0: u8, 1: u32, 2: Compact(1), 3: Sequence(0), 4: Array { len: 3, ty: 0 }
        let definitions = [
            TypeDef::Primitive(Primitive::U8),
            TypeDef::Primitive(Primitive::U32),
            TypeDef::Compact(id(1)),
            TypeDef::Sequence(id(0)),
            TypeDef::Array { len: 3, ty: id(0) },
        ];
        let table = Table::new(&definitions);
        let u8_target = Target { ty: id(0), variant_index: None };
        let compact_target = Target { ty: id(2), variant_index: None };
        let seq_target = Target { ty: id(3), variant_index: None };
        let arr_target = Target { ty: id(4), variant_index: None };

        // Inline Primitive and Compact types are not proof leaves, matching `zero_reach`.
        assert_eq!(contains(&table, id(0), &[7], u8_target), Ok(false));
        assert_eq!(contains(&table, id(2), &[0], compact_target), Ok(false));
        assert_eq!(contains(&table, id(3), &[12, 1, 2, 3], u8_target), Ok(false));
        assert_eq!(contains(&table, id(4), &[1, 2, 3], u8_target), Ok(false));

        // Container proof-leaf targets still match.
        assert_eq!(contains(&table, id(3), &[12, 1, 2, 3], seq_target), Ok(true));
        assert_eq!(contains(&table, id(4), &[1, 2, 3], arr_target), Ok(true));
    }

    #[test]
    fn depth_64_precedes_malformed_input_for_array_and_sequence_in_all_modes() {
        let definitions = [
            TypeDef::Primitive(Primitive::U8),
            TypeDef::Array { len: 1, ty: id(0) },
            TypeDef::Sequence(id(0)),
        ];
        let table = Table::new(&definitions);
        let max_depth = at(depth::MAX_TYPE_NESTING);
        let target = Some(targeting(1));

        // Array { len: 1, ty: u8 } at depth 64 with empty input must report NestingTooDeep, not Malformed.
        assert_eq!(
            contains_at_depth(&table, id(1), &[], None, max_depth),
            Err(WalkError::NestingTooDeep)
        );
        assert_eq!(
            contains_at_depth(&table, id(1), &[], target, max_depth),
            Err(WalkError::NestingTooDeep)
        );

        // Non-empty Sequence(u8) at depth 64 with truncated payload (count=1, missing element)
        // must report NestingTooDeep in both Validate and Find modes.
        assert_eq!(
            contains_at_depth(&table, id(2), &[4], None, max_depth),
            Err(WalkError::NestingTooDeep)
        );
        assert_eq!(
            contains_at_depth(&table, id(2), &[4], target, max_depth),
            Err(WalkError::NestingTooDeep)
        );

        // Empty Sequence(u8) at depth 64 consumes no child depth and succeeds.
        assert_eq!(contains_at_depth(&table, id(2), &[0], target, max_depth), Ok((false, &[][..])));
    }

    #[test]
    fn depth_64_precedes_malformed_input_for_array_and_sequence_in_collect() {
        let max_depth = at(depth::MAX_TYPE_NESTING);
        let mut work = alloc::vec![
            0_u8;
            crate::decode::census::workspace_len(subtensor_metadata::METADATA).unwrap()
        ];
        let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
        let mut seq_u8 = None;
        let mut arr_non_empty = None;
        for raw in 0..metadata.type_count() {
            let ty = TypeId::new(raw);
            let is_u8 = |inner| {
                matches!(metadata.resolve_definition(inner), Ok(TypeDef::Primitive(Primitive::U8)))
            };
            match metadata.resolve_definition(ty).unwrap() {
                TypeDef::Sequence(inner) if seq_u8.is_none() && is_u8(inner) => seq_u8 = Some(ty),
                TypeDef::Array { len, ty: inner }
                    if len > 0 && arr_non_empty.is_none() && is_u8(inner) =>
                {
                    arr_non_empty = Some(ty);
                }
                TypeDef::Composite(_)
                | TypeDef::Variant(_)
                | TypeDef::Sequence(_)
                | TypeDef::Array { len: _, ty: _ }
                | TypeDef::Tuple(_)
                | TypeDef::Primitive(_)
                | TypeDef::Compact(_)
                | TypeDef::BitSequence(_) => {}
            }
        }
        let mut hits = HitSet::EMPTY;
        assert_eq!(
            collect_at_depth(&metadata, seq_u8.unwrap(), &[4], &mut hits, max_depth),
            Err(WalkError::NestingTooDeep)
        );
        assert_eq!(
            collect_at_depth(&metadata, arr_non_empty.unwrap(), &[], &mut hits, max_depth),
            Err(WalkError::NestingTooDeep)
        );
    }
}
