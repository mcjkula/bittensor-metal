//! Status conversions shared by generated C exports.

use c::status::Status;

/// Returns [`Status::Ok`] for a unit result, or the error status.
pub(crate) const fn from_result(result: Result<(), Status>) -> Status {
    match result {
        Ok(()) => Status::Ok,
        Err(status) => status,
    }
}
