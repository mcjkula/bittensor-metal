//! JSON-RPC responses from Subtensor nodes: the envelope of a response or a notification, and the
//! results of each request.
//!
//! Every slice a decoder returns borrows the input it was given.

use core::error::Error;
use core::fmt;

use crate::json::reader::{self, ParseError, Reader, Token};

pub mod results;
pub mod sequences;
mod token;

/// Reasons [`parse`] rejects a response.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResponseError {
    /// The response holds both a result and an error, or one of them twice.
    DuplicateResult,
    /// The response answers another request id.
    IdMismatch,
    /// The response is not JSON, or not a JSON-RPC 2.0 envelope; the inner error says which.
    MalformedJson(ParseError),
    /// The response holds neither a result nor an error.
    MissingResult,
}

impl From<ParseError> for ResponseError {
    fn from(source: ParseError) -> Self {
        Self::MalformedJson(source)
    }
}

impl fmt::Display for ResponseError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::DuplicateResult => "JSON-RPC response has duplicate result or error",
            Self::IdMismatch => "JSON-RPC response id does not match request id",
            Self::MalformedJson(_) => "JSON-RPC response envelope is malformed",
            Self::MissingResult => "JSON-RPC response has neither result nor error",
        })
    }
}

impl Error for ResponseError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::MalformedJson(source) => Some(source),
            Self::DuplicateResult | Self::IdMismatch | Self::MissingResult => None,
        }
    }
}

/// The JSON-RPC error object of a response.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RpcError<'input> {
    /// The error code.
    pub code: i64,
    /// The message, still escaped, without its quotes.
    pub message: &'input [u8],
    /// The whole error object as JSON.
    pub json: &'input [u8],
}

/// A validated response: its result JSON or its error object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Response<'input> {
    /// The result, as JSON.
    Result(&'input [u8]),
    /// The error object.
    Error(RpcError<'input>),
}

/// The parts of one subscription notification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Notification<'input> {
    /// The method, as a JSON string.
    pub method_json: &'input [u8],
    /// The subscription id, which holds no escape, without its quotes.
    pub subscription: &'input [u8],
    /// The result, as JSON.
    pub result_json: &'input [u8],
}

/// The code and message of a JSON-RPC error object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ErrorResponse<'input> {
    /// The error code.
    pub code: i64,
    /// The message, still escaped, without its quotes.
    pub message: &'input [u8],
}

/// The members of an envelope the decoder reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Field {
    /// `jsonrpc`.
    Jsonrpc,
    /// `id`.
    Id,
    /// `result`.
    Result,
    /// `error`.
    Error,
}

/// What a response says of its id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Id {
    /// No id yet.
    Missing,
    /// The expected id.
    Matched,
    /// `null`, which only an error may carry.
    Null,
}

/// The `subscription` and `result` of a notification's `params`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct NotificationParams<'input> {
    /// The subscription id.
    subscription: &'input [u8],
    /// The result, as JSON.
    result: &'input [u8],
}

impl Field {
    /// The member the raw key `key` names, compared after unescaping, or `None` for a member the
    /// decoder skips.
    fn of(key: &[u8]) -> Result<Option<Self>, ParseError> {
        if token::eq(key, b"jsonrpc")? {
            return Ok(Some(Self::Jsonrpc));
        }
        if token::eq(key, b"id")? {
            return Ok(Some(Self::Id));
        }
        if token::eq(key, b"result")? {
            return Ok(Some(Self::Result));
        }
        if token::eq(key, b"error")? {
            return Ok(Some(Self::Error));
        }
        Ok(None)
    }
}

