//! The value encoder cursor exports over a metadata handle.
//!
//! An encoder starts on a type, a call, a storage key, or the parameters of a runtime API method
//! or a view function, and writes each pushed value to the output it was started with; an empty
//! output measures.

use core::ptr::NonNull;

use metadata::decode::{QueryError, open};
use metadata::encoder::EncodeError;
use metadata::encoder::cursor::progress::Prepared;
use metadata::registry::TypeId;
use metadata::registry::path::Path;
use metadata::value;

use crate::admission;
use crate::metadata::cursor::{ValueEncoderCursor, ValueEncoding};
use crate::metadata::handle::{AdmittedMetadata, Metadata};
use crate::metadata::node::Primitive;
use crate::metadata::query::{
    self, MetadataCall, MetadataRuntimeApiMethod, MetadataStorageEntry, MetadataViewFunction, Names,
};
use crate::range::{Extent, Separated};
use crate::slice::{self, MutSlice, Slice};
use crate::status::Status;

mod push;

/// The header's `BittensorMetalBitSequenceInput`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct BitSequenceInput {
    /// Number of bits.
    pub bit_len: u32,
    /// The stored bits.
    pub bytes: Slice,
}

const _: () = assert!(
    size_of::<BitSequenceInput>() == size_of::<usize>() + size_of::<Slice>()
        && align_of::<BitSequenceInput>() == align_of::<usize>(),
    "BittensorMetalBitSequenceInput layout",
);

/// Prepares one named encoder target from a metadata view and name pair.
type PrepareNamed = fn(&open::MetadataView<'_, '_>, &[u8], &[u8]) -> Result<Prepared, EncodeError>;

/// The status of a failed encoder step.
pub(crate) const fn encode_status(failure: EncodeError) -> Status {
    match failure {
        EncodeError::InvalidCursor => Status::InvalidArgument,
        EncodeError::UnknownCall => Status::RuntimeUnknownCall,
        EncodeError::UnknownStorageEntry => Status::RuntimeUnknownStorageEntry,
        EncodeError::UnknownApiMethod => Status::RuntimeUnknownApiMethod,
        EncodeError::UnknownViewFunction => Status::RuntimeUnknownViewFunction,
        EncodeError::UnknownType => Status::RuntimeUnknownType,
        EncodeError::NestingTooDeep => Status::MetadataNestingTooDeep,
        EncodeError::InvalidField
        | EncodeError::InvalidValue
        | EncodeError::ExpectedFieldBoundary
        | EncodeError::LengthOverflow
        | EncodeError::Malformed
        | EncodeError::Incomplete => Status::RuntimeEncodeMismatch,
    }
}

/// Starts `out_cursor` on one value of the type `type_id`, written to `out`.
///
/// # Safety
///
/// `metadata`, when not null, is a handle `bittensor_metal_metadata_init` wrote; `out`, when not
/// empty, describes writable bytes that stay lent to the encoder while it is used; `out_cursor`,
/// when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_value_encoder_cursor_type_init(
    metadata: Option<NonNull<Metadata>>,
    type_id: u32,
    output: MutSlice,
    out_cursor: Option<NonNull<ValueEncoderCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { type_init(metadata, type_id, output, out_cursor) })
}

/// Starts `out_cursor` on the call `call`, written to `out`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_encoder_cursor_type_init`]; `call`, when not null,
/// addresses a pair of slices that describe readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_value_encoder_cursor_call_init(
    metadata: Option<NonNull<Metadata>>,
    call: Option<NonNull<MetadataCall>>,
    output: MutSlice,
    output_cursor: Option<NonNull<ValueEncoderCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        named_init(metadata, call.map(NonNull::cast), output, output_cursor, Prepared::call)
    })
}

/// Starts `output_cursor` on a key of the storage entry `entry`, written to `output`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_encoder_cursor_call_init`], with `entry` for `call`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_value_encoder_cursor_storage_key_init(
    metadata: Option<NonNull<Metadata>>,
    entry: Option<NonNull<MetadataStorageEntry>>,
    output: MutSlice,
    output_cursor: Option<NonNull<ValueEncoderCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        named_init(metadata, entry.map(NonNull::cast), output, output_cursor, Prepared::storage_key)
    })
}

/// Starts `output_cursor` on the parameters of the runtime API method `method`, written to `output`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_encoder_cursor_call_init`], with `method` for `call`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_value_encoder_cursor_runtime_api_input_init(
    metadata: Option<NonNull<Metadata>>,
    method: Option<NonNull<MetadataRuntimeApiMethod>>,
    output: MutSlice,
    output_cursor: Option<NonNull<ValueEncoderCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        named_init(metadata, method.map(NonNull::cast), output, output_cursor, Prepared::api_params)
    })
}

/// Starts `output_cursor` on the parameters of the view function `function`, written to `output`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_encoder_cursor_call_init`], with `function` for `call`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_value_encoder_cursor_view_function_input_init(
    metadata: Option<NonNull<Metadata>>,
    function: Option<NonNull<MetadataViewFunction>>,
    output: MutSlice,
    output_cursor: Option<NonNull<ValueEncoderCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        named_init(
            metadata,
            function.map(NonNull::cast),
            output,
            output_cursor,
            Prepared::view_function_params,
        )
    })
}

/// Completes the encoding of `cursor`, writes its length to `out_written`, and, when a field is
/// left, the index of that field to `out_error_field` when it is not null.
///
/// # Safety
///
/// `cursor`, when not null and aligned, is an encoder an init export wrote, whose handle and
/// output are unchanged; the out-parameters, when not null, are valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_value_encode(
    cursor: Option<NonNull<ValueEncoderCursor>>,
    out_written: Option<NonNull<usize>>,
    out_error_field: Option<NonNull<u32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { finalize(cursor, out_written, out_error_field) })
}

/// Pushes a composite, whose fields follow, and writes the output length it needs to
/// `out_written`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_value_encoder_cursor_composite_push(
    cursor: Option<NonNull<ValueEncoderCursor>>,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { push::shape(cursor, &push::Push::Composite, out_written) })
}

/// Pushes the variant `variant_index` of an enum, whose fields follow.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_value_encoder_cursor_variant_push(
    cursor: Option<NonNull<ValueEncoderCursor>>,
    variant_index: u8,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        push::shape(cursor, &push::Push::Variant(variant_index), out_written)
    })
}

