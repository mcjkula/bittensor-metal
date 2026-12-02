//! The SCALE exports and the mirrors of the header's wide integers.

use core::ptr::NonNull;

use scale::compact::{self, CompactError};
use scale::primitive::{self, ArrayLenError, BoolError, Primitive};
use scale::sequence::SequenceError;

use crate::admission;
use crate::range::{Extent, Range, Separated, SingleCheck};
use crate::slice::{MutSlice, Slice};
use crate::status::Status;

pub mod sequences;

/// Implements [`Primitive`] for the wide-integer mirrors, whose wire form is their bytes.
macro_rules! wide_primitive {
    ($($kind:ident;)*) => {$(
        impl Primitive for $kind {
            type Wire = [u8; size_of::<$kind>()];

            fn from_wire(wire: Self::Wire) -> Self {
                Self { bytes: wire }
            }

            fn to_wire(self) -> Self::Wire {
                self.bytes
            }

            fn split_wire(input: &[u8]) -> Option<(Self::Wire, &[u8])> {
                let (&wire, rest) = input.split_first_chunk()?;
                Some((wire, rest))
            }

            fn wires(bytes: &[u8]) -> (&[Self::Wire], &[u8]) {
                bytes.as_chunks()
            }

            fn wires_mut(bytes: &mut [u8]) -> (&mut [Self::Wire], &mut [u8]) {
                bytes.as_chunks_mut()
            }
        }
    )*};
}

/// Defines one compact decoder export for an unsigned integer type.
macro_rules! compact_decode {
    ($($name:ident, $kind:ty;)*) => {$(
        /// Decodes a canonical compact integer of this width from the front of `encoded`.
        ///
        /// # Safety
        ///
        /// `encoded` describes readable caller memory; `out_value` and `out_consumed`, when not
        /// null, are valid for a write.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            encoded: Slice,
            out_value: Option<NonNull<$kind>>,
            out_consumed: Option<NonNull<usize>>,
        ) -> Status {
            // SAFETY: the caller's guarantees pass on.
            let decoded = match unsafe {
                decode_compact_raw(
                    encoded,
                    out_value.map(NonNull::cast),
                    size_of::<$kind>(),
                    out_consumed,
                    u128::from(<$kind>::MAX),
                )
            } {
                Ok(decoded) => decoded,
                Err(status) => return status,
            };
            let Ok(narrowed) = <$kind>::try_from(decoded.value) else {
                return Status::ScaleMalformed;
            };
            // SAFETY: both out-parameters are admitted and separated from every buffer.
            unsafe { admission::put(decoded.output_value.cast::<$kind>(), narrowed) };
            // SAFETY: as above.
            unsafe { admission::put(decoded.output_consumed, decoded.consumed) };
            Status::Ok
        }
    )*};
}

/// Defines the encoder and decoder exports of one fixed-width integer type.
macro_rules! fixed_exports {
    ($($encode:ident, $decode:ident, $kind:ty;)*) => {$(
        /// Encodes `value` as its little-endian bytes.
        ///
        /// # Safety
        ///
        /// `out`, when not null, is valid for a write of the value's width.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $encode(value: $kind, output: Option<NonNull<<$kind as Primitive>::Wire>>) -> Status {
            let output = match admission::admitted(output) {
                Ok(output) => output,
                Err(status) => return status,
            };
            // SAFETY: the pointer is admitted, and the caller guarantees it is valid for a write.
            unsafe { admission::put(output, value.to_wire()) };
            Status::Ok
        }

        /// Decodes a value from its little-endian bytes.
        ///
        /// # Safety
        ///
        /// `encoded`, when not null, is valid for a read of the value's width; `out_value`, when
        /// not null, for a write of one value.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $decode(
            encoded: Option<NonNull<<$kind as Primitive>::Wire>>,
            out_value: Option<NonNull<$kind>>,
        ) -> Status {
            let (encoded, out_value) = match (admission::admitted(encoded), admission::admitted(out_value)) {
                (Ok(encoded), Ok(out_value)) => (encoded, out_value),
                (Err(status), _) | (_, Err(status)) => return status,
            };
            if let Err(status) = admission::separate([Extent::pointee(Some(out_value))], [Extent::pointee(Some(encoded))]) {
                return status;
            }
            // SAFETY: the pointer is admitted, and the caller guarantees it is valid for a read;
            // byte arrays have alignment 1.
            let wire = *unsafe { encoded.as_ref() };
            // SAFETY: the pointer is admitted, and the caller guarantees it is valid for a write.
            unsafe { admission::put(out_value, <$kind as Primitive>::from_wire(wire)) };
            Status::Ok
        }
    )*};
}

