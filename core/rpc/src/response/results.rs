//! The results of the requests whose answer is one value: a subscription, a flag, hex data, a
//! hash, an integer, or one object of fixed fields.

use core::error::Error;
use core::fmt;

use crate::json::hex;
use crate::json::reader::{self, DecodedString, ParseError, Reader, Token};
use crate::response::token;

/// Bytes of a block or extrinsic hash.
pub const HASH_BYTES: usize = 32;

/// Bytes of a 256-bit quantity.
pub const QUANTITY_BYTES: usize = 32;

/// Bytes of a 128-bit balance.
pub const BALANCE_BYTES: usize = 16;

/// Most hex digits of a 256-bit quantity.
const MAX_QUANTITY_DIGITS: usize = 64;

/// Bytes of a runtime API identifier.
const API_ID_BYTES: usize = 8;

/// Bits of one hex digit.
const NIBBLE_BITS: u32 = 4;

/// Reasons a variable-length hex result is not decoded into an output buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BytesDecodeError {
    /// The JSON or hex text is malformed, or nests past [`reader::MAX_JSON_DEPTH`].
    MalformedJson(ParseError),
    /// The output buffer is shorter than the decoded byte count.
    OutputTooSmall {
        /// Exact bytes the decoded value needs.
        required: usize,
    },
}

impl From<ParseError> for BytesDecodeError {
    fn from(source: ParseError) -> Self {
        Self::MalformedJson(source)
    }
}

impl fmt::Display for BytesDecodeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::MalformedJson(_) => f.write_str("JSON-RPC byte result is malformed"),
            Self::OutputTooSmall { required } => {
                write!(f, "output buffer is smaller than the {required} required bytes")
            }
        }
    }
}

impl Error for BytesDecodeError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::MalformedJson(source) => Some(source),
            Self::OutputTooSmall { required: _ } => None,
        }
    }
}

/// The dispatch class of an extrinsic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DispatchClass {
    /// `normal`.
    Normal,
    /// `operational`.
    Operational,
    /// `mandatory`.
    Mandatory,
}

/// The `payment_queryInfo` result: the weight, class and fee of an extrinsic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeDispatch {
    /// The reference time of the weight.
    pub ref_time: u64,
    /// The proof size of the weight.
    pub proof_size: u64,
    /// The dispatch class.
    pub class: DispatchClass,
    /// The partial fee, little-endian.
    pub partial_fee: [u8; BALANCE_BYTES],
}

/// The `state_getRuntimeVersion` result; the names and the APIs borrow the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeVersion<'input> {
    /// The spec name, still escaped, without its quotes.
    pub spec_name_escaped: &'input [u8],
    /// The implementation name, still escaped, without its quotes.
    pub impl_name_escaped: &'input [u8],
    /// The `apis` array, as JSON.
    pub apis_json: &'input [u8],
    /// The authoring version.
    pub authoring_version: u32,
    /// The spec version.
    pub spec_version: u32,
    /// The implementation version.
    pub impl_version: u32,
    /// The transaction version.
    pub transaction_version: u32,
    /// The system version, which `stateVersion` repeats.
    pub system_version: u8,
    /// Number of runtime APIs.
    pub api_count: usize,
}

/// The `system_properties` result; the symbol borrows the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SystemProperties<'input> {
    /// The token symbol, still escaped, without its quotes.
    pub token_symbol_escaped: &'input [u8],
    /// The token decimals.
    pub token_decimals: u32,
    /// The SS58 format, when the node names one.
    pub ss58_format: Option<u16>,
}

/// The weight of a dispatch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Weight {
    /// The reference time.
    ref_time: u64,
    /// The proof size.
    proof_size: u64,
}

// laws: unverified -- parses arbitrary JSON subscription string with Reader
/// The subscription id a subscribe request returns, which holds no escape.
pub fn decode_subscription_result(input: &[u8]) -> Result<&[u8], ParseError> {
    let mut reader = Reader::new(input);
    let subscription = token::plain_string(token::string(&reader.read_required()?)?)?;
    end(&mut reader)?;
    Ok(subscription)
}

// laws: unverified -- parses arbitrary JSON boolean with Reader
/// The flag an unsubscribe request returns.
pub fn decode_boolean_result(input: &[u8]) -> Result<bool, ParseError> {
    let mut reader = Reader::new(input);
    let first = reader.read_required()?;
    end(&mut reader)?;
    match first {
        Token::Boolean(value) => Ok(value),
        Token::BeginObject
        | Token::EndObject
        | Token::BeginArray
        | Token::EndArray
        | Token::Key(_)
        | Token::String(_)
        | Token::Number(_)
        | Token::Null => Err(ParseError::Malformed),
    }
}

