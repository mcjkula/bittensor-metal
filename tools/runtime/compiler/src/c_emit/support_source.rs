//! Emits `c/src/support.rs`: the unified zero-panic `Sink`, `SeqCursor`, `ExtrinsicCursor`,
//! `Era`, `BitSequence`, and admission/publication primitives shared across generated exports.

/// Returns the complete contents of `c/src/support.rs`.
pub(crate) fn render() -> String {
    let mut output = String::with_capacity(PART_A.len().saturating_add(PART_B.len()));
    output.push_str(PART_A);
    output.push_str(PART_B);
    output
}

/// First half of `c/src/support.rs`: errors, `Sink`, `Era`, and `BitSequence` codecs.
const PART_A: &str = "//! Shared zero-panic runtime primitives for generated C exports.

use core::ptr::{self, NonNull};

use bittensor_c::admission;
use bittensor_c::range::{self, Extent, Lending, RangesError};
use bittensor_c::runtime::mortality::{RuntimeEra, RuntimeOptionalEra};
use bittensor_c::slice::{self, MutSlice, Slice};
use bittensor_c::status::Status;
use bittensor_crypto::hash::blake2b::Blake2b;
use bittensor_crypto::hash::xxhash::XxHash64;
use bittensor_metadata::depth::Depth;
use bittensor_metadata::registry::bits::{BitOrder, BitStore, MAX_BITS};
use bittensor_runtime::cursor::ExtrinsicCursor as CoreExtrinsicCursor;
use bittensor_runtime::era::{self, Era, MortalEra};
use bittensor_scale::{compact, sequence};

/// Failure during SCALE encoding from a caller C carrier.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// Null, misaligned, or invalid pointer/extent argument.
    InvalidArgument,
    /// Caller carrier holds an out-of-domain value (non-0/1 bool, invalid char/UTF-8/tag/era).
    InvalidValue,
    /// Sequence length or encoded size overflows `u32` or `usize`.
    LengthOverflow,
    /// Value nesting exceeded `MAX_TYPE_NESTING`.
    NestingTooDeep,
    /// Output slice is shorter than the encoded length.
    OutputTooSmall,
    /// Input and output memory ranges overlap.
    OverlappingRanges,
}

impl EncodeError {
    /// Maps this encoding failure to its public `BtStatus` code.
    pub const fn to_status(self) -> Status {
        match self {
            Self::InvalidArgument | Self::LengthOverflow => Status::InvalidArgument,
            Self::InvalidValue => Status::RuntimeEncodeMismatch,
            Self::NestingTooDeep => Status::RuntimeNestingTooDeep,
            Self::OutputTooSmall => Status::OutputTooSmall,
            Self::OverlappingRanges => Status::OverlappingRanges,
        }
    }
}

/// Failure during SCALE decoding or wire skipping.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// Wire bytes are truncated, non-canonical, or have an unknown discriminant.
    Malformed,
    /// Value nesting exceeded `MAX_TYPE_NESTING`.
    NestingTooDeep,
}

impl DecodeError {
    /// Maps this decoding failure to its public `BtStatus` code.
    pub const fn to_status(self) -> Status {
        match self {
            Self::Malformed => Status::RuntimeDecodeMalformed,
            Self::NestingTooDeep => Status::RuntimeNestingTooDeep,
        }
    }
}

/// Converts a `Result<(), Status>` into a C `BtStatus`.
pub const fn status(result: Result<(), Status>) -> Status {
    Status::from_result(result)
}

/// Maps a `RangesError` during nested borrow admission into `EncodeError`.
pub const fn ranges_encode_error(error: RangesError) -> EncodeError {
    match error {
        RangesError::InvalidExtent(_) => EncodeError::InvalidArgument,
        RangesError::UnexpectedOverlap => EncodeError::OverlappingRanges,
    }
}

/// Unified SCALE output sink supporting measurement + overlap tracking, direct writing, and
/// streaming hashing without intermediate buffers.
pub enum Sink<'a> {
    /// Measures exact encoded bytes while admitting borrowed child extents against outputs.
    Measure {
        /// Bytes accumulated so far.
        len: usize,
        /// Tracks overlaps against writable output/length ranges.
        lending: &'a mut Lending,
    },
    /// Writes directly into a pre-sized exclusive output slice.
    Write {
        /// Target output buffer.
        out: &'a mut [u8],
        /// Next write cursor position.
        pos: usize,
    },
    /// Streams bytes into BLAKE2b-128.
    Blake2_128(Blake2b<16>),
    /// Streams bytes into BLAKE2b-256.
    Blake2_256(Blake2b<32>),
    /// Streams bytes into Twox64 (seed 0).
    Twox64(XxHash64),
    /// Streams bytes into Twox128 (seeds 0, 1).
    Twox128(XxHash64, XxHash64),
    /// Streams bytes into Twox256 (seeds 0, 1, 2, 3).
    Twox256(XxHash64, XxHash64, XxHash64, XxHash64),
}