/// A signed 128-bit integer as its two's-complement little-endian bytes (`BittensorMetalI128`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct I128 {
    /// The value, least significant byte first.
    pub bytes: [u8; primitive::U128_BYTES],
}

const _: () = assert!(
    size_of::<I128>() == primitive::U128_BYTES && align_of::<I128>() == 1,
    "BittensorMetalI128 layout"
);

/// A signed 256-bit integer as its two's-complement little-endian bytes (`BittensorMetalI256`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct I256 {
    /// The value, least significant byte first.
    pub bytes: [u8; primitive::U256_BYTES],
}

const _: () = assert!(
    size_of::<I256>() == primitive::U256_BYTES && align_of::<I256>() == 1,
    "BittensorMetalI256 layout"
);

/// An unsigned 128-bit integer as its little-endian bytes (`BittensorMetalU128`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct U128 {
    /// The value, least significant byte first.
    pub bytes: [u8; primitive::U128_BYTES],
}

const _: () = assert!(
    size_of::<U128>() == primitive::U128_BYTES && align_of::<U128>() == 1,
    "BittensorMetalU128 layout"
);

/// An unsigned 256-bit integer as its little-endian bytes (`BittensorMetalU256`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct U256 {
    /// The value, least significant byte first.
    pub bytes: [u8; primitive::U256_BYTES],
}

const _: () = assert!(
    size_of::<U256>() == primitive::U256_BYTES && align_of::<U256>() == 1,
    "BittensorMetalU256 layout"
);

wide_primitive! {
    U128;
    U256;
    I128;
    I256;
}

/// The status of a compact integer that does not decode.
const fn compact_failure(failure: CompactError) -> Status {
    match failure {
        CompactError::Malformed | CompactError::NonMinimal | CompactError::ValueTooLarge => {
            Status::ScaleMalformed
        }
        CompactError::UnexpectedEnd => Status::ScaleEndOfInput,
    }
}

/// The status of a sequence that does not decode.
const fn sequence_failure(failure: SequenceError) -> Status {
    match failure {
        SequenceError::MalformedLength(length) => compact_failure(length),
        SequenceError::UnexpectedEnd => Status::ScaleEndOfInput,
    }
}

/// Encodes into a caller output of `size` bytes with `encode`: an output shorter than `size`
/// reports the size through `out_written` and writes nothing else.
///
/// # Safety
///
/// `out` and `out_written` are admitted by `separated`, and valid for the call.
unsafe fn encode_with<F: FnOnce(&mut [u8]) -> Option<usize>>(
    output: MutSlice,
    out_written: NonNull<usize>,
    size: usize,
    separated: Separated,
    encode: F,
) -> Status {
    if let Err(failure) = output.extent().range() {
        return Status::extent(failure);
    }
    if output.len < size {
        // SAFETY: the caller guarantees `out_written` is valid for a write.
        unsafe { admission::put(out_written, size) };
        return Status::OutputTooSmall;
    }
    // SAFETY: the caller guarantees `out` is valid and separated for the call, and holds `size`
    // bytes.
    let target = match unsafe { admission::output_zeroed(output, size, separated) } {
        Ok(target) => target,
        Err(status) => return status,
    };
    let Some(written) = encode(target) else { return Status::OutputTooSmall };
    // SAFETY: the caller guarantees `out_written` is valid for a write.
    unsafe { admission::put(out_written, written) };
    Status::Ok
}

/// Encodes `value` as a compact integer into `target`, and returns the bytes written.
fn compact_into(value: u128, target: &mut [u8]) -> Option<usize> {
    compact::encode_into(value, target).ok()
}

/// Encodes a compact integer out of line so all compact encoders share one body.
///
/// # Safety
///
/// `out` and `out_written` are admitted by `separated`, and valid for the call.
// reason: collapses 3 compact-encoding exports into 1 body on Cortex-M33.
#[inline(never)]
unsafe fn encode_compact(
    value: u128,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
    separated: Separated,
) -> Status {
    let out_written = match admission::admitted(out_written) {
        Ok(out_written) => out_written,
        Err(status) => return status,
    };
    let size = compact::byte_len(value);
    // SAFETY: the caller's guarantees pass on unchanged.
    unsafe {
        encode_with(output, out_written, size, separated, |target| compact_into(value, target))
    }
}

/// A compact integer decoded together with its admitted output pointers and byte count.
struct DecodedCompact {
    /// Decoded integer value.
    value: u128,
    /// Admitted output value pointer.
    output_value: NonNull<u8>,
    /// Admitted consumed-byte output pointer.
    output_consumed: NonNull<usize>,
    /// Number of input bytes consumed.
    consumed: usize,
}

