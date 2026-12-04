//! The C cursor of the sequence `sp_runtime.generic.digest.Digest`.

use core::ptr::NonNull;

use c::slice;
use c::status::Status;
use runtime_interface::sequence::output::SequenceError;
use runtime_interface::sequence::output::item::sp_runtime_generic_digest_digest_item::{
    self, Payload,
};

use crate::sequence::{self, Cursor};
use crate::status;

/// The payload from the native variant reader.
type DecodedPayload<'input> = Payload<'input>;

/// The tag of the payload's byte cursor.
const BYTE_TAG: usize = 16;

/// The alignment of a cursor, in bytes.
const WORD_BYTES: usize = size_of::<usize>();

/// The variant's complete tag and payload in the frozen C layout.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Variant {
    /// The tag in the first byte, followed by zero bytes up to the union.
    kind: [u8; WORD_BYTES],
    /// The payload and its initialized unused bytes.
    value: Fields,
}

const _: () = assert!(
    size_of::<Variant>() == 7 * WORD_BYTES
        && align_of::<Variant>() == WORD_BYTES
        && core::mem::offset_of!(Variant, value) == WORD_BYTES,
    "a tagged view has a tag word and six payload words",
);

/// The payloads of the variant, each occupying all six words.
#[derive(Clone, Copy)]
#[repr(C)]
union Fields {
    /// Every byte of a variant without payload fields is zero.
    empty: [usize; 6],
    /// A byte cursor followed by a zero word.
    bytes: ByteFields,
    /// An engine identifier, padding, and a byte cursor.
    engine: EngineFields,
}

impl core::fmt::Debug for Fields {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("Fields")
    }
}

const _: () = assert!(
    size_of::<Fields>() == 6 * WORD_BYTES && align_of::<Fields>() == WORD_BYTES,
    "the payload union is six words",
);

/// A byte-only payload in the complete union layout.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
struct ByteFields {
    /// The decoded byte sequence.
    bytes: Cursor<BYTE_TAG>,
    /// The word past the end of this union member.
    unused: usize,
}

const _: () = assert!(
    size_of::<ByteFields>() == 6 * WORD_BYTES && align_of::<ByteFields>() == WORD_BYTES,
    "the byte cursor and an unused word fill the union",
);

/// A consensus engine identifier followed by its byte cursor.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
struct EngineFields {
    /// The four identifier bytes followed by their initialized alignment gap.
    engine_id: [u8; WORD_BYTES],
    /// The decoded payload bytes.
    bytes: Cursor<BYTE_TAG>,
}

const _: () = assert!(
    size_of::<EngineFields>() == 6 * WORD_BYTES
        && align_of::<EngineFields>() == WORD_BYTES
        && core::mem::offset_of!(EngineFields, bytes) == WORD_BYTES,
    "the engine identifier word and the byte cursor fill the union",
);

/// Reads one variant and puts its fields into the complete C layout.
fn read_item(input: &[u8]) -> Result<(Variant, &[u8]), SequenceError> {
    let (value, rest) = sp_runtime_generic_digest_digest_item::read(input)?;
    let mut kind = [0; WORD_BYTES];
    let [tag, ..] = &mut kind;
    *tag = value.tag;
    let value = match value.payload {
        DecodedPayload::Empty => Fields { empty: [0; 6] },
        DecodedPayload::Bytes(bytes) => {
            Fields { bytes: ByteFields { bytes: Cursor::start_bytes(bytes), unused: 0 } }
        }
        DecodedPayload::Engine { engine_id, bytes } => {
            let mut engine_word = [0; WORD_BYTES];
            let [aa, bb, cc, dd, ..] = &mut engine_word;
            [*aa, *bb, *cc, *dd] = engine_id;
            Fields {
                engine: EngineFields { engine_id: engine_word, bytes: Cursor::start_bytes(bytes) },
            }
        }
    };
    Ok((Variant { kind, value }, rest))
}

/// The tag of the scale-info sequence type.
const TYPE_TAG: usize = 18;

/// Advances the sequence cursor
/// `BittensorMetalNodeSubtensorSpRuntimeGenericDigestDigestLogsCursor` by one item.
///
/// # Safety
///
/// A non-null `cursor` is valid for a read and write of one initialized cursor. Its remaining
/// bytes are valid for reads and stay unwritten throughout the call. Non-null output pointers
/// are valid for writes of their pointees.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_sp_runtime_generic_digest_digest_logs_cursor_next(
    cursor: Option<NonNull<Cursor<TYPE_TAG>>>,
    output_item: Option<NonNull<Variant>>,
    output_has_item: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller guarantees the cursor and outputs for the call.
    status::from_result(unsafe { advance_cursor(cursor, output_item, output_has_item) })
}

/// Admits the cursor and outputs, then decodes one item.
///
/// # Safety
///
/// The caller guarantees the cursor and outputs as required by the C export.
unsafe fn advance_cursor(
    cursor: Option<NonNull<Cursor<TYPE_TAG>>>,
    output_item: Option<NonNull<Variant>>,
    output_has_item: Option<NonNull<u8>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees the cursor and outputs for the call.
    unsafe {
        sequence::advance(cursor, output_item, output_has_item, None, slice::aligned, read_item)
    }
}
