//! The pushes of a value encoder, and the admission of the encoder each step reads.

use core::ptr::{self, NonNull};

use bittensor_metadata::cursor::Shape;
use bittensor_metadata::decode::open;
use bittensor_metadata::encoder::EncodeError;
use bittensor_metadata::encoder::cursor::Output;
use bittensor_metadata::encoder::cursor::progress::Progress;
use bittensor_metadata::value::{self, Compact, CompactKind, Scalar};

use crate::admission;
use crate::metadata::cursor::{self, ValueEncoderCursor, ValueEncoding};
use crate::metadata::encoder::{self, BitSequenceInput};
use crate::metadata::handle::{AdmittedMetadata, Metadata};
use crate::metadata::node::{self, Primitive};
use crate::metadata::query;
use crate::range::{Extent, Separated};
use crate::slice::{self, MutSlice, Slice};
use crate::status::Status;

/// The writable out-parameters of a step beside its encoder's output and carrier: the length,
/// and the error field of an encode.
pub(crate) const CALL_WRITABLE: usize = 2;

/// The largest 21-bit character code point accepted before Unicode scalar validation.
const MAX_CHARACTER: u32 = 0x1F_FFFF;

/// A non-UTF-8 string scalar that matches only `str` and fails at the encoding step, so surrogate
/// 21-bit code points fail at the same step with the same mismatch status.
const NOT_A_SCALAR: Scalar<'static> = Scalar::Str(&[0xFF]);

/// What an encoded push holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Encoding {
    /// A complete value of the expected field.
    Value,
    /// The bytes of the expected `u8` array field.
    ByteArray,
}

