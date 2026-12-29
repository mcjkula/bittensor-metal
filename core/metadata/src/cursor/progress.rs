//! What a value cursor keeps between steps: fixed-width 32-bit and byte fields, so one layout
//! serves every target and any bytes are a progress that a step checks before it reads.

use crate::cursor::frame::{self, ChildKind, Frame};
use crate::cursor::{self, Batch, CursorError, Node};
use crate::registry::TypeId;
use crate::value::Resolver;
use crate::{cast, depth};

/// Frames a value cursor keeps: one per level from the root to the nesting limit.
pub(crate) const FRAMES: usize = cast::widen_u8_to_usize(depth::MAX_TYPE_NESTING) + 1;

/// Number of frames as a byte, for clamping dirty caller progress in [`Progress::init_in_place`].
const FRAMES_U8: u8 = depth::MAX_TYPE_NESTING + 1;

/// Bits of a byte.
const BYTE_BITS: usize = 8;

/// Bits of one frame kind.
const KIND_BITS: usize = 3;

/// Bytes of the packed frame kinds.
pub(crate) const KIND_BYTES: usize = (KIND_BITS * FRAMES).div_ceil(BYTE_BITS);

/// Bytes of a value cursor progress.
const PROGRESS_BYTES: usize = 556;

/// The bits of one frame kind, at the bottom of a 16-bit window.
const KIND_MASK: u16 = 0b111;

/// The scalar part of a progress, which a failed step restores.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Mark {
    /// Bytes visited.
    position: u32,
    /// Number of open aggregates.
    frame_count: u8,
    /// Whether the root was visited.
    started: u8,
    /// Whether the last node may be skipped.
    can_skip: u8,
}

impl Mark {
    /// Returns the number of open aggregates.
    pub(crate) const fn frame_count(self) -> u8 {
        self.frame_count
    }
}

/// A value cursor's progress through its value: the bytes visited and the aggregates still open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Progress {
    /// Bytes of the value already visited.
    position: u32,
    /// The type of the value.
    root_type_id: TypeId,
    /// The aggregates still open, from the root.
    frames: [Frame; FRAMES],
    /// The kind of each frame, three bits each from the first.
    kinds: [u8; KIND_BYTES],
    /// Number of open aggregates.
    frame_count: u8,
    /// One once the root was visited.
    started: u8,
    /// One when the last node has children that a skip may pass.
    can_skip: u8,
}

const _: () = assert!(
    size_of::<Progress>() == PROGRESS_BYTES && align_of::<Progress>() == align_of::<u32>(),
    "a value cursor's progress has a fixed 32-bit-aligned layout of PROGRESS_BYTES",
);

impl Progress {
    /// The progress of a cursor that has not started on a value of `root_type_id`.
    pub const fn new(root_type_id: TypeId) -> Self {
        Self {
            position: 0,
            root_type_id,
            frames: [Frame::EMPTY; FRAMES],
            kinds: [0; KIND_BYTES],
            frame_count: 0,
            started: 0,
            can_skip: 0,
        }
    }

    /// Returns the bytes of the value already visited.
    pub(crate) const fn position(&self) -> usize {
        cast::widen_u32_to_usize(self.position)
    }

    /// Returns the type of the value.
    #[must_use]
    pub const fn root_type_id(&self) -> TypeId {
        self.root_type_id
    }

    /// Returns the number of open aggregates.
    pub(crate) const fn frame_count(&self) -> u8 {
        self.frame_count
    }

    /// Returns one once the root was visited.
    pub(crate) const fn started(&self) -> u8 {
        self.started
    }

    /// Returns one when the last node has children that a skip may pass.
    pub(crate) const fn can_skip(&self) -> u8 {
        self.can_skip
    }

    /// Returns the scalar part, for [`Self::rewind`].
    pub(crate) const fn mark(&self) -> Mark {
        Mark {
            position: self.position,
            frame_count: self.frame_count,
            started: self.started,
            can_skip: self.can_skip,
        }
    }

