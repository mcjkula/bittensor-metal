//! The first pass over metadata: one decode that counts every workspace table and runs the checks
//! that need no workspace.
//!
//! The counts size the workspace before the second pass writes it, so a caller learns the size
//! from the metadata alone.

use core::error::Error;
use core::fmt;

use crate::cast;
use crate::decode::api::{self, CustomValueMetadata, RuntimeApiMethod};
use crate::decode::header::{self, HeaderError, Version};
use crate::decode::pallet::{self, Constant, StorageEntry, ViewFunction};
use crate::decode::{self, DecodeError, Scope, extrinsic, table};
use crate::registry::sequence::{Counted, Element as _};
use crate::registry::{TypeDef, TypeId, field, portable, variant, wire};

/// Bytes of the zero-row counters on the stack when the caller's work buffer is shorter.
const LOCAL_COUNTERS: usize = 256;

/// Zero-row states one counter byte holds.
const STATES_PER_BYTE: usize = 4;

/// Bits of one zero-row state.
const STATE_BITS: u32 = 2;

/// The bits of one zero-row state at the bottom of a byte.
const STATE_MASK: u8 = 0b11;

/// Bits of [`ReferenceCount::None`].
const NONE_BITS: u8 = 0;

/// Bits of [`ReferenceCount::One`].
const ONE_BITS: u8 = 1;

/// Bits of [`ReferenceCount::Joined`].
const JOINED_BITS: u8 = 2;

/// Bits of [`ReferenceCount::NonCandidate`].
const NON_CANDIDATE_BITS: u8 = 3;

/// Bits of a byte, for the per-type bit sets of a zero row.
const BITS_PER_BYTE: usize = 8;

/// Bit sets of a zero row: one per row state.
const ROW_BIT_SETS: usize = 2;

/// Workspace words one name of the name scratch takes.
const NAME_WORDS: usize = 3;

/// Maximum number of registry types accepted by the census pass.
pub(crate) const MAX_TYPE_COUNT: u32 = 2 * 1024 * 1024;

/// Maximum workspace size in bytes accepted for decoded metadata tables.
pub(crate) const MAX_WORKSPACE_BYTES: usize = 64 * 1024 * 1024;

/// Maximum number of extra registry passes `count_zero_rows` performs to bound worst-case work.
const MAX_ZERO_ROW_PASSES: usize = 64;

/// The sizes of every workspace table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkspaceCounts {
    /// Types of the registry.
    pub type_count: usize,
    /// Fields of every composite and items of every tuple.
    pub type_children: usize,
    /// Types that two or more parents may reach as an all-zero-size value.
    pub zero_rows: usize,
    /// Variants of every enum.
    pub variants: usize,
    /// Fields of every variant.
    pub variant_children: usize,
    /// Pallets.
    pub pallets: usize,
    /// Storage entries of every pallet.
    pub storage: usize,
    /// Transaction extensions.
    pub extensions: usize,
    /// Most names one scope checks for uniqueness.
    pub names: usize,
}

/// The first pass's result: the metadata version, the bytes after the header and the counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Census<'bytes> {
    /// The metadata version.
    pub version: Version,
    /// The bytes after the header.
    pub registry: &'bytes [u8],
    /// The counts of every workspace table.
    pub counts: WorkspaceCounts,
}

/// Reasons the first pass rejects metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SizeError {
    /// The opening bytes are not a supported metadata header.
    InvalidHeader(HeaderError),
    /// The bytes after the header are not the metadata they claim to be.
    MalformedMetadata(DecodeError),
}

impl From<HeaderError> for SizeError {
    fn from(source: HeaderError) -> Self {
        Self::InvalidHeader(source)
    }
}

impl From<DecodeError> for SizeError {
    fn from(source: DecodeError) -> Self {
        Self::MalformedMetadata(source)
    }
}

impl fmt::Display for SizeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidHeader(_) => "metadata header is invalid",
            Self::MalformedMetadata(_) => "metadata body is malformed",
        })
    }
}

impl Error for SizeError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidHeader(source) => Some(source),
            Self::MalformedMetadata(source) => Some(source),
        }
    }
}