/// One value an encoder pushes.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Push<'call> {
    /// A composite.
    Composite,
    /// A variant of an enum.
    Variant(u8),
    /// A sequence of this many elements.
    Sequence(usize),
    /// An array.
    Array,
    /// A tuple.
    Tuple,
    /// A primitive.
    Primitive(Scalar<'call>),
    /// A compact integer.
    Compact(Compact),
    /// A complete encoded value of the expected field.
    Encoded(&'call [u8]),
    /// The bytes of the expected `u8` array field.
    Bytes(&'call [u8]),
}

/// Caller output slice that zero-initializes only the exact byte ranges committed by an encoder
/// step, avoiding forming `&mut [u8]` over unwritten uninitialized tail bytes.
struct LentOutput {
    /// Caller's writable slice.
    slice: MutSlice,
    /// Evidence that `slice` is validated and separated from every other buffer of the call.
    separated: Separated,
}

impl LentOutput {
    /// Wraps an admitted, separated output slice.
    ///
    /// # Safety
    ///
    /// `slice` was validated by `separated` (non-null when `len != 0`, `len <= isize::MAX`, no
    /// address wrap) and is exclusively lent for the duration of this struct; any range later
    /// passed to [`Output::read_range`] was already written by an earlier step of the same cursor.
    const unsafe fn new(slice: MutSlice, separated: Separated) -> Self {
        Self { slice, separated }
    }
}

impl Output for LentOutput {
    fn capacity(&self) -> usize {
        self.slice.len
    }

    fn read_range(&self, start: usize, end: usize) -> Option<&[u8]> {
        if start > end || end > self.slice.len {
            return None;
        }
        let len = end.saturating_sub(start);
        if len == 0 {
            return Some(&[]);
        }
        let Separated { .. } = self.separated;
        // SAFETY: `start..end` lies within the admitted, separated `slice`, and previously staged
        // bytes in `start..end` were written by earlier steps of this cursor.
        Some(unsafe { core::slice::from_raw_parts(self.slice.ptr.wrapping_add(start), len) })
    }

    fn write_range(&mut self, start: usize, end: usize) -> Option<&mut [u8]> {
        if start > end || end > self.slice.len {
            return None;
        }
        let len = end.saturating_sub(start);
        if len == 0 {
            return Some(&mut []);
        }
        let Separated { .. } = self.separated;
        let base = self.slice.ptr.wrapping_add(start);
        // SAFETY: `start..end` lies within the admitted, separated, exclusively lent `slice`;
        // zero-writing initializes the exact range before forming `&mut [u8]`.
        unsafe { base.write_bytes(0, len) };
        // SAFETY: `base..base + len` is now initialized and exclusively lent.
        Some(unsafe { core::slice::from_raw_parts_mut(base, len) })
    }

    fn copy_at(&mut self, bytes: &[u8], offset: usize) -> Result<usize, EncodeError> {
        let end = offset.checked_add(bytes.len()).ok_or(EncodeError::LengthOverflow)?;
        if end > self.slice.len {
            return Err(EncodeError::LengthOverflow);
        }
        if !bytes.is_empty() {
            let Separated { .. } = self.separated;
            let destination = self.slice.ptr.wrapping_add(offset);
            // SAFETY: `offset..end` lies within the admitted, separated, exclusively lent `slice`
            // and is disjoint from `bytes`; copying directly initializes the range without a
            // prior zero-fill.
            unsafe { ptr::copy_nonoverlapping(bytes.as_ptr(), destination, bytes.len()) };
        }
        Ok(end)
    }

    fn move_down(
        &mut self,
        source: usize,
        destination: usize,
        len: usize,
    ) -> Result<usize, EncodeError> {
        if destination > source {
            return Err(EncodeError::Malformed);
        }
        let source_end = source.checked_add(len).ok_or(EncodeError::LengthOverflow)?;
        if source_end > self.slice.len {
            return Err(EncodeError::Malformed);
        }
        if len != 0 {
            let Separated { .. } = self.separated;
            let source_ptr = self.slice.ptr.wrapping_add(source);
            let destination_ptr = self.slice.ptr.wrapping_add(destination);
            // SAFETY: both `source..source+len` and `destination..destination+len` lie within the
            // admitted, separated, exclusively lent `slice`; `ptr::copy` permits overlap.
            unsafe { ptr::copy(source_ptr, destination_ptr, len) };
        }
        Ok(destination.saturating_add(len))
    }
}

impl Push<'_> {
    /// Pushes the value in place on `progress`, writing committed ranges to `output`.
    fn on_progress(
        &self,
        progress: &mut Progress,
        metadata: &open::MetadataView<'_, '_>,
        output: &mut LentOutput,
    ) -> Result<usize, EncodeError> {
        match *self {
            Self::Composite => progress.push_input_into(metadata, &Shape::Composite, 0, output),
            Self::Variant(index) => {
                progress.push_input_into(metadata, &Shape::Variant(index), 0, output)
            }
            Self::Sequence(length) => {
                progress.push_input_into(metadata, &Shape::Sequence, length, output)
            }
            Self::Array => progress.push_input_into(metadata, &Shape::Array, 0, output),
            Self::Tuple => progress.push_input_into(metadata, &Shape::Tuple, 0, output),
            Self::Primitive(scalar) => {
                progress.push_input_into(metadata, &Shape::Primitive(scalar), 0, output)
            }
            Self::Compact(compact) => {
                progress.push_input_into(metadata, &Shape::Compact(compact), 0, output)
            }
            Self::Encoded(value) => progress.push_encoded_into(metadata, value, output),
            Self::Bytes(raw) => progress.push_bytes_into(metadata, raw, output),
        }
    }
}

/// An encoder a call admitted: its carrier, whose state stays in place, and the handle it reads.
#[derive(Debug)]
pub(crate) struct AdmittedEncoder {
    /// The carrier.
    carrier: NonNull<ValueEncoderCursor>,
    /// The metadata handle.
    bound: AdmittedMetadata,
    /// The evidence that the call's writable buffers are separated.
    separated: Separated,
}

impl AdmittedEncoder {
    /// Completes the encoding, writes its length to `written` and, when a field is left, the
    /// field's index to `error_field`.
    ///
    /// # Safety
    ///
    /// The out-parameters are writable and separated from every buffer of the call; the handle
    /// and the output stay as the caller lent them.
    pub(crate) unsafe fn finalize(
        &self,
        written: NonNull<usize>,
        error_field: Option<NonNull<u32>>,
    ) -> Result<(), Status> {
        // SAFETY: the caller guarantees the handle stays as the init export left it.
        let metadata = unsafe { self.bound.view() }?;
        let state = self.state();
        let lent = state.output();
        // SAFETY: `lent` was validated and separated from every buffer of the call.
        let mut output = unsafe { LentOutput::new(lent, self.separated) };
        let progress = state.progress();
        match progress.finalize_into(&metadata, &mut output) {
            Ok(required) => {
                // SAFETY: the out-parameter is admitted and separated from every buffer.
                unsafe { admission::put(written, required) };
                Ok(())
            }
            Err(EncodeError::OutputTooSmall { required }) => {
                // SAFETY: the out-parameter is admitted and separated from every buffer.
                unsafe { admission::put(written, required) };
                Err(Status::OutputTooSmall)
            }
            Err(EncodeError::Incomplete) => {
                if let Some(field) = error_field {
                    // SAFETY: the out-parameter is admitted and separated from every buffer.
                    unsafe { admission::put(field, progress.error_field()) };
                }
                Err(Status::RuntimeEncodeMismatch)
            }
            Err(failure) => Err(encoder::encode_status(failure)),
        }
    }

    /// Pushes `value` in place, writes the length it needs to `written`, and leaves the cursor
    /// unchanged when the output is too short.
    ///
    /// # Safety
    ///
    /// The carrier and `written` are writable and separated from every buffer of the call; the
    /// handle, the output and `value`'s bytes stay as the caller lent them.
    unsafe fn push(&self, value: &Push<'_>, written: NonNull<usize>) -> Result<(), Status> {
        // SAFETY: the caller guarantees the handle stays as the init export left it.
        let metadata = unsafe { self.bound.view() }?;
        // SAFETY: the carrier was admitted aligned for an encoder, whose alignment and extent hold
        // the state; the caller guarantees it is writable and separated, and no other reference
        // to it is live.
        let state = unsafe { self.carrier.cast::<ValueEncoding>().as_mut() };
        let lent = state.output();
        // SAFETY: `lent` was validated and separated from every buffer of the call.
        let mut output = unsafe { LentOutput::new(lent, self.separated) };
        match value.on_progress(state.progress_mut(), &metadata, &mut output) {
            Ok(needed) => {
                // SAFETY: the caller guarantees `written` is writable and separated.
                unsafe { admission::put(written, needed) };
                state.clear_padding();
                Ok(())
            }
            Err(EncodeError::OutputTooSmall { required }) => {
                // SAFETY: the caller guarantees `written` is writable and separated.
                unsafe { admission::put(written, required) };
                Err(Status::OutputTooSmall)
            }
            Err(failure) => Err(encoder::encode_status(failure)),
        }
    }

    /// The state the carrier holds.
    const fn state(&self) -> &ValueEncoding {
        // SAFETY: the carrier was admitted aligned for an encoder, whose alignment and extent hold
        // the state, and every field takes every bit pattern; the call writes it only
        // through `push`, once no borrow of it is live.
        unsafe { self.carrier.cast::<ValueEncoding>().as_ref() }
    }
}

/// Reads the state of an admitted carrier when its tag names an encoder, and admits its handle
/// with its output, the carrier and the buffers of the call.
///
/// # Safety
///
/// The carrier is readable; when its tag names an encoder, its handle address is null or
/// addresses a handle `bt_metadata_init` wrote.
#[inline]
pub(crate) unsafe fn encoder<const LENT: usize>(
    carrier: NonNull<ValueEncoderCursor>,
    writable: &[Extent; CALL_WRITABLE],
    lent: [Extent; LENT],
) -> Result<AdmittedEncoder, Status> {
    // SAFETY: the caller's guarantees pass on.
    unsafe { encoder_slices(carrier, writable, &lent) }
}

/// Reads the state of an admitted encoder carrier and admits its handle with `lent`.
///
/// # Safety
///
/// As [`encoder`].
// reason: 1 slice implementation replaces 3 const-generic copies on Cortex-M33.
#[inline(never)]
unsafe fn encoder_slices(
    carrier: NonNull<ValueEncoderCursor>,
    writable: &[Extent; CALL_WRITABLE],
    lent: &[Extent],
) -> Result<AdmittedEncoder, Status> {
    // SAFETY: the carrier is admitted aligned and readable, and every bit pattern is a tag.
    let tag = unsafe { carrier.cast::<u32>().read() };
    if tag != cursor::VALUE_ENCODER_TAG {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: as above; every field of the state takes every bit pattern, and no other
    // reference to the carrier is live.
    let state = unsafe { carrier.cast::<ValueEncoding>().as_ref() };
    let handle = NonNull::new(state.metadata().cast_mut()).map(NonNull::cast::<Metadata>);
    let [first, second] = *writable;
    let joined = [state.output().extent(), Extent::pointee(Some(carrier)), first, second];
    // SAFETY: the caller guarantees a handle the init export wrote, when not null.
    let (bound, separated) = unsafe { query::admitted_metadata_slices(handle, &joined, lent) }?;
    Ok(AdmittedEncoder { carrier, bound, separated })
}

/// The writable out-parameters of a push: its length alone.
pub(crate) fn written_only(out_written: Option<NonNull<usize>>) -> [Extent; CALL_WRITABLE] {
    [Extent::pointee(out_written), Extent::pointee::<u8>(None)]
}

/// Pushes an aggregate (composite, variant, sequence, array, or tuple).
///
/// # Safety
///
/// As [`bt_metadata_value_encode`].
pub(crate) unsafe fn shape(
    cursor: Option<NonNull<ValueEncoderCursor>>,
    value: &Push<'_>,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let carrier = encoder::carrier_of(cursor)?;
    // SAFETY: the carrier holds an encoder state, whose handle the caller guarantees.
    let admitted_encoder = unsafe { encoder(carrier, &written_only(out_written), []) }?;
    let written = admission::admitted(out_written)?;
    // SAFETY: the carrier and `written` are separated from every buffer of the call.
    unsafe { admitted_encoder.push(value, written) }
}

/// Pushes a primitive value.
///
/// # Safety
///
/// As [`bt_metadata_value_encoder_cursor_primitive_push`].
pub(crate) unsafe fn primitive(
    cursor: Option<NonNull<ValueEncoderCursor>>,
    primitive: u8,
    value: Option<NonNull<Primitive>>,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let lent_value = slice::aligned(value).map_err(Status::pointer)?;
    let carrier = encoder::carrier_of(cursor)?;
    let lent = [Extent::pointee(Some(lent_value))];
    // SAFETY: the carrier holds an encoder state, whose handle the caller guarantees.
    let admitted_encoder = unsafe { encoder(carrier, &written_only(out_written), lent) }?;
    if primitive == node::PRIMITIVE_STRING {
        // SAFETY: `lent_value` is admitted aligned, separated from every writable buffer, and a
        // string primitive initializes the `string` member at offset 0 of `Primitive`.
        let string = unsafe { lent_value.cast::<Slice>().read() };
        let joined = [
            admitted_encoder.state().output().extent(),
            Extent::pointee(Some(carrier)),
            Extent::pointee(out_written),
        ];
        let _: Separated =
            admission::check_one_borrowed(&joined, string.extent(), admitted_encoder.separated)?;
    }
    // SAFETY: `lent_value` is admitted aligned and separated from every writable buffer; only the
    // active variant `primitive` names is read, and for a string its bytes are separated above.
    let scalar = unsafe { scalar(primitive, lent_value) }?;
    let written = admission::admitted(out_written)?;
    // SAFETY: the carrier and `written` are separated from every buffer of the call.
    unsafe { admitted_encoder.push(&Push::Primitive(scalar), written) }
}

/// An empty null slice representing an absent optional slice.
const fn lent_nothing() -> Slice {
    Slice { ptr: ptr::null(), len: 0 }
}

/// Extracts the active variant `primitive` from `lent_value` without reading uninitialized union
/// tail bytes.
///
/// # Safety
///
/// `lent_value` is aligned and readable for the active member of `primitive`; for a string
/// primitive, the string slice describes readable bytes.
unsafe fn scalar<'call>(
    primitive: u8,
    lent_value: NonNull<Primitive>,
) -> Result<Scalar<'call>, Status> {
    // Every member of the `#[repr(C)]` union starts at offset 0 and has alignment at most
    // `align_of::<Primitive>()`. Reading only the selected member avoids copying uninitialized
    // union tail bytes.
    let scalar = match primitive {
        // SAFETY: as above.
        node::PRIMITIVE_BOOL => boolean(unsafe { lent_value.cast::<u8>().read() })?,
        node::PRIMITIVE_STRING => {
            // SAFETY: as above.
            let string_slice = unsafe { lent_value.cast::<Slice>().read() };
            // SAFETY: the caller guarantees the string's bytes are readable.
            Scalar::Str(unsafe { admission::input(string_slice) }?)
        }
        // SAFETY: as above.
        node::PRIMITIVE_U8 => Scalar::U8(unsafe { lent_value.cast::<u8>().read() }),
        // SAFETY: as above.
        node::PRIMITIVE_U16 => Scalar::U16(unsafe { lent_value.cast::<u16>().read() }),
        // SAFETY: as above.
        node::PRIMITIVE_U32 => Scalar::U32(unsafe { lent_value.cast::<u32>().read() }),
        // SAFETY: as above.
        node::PRIMITIVE_U64 => Scalar::U64(unsafe { lent_value.cast::<u64>().read() }),
        node::PRIMITIVE_U128 => {
            // SAFETY: as above.
            Scalar::U128(unsafe { lent_value.cast::<[u8; value::BYTES_128]>().read() })
        }
        node::PRIMITIVE_U256 => {
            // SAFETY: as above.
            Scalar::U256(unsafe { lent_value.cast::<[u8; value::BYTES_256]>().read() })
        }
        // SAFETY: as above.
        node::PRIMITIVE_I8 => Scalar::I8(unsafe { lent_value.cast::<i8>().read() }),
        // SAFETY: as above.
        node::PRIMITIVE_I16 => Scalar::I16(unsafe { lent_value.cast::<i16>().read() }),
        // SAFETY: as above.
        node::PRIMITIVE_I32 => Scalar::I32(unsafe { lent_value.cast::<i32>().read() }),
        // SAFETY: as above.
        node::PRIMITIVE_I64 => Scalar::I64(unsafe { lent_value.cast::<i64>().read() }),
        node::PRIMITIVE_I128 => {
            // SAFETY: as above.
            Scalar::I128(unsafe { lent_value.cast::<[u8; value::BYTES_128]>().read() })
        }
        node::PRIMITIVE_I256 => {
            // SAFETY: as above.
            Scalar::I256(unsafe { lent_value.cast::<[u8; value::BYTES_256]>().read() })
        }
        // SAFETY: as above.
        node::PRIMITIVE_CHAR => character(unsafe { lent_value.cast::<u32>().read() })?,
        _ => return Err(Status::InvalidArgument),
    };
    Ok(scalar)
}