/// Decodes a compact integer from `encoded` and validates `out_value` and `out_consumed`.
///
/// # Safety
///
/// `encoded` is valid for the call; `out_value` and `out_consumed`, when not null, are
/// valid for writes of `value_bytes` and `size_of::<usize>()` bytes respectively.
// reason: collapses 5 monomorphizations of compact::decode + decode_with into 1 body on Cortex-M33.
#[inline(never)]
unsafe fn decode_compact_raw(
    encoded: Slice,
    out_value: Option<NonNull<u8>>,
    value_bytes: usize,
    out_consumed: Option<NonNull<usize>>,
    max_value: u128,
) -> Result<DecodedCompact, Status> {
    let value_ext = match out_value {
        Some(ptr) => Extent::elements(ptr.as_ptr().cast_const(), value_bytes),
        None => Extent::pointee::<u8>(None),
    };
    let _: Separated =
        admission::separate([value_ext, Extent::pointee(out_consumed)], [encoded.extent()])?;
    let out_value = out_value.ok_or(Status::InvalidArgument)?;
    if Range::try_new(out_value.addr().get(), value_bytes).is_err() {
        return Err(Status::InvalidArgument);
    }
    let out_consumed = admission::admitted(out_consumed)?;
    // SAFETY: the caller guarantees `encoded` is valid for the call.
    let bytes = unsafe { admission::input(encoded) }?;
    let (value, rest) = compact::decode::<u128>(bytes).map_err(compact_failure)?;
    if value > max_value {
        return Err(Status::ScaleMalformed);
    }
    Ok(DecodedCompact {
        value,
        output_value: out_value,
        output_consumed: out_consumed,
        consumed: bytes.len().saturating_sub(rest.len()),
    })
}

/// Decodes a value from `encoded`: the value and the bytes consumed are written only on success.
///
/// # Safety
///
/// `encoded`, `out_value` and `out_consumed` are admitted and valid for the call.
unsafe fn decode_with<T, F: FnOnce(&[u8]) -> Result<(T, &[u8]), Status>>(
    encoded: Slice,
    out_value: Option<NonNull<T>>,
    out_consumed: Option<NonNull<usize>>,
    decode: F,
) -> Status {
    let (out_value, out_consumed) =
        match (admission::admitted(out_value), admission::admitted(out_consumed)) {
            (Ok(value), Ok(consumed)) => (value, consumed),
            (Err(status), _) | (_, Err(status)) => return status,
        };
    // SAFETY: the caller guarantees `encoded` is valid for the call.
    let bytes = match unsafe { admission::input(encoded) } {
        Ok(bytes) => bytes,
        Err(status) => return status,
    };
    let (value, rest) = match decode(bytes) {
        Ok(decoded) => decoded,
        Err(status) => return status,
    };
    // SAFETY: both out-parameters are admitted and the caller guarantees they are valid.
    unsafe { admission::put(out_value, value) };
    // SAFETY: as above.
    unsafe { admission::put(out_consumed, bytes.len().saturating_sub(rest.len())) };
    Status::Ok
}

/// Encodes `value` as a compact integer.
///
/// # Safety
///
/// `output` describes writable caller memory and `output_written`, when not null, is valid for a
/// write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_scale_compact_u64_encode(
    value: u64,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { compact_u64_encode(value, output, output_written) })
}

/// [`bittensor_metal_scale_compact_u64_encode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_scale_compact_u64_encode`].
unsafe fn compact_u64_encode(
    value: u64,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let separated = admission::separate([output.extent(), Extent::pointee(output_written)], [])?;
    // SAFETY: the caller's guarantees pass on, and `separated` admits both outputs.
    status_result(unsafe { encode_compact(u128::from(value), output, output_written, separated) })
}

/// Encodes `*value` as a compact integer.
///
/// # Safety
///
/// `value`, when not null, is valid for a read; `output` describes writable caller memory and
/// `output_written`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_scale_compact_u128_encode(
    value: Option<NonNull<U128>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { compact_u128_encode(value, output, output_written) })
}

/// [`bittensor_metal_scale_compact_u128_encode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_scale_compact_u128_encode`].
unsafe fn compact_u128_encode(
    value: Option<NonNull<U128>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let value_pointer = admission::admitted(value)?;
    let separated = admission::separate(
        [output.extent(), Extent::pointee(output_written)],
        [Extent::pointee(value)],
    )?;
    // SAFETY: the pointer is admitted, and the caller guarantees it is valid for a read; `U128`
    // has alignment 1.
    let wide = unsafe { value_pointer.as_ref() };
    // SAFETY: the caller's guarantees pass on, and `separated` admits both outputs.
    status_result(unsafe {
        encode_compact(u128::from_le_bytes(wide.bytes), output, output_written, separated)
    })
}

