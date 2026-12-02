//! The SCALE byte-sequence, string and fixed-element sequence exports.

use core::ptr::{self, NonNull};

use scale::compact;
#[cfg(target_endian = "big")]
use scale::primitive::Primitive;
use scale::sequence::{self, ElementsError, StrError};

use crate::admission;
use crate::range::{Extent, Separated, SingleCheck};
use crate::slice::{MutSlice, Slice, UnalignedElements, UnalignedOutput};
use crate::status::Status;

/// Defines a `#[repr(C)]` read-only and mutable slice pair for one sequence element type.
macro_rules! typed_slices {
    ($($slice:ident, $mut_slice:ident, $kind:ty;)*) => {$(
        /// Read-only elements a caller lends for one call.
        #[derive(Debug, Clone, Copy)]
        #[repr(C)]
        pub struct $slice {
            /// First element, or null when `len` is zero.
            pub ptr: *const $kind,
            /// Number of elements.
            pub len: usize,
        }

        /// Writable elements a caller lends for one call.
        #[derive(Debug, Clone, Copy)]
        #[repr(C)]
        pub struct $mut_slice {
            /// First element, or null when `len` is zero.
            pub ptr: *mut $kind,
            /// Number of elements.
            pub len: usize,
        }

        const _: () = assert!(
            size_of::<$slice>() == 2 * size_of::<usize>()
                && align_of::<$slice>() == align_of::<usize>()
                && size_of::<$mut_slice>() == 2 * size_of::<usize>()
                && align_of::<$mut_slice>() == align_of::<usize>(),
            "typed slices cross as a pointer and a length",
        );
    )*};
}

typed_slices! {
    BoolSlice, BoolMutSlice, u8;
    U16Slice, U16MutSlice, u16;
    U32Slice, U32MutSlice, u32;
    U64Slice, U64MutSlice, u64;
    U128Slice, U128MutSlice, crate::scale::U128;
    U256Slice, U256MutSlice, crate::scale::U256;
    I8Slice, I8MutSlice, i8;
    I16Slice, I16MutSlice, i16;
    I32Slice, I32MutSlice, i32;
    I64Slice, I64MutSlice, i64;
    I128Slice, I128MutSlice, crate::scale::I128;
    I256Slice, I256MutSlice, crate::scale::I256;
}

/// Defines encoder and decoder exports for fixed-width element sequences whose memory layout is
/// identical to their wire form on all endiannesses (`i8`, `U128`, `I128`, `U256`, `I256`).
macro_rules! byte_sequence_exports {
    ($($encode:ident, $decode:ident, $slice:ty, $mut_slice:ty, $elem:ty;)*) => {$(
        /// Encodes `values` with their compact length.
        ///
        /// # Safety
        ///
        /// `values` addresses readable elements; `out` describes writable caller memory
        /// and `out_written`, when not null, is valid for a write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $encode(
            values: $slice,
            output: MutSlice,
            out_written: Option<NonNull<usize>>,
        ) -> Status {
            // SAFETY: the element's in-memory bytes are its wire form; the caller's guarantees
            // pass on.
            unsafe {
                encode_raw_sequence(
                    values.ptr.cast::<u8>(),
                    values.len,
                    size_of::<$elem>(),
                    output,
                    out_written,
                )
            }
        }

        /// Decodes a length-prefixed sequence from the front of `encoded` into `out_values`.
        ///
        /// # Safety
        ///
        /// `encoded` describes readable caller memory; `out_values` addresses writable
        /// elements; `out_length` and `out_consumed`, when not null, are valid for a write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $decode(
            encoded: Slice,
            out_values: $mut_slice,
            out_length: Option<NonNull<usize>>,
            out_consumed: Option<NonNull<usize>>,
        ) -> Status {
            // SAFETY: the element's in-memory bytes are its wire form; the caller's guarantees
            // pass on.
            unsafe {
                decode_raw_sequence(
                    encoded,
                    out_values.ptr.cast::<u8>(),
                    out_values.len,
                    size_of::<$elem>(),
                    Counts { length: out_length, consumed: out_consumed },
                )
            }
        }
    )*};
}