// laws: unverified -- loops over arbitrary JSON response envelope with Reader
/// Validates the response `input` to the request `expected_id` and returns its result or its
/// error.
pub fn parse(input: &[u8], expected_id: u64) -> Result<Response<'_>, ResponseError> {
    let mut reader = Reader::new(input);
    if reader.read_required()? != Token::BeginObject {
        return Err(ResponseError::MalformedJson(ParseError::Malformed));
    }
    let mut has_jsonrpc = false;
    let mut id = Id::Missing;
    let mut response = None;
    // Bound: every pass reads a member, consuming input, until the object closes.
    while let Some(key) = reader.read_required()?.key_or_end()? {
        let value = reader.read_required()?;
        let value_start = reader.value_start();
        let field = Field::of(key)?;
        match field {
            Some(Field::Jsonrpc) => {
                if has_jsonrpc || !version(&value)? {
                    return Err(ResponseError::MalformedJson(ParseError::Malformed));
                }
                has_jsonrpc = true;
            }
            Some(Field::Id) => {
                if id != Id::Missing {
                    return Err(ResponseError::MalformedJson(ParseError::Malformed));
                }
                id = request_id(&value, expected_id)?;
            }
            Some(Field::Result) => {
                if response.is_some() {
                    return Err(ResponseError::DuplicateResult);
                }
                reader.skip_value(&value)?;
                response = Some(Response::Result(reader.span(value_start)));
            }
            Some(Field::Error) => {
                if response.is_some() {
                    return Err(ResponseError::DuplicateResult);
                }
                let fields = error_object(&mut reader, &value)?;
                let json = reader.span(value_start);
                response = Some(Response::Error(RpcError {
                    code: fields.code,
                    message: fields.message,
                    json,
                }));
            }
            None => reader.skip_value(&value)?,
        }
    }
    let rest = reader.read()?;
    if rest.is_some() || !has_jsonrpc || id == Id::Missing {
        return Err(ResponseError::MalformedJson(ParseError::Malformed));
    }
    let decoded = response.ok_or(ResponseError::MissingResult)?;
    if id == Id::Null && matches!(decoded, Response::Result(_)) {
        return Err(ResponseError::MalformedJson(ParseError::Malformed));
    }
    Ok(decoded)
}

/// Whether `value` is the string `"2.0"` after unescaping.
fn version(value: &Token<'_>) -> Result<bool, ParseError> {
    token::eq(token::string(value)?, b"2.0")
}

/// What the id `value` says of a response to `expected_id`.
fn request_id(value: &Token<'_>, expected_id: u64) -> Result<Id, ResponseError> {
    if *value == Token::Null {
        return Ok(Id::Null);
    }
    let raw = token::number(value)?;
    let actual = parse_id(raw)?;
    if actual != expected_id {
        return Err(ResponseError::IdMismatch);
    }
    Ok(Id::Matched)
}

/// The request id a number holds.
fn parse_id(raw: &[u8]) -> Result<u64, ResponseError> {
    reader::parse_u64(raw).ok_or(ResponseError::MalformedJson(ParseError::Malformed))
}

// laws: unverified -- loops over arbitrary JSON notification envelope with Reader
/// Validates the notification `input` and returns its method, subscription and result.
pub fn parse_notification(input: &[u8]) -> Result<Notification<'_>, ParseError> {
    let mut reader = Reader::new(input);
    if reader.read_required()? != Token::BeginObject {
        return Err(ParseError::Malformed);
    }
    let mut has_jsonrpc = false;
    let mut method_json = None;
    let mut params = None;
    // Bound: every pass reads a member, consuming input, until the object closes.
    while let Some(key) = reader.read_required()?.key_or_end()? {
        let value = reader.read_required()?;
        let value_start = reader.value_start();
        if token::eq(key, b"jsonrpc")? {
            if has_jsonrpc || !version(&value)? {
                return Err(ParseError::Malformed);
            }
            has_jsonrpc = true;
        } else if token::eq(key, b"method")? {
            if method_json.is_some() {
                return Err(ParseError::Malformed);
            }
            let _: &[u8] = token::string(&value)?;
            method_json = Some(reader.span(value_start));
        } else if token::eq(key, b"params")? {
            if params.is_some() {
                return Err(ParseError::Malformed);
            }
            params = Some(notification_params(&mut reader, &value)?);
        } else if token::eq(key, b"id")? {
            return Err(ParseError::Malformed);
        } else {
            reader.skip_value(&value)?;
        }
    }
    if reader.read()?.is_some() || !has_jsonrpc {
        return Err(ParseError::Malformed);
    }
    let decoded_params = params.ok_or(ParseError::Malformed)?;
    Ok(Notification {
        method_json: method_json.ok_or(ParseError::Malformed)?,
        subscription: decoded_params.subscription,
        result_json: decoded_params.result,
    })
}