/// Decodes a C `bool` byte carrier into a scalar.
const fn boolean(value: u8) -> Result<Scalar<'static>, Status> {
    match value {
        0 => Ok(Scalar::Bool(false)),
        1 => Ok(Scalar::Bool(true)),
        _ => Err(Status::InvalidArgument),
    }
}

/// Decodes a character carrier: accepts any 21-bit code point and fails on non-scalar values at
/// the push step.
const fn character(value: u32) -> Result<Scalar<'static>, Status> {
    if value > MAX_CHARACTER {
        return Err(Status::InvalidArgument);
    }
    match char::from_u32(value) {
        Some(scalar) => Ok(Scalar::Char(scalar)),
        None => Ok(NOT_A_SCALAR),
    }
}

/// Pushes a compact integer.
///
/// # Safety
///
/// As [`bt_metadata_value_encoder_cursor_compact_push`].
pub(crate) unsafe fn compact(
    cursor: Option<NonNull<ValueEncoderCursor>>,
    compact_kind: u8,
    little_endian: Option<NonNull<[u8; value::BYTES_128]>>,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let carrier = encoder::carrier_of(cursor)?;
    let lent = [Extent::pointee(little_endian)];
    // SAFETY: the carrier holds an encoder state, whose handle the caller guarantees.
    let admitted_encoder = unsafe { encoder(carrier, &written_only(out_written), lent) }?;
    let kind = width(compact_kind)?;
    let integer = admission::admitted(little_endian)?;
    // SAFETY: `admitted` checked the extent; the caller guarantees the bytes are readable.
    let bytes = unsafe { integer.read_unaligned() };
    let value = Compact { kind, value: u128::from_le_bytes(bytes) };
    let written = admission::admitted(out_written)?;
    // SAFETY: the carrier and `written` are separated from every buffer of the call.
    unsafe { admitted_encoder.push(&Push::Compact(value), written) }
}

