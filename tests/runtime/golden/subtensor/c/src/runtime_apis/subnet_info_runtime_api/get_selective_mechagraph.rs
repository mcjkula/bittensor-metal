//! The runtime API method `SubnetInfoRuntimeApi::get_selective_mechagraph`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::subtensor_runtime_common::mech_id::MechId;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;
use runtime_interface::runtime_apis::subnet_info_runtime_api::get_selective_mechagraph;

use crate::input::{self, Mirror, Sequence};
use crate::registry::variants::subnet_info_runtime_api_get_selective_metagraph::OptionKindRecord;
use crate::{decode, status};

/// The C layout of the input of `SubnetInfoRuntimeApi::get_selective_mechagraph`
/// (`BittensorMetalNodeSubtensorSubnetInfoRuntimeApiGetSelectiveMechagraphInput`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Input {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    netuid: NetUid,
    /// The field `subid`, of type `subtensor_runtime_common::MechId`.
    subid: MechId,
    /// The field `metagraph_indexes`, of type `Vec<u16>`.
    metagraph_indexes: Sequence<u16>,
}

const _: () = assert!(
    size_of::<Input>() == if cfg!(target_pointer_width = "64") { 24 } else { 12 },
    "`BittensorMetalNodeSubtensorSubnetInfoRuntimeApiGetSelectiveMechagraphInput` is 24 bytes where a pointer is 8, and 12 where it is 4"
);
const _: () = assert!(
    align_of::<Input>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorSubnetInfoRuntimeApiGetSelectiveMechagraphInput` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Input {
    type Native<'call> = get_selective_mechagraph::Input<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let netuid = self.netuid;
        let subid = self.subid;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let metagraph_indexes = unsafe { self.metagraph_indexes.view(lent) }?;
        Ok(get_selective_mechagraph::Input { netuid, subid, metagraph_indexes })
    }
}

/// Writes the encoded inputs of `SubnetInfoRuntimeApi::get_selective_mechagraph` to `output`,
/// and the length of the encoding to `output_written`.
///
/// # Safety
///
/// `inputs`, when not null, is valid for a read of one [`Input`], and each sequence it lends is
/// valid for reads of its items; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_subnet_info_runtime_api_get_selective_mechagraph_encode(
    inputs: Option<NonNull<Input>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(inputs, output, output_written) })
}
/// Decodes the SCALE result of `SubnetInfoRuntimeApi::get_selective_mechagraph`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stable. The non-null destination is writable
/// for one result. The input remains readable and unwritten through every use of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_subnet_info_runtime_api_get_selective_mechagraph_decode(
    encoded: Slice,
    output_value: Option<NonNull<OptionKindRecord>>,
) -> Status {
    // SAFETY: the caller lends the bytes and the writable result.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the result.
///
/// # Safety
///
/// The caller lends the bytes and writable result.
unsafe fn decode_output(
    encoded: Slice,
    output_value: Option<NonNull<OptionKindRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the bytes and the writable result.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            get_selective_mechagraph::decode(input).map(OptionKindRecord::from)
        })
    }
}