/// How many parents reach a type, for the zero-row count: none, one, two or more, or a type that
/// never has a zero-size encoding of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ReferenceCount {
    /// No parent yet.
    None,
    /// One parent.
    One,
    /// Two or more parents, or an empty array.
    Joined,
    /// Not a composite, tuple or array.
    NonCandidate,
}

impl ReferenceCount {
    /// Reads the two bits of a slot.
    const fn from_bits(bits: u8) -> Self {
        match bits & STATE_MASK {
            NONE_BITS => Self::None,
            ONE_BITS => Self::One,
            JOINED_BITS => Self::Joined,
            _ => Self::NonCandidate,
        }
    }

    /// Returns the two bits of a slot.
    const fn bits(self) -> u8 {
        match self {
            Self::None => NONE_BITS,
            Self::One => ONE_BITS,
            Self::Joined => JOINED_BITS,
            Self::NonCandidate => NON_CANDIDATE_BITS,
        }
    }
}

// laws: unverified -- derived Debug formats borrowed slices through a trait object
/// The zero-row states of one batch of types, two bits each.
#[derive(Debug)]
struct ZeroBatch<'work> {
    /// The states, four per byte.
    states: &'work mut [u8],
    /// The first type of the batch.
    start: usize,
    /// Types in the batch.
    len: usize,
    /// Types one batch holds at most.
    stride: usize,
    /// The first batch start with a candidate after this batch.
    next: usize,
}

impl<'work> ZeroBatch<'work> {
    /// The batch from type `start` that `counters` hold, with every state cleared.
    fn new(counters: &'work mut [u8], start: usize, type_count: usize) -> Self {
        let stride = counters.len().saturating_mul(STATES_PER_BYTE);
        let len = stride.min(type_count.saturating_sub(start));
        let state_bytes = len.div_ceil(STATES_PER_BYTE);
        let states = match counters.get_mut(..state_bytes) {
            Some(states) => states,
            None => &mut [],
        };
        states.fill(0);
        Self { states, start, len, stride, next: type_count }
    }

    /// Returns the state of `slot`.
    fn get(&self, slot: usize) -> ReferenceCount {
        let byte = self.states.get(slot / STATES_PER_BYTE).copied().unwrap_or(0);
        ReferenceCount::from_bits(byte.checked_shr(state_shift(slot)).unwrap_or(0))
    }

    /// Sets the state of `slot`.
    fn set(&mut self, slot: usize, state: ReferenceCount) {
        let shift = state_shift(slot);
        let Some(byte) = self.states.get_mut(slot / STATES_PER_BYTE) else { return };
        let cleared = *byte & !STATE_MASK.checked_shl(shift).unwrap_or(0);
        *byte = cleared | state.bits().checked_shl(shift).unwrap_or(0);
    }

    /// Returns the slot of type `index` when the batch holds it.
    fn slot(&self, index: usize) -> Option<usize> {
        let slot = index.checked_sub(self.start)?;
        if slot < self.len { Some(slot) } else { None }
    }

    /// Counts one more parent of `id`.
    fn add(&mut self, id: TypeId) {
        let Some(slot) = self.slot(id.index()) else { return };
        match self.get(slot) {
            ReferenceCount::None => self.set(slot, ReferenceCount::One),
            ReferenceCount::One => self.set(slot, ReferenceCount::Joined),
            ReferenceCount::Joined | ReferenceCount::NonCandidate => {}
        }
    }

    /// Records the state of type `id` with `type_def`, or the batch its candidacy starts.
    fn record_own(&mut self, id: usize, type_def: &TypeDef<'_>) {
        let candidate = matches!(
            type_def,
            TypeDef::Composite(_) | TypeDef::Tuple(_) | TypeDef::Array { len: _, ty: _ }
        );
        let empty_array = matches!(type_def, TypeDef::Array { len: 0, ty: _ });
        match self.slot(id) {
            Some(slot) => {
                if !candidate {
                    self.set(slot, ReferenceCount::NonCandidate);
                } else if empty_array {
                    self.set(slot, ReferenceCount::Joined);
                } else {
                    // A candidate with children keeps the parents counted so far.
                }
            }
            None => {
                if candidate && id >= self.start.saturating_add(self.len) {
                    let offset = id.checked_rem(self.stride).unwrap_or(0);
                    self.next = self.next.min(id.saturating_sub(offset));
                }
            }
        }
    }