/// Defines encoder and decoder exports for native-endian multi-byte integer sequences
/// (`u16`/`i16`, `u32`/`i32`, `u64`/`i64`).
///
/// Signed carriers cast to their unsigned twin: two's-complement wire layout is identical on both
/// little-endian and big-endian targets. On little-endian, memory matches the wire layout directly
/// and every width shares [`encode_raw_sequence`] and [`decode_raw_sequence`].
macro_rules! integer_sequence_exports {
    ($($encode:ident, $decode:ident, $slice:ty, $mut_slice:ty, $unsigned:ty;)*) => {$(
        /// Encodes `values` with their compact length.
        ///
        /// # Safety
        ///
        /// `values` addresses readable elements; `out` describes writable caller memory
        /// and `out_written`, when not null, is valid for a write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $encode(
            values: $slice,
            output: MutSlice,
            out_written: Option<NonNull<usize>>,
        ) -> Status {
            #[cfg(target_endian = "little")]
            {
                // SAFETY: on little-endian, native integer bytes are their wire form; the caller's
                // guarantees pass on.
                unsafe {
                    encode_raw_sequence(
                        values.ptr.cast::<u8>(),
                        values.len,
                        size_of::<$unsigned>(),
                        output,
                        out_written,
                    )
                }
            }
            #[cfg(target_endian = "big")]
            {
                // SAFETY: signed and unsigned integers of the same width share identical wire
                // bytes; the caller's guarantees pass on.
                unsafe {
                    encode_swapped_sequence::<$unsigned>(
                        values.ptr.cast::<$unsigned>(),
                        values.len,
                        output,
                        out_written,
                    )
                }
            }
        }

        /// Decodes a length-prefixed sequence from the front of `encoded` into `out_values`.
        ///
        /// # Safety
        ///
        /// `encoded` describes readable caller memory; `out_values` addresses writable
        /// elements; `out_length` and `out_consumed`, when not null, are valid for a write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $decode(
            encoded: Slice,
            out_values: $mut_slice,
            out_length: Option<NonNull<usize>>,
            out_consumed: Option<NonNull<usize>>,
        ) -> Status {
            #[cfg(target_endian = "little")]
            {
                // SAFETY: on little-endian, native integer bytes are their wire form; the caller's
                // guarantees pass on.
                unsafe {
                    decode_raw_sequence(
                        encoded,
                        out_values.ptr.cast::<u8>(),
                        out_values.len,
                        size_of::<$unsigned>(),
                        Counts { length: out_length, consumed: out_consumed },
                    )
                }
            }
            #[cfg(target_endian = "big")]
            {
                // SAFETY: signed and unsigned integers of the same width share identical wire
                // bytes; the caller's guarantees pass on.
                unsafe {
                    decode_swapped_sequence::<$unsigned>(
                        encoded,
                        out_values.ptr.cast::<$unsigned>(),
                        out_values.len,
                        Counts { length: out_length, consumed: out_consumed },
                    )
                }
            }
        }
    )*};
}

/// The out-parameters a sequence decoder reports its counts through.
#[derive(Debug, Clone, Copy)]
struct Counts {
    /// Receives the number of elements, or the capacity required.
    length: Option<NonNull<usize>>,
    /// Receives the number of bytes consumed.
    consumed: Option<NonNull<usize>>,
}

/// Maps a validated sequence error to its C API status.
const fn elements_failure(failure: ElementsError) -> Status {
    match failure {
        ElementsError::InvalidElement { index: _ } => Status::ScaleMalformed,
        ElementsError::MalformedSequence(sequence) => crate::scale::sequence_failure(sequence),
    }
}