/// Decodes a canonical compact `u128` from the front of `encoded`.
///
/// # Safety
///
/// `encoded` describes readable caller memory; `output_value` and `output_consumed`, when not null,
/// are valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_scale_compact_u128_decode(
    encoded: Slice,
    output_value: Option<NonNull<U128>>,
    output_consumed: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { compact_u128_decode(encoded, output_value, output_consumed) })
}

/// [`bittensor_metal_scale_compact_u128_decode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_scale_compact_u128_decode`].
unsafe fn compact_u128_decode(
    encoded: Slice,
    output_value: Option<NonNull<U128>>,
    output_consumed: Option<NonNull<usize>>,
) -> Result<(), Status> {
    // SAFETY: the caller's guarantees pass on.
    let decoded = unsafe {
        decode_compact_raw(
            encoded,
            output_value.map(NonNull::cast),
            size_of::<U128>(),
            output_consumed,
            u128::MAX,
        )
    }?;
    // SAFETY: both out-parameters are admitted and separated from every buffer.
    unsafe {
        admission::put(
            decoded.output_value.cast::<U128>(),
            U128 { bytes: decoded.value.to_le_bytes() },
        )
    };
    // SAFETY: as above.
    unsafe { admission::put(decoded.output_consumed, decoded.consumed) };
    Ok(())
}

/// Encodes `value`, which is `BITTENSOR_METAL_FALSE` or `BITTENSOR_METAL_TRUE`, as one byte.
///
/// # Safety
///
/// `output`, when not null, is valid for a write of one byte.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_scale_bool_encode(
    value: u8,
    output: Option<NonNull<[u8; 1]>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { bool_encode(value, output) })
}

/// [`bittensor_metal_scale_bool_encode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_scale_bool_encode`].
unsafe fn bool_encode(value: u8, output: Option<NonNull<[u8; 1]>>) -> Result<(), Status> {
    if primitive::bool_from_byte(value).is_none() {
        return Err(Status::InvalidArgument);
    }
    let output = admission::admitted(output)?;
    // SAFETY: the pointer is admitted, and the caller guarantees it is valid for a write.
    unsafe { admission::put(output, [value]) };
    Ok(())
}

/// Decodes one boolean byte.
///
/// # Safety
///
/// `encoded`, when not null, is valid for a read of one byte; `output_value`, when not null, for a
/// write of one byte.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_scale_bool_decode(
    encoded: Option<NonNull<[u8; 1]>>,
    output_value: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { bool_decode(encoded, output_value) })
}

/// [`bittensor_metal_scale_bool_decode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_scale_bool_decode`].
unsafe fn bool_decode(
    encoded: Option<NonNull<[u8; 1]>>,
    output_value: Option<NonNull<u8>>,
) -> Result<(), Status> {
    let output_value = admission::admitted(output_value)?;
    let encoded = admission::admitted(encoded)?;
    if encoded.addr() == output_value.addr() {
        return Err(Status::OverlappingRanges);
    }
    // SAFETY: the pointer is admitted, and the caller guarantees it is valid for a read; `[u8; 1]`
    // has alignment 1.
    let byte = unsafe { encoded.as_ref() };
    match primitive::decode_bool(byte) {
        Ok((value, _)) => {
            // SAFETY: the pointer is admitted, and the caller guarantees it is valid for a write.
            unsafe { admission::put(output_value, u8::from(value)) };
            Ok(())
        }
        Err(BoolError::Malformed | BoolError::UnexpectedEnd) => Err(Status::ScaleMalformed),
    }
}

/// Encodes the compact length prefix of a sequence of `length` elements.
///
/// # Safety
///
/// `output` describes writable caller memory and `output_written`, when not null, is valid for a
/// write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_scale_sequence_header_encode(
    length: usize,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { sequence_header_encode(length, output, output_written) })
}

/// [`bittensor_metal_scale_sequence_header_encode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_scale_sequence_header_encode`].
unsafe fn sequence_header_encode(
    length: usize,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let Ok(wire_length) = u32::try_from(length) else { return Err(Status::InvalidArgument) };
    let separated = admission::separate([output.extent(), Extent::pointee(output_written)], [])?;
    // SAFETY: the caller's guarantees pass on, and `separated` admits both outputs.
    status_result(unsafe {
        encode_compact(u128::from(wire_length), output, output_written, separated)
    })
}

