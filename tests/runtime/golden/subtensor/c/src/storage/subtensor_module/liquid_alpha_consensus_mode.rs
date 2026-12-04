//! The C storage interface of `SubtensorModule::LiquidAlphaConsensusMode`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::registry::pallet_subtensor::pallet::consensus_mode;
use runtime_interface::storage::subtensor_module::liquid_alpha_consensus_mode::{self, Key};

use crate::{decode, status, storage};

/// The header's `BittensorMetalNodeSubtensorPalletSubtensorPalletConsensusModeKind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct ConsensusMode {
    /// The SCALE index of the decoded variant.
    pub kind: consensus_mode::ConsensusMode,
}

const _: () =
    assert!(size_of::<ConsensusMode>() == 1 && align_of::<ConsensusMode>() == 1, "one C tag byte");

/// Decodes the entire SCALE encoding of the `SubtensorModule::LiquidAlphaConsensusMode` stored
/// value.
///
/// # Safety
///
/// The non-null, nonempty input is readable and remains stable. A non-null destination holds
/// one writable value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_liquid_alpha_consensus_mode_decode(
    encoded: Slice,
    output_value: Option<NonNull<ConsensusMode>>,
) -> Status {
    // SAFETY: the caller lends the input and the writable destination.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the variant.
///
/// # Safety
///
/// The caller lends the input and writable destination.
unsafe fn decode_output(
    encoded: Slice,
    output_value: Option<NonNull<ConsensusMode>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the input and the writable destination.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            liquid_alpha_consensus_mode::decode(input).map(|kind| ConsensusMode { kind })
        })
    }
}
/// Writes the storage key of `SubtensorModule::LiquidAlphaConsensusMode` and reports its
/// length.
///
/// # Safety
///
/// A non-null `key` has readable storage for one `Key`. When `output.len` is nonzero and its
/// pointer is non-null, the bytes are writable. A non-null `output_written` is valid for one
/// `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_liquid_alpha_consensus_mode_encode(
    key: Option<NonNull<Key>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller lends the key and the two destinations.
    status::from_result(unsafe { encode_key(key, output, output_written) })
}

/// Admits the key and outputs, then writes the encoded storage key.
///
/// # Safety
///
/// The caller lends the key and both destinations.
unsafe fn encode_key(
    key: Option<NonNull<Key>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the key and the two destinations.
    unsafe {
        storage::write_map_key(
            key,
            |key, target| liquid_alpha_consensus_mode::encode_into(*key, target),
            liquid_alpha_consensus_mode::KEY_BYTES,
            output,
            output_written,
        )
    }
}
