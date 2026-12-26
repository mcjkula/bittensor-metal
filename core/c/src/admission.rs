//! The admission steps the exports share: the separation of a call's buffers, its pointer
//! out-parameters and the bytes it lends, each failing with its C API status.

use core::ptr::NonNull;

use crate::range::{self, Extent, Separated};
use crate::slice::{self, ElementsError, MutSlice, Slice};
use crate::status::Status;

/// Writes `value` through an admitted out-parameter.
///
/// # Safety
///
/// `pointer` is valid for a write of one `T` at any alignment.
pub(crate) const unsafe fn put<T>(pointer: NonNull<T>, value: T) {
    // SAFETY: the caller guarantees the write is valid; `write_unaligned` needs no alignment.
    unsafe { pointer.write_unaligned(value) };
}

/// Copies `source` directly into an alignment-1 `N`-byte carrier at `destination` without staging
/// a by-value copy of `T` on the stack.
///
/// # Safety
///
/// `destination` is valid for a write of `N` bytes and does not overlap `source`.
pub(crate) const unsafe fn copy_bytes<T, const N: usize>(
    destination: NonNull<T>,
    source: &[u8; N],
) {
    const {
        assert!(
            align_of::<T>() == 1 && size_of::<T>() == N,
            "destination carrier must be an N-byte alignment-1 wrapper",
        );
    }
    // SAFETY: `destination` holds `N` non-overlapping writable bytes at alignment 1 (asserted).
    unsafe {
        core::ptr::copy_nonoverlapping(source.as_ptr(), destination.as_ptr().cast::<u8>(), N);
    }
}

/// The status of a sequence of elements that is not admitted.
const fn elements_status(failure: ElementsError) -> Status {
    match failure {
        ElementsError::AddressOverflow | ElementsError::MissingPointer => Status::InvalidArgument,
        ElementsError::InvalidAlignment => Status::MisalignedBuffer,
    }
}

/// Admits the buffers of one call, separating writable extents from each other and from borrowed
/// extents.
#[inline]
pub(crate) fn separate<const WRITABLE: usize, const BORROWED: usize>(
    writable: [Extent; WRITABLE],
    borrowed: [Extent; BORROWED],
) -> Result<Separated, Status> {
    range::admit(writable, borrowed).map_err(Status::ranges)
}

/// Admits the buffers of one call from slices, separating writable extents from each other and
/// from borrowed extents.
#[inline]
pub(crate) fn separate_slices(
    writable: &[Extent],
    borrowed: &[Extent],
) -> Result<Separated, Status> {
    range::admit_slices(writable, borrowed).map_err(Status::ranges)
}

/// Validates and checks pairwise disjointness of `writable` extents once.
#[inline]
pub(crate) fn validate_writable(writable: &[Extent]) -> Result<Separated, Status> {
    range::validate_writable(writable).map_err(Status::ranges)
}

/// Checks `borrowed` extents against `writable` extents already admitted by [`validate_writable`].
#[inline]
pub(crate) fn check_borrowed_slices(
    writable: &[Extent],
    borrowed: &[Extent],
    separated: Separated,
) -> Result<Separated, Status> {
    range::check_borrowed_validated(writable, borrowed, separated).map_err(Status::ranges)
}

/// Checks one `borrowed` extent against `writable` extents already admitted by
/// [`validate_writable`], inline for handle admission functions.
#[inline]
pub(crate) fn check_one_borrowed(
    writable: &[Extent],
    borrowed: Extent,
    separated: Separated,
) -> Result<Separated, Status> {
    range::check_extent_against_validated(writable, borrowed, separated).map_err(Status::ranges)
}

/// Admits an unaligned pointer out-parameter; every failure is an invalid argument.
///
/// # Errors
///
/// [`Status::InvalidArgument`] when the pointer or its extent is invalid.
pub fn admitted<T>(pointer: Option<NonNull<T>>) -> Result<NonNull<T>, Status> {
    slice::unaligned(pointer).map_err(Status::pointer)
}