impl<'a> Sink<'a> {
    /// Creates a measuring sink over `lending`.
    pub const fn measure(lending: &'a mut Lending) -> Self {
        Self::Measure { len: 0, lending }
    }

    /// Creates a writing sink over `out`.
    pub const fn write(out: &'a mut [u8]) -> Self {
        Self::Write { out, pos: 0 }
    }

    /// Returns bytes accumulated by `Measure` or written by `Write`.
    pub const fn position(&self) -> usize {
        match self {
            Self::Measure { len, .. } => *len,
            Self::Write { pos, .. } => *pos,
            Self::Blake2_128(_)
            | Self::Blake2_256(_)
            | Self::Twox64(_)
            | Self::Twox128(_, _)
            | Self::Twox256(_, _, _, _) => 0,
        }
    }

    /// Records a borrowed caller buffer extent during the measuring pass.
    pub fn borrow(&mut self, extent: Extent) -> Result<(), EncodeError> {
        if let Self::Measure { lending, .. } = self {
            lending.borrow(extent).map_err(ranges_encode_error)?;
        }
        Ok(())
    }

    /// Emits a single byte.
    pub fn write_byte(&mut self, byte: u8) -> Result<(), EncodeError> {
        self.write_bytes(&[byte])
    }

    /// Emits `bytes` into the active sink.
    pub fn write_bytes(&mut self, bytes: &[u8]) -> Result<(), EncodeError> {
        match self {
            Self::Measure { len, .. } => {
                *len = len.checked_add(bytes.len()).ok_or(EncodeError::LengthOverflow)?;
                Ok(())
            }
            Self::Write { out, pos } => {
                let end = pos.checked_add(bytes.len()).ok_or(EncodeError::OutputTooSmall)?;
                let slot = out.get_mut(*pos..end).ok_or(EncodeError::OutputTooSmall)?;
                slot.copy_from_slice(bytes);
                *pos = end;
                Ok(())
            }
            Self::Blake2_128(hasher) => {
                hasher.update_public(bytes);
                Ok(())
            }
            Self::Blake2_256(hasher) => {
                hasher.update_public(bytes);
                Ok(())
            }
            Self::Twox64(h0) => {
                h0.update(bytes);
                Ok(())
            }
            Self::Twox128(h0, h1) => {
                h0.update(bytes);
                h1.update(bytes);
                Ok(())
            }
            Self::Twox256(h0, h1, h2, h3) => {
                h0.update(bytes);
                h1.update(bytes);
                h2.update(bytes);
                h3.update(bytes);
                Ok(())
            }
        }
    }

    /// Emits a canonical SCALE compact integer.
    pub fn write_compact(&mut self, value: u128) -> Result<(), EncodeError> {
        let mut buf = [0u8; compact::MAX_ENCODED_BYTES];
        let written = compact::encode_into(value, &mut buf).map_err(|_| EncodeError::OutputTooSmall)?;
        let bytes = buf.get(..written).ok_or(EncodeError::OutputTooSmall)?;
        self.write_bytes(bytes)
    }

    /// Emits a validated `BtBool` (`0` or `1`).
    pub fn write_bool(&mut self, value: u8) -> Result<(), EncodeError> {
        if value > 1 {
            return Err(EncodeError::InvalidValue);
        }
        self.write_byte(value)
    }

    /// Emits a validated Unicode scalar `char` (`u32` LE).
    pub fn write_char(&mut self, value: u32) -> Result<(), EncodeError> {
        if char::from_u32(value).is_none() {
            return Err(EncodeError::InvalidValue);
        }
        self.write_bytes(&value.to_le_bytes())
    }

    /// Emits a raw `BtSlice` as SCALE `Vec<u8>` (compact length + bytes).
    ///
    /// # Safety
    ///
    /// Caller lends `slice` for reads for the duration of the FFI call.
    pub unsafe fn write_byte_slice(&mut self, slice: Slice) -> Result<(), EncodeError> {
        self.borrow(slice.extent())?;
        let bytes = unsafe { slice.bytes() }.map_err(|_| EncodeError::InvalidArgument)?;
        let count = u32::try_from(bytes.len()).map_err(|_| EncodeError::LengthOverflow)?;
        self.write_compact(u128::from(count))?;
        self.write_bytes(bytes)
    }

    /// Emits a UTF-8 `BtSlice` as SCALE `str` (compact length + validated UTF-8 bytes).
    ///
    /// # Safety
    ///
    /// Caller lends `slice` for reads for the duration of the FFI call.
    pub unsafe fn write_str_slice(&mut self, slice: Slice) -> Result<(), EncodeError> {
        self.borrow(slice.extent())?;
        let bytes = unsafe { slice.bytes() }.map_err(|_| EncodeError::InvalidArgument)?;
        if core::str::from_utf8(bytes).is_err() {
            return Err(EncodeError::InvalidValue);
        }
        let count = u32::try_from(bytes.len()).map_err(|_| EncodeError::LengthOverflow)?;
        self.write_compact(u128::from(count))?;
        self.write_bytes(bytes)
    }
}

