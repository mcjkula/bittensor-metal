//! The source of the `input` module of the C package.

/// The source of the `input` module of the C package, whose soundness comments carry the
/// marker `SOUNDNESS:` until it is written.
pub(crate) const C_INPUT: &str = r#"use core::fmt;
use core::ptr::NonNull;

use c::range::{self, Extent, Lending, RangesError};
use c::slice::{self, ElementsError, MutSlice};
use c::status::Status;
use runtime_interface::input::{self, Encode, EncodeError, Items, Lend};

/// A sequence of items the caller lends, as a header input lays it out.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Sequence<T> {
    /// The first item, or null when `length` is zero.
    values: *const T,
    /// The number of items.
    length: usize,
}

const _: () = assert!(
    size_of::<Sequence<u8>>() == 2 * size_of::<usize>()
        && align_of::<Sequence<u8>>() == align_of::<usize>(),
    "a sequence crosses as a pointer and a length",
);

impl<T> Sequence<T> {
    /// Admits the items, and records in `lent` the bytes they occupy.
    ///
    /// # Safety
    ///
    /// As for [`Self::items`].
    pub(crate) unsafe fn admit(&self, lent: &mut dyn Lend) -> Result<(), EncodeError> {
        // SOUNDNESS: the caller guarantees the items.
        let _: &[T] = unsafe { self.view(lent) }?;
        Ok(())
    }

    /// Returns the items, after recording in `lent` the bytes they occupy and checking
    /// their count against the SCALE wire domain.
    ///
    /// # Safety
    ///
    /// As for [`Self::items`].
    pub(crate) unsafe fn view<'call>(&self, lent: &mut dyn Lend) -> Result<&'call [T], EncodeError> {
        // SOUNDNESS: the caller guarantees the items.
        let items = unsafe { self.items() }?;
        lent.borrow(items.as_ptr().cast(), size_of_val(items))?;
        let _: usize = input::prefix_len(items.len())?;
        Ok(items)
    }

    /// Returns the items, which lend nothing more.
    ///
    /// # Safety
    ///
    /// When the length is not zero and the pointer is not null and aligned, the pointer
    /// addresses that many initialized items that nothing writes for `'call`.
    unsafe fn items<'call>(&self) -> Result<&'call [T], EncodeError> {
        // SOUNDNESS: the caller guarantees the items.
        unsafe { slice::elements(self.values, self.length) }.map_err(elements)
    }
}

/// An `Option`, as a header input lays it out: its kind, then the value of `Some`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Optional<T: Copy> {
    /// 0 for `None`, 1 for `Some`.
    kind: u8,
    /// The value of `Some`, which `None` leaves uninitialized.
    value: Present<T>,
}

/// The value of `Some`, which a C caller leaves uninitialized for `None`.
#[derive(Clone, Copy)]
#[repr(C)]
union Present<T: Copy> {
    /// The value.
    value: T,
}

const _: () = assert!(
    size_of::<Optional<u32>>() == 2 * size_of::<u32>()
        && align_of::<Optional<u32>>() == align_of::<u32>()
        && size_of::<Present<u32>>() == size_of::<u32>(),
    "an option crosses as its kind, then its value at the value's alignment",
);

impl<T: Copy> fmt::Debug for Present<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Present")
    }
}

impl<T: Copy> Optional<T> {
    /// Returns the value of `Some`, or `None`.
    ///
    /// # Safety
    ///
    /// When the kind is 1, the value is initialized.
    pub(crate) unsafe fn get(&self) -> Result<Option<&T>, EncodeError> {
        match self.kind {
            0 => Ok(None),
            // SOUNDNESS: the caller guarantees the value of `Some`.
            1 => Ok(Some(unsafe { &self.value.value })),
            _ => Err(EncodeError::InvalidValue),
        }
    }
}

impl<'call, M: Mirror> Items<M::Native<'call>> for Sequence<M> {
    fn count(&self) -> usize {
        self.length
    }

    fn item(&self, index: usize, lent: &mut dyn Lend) -> Result<M::Native<'call>, EncodeError> {
        // SOUNDNESS: a sequence is read from the input of one export, whose caller lends its items
        // for the call.
        let items: &'call [M] = unsafe { self.items() }?;
        let item = items.get(index).ok_or(EncodeError::InvalidArgument)?;
        // SOUNDNESS: as above, for the buffers the item lends.
        unsafe { item.native(lent) }
    }
}

impl<'call, T: Copy + fmt::Debug> Items<&'call [T]> for Sequence<Sequence<T>> {
    fn count(&self) -> usize {
        self.length
    }

    fn item(&self, index: usize, lent: &mut dyn Lend) -> Result<&'call [T], EncodeError> {
        // SOUNDNESS: a sequence is read from the input of one export, whose caller lends its items
        // for the call.
        let items: &'call [Sequence<T>] = unsafe { self.items() }?;
        let item = items.get(index).ok_or(EncodeError::InvalidArgument)?;
        // SOUNDNESS: as above, for the items of the item.
        unsafe { item.view(lent) }
    }
}