// laws: unverified -- parses arbitrary JSON hex result and writes output slice
/// Decodes the hex `state_call` result into the front of `output` and returns its byte count.
///
/// Validates the entire JSON string and hex digits before checking `output.len()` or writing;
/// returns [`BytesDecodeError::OutputTooSmall`] without writing when `output` is too short.
pub fn decode_state_call_result(
    input: &[u8],
    output: &mut [u8],
) -> Result<usize, BytesDecodeError> {
    required_hex(input, output)
}

// laws: unverified -- parses arbitrary JSON hex result and writes output slice
/// Decodes the hex `eth_call` result as [`decode_state_call_result`] does.
pub fn decode_eth_call_result(input: &[u8], output: &mut [u8]) -> Result<usize, BytesDecodeError> {
    required_hex(input, output)
}

// laws: unverified -- parses arbitrary JSON hex result and writes output slice
/// Decodes the hex metadata a `Metadata_metadata_at_version` call returns as
/// [`decode_state_call_result`] does.
pub fn decode_metadata_at_version_result(
    input: &[u8],
    output: &mut [u8],
) -> Result<usize, BytesDecodeError> {
    required_hex(input, output)
}

// laws: unverified -- parses arbitrary JSON optional hex result and writes output slice
/// Decodes the hex `state_getStorage` result as [`decode_state_call_result`] does, or returns
/// `None` for `null`.
pub fn decode_state_get_storage_result(
    input: &[u8],
    output: &mut [u8],
) -> Result<Option<usize>, BytesDecodeError> {
    optional_hex(input, output)
}

// laws: unverified -- parses arbitrary JSON hash string with Reader
/// The extrinsic hash `author_submitExtrinsic` returns.
pub fn decode_author_submit_extrinsic_result(input: &[u8]) -> Result<[u8; HASH_BYTES], ParseError> {
    required_hash(input)
}

// laws: unverified -- parses arbitrary JSON hash string with Reader
/// The transaction hash `eth_sendRawTransaction` returns.
pub fn decode_eth_send_raw_transaction_result(
    input: &[u8],
) -> Result<[u8; HASH_BYTES], ParseError> {
    required_hash(input)
}

// laws: unverified -- parses arbitrary JSON hash string with Reader
/// The block hash `chain_getFinalizedHead` returns.
pub fn decode_chain_get_finalized_head_result(
    input: &[u8],
) -> Result<[u8; HASH_BYTES], ParseError> {
    required_hash(input)
}

// laws: unverified -- parses arbitrary JSON optional hash string with Reader
/// The block hash `chain_getBlockHash` returns, or `None` for `null`.
pub fn decode_chain_get_block_hash_result(
    input: &[u8],
) -> Result<Option<[u8; HASH_BYTES]>, ParseError> {
    let mut reader = Reader::new(input);
    let hash = match reader.read_required()? {
        Token::Null => None,
        Token::String(raw) => Some(token::fixed_hex::<HASH_BYTES>(raw)?),
        Token::BeginObject
        | Token::EndObject
        | Token::BeginArray
        | Token::EndArray
        | Token::Key(_)
        | Token::Number(_)
        | Token::Boolean(_) => return Err(ParseError::Malformed),
    };
    end(&mut reader)?;
    Ok(hash)
}

// laws: unverified -- parses arbitrary JSON nonce integer with Reader
/// The account nonce `system_accountNextIndex` returns.
pub fn decode_system_account_next_index_result(input: &[u8]) -> Result<u64, ParseError> {
    let mut reader = Reader::new(input);
    let raw = token::number(&reader.read_required()?)?;
    let value = reader::parse_u64(raw).ok_or(ParseError::Malformed)?;
    end(&mut reader)?;
    Ok(value)
}

// laws: unverified -- parses arbitrary JSON hex quantity with Reader
/// The 256-bit quantity, little-endian, an Ethereum quantity result holds.
pub fn decode_eth_quantity_result(input: &[u8]) -> Result<[u8; QUANTITY_BYTES], ParseError> {
    let mut reader = Reader::new(input);
    let raw = token::string(&reader.read_required()?)?;
    end(&mut reader)?;
    let mut decoded = DecodedString::new(raw);
    if token::next(&mut decoded)? != Some(b'0') || token::next(&mut decoded)? != Some(b'x') {
        return Err(ParseError::Malformed);
    }
    let mut digits = [0_u8; MAX_QUANTITY_DIGITS];
    let mut count: usize = 0;
    // Bound: every pass decodes one digit up to `MAX_QUANTITY_DIGITS` or fails.
    while let Some(character) = token::next(&mut decoded)? {
        let slot = digits.get_mut(count).ok_or(ParseError::Malformed)?;
        *slot = hex::digit(character).ok_or(ParseError::Malformed)?;
        count = count.saturating_add(1);
    }
    let significant = digits.get(..count).unwrap_or(&[]);
    match significant {
        [] | [0, _, ..] => return Err(ParseError::Malformed),
        _ => {}
    }
    let mut value = [0_u8; QUANTITY_BYTES];
    let (head, pairs) = significant.as_rchunks::<2>();
    let mut bytes = value.iter_mut();
    // reason: at most 64 digits make at most 32 pairs, written from the last digit; the pairs
    // lead so that the zip never draws a byte past the last pair.
    for (&[high, low], byte) in pairs.iter().rev().zip(bytes.by_ref()) {
        *byte = (high << NIBBLE_BITS) | low;
    }
    if let (Some(byte), &[low]) = (bytes.next(), head) {
        *byte = low;
    }
    Ok(value)
}