/// The compact width a header kind names.
const fn width(kind: u8) -> Result<CompactKind, Status> {
    match kind {
        node::COMPACT_UNIT => Ok(CompactKind::Unit),
        node::COMPACT_U8 => Ok(CompactKind::U8),
        node::COMPACT_U16 => Ok(CompactKind::U16),
        node::COMPACT_U32 => Ok(CompactKind::U32),
        node::COMPACT_U64 => Ok(CompactKind::U64),
        node::COMPACT_U128 => Ok(CompactKind::U128),
        _ => Err(Status::InvalidArgument),
    }
}

/// Admits an encoder carrier with a single `out_written` output and two lent extents without
/// staging `written_only` on the caller's stack.
///
/// # Safety
///
/// As [`encoder`].
// reason: keeps `[Extent; 2]` off `bit_sequence`'s stack frame during early rejections on
// Cortex-M33 (PR2).
#[inline(never)]
unsafe fn encoder_bit_sequence(
    carrier: NonNull<ValueEncoderCursor>,
    out_written: Option<NonNull<usize>>,
    bit_sequence: Option<NonNull<BitSequenceInput>>,
) -> Result<AdmittedEncoder, Status> {
    // SAFETY: the carrier is admitted aligned and readable, and every bit pattern is a tag.
    let tag = unsafe { carrier.cast::<u32>().read() };
    if tag != cursor::VALUE_ENCODER_TAG {
        return Err(Status::InvalidArgument);
    }
    let stored = match bit_sequence {
        Some(present) => {
            let present = admission::admitted(Some(present))?;
            // SAFETY: `admitted` checked the extent; the caller guarantees a non-null carrier is
            // readable; read unaligned because the slice extent is checked before carrier
            // alignment.
            unsafe { present.read_unaligned() }.bytes
        }
        None => lent_nothing(),
    };
    // SAFETY: as above; every field of the state takes every bit pattern, and no other
    // reference to the carrier is live.
    let state = unsafe { carrier.cast::<ValueEncoding>().as_ref() };
    let handle = NonNull::new(state.metadata().cast_mut()).map(NonNull::cast::<Metadata>);
    let joined = [
        state.output().extent(),
        Extent::pointee(Some(carrier)),
        Extent::pointee(out_written),
        Extent::pointee::<u8>(None),
    ];
    let lent = [Extent::pointee(bit_sequence), stored.extent()];
    // SAFETY: the caller guarantees a handle the init export wrote, when not null.
    let (bound, separated) = unsafe { query::admitted_metadata_slices(handle, &joined, &lent) }?;
    Ok(AdmittedEncoder { carrier, bound, separated })
}