/// Pushes a sequence of `length` elements, which follow.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_value_encoder_cursor_sequence_push(
    cursor: Option<NonNull<ValueEncoderCursor>>,
    length: usize,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { push::shape(cursor, &push::Push::Sequence(length), out_written) })
}

/// Pushes an array, whose elements follow.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_value_encoder_cursor_array_push(
    cursor: Option<NonNull<ValueEncoderCursor>>,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { push::shape(cursor, &push::Push::Array, out_written) })
}

/// Pushes a tuple, whose items follow.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_value_encoder_cursor_tuple_push(
    cursor: Option<NonNull<ValueEncoderCursor>>,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { push::shape(cursor, &push::Push::Tuple, out_written) })
}

/// Pushes the primitive `primitive` held by `value`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_encode`]; `value`, when not null and aligned, is readable,
/// and its string, for a string primitive, describes readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_value_encoder_cursor_primitive_push(
    cursor: Option<NonNull<ValueEncoderCursor>>,
    primitive: u8,
    value: Option<NonNull<Primitive>>,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { push::primitive(cursor, primitive, value, out_written) })
}

/// Pushes a compact integer of the width `compact_kind`, `little_endian`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_encode`]; `little_endian`, when not null, is readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_value_encoder_cursor_compact_push(
    cursor: Option<NonNull<ValueEncoderCursor>>,
    compact_kind: u8,
    little_endian: Option<NonNull<[u8; value::BYTES_128]>>,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { push::compact(cursor, compact_kind, little_endian, out_written) })
}

/// Pushes the bit sequence `bit_sequence`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_encode`]; `bit_sequence`, when not null and aligned, is
/// readable and its bytes describe readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_value_encoder_cursor_bit_sequence_push(
    cursor: Option<NonNull<ValueEncoderCursor>>,
    bit_sequence: Option<NonNull<BitSequenceInput>>,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { push::bit_sequence(cursor, bit_sequence, out_written) })
}

/// Pushes `encoded`, a complete value of the expected field, after validating it.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_encode`]; `encoded` describes readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_value_encoder_cursor_encoded_push(
    cursor: Option<NonNull<ValueEncoderCursor>>,
    encoded: Slice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        push::encoded(cursor, encoded, out_written, push::Encoding::Value)
    })
}

/// Pushes `raw`, the bytes of the expected fixed-length `u8` array field.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_encoder_cursor_encoded_push`], with `raw` for `encoded`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_value_encoder_cursor_bytes_push(
    cursor: Option<NonNull<ValueEncoderCursor>>,
    raw: Slice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        push::encoded(cursor, raw, out_written, push::Encoding::ByteArray)
    })
}

/// Admits the metadata handle and writable buffers of [`type_init`] out of line so `[Extent; 2]`
/// does not stay live across `MetadataView::path`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_encoder_cursor_type_init`].
// reason: keeps 16 bytes of `[Extent; 2]` off `type_init`'s frame on Cortex-M33 (PR2).
#[inline(never)]
unsafe fn admit_type_init(
    carrier: Option<NonNull<Metadata>>,
    output: MutSlice,
    out_cursor: Option<NonNull<ValueEncoderCursor>>,
) -> Result<(AdmittedMetadata, Separated), Status> {
    let writable = [output.extent(), Extent::pointee(out_cursor)];
    // SAFETY: the caller guarantees a handle the init export wrote.
    unsafe { query::admitted_metadata_slices(carrier, &writable, &[]) }
}

/// Starts an encoder on a type.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_encoder_cursor_type_init`].
unsafe fn type_init(
    carrier: Option<NonNull<Metadata>>,
    type_id: u32,
    output: MutSlice,
    out_cursor: Option<NonNull<ValueEncoderCursor>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (bound, separated) = unsafe { admit_type_init(carrier, output, out_cursor) }?;
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let metadata = unsafe { bound.view() }?;
    let selected = TypeId::new(type_id);
    let _: Path<'_> = metadata.path(selected).map_err(path_status)?;
    let Separated { .. } = separated;
    let destination = carrier_of(out_cursor)?;
    // SAFETY: carrier_of checked alignment and the separated extent holds the state.
    unsafe { ValueEncoding::write_type(destination, bound.address(), output, selected) };
    Ok(())
}

/// Admits a named encoder init's metadata handle, output and name pair out of line so its
/// `[Extent; 2]` and `[Extent; 3]` arrays stay off `named_init`'s frame during preparation.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_encoder_cursor_call_init`].
/// Admitted inputs of a named encoder init call.
struct AdmittedNamedEncoder<'call> {
    /// The admitted metadata handle.
    bound: AdmittedMetadata,
    /// The first name.
    first: &'call [u8],
    /// The second name.
    second: &'call [u8],
    /// The admitted cursor destination.
    destination: NonNull<ValueEncoderCursor>,
}

/// Admits the metadata handle, name pair, output buffer, and cursor destination for a named
/// encoder initialization.
///
/// # Safety
///
/// The caller upholds the preconditions of the enclosing named encoder init export.
// reason: keeps 40+ bytes of admission arrays and `NamePair` off `named_init` while `Prepared::*`
// runs on Cortex-M33 (PR2).
#[inline(never)]
unsafe fn admit_named_init<'call>(
    carrier: Option<NonNull<Metadata>>,
    pair: Option<NonNull<Names>>,
    output: MutSlice,
    out_cursor: Option<NonNull<ValueEncoderCursor>>,
) -> Result<AdmittedNamedEncoder<'call>, Status> {
    // SAFETY: the caller guarantees a readable pair.
    let pair = unsafe { query::name_pair(pair) }?;
    let writable = [output.extent(), Extent::pointee(out_cursor)];
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (bound, separated) =
        unsafe { query::admitted_metadata(carrier, writable, pair.extents()) }?;
    // SAFETY: the caller guarantees the names are readable.
    let (first, second) = unsafe { pair.names() }?;
    let Separated { .. } = separated;
    let destination = carrier_of(out_cursor)?;
    Ok(AdmittedNamedEncoder { bound, first, second, destination })
}