// laws: unverified -- parses arbitrary JSON system properties object with Reader
/// The `system_properties` result; a value in a one-element array counts as the value.
pub fn decode_system_properties_result(input: &[u8]) -> Result<SystemProperties<'_>, ParseError> {
    let mut reader = Reader::new(input);
    if reader.read_required()? != Token::BeginObject {
        return Err(ParseError::Malformed);
    }
    let mut decimals = None;
    let mut symbol_escaped = None;
    let mut ss58_format = None;
    // Bound: every pass reads a member, consuming input, until the object closes.
    while let Some(key) = reader.read_required()?.key_or_end()? {
        let value = reader.read_required()?;
        if token::eq(key, b"tokenDecimals")? {
            if decimals.is_some() {
                return Err(ParseError::Malformed);
            }
            let number = property_integer(&mut reader, &value)?;
            decimals = Some(u32::try_from(number).map_err(|_overflow| ParseError::Malformed)?);
        } else if token::eq(key, b"tokenSymbol")? {
            if symbol_escaped.is_some() {
                return Err(ParseError::Malformed);
            }
            symbol_escaped = Some(token::string(&property(&mut reader, &value)?)?);
        } else if token::eq(key, b"ss58Format")? {
            if ss58_format.is_some() {
                return Err(ParseError::Malformed);
            }
            let number = property_integer(&mut reader, &value)?;
            ss58_format = Some(u16::try_from(number).map_err(|_overflow| ParseError::Malformed)?);
        } else {
            reader.skip_value(&value)?;
        }
    }
    end(&mut reader)?;
    Ok(SystemProperties {
        token_symbol_escaped: symbol_escaped.ok_or(ParseError::Malformed)?,
        token_decimals: decimals.ok_or(ParseError::Malformed)?,
        ss58_format,
    })
}

// laws: unverified -- parses arbitrary JSON dispatch info object with Reader
/// The `payment_queryInfo` result.
pub fn decode_payment_query_info_result(input: &[u8]) -> Result<RuntimeDispatch, ParseError> {
    let mut reader = Reader::new(input);
    if reader.read_required()? != Token::BeginObject {
        return Err(ParseError::Malformed);
    }
    let mut weight = None;
    let mut class = None;
    let mut partial_fee = None;
    // Bound: every pass reads a member, consuming input, until the object closes.
    while let Some(key) = reader.read_required()?.key_or_end()? {
        let value = reader.read_required()?;
        if token::eq(key, b"weight")? {
            if weight.is_some() {
                return Err(ParseError::Malformed);
            }
            weight = Some(parse_weight(&mut reader, &value)?);
        } else if token::eq(key, b"class")? {
            if class.is_some() {
                return Err(ParseError::Malformed);
            }
            class = Some(dispatch_class(token::string(&value)?)?);
        } else if token::eq(key, b"partialFee")? {
            if partial_fee.is_some() {
                return Err(ParseError::Malformed);
            }
            partial_fee = Some(token::uint(&value, u128::MAX)?);
        } else {
            reader.skip_value(&value)?;
        }
    }
    end(&mut reader)?;
    let fee = partial_fee.ok_or(ParseError::Malformed)?;
    let required_weight = weight.ok_or(ParseError::Malformed)?;
    Ok(RuntimeDispatch {
        ref_time: required_weight.ref_time,
        proof_size: required_weight.proof_size,
        class: class.ok_or(ParseError::Malformed)?,
        partial_fee: fee.to_le_bytes(),
    })
}

