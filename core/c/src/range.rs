//! Address intervals of the caller buffers one export receives, and their overlap admission.

use core::ptr::NonNull;

/// The half-open address interval `[start, end)` of one caller buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    /// First address.
    start: usize,
    /// One past the last address.
    end: usize,
}

/// Reasons an address interval does not exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeError {
    /// The interval ends past the last address.
    AddressOverflow,
}

/// Reasons one caller buffer has no address interval.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtentError {
    /// The buffer ends past the last address.
    AddressOverflow,
    /// The buffer holds bytes, and its pointer is null.
    MissingPointer,
}

/// Reasons the buffers of one call are not admitted together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangesError {
    /// A buffer has no address interval; the inner error says why.
    InvalidExtent(ExtentError),
    /// A writable buffer shares a byte with another buffer of the call.
    UnexpectedOverlap,
}

/// One caller buffer as an export receives it: an address and the bytes of its elements.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Extent {
    /// Address of the first element; zero for a null pointer.
    start: usize,
    /// Bytes of the elements, `usize::MAX` when their count times their size overflows: a
    /// buffer that long ends past the last address from every nonzero start.
    len: usize,
}

impl Extent {
    /// The extent of `count` elements of type `T` at `pointer`.
    #[must_use]
    pub fn elements<T>(pointer: *const T, count: usize) -> Self {
        Self { start: pointer.addr(), len: count.saturating_mul(size_of::<T>()) }
    }

    /// The extent of the one `T` an optional pointer addresses; a null pointer is no extent,
    /// because the export rejects it on its own.
    #[must_use]
    pub fn pointee<T>(pointer: Option<NonNull<T>>) -> Self {
        match pointer {
            Some(present) => Self { start: present.addr().get(), len: size_of::<T>() },
            None => Self { start: 0, len: 0 },
        }
    }

    /// The address interval of the extent, absent when it holds no element.
    pub const fn range(self) -> Result<Option<Range>, ExtentError> {
        if self.len == 0 {
            return Ok(None);
        }
        if self.start == 0 {
            return Err(ExtentError::MissingPointer);
        }
        if self.len > isize::MAX.unsigned_abs() {
            return Err(ExtentError::AddressOverflow);
        }
        match Range::try_new(self.start, self.len) {
            Ok(range) => Ok(Some(range)),
            Err(RangeError::AddressOverflow) => Err(ExtentError::AddressOverflow),
        }
    }
}

impl Range {
    /// Constructs the non-empty interval of an already-validated extent without re-checking bounds.
    #[inline]
    pub(crate) const fn of_validated(extent: Extent) -> Option<Self> {
        if extent.len == 0 {
            None
        } else {
            Some(Self { start: extent.start, end: extent.start.wrapping_add(extent.len) })
        }
    }

    /// The interval of `len` bytes from address `start`.
    pub const fn try_new(start: usize, len: usize) -> Result<Self, RangeError> {
        match start.checked_add(len) {
            Some(end) => Ok(Self { start, end }),
            None => Err(RangeError::AddressOverflow),
        }
    }

    /// Number of bytes in the interval.
    #[must_use]
    pub const fn len(self) -> usize {
        self.end.saturating_sub(self.start)
    }