/// Starts an encoder on the fields of a named item (call, storage key, runtime API input, or
/// view function input).
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_encoder_cursor_call_init`].
unsafe fn named_init(
    carrier: Option<NonNull<Metadata>>,
    pair: Option<NonNull<Names>>,
    output: MutSlice,
    out_cursor: Option<NonNull<ValueEncoderCursor>>,
    prepare: PrepareNamed,
) -> Result<(), Status> {
    // SAFETY: the caller's guarantees pass on unchanged.
    let admitted = unsafe { admit_named_init(carrier, pair, output, out_cursor) }?;
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let metadata = unsafe { admitted.bound.view() }?;
    let prepared = prepare(&metadata, admitted.first, admitted.second).map_err(encode_status)?;
    // SAFETY: `carrier_of` checked alignment and the separated extent holds the state.
    unsafe {
        ValueEncoding::write_prepared(
            admitted.destination,
            admitted.bound.address(),
            output,
            &prepared,
        );
    }
    Ok(())
}

/// The status of a type whose path does not resolve.
const fn path_status(failure: QueryError) -> Status {
    match failure {
        QueryError::UnknownType => Status::RuntimeUnknownType,
        QueryError::Malformed => Status::RuntimeEncodeMismatch,
    }
}

/// Admits an aligned encoder carrier pointer.
pub(crate) fn carrier_of(
    cursor: Option<NonNull<ValueEncoderCursor>>,
) -> Result<NonNull<ValueEncoderCursor>, Status> {
    slice::aligned(cursor).map_err(Status::pointer)
}

/// Admits the encoder carrier and finalize outputs out of line so `[Extent; 2]` does not remain
/// on `bittensor_metal_metadata_value_encode`'s stack frame across `finalize_in_place`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_encode`].
// reason: keeps `[Extent; 2]` off `bittensor_metal_metadata_value_encode`'s stack frame during
// `finalize_in_place` on Cortex-M33 (PR2).
#[inline(never)]
unsafe fn admit_finalize(
    carrier: NonNull<ValueEncoderCursor>,
    out_written: Option<NonNull<usize>>,
    out_error_field: Option<NonNull<u32>>,
) -> Result<push::AdmittedEncoder, Status> {
    let writable = [Extent::pointee(out_written), Extent::pointee(out_error_field)];
    // SAFETY: the carrier holds an encoder state, whose handle the caller guarantees.
    unsafe { push::encoder(carrier, &writable, []) }
}