/// Pushes a bit sequence.
///
/// # Safety
///
/// As [`bt_metadata_value_encoder_cursor_bit_sequence_push`].
pub(crate) unsafe fn bit_sequence(
    cursor: Option<NonNull<ValueEncoderCursor>>,
    bit_sequence: Option<NonNull<BitSequenceInput>>,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let carrier = encoder::carrier_of(cursor)?;
    // SAFETY: the carrier holds an encoder state, whose handle the caller guarantees.
    let admitted_encoder = unsafe { encoder_bit_sequence(carrier, out_written, bit_sequence) }?;
    // SAFETY: `admitted_encoder` separated the carrier, output and inputs from every buffer.
    unsafe { bit_sequence_admitted(&admitted_encoder, bit_sequence, out_written) }
}

/// Pushes an admitted bit sequence out of line so early admission rejections keep a minimal stack
/// frame.
///
/// # Safety
///
/// `admitted_encoder` admitted the carrier and outputs; `bit_sequence` and `out_written` are the
/// caller's arguments for the same call.
// reason: stack-frame barrier keeping `MetadataView` and `push_bit_sequence_in_place` locals
// off early-rejection calls on Cortex-M33.
#[inline(never)]
unsafe fn bit_sequence_admitted(
    admitted_encoder: &AdmittedEncoder,
    bit_sequence: Option<NonNull<BitSequenceInput>>,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let input_carrier = slice::aligned(bit_sequence).map_err(Status::pointer)?;
    // SAFETY: `aligned` checked the alignment and the extent; the caller guarantees the carrier
    // is readable, and every bit pattern is one.
    let held = unsafe { input_carrier.read() };
    // SAFETY: the caller guarantees the bytes are readable.
    let bytes = unsafe { admission::input(held.bytes) }?;
    let written = admission::admitted(out_written)?;
    let value = value::BitSequenceInput { bit_len: held.bit_len, bytes };
    // SAFETY: the caller guarantees the handle stays as the init export left it.
    let metadata = unsafe { admitted_encoder.bound.view() }?;
    // SAFETY: the carrier was admitted aligned, writable and separated from every buffer.
    let state = unsafe { admitted_encoder.carrier.cast::<ValueEncoding>().as_mut() };
    let lent = state.output();
    // SAFETY: `lent` was validated and separated from every buffer of the call.
    let mut output = unsafe { LentOutput::new(lent, admitted_encoder.separated) };
    match state.progress_mut().push_input_into(
        &metadata,
        &Shape::BitSequence(value),
        0,
        &mut output,
    ) {
        Ok(needed) => {
            // SAFETY: the caller guarantees `written` is writable and separated.
            unsafe { admission::put(written, needed) };
            state.clear_padding();
            Ok(())
        }
        Err(EncodeError::OutputTooSmall { required }) => {
            // SAFETY: the caller guarantees `written` is writable and separated.
            unsafe { admission::put(written, required) };
            Err(Status::OutputTooSmall)
        }
        Err(failure) => Err(encoder::encode_status(failure)),
    }
}