// laws: unverified -- loops over arbitrary JSON error object with Reader
/// Decodes the JSON-RPC error object `input`.
pub fn decode_error(input: &[u8]) -> Result<ErrorResponse<'_>, ParseError> {
    let mut reader = Reader::new(input);
    let first = reader.read_required()?;
    let fields = error_object(&mut reader, &first)?;
    if reader.read()?.is_some() {
        return Err(ParseError::Malformed);
    }
    Ok(fields)
}

/// Reads the `params` object of a notification, whose first token `first` was just read.
fn notification_params<'input>(
    reader: &mut Reader<'input>,
    first: &Token<'input>,
) -> Result<NotificationParams<'input>, ParseError> {
    if *first != Token::BeginObject {
        return Err(ParseError::Malformed);
    }
    let mut subscription = None;
    let mut result = None;
    // Bound: every pass reads a member, consuming input, until the object closes.
    while let Some(key) = reader.read_required()?.key_or_end()? {
        let value = reader.read_required()?;
        let value_start = reader.value_start();
        if token::eq(key, b"subscription")? {
            if subscription.is_some() {
                return Err(ParseError::Malformed);
            }
            subscription = Some(token::plain_string(token::string(&value)?)?);
        } else if token::eq(key, b"result")? {
            if result.is_some() {
                return Err(ParseError::Malformed);
            }
            reader.skip_value(&value)?;
            result = Some(reader.span(value_start));
        } else {
            reader.skip_value(&value)?;
        }
    }
    Ok(NotificationParams {
        subscription: subscription.ok_or(ParseError::Malformed)?,
        result: result.ok_or(ParseError::Malformed)?,
    })
}

