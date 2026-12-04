//! The runtime API method `GenesisBuilder::get_preset`.

use core::ptr::NonNull;

use c::slice::{self, MutSlice, Slice};
use c::status::Status;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::runtime_apis::genesis_builder_api::get_preset;

use crate::input::{Mirror, Optional, Sequence};
use crate::sequence::Cursor;
use crate::{decode, status};

/// The C layout of the input of `GenesisBuilder::get_preset`
/// (`BittensorMetalNodeSubtensorGenesisBuilderGetPresetInput`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Input {
    /// The field `id`, of type `Option`.
    id: Optional<Sequence<u8>>,
}

const _: () = assert!(
    size_of::<Input>() == if cfg!(target_pointer_width = "64") { 24 } else { 12 },
    "`BittensorMetalNodeSubtensorGenesisBuilderGetPresetInput` is 24 bytes where a pointer is 8, and 12 where it is 4"
);
const _: () = assert!(
    align_of::<Input>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorGenesisBuilderGetPresetInput` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Input {
    type Native<'call> = get_preset::Input<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let id = match unsafe { self.id.get() }? {
            None => None,
            Some(inner) => {
                // SAFETY: the caller of the export lends every buffer of the input for the call.
                Some(runtime_interface::input::check_utf8(unsafe { inner.view(lent) }?)?)
            }
        };
        Ok(get_preset::Input { id })
    }
}

/// Writes the encoded inputs of `GenesisBuilder::get_preset` to `output`, and the length of the
/// encoding to `output_written`.
///
/// # Safety
///
/// `inputs`, when not null, is valid for a read of one [`Input`], and each sequence it lends is
/// valid for reads of its items; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_genesis_builder_get_preset_encode(
    inputs: Option<NonNull<Input>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { crate::input::encode(inputs, output, output_written) })
}
/// The tag of the scale-info sequence type.
const TYPE_TAG: usize = 16;

/// The C result of decoding an optional sequence.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct View {
    /// The SCALE variant tag.
    pub kind: u8,
    /// The initialized bytes before the aligned cursor.
    pub padding: [u8; size_of::<usize>() - 1],
    /// The cursor of the present value.
    pub value: Cursor<TYPE_TAG>,
}

const _: () = assert!(
    size_of::<View>() == 6 * size_of::<usize>()
        && align_of::<View>() == align_of::<usize>()
        && core::mem::offset_of!(View, value) == size_of::<usize>(),
    "the option tag and its cursor",
);

/// Decodes the complete result of `GenesisBuilder::get_preset`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stays valid and stable while the view is used.
/// A non-null output pointer has storage for one writable view.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_genesis_builder_get_preset_decode(
    encoded: Slice,
    output_view: Option<NonNull<View>>,
) -> Status {
    // SAFETY: the caller lends readable input and an admitted output.
    status::from_result(unsafe { decode_output(encoded, output_view) })
}

/// Admits the output view and decodes the sequence.
///
/// # Safety
///
/// The caller lends readable input and an admitted output.
unsafe fn decode_output(encoded: Slice, output_view: Option<NonNull<View>>) -> Result<(), Status> {
    let Ok(output_view) = slice::aligned(output_view) else { return Err(Status::InvalidArgument) };
    // SAFETY: the caller lends readable input and an admitted output.
    unsafe { decode::read_output(encoded, output_view, decode_view) }
}

/// Opens the initial cursor after native decoding succeeds.
fn decode_view(input: &[u8]) -> Result<View, Status> {
    let decoded = get_preset::decode(input).map_err(decode::sequence_status)?;
    let (kind, cursor) = match decoded {
        Some(decoded) => (1, Cursor::start_bytes(decoded.encoded)),
        None => (0, Cursor::INACTIVE),
    };
    Ok(View { kind, padding: [0; size_of::<usize>() - 1], value: cursor })
}