/// Copies a fixed-size byte array: `output` must hold exactly the bytes of `value`.
///
/// # Safety
///
/// `value` describes readable and `output` writable caller memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_scale_array_encode(
    value: Slice,
    output: MutSlice,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { array_encode(value, output) })
}

/// [`bittensor_metal_scale_array_encode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_scale_array_encode`].
unsafe fn array_encode(value: Slice, output: MutSlice) -> Result<(), Status> {
    let separated = SingleCheck::new(output.extent())
        .and_then(|check| check.without(value.extent()))
        .map(SingleCheck::finish)
        .map_err(Status::ranges)?;
    // SAFETY: the caller guarantees `value` is valid for the call.
    let source = unsafe { admission::input(value) }?;
    // SAFETY: `separated` admitted `output` disjoint from `value`, and the caller lends it for writes.
    unsafe {
        copy_matching_len(
            source,
            Status::OutputTooSmall,
            Status::InvalidArgument,
            output,
            separated,
        )
    }
}

/// Decodes a fixed-size byte array: `encoded` must hold exactly the bytes of `output_value`.
///
/// # Safety
///
/// `encoded` describes readable and `output_value` writable caller memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_scale_array_decode(
    encoded: Slice,
    output_value: MutSlice,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { array_decode(encoded, output_value) })
}

/// [`bittensor_metal_scale_array_decode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_scale_array_decode`].
unsafe fn array_decode(encoded: Slice, output_value: MutSlice) -> Result<(), Status> {
    let separated = admission::separate([output_value.extent()], [encoded.extent()])?;
    // SAFETY: the caller guarantees `encoded` is valid for the call.
    let source = unsafe { admission::input(encoded) }?;
    // SAFETY: `separated` admitted `output_value` disjoint from `encoded`, and the caller lends it.
    unsafe {
        copy_matching_len(
            source,
            Status::ScaleMalformed,
            Status::ScaleEndOfInput,
            output_value,
            separated,
        )
    }
}

/// Converts a helper [`Status`] into a [`Result`] for `?` callers.
fn status_result(status: Status) -> Result<(), Status> {
    if status == Status::Ok { Ok(()) } else { Err(status) }
}

/// Copies `source` into `target` when their lengths are equal; otherwise returns `longer` when
/// `source` is longer and `shorter` when it is shorter.
///
/// # Safety
///
/// `target` is writable and separated from `source`, as evidenced by `separated`.
unsafe fn copy_matching_len(
    source: &[u8],
    longer: Status,
    shorter: Status,
    target: MutSlice,
    separated: Separated,
) -> Result<(), Status> {
    if source.len() > target.len {
        return Err(longer);
    }
    if source.len() < target.len {
        return Err(shorter);
    }
    // SAFETY: `separated` admitted `target` disjoint from `source` with matching length.
    let destination = unsafe { admission::output_zeroed(target, source.len(), separated) }?;
    match primitive::try_copy_array(source, destination) {
        Ok(()) => Ok(()),
        Err(ArrayLenError::SourceLonger) => Err(longer),
        Err(ArrayLenError::SourceShorter) => Err(shorter),
    }
}

/// Widens `value` to a `BittensorMetalU128`.
///
/// # Safety
///
/// `output_value`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_scale_u128_from_u64(
    value: u64,
    output_value: Option<NonNull<U128>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { u128_from_u64(value, output_value) })
}

/// [`bittensor_metal_scale_u128_from_u64`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_scale_u128_from_u64`].
unsafe fn u128_from_u64(value: u64, output_value: Option<NonNull<U128>>) -> Result<(), Status> {
    let output_value = admission::admitted(output_value)?;
    // SAFETY: the pointer is admitted, and the caller guarantees it is valid for a write.
    unsafe { admission::put(output_value, U128 { bytes: primitive::widen_u64(value) }) };
    Ok(())
}

/// Widens `value` to a `BittensorMetalU256`.
///
/// # Safety
///
/// `output_value`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_scale_u256_from_u64(
    value: u64,
    output_value: Option<NonNull<U256>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { u256_from_u64(value, output_value) })
}

/// [`bittensor_metal_scale_u256_from_u64`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_scale_u256_from_u64`].
unsafe fn u256_from_u64(value: u64, output_value: Option<NonNull<U256>>) -> Result<(), Status> {
    let output_value = admission::admitted(output_value)?;
    // SAFETY: the pointer is admitted, and the caller guarantees it is valid for a write.
    unsafe { admission::put(output_value, U256 { bytes: primitive::widen_u64(value) }) };
    Ok(())
}