/// Pushes a pre-encoded value or raw array bytes.
///
/// # Safety
///
/// As [`bt_metadata_value_encoder_cursor_encoded_push`].
pub(crate) unsafe fn encoded(
    cursor: Option<NonNull<ValueEncoderCursor>>,
    encoded: Slice,
    out_written: Option<NonNull<usize>>,
    encoding: Encoding,
) -> Result<(), Status> {
    let carrier = encoder::carrier_of(cursor)?;
    // SAFETY: the carrier is admitted aligned and readable, and every bit pattern is a tag.
    if unsafe { carrier.cast::<u32>().read() } != cursor::VALUE_ENCODER_TAG {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: the caller guarantees the value is readable.
    let value = unsafe { admission::input(encoded) }?;
    let written = admission::admitted(out_written)?;
    let writable = written_only(out_written);
    // SAFETY: the carrier holds an encoder state, whose handle the caller guarantees.
    let admitted_encoder = unsafe { encoder(carrier, &writable, [encoded.extent()]) }?;
    let push = match encoding {
        Encoding::Value => Push::Encoded(value),
        Encoding::ByteArray => Push::Bytes(value),
    };
    // SAFETY: the carrier and `written` are separated from every buffer of the call.
    unsafe { admitted_encoder.push(&push, written) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn char_carrier_preserves_its_exact_metadata_value() {
        assert_eq!(character(u32::from('A')), Ok(Scalar::Char('A')));
        assert_eq!(character(0xD800), Ok(NOT_A_SCALAR));
        assert_eq!(character(0x11_0000), Ok(NOT_A_SCALAR));
        assert_eq!(character(MAX_CHARACTER + 1), Err(Status::InvalidArgument));
    }
}