/// Writes the compact length prefix for `length` elements followed by `payload` directly into
/// `out`, reporting the required size through `out_written` without touching `out` when `out` is
/// too short.
///
/// # Safety
///
/// `out` and `out_written` are admitted by `separated` and valid for writes.
// reason: 1 shared raw-sequence writer collapses 12 integer sequence encode exports on Cortex-M33.
#[inline(never)]
unsafe fn write_raw_sequence(
    length: usize,
    payload: &[u8],
    output: MutSlice,
    out_written: NonNull<usize>,
    separated: Separated,
) -> Status {
    let Ok(wire_length) = u32::try_from(length) else { return Status::InvalidArgument };
    let mut prefix = [0_u8; compact::MAX_ENCODED_BYTES];
    let Ok(prefix_len) = compact::encode_into(u128::from(wire_length), &mut prefix) else {
        return Status::InvalidArgument;
    };
    let Some(size) = prefix_len.checked_add(payload.len()) else {
        return Status::InvalidArgument;
    };
    if let Err(failure) = output.extent().range() {
        return Status::extent(failure);
    }
    if output.len < size {
        // SAFETY: the pointer is admitted, and the caller guarantees it is valid for a write.
        unsafe { admission::put(out_written, size) };
        return Status::OutputTooSmall;
    }
    let Separated { .. } = separated;
    // SAFETY: `separated` admitted `out` disjoint from `payload` and `out_written` with
    // `out.len >= prefix_len + payload.len()`; `prefix_len >= 1`, so `out.ptr` is non-null.
    unsafe { ptr::copy_nonoverlapping(prefix.as_ptr(), output.ptr, prefix_len) };
    if !payload.is_empty() {
        // SAFETY: `out` holds `prefix_len + payload.len()` writable bytes separated from `payload`.
        unsafe {
            ptr::copy_nonoverlapping(
                payload.as_ptr(),
                output.ptr.wrapping_add(prefix_len),
                payload.len(),
            );
        }
    }
    // SAFETY: the pointer is admitted, and the caller guarantees it is valid for a write.
    unsafe { admission::put(out_written, size) };
    Status::Ok
}

/// Encodes `length` elements whose wire layout matches their in-memory bytes (`elem_bytes` each).
///
/// # Safety
///
/// `values` addresses `length * elem_bytes` readable bytes at any alignment; `out` describes
/// writable caller memory and `out_written`, when not null, is valid for a write.
// reason: 1 shared raw-sequence encoder collapses 12 integer sequence encode exports on Cortex-M33.
#[inline(never)]
unsafe fn encode_raw_sequence(
    values: *const u8,
    length: usize,
    elem_bytes: usize,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    let separated = match admission::separate(
        [output.extent(), Extent::pointee(out_written)],
        [Extent::elements(values, length.saturating_mul(elem_bytes))],
    ) {
        Ok(separated) => separated,
        Err(status) => return status,
    };
    let out_written = match admission::admitted(out_written) {
        Ok(out_written) => out_written,
        Err(status) => return status,
    };
    let Some(payload_bytes) = length.checked_mul(elem_bytes) else {
        return Status::InvalidArgument;
    };
    // SAFETY: the caller guarantees `values` addresses `payload_bytes` readable bytes.
    let payload = match unsafe { admission::input(Slice { ptr: values, len: payload_bytes }) } {
        Ok(payload) => payload,
        Err(status) => return status,
    };
    // SAFETY: `separated` admits `out` and `out_written` disjoint from `payload`.
    unsafe { write_raw_sequence(length, payload, output, out_written, separated) }
}

/// Decodes a sequence of `elem_bytes`-wide elements whose wire layout matches their in-memory
/// bytes via one bulk copy.
///
/// # Safety
///
/// `encoded` describes readable caller memory; `out_values` addresses `capacity * elem_bytes`
/// writable bytes at any alignment; `counts` pointers, when not null, are valid for writes.
// reason: 1 shared raw-sequence decoder collapses 12 integer sequence decode exports on Cortex-M33.
#[inline(never)]
unsafe fn decode_raw_sequence(
    encoded: Slice,
    out_values: *mut u8,
    capacity: usize,
    elem_bytes: usize,
    counts: Counts,
) -> Status {
    let Counts { length: out_length, consumed: out_consumed } = counts;
    let writable = [
        Extent::elements(out_values.cast_const(), capacity.saturating_mul(elem_bytes)),
        Extent::pointee(out_length),
        Extent::pointee(out_consumed),
    ];
    let separated = match admission::separate(writable, [encoded.extent()]) {
        Ok(separated) => separated,
        Err(status) => return status,
    };
    // SAFETY: the caller guarantees `encoded` is valid for the call.
    let bytes = match unsafe { admission::input(encoded) } {
        Ok(bytes) => bytes,
        Err(status) => return status,
    };
    let Some(cap_bytes) = capacity.checked_mul(elem_bytes) else {
        return Status::InvalidArgument;
    };
    if let Err(failure) = (MutSlice { ptr: out_values, len: cap_bytes }).extent().range() {
        return Status::extent(failure);
    }
    let (out_length, out_consumed) =
        match (admission::admitted(out_length), admission::admitted(out_consumed)) {
            (Ok(length), Ok(consumed)) => (length, consumed),
            (Err(status), _) | (_, Err(status)) => return status,
        };
    let (raw, rest) = match sequence::decode_raw(bytes, elem_bytes) {
        Ok(decoded) => decoded,
        Err(failure) => return crate::scale::sequence_failure(failure),
    };
    let length = raw.count;
    let payload = raw.payload;
    if length > capacity {
        // SAFETY: the pointer is admitted, and the caller guarantees it is valid for a write.
        unsafe { admission::put(out_length, length) };
        return Status::OutputTooSmall;
    }
    if !payload.is_empty() {
        let Separated { .. } = separated;
        // SAFETY: `separated` admitted `out_values` disjoint from `encoded` with capacity for
        // `payload.len() == length * elem_bytes` bytes.
        unsafe { ptr::copy_nonoverlapping(payload.as_ptr(), out_values, payload.len()) };
    }
    // SAFETY: both out-parameters are admitted, and the caller guarantees they are valid.
    unsafe { admission::put(out_length, length) };
    // SAFETY: as above.
    unsafe { admission::put(out_consumed, bytes.len().saturating_sub(rest.len())) };
    Status::Ok
}