/// Validates and reads a pointer to one element of `T`, borrowing its extent into `sink`.
pub fn admit_child_ptr<T>(ptr: *const T, sink: &mut Sink<'_>) -> Result<NonNull<T>, EncodeError> {
    let non_null = NonNull::new(ptr.cast_mut()).ok_or(EncodeError::InvalidArgument)?;
    if !non_null.addr().get().is_multiple_of(align_of::<T>()) {
        return Err(EncodeError::InvalidArgument);
    }
    sink.borrow(Extent::elements(ptr, 1))?;
    Ok(non_null)
}

/// Validates a non-byte slice pointer + length and borrows its extent into `sink`.
pub fn admit_slice_ptr<T>(
    ptr: *const T,
    len: usize,
    sink: &mut Sink<'_>,
) -> Result<(u32, *const T), EncodeError> {
    let count = u32::try_from(len).map_err(|_| EncodeError::LengthOverflow)?;
    if len == 0 {
        if !ptr.is_null() && !(ptr as usize).is_multiple_of(align_of::<T>()) {
            return Err(EncodeError::InvalidArgument);
        }
        return Ok((0, ptr));
    }
    if ptr.is_null() || !(ptr as usize).is_multiple_of(align_of::<T>()) {
        return Err(EncodeError::InvalidArgument);
    }
    let extent = Extent::elements(ptr, len);
    let range = extent.range().map_err(|_| EncodeError::InvalidArgument)?;
    if let Some(r) = range
        && isize::try_from(r.len()).is_err()
    {
        return Err(EncodeError::InvalidArgument);
    }
    sink.borrow(extent)?;
    Ok((count, ptr))
}

/// Creates a `BtSlice` borrowing `bytes` (null pointer when empty).
pub const fn slice_from_bytes(bytes: &[u8]) -> Slice {
    if bytes.is_empty() {
        Slice { ptr: ptr::null(), len: 0 }
    } else {
        Slice { ptr: bytes.as_ptr(), len: bytes.len() }
    }
}

/// Reads an exact `N`-byte chunk from the front of `input`.
pub fn take_chunk<const N: usize>(input: &[u8]) -> Result<([u8; N], &[u8]), DecodeError> {
    let Some((&chunk, rest)) = input.split_first_chunk::<N>() else {
        return Err(DecodeError::Malformed);
    };
    Ok((chunk, rest))
}

/// Decodes a canonical `bool` (`0` or `1`).
pub fn decode_bool(input: &[u8]) -> Result<(u8, &[u8]), DecodeError> {
    let ([b], rest) = take_chunk::<1>(input)?;
    if b > 1 {
        return Err(DecodeError::Malformed);
    }
    Ok((b, rest))
}

/// Decodes a canonical Unicode scalar `char` (`u32` LE).
pub fn decode_char(input: &[u8]) -> Result<(u32, &[u8]), DecodeError> {
    let (bytes, rest) = take_chunk::<4>(input)?;
    let value = u32::from_le_bytes(bytes);
    if char::from_u32(value).is_none() {
        return Err(DecodeError::Malformed);
    }
    Ok((value, rest))
}

/// Decodes a SCALE `Vec<u8>` byte slice.
pub fn decode_bytes<'a>(input: &'a [u8], depth: Depth) -> Result<(&'a [u8], &'a [u8]), DecodeError> {
    let (len, rest) = sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let _ = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    }
    let Some((bytes, tail)) = rest.split_at_checked(len) else {
        return Err(DecodeError::Malformed);
    };
    Ok((bytes, tail))
}

/// Decodes a SCALE UTF-8 `str` slice.
pub fn decode_str(input: &[u8]) -> Result<(&[u8], &[u8]), DecodeError> {
    let (len, rest) = sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let Some((bytes, tail)) = rest.split_at_checked(len) else {
        return Err(DecodeError::Malformed);
    };
    if core::str::from_utf8(bytes).is_err() {
        return Err(DecodeError::Malformed);
    }
    Ok((bytes, tail))
}

/// Encodes a `BtRuntimeOptionalEra` from its scalar fields without reading C struct padding.
pub fn encode_era(
    present: u8,
    period: u64,
    phase: u64,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match present {
        0 => sink.write_byte(0),
        1 => {
            let _ = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            let mortal = MortalEra::new(period, phase);
            if mortal.period() != period || mortal.phase() != phase {
                return Err(EncodeError::InvalidValue);
            }
            let (bytes, len) = Era::Mortal(mortal).to_wire();
            let slice = bytes.get(..len).ok_or(EncodeError::InvalidValue)?;
            sink.write_bytes(slice)
        }
        _ => Err(EncodeError::InvalidValue),
    }
}