// laws: unverified -- parses arbitrary JSON runtime version object with Reader
/// The `state_getRuntimeVersion` result.
pub fn decode_state_get_runtime_version_result(
    input: &[u8],
) -> Result<RuntimeVersion<'_>, ParseError> {
    let mut reader = Reader::new(input);
    if reader.read_required()? != Token::BeginObject {
        return Err(ParseError::Malformed);
    }
    let mut spec_name_escaped = None;
    let mut impl_name_escaped = None;
    let mut apis_json = None;
    let mut authoring_version = None;
    let mut spec_version = None;
    let mut impl_version = None;
    let mut transaction_version = None;
    let mut system_version: Option<u8> = None;
    let mut state_version: Option<u8> = None;
    let mut api_count: usize = 0;
    // Bound: every pass reads a member, consuming input, until the object closes.
    while let Some(key) = reader.read_required()?.key_or_end()? {
        let value = reader.read_required()?;
        if token::eq(key, b"specName")? {
            read_once(|| token::string(&value), &mut spec_name_escaped)?;
        } else if token::eq(key, b"implName")? {
            read_once(|| token::string(&value), &mut impl_name_escaped)?;
        } else if token::eq(key, b"authoringVersion")? {
            read_once(|| uint_u32(&value), &mut authoring_version)?;
        } else if token::eq(key, b"specVersion")? {
            read_once(|| uint_u32(&value), &mut spec_version)?;
        } else if token::eq(key, b"implVersion")? {
            read_once(|| uint_u32(&value), &mut impl_version)?;
        } else if token::eq(key, b"transactionVersion")? {
            read_once(|| uint_u32(&value), &mut transaction_version)?;
        } else if token::eq(key, b"systemVersion")? {
            read_once(|| uint_u8(&value), &mut system_version)?;
        } else if token::eq(key, b"stateVersion")? {
            read_once(|| uint_u8(&value), &mut state_version)?;
        } else if token::eq(key, b"apis")? {
            if apis_json.is_some() || value != Token::BeginArray {
                return Err(ParseError::Malformed);
            }
            let start = reader.value_start();
            api_count = runtime_apis(&mut reader)?;
            apis_json = Some(reader.span(start));
        } else {
            reader.skip_value(&value)?;
        }
    }
    end(&mut reader)?;
    let system_version = match (system_version, state_version) {
        (Some(system), Some(state)) if system == state => system,
        (Some(system), None) => system,
        (None, Some(state)) => state,
        (Some(_), Some(_)) | (None, None) => return Err(ParseError::Malformed),
    };
    Ok(RuntimeVersion {
        spec_name_escaped: spec_name_escaped.ok_or(ParseError::Malformed)?,
        impl_name_escaped: impl_name_escaped.ok_or(ParseError::Malformed)?,
        apis_json: apis_json.ok_or(ParseError::Malformed)?,
        authoring_version: authoring_version.ok_or(ParseError::Malformed)?,
        spec_version: spec_version.ok_or(ParseError::Malformed)?,
        impl_version: impl_version.ok_or(ParseError::Malformed)?,
        transaction_version: transaction_version.ok_or(ParseError::Malformed)?,
        system_version,
        api_count,
    })
}

/// Rejects the text after the root value.
pub(crate) fn end(reader: &mut Reader<'_>) -> Result<(), ParseError> {
    if reader.read()?.is_some() {
        return Err(ParseError::Malformed);
    }
    Ok(())
}

/// Reads a member into `slot` with `read`, rejecting a second occurrence before reading it.
pub(crate) fn read_once<T, F: FnOnce() -> Result<T, ParseError>>(
    read: F,
    slot: &mut Option<T>,
) -> Result<(), ParseError> {
    if slot.is_some() {
        return Err(ParseError::Malformed);
    }
    *slot = Some(read()?);
    Ok(())
}

/// The `u8` a number token or decimal string holds.
fn uint_u8(value: &Token<'_>) -> Result<u8, ParseError> {
    let parsed = token::uint(value, u128::from(u8::MAX))?;
    u8::try_from(parsed).map_err(|_overflow| ParseError::Malformed)
}

/// The `u32` a number token or decimal string holds.
fn uint_u32(value: &Token<'_>) -> Result<u32, ParseError> {
    let parsed = token::uint(value, u128::from(u32::MAX))?;
    u32::try_from(parsed).map_err(|_overflow| ParseError::Malformed)
}

/// The `u64` a number token or decimal string holds.
fn uint_u64(value: &Token<'_>) -> Result<u64, ParseError> {
    let parsed = token::uint(value, u128::from(u64::MAX))?;
    u64::try_from(parsed).map_err(|_overflow| ParseError::Malformed)
}

/// The value of a property, unwrapped from a one-element array; `first` was just read.
fn property<'input>(
    reader: &mut Reader<'input>,
    first: &Token<'input>,
) -> Result<Token<'input>, ParseError> {
    if *first != Token::BeginArray {
        return Ok(*first);
    }
    let item = reader.read_required()?;
    if reader.read_required()? != Token::EndArray {
        return Err(ParseError::Malformed);
    }
    Ok(item)
}