    /// Records the type `id` with `type_def`: its own state and the parents it gives its children.
    fn record(&mut self, id: usize, type_def: &TypeDef<'_>) -> Result<(), DecodeError> {
        self.record_own(id, type_def);
        match *type_def {
            TypeDef::Composite(fields) => {
                for field in &fields {
                    self.add(field.map_err(decode::malformed)?.ty);
                }
            }
            TypeDef::Tuple(items) => {
                for item in &items {
                    self.add(item.map_err(decode::malformed)?);
                }
            }
            TypeDef::Array { len, ty } => {
                if len != 0 {
                    self.add(ty);
                }
            }
            TypeDef::Variant(_)
            | TypeDef::Sequence(_)
            | TypeDef::Primitive(_)
            | TypeDef::Compact(_)
            | TypeDef::BitSequence(_) => {}
        }
        Ok(())
    }

    /// Records `id` during a secondary zero-row pass without re-validating field UTF-8 already
    /// verified in pass 1.
    fn record_unchecked(&mut self, id: usize, type_def: &TypeDef<'_>) -> Result<(), DecodeError> {
        self.record_own(id, type_def);
        match *type_def {
            TypeDef::Composite(fields) => {
                let crate::registry::TypeForm::Registry(type_count) = fields.context() else {
                    return Err(DecodeError::Malformed);
                };
                let mut rest = fields.bytes();
                for _ in 0..fields.len() {
                    let (field, after) =
                        field::decode_unchecked(rest, type_count).map_err(decode::malformed)?;
                    self.add(field.ty);
                    rest = after;
                }
            }
            TypeDef::Tuple(items) => {
                for item in &items {
                    self.add(item.map_err(decode::malformed)?);
                }
            }
            TypeDef::Array { len, ty } => {
                if len != 0 {
                    self.add(ty);
                }
            }
            TypeDef::Variant(_)
            | TypeDef::Sequence(_)
            | TypeDef::Primitive(_)
            | TypeDef::Compact(_)
            | TypeDef::BitSequence(_) => {}
        }
        Ok(())
    }

    /// Returns the number of types of the batch with two or more parents.
    fn joins(&self) -> usize {
        let mut joins: usize = 0;
        for slot in 0..self.len {
            if self.get(slot) == ReferenceCount::Joined {
                joins = joins.saturating_add(1);
            }
        }
        joins
    }
}

/// Returns the shift of the two bits of `slot` within its byte.
fn state_shift(slot: usize) -> u32 {
    let position = u32::try_from(slot % STATES_PER_BYTE).unwrap_or(0);
    position.saturating_mul(STATE_BITS)
}

// laws: unverified -- splits byte slice via core::slice::split_at_checked
/// Counts every workspace table of `bytes` with one decode, running the checks that need no
/// workspace. `work` serves as zero-row counters when it holds at least 256 bytes.
pub fn count_workspace(bytes: &[u8], work: &mut [u8]) -> Result<WorkspaceCounts, SizeError> {
    Ok(count(bytes, work)?.counts)
}

/// Counts every workspace table of `bytes`, as [`count_workspace`] does, keeping the version and
/// the bytes after the header.
pub(crate) fn count<'bytes>(
    bytes: &'bytes [u8],
    work: &mut [u8],
) -> Result<Census<'bytes>, SizeError> {
    let (version, registry) = header::decode(bytes).map_err(SizeError::InvalidHeader)?;
    let counts =
        count_after_header(bytes, registry, version, work).map_err(SizeError::MalformedMetadata)?;
    Ok(Census { version, registry, counts })
}

