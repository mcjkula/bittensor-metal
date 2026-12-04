//! The C export of the constant `Contracts::Environment`.

use c::status::Status;

use crate::status;

/// Returns [`Status::Ok`]: the constant `Contracts::Environment` holds no byte.
#[unsafe(no_mangle)]
pub const extern "C" fn bittensor_metal_node_subtensor_constant_contracts_environment_decode()
-> Status {
    status::from_result(Ok(()))
}