/// Decodes a Substrate `Era` into `BtRuntimeOptionalEra`.
pub fn decode_era(
    input: &[u8],
    depth: Depth,
) -> Result<(RuntimeOptionalEra, &[u8]), DecodeError> {
    let (decoded, consumed) = era::decode(input).map_err(|_| DecodeError::Malformed)?;
    let rest = input.get(consumed..).ok_or(DecodeError::Malformed)?;
    let value = match decoded {
        Era::Immortal => RuntimeOptionalEra {
            value: RuntimeEra { period: 0, phase: 0 },
            present: 0,
            tail: [0; align_of::<u64>() - 1],
        },
        Era::Mortal(mortal) => {
            let _ = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
            RuntimeOptionalEra {
                value: RuntimeEra { period: mortal.period(), phase: mortal.phase() },
                present: 1,
                tail: [0; align_of::<u64>() - 1],
            }
        }
    };
    Ok((value, rest))
}

/// Skips and validates a Substrate `Era`.
pub fn skip_era(input: &[u8], depth: Depth) -> Result<&[u8], DecodeError> {
    let (_, rest) = decode_era(input, depth)?;
    Ok(rest)
}

/// Byte width of one `BitStore` element.
const fn bit_store_bytes(store: BitStore) -> usize {
    match store {
        BitStore::U8 => 1,
        BitStore::U16 => 2,
        BitStore::U32 => 4,
        BitStore::U64 => 8,
    }
}

/// Computes the exact storage byte count for `bit_length` bits in `store`.
fn bit_storage_len(bit_length: u32, store: BitStore) -> Option<usize> {
    if bit_length > MAX_BITS {
        return None;
    }
    let unit_bytes = bit_store_bytes(store);
    let unit_bits = u32::try_from(unit_bytes.checked_mul(8)?).ok()?;
    let units = usize::try_from(bit_length.div_ceil(unit_bits)).ok()?;
    units.checked_mul(unit_bytes)
}

/// Checks that unused trailing bits in the final `store` word of `bytes` are zero.
fn bit_padding_zero(bytes: &[u8], bit_length: u32, store: BitStore, order: BitOrder) -> bool {
    let unit_bytes = bit_store_bytes(store);
    let unit_bits = match u32::try_from(unit_bytes.saturating_mul(8)) {
        Ok(bits) => bits,
        Err(_) => return false,
    };
    let rem = bit_length % unit_bits;
    if rem == 0 {
        return true;
    }
    let Some(start) = bytes.len().checked_sub(unit_bytes) else { return false };
    let Some(last) = bytes.get(start..) else { return false };
    let mut word: u64 = 0;
    for (index, &byte) in last.iter().enumerate() {
        word |= u64::from(byte).unbounded_shl(u32::try_from(index.saturating_mul(8)).unwrap_or(0));
    }
    let active_mask = match order {
        BitOrder::Lsb0 => 1u64.unbounded_shl(rem).wrapping_sub(1),
        BitOrder::Msb0 => {
            let full = if unit_bits == 64 { u64::MAX } else { 1u64.unbounded_shl(unit_bits).wrapping_sub(1) };
            let unused = unit_bits.saturating_sub(rem);
            full & !1u64.unbounded_shl(unused).wrapping_sub(1)
        }
    };
    (word & !active_mask) == 0
}

/// Encodes a canonical `BitSequence` (`bit_length` + `storage`).
///
/// # Safety
///
/// Caller lends `storage` for reads for the duration of the FFI call.
pub unsafe fn encode_bit_sequence(
    bit_length: u32,
    storage: Slice,
    store: BitStore,
    order: BitOrder,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    let expected = bit_storage_len(bit_length, store).ok_or(EncodeError::InvalidValue)?;
    sink.borrow(storage.extent())?;
    let bytes = unsafe { storage.bytes() }.map_err(|_| EncodeError::InvalidArgument)?;
    if bytes.len() != expected || !bit_padding_zero(bytes, bit_length, store, order) {
        return Err(EncodeError::InvalidValue);
    }
    sink.write_compact(u128::from(bit_length))?;
    sink.write_bytes(bytes)
}

/// Decodes and validates a canonical `BitSequence`.
pub fn decode_bit_sequence(
    input: &[u8],
    store: BitStore,
    order: BitOrder,
) -> Result<(u32, Slice, &[u8]), DecodeError> {
    let (bit_length, rest): (u32, &[u8]) =
        compact::decode(input).map_err(|_| DecodeError::Malformed)?;
    let expected = bit_storage_len(bit_length, store).ok_or(DecodeError::Malformed)?;
    let Some((bytes, tail)) = rest.split_at_checked(expected) else {
        return Err(DecodeError::Malformed);
    };
    if !bit_padding_zero(bytes, bit_length, store, order) {
        return Err(DecodeError::Malformed);
    }
    Ok((bit_length, slice_from_bytes(bytes), tail))
}
";

/// Second half of `c/src/support.rs`: `SeqCursor`, `ExtrinsicCursor`, and FFI publication helpers.
const PART_B: &str = r#"
/// Provenance-preserving internal state of every deduplicated `Bt<Stem><Elem>Cursor`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct SeqCursorState {
    /// Codec tag identifying the wire element type.
    pub tag: u32,
    /// Number of unread items remaining.
    pub remaining: u32,
    /// Pointer to the start of the borrowed sequence bytes.
    pub ptr: *const u8,
    /// Total byte length of the borrowed sequence bytes.
    pub len: usize,
    /// Current byte offset within `ptr[..len]`.
    pub offset: usize,
}