/// Counts the tables of the metadata after its header.
fn count_after_header(
    bytes: &[u8],
    input: &[u8],
    version: Version,
    work: &mut [u8],
) -> Result<WorkspaceCounts, DecodeError> {
    if u32::try_from(bytes.len()).is_err() {
        return Err(DecodeError::Malformed);
    }
    let (type_count, mut rest) = wire::length(input).map_err(decode::malformed)?;
    if type_count > MAX_TYPE_COUNT || cast::widen_u32_to_usize(type_count) > rest.len() {
        return Err(DecodeError::Malformed);
    }
    let mut counts = WorkspaceCounts {
        type_count: cast::widen_u32_to_usize(type_count),
        type_children: 0,
        zero_rows: 0,
        variants: 0,
        variant_children: 0,
        pallets: 0,
        storage: 0,
        extensions: 0,
        names: 0,
    };
    let mut local = [0_u8; LOCAL_COUNTERS];
    let counters = zero_counters(&mut local, counts.type_count, work);
    let mut first = ZeroBatch::new(&mut *counters, 0, counts.type_count);
    let mut unknown_type = false;
    for _ in 0..type_count {
        let (header, after) = portable::decode_header(rest).map_err(decode::malformed)?;
        let (decoded, after) =
            portable::decode_portable_definition(after, type_count).map_err(decode::definition)?;
        rest = after;
        if header.type_id.get() >= type_count {
            unknown_type = true;
        } else if !unknown_type {
            first.record(header.type_id.index(), &decoded.type_def())?;
        } else {
            // Once a type id is unknown the metadata is rejected after the registry.
        }
        counts.names = counts.names.max(decoded.maximum_names());
        counts.variant_children = add(counts.variant_children, decoded.variant_fields())?;
        count_children(&mut counts, &decoded.type_def())?;
    }
    let (pallets, rest) = wire::length(rest).map_err(decode::malformed)?;
    counts.pallets = cast::widen_u32_to_usize(pallets);
    if unknown_type {
        return Err(DecodeError::Malformed);
    }
    let first_joins = first.joins();
    let next = first.next;
    counts.zero_rows = count_zero_rows(input, type_count, first_joins, next, counters)?;
    counts.names = counts.names.max(counts.pallets);
    let scope = Scope { version, type_count };
    count_after_registry(rest, scope, &mut counts)?;
    Ok(counts)
}

/// Counts the pallets, extensions, runtime APIs and custom values after the registry in one
/// strict UTF-8-validating pass.
fn count_after_registry(
    input: &[u8],
    scope: Scope,
    counts: &mut WorkspaceCounts,
) -> Result<(), DecodeError> {
    let mut rest = input;
    for _ in 0..counts.pallets {
        rest = count_pallet(rest, scope, counts)?;
    }
    let (extrinsic, rest) = extrinsic::decode(rest, scope.type_count, scope.version)?;
    counts.extensions = cast::widen_u32_to_usize(extrinsic.extensions.len());
    counts.names = counts.names.max(counts.extensions);
    let rest = match scope.version {
        Version::V15 => wire::type_id(rest, scope.type_count).map_err(decode::malformed)?.1,
        Version::V16 => rest,
    };
    let rest = count_runtime_apis(rest, scope, counts)?;
    let (_, rest) = api::decode_outer_enums(rest, scope.type_count)?;
    let (custom, _) = Counted::<CustomValueMetadata<'_>>::decode(rest, scope.type_count)?;
    counts.names = counts.names.max(cast::widen_u32_to_usize(custom.len()));
    Ok(())
}

