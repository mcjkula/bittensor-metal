//! Cursors over a value and over a type's path, one step per call.
//!
//! A cursor is a copyable record: the registry, the bytes it reads and integer state that names
//! children by their offset in the registry's bytes, never by address. Each step checks that
//! state before it reads, and a step that fails leaves the cursor as it was.

use core::error::Error;
use core::fmt;

use crate::cast;
use crate::cursor::frame::{ChildKind, Children, Frame};
use crate::cursor::progress::{Mark, Progress};
use crate::depth::Depth;
use crate::registry::bits::BitSequenceDef;
use crate::registry::field::{self, Field};
use crate::registry::{Primitive, TypeDef, TypeForm, TypeId, reference, wire};
use crate::value::{
    self, BitSequence, Compact, CursorDefinition, IndexedChildren, Resolver, Scalar, walk,
};

mod failure;
mod frame;
pub mod path;
pub mod progress;

/// Children of a sequence or array from which the later ones repeat the first.
const MIN_REPEATED_CHILDREN: usize = 2;

/// Reasons a cursor step fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorError {
    /// The cursor's state is not one a cursor reaches.
    InvalidCursor,
    /// A compact wraps no compact-encodable integer.
    InvalidField,
    /// The value or the metadata is malformed.
    Malformed,
    /// The value nests deeper than the nesting limit.
    NestingTooDeep,
    /// A type id names no type of the registry.
    UnknownType,
}

impl fmt::Display for CursorError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidCursor => "value cursor state is invalid",
            Self::InvalidField => "compact wraps no compact-encodable integer",
            Self::Malformed => "value or metadata is malformed",
            Self::NestingTooDeep => "value nesting exceeds the limit",
            Self::UnknownType => "type id names no registered type",
        })
    }
}

impl Error for CursorError {}

/// What a value is: an aggregate, with the variant index of an enum, or a leaf with its value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape<'bytes, Bits> {
    /// A composite.
    Composite,
    /// An enum variant, by index.
    Variant(u8),
    /// A sequence.
    Sequence,
    /// An array.
    Array,
    /// A tuple.
    Tuple,
    /// A primitive.
    Primitive(Scalar<'bytes>),
    /// A compact integer.
    Compact(Compact),
    /// A bit sequence.
    BitSequence(Bits),
}

/// What a value cursor reports of a value.
pub type Kind<'bytes> = Shape<'bytes, BitSequence<'bytes>>;

/// One value a cursor visits, in pre-order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Node<'bytes> {
    /// The type of the value.
    pub type_id: TypeId,
    /// Levels between the root value and this one.
    pub depth: u8,
    /// The name of the field that holds the value.
    pub field_name: Option<&'bytes [u8]>,
    /// The type name of the field that holds the value.
    pub type_name: Option<&'bytes [u8]>,
    /// The name of the variant, for an enum value.
    pub variant_name: Option<&'bytes [u8]>,
    /// Number of children the value has.
    pub child_count: usize,
    /// The encoding of the value up to its first child.
    pub encoded: &'bytes [u8],
    /// The value.
    pub value: Kind<'bytes>,
}

/// What [`ValueCursor::next_nodes`] wrote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Batch {
    /// Nodes written to the scratch.
    pub written: usize,
    /// Whether the value is complete.
    pub done: bool,
}

/// What a state check covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Check {
    /// The cursor's own state and frames.
    Frames,
    /// Also that each frame's children lie in the registry.
    Children,
}

/// A value to report once its type is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Pending<'bytes> {
    /// The type of the value.
    type_id: TypeId,
    /// The metadata nesting budget at the value.
    metadata_depth: Depth,
    /// Levels between the root and the value.
    value_depth: u8,
    /// The name of the field that holds it.
    field_name: Option<&'bytes [u8]>,
    /// The type name of the field that holds it.
    type_name: Option<&'bytes [u8]>,
}

/// What a failed step restores.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Checkpoint {
    /// The scalar progress before the step.
    mark: Mark,
    /// The first frame the step changed, and its index.
    frame: Option<(usize, Frame)>,
}

/// What a value opens once its type is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Opened<'bytes> {
    /// The value.
    value: Kind<'bytes>,
    /// Number of children it has.
    child_count: usize,
    /// The name of the variant, for an enum value.
    variant_name: Option<&'bytes [u8]>,
}

impl<'bytes> Opened<'bytes> {
    /// A value without children.
    const fn leaf(value: &Kind<'bytes>) -> Self {
        Self { value: *value, child_count: 0, variant_name: None }
    }
}

/// Whether a cursor step must validate `Progress` before reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Trust {
    /// Progress came from caller bytes (`Progress::*` or unvalidated `resume`).
    Unverified,
    /// Progress was constructed and maintained exclusively by [`ValueCursor`].
    Trusted,
}

/// A cursor over one value of a type, visiting its nodes in pre-order.
#[derive(Debug)]
pub struct ValueCursor<'bytes, R: ?Sized> {
    /// The registry.
    resolver: &'bytes R,
    /// The encoded value.
    source: &'bytes [u8],
    /// The bytes visited and the aggregates still open.
    progress: Progress,
    /// Whether `progress` is already validated for `resolver` and `source`.
    trust: Trust,
}

impl<R: ?Sized + PartialEq> PartialEq for ValueCursor<'_, R> {
    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    fn eq(&self, other: &Self) -> bool {
        self.resolver == other.resolver
            && self.source == other.source
            && self.progress == other.progress
    }
}

impl<R: ?Sized + Eq> Eq for ValueCursor<'_, R> {}

impl<R: ?Sized> Clone for ValueCursor<'_, R> {
    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    fn clone(&self) -> Self {
        *self
    }
}

impl<R: ?Sized> Copy for ValueCursor<'_, R> {}