/// Encodes `values` into `out` when native endianness differs from little-endian wire order.
///
/// # Safety
///
/// As [`encode_raw_sequence`], for elements of type `T`.
#[cfg(target_endian = "big")]
unsafe fn encode_swapped_sequence<T: Primitive>(
    values: *const T,
    length: usize,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    let separated = match admission::separate(
        [output.extent(), Extent::pointee(out_written)],
        [Extent::elements(values, length)],
    ) {
        Ok(separated) => separated,
        Err(status) => return status,
    };
    let out_written = match admission::admitted(out_written) {
        Ok(out_written) => out_written,
        Err(status) => return status,
    };
    // SAFETY: the caller guarantees `values` addresses `length` readable elements.
    let elements = match unsafe { UnalignedElements::try_new(values, length) } {
        Ok(elements) => elements,
        Err(failure) => return Status::extent(failure),
    };
    let Ok(size) = sequence::byte_len::<T>(length) else { return Status::InvalidArgument };
    // SAFETY: `separated` admits `out` and `out_written` disjoint from `values`.
    unsafe {
        crate::scale::encode_with(output, out_written, size, separated, |target| {
            sequence::encode_into(elements, target).ok()
        })
    }
}

/// Decodes a sequence into `out_values` when native endianness differs from little-endian wire
/// order.
///
/// # Safety
///
/// As [`decode_raw_sequence`], for elements of type `T`.
#[cfg(target_endian = "big")]
unsafe fn decode_swapped_sequence<T: Primitive>(
    encoded: Slice,
    out_values: *mut T,
    capacity: usize,
    counts: Counts,
) -> Status {
    let Counts { length: out_length, consumed: out_consumed } = counts;
    let writable = [
        Extent::elements(out_values.cast_const(), capacity),
        Extent::pointee(out_length),
        Extent::pointee(out_consumed),
    ];
    let separated = match admission::separate(writable, [encoded.extent()]) {
        Ok(separated) => separated,
        Err(status) => return status,
    };
    // SAFETY: the caller guarantees `encoded` is valid for the call.
    let bytes = match unsafe { admission::input(encoded) } {
        Ok(bytes) => bytes,
        Err(status) => return status,
    };
    // SAFETY: the caller guarantees `out_values` addresses `capacity` writable elements.
    let slots = match unsafe { UnalignedOutput::try_new(out_values, capacity, separated) } {
        Ok(slots) => slots,
        Err(failure) => return Status::extent(failure),
    };
    let (out_length, out_consumed) =
        match (admission::admitted(out_length), admission::admitted(out_consumed)) {
            (Ok(length), Ok(consumed)) => (length, consumed),
            (Err(status), _) | (_, Err(status)) => return status,
        };
    let (elements, rest) = match sequence::decode::<T>(bytes) {
        Ok(decoded) => decoded,
        Err(failure) => return crate::scale::sequence_failure(failure),
    };
    let length = elements.len();
    if length > slots.capacity() {
        // SAFETY: the pointer is admitted, and the caller guarantees it is valid for a write.
        unsafe { admission::put(out_length, length) };
        return Status::OutputTooSmall;
    }
    let written = slots.write(elements);
    // SAFETY: both out-parameters are admitted, and the caller guarantees they are valid.
    unsafe { admission::put(out_length, written) };
    // SAFETY: as above.
    unsafe { admission::put(out_consumed, bytes.len().saturating_sub(rest.len())) };
    Status::Ok
}