/// Validates and counts one pallet in a single pass.
fn count_pallet<'input>(
    input: &'input [u8],
    scope: Scope,
    counts: &mut WorkspaceCounts,
) -> Result<&'input [u8], DecodeError> {
    let (_, rest) = wire::text(input).map_err(decode::malformed)?;
    let (has_storage, rest) = wire::boolean(rest).map_err(decode::malformed)?;
    let rest = if has_storage {
        let (_, after_prefix) = wire::text(rest).map_err(decode::malformed)?;
        let (entries, after_entries) = Counted::<StorageEntry<'_>>::decode(after_prefix, scope)?;
        let entry_count = cast::widen_u32_to_usize(entries.len());
        counts.storage = add(counts.storage, entry_count)?;
        counts.names = counts.names.max(entry_count);
        after_entries
    } else {
        rest
    };
    let (_, rest) = pallet::decode_optional_enum_type(rest, scope)?;
    let (_, rest) = pallet::decode_optional_enum_type(rest, scope)?;
    let (constants, rest) = Counted::<Constant<'_>>::decode(rest, scope)?;
    counts.names = counts.names.max(cast::widen_u32_to_usize(constants.len()));
    let (_, rest) = pallet::decode_optional_enum_type(rest, scope)?;
    let rest = match scope.version {
        Version::V15 => rest,
        Version::V16 => {
            let after_types = pallet::skip_associated_types(rest, scope.type_count)?;
            let (view_count, mut after_views) =
                wire::length(after_types).map_err(decode::malformed)?;
            counts.names = counts.names.max(cast::widen_u32_to_usize(view_count));
            for _ in 0..view_count {
                let (view, next) = ViewFunction::decode(after_views, scope.type_count)?;
                counts.names = counts.names.max(cast::widen_u32_to_usize(view.params.len()));
                after_views = next;
            }
            after_views
        }
    };
    let (_, rest) = wire::byte(rest).map_err(decode::malformed)?;
    let rest = wire::skip_strings(rest).map_err(decode::malformed)?;
    pallet::skip_item_deprecation(rest, scope.version)
}

/// Validates and counts runtime APIs, their methods and method parameters in a single pass.
fn count_runtime_apis<'input>(
    input: &'input [u8],
    scope: Scope,
    counts: &mut WorkspaceCounts,
) -> Result<&'input [u8], DecodeError> {
    let (api_count, mut rest) = wire::length(input).map_err(decode::malformed)?;
    counts.names = counts.names.max(cast::widen_u32_to_usize(api_count));
    for _ in 0..api_count {
        let (_, after_name) = wire::text(rest).map_err(decode::malformed)?;
        let (method_count, mut after_methods) =
            wire::length(after_name).map_err(decode::malformed)?;
        counts.names = counts.names.max(cast::widen_u32_to_usize(method_count));
        for _ in 0..method_count {
            let (method, next) = RuntimeApiMethod::decode(after_methods, scope)?;
            counts.names = counts.names.max(cast::widen_u32_to_usize(method.params.len()));
            after_methods = next;
        }
        rest = api::skip_api_tail(after_methods, scope)?;
    }
    Ok(rest)
}

/// Adds the children of a composite or tuple, and the variants of an enum, to `counts`.
fn count_children(counts: &mut WorkspaceCounts, type_def: &TypeDef<'_>) -> Result<(), DecodeError> {
    match *type_def {
        TypeDef::Variant(variants) => {
            counts.variants = add(counts.variants, cast::widen_u32_to_usize(variants.len()))?;
        }
        TypeDef::Composite(fields) => {
            counts.type_children =
                add(counts.type_children, cast::widen_u32_to_usize(fields.len()))?;
        }
        TypeDef::Tuple(items) => {
            counts.type_children =
                add(counts.type_children, cast::widen_u32_to_usize(items.len()))?;
        }
        TypeDef::Sequence(_)
        | TypeDef::Array { len: _, ty: _ }
        | TypeDef::Primitive(_)
        | TypeDef::Compact(_)
        | TypeDef::BitSequence(_) => {}
    }
    Ok(())
}

/// Returns the counters: `work` cut to one state per type when it holds at least 256 bytes, else
/// `local`.
fn zero_counters<'work>(
    local: &'work mut [u8; LOCAL_COUNTERS],
    type_count: usize,
    work: &'work mut [u8],
) -> &'work mut [u8] {
    if work.len() < LOCAL_COUNTERS {
        return local;
    }
    let len = type_count.div_ceil(STATES_PER_BYTE).min(work.len());
    match work.get_mut(..len) {
        Some(counters) => counters,
        None => local,
    }
}

