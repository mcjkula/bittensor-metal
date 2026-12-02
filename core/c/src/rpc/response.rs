//! The envelope exports: a response to one request, a subscription notification, and the error
//! object of a failed request.

use core::ptr::NonNull;

use rpc::json::reader::ParseError;
use rpc::response::{self, ResponseError};

use crate::admission;
use crate::range::{Extent, Separated};
use crate::slice::{self, Slice};
use crate::status::Status;

/// `kind` of a response that holds a result.
pub const RESPONSE_RESULT: u8 = 0;
/// `kind` of a response that holds an error.
pub const RESPONSE_ERROR: u8 = 1;

/// A validated response (`BittensorMetalRpcResponse`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Response {
    /// The result, or the error object, as JSON inside the response.
    pub json: Slice,
    /// [`RESPONSE_RESULT`] or [`RESPONSE_ERROR`].
    pub kind: u8,
    /// The error code; zero for a result.
    pub error_code: i64,
}

/// The parts of one subscription notification (`BittensorMetalRpcNotification`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Notification {
    /// The method, as a JSON string.
    pub method_json: Slice,
    /// The subscription id, without its quotes.
    pub subscription: Slice,
    /// The result, as JSON.
    pub result_json: Slice,
}

/// The code and message of an error object (`BittensorMetalRpcError`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct RpcError {
    /// The error code.
    pub code: i64,
    /// The message, still escaped, without its quotes.
    pub message: Slice,
}

const _: () = assert!(
    size_of::<Response>() == size_of::<Slice>() + align_of::<u64>() + size_of::<i64>()
        && size_of::<Notification>() == 3 * size_of::<Slice>()
        && size_of::<RpcError>() == size_of::<u64>() + size_of::<Slice>(),
    "the envelope carriers keep the header's layout",
);

/// Validates the response `response` to the request `expected_id` and lends its result or error
/// object in `out_response`.
///
/// # Safety
///
/// `response` describes readable caller memory that stays unchanged while the lent JSON is used;
/// `out_response`, when not null and aligned, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_response_decode(
    response: Slice,
    expected_id: u64,
    out_response: Option<NonNull<Response>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { decode(response, expected_id, out_response) })
}

/// Validates the subscription notification `notification` and lends its parts in
/// `out_notification`.
///
/// # Safety
///
/// `notification` describes readable caller memory that stays unchanged while the lent parts
/// are used; `out_notification`, when not null and aligned, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_notification_decode(
    notification: Slice,
    out_notification: Option<NonNull<Notification>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { decode_notification(notification, out_notification) })
}

/// Decodes the error object `json` into `out_error`, whose message it lends.
///
/// # Safety
///
/// `json` describes readable caller memory that stays unchanged while the message is used;
/// `out_error`, when not null and aligned, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_error_result_decode(
    json: Slice,
    out_error: Option<NonNull<RpcError>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { decode_error(json, out_error) })
}

/// The status of a response that does not validate.
const fn envelope_status(failure: ResponseError) -> Status {
    match failure {
        ResponseError::MalformedJson(ParseError::Malformed) => Status::RpcJsonMalformed,
        ResponseError::MalformedJson(ParseError::NestingTooDeep) => Status::RpcNestingTooDeep,
        ResponseError::IdMismatch => Status::RpcIdMismatch,
        ResponseError::MissingResult | ResponseError::DuplicateResult => Status::RpcInvalidEnvelope,
    }
}

/// [`bittensor_metal_rpc_response_decode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_rpc_response_decode`].
unsafe fn decode(
    response: Slice,
    expected_id: u64,
    out_response: Option<NonNull<Response>>,
) -> Result<(), Status> {
    let _: Separated = admission::separate([Extent::pointee(out_response)], [response.extent()])?;
    let output = slice::aligned(out_response).map_err(Status::pointer)?;
    // SAFETY: the caller lends `response` for the call.
    let text = unsafe { admission::input(response) }?;
    let decoded = match response::parse(text, expected_id).map_err(envelope_status)? {
        response::Response::Result(json) => {
            Response { json: crate::rpc::lent(json), kind: RESPONSE_RESULT, error_code: 0 }
        }
        response::Response::Error(object) => Response {
            json: crate::rpc::lent(object.json),
            kind: RESPONSE_ERROR,
            error_code: object.code,
        },
    };
    // SAFETY: the out-parameter is admitted and separated from `response`.
    unsafe { admission::put(output, decoded) };
    Ok(())
}

/// [`bittensor_metal_rpc_notification_decode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_rpc_notification_decode`].
unsafe fn decode_notification(
    notification: Slice,
    out_notification: Option<NonNull<Notification>>,
) -> Result<(), Status> {
    let _: Separated =
        admission::separate([Extent::pointee(out_notification)], [notification.extent()])?;
    let output = slice::aligned(out_notification).map_err(Status::pointer)?;
    // SAFETY: the caller lends `notification` for the call.
    let text = unsafe { admission::input(notification) }?;
    let parts = response::parse_notification(text).map_err(crate::rpc::result_status)?;
    let decoded = Notification {
        method_json: crate::rpc::lent(parts.method_json),
        subscription: crate::rpc::lent(parts.subscription),
        result_json: crate::rpc::lent(parts.result_json),
    };
    // SAFETY: the out-parameter is admitted and separated from `notification`.
    unsafe { admission::put(output, decoded) };
    Ok(())
}

/// [`bittensor_metal_rpc_error_result_decode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_rpc_error_result_decode`].
unsafe fn decode_error(json: Slice, out_error: Option<NonNull<RpcError>>) -> Result<(), Status> {
    let _: Separated = admission::separate([Extent::pointee(out_error)], [json.extent()])?;
    let output = slice::aligned(out_error).map_err(Status::pointer)?;
    // SAFETY: the caller lends `json` for the call.
    let text = unsafe { admission::input(json) }?;
    let object = response::decode_error(text).map_err(crate::rpc::result_status)?;
    // SAFETY: the out-parameter is admitted and separated from `json`.
    unsafe {
        admission::put(
            output,
            RpcError { code: object.code, message: crate::rpc::lent(object.message) },
        )
    };
    Ok(())
}