/// Converts a helper [`Status`] into a [`Result`] for `?` callers.
fn status_result(status: Status) -> Result<(), Status> {
    if status == Status::Ok { Ok(()) } else { Err(status) }
}

/// Encodes UTF-8 `value` as a SCALE string, checking output capacity before UTF-8 validation.
///
/// # Safety
///
/// `value` describes readable caller memory, `output` writable caller memory, and `output_written`,
/// when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_scale_string_encode(
    value: Slice,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { string_encode(value, output, output_written) })
}

/// [`bittensor_metal_scale_string_encode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_scale_string_encode`].
unsafe fn string_encode(
    value: Slice,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let separated =
        admission::separate([output.extent(), Extent::pointee(output_written)], [value.extent()])?;
    // SAFETY: the caller guarantees `value` is valid for the call.
    let payload = unsafe { admission::input(value) }?;
    let output_written = admission::admitted(output_written)?;
    let Ok(size) = sequence::byte_len::<u8>(payload.len()) else {
        return Err(Status::InvalidArgument);
    };
    let _: Option<_> = output.extent().range().map_err(Status::extent)?;
    if output.len < size {
        // SAFETY: the pointer is admitted, and the caller guarantees it is valid for a write.
        unsafe { admission::put(output_written, size) };
        return Err(Status::OutputTooSmall);
    }
    if sequence::validate_str(payload).is_err() {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: `separated` admits `output` and `output_written` disjoint from `payload`.
    status_result(unsafe {
        write_raw_sequence(payload.len(), payload, output, output_written, separated)
    })
}

/// Encodes `value` as a SCALE byte sequence.
///
/// # Safety
///
/// `value` describes readable caller memory, `output` writable caller memory, and `output_written`,
/// when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_scale_bytes_encode(
    value: Slice,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { bytes_encode(value, output, output_written) })
}

/// [`bittensor_metal_scale_bytes_encode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_scale_bytes_encode`].
unsafe fn bytes_encode(
    value: Slice,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    // SAFETY: the caller's guarantees pass on unchanged.
    status_result(unsafe { encode_raw_sequence(value.ptr, value.len, 1, output, output_written) })
}

/// Decodes a byte sequence with `decode` into a slice of `encoded` via a `BittensorMetalSlice`
/// out-parameter.
///
/// # Safety
///
/// `encoded` describes readable caller memory; `output_value` and `output_consumed`, when not null,
/// are valid for a write.
unsafe fn decode_slice<F: FnOnce(&[u8]) -> Result<(Slice, &[u8]), Status>>(
    encoded: Slice,
    output_value: Option<NonNull<Slice>>,
    output_consumed: Option<NonNull<usize>>,
    decode: F,
) -> Result<(), Status> {
    let value_ext = Extent::pointee(output_value);
    let consumed_ext = Extent::pointee(output_consumed);
    let encoded_ext = encoded.extent();
    let _: SingleCheck = SingleCheck::new(value_ext)
        .and_then(|check| check.without(consumed_ext))
        .and_then(|check| check.without(encoded_ext))
        .map_err(Status::ranges)?;
    let _: SingleCheck = SingleCheck::new(consumed_ext)
        .and_then(|check| check.without(encoded_ext))
        .map_err(Status::ranges)?;
    let output_value = admission::admitted_struct(output_value)?;
    // SAFETY: the caller's guarantees pass on, and the buffers are admitted.
    status_result(unsafe {
        crate::scale::decode_with(encoded, Some(output_value), output_consumed, decode)
    })
}

/// Decodes a SCALE string from the front of `encoded`, lending its UTF-8 bytes from `encoded`.
///
/// # Safety
///
/// `encoded` describes readable caller memory; `output_value` and `output_consumed`, when not null,
/// are valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_scale_string_decode(
    encoded: Slice,
    output_value: Option<NonNull<Slice>>,
    output_consumed: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on.
    Status::from_result(unsafe { decode_slice(encoded, output_value, output_consumed, lent_str) })
}