/// The `u64` JSON integer a property holds.
fn property_integer<'input>(
    reader: &mut Reader<'input>,
    first: &Token<'input>,
) -> Result<u64, ParseError> {
    let raw = token::number(&property(reader, first)?)?;
    reader::parse_u64(raw).ok_or(ParseError::Malformed)
}

/// The dispatch class the raw string `raw` names.
fn dispatch_class(raw: &[u8]) -> Result<DispatchClass, ParseError> {
    if token::eq(raw, b"normal")? {
        return Ok(DispatchClass::Normal);
    }
    if token::eq(raw, b"operational")? {
        return Ok(DispatchClass::Operational);
    }
    if token::eq(raw, b"mandatory")? {
        return Ok(DispatchClass::Mandatory);
    }
    Err(ParseError::Malformed)
}

/// Reads a weight object, whose first token `first` was just read.
fn parse_weight(reader: &mut Reader<'_>, first: &Token<'_>) -> Result<Weight, ParseError> {
    if *first != Token::BeginObject {
        return Err(ParseError::Malformed);
    }
    let mut ref_time = None;
    let mut proof_size = None;
    // Bound: every pass reads a member, consuming input, until the object closes.
    while let Some(key) = reader.read_required()?.key_or_end()? {
        let value = reader.read_required()?;
        if token::eq(key, b"refTime")? {
            read_once(|| uint_u64(&value), &mut ref_time)?;
        } else if token::eq(key, b"proofSize")? {
            read_once(|| uint_u64(&value), &mut proof_size)?;
        } else {
            reader.skip_value(&value)?;
        }
    }
    Ok(Weight {
        ref_time: ref_time.ok_or(ParseError::Malformed)?,
        proof_size: proof_size.ok_or(ParseError::Malformed)?,
    })
}

/// Reads the pairs of an `apis` array, whose `[` was just read, and returns their count.
fn runtime_apis(reader: &mut Reader<'_>) -> Result<usize, ParseError> {
    let mut count: usize = 0;
    // Bound: every pass reads one pair, consuming input, until the array closes.
    loop {
        let item = reader.read_required()?;
        if item == Token::EndArray {
            break;
        }
        if item != Token::BeginArray {
            return Err(ParseError::Malformed);
        }
        let _: [u8; API_ID_BYTES] =
            token::fixed_hex::<API_ID_BYTES>(token::string(&reader.read_required()?)?)?;
        let _: u32 = uint_u32(&reader.read_required()?)?;
        if reader.read_required()? != Token::EndArray {
            return Err(ParseError::Malformed);
        }
        count = count.checked_add(1).ok_or(ParseError::Malformed)?;
    }
    Ok(count)
}

/// The hash one `0x` string of 32 hex bytes holds.
fn required_hash(input: &[u8]) -> Result<[u8; HASH_BYTES], ParseError> {
    let mut reader = Reader::new(input);
    let hash = token::fixed_hex::<HASH_BYTES>(token::string(&reader.read_required()?)?)?;
    end(&mut reader)?;
    Ok(hash)
}

/// [`optional_hex`] of a result that is never `null`.
fn required_hex(input: &[u8], output: &mut [u8]) -> Result<usize, BytesDecodeError> {
    optional_hex(input, output)?.ok_or(BytesDecodeError::MalformedJson(ParseError::Malformed))
}