    /// Whether the interval holds no byte.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.start == self.end
    }

    /// Whether both intervals hold bytes and share one; an empty interval overlaps nothing.
    #[must_use]
    pub const fn overlaps(self, other: Self) -> bool {
        let shared_start = if self.start < other.start { other.start } else { self.start };
        let shared_end = if self.end < other.end { self.end } else { other.end };
        shared_start < shared_end
    }

    /// Whether two non-empty intervals (`start < end`) share at least one byte.
    #[inline]
    pub(crate) const fn overlaps_nonempty(self, other: Self) -> bool {
        self.start < other.end && other.start < self.end
    }

    /// Whether `other` lies inside this interval.
    #[must_use]
    pub const fn contains(self, other: Self) -> bool {
        self.start <= other.start && other.end <= self.end
    }

    /// Whether the interval overlaps one of `ranges`.
    #[must_use]
    pub fn overlaps_any(self, ranges: &[Option<Self>]) -> bool {
        ranges.iter().flatten().any(|other| self.overlaps(*other))
    }

    /// Whether the interval overlaps any non-empty interval among already-validated `extents`.
    fn overlaps_any_extent_validated(self, extents: &[Extent]) -> bool {
        for &extent in extents {
            if extent.len != 0
                && self.start < extent.start.wrapping_add(extent.len)
                && extent.start < self.end
            {
                return true;
            }
        }
        false
    }

    /// Whether the interval overlaps any non-empty interval among `extents`.
    fn overlaps_any_extent(self, extents: &[Extent]) -> Result<bool, RangesError> {
        for &extent in extents {
            if let Some(other) = extent.range().map_err(RangesError::InvalidExtent)?
                && self.overlaps(other)
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

/// Evidence that the writable buffers of one call overlap no other buffer of the call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Separated(());

/// The most borrowed extents admitted inline for a single writable extent without spilling to
/// slice admission.
const MAX_INLINE_BORROWED: usize = 3;

/// The most outputs, and the most length destinations, one encoding of borrowed inputs has.
pub const MAX_LENT_OUTPUTS: usize = 2;

/// The outputs and length destinations of one encoding whose inputs borrow caller buffers, and
/// how far into each output the encoding writes before it reaches a borrowed buffer.
///
/// A borrowed buffer may lie in output capacity the encoding leaves unwritten, but never over a
/// length destination.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lending {
    /// The outputs.
    outputs: [Option<Range>; MAX_LENT_OUTPUTS],
    /// The length destinations.
    lengths: [Option<Range>; MAX_LENT_OUTPUTS],
    /// For each output, one more than the offset of the first byte a borrowed buffer occupies.
    thresholds: [Option<usize>; MAX_LENT_OUTPUTS],
}

impl Lending {
    /// The lending of an encoding into `outputs` that reports lengths into `lengths`; an extent
    /// without bytes takes no part.
    // plainstyle-allow(fallible-constructor): public constructor name is called by generated runtime crates in tests/runtime
    pub fn new(
        outputs: &[Extent; MAX_LENT_OUTPUTS],
        lengths: &[Extent; MAX_LENT_OUTPUTS],
    ) -> Result<Self, ExtentError> {
        let mut lending = Self {
            outputs: [None; MAX_LENT_OUTPUTS],
            lengths: [None; MAX_LENT_OUTPUTS],
            thresholds: [None; MAX_LENT_OUTPUTS],
        };
        // reason: both arrays have MAX_LENT_OUTPUTS elements.
        for (range, extent) in lending.outputs.iter_mut().zip(outputs) {
            *range = extent.range()?;
        }
        // reason: both arrays have MAX_LENT_OUTPUTS elements.
        for (range, extent) in lending.lengths.iter_mut().zip(lengths) {
            *range = extent.range()?;
        }
        Ok(lending)
    }

    /// Whether writing `written` bytes to the front of each output reaches a borrowed buffer.
    #[must_use]
    pub fn reaches(&self, written: [usize; MAX_LENT_OUTPUTS]) -> bool {
        // reason: both arrays have MAX_LENT_OUTPUTS elements.
        written
            .iter()
            .zip(&self.thresholds)
            .any(|(&length, threshold)| threshold.is_some_and(|first| length >= first))
    }

    /// Records that the encoding borrows the buffer `extent`.
    pub fn borrow(&mut self, extent: Extent) -> Result<(), RangesError> {
        let Some(input) = extent.range().map_err(RangesError::InvalidExtent)? else {
            return Ok(());
        };
        if input.overlaps_any(&self.lengths) {
            return Err(RangesError::UnexpectedOverlap);
        }
        // reason: both arrays have MAX_LENT_OUTPUTS elements.
        for (output, threshold) in self.outputs.iter().zip(&mut self.thresholds) {
            let Some(target) = *output else { continue };
            if !input.overlaps(target) {
                continue;
            }
            let first = input.start.saturating_sub(target.start).saturating_add(1);
            *threshold = Some(threshold.map(|earlier| earlier.min(first)).unwrap_or(first));
        }
        Ok(())
    }
}

/// Admits the buffers of one call in deterministic validation order.
///
/// Each writable extent's interval comes first, in argument order; then the writable intervals
/// are checked against each other; then each borrowed extent's interval, in argument order, is
/// checked against the writable ones as it is computed.
#[inline]
pub fn admit<const WRITABLE: usize, const BORROWED: usize>(
    writable: [Extent; WRITABLE],
    borrowed: [Extent; BORROWED],
) -> Result<Separated, RangesError> {
    let single_writable = WRITABLE <= 1 && BORROWED <= MAX_INLINE_BORROWED;
    let pair_writable = WRITABLE == 2 && BORROWED <= 1;
    if single_writable || pair_writable {
        let mut outputs = [None; WRITABLE];
        // reason: both arrays have WRITABLE elements.
        for (output, extent) in outputs.iter_mut().zip(writable) {
            *output = extent.range().map_err(RangesError::InvalidExtent)?;
        }
        let mut rest = outputs.as_slice();
        // Bound: each pass removes one element from `rest` until it is empty.
        while let Some((output, later)) = rest.split_first() {
            if let Some(output) = output
                && output.overlaps_any(later)
            {
                return Err(RangesError::UnexpectedOverlap);
            }
            rest = later;
        }
        for extent in borrowed {
            if let Some(input) = extent.range().map_err(RangesError::InvalidExtent)?
                && input.overlaps_any(&outputs)
            {
                return Err(RangesError::UnexpectedOverlap);
            }
        }
        return Ok(Separated(()));
    }
    if let [only] = writable.as_slice() {
        return admit_one_slice(*only, &borrowed);
    }
    admit_slices(&writable, &borrowed)
}

/// A validated single writable extent being checked against each borrowed extent without staging
/// a `[Extent; N]` array on the stack.
#[derive(Debug, Clone, Copy)]
pub struct SingleCheck {
    /// The validated interval of the single writable extent, absent when empty.
    output: Option<Range>,
}

impl SingleCheck {
    /// Validates one writable extent to start a single-output separation check.
    #[inline]
    // plainstyle-allow(fallible-constructor): public constructor name is called by generated runtime crates in tests/runtime
    pub const fn new(writable: Extent) -> Result<Self, RangesError> {
        match writable.range() {
            Ok(output) => Ok(Self { output }),
            Err(failure) => Err(RangesError::InvalidExtent(failure)),
        }
    }

    /// Checks one borrowed extent against the validated writable interval and returns `self`.
    #[inline]
    pub const fn without(self, borrowed: Extent) -> Result<Self, RangesError> {
        match borrowed.range() {
            Ok(Some(input)) => match self.output {
                Some(target) if target.overlaps(input) => Err(RangesError::UnexpectedOverlap),
                Some(_) | None => Ok(self),
            },
            Ok(None) => Ok(self),
            Err(failure) => Err(RangesError::InvalidExtent(failure)),
        }
    }

    /// Completes the check once every borrowed extent has been checked.
    #[inline]
    #[must_use]
    pub const fn finish(self) -> Separated {
        let _ = self.output;
        Separated(())
    }
}

/// Admits one writable extent against `borrowed` slices inline.
#[inline]
fn admit_one_slice_inline(writable: Extent, borrowed: &[Extent]) -> Result<Separated, RangesError> {
    let mut check = SingleCheck::new(writable)?;
    for &extent in borrowed {
        check = check.without(extent)?;
    }
    Ok(check.finish())
}

/// Admits one writable extent against `borrowed` slices.
// reason: one slice helper avoids spilling `[Extent; 1]` and saves 20 bytes of callee-saved
// stack over `admit_slices` on single-writable calls with four or more borrowed extents
// (Cortex-M33 PR1/PR2).
#[inline(never)]
fn admit_one_slice(writable: Extent, borrowed: &[Extent]) -> Result<Separated, RangesError> {
    admit_one_slice_inline(writable, borrowed)
}

/// Validates every writable extent and checks pairwise disjointness inline.
fn validate_writable_inline(writable: &[Extent]) -> Result<Separated, RangesError> {
    for &extent in writable {
        let _: Option<Range> = extent.range().map_err(RangesError::InvalidExtent)?;
    }
    let mut rest = writable;
    // Bound: each pass removes one element from `rest` until it is empty.
    while let Some((&first, later)) = rest.split_first() {
        if !later.is_empty()
            && first.len != 0
            && (Range { start: first.start, end: first.start.wrapping_add(first.len) })
                .overlaps_any_extent_validated(later)
        {
            return Err(RangesError::UnexpectedOverlap);
        }
        rest = later;
    }
    Ok(Separated(()))
}

/// Validates every writable extent and checks that no two writable extents overlap.
// reason: shared 1-pass writable check so multi-group admission validates writable extents once
// instead of per borrowed group.
#[inline(never)]
pub fn validate_writable(writable: &[Extent]) -> Result<Separated, RangesError> {
    validate_writable_inline(writable)
}

/// Checks one borrowed extent against `writable`, which [`validate_writable`] already admitted.
///
/// Inlined so a single `#[inline(never)]` handle admission function checks multiple retained
/// extents without staging a `[Extent; N]` array or paying per-extent call overhead.
#[inline]
pub fn check_extent_against(
    writable: &[Extent],
    extent: Extent,
    separated: Separated,
) -> Result<Separated, RangesError> {
    let Some(range) = extent.range().map_err(RangesError::InvalidExtent)? else {
        return Ok(separated);
    };
    if range.overlaps_any_extent(writable)? {
        return Err(RangesError::UnexpectedOverlap);
    }
    Ok(separated)
}

/// Checks one borrowed extent against `writable`, which [`validate_writable`] already admitted
/// inside this crate.
#[inline]
pub(crate) fn check_extent_against_validated(
    writable: &[Extent],
    extent: Extent,
    separated: Separated,
) -> Result<Separated, RangesError> {
    let Some(range) = extent.range().map_err(RangesError::InvalidExtent)? else {
        return Ok(separated);
    };
    if range.overlaps_any_extent_validated(writable) {
        return Err(RangesError::UnexpectedOverlap);
    }
    Ok(separated)
}

/// Checks one `target` extent against `validated` extents that were already validated inside this
/// crate, without re-validating `validated`.
pub(crate) fn check_disjoint_validated(
    target: Extent,
    validated: &[Extent],
) -> Result<(), RangesError> {
    let Some(range) = target.range().map_err(RangesError::InvalidExtent)? else {
        return Ok(());
    };
    if range.overlaps_any_extent_validated(validated) {
        return Err(RangesError::UnexpectedOverlap);
    }
    Ok(())
}

/// Checks each borrowed extent in `borrowed` against `writable`, which [`validate_writable`]
/// already admitted inside this crate.
// reason: avoids re-validating writable extents and O(W^2) pairwise checks across 2+ borrowed
// groups on crate-internal handle admission.
#[inline(never)]
pub(crate) fn check_borrowed_validated(
    writable: &[Extent],
    borrowed: &[Extent],
    mut separated: Separated,
) -> Result<Separated, RangesError> {
    for &extent in borrowed {
        separated = check_extent_against_validated(writable, extent, separated)?;
    }
    Ok(separated)
}

/// Checks each borrowed extent in `borrowed` against `writable`, which [`validate_writable`]
/// already admitted.
// reason: avoids re-validating writable extents and O(W^2) pairwise checks across 2+ borrowed
// groups.
#[inline(never)]
pub fn check_borrowed(
    writable: &[Extent],
    borrowed: &[Extent],
    mut separated: Separated,
) -> Result<Separated, RangesError> {
    for &extent in borrowed {
        separated = check_extent_against(writable, extent, separated)?;
    }
    Ok(separated)
}

/// Admits the buffers of one call from slices in deterministic validation order.
// reason: 1 shared slice implementation replaces multi-extent const-generic monomorphizations
// without a local `[Option<Range>; WRITABLE]` stack array or nested call frames.
#[inline(never)]
pub fn admit_slices(writable: &[Extent], borrowed: &[Extent]) -> Result<Separated, RangesError> {
    if let [only] = writable {
        return admit_one_slice_inline(*only, borrowed);
    }
    let mut separated = validate_writable_inline(writable)?;
    for &extent in borrowed {
        separated = check_extent_against_validated(writable, extent, separated)?;
    }
    Ok(separated)
}

#[cfg(test)]
mod tests {
    use core::ptr;

    use super::*;

    /// A fixed address, so the tests never depend on where the stack lies.
    const BASE: usize = 0x1000;

    /// The interval of `len` bytes at `offset` from [`BASE`].
    fn at(offset: usize, len: usize) -> Range {
        let start = BASE.saturating_add(offset);
        Range { start, end: start.saturating_add(len) }
    }

    #[test]
    fn an_interval_that_ends_past_the_last_address_is_rejected() {
        assert_eq!(Range::try_new(usize::MAX - 3, 8), Err(RangeError::AddressOverflow));
    }

    #[test]
    fn an_interval_that_ends_at_the_last_address_is_accepted() {
        assert_eq!(Range::try_new(usize::MAX, 0).map(|range| range.end), Ok(usize::MAX));
        assert_eq!(Range::try_new(usize::MAX - 1, 1).map(|range| range.end), Ok(usize::MAX));
    }

    #[test]
    fn an_interval_counts_its_bytes() {
        assert_eq!(at(4, 8).len(), 8);
        assert!(at(4, 0).is_empty());
        assert!(!at(4, 1).is_empty());
    }

    #[test]
    fn empty_intervals_never_overlap_real_backing() {
        let full = at(0, 16);
        for offset in [0, 5, 16] {
            assert!(!at(offset, 0).overlaps(full));
            assert!(!full.overlaps(at(offset, 0)));
        }
    }

    #[test]
    fn intervals_distinguish_containment_and_disjointness() {
        let full = at(0, 16);
        assert!(full.contains(at(0, 4)));
        assert!(full.contains(at(16, 0)));
        assert!(!at(0, 4).contains(at(2, 4)));
        assert!(at(0, 4).overlaps(at(2, 4)));
        assert!(!at(0, 4).overlaps(at(4, 4)));
    }

    /// The extent of `len` bytes at `offset` from [`BASE`].
    fn bytes_at(offset: usize, len: usize) -> Extent {
        Extent { start: BASE.saturating_add(offset), len }
    }

    /// The extent of a null pointer with `len` bytes.
    const fn null(len: usize) -> Extent {
        Extent { start: 0, len }
    }

    #[test]
    fn disjoint_writable_and_borrowed_extents_are_admitted() {
        assert_eq!(
            admit([bytes_at(0, 4), bytes_at(16, 0), null(0)], [bytes_at(8, 4)]),
            Ok(Separated(()))
        );
    }

    #[test]
    fn two_overlapping_writable_extents_are_rejected() {
        assert_eq!(
            admit([bytes_at(0, 4), bytes_at(2, 4)], []),
            Err(RangesError::UnexpectedOverlap)
        );
    }

    #[test]
    fn a_writable_extent_over_a_borrowed_one_is_rejected() {
        assert_eq!(admit([bytes_at(0, 4)], [bytes_at(2, 4)]), Err(RangesError::UnexpectedOverlap));
    }

    #[test]
    fn borrowed_extents_may_overlap_each_other() {
        assert_eq!(admit([bytes_at(8, 4)], [bytes_at(0, 4), bytes_at(2, 4)]), Ok(Separated(())));
    }

    #[test]
    fn a_null_extent_with_elements_is_missing_its_pointer() {
        assert_eq!(null(1).range(), Err(ExtentError::MissingPointer));
        assert_eq!(null(0).range(), Ok(None));
        assert_eq!(
            admit([null(1)], []),
            Err(RangesError::InvalidExtent(ExtentError::MissingPointer))
        );
    }

    #[test]
    fn an_extent_whose_bytes_overflow_is_rejected() {
        let wide = Extent::elements(ptr::without_provenance::<u16>(BASE), usize::MAX);
        assert_eq!(wide.range(), Err(ExtentError::AddressOverflow));
        assert_eq!(
            Extent::elements(ptr::null::<u16>(), usize::MAX).range(),
            Err(ExtentError::MissingPointer)
        );
        let wrapping = Extent { start: usize::MAX - 3, len: 8 };
        assert_eq!(wrapping.range(), Err(ExtentError::AddressOverflow));
    }

    #[test]
    fn writable_extents_are_judged_before_borrowed_ones() {
        assert_eq!(
            admit([bytes_at(0, 4), bytes_at(2, 4)], [null(1)]),
            Err(RangesError::UnexpectedOverlap)
        );
        assert_eq!(
            admit([bytes_at(0, 4), null(1)], [bytes_at(0, 4)]),
            Err(RangesError::InvalidExtent(ExtentError::MissingPointer))
        );
    }

    #[test]
    fn borrowed_extents_are_judged_in_argument_order() {
        assert_eq!(
            admit([bytes_at(0, 4)], [bytes_at(2, 4), null(1)]),
            Err(RangesError::UnexpectedOverlap)
        );
        assert_eq!(
            admit([bytes_at(0, 4)], [null(1), bytes_at(2, 4)]),
            Err(RangesError::InvalidExtent(ExtentError::MissingPointer))
        );
    }

    #[test]
    fn a_null_pointee_is_no_extent_and_a_present_one_spans_its_type() {
        assert_eq!(Extent::pointee::<u64>(None).range(), Ok(None));
        let mut value = 0_u64;
        let extent = Extent::pointee(Some(NonNull::from(&mut value)));
        assert_eq!(extent.range().map(|range| range.map(Range::len)), Ok(Some(8)));
        let elements = Extent::elements(NonNull::from(&mut value).as_ptr().cast_const(), 1);
        assert_eq!(elements, extent);
    }

    /// The lending of one output of `len` bytes at [`BASE`] and one length destination after it.
    fn lending(len: usize) -> Lending {
        let Ok(lending) = Lending::new(&[bytes_at(0, len), null(0)], &[bytes_at(64, 8), null(0)])
        else {
            panic!("the output and the length destination are admitted");
        };
        lending
    }

    #[test]
    fn a_lending_rejects_a_null_output_with_bytes() {
        assert_eq!(
            Lending::new(&[null(4), null(0)], &[null(0), null(0)]),
            Err(ExtentError::MissingPointer)
        );
    }

    #[test]
    fn a_lending_rejects_a_null_borrow_with_bytes_and_skips_an_empty_one() {
        let mut lent = lending(16);
        assert_eq!(
            lent.borrow(null(1)),
            Err(RangesError::InvalidExtent(ExtentError::MissingPointer))
        );
        assert_eq!(lent.borrow(null(0)), Ok(()));
        assert!(!lent.reaches([16, 0]));
    }

    #[test]
    fn a_borrow_over_a_length_destination_is_rejected() {
        let mut lent = lending(16);
        assert_eq!(lent.borrow(bytes_at(60, 8)), Err(RangesError::UnexpectedOverlap));
    }

    #[test]
    fn a_borrow_outside_every_output_never_is_reached() {
        let mut lent = lending(16);
        assert_eq!(lent.borrow(bytes_at(32, 8)), Ok(()));
        assert!(!lent.reaches([16, 0]));
    }

    #[test]
    fn a_borrow_inside_an_output_is_reached_from_one_past_its_offset() {
        let mut lent = lending(16);
        assert_eq!(lent.borrow(bytes_at(8, 4)), Ok(()));
        assert!(!lent.reaches([8, 0]));
        assert!(lent.reaches([9, 0]));
        assert!(lent.reaches([10, 0]));
    }

    #[test]
    fn a_borrow_that_starts_before_an_output_is_reached_by_its_first_byte() {
        let Ok(mut lent) = Lending::new(&[bytes_at(8, 8), null(0)], &[null(0), null(0)]) else {
            panic!("the output is admitted");
        };
        assert_eq!(lent.borrow(bytes_at(4, 8)), Ok(()));
        assert!(!lent.reaches([0, 0]));
        assert!(lent.reaches([1, 0]));
    }

    #[test]
    fn the_earliest_borrow_sets_the_threshold() {
        let mut lent = lending(16);
        assert_eq!(lent.borrow(bytes_at(12, 2)), Ok(()));
        assert_eq!(lent.borrow(bytes_at(6, 2)), Ok(()));
        assert_eq!(lent.borrow(bytes_at(10, 2)), Ok(()));
        assert!(!lent.reaches([6, 0]));
        assert!(lent.reaches([7, 0]));
    }

    #[test]
    fn check_extent_against_and_check_borrowed_reject_wrapping_writable() {
        let separated = validate_writable(&[bytes_at(0, 8)]).unwrap();
        let wrapping = bytes_at(usize::MAX - 3, 8);
        let borrowed = bytes_at(16, 4);
        assert_eq!(
            check_extent_against(&[wrapping], borrowed, separated),
            Err(RangesError::InvalidExtent(ExtentError::AddressOverflow)),
        );
        assert_eq!(
            check_borrowed(&[wrapping], &[borrowed], separated),
            Err(RangesError::InvalidExtent(ExtentError::AddressOverflow)),
        );
    }
}
