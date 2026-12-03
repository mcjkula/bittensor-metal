//! The C cursor operations common to generated sequence exports.

/// The imports used by the cursor advancement functions.
pub(crate) const ADVANCE_IMPORTS: &str = "use core::ptr::NonNull;

use c::range::{self, Extent};
use c::slice::{self, Slice};
use c::status::Status;

";

/// The C representation common to all sequence cursors.
pub(crate) const CURSOR: &str = r#"/// One decoded sequence's C cursor, tagged by its parent type index plus one.
///
/// The C header exposes the last four words as opaque storage. The pointer stays a pointer
/// when the cursor is copied.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Cursor<const TAG: usize> {
    /// Number of items in the sequence.
    length: usize,
    /// Remaining encoded bytes.
    remaining: Slice,
    /// Number of items already read.
    index: usize,
    /// The parent type's tag.
    tag: usize,
}

const _: () = assert!(
    size_of::<Cursor<0>>() == 5 * size_of::<usize>()
        && align_of::<Cursor<0>>() == align_of::<usize>()
        && core::mem::offset_of!(Cursor<0>, remaining) == size_of::<usize>()
        && core::mem::offset_of!(Cursor<0>, index) == 3 * size_of::<usize>()
        && core::mem::offset_of!(Cursor<0>, tag) == 4 * size_of::<usize>(),
    "the cursor is a length and four pointer-sized words"
);

"#;

/// The opening header of `Cursor`'s inherent impl block.
pub(crate) const IMPL_START: &str = "impl<const TAG: usize> Cursor<TAG> {\n";

/// The initial cursor of a validated view.
pub(crate) const START: &str = "    /// Opens the cursor at the start of the validated sequence.
    pub(crate) const fn start(length: usize, remaining: Slice) -> Self {
        Self { length, remaining, index: 0, tag: TAG }
    }
";

/// The initial C cursor of an existing Rust counted view.
pub(crate) const START_COUNTED: &str = "
    /// Opens a cursor over the typed view's remaining items.
    pub(crate) const fn start_counted(remaining: &(usize, &[u8])) -> Self {
        let &(length, bytes) = remaining;
        Self::start(length, Slice { ptr: bytes.as_ptr(), len: bytes.len() })
    }
";

/// The initial cursor of a borrowed byte sequence.
pub(crate) const START_BYTES: &str = "
    /// Opens a cursor over the bytes of a validated sequence.
    pub(crate) const fn start_bytes(bytes: &[u8]) -> Self {
        Self::start(bytes.len(), Slice { ptr: bytes.as_ptr(), len: bytes.len() })
    }
";

/// The shared operation that advances a cursor.
pub(crate) const ADVANCE: &str =
    "/// Admits the cursor and its destinations, decodes one item, then commits the results.
///
/// # Safety
///
/// A non-null cursor is readable and writable. The remaining bytes are valid and stable.
/// Non-null destinations are writable.
pub(crate) unsafe fn advance<
    T,
    E,
    F: FnOnce(&[u8]) -> Result<(T, &[u8]), E>,
    P: FnOnce(Option<NonNull<T>>) -> Result<NonNull<T>, slice::PointerError>,
    const TAG: usize,
>(
    cursor: Option<NonNull<Cursor<TAG>>>,
    output_item: Option<NonNull<T>>,
    output_has_item: Option<NonNull<u8>>,
    fixed_length: Option<usize>,
    admit_item: P,
    decode: F,
) -> Result<(), Status> {
    let cursor = slice::aligned(cursor).map_err(|_failure| Status::InvalidArgument)?;
    // SOUNDNESS: admission checked the extent, and the caller supplies an initialized cursor.
    let state = unsafe { cursor.read_unaligned() };
    if fixed_length.is_some_and(|length| state.length != length) {
        return Err(Status::InvalidArgument);
    }
    if state.tag != TAG || state.index > state.length {
        return Err(Status::InvalidArgument);
    }
    if state.index == state.length && state.remaining.len != 0 {
        return Err(Status::InvalidArgument);
    }
    let borrowed = state.remaining.extent();
    let _ = borrowed.range().map_err(Status::extent)?;
    let writable = [
        Extent::pointee(Some(cursor)),
        Extent::pointee(output_item),
        Extent::pointee(output_has_item),
    ];
    let _ = range::admit(writable, [borrowed]).map_err(Status::ranges)?;
    let has_item = slice::unaligned(output_has_item).map_err(|_failure| Status::InvalidArgument)?;
    let item = admit_item(output_item).map_err(|_failure| Status::InvalidArgument)?;
    // SOUNDNESS: the ranges are disjoint, and the caller lends initialized, stable bytes.
    let input = unsafe { state.remaining.bytes() }.map_err(Status::extent)?;
    if state.index == state.length {
        // SOUNDNESS: admission proved the destination separate, and the caller lends the slot.
        unsafe { has_item.write_unaligned(0) };
        return Ok(());
    }
    let (decoded, rest) = decode(input).map_err(|_failure| Status::RuntimeDecodeMalformed)?;
    let index = state.index.saturating_add(1);
    if index == state.length && !rest.is_empty() {
        return Err(Status::InvalidArgument);
    }
    let remaining = Slice { ptr: rest.as_ptr(), len: rest.len() };
    let advanced = Cursor { length: state.length, remaining, index, tag: state.tag };
    // SOUNDNESS: the three destinations are admitted and disjoint from the input and one another.
    unsafe { item.write_unaligned(decoded) };
    // SOUNDNESS: the three destinations are admitted and disjoint from the input and one another.
    unsafe { cursor.write_unaligned(advanced) };
    // SOUNDNESS: the three destinations are admitted and disjoint from the input and one another.
    unsafe { has_item.write_unaligned(1) };
    Ok(())
}

";

/// The inactive cursor bytes following an absent option tag.
pub(crate) const INACTIVE: &str =
    "    /// The initialized storage of an absent sequence, with no live cursor.
    pub(crate) const INACTIVE: Self = Self {
        length: 0,
        remaining: Slice { ptr: core::ptr::null(), len: 0 },
        index: 0,
        tag: 0,
    };

";