/// Decodes a SCALE byte sequence from the front of `encoded`, lending its bytes from `encoded`.
///
/// # Safety
///
/// `encoded` describes readable caller memory; `output_value` and `output_consumed`, when not null,
/// are valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_scale_bytes_decode(
    encoded: Slice,
    output_value: Option<NonNull<Slice>>,
    output_consumed: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on.
    Status::from_result(unsafe { decode_slice(encoded, output_value, output_consumed, lent_bytes) })
}

/// Decodes a SCALE UTF-8 string, lending its bytes from `bytes`.
fn lent_str(bytes: &[u8]) -> Result<(Slice, &[u8]), Status> {
    let (text, rest) = sequence::decode_str(bytes).map_err(|failure| match failure {
        StrError::MalformedSequence(sequence) => crate::scale::sequence_failure(sequence),
        StrError::MalformedUtf8 => Status::ScaleMalformed,
    })?;
    Ok((Slice { ptr: text.as_ptr(), len: text.len() }, rest))
}

/// Decodes a SCALE byte sequence, lending its bytes from `bytes`.
fn lent_bytes(bytes: &[u8]) -> Result<(Slice, &[u8]), Status> {
    let (value, rest) = sequence::decode_bytes(bytes).map_err(crate::scale::sequence_failure)?;
    Ok((Slice { ptr: value.as_ptr(), len: value.len() }, rest))
}

/// Encodes `values` (bytes of `0` or `1`) with their compact length.
///
/// # Safety
///
/// `values` addresses readable elements; `output` describes writable caller memory and
/// `output_written`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_scale_bool_sequence_encode(
    values: BoolSlice,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { bool_sequence_encode(values, output, output_written) })
}

/// [`bittensor_metal_scale_bool_sequence_encode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_scale_bool_sequence_encode`].
unsafe fn bool_sequence_encode(
    values: BoolSlice,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let separated = admission::separate(
        [output.extent(), Extent::pointee(output_written)],
        [Extent::elements(values.ptr, values.len)],
    )?;
    let output_written = admission::admitted(output_written)?;
    // SAFETY: the caller guarantees `values` addresses `values.len` readable bytes.
    let payload = unsafe { admission::input(Slice { ptr: values.ptr, len: values.len }) }?;
    if sequence::validate_bools(payload).is_err() {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: `separated` admits `output` and `output_written` disjoint from `payload`.
    status_result(unsafe {
        write_raw_sequence(payload.len(), payload, output, output_written, separated)
    })
}

/// Decodes a length-prefixed boolean sequence from the front of `encoded` into `output_values`.
///
/// # Safety
///
/// `encoded` describes readable caller memory; `output_values` addresses writable elements;
/// `output_length` and `output_consumed`, when not null, are valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_scale_bool_sequence_decode(
    encoded: Slice,
    output_values: BoolMutSlice,
    output_length: Option<NonNull<usize>>,
    output_consumed: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        bool_sequence_decode(encoded, output_values, output_length, output_consumed)
    })
}

/// [`bittensor_metal_scale_bool_sequence_decode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_scale_bool_sequence_decode`].
unsafe fn bool_sequence_decode(
    encoded: Slice,
    output_values: BoolMutSlice,
    output_length: Option<NonNull<usize>>,
    output_consumed: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let writable = [
        Extent::elements(output_values.ptr.cast_const(), output_values.len),
        Extent::pointee(output_length),
        Extent::pointee(output_consumed),
    ];
    let separated = admission::separate(writable, [encoded.extent()])?;
    // SAFETY: the caller guarantees `encoded` is valid for the call.
    let bytes = unsafe { admission::input(encoded) }?;
    let _: Option<_> = (MutSlice { ptr: output_values.ptr, len: output_values.len })
        .extent()
        .range()
        .map_err(Status::extent)?;
    let output_length = admission::admitted(output_length)?;
    let output_consumed = admission::admitted(output_consumed)?;
    let (elements, rest) = sequence::decode_bools(bytes).map_err(elements_failure)?;
    let payload = elements.wires().as_flattened();
    if payload.len() > output_values.len {
        // SAFETY: the pointer is admitted, and the caller guarantees it is valid for a write.
        unsafe { admission::put(output_length, payload.len()) };
        return Err(Status::OutputTooSmall);
    }
    if !payload.is_empty() {
        let Separated { .. } = separated;
        // SAFETY: `separated` admitted `output_values` disjoint from `encoded` with capacity for
        // `payload.len()` bytes.
        unsafe { ptr::copy_nonoverlapping(payload.as_ptr(), output_values.ptr, payload.len()) };
    }
    // SAFETY: both out-parameters are admitted, and the caller guarantees they are valid.
    unsafe { admission::put(output_length, payload.len()) };
    // SAFETY: as above.
    unsafe { admission::put(output_consumed, bytes.len().saturating_sub(rest.len())) };
    Ok(())
}

