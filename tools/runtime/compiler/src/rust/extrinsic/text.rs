//! Source shared by the generated extrinsic cursor exports.

/// Imports for the native extrinsic module.
pub(crate) const NATIVE_IMPORTS: &str = "use metadata::registry::TypeId;
use runtime::extrinsic::cursor::static_decoder::{Extension, StaticDecoder};
";

/// Additional imports for the native extrinsic module when `MultiAddress::Raw` is declared.
pub(crate) const NATIVE_RAW_IMPORTS: &str = "use runtime::extrinsic::SigningScheme;
use runtime::extrinsic::signed::{self, Address, AddressSigner, MultiSignature, PartsError};
";

/// Native `MultiAddress::Raw` extrinsic encoders delegating to `runtime::extrinsic::signed`.
pub(crate) const NATIVE_RAW_ENCODERS: &str = "
/// Returns the encoded bytes of a signed extrinsic with a `MultiAddress::Raw` address.
///
/// # Errors
///
/// `None` when `raw_len` or the inner extrinsic length exceeds `u32::MAX`, or any sum overflows.
#[must_use]
pub fn raw_address_encoded_len(
    raw_len: usize,
    scheme: SigningScheme,
    extension_len: usize,
    call_len: usize,
) -> Option<usize> {
    signed::encoded_len_with_raw_address(raw_len, scheme, extension_len, call_len)
}

/// Writes a signed extrinsic with a `MultiAddress::Raw` address into `output`.
pub fn encode_raw_address_into(
    raw_address: &[u8],
    signature: MultiSignature<'_>,
    extension: &[u8],
    call: &[u8],
    output: &mut [u8],
) -> Result<usize, PartsError> {
    let signature_tag = match signature.scheme() {
        SigningScheme::Ed25519 => ED25519_SIGNATURE_TAG,
        SigningScheme::Sr25519 => SR25519_SIGNATURE_TAG,
        SigningScheme::Ecdsa => ECDSA_SIGNATURE_TAG,
    };
    let signer = AddressSigner {
        address_tag: RAW_TAG,
        address: Address::Raw(raw_address),
        signature_tag,
        signature,
    };
    signed::write_address_parts(&signer, extension, call, output)
}
";
/// Imports for the C exports and storage.
pub(crate) const C_IMPORTS: &str = "use core::ptr::NonNull;

use c::admission;
use c::range::{self, Extent};
use c::runtime::walk::{self, ExtrinsicPart};
use c::slice::Slice;
use c::status::Status;
use runtime::extrinsic::cursor::{self, CursorError, ExtrinsicCursor};
use runtime_interface::extrinsic;
";

/// The byte layout of the exact-runtime cursor.
pub(crate) const C_CURSOR: &str = "/// The tag of a generated extrinsic cursor.
const CURSOR_TAG: u32 = 0x5358_5443;

/// Bytes between the tag and the pointer-aligned slice.
const RESERVED_BYTES: usize = align_of::<usize>() - size_of::<u32>();

/// The longest compact encoding of a 32-bit extrinsic length.
const MAX_LENGTH_PREFIX_BYTES: usize = 5;

/// The storage of the generated C extrinsic cursor.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Cursor {
    /// The generated extrinsic cursor tag.
    tag: u32,
    /// The zero bytes before the retained input.
    reserved: [u8; RESERVED_BYTES],
    /// The retained extrinsic.
    encoded: Slice,
    /// The cursor words, with the stage in their final word's first byte.
    state: ExtrinsicCursor,
}

const _: () = assert!(
    align_of::<Cursor>() == align_of::<usize>()
        && size_of::<Cursor>() == 3 * size_of::<usize>() + 4 * size_of::<u32>()
        && core::mem::offset_of!(Cursor, encoded) == size_of::<usize>()
        && core::mem::offset_of!(Cursor, state) == 3 * size_of::<usize>(),
    \"the generated cursor occupies the C carrier without padding\",
);

";