impl<'bytes, R: Resolver<'bytes> + ?Sized> ValueCursor<'bytes, R> {
    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Returns a cursor over the value `source` of `type_id`.
    pub const fn new(resolver: &'bytes R, type_id: TypeId, source: &'bytes [u8]) -> Self {
        Self { resolver, source, progress: Progress::new(type_id), trust: Trust::Trusted }
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Returns a cursor over `source` that continues from `progress`, which each step checks
    /// before it reads.
    pub const fn resume(resolver: &'bytes R, source: &'bytes [u8], progress: &Progress) -> Self {
        Self { resolver, source, progress: *progress, trust: Trust::Unverified }
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Returns the bytes visited and the aggregates still open, for [`Self::resume`].
    #[must_use]
    pub const fn progress(&self) -> &Progress {
        &self.progress
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Returns whether the value is complete.
    pub fn done(&self) -> Result<bool, CursorError> {
        match self.trust {
            Trust::Trusted => done_validated(&self.progress, self.source),
            Trust::Unverified => is_done(&self.progress, self.resolver, self.source),
        }
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Returns the bytes of the value already visited.
    #[must_use]
    pub const fn position(&self) -> usize {
        self.progress.position()
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Advances to the next node, or returns `None` once the value is complete.
    pub fn next_node(&mut self) -> Result<Option<Node<'bytes>>, CursorError> {
        let node =
            step_node_with_trust(&mut self.progress, self.resolver, self.source, self.trust)?;
        self.trust = Trust::Trusted;
        Ok(node)
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Writes up to `output.len()` next nodes through `write` and reports how many and whether
    /// the value is complete.
    pub fn next_nodes<T>(
        &mut self,
        write: fn(Node<'bytes>, &mut T),
        output: &mut [T],
    ) -> Result<Batch, CursorError> {
        let batch = step_nodes_with_trust(
            &mut self.progress,
            self.resolver,
            self.source,
            write,
            self.trust,
            output,
        )?;
        self.trust = Trust::Trusted;
        Ok(batch)
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Skips the children of the last node and returns whether it had any.
    pub fn skip(&mut self) -> Result<bool, CursorError> {
        let skipped =
            skip_children_with_trust(&mut self.progress, self.resolver, self.source, self.trust)?;
        self.trust = Trust::Trusted;
        Ok(skipped)
    }

    // laws: unverified -- generic unsized Resolver, Output, or ProofNodes parameter outside SMT subset
    /// Shortens the walk below `node`, the last node read, when it is a sequence or array of two
    /// or more elements: elements of a primitive are skipped, and of elements that encode in zero
    /// bytes only the first is visited. Each element of a primitive would otherwise be one node,
    /// and each zero-sized element the same node again.
    pub fn skip_repeated_children(&mut self, node: &Node<'bytes>) -> Result<(), CursorError> {
        skip_repeated_with_trust(&mut self.progress, self.resolver, self.source, node, self.trust)?;
        self.trust = Trust::Trusted;
        Ok(())
    }
}

/// Advances `progress` in place to the next node of `source`, writing it through `write` into
/// `target` without returning `Node` across the ABI boundary, and reports whether a node was found.
#[cfg(target_pointer_width = "32")]
pub(crate) fn step_node_into<'bytes, R: Resolver<'bytes> + ?Sized, T>(
    progress: &mut Progress,
    resolver: &'bytes R,
    source: &'bytes [u8],
    target: &mut T,
    write: fn(Option<&Node<'bytes>>, &mut T),
) -> Result<bool, CursorError> {
    if let Some(dynamic) = resolver.as_dyn() {
        return next_node_into_dyn(progress, dynamic, source, target, write);
    }
    let node = CursorMut { resolver, source, progress }.next_node(Trust::Unverified)?;
    write(node.as_ref(), target);
    Ok(node.is_some())
}

/// Advances `progress` in place to the next node of `source`, writing it through `write` into
/// `target` without returning `Node` across the ABI boundary, and reports whether a node was found.
#[cfg(not(target_pointer_width = "32"))]
pub(crate) fn step_node_into<'bytes, R: Resolver<'bytes> + ?Sized, T>(
    progress: &mut Progress,
    resolver: &'bytes R,
    source: &'bytes [u8],
    target: &mut T,
    write: fn(Option<&Node<'bytes>>, &mut T),
) -> Result<bool, CursorError> {
    let node = CursorMut { resolver, source, progress }.next_node(Trust::Unverified)?;
    write(node.as_ref(), target);
    Ok(node.is_some())
}

/// Shared non-generic single-node step that writes directly into `target` through `write`.
// reason: avoids returning a 72-byte `Result<Option<Node>, CursorError>` across the call boundary
// while sharing `validate_state_dyn` and `decode_step_dyn` on Cortex-M33.
#[inline(never)]
#[cfg(target_pointer_width = "32")]
fn next_node_into_dyn<'bytes, T>(
    progress: &mut Progress,
    resolver: &dyn Resolver<'bytes>,
    source: &'bytes [u8],
    target: &mut T,
    write: fn(Option<&Node<'bytes>>, &mut T),
) -> Result<bool, CursorError> {
    validate_state_dyn(progress, resolver, source, Check::Children)?;
    let mut checkpoint = Checkpoint { mark: progress.mark(), frame: None };
    progress.allow_skip(0);
    let result = decode_step_dyn(progress, resolver, source, Some(&mut checkpoint));
    match &result {
        Ok(node) => {
            let opened = progress.frame_count();
            let previous = checkpoint.mark.frame_count();
            if opened < previous {
                progress.clear(opened, previous);
            }
            write(node.as_ref(), target);
            Ok(node.is_some())
        }
        Err(failure) => {
            restore_dyn(progress, resolver, source, &checkpoint);
            Err(*failure)
        }
    }
}

/// Advances `progress` in place to the next node of `source`.
pub(crate) fn step_node<'bytes, R: Resolver<'bytes> + ?Sized>(
    progress: &mut Progress,
    resolver: &'bytes R,
    source: &'bytes [u8],
) -> Result<Option<Node<'bytes>>, CursorError> {
    step_node_with_trust(progress, resolver, source, Trust::Unverified)
}

/// Advances `progress` in place to the next node of `source`, skipping state validation when
/// `trust` is [`Trust::Trusted`].
#[cfg(target_pointer_width = "32")]
fn step_node_with_trust<'bytes, R: Resolver<'bytes> + ?Sized>(
    progress: &mut Progress,
    resolver: &'bytes R,
    source: &'bytes [u8],
    trust: Trust,
) -> Result<Option<Node<'bytes>>, CursorError> {
    if let Some(dynamic) = resolver.as_dyn() {
        return next_node_dyn(progress, dynamic, source, trust);
    }
    CursorMut { resolver, source, progress }.next_node(trust)
}

/// Advances `progress` in place to the next node of `source`, skipping state validation when
/// `trust` is [`Trust::Trusted`].
#[cfg(not(target_pointer_width = "32"))]
fn step_node_with_trust<'bytes, R: Resolver<'bytes> + ?Sized>(
    progress: &mut Progress,
    resolver: &'bytes R,
    source: &'bytes [u8],
    trust: Trust,
) -> Result<Option<Node<'bytes>>, CursorError> {
    CursorMut { resolver, source, progress }.next_node(trust)
}

/// Shared non-generic single-node step over any [`Resolver`].
// reason: collapses 3 per-resolver `ValueCursor::next_node` copies into 1 symbol on Cortex-M33.
#[inline(never)]
#[cfg(target_pointer_width = "32")]
fn next_node_dyn<'bytes>(
    progress: &mut Progress,
    resolver: &dyn Resolver<'bytes>,
    source: &'bytes [u8],
    trust: Trust,
) -> Result<Option<Node<'bytes>>, CursorError> {
    if trust == Trust::Unverified {
        validate_state_dyn(progress, resolver, source, Check::Children)?;
    }
    let mut checkpoint = Checkpoint { mark: progress.mark(), frame: None };
    progress.allow_skip(0);
    let node = match decode_step_dyn(progress, resolver, source, Some(&mut checkpoint)) {
        Ok(node) => node,
        Err(failure) => {
            restore_dyn(progress, resolver, source, &checkpoint);
            return Err(failure);
        }
    };
    let opened = progress.frame_count();
    let previous = checkpoint.mark.frame_count();
    if opened < previous {
        progress.clear(opened, previous);
    }
    Ok(node)
}

/// Advances `progress` through up to `output.len()` nodes of `source`.
pub(crate) fn step_nodes<'bytes, R: Resolver<'bytes> + ?Sized, T>(
    progress: &mut Progress,
    resolver: &'bytes R,
    source: &'bytes [u8],
    write: fn(Node<'bytes>, &mut T),
    output: &mut [T],
) -> Result<Batch, CursorError> {
    step_nodes_with_trust(progress, resolver, source, write, Trust::Unverified, output)
}

/// Advances `progress` through up to `output.len()` nodes of `source`, skipping state
/// validation when `trust` is [`Trust::Trusted`].
#[cfg(target_pointer_width = "32")]
fn step_nodes_with_trust<'bytes, R: Resolver<'bytes> + ?Sized, T>(
    progress: &mut Progress,
    resolver: &'bytes R,
    source: &'bytes [u8],
    write: fn(Node<'bytes>, &mut T),
    trust: Trust,
    output: &mut [T],
) -> Result<Batch, CursorError> {
    if let Some(dynamic) = resolver.as_dyn() {
        return next_nodes_dyn(progress, dynamic, source, write, trust, output);
    }
    next_nodes_in_place(progress, resolver, source, write, trust, output)
}

/// Advances `progress` through up to `output.len()` nodes of `source`, skipping state
/// validation when `trust` is [`Trust::Trusted`].
#[cfg(not(target_pointer_width = "32"))]
fn step_nodes_with_trust<'bytes, R: Resolver<'bytes> + ?Sized, T>(
    progress: &mut Progress,
    resolver: &'bytes R,
    source: &'bytes [u8],
    write: fn(Node<'bytes>, &mut T),
    trust: Trust,
    output: &mut [T],
) -> Result<Batch, CursorError> {
    next_nodes_in_place(progress, resolver, source, write, trust, output)
}

/// Stages a batch of nodes over `&dyn Resolver`, calling out-of-line `validate_state_dyn` and
/// `decode_step_dyn` directly so neither is inlined into the batch loop.
// reason: collapses 3 per-resolver `step_nodes` copies into 1 symbol on Cortex-M33.
#[inline(never)]
#[cfg(target_pointer_width = "32")]
fn next_nodes_dyn<'bytes, T>(
    progress: &mut Progress,
    resolver: &dyn Resolver<'bytes>,
    source: &'bytes [u8],
    write: fn(Node<'bytes>, &mut T),
    trust: Trust,
    output: &mut [T],
) -> Result<Batch, CursorError> {
    if trust == Trust::Unverified {
        validate_state_dyn(progress, resolver, source, Check::Children)?;
    }
    if progress.frame_count() == 0 {
        next_nodes_from_root(
            progress,
            source,
            write,
            |state| decode_step_dyn(state, resolver, source, None),
            output,
        )
    } else {
        next_nodes_mid_walk_dyn(progress, resolver, source, write, output)
    }
}

/// Runs a batch in place when frames are already open, backing up only the active prefix.
// reason: keeps the 545-byte active-prefix backup buffer off root-start batch calls on Cortex-M33.
#[inline(never)]
#[cfg(target_pointer_width = "32")]
fn next_nodes_mid_walk_dyn<'bytes, T>(
    progress: &mut Progress,
    resolver: &dyn Resolver<'bytes>,
    source: &'bytes [u8],
    write: fn(Node<'bytes>, &mut T),
    output: &mut [T],
) -> Result<Batch, CursorError> {
    next_nodes_mid_walk(
        progress,
        source,
        write,
        |state| decode_step_dyn(state, resolver, source, None),
        output,
    )
}

/// Stages a batch of nodes in place without copying the full 556-byte [`Progress`] struct.
fn next_nodes_in_place<'bytes, R: Resolver<'bytes> + ?Sized, T>(
    progress: &mut Progress,
    resolver: &'bytes R,
    source: &'bytes [u8],
    write: fn(Node<'bytes>, &mut T),
    trust: Trust,
    output: &mut [T],
) -> Result<Batch, CursorError> {
    if trust == Trust::Unverified {
        CursorRef { resolver, source, progress }.validate_state(Check::Children)?;
    }
    if progress.frame_count() == 0 {
        return next_nodes_from_root(
            progress,
            source,
            write,
            |state| CursorMut { resolver, source, progress: state }.decode(None),
            output,
        );
    }
    next_nodes_mid_walk(
        progress,
        source,
        write,
        |state| CursorMut { resolver, source, progress: state }.decode(None),
        output,
    )
}

/// Runs an in-place batch starting with zero open frames (zero prefix backup bytes).
fn next_nodes_from_root<
    'bytes,
    T,
    F: FnMut(&mut Progress) -> Result<Option<Node<'bytes>>, CursorError>,
>(
    progress: &mut Progress,
    source: &'bytes [u8],
    write: fn(Node<'bytes>, &mut T),
    mut step: F,
    output: &mut [T],
) -> Result<Batch, CursorError> {
    let saved_mark = progress.mark();
    let mut high_water: u8 = 0;
    let mut written: usize = 0;
    let mut complete = false;
    for slot in output.iter_mut() {
        progress.allow_skip(0);
        let next = match step(progress) {
            Ok(next) => next,
            Err(failure) => {
                high_water = high_water.max(progress.frame_count());
                if high_water != 0 {
                    progress.clear(0, high_water);
                }
                progress.rewind(saved_mark);
                return Err(failure);
            }
        };
        high_water = high_water.max(progress.frame_count());
        let Some(node) = next else {
            complete = true;
            break;
        };
        write(node, slot);
        written = written.saturating_add(1);
    }
    if !complete {
        match done_validated(progress, source) {
            Ok(done) => complete = done,
            Err(failure) => {
                if high_water != 0 {
                    progress.clear(0, high_water);
                }
                progress.rewind(saved_mark);
                return Err(failure);
            }
        }
    }
    let opened = progress.frame_count();
    if opened < high_water {
        progress.clear(opened, high_water);
    }
    Ok(Batch { written, done: complete })
}

/// Runs an in-place batch when frames are already open, backing up only the active prefix.
fn next_nodes_mid_walk<
    'bytes,
    T,
    F: FnMut(&mut Progress) -> Result<Option<Node<'bytes>>, CursorError>,
>(
    progress: &mut Progress,
    source: &'bytes [u8],
    write: fn(Node<'bytes>, &mut T),
    mut step: F,
    output: &mut [T],
) -> Result<Batch, CursorError> {
    let saved_mark = progress.mark();
    let mut saved_frames = [Frame::EMPTY; progress::FRAMES];
    let mut saved_kinds = [0_u8; progress::KIND_BYTES];
    progress.save_prefix(
        usize::from(saved_mark.frame_count()),
        &mut saved_frames,
        &mut saved_kinds,
    );
    let mut high_water = saved_mark.frame_count();
    let mut written: usize = 0;
    let mut complete = false;
    for slot in output.iter_mut() {
        progress.allow_skip(0);
        let next = match step(progress) {
            Ok(next) => next,
            Err(failure) => {
                high_water = high_water.max(progress.frame_count());
                progress.restore_prefix(saved_mark, high_water, &saved_frames, &saved_kinds);
                return Err(failure);
            }
        };
        high_water = high_water.max(progress.frame_count());
        let Some(node) = next else {
            complete = true;
            break;
        };
        write(node, slot);
        written = written.saturating_add(1);
    }
    if !complete {
        match done_validated(progress, source) {
            Ok(done) => complete = done,
            Err(failure) => {
                progress.restore_prefix(saved_mark, high_water, &saved_frames, &saved_kinds);
                return Err(failure);
            }
        }
    }
    let opened = progress.frame_count();
    if opened < high_water {
        progress.clear(opened, high_water);
    }
    Ok(Batch { written, done: complete })
}

/// Skips the children of the last node in place.
pub(crate) fn skip_children<'bytes, R: Resolver<'bytes> + ?Sized>(
    progress: &mut Progress,
    resolver: &'bytes R,
    source: &'bytes [u8],
) -> Result<bool, CursorError> {
    skip_children_with_trust(progress, resolver, source, Trust::Unverified)
}

/// Skips the children of the last node in place, skipping state validation when `trust` is
/// [`Trust::Trusted`].
#[cfg(target_pointer_width = "32")]
fn skip_children_with_trust<'bytes, R: Resolver<'bytes> + ?Sized>(
    progress: &mut Progress,
    resolver: &'bytes R,
    source: &'bytes [u8],
    trust: Trust,
) -> Result<bool, CursorError> {
    if let Some(dynamic) = resolver.as_dyn() {
        return skip_dyn(progress, dynamic, source, trust);
    }
    CursorMut { resolver, source, progress }.skip(trust)
}

/// Skips the children of the last node in place, skipping state validation when `trust` is
/// [`Trust::Trusted`].
#[cfg(not(target_pointer_width = "32"))]
fn skip_children_with_trust<'bytes, R: Resolver<'bytes> + ?Sized>(
    progress: &mut Progress,
    resolver: &'bytes R,
    source: &'bytes [u8],
    trust: Trust,
) -> Result<bool, CursorError> {
    CursorMut { resolver, source, progress }.skip(trust)
}

/// Shared non-generic skip step over any [`Resolver`].
// reason: collapses 3 per-resolver `ValueCursor::skip` copies into 1 symbol on Cortex-M33.
#[inline(never)]
#[cfg(target_pointer_width = "32")]
fn skip_dyn<'bytes>(
    progress: &mut Progress,
    resolver: &dyn Resolver<'bytes>,
    source: &'bytes [u8],
    trust: Trust,
) -> Result<bool, CursorError> {
    if trust == Trust::Unverified {
        validate_state_dyn(progress, resolver, source, Check::Children)?;
    }
    if progress.can_skip() == 0 {
        return Ok(false);
    }
    skip_active_dyn(progress, resolver, source)
}

/// Completes a validated skip step when `progress.can_skip()` is non-zero.
// reason: separates the 1 active `pass_children` stack frame from `validate_state_dyn`.
#[inline(never)]
#[cfg(target_pointer_width = "32")]
fn skip_active_dyn<'bytes>(
    progress: &mut Progress,
    resolver: &dyn Resolver<'bytes>,
    source: &'bytes [u8],
) -> Result<bool, CursorError> {
    CursorMut { resolver, source, progress }.skip_validated()
}

/// Shortens the walk below `node` in place for repeated primitive or zero-sized elements.
pub(crate) fn skip_repeated<'bytes, R: Resolver<'bytes> + ?Sized>(
    progress: &mut Progress,
    resolver: &'bytes R,
    source: &'bytes [u8],
    node: &Node<'bytes>,
) -> Result<(), CursorError> {
    skip_repeated_with_trust(progress, resolver, source, node, Trust::Unverified)
}

/// Shortens the walk below `node` in place, skipping state validation when `trust` is
/// [`Trust::Trusted`].
#[cfg(target_pointer_width = "32")]
fn skip_repeated_with_trust<'bytes, R: Resolver<'bytes> + ?Sized>(
    progress: &mut Progress,
    resolver: &'bytes R,
    source: &'bytes [u8],
    node: &Node<'bytes>,
    trust: Trust,
) -> Result<(), CursorError> {
    if let Some(dynamic) = resolver.as_dyn() {
        return skip_repeated_children_dyn(progress, dynamic, source, node, trust);
    }
    CursorMut { resolver, source, progress }.skip_repeated_children(node, trust)
}

/// Shortens the walk below `node` in place, skipping state validation when `trust` is
/// [`Trust::Trusted`].
#[cfg(not(target_pointer_width = "32"))]
fn skip_repeated_with_trust<'bytes, R: Resolver<'bytes> + ?Sized>(
    progress: &mut Progress,
    resolver: &'bytes R,
    source: &'bytes [u8],
    node: &Node<'bytes>,
    trust: Trust,
) -> Result<(), CursorError> {
    CursorMut { resolver, source, progress }.skip_repeated_children(node, trust)
}

/// Shared non-generic repeated-children skip over any [`Resolver`].
// reason: collapses 3 per-resolver `skip_repeated_children` copies into 1 symbol on Cortex-M33.
#[inline(never)]
#[cfg(target_pointer_width = "32")]
fn skip_repeated_children_dyn<'bytes>(
    progress: &mut Progress,
    resolver: &dyn Resolver<'bytes>,
    source: &'bytes [u8],
    node: &Node<'bytes>,
    trust: Trust,
) -> Result<(), CursorError> {
    if trust == Trust::Unverified {
        validate_state_dyn(progress, resolver, source, Check::Children)?;
    }
    CursorMut { resolver, source, progress }.skip_repeated_children(node, Trust::Trusted)
}

/// Returns whether the value is complete.
#[cfg(target_pointer_width = "32")]
pub(crate) fn is_done<'bytes, R: Resolver<'bytes> + ?Sized>(
    progress: &Progress,
    resolver: &'bytes R,
    source: &'bytes [u8],
) -> Result<bool, CursorError> {
    if let Some(dynamic) = resolver.as_dyn() {
        return done_dyn(progress, dynamic, source);
    }
    CursorRef { resolver, source, progress }.done()
}

/// Returns whether the value is complete.
#[cfg(not(target_pointer_width = "32"))]
pub(crate) fn is_done<'bytes, R: Resolver<'bytes> + ?Sized>(
    progress: &Progress,
    resolver: &'bytes R,
    source: &'bytes [u8],
) -> Result<bool, CursorError> {
    CursorRef { resolver, source, progress }.done()
}

/// Shared non-generic completion check over any [`Resolver`].
// reason: collapses 3 per-resolver `ValueCursor::done` copies into 1 symbol on Cortex-M33.
#[inline(never)]
#[cfg(target_pointer_width = "32")]
fn done_dyn<'bytes>(
    progress: &Progress,
    resolver: &dyn Resolver<'bytes>,
    source: &'bytes [u8],
) -> Result<bool, CursorError> {
    CursorRef { resolver, source, progress }.done()
}

/// Shared non-generic state validation over any [`Resolver`].
// reason: collapses 3 per-resolver `validate_state` copies (1,466 bytes total) into 1 symbol.
#[inline(never)]
#[cfg(target_pointer_width = "32")]
fn validate_state_dyn<'bytes>(
    progress: &Progress,
    resolver: &dyn Resolver<'bytes>,
    source: &'bytes [u8],
    check: Check,
) -> Result<(), CursorError> {
    CursorRef { resolver, source, progress }.validate_state(check)
}

/// Restores `progress` to `checkpoint` on a failed dynamic step without duplicating `restore`
/// into `next_node_into_dyn` and `next_node_dyn`.
// reason: keeps 1 error-path checkpoint restore shared out of line across 2 callers on Cortex-M33.
#[inline(never)]
#[cfg(target_pointer_width = "32")]
fn restore_dyn<'bytes>(
    progress: &mut Progress,
    resolver: &dyn Resolver<'bytes>,
    source: &'bytes [u8],
    checkpoint: &Checkpoint,
) {
    CursorMut { resolver, source, progress }.restore(checkpoint);
}

/// Shared non-generic decode step over any [`Resolver`].
// reason: collapses 3 per-resolver `ValueCursor::decode` copies into 1 symbol on Cortex-M33.
#[inline(never)]
#[cfg(target_pointer_width = "32")]
fn decode_step_dyn<'bytes>(
    progress: &mut Progress,
    resolver: &dyn Resolver<'bytes>,
    source: &'bytes [u8],
    checkpoint: Option<&mut Checkpoint>,
) -> Result<Option<Node<'bytes>>, CursorError> {
    CursorMut { resolver, source, progress }.decode(checkpoint)
}

/// Returns whether the value is complete, after the state was checked.
fn done_validated(progress: &Progress, source: &[u8]) -> Result<bool, CursorError> {
    if progress.started() == 0 {
        return Ok(false);
    }
    let open = progress.open().unwrap_or(&[]);
    if open.iter().any(|frame| frame.remaining != 0) {
        return Ok(false);
    }
    if progress.position() != source.len() {
        return Err(CursorError::Malformed);
    }
    Ok(true)
}

/// Borrowed read-only view of a value cursor over caller-owned [`Progress`].
struct CursorRef<'resolver, 'bytes, 'progress, R: ?Sized> {
    /// The registry.
    resolver: &'resolver R,
    /// The encoded value.
    source: &'bytes [u8],
    /// The progress, read in place.
    progress: &'progress Progress,
}