/// Encodes `values` (Unicode scalar values as `u32`) with their compact length.
///
/// # Safety
///
/// `values` addresses readable elements; `output` describes writable caller memory and
/// `output_written`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_scale_char_sequence_encode(
    values: U32Slice,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { char_sequence_encode(values, output, output_written) })
}

/// [`bittensor_metal_scale_char_sequence_encode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_scale_char_sequence_encode`].
unsafe fn char_sequence_encode(
    values: U32Slice,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let separated = admission::separate(
        [output.extent(), Extent::pointee(output_written)],
        [Extent::elements(values.ptr, values.len)],
    )?;
    let output_written = admission::admitted(output_written)?;
    // SAFETY: the caller guarantees `values` addresses `values.len` readable elements.
    let checked =
        unsafe { UnalignedElements::try_new(values.ptr, values.len) }.map_err(Status::extent)?;
    if sequence::validate_chars(checked).is_err() {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: `values` was validated and `separated` admits `output` and `output_written` disjoint from `values`.
    status_result(unsafe { write_validated_chars(values, output, output_written, separated) })
}

/// Writes an already-validated Unicode scalar sequence to `output` on little-endian targets.
///
/// # Safety
///
/// `values` was admitted as `values.len` readable `u32` scalars; `separated` admits `output` and
/// `output_written` disjoint from `values`.
#[cfg(target_endian = "little")]
unsafe fn write_validated_chars(
    values: U32Slice,
    output: MutSlice,
    output_written: NonNull<usize>,
    separated: Separated,
) -> Status {
    let Some(payload_bytes) = values.len.checked_mul(size_of::<u32>()) else {
        return Status::InvalidArgument;
    };
    // SAFETY: `UnalignedElements::try_new` already admitted `payload_bytes` readable bytes.
    let payload = match unsafe {
        admission::input(Slice { ptr: values.ptr.cast::<u8>(), len: payload_bytes })
    } {
        Ok(payload) => payload,
        Err(status) => return status,
    };
    // SAFETY: `separated` admits `output` and `output_written` disjoint from `payload`.
    unsafe { write_raw_sequence(values.len, payload, output, output_written, separated) }
}

/// Writes an already-validated Unicode scalar sequence to `output` on big-endian targets.
///
/// # Safety
///
/// `values` was admitted as `values.len` readable `u32` scalars; `separated` admits `output` and
/// `output_written` disjoint from `values`.
#[cfg(target_endian = "big")]
unsafe fn write_validated_chars(
    values: U32Slice,
    output: MutSlice,
    output_written: NonNull<usize>,
    separated: Separated,
) -> Status {
    // SAFETY: a second pass over the same admitted elements.
    let Ok(elements) = (unsafe { UnalignedElements::try_new(values.ptr, values.len) }) else {
        return Status::InvalidArgument;
    };
    let Ok(size) = sequence::byte_len::<u32>(values.len) else {
        return Status::InvalidArgument;
    };
    // SAFETY: `separated` admits `output` and `output_written` disjoint from `values`.
    unsafe {
        crate::scale::encode_with(output, output_written, size, separated, |target| {
            sequence::encode_into(elements, target).ok()
        })
    }
}

/// Decodes a length-prefixed Unicode scalar sequence from the front of `encoded` into `out_values`.
///
/// # Safety
///
/// `encoded` describes readable caller memory; `out_values` addresses writable elements;
/// `out_length` and `out_consumed`, when not null, are valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_scale_char_sequence_decode(
    encoded: Slice,
    output_values: U32MutSlice,
    output_length: Option<NonNull<usize>>,
    output_consumed: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        char_sequence_decode(encoded, output_values, output_length, output_consumed)
    })
}

