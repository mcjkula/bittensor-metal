//! Admission of caller buffers and out-parameters, with the slice mirrors.

use core::marker::PhantomData;
use core::ptr::NonNull;
use core::slice;

use crate::range::{Extent, ExtentError, Range, RangeError, Separated};
use crate::status::Status;

/// Read-only bytes the caller lends for one call (`BtSlice`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Slice {
    /// First byte, or null when `len` is zero.
    pub ptr: *const u8,
    /// Number of bytes.
    pub len: usize,
}

const _: () = assert!(
    size_of::<Slice>() == 2 * size_of::<usize>() && align_of::<Slice>() == align_of::<usize>(),
    "a slice crosses as a pointer and a length",
);

/// Writable bytes the caller lends for one call (`BtMutSlice`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct MutSlice {
    /// First byte, or null when `len` is zero.
    pub ptr: *mut u8,
    /// Number of bytes.
    pub len: usize,
}

const _: () = assert!(
    size_of::<MutSlice>() == 2 * size_of::<usize>()
        && align_of::<MutSlice>() == align_of::<usize>(),
    "a mutable slice crosses as a pointer and a length",
);

/// Writable bytes a caller lends as working memory (`BtScratch`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Scratch {
    /// First byte.
    pub ptr: *mut u8,
    /// Number of bytes.
    pub len: usize,
}

const _: () = assert!(
    size_of::<Scratch>() == 2 * size_of::<usize>() && align_of::<Scratch>() == align_of::<usize>(),
    "a scratch crosses as a pointer and a length",
);

impl Scratch {
    /// The extent of the bytes, for [`crate::range::admit`].
    #[must_use]
    pub fn extent(self) -> Extent {
        Extent::elements(self.ptr.cast_const(), self.len)
    }

    /// Admits the first `BYTES` bytes as working memory aligned to `alignment`.
    pub(crate) fn admit<const BYTES: usize>(
        self,
        alignment: usize,
    ) -> Result<NonNull<[u8; BYTES]>, Status> {
        let _: Option<Range> = self.extent().range().map_err(Status::extent)?;
        if self.len < BYTES {
            return Err(Status::InsufficientScratch);
        }
        let pointer = NonNull::new(self.ptr).ok_or(Status::InvalidArgument)?;
        if !pointer.addr().get().is_multiple_of(alignment) {
            return Err(Status::MisalignedBuffer);
        }
        Ok(pointer.cast())
    }

    /// The same bytes as an output slice.
    #[must_use]
    pub const fn bytes(self) -> MutSlice {
        MutSlice { ptr: self.ptr, len: self.len }
    }
}

/// The header's `BtSliceSlice`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct SliceSlice {
    /// The first slice.
    pub ptr: *const Slice,
    /// Number of slices.
    pub len: usize,
}

/// The header's `BtOptionalSlice`: a borrowed byte slice paired with a presence flag (`0` or `1`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct OptionalSlice {
    /// Borrowed bytes when `present == 1`, or an empty slice when `present == 0`.
    pub value: Slice,
    /// `1` when present, `0` when absent.
    pub present: u8,
}

/// The header's `BtOptionalSliceMutSlice`: a mutable slice of [`OptionalSlice`] outputs.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct OptionalSliceMutSlice {
    /// First output slot.
    pub ptr: *mut OptionalSlice,
    /// Number of output slots.
    pub len: usize,
}

impl OptionalSliceMutSlice {
    /// The extent of the output slots.
    pub(crate) fn extent(self) -> Extent {
        Extent::elements(self.ptr.cast_const(), self.len)
    }
}

/// The header's `BtSizeMutSlice`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct SizeMutSlice {
    /// The first slot.
    pub ptr: *mut usize,
    /// Number of slots.
    pub len: usize,
}

/// The header's `BtByteSequenceExtent`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct ByteSequenceExtent {
    /// Number of byte strings.
    pub count: usize,
    /// Bytes of all of them together.
    pub byte_count: usize,
}

const _: () = assert!(
    size_of::<SliceSlice>() == 2 * size_of::<usize>()
        && align_of::<SliceSlice>() == align_of::<usize>()
        && size_of::<OptionalSlice>() == size_of::<Slice>() + align_of::<Slice>()
        && align_of::<OptionalSlice>() == align_of::<Slice>()
        && size_of::<OptionalSliceMutSlice>() == 2 * size_of::<usize>()
        && align_of::<OptionalSliceMutSlice>() == align_of::<usize>()
        && size_of::<SizeMutSlice>() == 2 * size_of::<usize>()
        && align_of::<SizeMutSlice>() == align_of::<usize>()
        && size_of::<ByteSequenceExtent>() == 2 * size_of::<usize>()
        && align_of::<ByteSequenceExtent>() == align_of::<usize>(),
    "slice-of-slices, optional-slice, and byte-sequence extent carriers keep their ABI layouts",
);