/// Borrowed mutable view of a value cursor over caller-owned [`Progress`].
struct CursorMut<'resolver, 'bytes, 'progress, R: ?Sized> {
    /// The registry.
    resolver: &'resolver R,
    /// The encoded value.
    source: &'bytes [u8],
    /// The progress, updated in place.
    progress: &'progress mut Progress,
}

impl<'bytes, R: Resolver<'bytes> + ?Sized> CursorRef<'_, 'bytes, '_, R> {
    /// Returns whether the value is complete.
    fn done(&self) -> Result<bool, CursorError> {
        self.validate_state(Check::Frames)?;
        done_validated(self.progress, self.source)
    }

    /// Checks the state before a step.
    fn validate_state(&self, check: Check) -> Result<(), CursorError> {
        let progress = self.progress;
        let in_bounds = progress.position() <= self.source.len();
        let flags = progress.started() <= 1 && progress.can_skip() <= 1;
        if !in_bounds || !flags {
            return Err(CursorError::InvalidCursor);
        }
        let untouched =
            progress.position() == 0 && progress.frame_count() == 0 && progress.can_skip() == 0;
        if progress.started() == 0 && !untouched {
            return Err(CursorError::InvalidCursor);
        }
        let Some(open) = progress.open() else { return Err(CursorError::InvalidCursor) };
        let base = if check == Check::Children && !open.is_empty() {
            self.resolver.cursor_base()
        } else {
            &[]
        };
        let mut level: usize = 0;
        for &frame in open {
            let kind = progress.kind(level)?;
            frame.validate(kind)?;
            if check == Check::Children {
                let _: Frame = self.validate_children(frame, kind, base)?;
            }
            level = level.saturating_add(1);
        }
        if progress.can_skip() != 0 && open.last().is_none_or(|top| top.remaining == 0) {
            return Err(CursorError::InvalidCursor);
        }
        Ok(())
    }

    /// Checks that a frame's children lie in the registry, and returns the frame.
    fn validate_children(
        &self,
        frame: Frame,
        kind: ChildKind,
        base: &[u8],
    ) -> Result<Frame, CursorError> {
        let located = match kind {
            ChildKind::WireFields
            | ChildKind::ProofFields
            | ChildKind::WireTypeIds
            | ChildKind::ProofTypeIds => frame.bytes(base).is_some(),
            ChildKind::IndexedFields | ChildKind::IndexedTypeIds => self.indexed_located(frame),
            ChildKind::Repeated => true,
        };
        if !located {
            return Err(CursorError::InvalidCursor);
        }
        Ok(frame)
    }

    /// Returns whether the indexed children `frame` has left lie in the registry.
    fn indexed_located(&self, frame: Frame) -> bool {
        let children = IndexedChildren {
            start: cast::widen_u32_to_usize(frame.child_offset),
            count: frame.remaining,
        };
        self.resolver.cursor_children(children).is_ok()
    }
}