/// Narrows a wide integer to a `u64` when it fits.
///
/// # Safety
///
/// `value`, when not null, is valid for a read of `N` bytes; `output_value`, when not null, for a
/// write.
unsafe fn narrow_into<const N: usize>(
    value: Option<NonNull<[u8; N]>>,
    output_value: Option<NonNull<u64>>,
) -> Result<(), Status> {
    let wide = admission::admitted(value)?;
    let output_value = admission::admitted(output_value)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output_value))], [Extent::pointee(Some(wide))])?;
    // SAFETY: the pointer is admitted, and the caller guarantees it is valid for a read; byte
    // arrays have alignment 1.
    let bytes = unsafe { wide.as_ref() };
    let Some(narrowed) = primitive::narrow_u64(bytes) else { return Err(Status::InvalidArgument) };
    // SAFETY: the pointer is admitted, and the caller guarantees it is valid for a write.
    unsafe { admission::put(output_value, narrowed) };
    Ok(())
}

/// Narrows a `BittensorMetalU128` to a `u64` when it fits.
///
/// # Safety
///
/// `value`, when not null, is valid for a read; `output_value`, when not null, for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_scale_u64_from_u128(
    value: Option<NonNull<U128>>,
    output_value: Option<NonNull<u64>>,
) -> Status {
    // SAFETY: `U128` has the exact layout of `[u8; U128_BYTES]` and the caller's guarantees pass
    // on.
    Status::from_result(unsafe {
        narrow_into::<{ primitive::U128_BYTES }>(value.map(NonNull::cast), output_value)
    })
}

/// Narrows a `BittensorMetalU256` to a `u64` when it fits.
///
/// # Safety
///
/// `value`, when not null, is valid for a read; `output_value`, when not null, for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_scale_u64_from_u256(
    value: Option<NonNull<U256>>,
    output_value: Option<NonNull<u64>>,
) -> Status {
    // SAFETY: `U256` has the exact layout of `[u8; U256_BYTES]` and the caller's guarantees pass
    // on.
    Status::from_result(unsafe {
        narrow_into::<{ primitive::U256_BYTES }>(value.map(NonNull::cast), output_value)
    })
}

compact_decode! {
    bittensor_metal_scale_compact_u8_decode, u8;
    bittensor_metal_scale_compact_u16_decode, u16;
    bittensor_metal_scale_compact_u32_decode, u32;
    bittensor_metal_scale_compact_u64_decode, u64;
}