impl SliceSlice {
    /// The extent of the slices.
    pub(crate) fn extent(self) -> Extent {
        Extent::elements(self.ptr, self.len)
    }
}

impl SizeMutSlice {
    /// The extent of the slots.
    pub(crate) fn extent(self) -> Extent {
        Extent::elements(self.ptr.cast_const(), self.len)
    }
}

/// Reasons an out-parameter is not admitted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerError {
    /// The pointee ends past the last address.
    AddressOverflow,
    /// The pointer lacks the alignment of its pointee.
    InvalidAlignment,
    /// The pointer is null.
    MissingPointer,
}

/// Reasons a sequence of elements the caller lends is not admitted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElementsError {
    /// The elements end past the last address or span more than `isize::MAX` bytes.
    AddressOverflow,
    /// The first element lacks the alignment of its type.
    InvalidAlignment,
    /// The sequence holds elements, and its pointer is null.
    MissingPointer,
}

impl Slice {
    /// The slice that lends `bytes`, which outlive every caller.
    #[must_use]
    pub const fn lent(bytes: &'static [u8]) -> Self {
        Self { ptr: bytes.as_ptr(), len: bytes.len() }
    }

    /// The extent of the bytes, for [`crate::range::admit`].
    #[must_use]
    pub fn extent(self) -> Extent {
        Extent::elements(self.ptr, self.len)
    }

    /// The bytes the caller lends.
    ///
    /// # Safety
    ///
    /// When the length is not zero and the pointer is not null, the pointer addresses that many
    /// initialized bytes that nothing writes for `'call`.
    pub unsafe fn bytes<'call>(self) -> Result<&'call [u8], ExtentError> {
        let Some(len) = allocation(self.extent())? else { return Ok(&[]) };
        // SAFETY: the extent holds `len` bytes in `1..=isize::MAX` at a non-null address without
        // passing the last address, checked by `allocation`; `u8` needs no alignment, and the
        // caller guarantees the bytes stay initialized and unwritten for `'call`.
        Ok(unsafe { slice::from_raw_parts(self.ptr, len) })
    }
}

impl MutSlice {
    /// The extent of the bytes, for [`crate::range::admit`].
    #[must_use]
    pub fn extent(self) -> Extent {
        Extent::elements(self.ptr.cast_const(), self.len)
    }

    /// The bytes the caller lends for writing, once the call's buffers are [`Separated`].
    ///
    /// # Safety
    ///
    /// When the length is not zero and the pointer is not null, the pointer addresses that many
    /// bytes that nothing else reads or writes for `'call`.
    pub unsafe fn bytes<'call>(self, separated: Separated) -> Result<&'call mut [u8], ExtentError> {
        let Separated { .. } = separated;
        let Some(len) = allocation(self.extent())? else { return Ok(&mut []) };
        // SAFETY: the extent holds `len` bytes in `1..=isize::MAX` at a non-null address without
        // passing the last address, checked by `allocation`; `u8` needs no alignment, and the
        // caller guarantees the bytes are exclusively lent for `'call`.
        Ok(unsafe { slice::from_raw_parts_mut(self.ptr, len) })
    }

    /// Zero-initializes the first `len` bytes of `self` and returns them as an exclusive slice,
    /// once the call's buffers are [`Separated`].
    ///
    /// # Safety
    ///
    /// When `self.len` is not zero and `self.ptr` is not null, `self.ptr` addresses `self.len`
    /// writable bytes that nothing else reads or writes for `'call`.
    pub unsafe fn zeroed_prefix<'call>(
        self,
        len: usize,
        separated: Separated,
    ) -> Result<&'call mut [u8], ExtentError> {
        let Separated { .. } = separated;
        let Some(total) = allocation(self.extent())? else {
            return if len == 0 { Ok(&mut []) } else { Err(ExtentError::AddressOverflow) };
        };
        if len > total {
            return Err(ExtentError::AddressOverflow);
        }
        if len == 0 {
            return Ok(&mut []);
        }
        // SAFETY: `self` was admitted as one allocation of `total >= len` bytes at a non-null
        // address without passing the last address, and the caller guarantees exclusive write
        // access for `'call`.
        unsafe { self.ptr.write_bytes(0, len) };
        // SAFETY: the first `len` bytes are now initialized and exclusively lent for `'call`.
        Ok(unsafe { slice::from_raw_parts_mut(self.ptr, len) })
    }
}