/// [`bittensor_metal_scale_char_sequence_decode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_scale_char_sequence_decode`].
unsafe fn char_sequence_decode(
    encoded: Slice,
    output_values: U32MutSlice,
    output_length: Option<NonNull<usize>>,
    output_consumed: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let writable = [
        Extent::elements(output_values.ptr.cast_const(), output_values.len),
        Extent::pointee(output_length),
        Extent::pointee(output_consumed),
    ];
    let separated = admission::separate(writable, [encoded.extent()])?;
    // SAFETY: the caller guarantees `encoded` is valid for the call.
    let bytes = unsafe { admission::input(encoded) }?;
    // SAFETY: the caller guarantees `output_values` addresses `output_values.len` writable scalars.
    let slots =
        unsafe { UnalignedOutput::try_new(output_values.ptr, output_values.len, separated) }
            .map_err(Status::extent)?;
    let output_length = admission::admitted(output_length)?;
    let output_consumed = admission::admitted(output_consumed)?;
    let (mut elements, rest) = sequence::decode_chars(bytes).map_err(elements_failure)?;
    let length = elements.len();
    if length > slots.capacity() {
        // SAFETY: the pointer is admitted, and the caller guarantees it is valid for a write.
        unsafe { admission::put(output_length, length) };
        return Err(Status::OutputTooSmall);
    }
    copy_decoded_chars(&mut elements, slots);
    // SAFETY: both out-parameters are admitted, and the caller guarantees they are valid.
    unsafe { admission::put(output_length, length) };
    // SAFETY: as above.
    unsafe { admission::put(output_consumed, bytes.len().saturating_sub(rest.len())) };
    Ok(())
}

/// Copies decoded Unicode scalars into `slots` on little-endian targets.
#[cfg(target_endian = "little")]
#[expect(clippy::needless_pass_by_ref_mut, reason = "big-endian counterpart iterates elements")]
fn copy_decoded_chars(elements: &mut sequence::Elements<'_, u32>, slots: UnalignedOutput<'_, u32>) {
    let payload = elements.wires().as_flattened();
    let target = slots.into_mut_ptr().cast::<u8>();
    if !payload.is_empty() {
        // SAFETY: `slots` was admitted disjoint from `encoded` with capacity for
        // `payload.len() == elements.len() * 4` bytes; on little-endian, `u32` matches its wire form.
        unsafe { ptr::copy_nonoverlapping(payload.as_ptr(), target, payload.len()) };
    }
}

/// Writes decoded Unicode scalars into `slots` on big-endian targets.
#[cfg(target_endian = "big")]
fn copy_decoded_chars(elements: &mut sequence::Elements<'_, u32>, slots: UnalignedOutput<'_, u32>) {
    let _: usize = slots.write(elements);
}

byte_sequence_exports! {
    bittensor_metal_scale_i8_sequence_encode, bittensor_metal_scale_i8_sequence_decode, I8Slice, I8MutSlice, i8;
    bittensor_metal_scale_u128_sequence_encode, bittensor_metal_scale_u128_sequence_decode, U128Slice, U128MutSlice, crate::scale::U128;
    bittensor_metal_scale_i128_sequence_encode, bittensor_metal_scale_i128_sequence_decode, I128Slice, I128MutSlice, crate::scale::I128;
    bittensor_metal_scale_u256_sequence_encode, bittensor_metal_scale_u256_sequence_decode, U256Slice, U256MutSlice, crate::scale::U256;
    bittensor_metal_scale_i256_sequence_encode, bittensor_metal_scale_i256_sequence_decode, I256Slice, I256MutSlice, crate::scale::I256;
}

integer_sequence_exports! {
    bittensor_metal_scale_u16_sequence_encode, bittensor_metal_scale_u16_sequence_decode, U16Slice, U16MutSlice, u16;
    bittensor_metal_scale_u32_sequence_encode, bittensor_metal_scale_u32_sequence_decode, U32Slice, U32MutSlice, u32;
    bittensor_metal_scale_u64_sequence_encode, bittensor_metal_scale_u64_sequence_decode, U64Slice, U64MutSlice, u64;
    bittensor_metal_scale_i16_sequence_encode, bittensor_metal_scale_i16_sequence_decode, I16Slice, I16MutSlice, u16;
    bittensor_metal_scale_i32_sequence_encode, bittensor_metal_scale_i32_sequence_decode, I32Slice, I32MutSlice, u32;
    bittensor_metal_scale_i64_sequence_encode, bittensor_metal_scale_i64_sequence_decode, I64Slice, I64MutSlice, u64;
}
