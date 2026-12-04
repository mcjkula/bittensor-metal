//! Admission and statuses of decoded outputs.

pub mod option_u32;
pub mod option_u64;

use core::ptr::NonNull;

use c::range::{self, Extent};
use c::slice::{self, Slice};
use c::status::Status;
use runtime_interface::fixed::{DecodeError, DecodedUnit};
use runtime_interface::sequence::output::SequenceError;

/// Maps a decoding failure to the frozen C status.
pub(crate) const fn status(failure: DecodeError) -> Status {
    match failure {
        DecodeError::Compact(_)
        | DecodeError::InvalidBool
        | DecodeError::InvalidChar
        | DecodeError::InvalidTag
        | DecodeError::InvalidUtf8
        | DecodeError::Metadata(_)
        | DecodeError::Primitive(_)
        | DecodeError::UnexpectedTrailingBytes => Status::RuntimeDecodeMalformed,
    }
}

/// Maps an invalid SCALE sequence to the frozen ABI.
pub(crate) const fn sequence_status(failure: SequenceError) -> Status {
    match failure {
        SequenceError::Bytes(_)
        | SequenceError::Length(_)
        | SequenceError::UnexpectedTrailingBytes
        | SequenceError::Value(_)
        | SequenceError::Item(_) => Status::RuntimeDecodeMalformed,
    }
}

/// Admits the disjoint extents, reads the encoding and publishes the decoded value.
///
/// # Safety
///
/// The non-null, nonempty input is readable and remains stable. The admitted output has
/// storage for one writable value.
pub(crate) unsafe fn read_output<T, F: FnOnce(&[u8]) -> Result<T, Status>>(
    encoded: Slice,
    output: NonNull<T>,
    read: F,
) -> Result<(), Status> {
    let _ = range::admit([Extent::pointee(Some(output))], [encoded.extent()])
        .map_err(Status::ranges)?;
    // SAFETY: the caller lends initialized input, and the ranges are disjoint.
    let input = unsafe { encoded.bytes() }.map_err(Status::extent)?;
    let value = read(input)?;
    // SAFETY: the caller lends the admitted destination, separate from the input.
    unsafe { output.write_unaligned(value) };
    Ok(())
}

/// Decodes the fixed output after pointer admission.
///
/// # Safety
///
/// The caller lends readable input and the admitted writable output.
unsafe fn read_fixed<T, F: FnOnce(&[u8]) -> Result<T, DecodeError>>(
    encoded: Slice,
    output: NonNull<T>,
    read: F,
) -> Result<(), Status> {
    // SAFETY: the caller lends the input and admitted output.
    unsafe { read_output(encoded, output, |input| read(input).map_err(status)) }
}

/// Admits an unaligned scalar destination and decodes the full encoding.
///
/// # Safety
///
/// The non-null, nonempty input is readable and remains stable. A non-null destination
/// has storage for one writable value.
pub(crate) unsafe fn read_scalar<T, F: FnOnce(&[u8]) -> Result<T, DecodeError>>(
    encoded: Slice,
    destination: Option<NonNull<T>>,
    read: F,
) -> Result<(), Status> {
    let output = slice::unaligned(destination).map_err(Status::pointer)?;
    // SAFETY: the input is borrowed from the caller and the destination is admitted.
    unsafe { read_fixed(encoded, output, read) }
}

/// Admits a fixed C layout and decodes the full encoding.
///
/// # Safety
///
/// The non-null, nonempty input is readable and remains stable. A non-null destination
/// has storage for one writable layout.
pub(crate) unsafe fn read_layout<T, F: FnOnce(&[u8]) -> Result<T, DecodeError>>(
    encoded: Slice,
    destination: Option<NonNull<T>>,
    read: F,
) -> Result<(), Status> {
    let output = slice::aligned(destination).map_err(|_failure| Status::InvalidArgument)?;
    // SAFETY: the input is borrowed from the caller and the aligned destination is admitted.
    unsafe { read_fixed(encoded, output, read) }
}

/// Admits a stored encoding and decodes its unit value.
///
/// # Safety
///
/// The non-null, nonempty input is valid for reads and remains stable.
pub(crate) unsafe fn read_unit<F: FnOnce(&[u8]) -> Result<DecodedUnit, DecodeError>>(
    encoded: Slice,
    read: F,
) -> Result<(), Status> {
    // SAFETY: the caller lends initialized and stable input.
    let input = unsafe { encoded.bytes() }.map_err(Status::extent)?;
    let _ = read(input).map_err(status)?;
    Ok(())
}