fixed_exports! {
    bittensor_metal_scale_u8_encode, bittensor_metal_scale_u8_decode, u8;
    bittensor_metal_scale_i8_encode, bittensor_metal_scale_i8_decode, i8;
    bittensor_metal_scale_u16_encode, bittensor_metal_scale_u16_decode, u16;
    bittensor_metal_scale_i16_encode, bittensor_metal_scale_i16_decode, i16;
    bittensor_metal_scale_u32_encode, bittensor_metal_scale_u32_decode, u32;
    bittensor_metal_scale_i32_encode, bittensor_metal_scale_i32_decode, i32;
    bittensor_metal_scale_u64_encode, bittensor_metal_scale_u64_decode, u64;
    bittensor_metal_scale_i64_encode, bittensor_metal_scale_i64_decode, i64;
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;
    use core::ptr::{self, NonNull};
    use core::{mem, slice};

    use crate::scale::sequences::{self, U16MutSlice, U16Slice, U32Slice};
    use crate::slice::{MutSlice, Slice};
    use crate::status::Status;

    /// The byte every output holds before a call.
    const MARKER: u8 = 0xA5;

    /// A writable slice over `bytes`.
    fn writable(bytes: &mut [u8]) -> MutSlice {
        MutSlice { ptr: bytes.as_mut_ptr(), len: bytes.len() }
    }

    /// A readable slice over `bytes`.
    const fn readable(bytes: &[u8]) -> Slice {
        Slice { ptr: bytes.as_ptr(), len: bytes.len() }
    }

    #[test]
    fn compact_encode_writes_the_size_it_needs() {
        let mut output = [MARKER; 4];
        let mut written = 0_usize;
        // SAFETY: both pointers come from live exclusive references.
        let status = unsafe {
            crate::scale::bittensor_metal_scale_compact_u64_encode(
                0x4000,
                writable(&mut output),
                Some(NonNull::from(&mut written)),
            )
        };
        assert_eq!(status, Status::Ok);
        assert_eq!((written, output), (4, [0x02, 0x00, 0x01, 0x00]));
        let mut short = [MARKER; 2];
        // SAFETY: as above.
        let again = unsafe {
            crate::scale::bittensor_metal_scale_compact_u64_encode(
                0x4000,
                writable(&mut short),
                Some(NonNull::from(&mut written)),
            )
        };
        assert_eq!((again, written, short), (Status::OutputTooSmall, 4, [MARKER; 2]));
    }

    #[test]
    fn compact_encode_rejects_a_count_inside_its_output() {
        let mut words = [usize::MAX; 2];
        let base = words.as_mut_ptr();
        let output = MutSlice { ptr: base.cast::<u8>(), len: size_of::<[usize; 2]>() };
        // SAFETY: both pointers lie inside `words`, which outlives the call.
        let status = unsafe {
            crate::scale::bittensor_metal_scale_compact_u64_encode(
                1,
                output,
                NonNull::new(base.wrapping_add(1)),
            )
        };
        assert_eq!((status, words), (Status::OverlappingRanges, [usize::MAX; 2]));
    }

    #[test]
    fn compact_decode_leaves_outputs_on_failure() {
        let mut value = 0xA5A5_A5A5_u32;
        let mut consumed = usize::MAX;
        for encoded in [&[][..], &[0x01][..], &[0x03, 0, 0, 0][..], &[0x02, 0, 0, 0][..]] {
            // SAFETY: the pointers come from live exclusive references.
            let status = unsafe {
                crate::scale::bittensor_metal_scale_compact_u32_decode(
                    readable(encoded),
                    Some(NonNull::from(&mut value)),
                    Some(NonNull::from(&mut consumed)),
                )
            };
            assert_ne!(status, Status::Ok);
            assert_eq!((value, consumed), (0xA5A5_A5A5, usize::MAX));
        }
    }

    #[test]
    fn bool_decode_of_every_byte() {
        for byte in 0..=u8::MAX {
            let mut value = MARKER;
            // SAFETY: the pointers come from live references.
            let status = unsafe {
                crate::scale::bittensor_metal_scale_bool_decode(
                    Some(NonNull::from(&[byte])),
                    Some(NonNull::from(&mut value)),
                )
            };
            let expected = match byte {
                0 | 1 => (Status::Ok, byte),
                _ => (Status::ScaleMalformed, MARKER),
            };
            assert_eq!((status, value), expected);
        }
    }

    #[test]
    fn fixed_decode_reads_unaligned_input() {
        let bytes = [0_u8, 0x78, 0x56, 0x34, 0x12];
        let mut value = 0_u32;
        let encoded = NonNull::new(bytes.as_ptr().wrapping_add(1).cast_mut().cast::<[u8; 4]>());
        // SAFETY: `encoded` addresses four bytes of `bytes`; the value pointer is a live reference.
        let status = unsafe {
            crate::scale::bittensor_metal_scale_u32_decode(encoded, Some(NonNull::from(&mut value)))
        };
        assert_eq!((status, value), (Status::Ok, 0x1234_5678));
    }

    #[test]
    fn string_encode_checks_size_before_utf8() {
        let mut written = 0_usize;
        let mut empty = [0_u8; 0];
        // SAFETY: the pointers come from live references.
        let status = unsafe {
            sequences::bittensor_metal_scale_string_encode(
                readable(&[0xFF]),
                writable(&mut empty),
                Some(NonNull::from(&mut written)),
            )
        };
        assert_eq!((status, written), (Status::OutputTooSmall, 2));
        let mut output = [MARKER; 2];
        // SAFETY: as above.
        let again = unsafe {
            sequences::bittensor_metal_scale_string_encode(
                readable(&[0xFF]),
                writable(&mut output),
                Some(NonNull::from(&mut written)),
            )
        };
        assert_eq!((again, output), (Status::InvalidArgument, [MARKER; 2]));
    }

    #[test]
    fn bytes_decode_lends_from_its_input() {
        let encoded = [0x0C, b'a', b'b', b'c', 0xEE];
        let mut value = Slice { ptr: ptr::null(), len: 0 };
        let mut consumed = 0_usize;
        // SAFETY: the pointers come from live references.
        let status = unsafe {
            sequences::bittensor_metal_scale_bytes_decode(
                readable(&encoded),
                Some(NonNull::from(&mut value)),
                Some(NonNull::from(&mut consumed)),
            )
        };
        assert_eq!(status, Status::Ok);
        assert_eq!((value.ptr, value.len, consumed), (encoded.as_ptr().wrapping_add(1), 3, 4));
    }

    #[test]
    fn sequence_decode_reports_the_capacity_it_needs() {
        let encoded = [0x0C, 1, 0, 2, 0, 3, 0];
        let mut values = [0xA5A5_u16; 2];
        let mut length = 0_usize;
        let mut consumed = usize::MAX;
        // SAFETY: the pointers come from live exclusive references; `values` holds two elements.
        let status = unsafe {
            sequences::bittensor_metal_scale_u16_sequence_decode(
                readable(&encoded),
                U16MutSlice { ptr: values.as_mut_ptr(), len: values.len() },
                Some(NonNull::from(&mut length)),
                Some(NonNull::from(&mut consumed)),
            )
        };
        assert_eq!(
            (status, length, consumed, values),
            (Status::OutputTooSmall, 3, usize::MAX, [0xA5A5; 2])
        );
        let mut room = [0_u16; 3];
        // SAFETY: as above; `room` holds three elements.
        let again = unsafe {
            sequences::bittensor_metal_scale_u16_sequence_decode(
                readable(&encoded),
                U16MutSlice { ptr: room.as_mut_ptr(), len: room.len() },
                Some(NonNull::from(&mut length)),
                Some(NonNull::from(&mut consumed)),
            )
        };
        assert_eq!((again, length, consumed, room), (Status::Ok, 3, 7, [1, 2, 3]));
    }

    #[test]
    fn char_sequence_rejects_a_surrogate() {
        let scalars: Vec<u32> = [0x61, 0xD800].into_iter().collect();
        let mut output = [MARKER; 16];
        let mut written = usize::MAX;
        // SAFETY: `scalars` holds two elements; the outputs come from live exclusive references.
        let status = unsafe {
            sequences::bittensor_metal_scale_char_sequence_encode(
                U32Slice { ptr: scalars.as_ptr(), len: scalars.len() },
                writable(&mut output),
                Some(NonNull::from(&mut written)),
            )
        };
        assert_eq!((status, written, output), (Status::InvalidArgument, usize::MAX, [MARKER; 16]));
    }

    #[test]
    fn bytes_and_string_decode_reject_misaligned_slice_output_with_misaligned_buffer() {
        let encoded = [0x0C, b'a', b'b', b'c'];
        let mut backing = [0_u64; 4];
        let misaligned = NonNull::new(backing.as_mut_ptr().wrapping_byte_add(1).cast::<Slice>());
        let mut consumed = 0xA5_usize;
        // SAFETY: the misaligned out-pointer is rejected before any write.
        let bytes_status = unsafe {
            sequences::bittensor_metal_scale_bytes_decode(
                readable(&encoded),
                misaligned,
                Some(NonNull::from(&mut consumed)),
            )
        };
        assert_eq!((bytes_status, consumed), (Status::MisalignedBuffer, 0xA5));
        // SAFETY: as above.
        let string_status = unsafe {
            sequences::bittensor_metal_scale_string_decode(
                readable(&encoded),
                misaligned,
                Some(NonNull::from(&mut consumed)),
            )
        };
        assert_eq!((string_status, consumed), (Status::MisalignedBuffer, 0xA5));
    }

    #[test]
    #[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
    fn scale_encodes_into_uninit_output_buffer() {
        let mut raw = [mem::MaybeUninit::<u8>::uninit(); 16];
        let mut written = 0_usize;
        let output = MutSlice { ptr: raw.as_mut_ptr().cast(), len: raw.len() };
        // SAFETY: `raw` provides 16 writable bytes separated from the input.
        let status = unsafe {
            sequences::bittensor_metal_scale_string_encode(
                readable(b"abc"),
                output,
                Some(NonNull::from(&mut written)),
            )
        };
        assert_eq!((status, written), (Status::Ok, 4));
        // SAFETY: `written` bytes were initialized by `bittensor_metal_scale_string_encode`.
        let encoded = unsafe { slice::from_raw_parts(raw.as_ptr().cast::<u8>(), written) };
        assert_eq!(encoded, &[0x0C, b'a', b'b', b'c']);

        let values = [1_u16, 2, 3];
        let mut raw_seq = [mem::MaybeUninit::<u8>::uninit(); 16];
        let out_seq = MutSlice { ptr: raw_seq.as_mut_ptr().cast(), len: raw_seq.len() };
        // SAFETY: `raw_seq` provides 16 writable bytes separated from `values`.
        let seq_status = unsafe {
            sequences::bittensor_metal_scale_u16_sequence_encode(
                U16Slice { ptr: values.as_ptr(), len: values.len() },
                out_seq,
                Some(NonNull::from(&mut written)),
            )
        };
        assert_eq!((seq_status, written), (Status::Ok, 7));
        // SAFETY: `written` bytes were initialized by `bittensor_metal_scale_u16_sequence_encode`.
        let encoded_seq = unsafe { slice::from_raw_parts(raw_seq.as_ptr().cast::<u8>(), written) };
        assert_eq!(encoded_seq, &[0x0C, 1, 0, 2, 0, 3, 0]);
    }
}