/// Completes an encoding.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_value_encode`].
unsafe fn finalize(
    cursor: Option<NonNull<ValueEncoderCursor>>,
    out_written: Option<NonNull<usize>>,
    out_error_field: Option<NonNull<u32>>,
) -> Result<(), Status> {
    let carrier = carrier_of(cursor)?;
    // SAFETY: the carrier holds an encoder state, whose handle the caller guarantees.
    let admitted_encoder = unsafe { admit_finalize(carrier, out_written, out_error_field) }?;
    let written = admission::admitted(out_written)?;
    let error_field = match out_error_field {
        Some(present) => Some(admission::admitted(Some(present))?),
        None => None,
    };
    // SAFETY: the carrier and the out-parameters are separated from every buffer of the call.
    unsafe { admitted_encoder.finalize(written, error_field) }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;
    use core::mem;

    use metadata::value::Resolver as _;

    use super::*;
    use crate::metadata::tests::{self, Carrier, Draws, Opened};
    use crate::metadata::{cursor, node};

    /// The pinned type of `Balances::TotalIssuance`: a composite of one `u64`.
    const TOTAL_ISSUANCE: u32 = 6;

    /// Offset of the progress in an encoder carrier: the tag padded to a word, the handle, the
    /// output and its length.
    const PROGRESS: usize = 4 * size_of::<usize>();

    /// Offset of the end of the progress, which ends with seven `u32` fields and four tag and
    /// index bytes after its position and its three spans.
    const PROGRESS_END: usize = PROGRESS + 836;

    /// Offset of the target tag.
    const TARGET: usize = PROGRESS_END - 4;

    /// Offset of the call's pallet index.
    const PALLET_INDEX: usize = PROGRESS_END - 3;

    /// Offset of the call index.
    const CALL_INDEX: usize = PROGRESS_END - 2;

    /// Offset of the type source tag.
    const SOURCE_KIND: usize = PROGRESS_END - 1;

    /// Offset of the staged storage field start.
    const FIELD_START: usize = PROGRESS_END - 8;

    /// Offset of the bytes of final output.
    const FINAL_WRITTEN: usize = PROGRESS_END - 12;

    /// Offset of the bytes written or staged.
    const CURSOR_OFFSET: usize = PROGRESS_END - 16;

    /// Offset of the number of fields.
    const FIELD_COUNT: usize = PROGRESS_END - 20;

    /// Offset of the current field index.
    const FIELD_INDEX: usize = PROGRESS_END - 24;

    /// Offset of the field types still to read.
    const SOURCE_REMAINING: usize = PROGRESS_END - 28;

    /// Offset of the next field type's byte offset, or the one type's id.
    const SOURCE_VALUE: usize = PROGRESS_END - 32;

    /// Offset of the byte offset of a storage target's hashers.
    const HASHERS: usize = PROGRESS_END - 40;

    /// Offset of the handle address in an encoder carrier.
    const OWNER: usize = 2 * size_of::<u32>();

    /// A length a failed step leaves in place.
    const UNTOUCHED: usize = 0xA5A5;

    /// Rounds of random bytes.
    const ROUNDS: usize = 64;

    /// The twox-128 hashes of `System` and `Account` that begin every key of the entry.
    const ACCOUNT_PREFIX: [u8; 32] = [
        0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58, 0xCE,
        0xF7, 0xB9, 0x9D, 0x88, 0x0E, 0xC6, 0x81, 0x79, 0x9C, 0x0C, 0xF3, 0x0E, 0x88, 0x86, 0x37,
        0x1D, 0xA9,
    ];

    /// Bytes of a pinned `System::Account` key: the prefix, the 16-byte hash and the account.
    const ACCOUNT_KEY_BYTES: usize = 80;

    /// Bytes a push of the first key field needs: the field is staged after room for the prefix
    /// and the widest hash, then moved into place when the field completes.
    const STAGED_BYTES: usize = 96;

    /// The whole of `out` as an output.
    fn room(output: &mut Carrier) -> MutSlice {
        let bytes = output.bytes_mut();
        MutSlice { ptr: bytes.as_mut_ptr(), len: bytes.len() }
    }

    /// Starts `cursor` on `type_id` over `out`.
    fn type_init(
        opened: &Opened,
        type_id: u32,
        output: &mut Carrier,
        cursor: &mut Carrier,
    ) -> Status {
        let room = room(output);
        // SAFETY: every buffer outlives the call; the handle is one init wrote.
        unsafe {
            bittensor_metal_metadata_value_encoder_cursor_type_init(
                opened.handle(),
                type_id,
                room,
                cursor.as_ptr(),
            )
        }
    }

    /// Starts `cursor` on a key of the storage entry `pallet`, `entry` over `out`.
    fn storage_key_init(
        opened: &Opened,
        names: &[&[u8]; 2],
        output: &mut Carrier,
        cursor: &mut Carrier,
    ) -> Status {
        let pair = MetadataStorageEntry {
            pallet_name: tests::lent(names[0]),
            entry_name: tests::lent(names[1]),
        };
        let room = room(output);
        // SAFETY: as above.
        unsafe {
            bittensor_metal_metadata_value_encoder_cursor_storage_key_init(
                opened.handle(),
                Some(NonNull::from(&pair)),
                room,
                cursor.as_ptr(),
            )
        }
    }

    /// Pushes the primitive `kind` holding `held`.
    fn primitive(cursor: &mut Carrier, kind: u8, held: &Primitive, written: &mut usize) -> Status {
        // SAFETY: every buffer outlives the call.
        unsafe {
            bittensor_metal_metadata_value_encoder_cursor_primitive_push(
                cursor.as_ptr(),
                kind,
                Some(NonNull::from(held)),
                Some(NonNull::from(written)),
            )
        }
    }

    /// Pushes a composite.
    fn composite(cursor: &mut Carrier, written: &mut usize) -> Status {
        // SAFETY: every buffer outlives the call.
        unsafe {
            bittensor_metal_metadata_value_encoder_cursor_composite_push(
                cursor.as_ptr(),
                Some(NonNull::from(written)),
            )
        }
    }

    /// Pushes `bytes` as the expected `u8` array.
    fn bytes(cursor: &mut Carrier, raw: Slice, written: &mut usize) -> Status {
        // SAFETY: every buffer outlives the call.
        unsafe {
            bittensor_metal_metadata_value_encoder_cursor_bytes_push(
                cursor.as_ptr(),
                raw,
                Some(NonNull::from(written)),
            )
        }
    }

    /// Pushes `encoded` as a complete value.
    fn encoded(cursor: &mut Carrier, value: Slice, written: &mut usize) -> Status {
        // SAFETY: every buffer outlives the call.
        unsafe {
            bittensor_metal_metadata_value_encoder_cursor_encoded_push(
                cursor.as_ptr(),
                value,
                Some(NonNull::from(written)),
            )
        }
    }

    /// Completes the encoding.
    fn encode(cursor: &mut Carrier, written: &mut usize, field: &mut u32) -> Status {
        // SAFETY: every buffer outlives the call.
        unsafe {
            bittensor_metal_metadata_value_encode(
                cursor.as_ptr(),
                Some(NonNull::from(written)),
                Some(NonNull::from(field)),
            )
        }
    }

    /// A primitive carrier holding the `u64` `value`.
    fn wide(value: u64) -> Primitive {
        let mut held = Primitive { u256: [0; 32] };
        held.u64 = value;
        held
    }

    /// Asserts that every step on `forged` fails as an invalid argument and changes nothing.
    fn expect_invalid(forged: &Carrier) {
        let mut cursor = forged.clone();
        let mut written = UNTOUCHED;
        let mut field = u32::MAX;
        assert_eq!(composite(&mut cursor, &mut written), Status::InvalidArgument);
        assert_eq!(
            primitive(&mut cursor, node::PRIMITIVE_U64, &wide(1), &mut written),
            Status::InvalidArgument
        );
        assert_eq!(
            bytes(&mut cursor, tests::lent(&[0; 32]), &mut written),
            Status::InvalidArgument
        );
        assert_eq!(encode(&mut cursor, &mut written, &mut field), Status::InvalidArgument);
        assert_eq!((&cursor, written, field), (forged, UNTOUCHED, u32::MAX));
    }

    #[test]
    fn a_zeroed_value_encoder_cursor_is_rejected() {
        expect_invalid(&Carrier::of::<ValueEncoderCursor>(0));
    }

    #[test]
    fn random_value_encoder_bytes_reach_a_boundary_error() {
        let opened = Opened::pinned();
        let mut draws = Draws::new(0x5645_4E43);
        for _ in 0..ROUNDS {
            let mut forged = Carrier::of::<ValueEncoderCursor>(0);
            for byte in forged.bytes_mut() {
                *byte = draws.byte();
            }
            expect_invalid(&forged);
            forged.put::<u32>(0, cursor::VALUE_ENCODER_TAG);
            for owner in [0, opened.address().wrapping_add(1)] {
                forged.put::<usize>(OWNER, owner);
                expect_invalid(&forged);
            }
        }
    }

    #[test]
    fn random_progress_over_a_real_handle_reaches_a_status() {
        let opened = Opened::pinned();
        let mut output = Carrier::filled(64, tests::MARKER);
        let mut initial = Carrier::of::<ValueEncoderCursor>(0);
        assert_eq!(type_init(opened, TOTAL_ISSUANCE, &mut output, &mut initial), Status::Ok);
        let mut draws = Draws::new(0x5052_4F47);
        for _ in 0..ROUNDS {
            let mut forged = initial.clone();
            for byte in forged.bytes_mut().iter_mut().skip(PROGRESS) {
                *byte = draws.byte();
            }
            let mut cursor = forged.clone();
            let mut written = UNTOUCHED;
            let mut field = u32::MAX;
            let statuses = [
                composite(&mut cursor, &mut written),
                primitive(&mut cursor, node::PRIMITIVE_U64, &wide(1), &mut written),
                encode(&mut cursor, &mut written, &mut field),
            ];
            let reached = [Status::Ok, Status::RuntimeEncodeMismatch, Status::InvalidArgument];
            assert!(statuses.iter().all(|status| reached.contains(status)));
        }
    }

    #[test]
    fn value_encoder_accepts_only_the_metadata_directed_structure() {
        let opened = Opened::pinned();
        let mut output = Carrier::filled(8, tests::MARKER);
        let mut cursor = Carrier::of::<ValueEncoderCursor>(tests::MARKER);
        let unknown = type_init(opened, u32::MAX, &mut output, &mut cursor);
        assert_eq!(unknown, Status::RuntimeUnknownType);
        assert_eq!(
            (&cursor, &output),
            (&Carrier::of::<ValueEncoderCursor>(tests::MARKER), &Carrier::filled(8, tests::MARKER))
        );
        assert_eq!(type_init(opened, TOTAL_ISSUANCE, &mut output, &mut cursor), Status::Ok);
        let mut written = UNTOUCHED;
        let before = cursor.clone();
        let early = primitive(&mut cursor, node::PRIMITIVE_U64, &wide(42), &mut written);
        assert_eq!((early, written, &cursor), (Status::RuntimeEncodeMismatch, UNTOUCHED, &before));
        assert_eq!((composite(&mut cursor, &mut written), written), (Status::Ok, 0));
        written = UNTOUCHED;
        let mut narrow = Primitive { u256: [0; 32] };
        narrow.u16 = 42;
        let mistyped = primitive(&mut cursor, node::PRIMITIVE_U16, &narrow, &mut written);
        assert_eq!((mistyped, written), (Status::RuntimeEncodeMismatch, UNTOUCHED));
        assert_eq!(output, Carrier::filled(8, tests::MARKER));
        let matching = primitive(&mut cursor, node::PRIMITIVE_U64, &wide(42), &mut written);
        assert_eq!((matching, written), (Status::Ok, 8));
        assert_eq!(output.bytes(), &[42, 0, 0, 0, 0, 0, 0, 0]);
        let mut field = u32::MAX;
        assert_eq!((encode(&mut cursor, &mut written, &mut field), written), (Status::Ok, 8));
    }

    #[test]
    fn a_char_carrier_beyond_u21_is_an_invalid_argument_and_a_surrogate_a_mismatch() {
        let opened = Opened::pinned();
        let mut output = Carrier::filled(8, tests::MARKER);
        let mut cursor = Carrier::of::<ValueEncoderCursor>(0);
        assert_eq!(type_init(opened, TOTAL_ISSUANCE, &mut output, &mut cursor), Status::Ok);
        let mut written = UNTOUCHED;
        assert_eq!((composite(&mut cursor, &mut written), written), (Status::Ok, 0));
        let before = cursor.clone();
        for (scalar, expected) in [
            (0x20_0000, Status::InvalidArgument),
            (0xD800, Status::RuntimeEncodeMismatch),
            (0x11_0000, Status::RuntimeEncodeMismatch),
            (u32::from('A'), Status::RuntimeEncodeMismatch),
        ] {
            let mut held = Primitive { u256: [0; 32] };
            held.character = scalar;
            written = UNTOUCHED;
            let status = primitive(&mut cursor, node::PRIMITIVE_CHAR, &held, &mut written);
            assert_eq!((status, written, &cursor), (expected, UNTOUCHED, &before));
        }
    }

    #[test]
    fn storage_keys_report_their_size_and_write_only_when_the_output_holds_them() {
        let opened = Opened::pinned();
        let account = [0_u8; 32];
        for len in [0, 1, ACCOUNT_KEY_BYTES, STAGED_BYTES - 1, STAGED_BYTES] {
            let mut output = Carrier::filled(len, tests::MARKER);
            let mut cursor = Carrier::of::<ValueEncoderCursor>(0);
            assert_eq!(
                storage_key_init(opened, &[b"System", b"Account"], &mut output, &mut cursor),
                Status::Ok
            );
            let mut written = UNTOUCHED;
            let before = cursor.clone();
            let pushed = encoded(&mut cursor, tests::lent(&account), &mut written);
            if len != 0 && len < STAGED_BYTES {
                assert_eq!(
                    (pushed, written, &cursor),
                    (Status::OutputTooSmall, STAGED_BYTES, &before)
                );
                assert_eq!(output, Carrier::filled(len, tests::MARKER));
                continue;
            }
            assert_eq!(pushed, Status::Ok);
            let mut field = u32::MAX;
            let finished = encode(&mut cursor, &mut written, &mut field);
            assert_eq!((finished, written), (Status::Ok, ACCOUNT_KEY_BYTES));
            if len != 0 {
                assert_eq!(output.bytes().get(..32), Some(ACCOUNT_PREFIX.as_slice()));
                assert_eq!(output.bytes().get(48..ACCOUNT_KEY_BYTES), Some([0_u8; 32].as_slice()));
            }
        }
    }

    #[test]
    fn an_incomplete_encoding_reports_its_field_and_a_missing_entry_its_status() {
        let opened = Opened::pinned();
        let mut output = Carrier::filled(STAGED_BYTES, tests::MARKER);
        let mut cursor = Carrier::of::<ValueEncoderCursor>(tests::MARKER);
        let absent = storage_key_init(opened, &[b"System", b"Absent"], &mut output, &mut cursor);
        assert_eq!(absent, Status::RuntimeUnknownStorageEntry);
        assert_eq!(cursor, Carrier::of::<ValueEncoderCursor>(tests::MARKER));
        assert_eq!(
            storage_key_init(opened, &[b"System", b"Account"], &mut output, &mut cursor),
            Status::Ok
        );
        let mut written = UNTOUCHED;
        let mut field = u32::MAX;
        let incomplete = encode(&mut cursor, &mut written, &mut field);
        assert_eq!((incomplete, written, field), (Status::RuntimeEncodeMismatch, UNTOUCHED, 0));
    }

    #[test]
    fn pushed_bytes_inside_the_output_or_the_cursor_overlap() {
        let opened = Opened::pinned();
        let mut output = Carrier::filled(STAGED_BYTES, tests::MARKER);
        let mut cursor = Carrier::of::<ValueEncoderCursor>(0);
        assert_eq!(
            storage_key_init(opened, &[b"System", b"Account"], &mut output, &mut cursor),
            Status::Ok
        );
        let before = cursor.clone();
        let mut written = UNTOUCHED;
        let inside_output = Slice { ptr: output.as_ptr::<u8>().unwrap().as_ptr(), len: 32 };
        let output_overlap = encoded(&mut cursor, inside_output, &mut written);
        assert_eq!(
            (output_overlap, written, &cursor),
            (Status::OverlappingRanges, UNTOUCHED, &before)
        );
        let inside_cursor = Slice { ptr: cursor.as_ptr::<u8>().unwrap().as_ptr(), len: 32 };
        let cursor_overlap = encoded(&mut cursor, inside_cursor, &mut written);
        assert_eq!(
            (cursor_overlap, written, &cursor),
            (Status::OverlappingRanges, UNTOUCHED, &before)
        );
        let disjoint = alloc::vec![0_u8; 32];
        assert_eq!(encoded(&mut cursor, tests::lent(&disjoint), &mut written), Status::Ok);
    }

    /// Starts `cursor` on the call `pallet`, `call` over `out`.
    fn call_init(
        opened: &Opened,
        names: &[&[u8]; 2],
        output: &mut Carrier,
        cursor: &mut Carrier,
    ) -> Status {
        let pair =
            MetadataCall { pallet_name: tests::lent(names[0]), call_name: tests::lent(names[1]) };
        let room = room(output);
        // SAFETY: every buffer outlives the call; the handle is one init wrote.
        unsafe {
            bittensor_metal_metadata_value_encoder_cursor_call_init(
                opened.handle(),
                Some(NonNull::from(&pair)),
                room,
                cursor.as_ptr(),
            )
        }
    }

    /// Starts `cursor` on the view function `pallet`, `function` over `out`.
    fn view_init(
        opened: &Opened,
        names: &[&[u8]; 2],
        output: &mut Carrier,
        cursor: &mut Carrier,
    ) -> Status {
        let pair = MetadataViewFunction {
            pallet_name: tests::lent(names[0]),
            function_name: tests::lent(names[1]),
        };
        let room = room(output);
        // SAFETY: as above.
        unsafe {
            bittensor_metal_metadata_value_encoder_cursor_view_function_input_init(
                opened.handle(),
                Some(NonNull::from(&pair)),
                room,
                cursor.as_ptr(),
            )
        }
    }

    /// The `u32` at `offset` of `carrier`.
    fn word(carrier: &mut Carrier, offset: usize) -> u32 {
        let at = carrier.at::<u32>(offset).unwrap();
        // SAFETY: the carrier holds four bytes at `offset`.
        unsafe { at.read_unaligned() }
    }

    /// `initial` with the `u32` at `offset` set to `value`.
    fn with_word(initial: &Carrier, offset: usize, value: u32) -> Carrier {
        let mut forged = initial.clone();
        forged.put::<u32>(offset, value);
        forged
    }

    /// `initial` with the byte at `offset` set to `value`.
    fn with_byte(initial: &Carrier, offset: usize, value: u8) -> Carrier {
        let mut forged = initial.clone();
        forged.put::<u8>(offset, value);
        forged
    }

    /// Asserts that a composite push on `forged` fails as an invalid argument and changes nothing.
    fn expect_invalid_composite(forged: &Carrier) {
        let mut cursor = forged.clone();
        let mut written = UNTOUCHED;
        assert_eq!(composite(&mut cursor, &mut written), Status::InvalidArgument);
        assert_eq!((&cursor, written), (forged, UNTOUCHED));
    }

    #[test]
    fn value_encoder_rejects_forged_outer_state_without_mutation() {
        let opened = Opened::pinned();
        let mut output = Carrier::filled(8, tests::MARKER);
        let mut initial = Carrier::of::<ValueEncoderCursor>(0);
        assert_eq!(type_init(opened, TOTAL_ISSUANCE, &mut output, &mut initial), Status::Ok);
        let mut streaming_out = Carrier::filled(8, tests::MARKER);
        let mut streaming = Carrier::of::<ValueEncoderCursor>(0);
        let transfer: [&[u8]; 2] = [b"Balances", b"transfer_allow_death"];
        assert_eq!(call_init(opened, &transfer, &mut streaming_out, &mut streaming), Status::Ok);
        let remaining = word(&mut streaming, SOURCE_REMAINING);
        assert_ne!(remaining, 0);
        let mut view_out = Carrier::filled(8, tests::MARKER);
        let mut view = Carrier::of::<ValueEncoderCursor>(0);
        assert_eq!(
            view_init(opened, &[b"Proxy", b"is_superset"], &mut view_out, &mut view),
            Status::Ok
        );
        let view = with_word(&with_word(&view, CURSOR_OFFSET, 0), FINAL_WRITTEN, 0);
        for forged in [
            with_byte(&initial, TARGET, 0xFF),
            with_word(&initial, FIELD_INDEX, 2),
            with_word(&initial, FIELD_COUNT, 2),
            with_byte(&initial, SOURCE_KIND, 0xFF),
            with_word(&initial, SOURCE_REMAINING, 1),
            with_word(&initial, SOURCE_VALUE, u32::MAX),
            with_byte(&streaming, SOURCE_KIND, 0),
            with_word(&initial, SOURCE_VALUE, 1),
            view,
            with_word(&streaming, SOURCE_REMAINING, remaining + 1),
        ] {
            expect_invalid_composite(&forged);
        }
    }

    #[test]
    fn value_encoder_preflights_a_forged_next_type_before_output() {
        let opened = Opened::pinned();
        let mut output = Carrier::filled(16, tests::MARKER);
        let mut cursor = Carrier::of::<ValueEncoderCursor>(0);
        assert_eq!(type_init(opened, TOTAL_ISSUANCE, &mut output, &mut cursor), Status::Ok);
        let mut written = UNTOUCHED;
        assert_eq!(composite(&mut cursor, &mut written), Status::Ok);
        cursor.put::<u8>(TARGET, 1);
        cursor.put::<u8>(PALLET_INDEX, 0);
        cursor.put::<u8>(CALL_INDEX, 0);
        cursor.put::<u8>(SOURCE_KIND, 1);
        cursor.put::<u32>(SOURCE_VALUE, u32::try_from(subtensor_metadata::METADATA.len()).unwrap());
        cursor.put::<u32>(SOURCE_REMAINING, 1);
        cursor.put::<u32>(FIELD_COUNT, 2);
        cursor.put::<u32>(CURSOR_OFFSET, 2);
        cursor.put::<u32>(FINAL_WRITTEN, 2);
        let before = cursor.clone();
        written = UNTOUCHED;
        let status = primitive(&mut cursor, node::PRIMITIVE_U64, &wide(42), &mut written);
        assert_eq!((status, written, &cursor), (Status::InvalidArgument, UNTOUCHED, &before));
        assert_eq!(output, Carrier::filled(16, tests::MARKER));
    }

    #[test]
    fn value_encoder_rejects_a_forged_storage_hasher_before_output() {
        let opened = Opened::pinned();
        let mut output = Carrier::filled(128, tests::MARKER);
        let mut cursor = Carrier::of::<ValueEncoderCursor>(0);
        assert_eq!(
            storage_key_init(opened, &[b"System", b"Account"], &mut output, &mut cursor),
            Status::Ok
        );
        let mut written = UNTOUCHED;
        assert_eq!(composite(&mut cursor, &mut written), Status::Ok);
        // SAFETY: the array push takes the carrier and a length.
        let array = unsafe {
            bittensor_metal_metadata_value_encoder_cursor_array_push(
                cursor.as_ptr(),
                Some(NonNull::from(&mut written)),
            )
        };
        assert_eq!(array, Status::Ok);
        let invalid = subtensor_metadata::METADATA.iter().position(|byte| *byte == 0xFF).unwrap();
        cursor.put::<u32>(HASHERS, u32::try_from(invalid).unwrap());
        let before = cursor.clone();
        written = UNTOUCHED;
        let mut narrow = Primitive { u256: [0; 32] };
        narrow.u8 = 42;
        let status = primitive(&mut cursor, node::PRIMITIVE_U8, &narrow, &mut written);
        assert_eq!((status, written, &cursor), (Status::InvalidArgument, UNTOUCHED, &before));
        assert_eq!(output, Carrier::filled(128, tests::MARKER));
    }

    #[test]
    fn storage_encoder_rejects_forged_partial_field_staging_before_publication() {
        let opened = Opened::pinned();
        let mut output = Carrier::filled(256, tests::MARKER);
        let mut initial = Carrier::of::<ValueEncoderCursor>(0);
        assert_eq!(
            storage_key_init(opened, &[b"System", b"Account"], &mut output, &mut initial),
            Status::Ok
        );
        let mut written = 0;
        assert_eq!(composite(&mut initial, &mut written), Status::Ok);
        // SAFETY: as above.
        let array = unsafe {
            bittensor_metal_metadata_value_encoder_cursor_array_push(
                initial.as_ptr(),
                Some(NonNull::from(&mut written)),
            )
        };
        assert_eq!(array, Status::Ok);
        for index in 0..31_u8 {
            let mut held = Primitive { u256: [0; 32] };
            held.u8 = index;
            assert_eq!(
                primitive(&mut initial, node::PRIMITIVE_U8, &held, &mut written),
                Status::Ok
            );
        }
        let field_start = word(&mut initial, FIELD_START);
        assert_eq!(word(&mut initial, CURSOR_OFFSET) - field_start, 31);
        assert_eq!((initial.bytes_mut()[TARGET], word(&mut initial, FIELD_COUNT)), (2, 1));
        let mut last = Primitive { u256: [0; 32] };
        last.u8 = 31;
        let staged = output.clone();
        for extent in [field_start - 1, field_start, field_start + 6] {
            let mut forged = with_word(&initial, FINAL_WRITTEN, extent);
            let before = forged.clone();
            written = UNTOUCHED;
            let status = primitive(&mut forged, node::PRIMITIVE_U8, &last, &mut written);
            assert_eq!((status, written, &forged), (Status::InvalidArgument, UNTOUCHED, &before));
            assert_eq!(output, staged);
        }
        assert_eq!(primitive(&mut initial, node::PRIMITIVE_U8, &last, &mut written), Status::Ok);
        let mut field = u32::MAX;
        assert_eq!(
            (encode(&mut initial, &mut written, &mut field), written),
            (Status::Ok, ACCOUNT_KEY_BYTES)
        );
        let expected: Vec<u8> = (0..32).collect();
        assert_eq!(output.bytes().get(48..ACCOUNT_KEY_BYTES), Some(expected.as_slice()));
    }

    #[test]
    fn nested_sudo_calls_preserve_the_63_64_65_depth_boundary_through_an_encoded_push() {
        let opened = Opened::pinned();
        let metadata = opened.metadata();
        let sudo = metadata.call_encoding(b"Sudo", b"sudo").unwrap().unwrap();
        let remark = metadata.call_encoding(b"System", b"remark").unwrap().unwrap();
        let root = metadata.call_ty().get();
        let nestings: [(usize, &[u8], Status); 3] = [
            (30, &[4, 7], Status::Ok),
            (31, &[0], Status::Ok),
            (31, &[4, 7], Status::MetadataNestingTooDeep),
        ];
        for (count, argument, expected) in nestings {
            let mut call = Vec::new();
            for _ in 0..count {
                call.extend_from_slice(&[sudo.pallet_index, sudo.call_index]);
            }
            call.extend_from_slice(&[remark.pallet_index, remark.call_index]);
            call.extend_from_slice(argument);
            let mut output = Carrier::filled(66, tests::MARKER);
            let mut cursor = Carrier::of::<ValueEncoderCursor>(tests::MARKER);
            assert_eq!(type_init(opened, root, &mut output, &mut cursor), Status::Ok);
            let before = cursor.clone();
            let mut written = UNTOUCHED;
            let pushed = encoded(&mut cursor, tests::lent(&call), &mut written);
            assert_eq!(pushed, expected);
            if expected != Status::Ok {
                assert_eq!((written, &cursor), (UNTOUCHED, &before));
                assert_eq!(output, Carrier::filled(66, tests::MARKER));
                continue;
            }
            assert_eq!(written, call.len());
            let mut field = u32::MAX;
            assert_eq!(
                (encode(&mut cursor, &mut written, &mut field), written),
                (Status::Ok, call.len())
            );
            assert_eq!(output.bytes().get(..call.len()), Some(call.as_slice()));
        }
    }

    #[test]
    #[expect(
        clippy::disallowed_types,
        reason = "tests uninitialized C union tail bytes under Miri"
    )]
    fn primitive_push_reads_only_the_active_variant_without_touching_uninit_union_tail() {
        let opened = Opened::pinned();
        let metadata = opened.metadata();
        let u8_ty = (0_u32..512)
            .find(|&id| {
                matches!(
                    metadata.type_def(TypeId::new(id)),
                    Ok(metadata::registry::TypeDef::Primitive(metadata::registry::Primitive::U8))
                )
            })
            .unwrap();
        let mut output = Carrier::filled(8, tests::MARKER);
        let mut cursor = Carrier::of::<ValueEncoderCursor>(tests::MARKER);
        assert_eq!(type_init(opened, u8_ty, &mut output, &mut cursor), Status::Ok);
        let mut raw_primitive = mem::MaybeUninit::<Primitive>::uninit();
        // SAFETY: `u8` is the active union member at offset 0; leaving the remaining 31 bytes
        // uninitialized verifies that `primitive_push` does not copy the full union.
        unsafe { raw_primitive.as_mut_ptr().cast::<u8>().write(42) };
        let mut written = UNTOUCHED;
        // SAFETY: `cursor` holds an initialized encoder and `raw_primitive` initializes its `u8`
        // member for `PRIMITIVE_U8`.
        let status = unsafe {
            bittensor_metal_metadata_value_encoder_cursor_primitive_push(
                cursor.as_ptr(),
                node::PRIMITIVE_U8,
                NonNull::new(raw_primitive.as_mut_ptr()),
                Some(NonNull::from(&mut written)),
            )
        };
        assert_eq!((status, written), (Status::Ok, 1));
        let mut field = u32::MAX;
        assert_eq!((encode(&mut cursor, &mut written, &mut field), written), (Status::Ok, 1));
        assert_eq!(output.bytes().get(..1), Some(&[42][..]));
    }

    #[test]
    #[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
    fn value_encoder_accepts_uninit_output_for_call() {
        let opened = Opened::pinned();
        let mut raw_call_out = [mem::MaybeUninit::<u8>::uninit(); 32];
        let mut call_cursor = Carrier::of::<ValueEncoderCursor>(0);
        let pair =
            MetadataCall { pallet_name: tests::lent(b"System"), call_name: tests::lent(b"remark") };
        // SAFETY: `raw_call_out` holds 32 writable bytes separated from `call_cursor`.
        let init_status = unsafe {
            bittensor_metal_metadata_value_encoder_cursor_call_init(
                opened.handle(),
                Some(NonNull::from(&pair)),
                MutSlice { ptr: raw_call_out.as_mut_ptr().cast(), len: raw_call_out.len() },
                call_cursor.as_ptr(),
            )
        };
        assert_eq!(init_status, Status::Ok);
        let mut written = UNTOUCHED;
        // SAFETY: `call_cursor` is initialized and separated from `written`.
        let seq_status = unsafe {
            bittensor_metal_metadata_value_encoder_cursor_sequence_push(
                call_cursor.as_ptr(),
                2,
                Some(NonNull::from(&mut written)),
            )
        };
        assert_eq!(seq_status, Status::Ok);
        for byte in [0xAA_u8, 0xBB_u8] {
            let mut held = Primitive { u256: [0; 32] };
            held.u8 = byte;
            assert_eq!(
                primitive(&mut call_cursor, node::PRIMITIVE_U8, &held, &mut written),
                Status::Ok
            );
        }
        let mut field = u32::MAX;
        assert_eq!((encode(&mut call_cursor, &mut written, &mut field), written), (Status::Ok, 5));
        // SAFETY: `written` bytes were initialized; tail bytes remain uninitialized.
        let call_encoded =
            unsafe { core::slice::from_raw_parts(raw_call_out.as_ptr().cast::<u8>(), written) };
        assert_eq!(call_encoded, &[0, 0, 8, 0xAA, 0xBB]);
    }

    #[test]
    #[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
    fn value_encoder_accepts_uninit_output_for_storage_key() {
        let opened = Opened::pinned();
        let mut raw_key_out = [mem::MaybeUninit::<u8>::uninit(); 128];
        let mut key_cursor = Carrier::of::<ValueEncoderCursor>(0);
        let entry = MetadataStorageEntry {
            pallet_name: tests::lent(b"System"),
            entry_name: tests::lent(b"Account"),
        };
        // SAFETY: `raw_key_out` holds 128 writable bytes separated from `key_cursor`.
        let key_init = unsafe {
            bittensor_metal_metadata_value_encoder_cursor_storage_key_init(
                opened.handle(),
                Some(NonNull::from(&entry)),
                MutSlice { ptr: raw_key_out.as_mut_ptr().cast(), len: raw_key_out.len() },
                key_cursor.as_ptr(),
            )
        };
        assert_eq!(key_init, Status::Ok);
        let mut written = UNTOUCHED;
        assert_eq!(composite(&mut key_cursor, &mut written), Status::Ok);
        // SAFETY: `key_cursor` is initialized and separated from `written`.
        let arr_status = unsafe {
            bittensor_metal_metadata_value_encoder_cursor_array_push(
                key_cursor.as_ptr(),
                Some(NonNull::from(&mut written)),
            )
        };
        assert_eq!(arr_status, Status::Ok);
        for index in 0_u8..32 {
            let mut held = Primitive { u256: [0; 32] };
            held.u8 = index;
            assert_eq!(
                primitive(&mut key_cursor, node::PRIMITIVE_U8, &held, &mut written),
                Status::Ok
            );
        }
        let mut field = u32::MAX;
        assert_eq!(
            (encode(&mut key_cursor, &mut written, &mut field), written),
            (Status::Ok, ACCOUNT_KEY_BYTES)
        );
        // SAFETY: `ACCOUNT_KEY_BYTES` bytes were initialized by the storage-key encoder.
        let key_encoded =
            unsafe { core::slice::from_raw_parts(raw_key_out.as_ptr().cast::<u8>(), written) };
        assert_eq!(&key_encoded[..32], &ACCOUNT_PREFIX);
        let expected_tail: Vec<u8> = (0..32).collect();
        assert_eq!(&key_encoded[48..ACCOUNT_KEY_BYTES], expected_tail.as_slice());
    }
}