/// Elements of `T` the caller lends at any alignment, read one at a time.
#[derive(Debug)]
pub struct UnalignedElements<'call, T> {
    /// The next element to read.
    next: *const T,
    /// Elements not yet read.
    remaining: usize,
    /// The call for which the caller lends the elements.
    call: PhantomData<&'call [T]>,
}

impl<T: Copy> UnalignedElements<'_, T> {
    /// The `count` elements at `start`.
    ///
    /// # Safety
    ///
    /// When `count` is not zero and `start` is not null, `start` addresses `count` initialized
    /// elements, at any alignment, that nothing writes for `'call`.
    pub unsafe fn try_new(start: *const T, count: usize) -> Result<Self, ExtentError> {
        let _: Option<usize> = allocation(Extent::elements(start, count))?;
        Ok(Self { next: start, remaining: count, call: PhantomData })
    }
}

impl<T: Copy> Iterator for UnalignedElements<'_, T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        self.remaining = self.remaining.checked_sub(1)?;
        // SAFETY: `new` admitted `remaining + 1` elements from `next`, which the caller lends for
        // `'call`; `read_unaligned` needs no alignment.
        let value = unsafe { self.next.read_unaligned() };
        // SAFETY: at most one past the last admitted element, inside the same allocation.
        self.next = unsafe { self.next.add(1) };
        Some(value)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl<T: Copy> ExactSizeIterator for UnalignedElements<'_, T> {}

/// Room for `capacity` elements of `T` the caller lends at any alignment.
#[derive(Debug)]
pub struct UnalignedOutput<'call, T> {
    /// The first slot.
    start: *mut T,
    /// Number of slots.
    capacity: usize,
    /// The call for which the caller lends the slots.
    call: PhantomData<&'call mut [T]>,
}

impl<T> UnalignedOutput<'_, T> {
    /// The `capacity` slots at `start`, once the call's buffers are [`Separated`].
    ///
    /// # Safety
    ///
    /// When `capacity` is not zero and `start` is not null, `start` addresses `capacity` slots,
    /// at any alignment, that nothing else reads or writes for `'call`.
    pub unsafe fn try_new(
        start: *mut T,
        capacity: usize,
        separated: Separated,
    ) -> Result<Self, ExtentError> {
        let Separated { .. } = separated;
        let _: Option<usize> = allocation(Extent::elements(start.cast_const(), capacity))?;
        Ok(Self { start, capacity, call: PhantomData })
    }

    /// Number of slots.
    #[must_use]
    pub const fn capacity(&self) -> usize {
        self.capacity
    }

    /// Writes `values` from the first slot, and returns how many it wrote; values beyond the
    /// capacity are not taken.
    pub fn write<I: Iterator<Item = T>>(self, values: I) -> usize {
        let mut written: usize = 0;
        for value in values.take(self.capacity) {
            // SAFETY: `written` is below `capacity`, and `new` admitted `capacity` slots from
            // `start` in one allocation.
            let slot = unsafe { self.start.add(written) };
            // SAFETY: `slot` is one of the admitted slots, lent exclusively for `'call`;
            // `write_unaligned` needs no alignment.
            unsafe { slot.write_unaligned(value) };
            written = written.saturating_add(1);
        }
        written
    }

    /// Consumes this admitted output and returns the raw pointer to its first slot.
    #[cfg(target_endian = "little")]
    pub(crate) const fn into_mut_ptr(self) -> *mut T {
        self.start
    }
}

/// The byte length of `extent` when its bytes can be one allocation: they end at or before the
/// last address and span at most `isize::MAX` bytes; absent when it holds none.
fn allocation(extent: Extent) -> Result<Option<usize>, ExtentError> {
    let Some(range) = extent.range()? else { return Ok(None) };
    if isize::try_from(range.len()).is_err() {
        return Err(ExtentError::AddressOverflow);
    }
    Ok(Some(range.len()))
}