impl<'call, M: Mirror> Items<&'call dyn Items<M::Native<'call>>> for Sequence<Sequence<M>> {
    fn count(&self) -> usize {
        self.length
    }

    fn item(
        &self,
        index: usize,
        lent: &mut dyn Lend,
    ) -> Result<&'call dyn Items<M::Native<'call>>, EncodeError> {
        // SOUNDNESS: a sequence is read from the input of one export, whose caller lends its
        // items for the call.
        let items: &'call [Sequence<M>] = unsafe { self.items() }?;
        let item = items.get(index).ok_or(EncodeError::InvalidArgument)?;
        // SOUNDNESS: as above, for the items of the item.
        unsafe { item.admit(lent) }?;
        Ok(item)
    }
}

/// A header input, read as the input of the interface it lays out.
pub trait Mirror: Copy + fmt::Debug + 'static {
    /// The input of the interface.
    type Native<'call>: Encode + Copy + fmt::Debug
    where
        Self: 'call;

    /// Returns the input of the interface, and records in `lent` each buffer it lends, in the
    /// order the encoding reaches them.
    ///
    /// # Safety
    ///
    /// Every buffer the input lends is valid for reads of its items, which nothing writes for
    /// `'call`.
    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError>;
}

/// The lending of one export's encoding, admitted against its output and its length
/// destination.
#[derive(Debug)]
struct Lent(Lending);

impl Lend for Lent {
    fn borrow(&mut self, start: *const u8, len: usize) -> Result<(), EncodeError> {
        self.0.borrow(Extent::elements(start, len)).map_err(|failure| match failure {
            RangesError::InvalidExtent(_) => EncodeError::InvalidArgument,
            RangesError::UnexpectedOverlap => EncodeError::OverlappingRanges,
        })
    }
}

/// Writes the encoding of the header input at `input` to `output`, and its length to
/// `output_written`, preserving the C encoder admission and failure order.
///
/// # Safety
///
/// `input`, when not null, is valid for a read of one `M`, and every buffer it lends is valid
/// for reads of its items; `output` is valid for writes of its length; `output_written`, when
/// not null, is valid for a write of one `usize`; nothing else writes them during the call.
pub(crate) unsafe fn encode<M: Mirror>(
    input: Option<NonNull<M>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let input = slice::aligned(input).map_err(|_failure| Status::InvalidArgument)?;
    let written = slice::unaligned(output_written).map_err(Status::pointer)?;
    let separated = range::admit(
        [output.extent(), Extent::pointee(Some(written))],
        [Extent::pointee(Some(input))],
    )
    .map_err(Status::ranges)?;
    let none = Extent::pointee(None::<NonNull<u8>>);
    let mut lent = Lent(
        Lending::new(&[output.extent(), none], &[Extent::pointee(Some(written)), none])
            .map_err(Status::extent)?,
    );
    // SOUNDNESS: the pointer is admitted, and the caller guarantees the read.
    let mirror = unsafe { input.read() };
    // SOUNDNESS: the caller guarantees every buffer the input lends.
    let native = unsafe { mirror.native(&mut lent) }.map_err(status)?;
    let required = native.encoded_len(&mut lent).map_err(status)?;
    if output.len < required {
        // SOUNDNESS: the pointer is admitted and separated from every input, and the caller
        // guarantees the write.
        unsafe { written.write_unaligned(required) };
        return Err(Status::OutputTooSmall);
    }
    if lent.0.reaches([required, 0]) {
        return Err(Status::OverlappingRanges);
    }
    let target = MutSlice { ptr: output.ptr, len: required };
    // SOUNDNESS: the first `required` bytes of `output` hold no byte an input lends, checked
    // above, and the caller guarantees the write.
    let bytes = unsafe { target.zeroed_prefix(required, separated) }.map_err(Status::extent)?;
    let _ = native.write(bytes).map_err(status)?;
    // SOUNDNESS: as for the write of the required length above.
    unsafe { written.write_unaligned(required) };
    Ok(())
}

/// Returns the status of a failed encoding.
pub(crate) const fn status(failure: EncodeError) -> Status {
    match failure {
        EncodeError::InvalidArgument => Status::InvalidArgument,
        EncodeError::InvalidValue | EncodeError::LengthOverflow | EncodeError::NestingTooDeep => {
            Status::RuntimeEncodeMismatch
        }
        EncodeError::OutputTooSmall => Status::OutputTooSmall,
        EncodeError::OverlappingRanges => Status::OverlappingRanges,
    }
}

/// Maps a sequence that is not admitted to the failure of the encoding.
const fn elements(failure: ElementsError) -> EncodeError {
    match failure {
        ElementsError::AddressOverflow
        | ElementsError::InvalidAlignment
        | ElementsError::MissingPointer => EncodeError::InvalidArgument,
    }
}
"#;