/// Reads an error object, whose first token `first` was just read.
fn error_object<'input>(
    reader: &mut Reader<'input>,
    first: &Token<'input>,
) -> Result<ErrorResponse<'input>, ParseError> {
    if *first != Token::BeginObject {
        return Err(ParseError::Malformed);
    }
    let mut code = None;
    let mut message = None;
    // Bound: every pass reads a member, consuming input, until the object closes.
    while let Some(key) = reader.read_required()?.key_or_end()? {
        let value = reader.read_required()?;
        if token::eq(key, b"code")? {
            if code.is_some() {
                return Err(ParseError::Malformed);
            }
            let raw = token::number(&value)?;
            code = Some(reader::parse_i64(raw).ok_or(ParseError::Malformed)?);
        } else if token::eq(key, b"message")? {
            if message.is_some() {
                return Err(ParseError::Malformed);
            }
            message = Some(token::string(&value)?);
        } else {
            reader.skip_value(&value)?;
        }
    }
    Ok(ErrorResponse {
        code: code.ok_or(ParseError::Malformed)?,
        message: message.ok_or(ParseError::Malformed)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const MALFORMED: Result<Response<'static>, ResponseError> =
        Err(ResponseError::MalformedJson(ParseError::Malformed));

    fn result(input: &[u8], id: u64) -> &[u8] {
        match parse(input, id) {
            Ok(Response::Result(json)) => json,
            other => panic!("expected a result, got {other:?}"),
        }
    }

    fn error(input: &[u8], id: u64) -> RpcError<'_> {
        match parse(input, id) {
            Ok(Response::Error(object)) => object,
            other => panic!("expected an error, got {other:?}"),
        }
    }

    #[test]
    fn parse_borrows_exact_result_and_error_json() {
        assert_eq!(result(br#"{"jsonrpc":"2.0","id":1,"result":"0x0102"}"#, 1), br#""0x0102""#);
        let failure = error(
            br#"{"jsonrpc":"2.0","id":2,"error":{"code":-32602,"message":"bad\nparams"}}"#,
            2,
        );
        assert_eq!(failure.code, -32602);
        assert_eq!(failure.json, br#"{"code":-32602,"message":"bad\nparams"}"#);
    }

    #[test]
    fn parse_compares_protocol_strings_after_json_unescaping() {
        let success = result(
            br#"{"j\u0073onrpc":"\u0032.0","\u0069d":1,"res\u0075lt":"\u0030x0\u00310\u0032"}"#,
            1,
        );
        assert_eq!(success, br#""\u0030x0\u00310\u0032""#);
        let failure = error(
            br#"{"jsonrpc":"2.0","id":2,"err\u006fr":{"c\u006fde":-1,"mess\u0061ge":"bad"}}"#,
            2,
        );
        assert_eq!(failure.code, -1);
        assert_eq!(failure.json, br#"{"c\u006fde":-1,"mess\u0061ge":"bad"}"#);
        assert_eq!(
            parse(br#"{"jsonrpc":"2.0","id":1,"result":"0x00","res\u0075lt":"0x01"}"#, 1),
            Err(ResponseError::DuplicateResult)
        );
    }

    #[test]
    fn parse_keeps_key_lookalikes_unknown_and_rejects_escaped_duplicates() {
        let response = br#"{"jsonrpc_":{"nested":[1]},"i":2,"resultx":"0x01","errorx":{"code":-1},"jsonrpc":"2.0","id":1,"result":"0x00"}"#;
        assert_eq!(result(response, 1), br#""0x00""#);
        let rejected: [&[u8]; 4] = [
            br#"{"jsonrpc":"2.0","j\u0073onrpc":"2.0","id":1,"result":null}"#,
            br#"{"jsonrpc":"2.0","id":1,"\u0069d":1,"result":null}"#,
            br#"{"jsonrpc":"2.0","id":1,"res\xult":0,"result":null}"#,
            b"{\"\xFF\":0,\"jsonrpc\":\"2.0\",\"id\":1,\"result\":null}",
        ];
        for input in rejected {
            assert_eq!(parse(input, 1), MALFORMED);
        }
    }

    #[test]
    fn parse_accepts_null_ids_only_for_error_responses() {
        let inputs: [&[u8]; 2] = [
            br#"{"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Parse error"}}"#,
            br#"{"error":{"code":-32700,"message":"Parse error"},"id":null,"jsonrpc":"2.0"}"#,
        ];
        for input in inputs {
            let object = error(input, 42);
            assert_eq!(object.code, -32700);
            assert_eq!(object.message, b"Parse error");
            assert_eq!(object.json, br#"{"code":-32700,"message":"Parse error"}"#);
            assert!(input.as_ptr_range().contains(&object.json.as_ptr()));
        }
        assert_eq!(parse(br#"{"jsonrpc":"2.0","id":null,"result":null}"#, 42), MALFORMED);
        assert_eq!(parse(br#"{"jsonrpc":"2.0","id":null}"#, 42), Err(ResponseError::MissingResult));
        assert_eq!(
            parse(br#"{"jsonrpc":"2.0","error":{"code":-1,"message":"bad"}}"#, 42),
            MALFORMED
        );
        assert_eq!(
            parse(
                br#"{"jsonrpc":"2.0","id":null,"id":42,"error":{"code":-1,"message":"bad"}}"#,
                42
            ),
            MALFORMED
        );
        assert_eq!(
            parse(
                br#"{"jsonrpc":"2.0","id":null,"result":null,"error":{"code":-1,"message":"bad"}}"#,
                42
            ),
            Err(ResponseError::DuplicateResult)
        );
        assert_eq!(
            parse(br#"{"jsonrpc":"2.0","id":41,"error":{"code":-1,"message":"bad"}}"#, 42),
            Err(ResponseError::IdMismatch)
        );
    }

    #[test]
    fn parse_accepts_the_full_request_id_domain() {
        let input = br#"{"jsonrpc":"2.0","id":18446744073709551615,"result":"0x00"}"#;
        assert_eq!(result(input, u64::MAX), br#""0x00""#);
        let past = br#"{"jsonrpc":"2.0","id":18446744073709551616,"result":"0x00"}"#;
        assert_eq!(parse(past, u64::MAX), MALFORMED);
    }

    #[test]
    fn parse_preserves_object_results_as_exact_json() {
        assert_eq!(
            result(br#"{"result":{"value":1},"id":3,"jsonrpc":"2.0"}"#, 3),
            br#"{"value":1}"#
        );
    }

    #[test]
    fn parse_rejects_malformed_and_ambiguous_envelopes_explicitly() {
        assert_eq!(parse(br#"{"jsonrpc":"2.0","id":1}"#, 1), Err(ResponseError::MissingResult));
        assert_eq!(
            parse(br#"{"jsonrpc":"2.0","id":1,"result":"0x00","result":"0x01"}"#, 1),
            Err(ResponseError::DuplicateResult)
        );
        assert_eq!(
            parse(
                br#"{"jsonrpc":"2.0","id":1,"result":"0x00","error":{"code":-1,"message":"bad"}}"#,
                1
            ),
            Err(ResponseError::DuplicateResult)
        );
        assert_eq!(
            parse(br#"{"jsonrpc":"2.0","id":2,"result":"0x00"}"#, 1),
            Err(ResponseError::IdMismatch)
        );
        let rejected: [&[u8]; 8] = [
            br#"{"jsonrpc":"1.0","id":1,"result":"0x00"}"#,
            br#"{"jsonrpc":"2.0","result":"0x00"}"#,
            br#"{"jsonrpc":"2.0","id":1.0,"result":"0x00"}"#,
            br#"{"jsonrpc":"2.0","id":1,"error":{"code":-1e0,"message":"bad"}}"#,
            br#"{"jsonrpc":"2.0","id":1,"result":"0x00"}x"#,
            br#"{"jsonrpc":"2.0","id":1,"result":"0x00","late":"#,
            br#"{"jsonrpc":"2.0","id":1,"error":{"message":"bad"}}"#,
            br#"{"jsonrpc":"2.0","id":1,"error":{"code":-1}}"#,
        ];
        for input in rejected {
            assert_eq!(parse(input, 1), MALFORMED);
        }
    }

    #[test]
    fn parse_borrows_its_input_without_mutation() {
        let input = *br#"{"jsonrpc":"2.0","id":1,"result":"0x00"}"#;
        let before = input;
        let json = result(&input, 1);
        let range = input.as_ptr_range();
        assert!(range.contains(&json.as_ptr()));
        assert!(json.as_ptr_range().end <= range.end);
        assert_eq!(before, input);
    }

    #[test]
    fn error_object_and_envelope_keep_distinct_input_domains() {
        let object = br#"{"code":-32601,"message":"no\u0070e"}"#;
        let message = br"no\u0070e";
        let decoded = decode_error(object);
        assert_eq!(decoded, Ok(ErrorResponse { code: -32601, message }));
        let offset = object.len().saturating_sub(message.len()).saturating_sub(2);
        assert_eq!(object.get(offset..offset.saturating_add(message.len())), Some(&message[..]));
        assert_eq!(
            decoded.map(|parsed| parsed.message.as_ptr()),
            Ok(object.as_ptr().wrapping_add(offset))
        );
        assert_eq!(parse(object, 7), MALFORMED);
        let envelope = br#"{"jsonrpc":"2.0","id":7,"error":{"code":-32601,"message":"no\u0070e"}}"#;
        let response = error(envelope, 7);
        assert_eq!(response.json, object);
        assert_eq!(response.message, message);
        assert_eq!(decode_error(envelope), Err(ParseError::Malformed));
    }

    #[test]
    fn notifications_borrow_their_parts() {
        let input = br#"{"jsonrpc":"2.0","method":"chain_finalizedHead","params":{"subscription":"abc","result":{"number":"0x1"}}}"#;
        assert_eq!(
            parse_notification(input),
            Ok(Notification {
                method_json: br#""chain_finalizedHead""#,
                subscription: b"abc",
                result_json: br#"{"number":"0x1"}"#,
            })
        );
        let rejected: [&[u8]; 4] = [
            br#"{"jsonrpc":"2.0","method":"m","params":{"subscription":"a\u0062","result":0}}"#,
            br#"{"jsonrpc":"2.0","method":"m","params":{"subscription":"a"}}"#,
            br#"{"jsonrpc":"2.0","params":{"subscription":"a","result":0}}"#,
            br#"{"jsonrpc":"2.0","id":1,"method":"m","params":{"subscription":"a","result":0}}"#,
        ];
        for notification in rejected {
            assert_eq!(parse_notification(notification), Err(ParseError::Malformed));
        }
    }

    #[test]
    fn nesting_reaches_eight_levels_and_not_nine() {
        let eight = br#"{"jsonrpc":"2.0","id":1,"result":[[[[[[[0]]]]]]]}"#;
        assert_eq!(result(eight, 1), b"[[[[[[[0]]]]]]]");
        let nine = br#"{"jsonrpc":"2.0","id":1,"result":[[[[[[[[0]]]]]]]]}"#;
        assert_eq!(parse(nine, 1), Err(ResponseError::MalformedJson(ParseError::NestingTooDeep)));
    }
}