/// Admits a pointer out-parameter of a header struct.
///
/// # Errors
///
/// - [`Status::InvalidArgument`] when the pointer is null or its extent ends past the last
///   address.
/// - [`Status::MisalignedBuffer`] when the pointer lacks the alignment of `T`.
pub fn admitted_struct<T>(pointer: Option<NonNull<T>>) -> Result<NonNull<T>, Status> {
    slice::aligned(pointer).map_err(Status::pointer)
}

/// Admits the pointer, alignment and extent of `count` elements of `T` at `start`.
///
/// # Errors
///
/// - [`Status::InvalidArgument`] when `count` is nonzero and `start` is null, or the elements
///   wrap around or span more than `isize::MAX` bytes.
/// - [`Status::MisalignedBuffer`] when `count` is nonzero and `start` lacks the alignment of `T`.
pub(crate) fn admitted_elements<T>(start: *const T, count: usize) -> Result<(), Status> {
    if count == 0 {
        return Ok(());
    }
    if start.is_null() {
        return Err(Status::InvalidArgument);
    }
    if !start.is_aligned() {
        return Err(Status::MisalignedBuffer);
    }
    let _: Option<_> = Extent::elements(start, count).range().map_err(Status::extent)?;
    Ok(())
}

/// The `count` aligned elements of `T` a caller lends at `start`.
///
/// # Errors
///
/// As [`admitted_elements`].
///
/// # Safety
///
/// When `count` is nonzero, `start` addresses `count` initialized elements of `T` that nothing
/// writes for `'call`.
pub(crate) unsafe fn admitted_slice<'call, T>(
    start: *const T,
    count: usize,
) -> Result<&'call [T], Status> {
    // SAFETY: the caller upholds `slice::elements`'s contract.
    unsafe { slice::elements(start, count) }.map_err(elements_status)
}

/// Admits `capacity` aligned writable slots of `T` at `start`, zero-initializes the first `count`
/// slots, and returns those `count` slots as an exclusive slice.
///
/// # Errors
///
/// As [`admitted_elements`], or [`Status::InvalidArgument`] when `count > capacity`.
///
/// # Safety
///
/// When `capacity` is nonzero, `start` addresses `capacity` writable slots lent exclusively for
/// `'call`, and all-zero bytes are a valid value of `T`.
pub(crate) unsafe fn zeroed_mut_slice<'call, T>(
    start: *mut T,
    capacity: usize,
    count: usize,
    separated: Separated,
) -> Result<&'call mut [T], Status> {
    let Separated { .. } = separated;
    admitted_elements(start.cast_const(), capacity)?;
    if count > capacity {
        return Err(Status::InvalidArgument);
    }
    if count == 0 {
        return Ok(&mut []);
    }
    // SAFETY: `admitted_elements` checked non-null, alignment, wrap-around and `<= isize::MAX`;
    // `count <= capacity`, and the caller lends the slots exclusively for `'call`.
    unsafe { start.write_bytes(0, count) };
    // SAFETY: the first `count` slots are now initialized with a valid bit pattern of `T`.
    Ok(unsafe { core::slice::from_raw_parts_mut(start, count) })
}

/// The bytes a caller lends; every failure is an invalid argument.
///
/// # Safety
///
/// As [`Slice::bytes`].
pub(crate) unsafe fn input<'call>(value: Slice) -> Result<&'call [u8], Status> {
    // SAFETY: the caller of `input` upholds the contract of `Slice::bytes`.
    unsafe { value.bytes() }.map_err(Status::extent)
}

/// Zero-initializes the first `len` bytes of `value` and returns them for writing.
///
/// # Safety
///
/// As [`MutSlice::zeroed_prefix`].
pub(crate) unsafe fn output_zeroed<'call>(
    value: MutSlice,
    len: usize,
    separated: Separated,
) -> Result<&'call mut [u8], Status> {
    // SAFETY: the caller upholds `MutSlice::zeroed_prefix`'s contract.
    unsafe { value.zeroed_prefix(len, separated) }.map_err(Status::extent)
}