/// The `count` elements of `T` at `start`, which the header aligns for `T`.
///
/// # Safety
///
/// When `count` is not zero and `start` is not null and aligned, `start` addresses `count`
/// initialized elements that nothing writes for `'call`.
pub unsafe fn elements<'call, T>(
    start: *const T,
    count: usize,
) -> Result<&'call [T], ElementsError> {
    if count == 0 {
        return Ok(&[]);
    }
    if start.is_null() {
        return Err(ElementsError::MissingPointer);
    }
    if !start.is_aligned() {
        return Err(ElementsError::InvalidAlignment);
    }
    match allocation(Extent::elements(start, count)) {
        Ok(_) => {}
        Err(ExtentError::AddressOverflow | ExtentError::MissingPointer) => {
            return Err(ElementsError::AddressOverflow);
        }
    }
    // SAFETY: `start` is not null and is aligned, the `count` elements end at or before the last
    // address and span at most `isize::MAX` bytes, checked by `allocation`, and the caller
    // guarantees they stay initialized and unwritten for `'call`.
    Ok(unsafe { slice::from_raw_parts(start, count) })
}

/// Admits an out-parameter whose type the header aligns: a struct.
pub fn aligned<T>(pointer: Option<NonNull<T>>) -> Result<NonNull<T>, PointerError> {
    let pointer = pointer.ok_or(PointerError::MissingPointer)?;
    if !pointer.is_aligned() {
        return Err(PointerError::InvalidAlignment);
    }
    match Range::try_new(pointer.addr().get(), size_of::<T>()) {
        Ok(_) => Ok(pointer),
        Err(RangeError::AddressOverflow) => Err(PointerError::AddressOverflow),
    }
}

/// Admits an unaligned (1-byte aligned) out-parameter pointer.
pub fn unaligned<T>(pointer: Option<NonNull<T>>) -> Result<NonNull<T>, PointerError> {
    let pointer = pointer.ok_or(PointerError::MissingPointer)?;
    match Range::try_new(pointer.addr().get(), size_of::<T>()) {
        Ok(_) => Ok(pointer),
        Err(RangeError::AddressOverflow) => Err(PointerError::AddressOverflow),
    }
}

#[cfg(test)]
mod tests {
    use core::num::NonZero;
    use core::ptr;

    use super::*;
    use crate::range;

    /// Evidence for a call whose only buffer is the one under test.
    fn alone() -> Separated {
        let Ok(separated) = range::admit([], []) else { panic!("no buffers never overlap") };
        separated
    }

    /// The address one byte after `addr`, never aligned for a [`Slice`] when `addr` is.
    fn next(addr: NonZero<usize>) -> NonZero<usize> {
        addr.saturating_add(1)
    }

    /// The last address aligned for a [`Slice`].
    fn last_aligned(_: NonZero<usize>) -> NonZero<usize> {
        let below = align_of::<Slice>().saturating_sub(1);
        NonZero::new(usize::MAX & !below).unwrap_or(NonZero::<usize>::MAX)
    }

    #[test]
    fn an_empty_slice_lends_no_bytes_and_ignores_its_pointer() {
        let empty = Slice { ptr: ptr::null(), len: 0 };
        // SAFETY: a zero length carries no pointer obligation.
        assert_eq!(unsafe { empty.bytes() }, Ok(&[][..]));
    }

    #[test]
    fn a_null_slice_with_a_length_is_rejected() {
        let missing = Slice { ptr: ptr::null(), len: 1 };
        // SAFETY: the function rejects the null pointer before it reads through it.
        assert_eq!(unsafe { missing.bytes() }, Err(ExtentError::MissingPointer));
    }

    #[test]
    fn a_slice_lends_exactly_its_bytes() {
        let bytes = [1_u8, 2, 3];
        let lent = Slice { ptr: bytes.as_ptr(), len: bytes.len() };
        // SAFETY: the slice describes a live array that nothing writes during the call.
        assert_eq!(unsafe { lent.bytes() }, Ok(&bytes[..]));
    }

    #[test]
    fn a_slice_longer_than_one_allocation_is_rejected() {
        let huge = Slice { ptr: ptr::without_provenance(1), len: isize::MAX.unsigned_abs() + 1 };
        // SAFETY: the function rejects the length before it reads through the pointer.
        assert_eq!(unsafe { huge.bytes() }, Err(ExtentError::AddressOverflow));
    }

    #[test]
    fn a_slice_past_the_last_address_is_rejected() {
        let wrapping = MutSlice { ptr: ptr::without_provenance_mut(usize::MAX - 3), len: 8 };
        assert_eq!(wrapping.extent().range(), Err(ExtentError::AddressOverflow));
        // SAFETY: the function rejects the interval before it writes through the pointer.
        assert_eq!(unsafe { wrapping.bytes(alone()) }, Err(ExtentError::AddressOverflow));
    }