/// Decodes one `0x` string of whole hex bytes into the front of `output` and returns their count,
/// or `None` for `null`.
fn optional_hex(input: &[u8], output: &mut [u8]) -> Result<Option<usize>, BytesDecodeError> {
    let mut reader = Reader::new(input);
    let raw = match reader.read_required()? {
        Token::Null => {
            end(&mut reader)?;
            return Ok(None);
        }
        Token::String(raw) => raw,
        Token::BeginObject
        | Token::EndObject
        | Token::BeginArray
        | Token::EndArray
        | Token::Key(_)
        | Token::Number(_)
        | Token::Boolean(_) => return Err(BytesDecodeError::MalformedJson(ParseError::Malformed)),
    };
    end(&mut reader)?;
    let decoded_len = token::decode_hex_into(raw, output)?;
    Ok(Some(decoded_len))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILL: u8 = 0xA5;

    #[test]
    fn method_result_decoders_require_exact_json_types() {
        let mut output = [FILL; 4];
        assert_eq!(decode_state_call_result(br#""0x0102""#, &mut output), Ok(2));
        assert_eq!(output, [1, 2, FILL, FILL]);
        assert_eq!(decode_state_get_storage_result(b"null", &mut output), Ok(None));
        assert_eq!(output, [1, 2, FILL, FILL]);
        assert_eq!(
            decode_state_call_result(br#""plain""#, &mut output),
            Err(BytesDecodeError::MalformedJson(ParseError::Malformed))
        );
        assert_eq!(
            decode_state_call_result(br#"{"value":"0x00"}"#, &mut output),
            Err(BytesDecodeError::MalformedJson(ParseError::Malformed))
        );
        assert_eq!(
            decode_state_call_result(b"null", &mut []),
            Err(BytesDecodeError::MalformedJson(ParseError::Malformed))
        );
        assert_eq!(decode_subscription_result(br#""abc""#), Ok(&b"abc"[..]));
        assert_eq!(decode_subscription_result(br#""a\u0062""#), Err(ParseError::Malformed));
        assert_eq!(decode_boolean_result(b"true"), Ok(true));
        assert_eq!(decode_boolean_result(b" false "), Ok(false));
        assert_eq!(decode_boolean_result(b"1"), Err(ParseError::Malformed));
        assert_eq!(decode_boolean_result(b"true true"), Err(ParseError::Malformed));
    }

    #[test]
    fn variable_hex_results_validate_completely_before_exact_emission() {
        let mut decoded = [FILL];
        assert_eq!(decode_state_call_result(br#""\u0030\u0078\u0031\u0061""#, &mut decoded), Ok(1));
        assert_eq!(decoded, [0x1A]);
        let mut output = [FILL; 4];
        for capacity in 0..output.len() {
            assert_eq!(
                decode_state_call_result(
                    br#""0x01025aff""#,
                    output.get_mut(..capacity).unwrap_or(&mut [])
                ),
                Err(BytesDecodeError::OutputTooSmall { required: 4 })
            );
            assert_eq!(output, [FILL; 4]);
        }
        assert_eq!(
            decode_state_call_result(br#""0x01025afg""#, &mut output),
            Err(BytesDecodeError::MalformedJson(ParseError::Malformed))
        );
        assert_eq!(output, [FILL; 4]);
        let mut metadata = [0_u8; 2];
        assert_eq!(decode_metadata_at_version_result(br#""0x6d65""#, &mut metadata), Ok(2));
        assert_eq!(&metadata, b"me");
    }

    #[test]
    fn fixed_hash_result_decoders_preserve_optional_presence() {
        let hash_json = br#""0xabababababababababababababababababababababababababababababababab""#;
        assert_eq!(decode_author_submit_extrinsic_result(hash_json), Ok([0xAB; 32]));
        assert_eq!(decode_chain_get_finalized_head_result(hash_json), Ok([0xAB; 32]));
        assert_eq!(decode_chain_get_block_hash_result(b"null"), Ok(None));
        assert_eq!(decode_chain_get_block_hash_result(hash_json), Ok(Some([0xAB; 32])));
        assert_eq!(decode_chain_get_block_hash_result(b"0"), Err(ParseError::Malformed));
        assert_eq!(decode_author_submit_extrinsic_result(br#""0xab""#), Err(ParseError::Malformed));
    }

    #[test]
    fn account_nonce_result_is_an_exact_json_integer() {
        assert_eq!(decode_system_account_next_index_result(b"42"), Ok(42));
        assert_eq!(decode_system_account_next_index_result(br#""42""#), Err(ParseError::Malformed));
        assert_eq!(decode_system_account_next_index_result(b"42.0"), Err(ParseError::Malformed));
        assert_eq!(decode_system_account_next_index_result(b"18446744073709551615"), Ok(u64::MAX));
        assert_eq!(
            decode_system_account_next_index_result(b"18446744073709551616"),
            Err(ParseError::Malformed)
        );
    }

    #[test]
    fn decimal_integer_fields_need_one_digit_after_json_unescaping() {
        assert_eq!(
            decode_payment_query_info_result(
                br#"{"weight":{"refTime":"","proofSize":7},"class":"normal","partialFee":"1"}"#
            ),
            Err(ParseError::Malformed)
        );
        let payment = decode_payment_query_info_result(
            br#"{"weight":{"refTime":"\u0031","proofSize":7},"class":"normal","partialFee":"1"}"#,
        );
        assert_eq!(payment.map(|dispatch| dispatch.ref_time), Ok(1));
    }

    #[test]
    fn payment_query_info_keeps_every_field() {
        let payment = decode_payment_query_info_result(
            br#"{"weight":{"refTime":"123","proofSize":7},"class":"operational","partialFee":"340282366920938463463374607431768211455"}"#,
        );
        assert_eq!(
            payment,
            Ok(RuntimeDispatch {
                ref_time: 123,
                proof_size: 7,
                class: DispatchClass::Operational,
                partial_fee: [0xFF; 16],
            })
        );
        let rejected: [&[u8]; 5] = [
            br#"{"weight":{"refTime":1,"proofSize":7},"class":"other","partialFee":1}"#,
            br#"{"weight":{"refTime":1,"proofSize":7},"class":"normal","partialFee":"340282366920938463463374607431768211456"}"#,
            br#"{"weight":{"refTime":1,"proofSize":7,"proofSize":7},"class":"normal","partialFee":1}"#,
            br#"{"weight":{"refTime":1},"class":"normal","partialFee":1}"#,
            br#"{"weight":{"refTime":1,"proofSize":7},"partialFee":1}"#,
        ];
        for input in rejected {
            assert_eq!(decode_payment_query_info_result(input), Err(ParseError::Malformed));
        }
    }

    #[test]
    fn runtime_version_counts_apis_and_matches_its_versions() {
        let version = decode_state_get_runtime_version_result(
            br#"{"specName":"node","implName":"impl","authoringVersion":1,"specVersion":424,"implVersion":2,"apis":[["0x0102030405060708",9]],"transactionVersion":3,"systemVersion":4,"stateVersion":4}"#,
        );
        assert_eq!(version.map(|parsed| (parsed.spec_version, parsed.api_count)), Ok((424, 1)));
        assert_eq!(version.map(|parsed| parsed.spec_name_escaped), Ok(&b"node"[..]));
        assert_eq!(version.map(|parsed| parsed.impl_name_escaped), Ok(&b"impl"[..]));
        assert_eq!(
            version.map(|parsed| parsed.apis_json),
            Ok(&br#"[["0x0102030405060708",9]]"#[..])
        );
        let system_version_only = decode_state_get_runtime_version_result(
            br#"{"specName":"node","implName":"impl","authoringVersion":1,"specVersion":424,"implVersion":2,"apis":[],"transactionVersion":3,"systemVersion":4}"#,
        );
        assert_eq!(system_version_only.map(|parsed| parsed.system_version), Ok(4));
        let disagreeing = br#"{"specName":"node","implName":"impl","authoringVersion":1,"specVersion":424,"implVersion":2,"apis":[],"transactionVersion":3,"systemVersion":4,"stateVersion":5}"#;
        assert_eq!(
            decode_state_get_runtime_version_result(disagreeing),
            Err(ParseError::Malformed)
        );
        let short_api = br#"{"specName":"node","implName":"impl","authoringVersion":1,"specVersion":424,"implVersion":2,"apis":[["0x01",9]],"transactionVersion":3,"systemVersion":4}"#;
        assert_eq!(decode_state_get_runtime_version_result(short_api), Err(ParseError::Malformed));
    }

    #[test]
    fn system_properties_unwrap_one_element_arrays() {
        assert_eq!(
            decode_system_properties_result(
                br#"{"tokenSymbol":["TAO"],"tokenDecimals":[9],"ss58Format":42}"#
            ),
            Ok(SystemProperties {
                token_symbol_escaped: b"TAO",
                token_decimals: 9,
                ss58_format: Some(42)
            })
        );
        assert_eq!(
            decode_system_properties_result(br#"{"tokenSymbol":"TAO","tokenDecimals":9}"#),
            Ok(SystemProperties {
                token_symbol_escaped: b"TAO",
                token_decimals: 9,
                ss58_format: None
            })
        );
        let rejected: [&[u8]; 4] = [
            br#"{"tokenSymbol":"TAO","tokenDecimals":9,"ss58Format":65536}"#,
            br#"{"tokenSymbol":["TAO","X"],"tokenDecimals":9}"#,
            br#"{"tokenSymbol":"TAO"}"#,
            br#"{"tokenSymbol":"TAO","tokenDecimals":9,"tokenDecimals":9}"#,
        ];
        for input in rejected {
            assert_eq!(decode_system_properties_result(input), Err(ParseError::Malformed));
        }
    }

    /// Writes `parts` one after another into `buffer` and returns the bytes written.
    fn concat<'buffer>(parts: &[&[u8]], buffer: &'buffer mut [u8]) -> &'buffer [u8] {
        let mut length = 0_usize;
        for part in parts {
            // reason: a part past the buffer's end is cut, and the test that reads it fails.
            for (slot, &byte) in buffer.iter_mut().skip(length).zip(*part) {
                *slot = byte;
            }
            length = length.saturating_add(part.len());
        }
        buffer.get(..length).unwrap_or(&[])
    }

    #[test]
    fn eth_quantity_exact_u256_boundaries_admit_no_truncated_magnitude() {
        let alphabet = b"123456789aBcDeF0";
        for count in 1..=64_usize {
            let mut digits = [0_u8; 64];
            let mut expected = [0_u8; 32];
            for index in 0..count {
                let character = alphabet[index % alphabet.len()];
                digits[index] = character;
                let nibble = hex::digit(character).unwrap_or(0);
                let position = count.saturating_sub(index).saturating_sub(1);
                let shifted = if position % 2 == 1 { nibble.wrapping_mul(16) } else { nibble };
                expected[position / 2] |= shifted;
            }
            let mut buffer = [0_u8; 68];
            let json = concat(&[b"\"0x", &digits[..count], b"\""], &mut buffer);
            assert_eq!(decode_eth_quantity_result(json), Ok(expected));
        }
        assert_eq!(decode_eth_quantity_result(br#""0x1"0"#), Err(ParseError::Malformed));
        assert_eq!(decode_eth_quantity_result(br#""0x0""#), Ok([0; 32]));
        let mut one = [0_u8; 32];
        one[0] = 1;
        assert_eq!(decode_eth_quantity_result(br#""0x1""#), Ok(one));
        let mut plain_buffer = [0_u8; 68];
        let plain = concat(&[b"\"0x", &[b'f'; 64], b"\""], &mut plain_buffer);
        assert_eq!(decode_eth_quantity_result(plain), Ok([0xFF; 32]));
        let escaped_f: &[u8] = br"\u0066";
        let mut parts = [escaped_f; 66];
        parts[0] = b"\"0x";
        parts[65] = b"\"";
        let mut all_escaped_buffer = [0_u8; 400];
        let all_escaped = concat(&parts, &mut all_escaped_buffer);
        assert_eq!(decode_eth_quantity_result(all_escaped), Ok([0xFF; 32]));
        let mut high = [0_u8; 32];
        high[31] = 0x10;
        let mut leading_buffer = [0_u8; 68];
        let leading = concat(&[b"\"0x1", &[b'0'; 63], b"\""], &mut leading_buffer);
        assert_eq!(decode_eth_quantity_result(leading), Ok(high));
        let mut long_buffer = [0_u8; 69];
        let sixty_five = concat(&[b"\"0x1", &[b'0'; 64], b"\""], &mut long_buffer);
        let mut escaped_parts = [escaped_f; 67];
        escaped_parts[0] = b"\"0x";
        escaped_parts[66] = b"\"";
        let mut escaped_buffer = [0_u8; 400];
        let escaped_sixty_five = concat(&escaped_parts, &mut escaped_buffer);
        let rejected: [&[u8]; 5] =
            [br#""0x""#, br#""0x00""#, br#""0xfG""#, sixty_five, escaped_sixty_five];
        for input in rejected {
            assert_eq!(decode_eth_quantity_result(input), Err(ParseError::Malformed));
        }
    }

    #[test]
    fn nesting_reaches_eight_levels_and_not_nine() {
        assert_eq!(
            decode_system_properties_result(
                br#"{"tokenSymbol":"TAO","tokenDecimals":9,"x":[[[[[[[0]]]]]]]}"#
            ),
            Ok(SystemProperties {
                token_symbol_escaped: b"TAO",
                token_decimals: 9,
                ss58_format: None
            })
        );
        assert_eq!(
            decode_system_properties_result(
                br#"{"tokenSymbol":"TAO","tokenDecimals":9,"x":[[[[[[[[0]]]]]]]]}"#
            ),
            Err(ParseError::NestingTooDeep)
        );
    }

    #[test]
    fn runtime_version_rejects_duplicate_system_or_state_version_keys() {
        let base = br#"{"specName":"node-subtensor","implName":"node-subtensor","authoringVersion":1,"specVersion":452,"implVersion":1,"transactionVersion":1,"apis":[]"#;
        let mut buffer = [0_u8; 256];
        let valid_both = concat(&[base, br#","systemVersion":1,"stateVersion":1}"#], &mut buffer);
        assert_eq!(decode_state_get_runtime_version_result(valid_both).unwrap().system_version, 1);

        let disagree = concat(&[base, br#","systemVersion":1,"stateVersion":2}"#], &mut buffer);
        assert_eq!(decode_state_get_runtime_version_result(disagree), Err(ParseError::Malformed));

        let dup_system = concat(&[base, br#","systemVersion":1,"systemVersion":1}"#], &mut buffer);
        assert_eq!(decode_state_get_runtime_version_result(dup_system), Err(ParseError::Malformed));

        let dup_state = concat(&[base, br#","stateVersion":1,"stateVersion":1}"#], &mut buffer);
        assert_eq!(decode_state_get_runtime_version_result(dup_state), Err(ParseError::Malformed));
    }
}