/// Padding bytes filling `SeqCursor` to 40 bytes.
const SEQ_CURSOR_TAIL: usize = 40 - size_of::<SeqCursorState>();

/// 40-byte 8-byte-aligned sequence cursor matching `BT_ALIGN(8) uint8_t storage[40]`.
#[derive(Clone, Copy)]
#[repr(C, align(8))]
pub struct SeqCursor {
    /// Active cursor state.
    pub state: SeqCursorState,
    /// Zeroed trailing bytes.
    pub tail: [u8; SEQ_CURSOR_TAIL],
}

const _: () = assert!(
    size_of::<SeqCursor>() == 40 && align_of::<SeqCursor>() == 8,
    "SeqCursor ABI must match BT_ALIGN(8) uint8_t storage[40]",
);

impl SeqCursor {
    /// Constructs a validated cursor over `bytes` with `remaining` elements under `tag`.
    pub fn new(tag: u32, remaining: u32, bytes: &[u8]) -> Self {
        Self {
            state: SeqCursorState {
                tag,
                remaining,
                ptr: if bytes.is_empty() { ptr::null() } else { bytes.as_ptr() },
                len: bytes.len(),
                offset: 0,
            },
            tail: [0; SEQ_CURSOR_TAIL],
        }
    }

    /// Validates cursor invariants and returns the borrowed `Slice` extent.
    pub fn admit_slice(&self) -> Result<Slice, Status> {
        if self.tail != [0; SEQ_CURSOR_TAIL] || self.state.offset > self.state.len {
            return Err(Status::InvalidArgument);
        }
        if self.state.remaining == 0 && self.state.offset != self.state.len {
            return Err(Status::InvalidArgument);
        }
        let slice = Slice { ptr: self.state.ptr, len: self.state.len };
        let _ = slice.extent().range().map_err(Status::extent)?;
        Ok(slice)
    }
}

/// Bytes between the extrinsic cursor tag and the pointer-aligned `Slice`.
const EXT_RESERVED: usize = align_of::<usize>() - size_of::<u32>();

/// Internal state of `Bt<Stem>ExtrinsicCursor`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct ExtrinsicCursorState {
    /// Cursor magic tag.
    pub tag: u32,
    /// Zero padding before `encoded`.
    pub reserved: [u8; EXT_RESERVED],
    /// Borrowed extrinsic bytes.
    pub encoded: Slice,
    /// Four-word core extrinsic walk state.
    pub core: CoreExtrinsicCursor,
}

/// Padding bytes filling `ExtrinsicCursor` to 48 bytes.
const EXT_CURSOR_TAIL: usize = 48 - size_of::<ExtrinsicCursorState>();

/// 48-byte 8-byte-aligned extrinsic cursor matching `BT_ALIGN(8) uint8_t storage[48]`.
#[derive(Clone, Copy)]
#[repr(C, align(8))]
pub struct ExtrinsicCursor {
    /// Active cursor state.
    pub state: ExtrinsicCursorState,
    /// Zeroed trailing bytes.
    pub tail: [u8; EXT_CURSOR_TAIL],
}

const _: () = assert!(
    size_of::<ExtrinsicCursor>() == 48 && align_of::<ExtrinsicCursor>() == 8,
    "ExtrinsicCursor ABI must match BT_ALIGN(8) uint8_t storage[48]",
);