impl<'resolver, 'bytes, R: Resolver<'bytes> + ?Sized> CursorMut<'resolver, 'bytes, '_, R> {
    /// Returns a read-only view of this cursor.
    const fn as_ref(&self) -> CursorRef<'resolver, 'bytes, '_, R> {
        CursorRef { resolver: self.resolver, source: self.source, progress: self.progress }
    }

    /// Returns the next node, or `None` once the value is complete.
    fn next_node(&mut self, trust: Trust) -> Result<Option<Node<'bytes>>, CursorError> {
        if trust == Trust::Unverified {
            self.as_ref().validate_state(Check::Children)?;
        }
        let mut checkpoint = Checkpoint { mark: self.progress.mark(), frame: None };
        self.progress.allow_skip(0);
        let node = match self.decode(Some(&mut checkpoint)) {
            Ok(node) => node,
            Err(failure) => {
                self.restore(&checkpoint);
                return Err(failure);
            }
        };
        let opened = self.progress.frame_count();
        let previous = checkpoint.mark.frame_count();
        if opened < previous {
            self.progress.clear(opened, previous);
        }
        Ok(node)
    }

    /// Skips the children of the last node and returns whether it had any.
    fn skip(&mut self, trust: Trust) -> Result<bool, CursorError> {
        if trust == Trust::Unverified {
            self.as_ref().validate_state(Check::Children)?;
        }
        if self.progress.can_skip() == 0 {
            return Ok(false);
        }
        self.skip_validated()
    }

    /// Skips the children of the last node after state validation confirmed `can_skip != 0`.
    fn skip_validated(&mut self) -> Result<bool, CursorError> {
        let top = self.progress.frame_count().checked_sub(1).ok_or(CursorError::InvalidCursor)?;
        let saved = self.progress.frame(usize::from(top)).ok_or(CursorError::InvalidCursor)?;
        if saved.remaining != 0 {
            let end = self.pass_children(saved, top)?;
            self.progress.advance_to(end)?;
        }
        self.progress.allow_skip(0);
        self.progress.keep_frames(top);
        self.progress.clear(top, top.saturating_add(1));
        Ok(true)
    }

    /// Shortens the walk below `node` for repeated primitive or zero-sized elements.
    fn skip_repeated_children(
        &mut self,
        node: &Node<'bytes>,
        trust: Trust,
    ) -> Result<(), CursorError> {
        if trust == Trust::Unverified {
            self.as_ref().validate_state(Check::Children)?;
        }
        if node.child_count < MIN_REPEATED_CHILDREN
            || !matches!(node.value, Shape::Sequence | Shape::Array)
        {
            return Ok(());
        }
        if self.progress.can_skip() == 0 {
            return Ok(());
        }
        let top = self.progress.frame_count().checked_sub(1).ok_or(CursorError::InvalidCursor)?;
        let index = usize::from(top);
        let mut frame = self.progress.frame(index).ok_or(CursorError::InvalidCursor)?;
        if self.progress.kind(index)? != ChildKind::Repeated {
            return Err(CursorError::InvalidCursor);
        }
        let child = TypeId::new(frame.child_offset);
        if matches!(
            self.resolver.cursor_definition(child).map_err(failure::looked_up)?,
            CursorDefinition::Primitive(_) | CursorDefinition::Standard(TypeDef::Primitive(_))
        ) {
            let _: bool = self.skip_validated()?;
            return Ok(());
        }
        let child_depth = descended(frame_depth(top)?)?;
        if self.resolver.zero_sized(child, child_depth).map_err(failure::sized)? {
            frame.remaining = 1;
            self.progress.store_frame(index, frame);
        }
        Ok(())
    }

    /// Measures the end of the children left in `frame`, at level `top`.
    fn pass_children(&self, mut frame: Frame, top: u8) -> Result<usize, CursorError> {
        let kind = self.progress.kind(usize::from(top))?;
        let child_depth = descended(frame_depth(top)?)?;
        let mut position = self.progress.position();
        if kind == ChildKind::Repeated && frame.remaining != 0 {
            let child = TypeId::new(frame.child_offset);
            if let CursorDefinition::Primitive(primitive)
            | CursorDefinition::Standard(TypeDef::Primitive(primitive)) =
                self.resolver.cursor_definition(child).map_err(failure::looked_up)?
            {
                let rest = self.source.get(position..).ok_or(CursorError::InvalidCursor)?;
                if let Some(after) = walk::skip_fixed_primitives(
                    primitive,
                    cast::widen_u32_to_usize(frame.remaining),
                    rest,
                )
                .map_err(failure::walked)?
                {
                    let next = wire::consumed(self.source, after);
                    let bounded =
                        u32::try_from(next).map_err(|_overflow| CursorError::Malformed)?;
                    return Ok(cast::widen_u32_to_usize(bounded));
                }
            }
        }
        // Bound: each pass consumes one child from `frame` until `frame.remaining` reaches 0.
        while frame.remaining != 0 {
            let child = self.child_at(&mut frame, kind)?;
            let rest = self.source.get(position..).ok_or(CursorError::InvalidCursor)?;
            let size = walk::encoded_len_inner(self.resolver, child.ty, rest, child_depth)
                .map_err(failure::walked)?;
            if size == 0 && kind == ChildKind::Repeated {
                frame.remaining = 0;
            }
            let next = position.checked_add(size).ok_or(CursorError::Malformed)?;
            let bounded = u32::try_from(next).map_err(|_overflow| CursorError::Malformed)?;
            position = cast::widen_u32_to_usize(bounded);
        }
        Ok(position)
    }

    /// Reads the next node, opening and closing frames on the way.
    fn decode(
        &mut self,
        mut checkpoint: Option<&mut Checkpoint>,
    ) -> Result<Option<Node<'bytes>>, CursorError> {
        let mut pending = if self.progress.started() == 0 {
            Some(Pending {
                type_id: self.progress.root_type_id(),
                metadata_depth: Depth::ROOT,
                value_depth: 0,
                field_name: None,
                type_name: None,
            })
        } else {
            None
        };
        self.progress.start();
        // Bound: each pass either reports a node or closes one bounded open frame.
        loop {
            if let Some(next) = pending {
                return self.visit(&next).map(Some);
            }
            let Some(top) = self.progress.frame_count().checked_sub(1) else {
                return self.finished();
            };
            let Some(saved) = self.progress.frame(usize::from(top)) else {
                return Err(CursorError::InvalidCursor);
            };
            if saved.remaining == 0 {
                self.progress.keep_frames(top);
                continue;
            }
            if let Some(capture) = checkpoint.as_deref_mut()
                && capture.frame.is_none()
            {
                capture.frame = Some((usize::from(top), saved));
            }
            let mut frame = saved;
            let child = self.child_at(&mut frame, self.progress.kind(usize::from(top))?)?;
            self.progress.store_frame(usize::from(top), frame);
            pending = Some(Pending {
                type_id: child.ty,
                metadata_depth: descended(frame_depth(top)?)?,
                value_depth: self.progress.frame_count(),
                field_name: child.name,
                type_name: child.type_name,
            });
        }
    }

    /// Returns the end of the value once no frame is open: complete when every byte was read.
    const fn finished(&self) -> Result<Option<Node<'bytes>>, CursorError> {
        if self.progress.position() != self.source.len() {
            return Err(CursorError::Malformed);
        }
        Ok(None)
    }

    /// Reads the value `pending` names and opens its children.
    fn visit(&mut self, pending: &Pending<'bytes>) -> Result<Node<'bytes>, CursorError> {
        let start = self.progress.position();
        let definition =
            self.resolver.cursor_definition(pending.type_id).map_err(failure::looked_up)?;
        let opened = match definition {
            CursorDefinition::Primitive(primitive) => {
                Opened::leaf(&Shape::Primitive(self.primitive(primitive)?))
            }
            CursorDefinition::IndexedComposite(children) => {
                self.branch(&Shape::Composite, &Children::IndexedFields(children))?
            }
            CursorDefinition::IndexedTuple(children) => {
                self.branch(&Shape::Tuple, &Children::IndexedTypeIds(children))?
            }
            CursorDefinition::Standard(standard) => self.open(&standard, pending.metadata_depth)?,
        };
        self.progress.allow_skip(opened.child_count);
        let encoded =
            self.source.get(start..self.progress.position()).ok_or(CursorError::Malformed)?;
        Ok(Node {
            type_id: pending.type_id,
            depth: pending.value_depth,
            field_name: pending.field_name,
            type_name: pending.type_name,
            variant_name: opened.variant_name,
            child_count: opened.child_count,
            encoded,
            value: opened.value,
        })
    }

    /// Reads a value of `standard` and opens its children.
    fn open(
        &mut self,
        standard: &TypeDef<'bytes>,
        depth: Depth,
    ) -> Result<Opened<'bytes>, CursorError> {
        let opened = match *standard {
            TypeDef::Primitive(primitive) => {
                Opened::leaf(&Shape::Primitive(self.primitive(primitive)?))
            }
            TypeDef::Compact(inner) => Opened::leaf(&Shape::Compact(self.compact(inner, depth)?)),
            TypeDef::BitSequence(bits) => {
                Opened::leaf(&Shape::BitSequence(self.bit_sequence(bits)?))
            }
            TypeDef::Composite(fields) => {
                self.branch(&Shape::Composite, &Children::Fields(fields))?
            }
            TypeDef::Variant(variants) => {
                if variants.is_empty() {
                    return Err(CursorError::Malformed);
                }
                let index = self.byte()?;
                let Some(selected) = variants.by_index(index).map_err(failure::viewed)? else {
                    return Err(failure::absent_variant(&variants));
                };
                let mut opened =
                    self.branch(&Shape::Variant(index), &Children::Fields(selected.fields))?;
                opened.variant_name = Some(selected.name);
                opened
            }
            TypeDef::Sequence(element) => {
                let count = self.length()?;
                self.branch(&Shape::Sequence, &Children::Repeated { ty: element, count })?
            }
            TypeDef::Array { len, ty } => {
                let count = cast::widen_u32_to_usize(len);
                self.branch(&Shape::Array, &Children::Repeated { ty, count })?
            }
            TypeDef::Tuple(items) => self.branch(&Shape::Tuple, &Children::TypeIds(items))?,
        };
        Ok(opened)
    }

    /// Opens a frame for the children of `value`, unless there are none.
    fn branch(
        &mut self,
        value: &Kind<'bytes>,
        children: &Children<'bytes>,
    ) -> Result<Opened<'bytes>, CursorError> {
        let child_count = children.count();
        let opened = Opened { value: *value, child_count, variant_name: None };
        if child_count == 0 {
            return Ok(opened);
        }
        let index = usize::from(self.progress.frame_count());
        if index >= progress::FRAMES {
            return Err(CursorError::NestingTooDeep);
        }
        let base = self.resolver.cursor_base();
        let (kind, frame) = match *children {
            Children::Fields(fields) => (
                form_kind(fields.context(), frame::WIRE_FIELDS, frame::PROOF_FIELDS),
                Frame::try_new(
                    wire::offset_in(base, fields.bytes()).map_err(failure::viewed)?,
                    fields.bytes().len(),
                )?,
            ),
            Children::TypeIds(items) => (
                form_kind(items.context(), frame::WIRE_TYPE_IDS, frame::PROOF_TYPE_IDS),
                Frame::try_new(
                    wire::offset_in(base, items.bytes()).map_err(failure::viewed)?,
                    items.bytes().len(),
                )?,
            ),
            Children::Repeated { ty, count } => {
                (frame::REPEATED, Frame::try_new(ty.index(), count)?)
            }
            Children::IndexedFields(run) => {
                (frame::INDEXED_FIELDS, Frame::try_new(run.start, child_count)?)
            }
            Children::IndexedTypeIds(run) => {
                (frame::INDEXED_TYPE_IDS, Frame::try_new(run.start, child_count)?)
            }
        };
        self.progress.store_frame(index, frame);
        self.progress.store_kind(index, kind);
        self.progress.keep_frames(self.progress.frame_count().saturating_add(1));
        Ok(opened)
    }

    /// Takes the next child of `frame`.
    fn child_at(&self, frame: &mut Frame, kind: ChildKind) -> Result<Field<'bytes>, CursorError> {
        let child = match kind {
            ChildKind::WireFields => {
                let bytes =
                    frame.bytes(self.resolver.cursor_base()).ok_or(CursorError::Malformed)?;
                let (found, rest) =
                    field::decode_cursor(bytes, self.type_count()?).map_err(failure::viewed)?;
                frame.advance(rest.len())?;
                found
            }
            ChildKind::ProofFields => {
                let bytes =
                    frame.bytes(self.resolver.cursor_base()).ok_or(CursorError::Malformed)?;
                let (found, rest) = field::decode_proof_unchecked(bytes, self.synthetic_start()?)
                    .map_err(failure::viewed)?;
                frame.advance(rest.len())?;
                found
            }
            ChildKind::WireTypeIds => {
                let bytes =
                    frame.bytes(self.resolver.cursor_base()).ok_or(CursorError::Malformed)?;
                let (ty, rest) =
                    wire::type_id(bytes, self.type_count()?).map_err(failure::viewed)?;
                frame.advance(rest.len())?;
                unnamed(ty)
            }
            ChildKind::ProofTypeIds => {
                let bytes =
                    frame.bytes(self.resolver.cursor_base()).ok_or(CursorError::Malformed)?;
                let (ty, rest) =
                    reference::type_id(bytes, self.synthetic_start()?).map_err(failure::viewed)?;
                frame.advance(rest.len())?;
                unnamed(ty)
            }
            ChildKind::IndexedFields | ChildKind::IndexedTypeIds => {
                let found = self
                    .resolver
                    .cursor_child(cast::widen_u32_to_usize(frame.child_offset))
                    .map_err(failure::children)?;
                frame.child_offset =
                    frame.child_offset.checked_add(1).ok_or(CursorError::Malformed)?;
                frame.remaining = frame.remaining.saturating_sub(1);
                if kind == ChildKind::IndexedFields { found } else { unnamed(found.ty) }
            }
            ChildKind::Repeated => {
                frame.remaining = frame.remaining.saturating_sub(1);
                unnamed(TypeId::new(frame.child_offset))
            }
        };
        Ok(child)
    }

    /// Returns the registry's type count, which wire children need.
    fn type_count(&self) -> Result<u32, CursorError> {
        self.resolver.type_bound().ok_or(CursorError::InvalidCursor)
    }

    /// Returns the first synthetic type id of a proof, which proof children need.
    fn synthetic_start(&self) -> Result<u32, CursorError> {
        self.resolver.synthetic_start().ok_or(CursorError::InvalidCursor)
    }

    /// Returns the bytes not yet visited.
    fn rest(&self) -> Result<&'bytes [u8], CursorError> {
        self.source.get(self.progress.position()..).ok_or(CursorError::InvalidCursor)
    }

    /// Moves the position past the bytes `rest` no longer holds.
    fn consume(&mut self, rest: &[u8]) -> Result<(), CursorError> {
        self.progress.advance_to(wire::consumed(self.source, rest))
    }

    /// Reads a primitive.
    fn primitive(&mut self, primitive: Primitive) -> Result<Scalar<'bytes>, CursorError> {
        let (scalar, rest) =
            value::decode_primitive(primitive, self.rest()?).map_err(failure::walked)?;
        self.consume(rest)?;
        Ok(scalar)
    }

    /// Reads a compact of the type `inner` wraps.
    fn compact(&mut self, inner: TypeId, depth: Depth) -> Result<Compact, CursorError> {
        let (compact, rest) =
            value::decode_compact_inner(self.resolver, inner, self.rest()?, depth)
                .map_err(failure::walked)?;
        self.consume(rest)?;
        Ok(compact)
    }

    /// Reads a bit sequence.
    fn bit_sequence(
        &mut self,
        definition: BitSequenceDef,
    ) -> Result<BitSequence<'bytes>, CursorError> {
        let (bits, rest) =
            value::decode_bit_sequence_inner(self.resolver, definition, self.rest()?)
                .map_err(failure::walked)?;
        self.consume(rest)?;
        Ok(bits)
    }

    /// Reads a variant index.
    fn byte(&mut self) -> Result<u8, CursorError> {
        let (byte, rest) = wire::byte(self.rest()?).map_err(failure::viewed)?;
        self.consume(rest)?;
        Ok(byte)
    }

    /// Reads a sequence length.
    fn length(&mut self) -> Result<usize, CursorError> {
        let (len, rest) = wire::length(self.rest()?).map_err(failure::viewed)?;
        self.consume(rest)?;
        Ok(cast::widen_u32_to_usize(len))
    }

    /// Restores the state a failed step changed.
    fn restore(&mut self, checkpoint: &Checkpoint) {
        self.progress.rewind(checkpoint.mark);
        if let Some((index, frame)) = checkpoint.frame {
            self.progress.store_frame(index, frame);
        }
    }
}