#[cfg(test)]
pub(crate) mod tests {
    use core::ptr;

    use super::*;
    use crate::range::ExtentError;
    use crate::slice::Scratch;

    /// Initializes a single field of an uninitialized `T` at byte `offset` with `value`, leaving
    /// all other bytes untouched for Miri tests.
    ///
    /// # Safety
    ///
    /// `base` is writable for `size_of::<T>()` bytes and `offset + size_of::<F>() <= size_of::<T>()`.
    pub(crate) unsafe fn write_field<T, F>(base: *mut T, offset: usize, value: &F) {
        let destination = base.cast::<u8>().wrapping_add(offset);
        let source = ptr::from_ref(value).cast::<u8>();
        // SAFETY: caller guarantees `destination` is writable for `size_of::<F>()` bytes and
        // disjoint from `source`.
        unsafe { ptr::copy_nonoverlapping(source, destination, size_of::<F>()) };
    }

    #[test]
    fn admitted_slice_and_zeroed_mut_slice_reject_overflow_wrap_and_misalignment() {
        let separated = separate([], []).unwrap();
        let mut aligned = [0_u64; 4];
        let base = aligned.as_mut_ptr();
        let half_plus_one = usize::MAX / 2 + 1;
        let overflow_len = half_plus_one.div_ceil(size_of::<u64>());
        // SAFETY: overflow is rejected before any dereference.
        let overflow_read = unsafe { admitted_slice::<u64>(base, overflow_len) };
        assert_eq!(overflow_read, Err(Status::InvalidArgument));
        // SAFETY: as above.
        let overflow_write = unsafe { zeroed_mut_slice::<u64>(base, overflow_len, 1, separated) };
        assert_eq!(overflow_write, Err(Status::InvalidArgument));

        let wrap_ptr = ptr::without_provenance_mut::<u64>(usize::MAX - (align_of::<u64>() - 1));
        // SAFETY: address wrap-around is rejected before any dereference.
        let wrap_read = unsafe { admitted_slice::<u64>(wrap_ptr, 2) };
        assert_eq!(wrap_read, Err(Status::InvalidArgument));
        // SAFETY: as above.
        let wrap_write = unsafe { zeroed_mut_slice::<u64>(wrap_ptr, 2, 1, separated) };
        assert_eq!(wrap_write, Err(Status::InvalidArgument));

        let misaligned = base.wrapping_byte_add(1);
        // SAFETY: misalignment is rejected before any dereference.
        let mis_read = unsafe { admitted_slice::<u64>(misaligned, 1) };
        assert_eq!(mis_read, Err(Status::MisalignedBuffer));
        // SAFETY: as above.
        let mis_write = unsafe { zeroed_mut_slice::<u64>(misaligned, 1, 1, separated) };
        assert_eq!(mis_write, Err(Status::MisalignedBuffer));

        // SAFETY: null with nonzero length is rejected; empty null returns an empty slice.
        let null_nonzero = unsafe { admitted_slice::<u64>(ptr::null(), 1) };
        assert_eq!(null_nonzero, Err(Status::InvalidArgument));
        // SAFETY: as above.
        let null_empty = unsafe { admitted_slice::<u64>(ptr::null(), 0) };
        assert_eq!(null_empty, Ok(&[][..]));
    }

    #[test]
    fn extent_range_and_scratch_admit_enforce_isize_max_and_wrap_precedence() {
        let value = 0_u8;
        let ptr = ptr::from_ref(&value);
        let too_long = Extent::elements(ptr, usize::MAX / 2 + 1);
        assert_eq!(too_long.range(), Err(ExtentError::AddressOverflow));

        let wrapped = Scratch { ptr: ptr::without_provenance_mut(usize::MAX - 1), len: 8 };
        assert_eq!(wrapped.admit::<16>(8), Err(Status::InvalidArgument));

        let empty = Scratch { ptr: ptr::null_mut(), len: 0 };
        assert_eq!(empty.admit::<16>(8), Err(Status::InsufficientScratch));
    }
}