    /// Returns how the frame at `level` names its children.
    pub(crate) fn kind(&self, level: usize) -> Result<ChildKind, CursorError> {
        frame::child_kind(self.kind_index(level))
    }

    /// Returns the open frames, or `None` when the count exceeds the frames.
    pub(crate) fn open(&self) -> Option<&[Frame]> {
        self.frames.get(..usize::from(self.frame_count))
    }

    /// Returns the frame at `level`.
    pub(crate) fn frame(&self, level: usize) -> Option<Frame> {
        self.frames.get(level).copied()
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Returns whether the value is complete without copying the progress.
    pub fn done<'bytes, R: Resolver<'bytes> + ?Sized>(
        &self,
        resolver: &'bytes R,
        source: &'bytes [u8],
    ) -> Result<bool, CursorError> {
        cursor::is_done(self, resolver, source)
    }

    /// Copies the active frame prefix `0..count` into `frames` and `kinds`.
    pub(crate) fn save_prefix(
        &self,
        count: usize,
        frames: &mut [Frame; FRAMES],
        kinds: &mut [u8; KIND_BYTES],
    ) {
        if count == 0 {
            return;
        }
        let clamped = count.min(FRAMES);
        if let (Some(destination), Some(source)) =
            (frames.get_mut(..clamped), self.frames.get(..clamped))
        {
            #[expect(
                clippy::disallowed_methods,
                reason = "destination and source both have exact length clamped"
            )]
            destination.copy_from_slice(source);
        }
        let kind_len = clamped.saturating_mul(KIND_BITS).div_ceil(BYTE_BITS).min(KIND_BYTES);
        if let (Some(destination), Some(source)) =
            (kinds.get_mut(..kind_len), self.kinds.get(..kind_len))
        {
            #[expect(
                clippy::disallowed_methods,
                reason = "destination and source both have exact length kind_len"
            )]
            destination.copy_from_slice(source);
        }
    }

    /// Writes the root type id on a progress whose bytes are already zeroed.
    pub const fn write_root_zeroed(&mut self, root_type_id: TypeId) {
        self.root_type_id = root_type_id;
    }

    // laws: unverified -- indexes mutable slice subrange via core::slice::get_mut
    /// Resets this progress in place to start on a value of `root_type_id`, clearing only the
    /// active frame prefix instead of constructing a 556-byte `Progress` on the stack.
    pub fn init_in_place(&mut self, root_type_id: TypeId) {
        let active = self.frame_count.min(FRAMES_U8);
        if active != 0 {
            self.clear(0, active);
        }
        self.position = 0;
        self.root_type_id = root_type_id;
        self.frame_count = 0;
        self.started = 0;
        self.can_skip = 0;
    }

    /// Sets the bytes visited, which a 32-bit position holds.
    pub(crate) fn advance_to(&mut self, position: usize) -> Result<(), CursorError> {
        let Ok(position) = u32::try_from(position) else { return Err(CursorError::Malformed) };
        self.position = position;
        Ok(())
    }

    /// Keeps the first `frame_count` aggregates open.
    pub(crate) const fn keep_frames(&mut self, frame_count: u8) {
        self.frame_count = frame_count;
    }

    /// Records that the root was visited.
    pub(crate) const fn start(&mut self) {
        self.started = 1;
    }

    /// Records whether the last node, with `child_count` children, has any a skip may pass.
    pub(crate) const fn allow_skip(&mut self, child_count: usize) {
        self.can_skip = if child_count == 0 { 0 } else { 1 };
    }

    /// Restores the scalar part `mark` recorded.
    pub(crate) const fn rewind(&mut self, mark: Mark) {
        self.position = mark.position;
        self.frame_count = mark.frame_count;
        self.started = mark.started;
        self.can_skip = mark.can_skip;
    }

    /// Sets the kind of the frame at `level` to the wire index `kind`.
    pub(crate) fn store_kind(&mut self, level: usize, kind: u8) {
        let (byte, shift) = kind_at(level);
        let cleared = self.kind_window(byte) & !KIND_MASK.wrapping_shl(shift);
        let window = cleared | (u16::from(kind) & KIND_MASK).wrapping_shl(shift);
        let [low, high] = window.to_le_bytes();
        if let Some(slot) = self.kinds.get_mut(byte) {
            *slot = low;
        }
        if let Some(slot) = self.kinds.get_mut(byte.saturating_add(1)) {
            *slot = high;
        }
    }

    /// Replaces the frame at `level`.
    pub(crate) fn store_frame(&mut self, level: usize, frame: Frame) {
        if let Some(slot) = self.frames.get_mut(level) {
            *slot = frame;
        }
    }

    /// Resets the frames `start..end`, which are no longer open.
    // reason: prevents LLVM from unrolling 32 iterations (~900 bytes) into each dynamic cursor step
    // (`next_node_into_dyn`, `next_node_dyn`, `next_nodes_dyn`) on Cortex-M33 (PR1/PR3).
    #[inline(never)]
    pub(crate) fn clear(&mut self, start: u8, end: u8) {
        let from = usize::from(start);
        let to = usize::from(end).min(FRAMES);
        if let Some(slice) = self.frames.get_mut(from..to) {
            slice.fill(Frame::EMPTY);
        }
        for level in from..to {
            self.store_kind(level, 0);
        }
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Advances this progress in place to the next node of `source`, passing it to `write` for
    /// direct emission into `target`, and returns whether a node was found.
    pub fn next_node_into<'bytes, R: Resolver<'bytes> + ?Sized, T>(
        &mut self,
        resolver: &'bytes R,
        source: &'bytes [u8],
        target: &mut T,
        write: fn(Option<&Node<'bytes>>, &mut T),
    ) -> Result<bool, CursorError> {
        cursor::step_node_into(self, resolver, source, target, write)
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Advances this progress in place to the next node of `source`, or `None` once complete.
    pub fn next_node<'bytes, R: Resolver<'bytes> + ?Sized>(
        &mut self,
        resolver: &'bytes R,
        source: &'bytes [u8],
    ) -> Result<Option<Node<'bytes>>, CursorError> {
        cursor::step_node(self, resolver, source)
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Advances this progress through up to `output.len()` nodes of `source` and reports
    /// how many nodes were written and whether the value is complete.
    pub fn next_nodes<'bytes, R: Resolver<'bytes> + ?Sized, T>(
        &mut self,
        resolver: &'bytes R,
        source: &'bytes [u8],
        write: fn(Node<'bytes>, &mut T),
        output: &mut [T],
    ) -> Result<Batch, CursorError> {
        cursor::step_nodes(self, resolver, source, write, output)
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Skips the children of the last node in place and returns whether it had any.
    pub fn skip<'bytes, R: Resolver<'bytes> + ?Sized>(
        &mut self,
        resolver: &'bytes R,
        source: &'bytes [u8],
    ) -> Result<bool, CursorError> {
        cursor::skip_children(self, resolver, source)
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Shortens the walk below `node` in place when it is a sequence or array of two or more
    /// primitive or zero-sized elements.
    pub fn skip_repeated_children<'bytes, R: Resolver<'bytes> + ?Sized>(
        &mut self,
        resolver: &'bytes R,
        source: &'bytes [u8],
        node: &Node<'bytes>,
    ) -> Result<(), CursorError> {
        cursor::skip_repeated(self, resolver, source, node)
    }

    /// Restores the active frame prefix saved in `frames`/`kinds` and rewinds scalar progress to
    /// `mark`, clearing any frames opened above `mark.frame_count()` up to `high_water`.
    pub(crate) fn restore_prefix(
        &mut self,
        mark: Mark,
        high_water: u8,
        frames: &[Frame; FRAMES],
        kinds: &[u8; KIND_BYTES],
    ) {
        let saved = mark.frame_count();
        if high_water > saved {
            self.clear(saved, high_water);
        }
        let count = usize::from(saved).min(FRAMES);
        if count != 0 {
            if let (Some(destination), Some(source)) =
                (self.frames.get_mut(..count), frames.get(..count))
            {
                #[expect(
                    clippy::disallowed_methods,
                    reason = "destination and source both have exact length count"
                )]
                destination.copy_from_slice(source);
            }
            let kind_len = count.saturating_mul(KIND_BITS).div_ceil(BYTE_BITS).min(KIND_BYTES);
            if let (Some(destination), Some(source)) =
                (self.kinds.get_mut(..kind_len), kinds.get(..kind_len))
            {
                #[expect(
                    clippy::disallowed_methods,
                    reason = "destination and source both have exact length kind_len"
                )]
                destination.copy_from_slice(source);
            }
        }
        self.rewind(mark);
    }

    /// Returns the wire index of the kind of the frame at `level`.
    fn kind_index(&self, level: usize) -> u8 {
        let (byte, shift) = kind_at(level);
        let [low, _] = (self.kind_window(byte).wrapping_shr(shift) & KIND_MASK).to_le_bytes();
        low
    }

    /// Returns the two kind bytes from `byte`, the first in the low half.
    fn kind_window(&self, byte: usize) -> u16 {
        let low = self.kinds.get(byte).copied().unwrap_or(0);
        let high = self.kinds.get(byte.saturating_add(1)).copied().unwrap_or(0);
        u16::from_le_bytes([low, high])
    }
}

/// Returns the byte and the bit within it where the kind of the frame at `level` starts; past
/// the kinds, a byte no kind has.
fn kind_at(level: usize) -> (usize, u32) {
    let Ok(bit) = u32::try_from(level.saturating_mul(KIND_BITS)) else { return (KIND_BYTES, 0) };
    (cast::widen_u32_to_usize(bit / u8::BITS), bit % u8::BITS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cursor::ValueCursor;
    use crate::registry::{Primitive, TypeDef};
    use crate::value::tests::Table;

    #[test]
    fn a_walk_resumed_from_its_progress_at_every_step_equals_the_direct_walk() {
        let definitions = [
            TypeDef::Sequence(TypeId::new(1)),
            TypeDef::Array { len: 2, ty: TypeId::new(2) },
            TypeDef::Primitive(Primitive::U16),
        ];
        let table = Table::new(&definitions);
        let source = [8_u8, 1, 0, 2, 0, 3, 0, 4, 0];
        let mut direct = ValueCursor::new(&table, TypeId::new(0), &source);
        let mut progress = *direct.progress();
        let mut nodes = 0_usize;
        // reason: seven nodes and the end, each step resumed from the last progress.
        for _ in 0_u8..8 {
            let expected = direct.next_node();
            let mut resumed = ValueCursor::resume(&table, &source, &progress);
            assert_eq!(resumed.next_node(), expected);
            assert_eq!(resumed, direct);
            progress = *resumed.progress();
            nodes = nodes.saturating_add(usize::from(expected.is_ok_and(|node| node.is_some())));
        }
        assert_eq!(nodes, 7);
        assert_eq!(direct.next_node(), Ok(None));
        let mut skipping = ValueCursor::new(&table, TypeId::new(0), &source);
        assert!(skipping.next_node().is_ok_and(|node| node.is_some()));
        assert!(skipping.next_node().is_ok_and(|node| node.is_some()));
        let mut resumed = ValueCursor::resume(&table, &source, skipping.progress());
        assert_eq!(resumed.skip(), skipping.skip());
        assert_eq!(resumed, skipping);
        assert_eq!(resumed.position(), 5);
    }

    #[test]
    fn a_resumed_progress_with_an_unreachable_flag_is_rejected_unchanged() {
        let definitions = [TypeDef::Primitive(Primitive::U8)];
        let table = Table::new(&definitions);
        let source = [7_u8];
        for (started, can_skip) in [(2, 0), (0, 2), (1, 2)] {
            let mut progress = *ValueCursor::new(&table, TypeId::new(0), &source).progress();
            progress.started = started;
            progress.can_skip = can_skip;
            let mut cursor = ValueCursor::resume(&table, &source, &progress);
            assert_eq!(cursor.next_node(), Err(CursorError::InvalidCursor));
            assert_eq!(*cursor.progress(), progress);
        }
        let mut progress = *ValueCursor::new(&table, TypeId::new(0), &source).progress();
        progress.position = 2;
        let mut past_end = ValueCursor::resume(&table, &source, &progress);
        assert_eq!(past_end.skip(), Err(CursorError::InvalidCursor));
        progress.position = 0;
        progress.frame_count = 66;
        progress.started = 1;
        let mut too_many_frames = ValueCursor::resume(&table, &source, &progress);
        assert_eq!(too_many_frames.next_node(), Err(CursorError::InvalidCursor));
        let beyond = usize::try_from(u64::from(u32::MAX) + 1).unwrap();
        assert_eq!(progress.advance_to(beyond), Err(CursorError::Malformed));
        assert_eq!(progress.advance_to(beyond - 1), Ok(()));
        assert_eq!(progress.position(), beyond - 1);
    }

    #[test]
    fn every_frame_kind_is_kept_apart_from_its_neighbours() {
        let mut progress = Progress::new(TypeId::new(0));
        for level in 0..FRAMES {
            let Ok(kind) = u8::try_from(level % 7) else { panic!("a kind fits a byte") };
            progress.store_kind(level, kind);
        }
        for level in 0..FRAMES {
            let Ok(kind) = u8::try_from(level % 7) else { panic!("a kind fits a byte") };
            assert_eq!(progress.kind_index(level), kind);
        }
        progress.store_kind(FRAMES - 1, 7);
        assert_eq!(progress.kind(FRAMES - 1), Err(CursorError::InvalidCursor));
        assert_eq!(progress.kind_index(FRAMES - 2), 0);
        progress.clear(0, 64);
        assert!((0..64).all(|level| progress.kind_index(level) == 0));
        assert_eq!(progress.kind_index(FRAMES - 1), 7);
    }

    #[test]
    fn in_place_progress_steps_and_init_match_value_cursor_atomically() {
        let definitions = [
            TypeDef::Sequence(TypeId::new(1)),
            TypeDef::Array { len: 2, ty: TypeId::new(2) },
            TypeDef::Primitive(Primitive::U16),
        ];
        let table = Table::new(&definitions);
        let source = [8_u8, 1, 0, 2, 0, 3, 0, 4, 0];
        let mut direct = ValueCursor::new(&table, TypeId::new(0), &source);
        let mut progress = Progress::new(TypeId::new(99));
        progress.init_in_place(TypeId::new(0));
        assert_eq!(progress.done(&table, &source), Ok(false));
        for _ in 0_u8..8 {
            assert_eq!(progress.next_node(&table, &source), direct.next_node());
            assert_eq!(progress, *direct.progress());
        }
        assert_eq!(progress.done(&table, &source), Ok(true));
        progress.init_in_place(TypeId::new(0));
        assert!(progress.next_node(&table, &source).is_ok_and(|node| node.is_some()));
        assert!(progress.next_node(&table, &source).is_ok_and(|node| node.is_some()));
        assert_eq!(progress.skip(&table, &source), Ok(true));
        assert_eq!(progress.position(), 5);
        let before = progress;
        assert_eq!(progress.next_node(&table, &source[..3]), Err(CursorError::InvalidCursor));
        assert_eq!(progress, before);
    }
}