/// Admission, delegation and publication for the generated C exports.
pub(crate) const C_OPERATIONS: &str = "/// Admits the input and writes an initialized cursor.
///
/// # Safety
/// The input and cursor satisfy the decode export's requirements.
unsafe fn open(encoded: Slice, output_cursor: Option<NonNull<Cursor>>) -> Result<(), Status> {
    // SAFETY: the caller lends the input.
    let input = unsafe { encoded.bytes() }.map_err(Status::extent)?;
    let output = admission::admitted_struct(output_cursor)?;
    let _ = range::admit([Extent::pointee(output_cursor)], [encoded.extent()])
        .map_err(Status::ranges)?;
    let mut state = extrinsic::DECODER.open(input).map_err(walk::cursor_status)?;
    state.stage = state.stage.to_le();
    let cursor = Cursor { tag: CURSOR_TAG, reserved: [0; RESERVED_BYTES], encoded, state };
    // SAFETY: the cursor storage is admitted and separated from the input.
    unsafe { output.write_unaligned(cursor) };
    Ok(())
}

/// Admits the cursor and outputs, then publishes the next part on success.
///
/// # Safety
/// The cursor, retained input and outputs satisfy the next export's requirements.
unsafe fn next(
    cursor: Option<NonNull<Cursor>>,
    output_part: Option<NonNull<ExtrinsicPart>>,
    output_has_value: Option<NonNull<u8>>,
) -> Result<(), Status> {
    let carrier = admission::admitted_struct(cursor)?;
    let output = admission::admitted_struct(output_part)?;
    let flag = admission::admitted(output_has_value)?;
    // SAFETY: the cursor is admitted and readable and all its fields accept any bit pattern.
    let mut stored = unsafe { carrier.read_unaligned() };
    let encoded = admitted_input(&stored)?;
    let writable = [Extent::pointee(cursor), Extent::pointee(output_part), Extent::pointee(output_has_value)];
    let _ = range::admit(writable, [encoded.extent()]).map_err(Status::ranges)?;
    // SAFETY: the cursor retains an admitted input and the caller still lends its bytes.
    let input = unsafe { encoded.bytes() }.map_err(Status::extent)?;
    stored.state.stage = u32::from_le(stored.state.stage);
    let part = extrinsic::DECODER.next(input, &mut stored.state).map_err(exact_status)?;
    stored.state.stage = stored.state.stage.to_le();
    let present = u8::from(part.is_some());
    let part = match part {
        Some(part) => walk::extrinsic_part(&part),
        None => ExtrinsicPart::ZERO,
    };
    // SAFETY: the cursor and outputs are writable, admitted and separated from all other buffers.
    unsafe { carrier.write_unaligned(stored) };
    // SAFETY: the part output is writable, admitted and separated from all other buffers.
    unsafe { output.write_unaligned(part) };
    // SAFETY: the flag is writable, admitted and separated from all other buffers.
    unsafe { flag.write_unaligned(present) };
    Ok(())
}

/// Converts a part's failure using the generated decoder's status mapping.
fn exact_status(failure: CursorError) -> Status {
    if matches!(failure, CursorError::InvalidValue(_)) {
        return Status::RuntimeDecodeMalformed;
    }
    walk::cursor_status(failure)
}

/// Checks the stored tag and the retained extent before the overlap check.
fn admitted_input(cursor: &Cursor) -> Result<Slice, Status> {
    let encoded = cursor.encoded;
    let max_payload = usize::try_from(u32::MAX).unwrap_or(usize::MAX);
    let max_bytes = max_payload.saturating_add(MAX_LENGTH_PREFIX_BYTES);
    let length_range = cursor::MIN_EXTRINSIC_BYTES..=max_bytes;
    if cursor.tag != CURSOR_TAG
        || cursor.reserved != [0; RESERVED_BYTES]
        || !length_range.contains(&encoded.len)
    {
        return Err(Status::InvalidArgument);
    }
    let _ = encoded.extent().range().map_err(Status::extent)?;
    Ok(encoded)
}
";