/// Counts the joined types of the batches after the first, decoding the registry once per batch.
fn count_zero_rows(
    input: &[u8],
    type_count: u32,
    first_joins: usize,
    first_next: usize,
    counters: &mut [u8],
) -> Result<usize, DecodeError> {
    let types = cast::widen_u32_to_usize(type_count);
    let row_bytes = zero_row_bytes(types);
    let mut joins = first_joins;
    if joins.checked_mul(row_bytes).is_none_or(|total| total > MAX_WORKSPACE_BYTES) {
        return Err(DecodeError::Malformed);
    }
    let mut start = first_next;
    let mut passes: usize = 0;
    // Bound: each pass advances `start` by at least one batch and rejects past `MAX_ZERO_ROW_PASSES`.
    while start < types {
        passes = passes.saturating_add(1);
        if passes > MAX_ZERO_ROW_PASSES {
            return Err(DecodeError::Malformed);
        }
        let mut batch = ZeroBatch::new(&mut *counters, start, types);
        let (_, mut rest) = wire::length(input).map_err(decode::malformed)?;
        for _ in 0..type_count {
            let (type_id, type_def, after) =
                portable::decode_portable_type_unchecked(rest, type_count)
                    .map_err(decode::definition)?;
            rest = after;
            batch.record_unchecked(type_id.index(), &type_def)?;
        }
        joins = add(joins, batch.joins())?;
        if joins.checked_mul(row_bytes).is_none_or(|total| total > MAX_WORKSPACE_BYTES) {
            return Err(DecodeError::Malformed);
        }
        start = batch.next;
    }
    Ok(joins)
}

// laws: unverified -- splits byte slice via core::slice::split_at_checked
/// Returns the workspace bytes `bytes` need, including up to three bytes to align its start.
pub fn workspace_len(bytes: &[u8]) -> Result<usize, SizeError> {
    let counts = count_workspace(bytes, &mut [])?;
    workspace_bytes(&counts).map_err(SizeError::MalformedMetadata)
}

/// Returns the workspace bytes the tables of `counts` need from any start: their aligned size and
/// the most bytes the alignment skips.
pub(crate) fn workspace_bytes(counts: &WorkspaceCounts) -> Result<usize, DecodeError> {
    let total = add(aligned_workspace_bytes(counts)?, table::WORD_BYTES.saturating_sub(1))?;
    if total > MAX_WORKSPACE_BYTES {
        return Err(DecodeError::Malformed);
    }
    Ok(total)
}

/// Returns the words the name scratch and the extrinsic-type table share.
pub(crate) fn shared_words(counts: &WorkspaceCounts) -> Result<usize, DecodeError> {
    let names = counts.names.checked_mul(NAME_WORDS).ok_or(DecodeError::Malformed)?;
    Ok(counts.type_count.max(names))
}

/// Returns the bytes of one zero-reachability row: a state byte and two bits per type.
pub(crate) const fn zero_row_bytes(type_count: usize) -> usize {
    1_usize.saturating_add(type_count.div_ceil(BITS_PER_BYTE).saturating_mul(ROW_BIT_SETS))
}

/// Returns the bytes of every workspace table from an aligned start.
#[inline]
pub(crate) fn aligned_workspace_bytes(counts: &WorkspaceCounts) -> Result<usize, DecodeError> {
    let parts = [
        (counts.type_count, table::TYPE_OFFSET_BYTES),
        (shared_words(counts)?, table::WORD_BYTES),
        (counts.type_count, table::TYPE_SUMMARY_BYTES),
        (counts.type_children, table::TYPE_CHILD_BYTES),
        (counts.variants, variant::VARIANT_RECORD_BYTES),
        (counts.extensions, table::EXTENSION_OFFSET_BYTES),
        (counts.pallets, table::DIRECTORY_PALLET_BYTES),
        (counts.storage, table::NAME_OFFSET_BYTES),
        (counts.variant_children, table::WORD_BYTES),
    ];
    let mut total: usize = 0;
    for (count, size) in parts {
        if count > usize::MAX / size {
            return Err(DecodeError::Malformed);
        }
        total = add(total, count.saturating_mul(size))?;
    }
    let reach_bytes = counts
        .zero_rows
        .checked_mul(zero_row_bytes(counts.type_count))
        .ok_or(DecodeError::Malformed)?;
    add(total, reach_bytes)
}