    #[test]
    fn a_mutable_slice_lends_its_bytes_for_writing() {
        let mut bytes = [0_u8; 3];
        let lent = MutSlice { ptr: bytes.as_mut_ptr(), len: bytes.len() };
        // SAFETY: the slice describes a live array that nothing else touches during the call.
        if let Ok(written) = unsafe { lent.bytes(alone()) } {
            written.fill(7);
        }
        assert_eq!(bytes, [7; 3]);
    }

    #[test]
    fn an_empty_mutable_slice_has_no_range() {
        assert_eq!(MutSlice { ptr: ptr::null_mut(), len: 0 }.extent().range(), Ok(None));
        assert_eq!(Slice { ptr: ptr::null(), len: 0 }.extent().range(), Ok(None));
    }

    #[test]
    fn a_null_out_parameter_is_rejected() {
        assert_eq!(aligned::<Slice>(None), Err(PointerError::MissingPointer));
    }

    #[test]
    fn a_misaligned_out_parameter_is_rejected() {
        let mut backing = [Slice { ptr: ptr::null(), len: 0 }; 2];
        let misaligned = NonNull::from(&mut backing).cast::<u8>().map_addr(next);
        assert_eq!(aligned(Some(misaligned.cast::<Slice>())), Err(PointerError::InvalidAlignment));
    }

    #[test]
    fn an_out_parameter_past_the_last_address_is_rejected() {
        let last = NonNull::<Slice>::dangling().map_addr(last_aligned);
        assert_eq!(aligned(Some(last)), Err(PointerError::AddressOverflow));
    }

    #[test]
    fn scratch_is_admitted_at_its_address_and_judged_by_size_then_pointer_then_alignment() {
        let mut words = [0_u64; 2];
        let start = NonNull::from(&mut words).cast::<u8>();
        let whole = Scratch { ptr: start.as_ptr(), len: size_of::<u64>() };
        assert_eq!(whole.admit::<8>(align_of::<u64>()), Ok(start.cast()));
        let short_null = Scratch { ptr: ptr::null_mut(), len: size_of::<u32>() };
        assert_eq!(short_null.admit::<8>(align_of::<u64>()), Err(Status::InvalidArgument));
        let empty = Scratch { ptr: ptr::null_mut(), len: 0 };
        assert_eq!(empty.admit::<8>(align_of::<u64>()), Err(Status::InsufficientScratch));
        let null = Scratch { ptr: ptr::null_mut(), len: size_of::<u64>() };
        assert_eq!(null.admit::<8>(align_of::<u64>()), Err(Status::InvalidArgument));
        let misaligned = Scratch { ptr: start.map_addr(next).as_ptr(), len: size_of::<u64>() };
        assert_eq!(misaligned.admit::<8>(align_of::<u64>()), Err(Status::MisalignedBuffer));
    }

    #[test]
    fn an_empty_element_sequence_ignores_its_pointer() {
        // SAFETY: no element is read.
        let empty = unsafe { elements::<u32>(ptr::null(), 0) };
        assert_eq!(empty, Ok(&[][..]));
    }

    #[test]
    fn a_null_element_sequence_with_elements_is_rejected() {
        // SAFETY: the pointer is null, so no element is read.
        let missing = unsafe { elements::<u32>(ptr::null(), 1) };
        assert_eq!(missing, Err(ElementsError::MissingPointer));
    }

    #[test]
    fn a_misaligned_element_sequence_is_rejected() {
        let backing = [0_u32; 2];
        let misaligned = NonNull::from(&backing).cast::<u8>().map_addr(next).cast::<u32>();
        // SAFETY: the pointer is misaligned, so no element is read.
        let rejected = unsafe { elements(misaligned.as_ptr().cast_const(), 1) };
        assert_eq!(rejected, Err(ElementsError::InvalidAlignment));
    }

    #[test]
    fn an_element_sequence_past_the_last_address_is_rejected() {
        let last = ptr::without_provenance::<u32>(usize::MAX & !3);
        // SAFETY: the elements end past the last address, so none is read.
        let rejected = unsafe { elements(last, 2) };
        assert_eq!(rejected, Err(ElementsError::AddressOverflow));
    }

    #[test]
    fn an_aligned_element_sequence_is_viewed_whole() {
        let backing = [7_u32, 9];
        // SAFETY: the pointer addresses both initialized elements of `backing`.
        let viewed = unsafe { elements(backing.as_ptr(), 2) };
        assert_eq!(viewed, Ok(&backing[..]));
    }
}