/// Runs two-pass measure-then-write publication for a dynamic encoder with one input struct `T`.
///
/// # Safety
///
/// Caller lends `input` (when `requires_input` is true), `out`, and `out_written` for the call.
pub unsafe fn publish_dynamic<T, F>(
    input: Option<NonNull<T>>,
    out: MutSlice,
    out_written: Option<NonNull<usize>>,
    encode: F,
) -> Result<(), Status>
where
    F: Fn(*const T, &mut Sink<'_>) -> Result<(), EncodeError>,
{
    let input_ptr = admission::admitted_struct(input)?;
    let written = admission::admitted(out_written)?;
    let out_extent = out.extent();
    let _ = out_extent.range().map_err(Status::extent)?;
    let len_extent = Extent::pointee(Some(written));
    let separated =
        range::admit([out_extent, len_extent], [Extent::pointee(Some(input_ptr))])
            .map_err(Status::ranges)?;
    let empty = Extent::elements(ptr::null::<u8>(), 0);
    let mut lending = Lending::new(&[out_extent, empty], &[len_extent, empty])
        .map_err(Status::extent)?;
    let mut measurer = Sink::measure(&mut lending);
    encode(input_ptr.as_ptr().cast_const(), &mut measurer).map_err(EncodeError::to_status)?;
    let required = measurer.position();
    if out.len < required {
        unsafe { written.write_unaligned(required) };
        return Err(Status::OutputTooSmall);
    }
    if lending.reaches([required, 0]) {
        return Err(Status::OverlappingRanges);
    }
    let target = unsafe { out.zeroed_prefix(required, separated) }.map_err(Status::extent)?;
    let mut writer = Sink::write(target);
    encode(input_ptr.as_ptr().cast_const(), &mut writer).map_err(EncodeError::to_status)?;
    if writer.position() != required {
        return Err(Status::RuntimeEncodeMismatch);
    }
    unsafe { written.write_unaligned(required) };
    Ok(())
}

/// Runs two-pass measure-then-write publication for a dynamic encoder with no input struct.
///
/// # Safety
///
/// Caller lends `out` and `out_written` for the call.
pub unsafe fn publish_dynamic_empty<F>(
    out: MutSlice,
    out_written: Option<NonNull<usize>>,
    encode: F,
) -> Result<(), Status>
where
    F: Fn(&mut Sink<'_>) -> Result<(), EncodeError>,
{
    let written = admission::admitted(out_written)?;
    let out_extent = out.extent();
    let _ = out_extent.range().map_err(Status::extent)?;
    let len_extent = Extent::pointee(Some(written));
    let separated = range::admit([out_extent, len_extent], []).map_err(Status::ranges)?;
    let empty = Extent::elements(ptr::null::<u8>(), 0);
    let mut lending = Lending::new(&[out_extent, empty], &[len_extent, empty])
        .map_err(Status::extent)?;
    let mut measurer = Sink::measure(&mut lending);
    encode(&mut measurer).map_err(EncodeError::to_status)?;
    let required = measurer.position();
    if out.len < required {
        unsafe { written.write_unaligned(required) };
        return Err(Status::OutputTooSmall);
    }
    let target = unsafe { out.zeroed_prefix(required, separated) }.map_err(Status::extent)?;
    let mut writer = Sink::write(target);
    encode(&mut writer).map_err(EncodeError::to_status)?;
    if writer.position() != required {
        return Err(Status::RuntimeEncodeMismatch);
    }
    unsafe { written.write_unaligned(required) };
    Ok(())
}

/// Runs two-pass measure-then-write publication for a fixed-size call encoder (`uint8_t out[N]`).
///
/// # Safety
///
/// Caller lends `input` and `out` (`N` writable bytes) for the call.
pub unsafe fn publish_fixed<const N: usize, T, F>(
    input: Option<NonNull<T>>,
    out: Option<NonNull<u8>>,
    encode: F,
) -> Result<(), Status>
where
    F: Fn(*const T, &mut Sink<'_>) -> Result<(), EncodeError>,
{
    let input_ptr = admission::admitted_struct(input)?;
    let out_ptr = slice::unaligned(out).map_err(Status::pointer)?;
    let out_extent = Extent::elements(out_ptr.as_ptr().cast_const(), N);
    let separated =
        range::admit([out_extent], [Extent::pointee(Some(input_ptr))]).map_err(Status::ranges)?;
    let empty = Extent::elements(ptr::null::<u8>(), 0);
    let mut lending = Lending::new(&[out_extent, empty], &[empty, empty])
        .map_err(Status::extent)?;
    let mut measurer = Sink::measure(&mut lending);
    encode(input_ptr.as_ptr().cast_const(), &mut measurer).map_err(EncodeError::to_status)?;
    if measurer.position() != N {
        return Err(Status::RuntimeEncodeMismatch);
    }
    if lending.reaches([N, 0]) {
        return Err(Status::OverlappingRanges);
    }
    let slice = MutSlice { ptr: out_ptr.as_ptr(), len: N };
    let target = unsafe { slice.zeroed_prefix(N, separated) }.map_err(Status::extent)?;
    let mut writer = Sink::write(target);
    encode(input_ptr.as_ptr().cast_const(), &mut writer).map_err(EncodeError::to_status)?;
    if writer.position() != N {
        return Err(Status::RuntimeEncodeMismatch);
    }
    Ok(())
}

/// Publishes a 2-byte fixed call with no input arguments (`[pallet, call]`).
///
/// # Safety
///
/// Caller lends 2 writable bytes at `out`.
pub unsafe fn publish_fixed_empty(
    pallet: u8,
    call: u8,
    out: Option<NonNull<u8>>,
) -> Result<(), Status> {
    let out_ptr = slice::unaligned(out).map_err(Status::pointer)?;
    let out_extent = Extent::elements(out_ptr.as_ptr().cast_const(), 2);
    let _ = range::admit([out_extent], []).map_err(Status::ranges)?;
    unsafe { out_ptr.cast::<[u8; 2]>().write_unaligned([pallet, call]) };
    Ok(())
}

/// Runs two-pass validate-then-write decoding from caller `encoded` into `out_value`.
///
/// # Safety
///
/// Caller lends `encoded` for reads and `out_value` for an aligned write.
pub unsafe fn decode_external<T, S, D>(
    encoded: Slice,
    out_value: Option<NonNull<T>>,
    skip: S,
    decode: D,
) -> Result<(), Status>
where
    S: Fn(&[u8]) -> Result<&[u8], DecodeError>,
    D: Fn(&[u8], *mut T) -> Result<&[u8], DecodeError>,
{
    let input = unsafe { encoded.bytes() }.map_err(Status::extent)?;
    let output = admission::admitted_struct(out_value)?;
    let _ = range::admit([Extent::pointee(Some(output))], [encoded.extent()])
        .map_err(Status::ranges)?;
    let rest = skip(input).map_err(DecodeError::to_status)?;
    if !rest.is_empty() {
        return Err(Status::RuntimeDecodeMalformed);
    }
    unsafe { output.as_ptr().write_bytes(0, 1) };
    let rest2 = decode(input, output.as_ptr()).map_err(DecodeError::to_status)?;
    if !rest2.is_empty() {
        return Err(Status::RuntimeDecodeMalformed);
    }
    Ok(())
}

/// Validates a unit (zero-sized) external decoded payload.
///
/// # Safety
///
/// Caller lends `encoded` for reads.
pub unsafe fn decode_external_unit<S>(encoded: Slice, skip: S) -> Result<(), Status>
where
    S: Fn(&[u8]) -> Result<&[u8], DecodeError>,
{
    let input = unsafe { encoded.bytes() }.map_err(Status::extent)?;
    let rest = skip(input).map_err(DecodeError::to_status)?;
    if !rest.is_empty() {
        return Err(Status::RuntimeDecodeMalformed);
    }
    Ok(())
}

/// Decodes embedded constant or custom-value static bytes into `out_value`.
///
/// # Safety
///
/// Caller lends `out_value` for an aligned write.
pub unsafe fn decode_embedded<T, S, D>(
    embedded: &'static [u8],
    out_value: Option<NonNull<T>>,
    skip: S,
    decode: D,
) -> Result<(), Status>
where
    S: Fn(&[u8]) -> Result<&[u8], DecodeError>,
    D: Fn(&[u8], *mut T) -> Result<&[u8], DecodeError>,
{
    let output = admission::admitted_struct(out_value)?;
    let embedded_extent = Extent::elements(embedded.as_ptr(), embedded.len());
    let _ = range::admit([Extent::pointee(Some(output))], [embedded_extent])
        .map_err(Status::ranges)?;
    let rest = skip(embedded).map_err(DecodeError::to_status)?;
    if !rest.is_empty() {
        return Err(Status::RuntimeDecodeMalformed);
    }
    unsafe { output.as_ptr().write_bytes(0, 1) };
    let rest2 = decode(embedded, output.as_ptr()).map_err(DecodeError::to_status)?;
    if !rest2.is_empty() {
        return Err(Status::RuntimeDecodeMalformed);
    }
    Ok(())
}

/// Runs two-pass dual-output publication for a transaction extension encoder.
///
/// # Safety
///
/// Caller lends `input` (when `T` is non-empty), `value_out`, `value_written`, `implicit_out`,
/// and `implicit_written` for the call.
pub unsafe fn publish_extension<T, Fe, Fi>(
    input: Option<NonNull<T>>,
    value_out: MutSlice,
    value_written: Option<NonNull<usize>>,
    implicit_out: MutSlice,
    implicit_written: Option<NonNull<usize>>,
    encode_value: Fe,
    encode_implicit: Fi,
) -> Result<(), Status>
where
    Fe: Fn(*const T, &mut Sink<'_>) -> Result<(), EncodeError>,
    Fi: Fn(*const T, &mut Sink<'_>) -> Result<(), EncodeError>,
{
    let input_ptr = if size_of::<T>() == 0 {
        NonNull::dangling()
    } else {
        admission::admitted_struct(input)?
    };
    let val_w = admission::admitted(value_written)?;
    let imp_w = admission::admitted(implicit_written)?;
    let val_ext = value_out.extent();
    let imp_ext = implicit_out.extent();
    let _ = val_ext.range().map_err(Status::extent)?;
    let _ = imp_ext.range().map_err(Status::extent)?;
    let val_len_ext = Extent::pointee(Some(val_w));
    let imp_len_ext = Extent::pointee(Some(imp_w));
    let in_ext = if size_of::<T>() == 0 {
        Extent::elements(ptr::null::<u8>(), 0)
    } else {
        Extent::pointee(Some(input_ptr))
    };
    let separated =
        range::admit([val_ext, val_len_ext, imp_ext, imp_len_ext], [in_ext])
            .map_err(Status::ranges)?;
    let mut lending = Lending::new(&[val_ext, imp_ext], &[val_len_ext, imp_len_ext])
        .map_err(Status::extent)?;
    let mut m_val = Sink::measure(&mut lending);
    encode_value(input_ptr.as_ptr().cast_const(), &mut m_val).map_err(EncodeError::to_status)?;
    let req_val = m_val.position();
    let mut m_imp = Sink::measure(&mut lending);
    encode_implicit(input_ptr.as_ptr().cast_const(), &mut m_imp).map_err(EncodeError::to_status)?;
    let req_imp = m_imp.position();
    if value_out.len < req_val || implicit_out.len < req_imp {
        unsafe { val_w.write_unaligned(req_val) };
        unsafe { imp_w.write_unaligned(req_imp) };
        return Err(Status::OutputTooSmall);
    }
    if lending.reaches([req_val, req_imp]) {
        return Err(Status::OverlappingRanges);
    }
    let val_buf = unsafe { value_out.zeroed_prefix(req_val, separated) }.map_err(Status::extent)?;
    let imp_buf =
        unsafe { implicit_out.zeroed_prefix(req_imp, separated) }.map_err(Status::extent)?;
    let mut w_val = Sink::write(val_buf);
    encode_value(input_ptr.as_ptr().cast_const(), &mut w_val).map_err(EncodeError::to_status)?;
    let mut w_imp = Sink::write(imp_buf);
    encode_implicit(input_ptr.as_ptr().cast_const(), &mut w_imp).map_err(EncodeError::to_status)?;
    if w_val.position() != req_val || w_imp.position() != req_imp {
        return Err(Status::RuntimeEncodeMismatch);
    }
    unsafe { val_w.write_unaligned(req_val) };
    unsafe { imp_w.write_unaligned(req_imp) };
    Ok(())
}

/// Streams one storage key component into `sink` under `hasher` (`0`=Blake2_128, `1`=Blake2_256,
/// `2`=Blake2_128Concat, `3`=Twox128, `4`=Twox256, `5`=Twox64Concat, `6`=Identity).
pub fn encode_hashed_key<F>(
    hasher_tag: u8,
    sink: &mut Sink<'_>,
    encode_raw: F,
) -> Result<(), EncodeError>
where
    F: Fn(&mut Sink<'_>) -> Result<(), EncodeError>,
{
    match sink {
        Sink::Measure { len, lending } => {
            let mut key_measurer = Sink::measure(lending);
            encode_raw(&mut key_measurer)?;
            let raw_len = key_measurer.position();
            let added = match hasher_tag {
                0 | 3 => 16usize,
                1 | 4 => 32usize,
                2 => 16usize.checked_add(raw_len).ok_or(EncodeError::LengthOverflow)?,
                5 => 8usize.checked_add(raw_len).ok_or(EncodeError::LengthOverflow)?,
                6 => raw_len,
                _ => return Err(EncodeError::InvalidArgument),
            };
            *len = len.checked_add(added).ok_or(EncodeError::LengthOverflow)?;
            Ok(())
        }
        Sink::Write { .. } => match hasher_tag {
            0 | 2 => {
                let mut h = Sink::Blake2_128(Blake2b::EMPTY);
                encode_raw(&mut h)?;
                if let Sink::Blake2_128(mut state) = h {
                    let mut digest = [0u8; 16];
                    state.finalize_public(&mut digest);
                    sink.write_bytes(&digest)?;
                }
                if hasher_tag == 2 {
                    encode_raw(sink)?;
                }
                Ok(())
            }
            1 => {
                let mut h = Sink::Blake2_256(Blake2b::EMPTY);
                encode_raw(&mut h)?;
                if let Sink::Blake2_256(mut state) = h {
                    let mut digest = [0u8; 32];
                    state.finalize_public(&mut digest);
                    sink.write_bytes(&digest)?;
                }
                Ok(())
            }
            3 => {
                let mut h = Sink::Twox128(XxHash64::with_seed(0), XxHash64::with_seed(1));
                encode_raw(&mut h)?;
                if let Sink::Twox128(h0, h1) = h {
                    sink.write_bytes(&h0.finish().to_le_bytes())?;
                    sink.write_bytes(&h1.finish().to_le_bytes())?;
                }
                Ok(())
            }
            4 => {
                let mut h = Sink::Twox256(
                    XxHash64::with_seed(0),
                    XxHash64::with_seed(1),
                    XxHash64::with_seed(2),
                    XxHash64::with_seed(3),
                );
                encode_raw(&mut h)?;
                if let Sink::Twox256(h0, h1, h2, h3) = h {
                    sink.write_bytes(&h0.finish().to_le_bytes())?;
                    sink.write_bytes(&h1.finish().to_le_bytes())?;
                    sink.write_bytes(&h2.finish().to_le_bytes())?;
                    sink.write_bytes(&h3.finish().to_le_bytes())?;
                }
                Ok(())
            }
            5 => {
                let mut h = Sink::Twox64(XxHash64::with_seed(0));
                encode_raw(&mut h)?;
                if let Sink::Twox64(h0) = h {
                    sink.write_bytes(&h0.finish().to_le_bytes())?;
                }
                encode_raw(sink)
            }
            6 => encode_raw(sink),
            _ => Err(EncodeError::InvalidArgument),
        },
        _ => Err(EncodeError::InvalidArgument),
    }
}
"#;