/// Adds two counts.
fn add(left: usize, right: usize) -> Result<usize, DecodeError> {
    left.checked_add(right).ok_or(DecodeError::Malformed)
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use bittensor_scale::compact;

    use super::*;

    const MALFORMED: Result<usize, SizeError> =
        Err(SizeError::MalformedMetadata(DecodeError::Malformed));

    #[test]
    fn metadata_accepts_only_v15_and_v16_source_versions() {
        for version in 0..=u8::MAX {
            let expected = match version {
                15 | 16 => MALFORMED,
                _ => Err(SizeError::InvalidHeader(HeaderError::UnsupportedVersion { version })),
            };
            assert_eq!(workspace_len(&[b'm', b'e', b't', b'a', version]), expected);
        }
    }

    #[test]
    fn workspace_sizing_rejects_malformed_metadata_and_arithmetic_overflow() {
        let header = b"meta\x10";
        for length in 0..5 {
            assert_eq!(
                workspace_len(&header[..length]),
                Err(SizeError::InvalidHeader(HeaderError::UnexpectedEnd))
            );
        }
        assert_eq!(
            workspace_len(b"nope\x10"),
            Err(SizeError::InvalidHeader(HeaderError::InvalidMagic))
        );
        assert_eq!(
            workspace_len(b"meta\x11"),
            Err(SizeError::InvalidHeader(HeaderError::UnsupportedVersion { version: 17 }))
        );
        assert_eq!(workspace_len(header), MALFORMED);
        assert_eq!(workspace_len(b"meta\x10\x04"), MALFORMED);
        assert_eq!(workspace_len(b"meta\x10\x01\x00"), MALFORMED);
        let overflow = WorkspaceCounts {
            type_count: usize::MAX,
            type_children: 0,
            zero_rows: 0,
            variants: 0,
            variant_children: 0,
            pallets: 0,
            storage: 0,
            extensions: 0,
            names: 0,
        };
        assert_eq!(aligned_workspace_bytes(&overflow), Err(DecodeError::Malformed));
        let oversized_table = WorkspaceCounts {
            type_count: 0,
            variant_children: (usize::MAX / table::WORD_BYTES).saturating_add(1),
            ..overflow
        };
        assert_eq!(aligned_workspace_bytes(&oversized_table), Err(DecodeError::Malformed));
    }

    #[test]
    fn a_type_count_beyond_the_remaining_bytes_is_malformed() {
        let bytes = *b"meta\x10\x08\x00";
        let failure = Some(SizeError::MalformedMetadata(DecodeError::Malformed));
        assert_eq!(count_workspace(&bytes, &mut []).err(), failure);
        assert_eq!(count_workspace(&bytes[..6], &mut []).err(), failure);
    }

    #[test]
    fn a_zero_row_counts_the_types_two_parents_reach() {
        let mut work = [0_u8; LOCAL_COUNTERS];
        let mut batch = ZeroBatch::new(&mut work, 0, 4);
        assert_eq!(batch.stride, 1024);
        assert_eq!(batch.len, 4);
        batch.add(TypeId::new(1));
        assert_eq!(batch.joins(), 0);
        batch.add(TypeId::new(1));
        batch.add(TypeId::new(1));
        assert_eq!(batch.joins(), 1);
        batch.set(2, ReferenceCount::NonCandidate);
        batch.add(TypeId::new(2));
        batch.add(TypeId::new(2));
        batch.add(TypeId::new(4));
        assert_eq!(batch.get(2), ReferenceCount::NonCandidate);
        assert_eq!(batch.joins(), 1);
        batch.record(3, &TypeDef::Array { len: 0, ty: TypeId::new(0) }).unwrap();
        assert_eq!(batch.joins(), 2);
    }

    #[test]
    fn a_later_batch_starts_at_the_stride_of_its_first_candidate() {
        let mut work = [0_u8; 1];
        let mut batch = ZeroBatch::new(&mut work, 0, 20);
        assert_eq!((batch.len, batch.stride, batch.next), (4, 4, 20));
        batch.record(9, &TypeDef::Sequence(TypeId::new(0))).unwrap();
        assert_eq!(batch.next, 20);
        batch.record(13, &TypeDef::Array { len: 1, ty: TypeId::new(0) }).unwrap();
        assert_eq!(batch.next, 12);
        batch.record(3, &TypeDef::Array { len: 1, ty: TypeId::new(0) }).unwrap();
        assert_eq!(batch.next, 12);
    }

    #[test]
    fn short_work_buffers_count_with_the_stack_counters() {
        let mut short = [0_u8; LOCAL_COUNTERS - 1];
        let mut first_local = [0_u8; LOCAL_COUNTERS];
        assert_eq!(zero_counters(&mut first_local, 4, &mut short).len(), LOCAL_COUNTERS);
        let mut few_types = [0_u8; LOCAL_COUNTERS];
        let mut second_local = [0_u8; LOCAL_COUNTERS];
        assert_eq!(zero_counters(&mut second_local, 4, &mut few_types).len(), 1);
        let mut many_types = [0_u8; LOCAL_COUNTERS];
        let mut third_local = [0_u8; LOCAL_COUNTERS];
        assert_eq!(zero_counters(&mut third_local, 2048, &mut many_types).len(), LOCAL_COUNTERS);
    }

    #[test]
    fn a_zero_row_holds_a_state_byte_and_two_bits_per_type() {
        assert_eq!(zero_row_bytes(0), 1);
        assert_eq!(zero_row_bytes(1), 3);
        assert_eq!(zero_row_bytes(8), 3);
        assert_eq!(zero_row_bytes(9), 5);
    }

    #[test]
    fn census_rejects_type_count_and_workspace_beyond_upper_bounds() {
        // `type_count == MAX_TYPE_COUNT + 1` is rejected immediately in pass 1.
        let mut too_many_types = Vec::from(*b"meta\x10");
        let mut buffer = [0_u8; compact::MAX_ENCODED_BYTES];
        let len = compact::encode_into(u128::from(MAX_TYPE_COUNT) + 1, &mut buffer).unwrap();
        too_many_types.extend_from_slice(&buffer[..len]);
        assert_eq!(
            count_workspace(&too_many_types, &mut []),
            Err(SizeError::MalformedMetadata(DecodeError::Malformed))
        );

        // Workspace exceeding MAX_WORKSPACE_BYTES is rejected by workspace_bytes.
        let huge = WorkspaceCounts {
            type_count: 65_536,
            type_children: 0,
            zero_rows: 5_000,
            variants: 0,
            variant_children: 0,
            pallets: 0,
            storage: 0,
            extensions: 0,
            names: 0,
        };
        assert_eq!(workspace_bytes(&huge), Err(DecodeError::Malformed));

        // Exceeding MAX_ZERO_ROW_PASSES with a tiny counter buffer fails closed instead of
        // scanning the registry quadratically.
        let mut many_zero_candidates = Vec::new();
        let count = u32::try_from((MAX_ZERO_ROW_PASSES + 2) * STATES_PER_BYTE).unwrap();
        let count_len = compact::encode_into(u128::from(count), &mut buffer).unwrap();
        many_zero_candidates.extend_from_slice(&buffer[..count_len]);
        for id in 0..count {
            let id_len = compact::encode_into(u128::from(id), &mut buffer).unwrap();
            many_zero_candidates.extend_from_slice(&buffer[..id_len]);
            // empty path (0), empty params (0), Tuple [] (4, 0), empty docs (0).
            many_zero_candidates.extend_from_slice(&[0, 0, 4, 0, 0]);
        }
        let mut tiny_counters = [0_u8; 1];
        assert_eq!(
            count_zero_rows(&many_zero_candidates, count, 0, STATES_PER_BYTE, &mut tiny_counters),
            Err(DecodeError::Malformed)
        );
    }
}