/// Returns the metadata budget of the value at frame level `index`.
fn frame_depth(level: u8) -> Result<Depth, CursorError> {
    Depth::try_from_level(level).map_err(failure::too_deep)
}

/// Returns the budget one level below `depth`.
fn descended(depth: Depth) -> Result<Depth, CursorError> {
    depth.descend().map_err(failure::too_deep)
}

/// Returns the frame kind of children named in `form`: `wire` in a registry, `proof` in a proof.
const fn form_kind(form: TypeForm, wire: u8, proof: u8) -> u8 {
    match form {
        TypeForm::Registry(_) => wire,
        TypeForm::Proof(_) => proof,
    }
}

/// Returns a child without names.
const fn unnamed(ty: TypeId) -> Field<'static> {
    Field { name: None, ty, type_name: None }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proof::record::ProofVariants;
    use crate::registry::TypeIds;
    use crate::registry::field::Fields;
    use crate::registry::sequence::Counted;
    use crate::registry::variant::{Variant, Variants};
    use crate::value::tests::Table;

    /// Requires the next step of `cursor` to fail with `error` and leave it as it was.
    fn rejects<'bytes>(cursor: &mut ValueCursor<'bytes, Table<'bytes>>, error: CursorError) {
        let before = *cursor;
        assert_eq!(cursor.next_node(), Err(error));
        assert_eq!(*cursor, before);
    }

    #[test]
    fn cursor_restores_completed_nested_frames_after_trailing_bytes() {
        let definitions = [
            TypeDef::Array { len: 1, ty: TypeId::new(1) },
            TypeDef::Array { len: 1, ty: TypeId::new(2) },
            TypeDef::Primitive(Primitive::U8),
        ];
        let table = Table::new(&definitions);
        let mut cursor = ValueCursor::new(&table, TypeId::new(0), &[1, 2]);
        let mut invalid_progress = *cursor.progress();
        invalid_progress.keep_frames(1);
        invalid_progress.store_frame(0, Frame { child_offset: 1, remaining: 1 });
        invalid_progress.store_kind(0, frame::REPEATED);
        let mut invalid_frame = ValueCursor::resume(&table, &[1, 2], &invalid_progress);
        rejects(&mut invalid_frame, CursorError::InvalidCursor);
        for _ in 0_u8..3 {
            assert!(cursor.next_node().unwrap().is_some());
        }
        rejects(&mut cursor, CursorError::Malformed);
    }

    #[test]
    fn cursor_restores_an_advanced_parent_after_a_child_failure() {
        let definitions =
            [TypeDef::Array { len: 2, ty: TypeId::new(1) }, TypeDef::Primitive(Primitive::U8)];
        let table = Table::new(&definitions);
        let mut cursor = ValueCursor::new(&table, TypeId::new(0), &[42]);
        assert_eq!(cursor.next_node().unwrap().unwrap().value, Shape::Array);
        assert_eq!(cursor.next_node().unwrap().unwrap().value, Shape::Primitive(Scalar::U8(42)));
        let mut forged_progress = *cursor.progress();
        forged_progress.store_kind(0, 7);
        let mut forged = ValueCursor::resume(&table, &[42], &forged_progress);
        rejects(&mut forged, CursorError::InvalidCursor);
        rejects(&mut cursor, CursorError::Malformed);
    }

    #[test]
    fn skip_restores_progress_after_a_valid_child_prefix() {
        let definitions = [TypeDef::Sequence(TypeId::new(1)), TypeDef::Primitive(Primitive::Bool)];
        let table = Table::new(&definitions);
        // A two-element sequence with a valid first bool and an invalid second one.
        let mut cursor = ValueCursor::new(&table, TypeId::new(0), &[8, 1, 2]);
        assert_eq!(cursor.next_node().unwrap().unwrap().child_count, 2);
        cursor.progress.store_frame(1, Frame { child_offset: 3, remaining: 4 });
        cursor.progress.store_kind(1, frame::REPEATED);
        let before = *cursor.progress();

        assert_eq!(cursor.skip(), Err(CursorError::Malformed));
        assert_eq!(cursor.progress(), &before);
    }

    #[test]
    fn cursor_uses_the_resolver_type_count_for_wire_field_references() {
        for id in [1_u8, 2] {
            let base = [0, id * 4, 0, 0];
            let definitions = [
                TypeDef::Composite(Fields::from_parts(1, &base, TypeForm::Registry(3))),
                TypeDef::Primitive(Primitive::U8),
            ];
            let table =
                Table { definitions: &definitions, base: &base, count: Some(2), path: None };
            let mut cursor = ValueCursor::new(&table, TypeId::new(0), &[42]);
            assert!(cursor.next_node().unwrap().is_some());
            if id == 1 {
                let node = cursor.next_node().unwrap().unwrap();
                assert_eq!(node.type_id, TypeId::new(1));
                assert_eq!(node.value, Shape::Primitive(Scalar::U8(42)));
                assert_eq!(cursor.next_node(), Ok(None));
            } else {
                rejects(&mut cursor, CursorError::Malformed);
            }
        }
        let base = [0, 4, 0, 0];
        let definitions = [
            TypeDef::Composite(Fields::from_parts(1, &base[..3], TypeForm::Registry(3))),
            TypeDef::Primitive(Primitive::U8),
        ];
        let table = Table { definitions: &definitions, base: &base, count: Some(2), path: None };
        let mut cursor = ValueCursor::new(&table, TypeId::new(0), &[42]);
        assert!(cursor.next_node().unwrap().is_some());
        rejects(&mut cursor, CursorError::Malformed);
    }

    #[test]
    fn skip_repeated_children_validates_state_and_requires_can_skip() {
        let definitions = [
            TypeDef::Array { len: 5, ty: TypeId::new(1) },
            TypeDef::Tuple(TypeIds::from_parts(0, &[], TypeForm::Registry(2))),
        ];
        let table = Table::new(&definitions);
        let mut cursor = ValueCursor::new(&table, TypeId::new(0), &[]);
        let array_node = cursor.next_node().unwrap().unwrap();
        assert_eq!(array_node.child_count, 5);

        // Once stepped into a child, `can_skip` is 0 and `skip_repeated_children` must not
        // overwrite `frame.remaining` to 1.
        let mut stepped = cursor;
        assert!(stepped.next_node().unwrap().is_some());
        let before = *stepped.progress();
        assert_eq!(stepped.skip_repeated_children(&array_node), Ok(()));
        assert_eq!(stepped.progress(), &before);

        // Forged cursor state (3-bit kind 7 is unassigned) must fail validation before mutating
        // `frame.remaining`.
        let mut forged_progress = *cursor.progress();
        forged_progress.store_kind(0, 7);
        let mut forged = ValueCursor::resume(&table, &[], &forged_progress);
        assert_eq!(forged.skip_repeated_children(&array_node), Err(CursorError::InvalidCursor));
        assert_eq!(forged.progress(), &forged_progress);

        // Forged cursor state with a non-repeated node must still fail validation and must not
        // promote the cursor to Trusted for subsequent `done()` / `next_node()` calls.
        let leaf_node = Node {
            type_id: TypeId::new(1),
            depth: 0,
            field_name: None,
            type_name: None,
            variant_name: None,
            child_count: 0,
            encoded: &[],
            value: Shape::Primitive(Scalar::U8(0)),
        };
        assert_eq!(forged.skip_repeated_children(&leaf_node), Err(CursorError::InvalidCursor));
        assert_eq!(forged.done(), Err(CursorError::InvalidCursor));
        assert_eq!(forged.next_node(), Err(CursorError::InvalidCursor));
        assert_eq!(forged.progress(), &forged_progress);
    }

    #[test]
    fn empty_variant_returns_malformed_for_wire_and_proof_variants() {
        let wire_defs =
            [TypeDef::Variant(Variants::Wire(Counted::<Variant<'_>>::from_parts(0, &[], 1)))];
        let wire_table = Table::new(&wire_defs);
        let mut wire_cursor = ValueCursor::new(&wire_table, TypeId::new(0), &[0]);
        rejects(&mut wire_cursor, CursorError::Malformed);

        let proof_defs =
            [TypeDef::Variant(Variants::Proof(ProofVariants::try_new(&[], &[], 1).unwrap()))];
        let proof_table = Table::new(&proof_defs);
        let mut proof_cursor = ValueCursor::new(&proof_table, TypeId::new(0), &[0]);
        rejects(&mut proof_cursor, CursorError::Malformed);
    }
}
