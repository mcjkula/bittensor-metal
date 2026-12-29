//! The JSON tables of `rpc_vectors.zon`: rejected texts, numbers, token kinds and escapes.

use bittensor_rpc::json::reader::{self, DecodedString, ParseError, Reader, Token};
use vectors::table::Row;

use crate::hex;

/// The text of the cell `field` of `row`.
fn cell(row: &Row, field: &str) -> &'static str {
    row.get(field).expect("the table has the field").as_str()
}

/// Reads every token of `input` and rejects text after the root value.
fn read_all(input: &[u8]) -> Result<Vec<Token<'_>>, ParseError> {
    let mut reader = Reader::new(input);
    let mut tokens = Vec::new();
    while let Some(token) = reader.read()? {
        tokens.push(token);
    }
    if tokens.is_empty() {
        return Err(ParseError::Malformed);
    }
    Ok(tokens)
}

/// The table name of the kind of `token`.
const fn kind(token: &Token<'_>) -> &'static str {
    match *token {
        Token::BeginObject => "begin_object",
        Token::EndObject => "end_object",
        Token::BeginArray => "begin_array",
        Token::EndArray => "end_array",
        Token::Key(_) => "key",
        Token::String(_) => "string",
        Token::Number(_) => "number",
        Token::Boolean(_) => "boolean",
        Token::Null => "null_value",
    }
}

#[test]
fn malformed_texts_fail_with_their_error() {
    for row in vectors::rpc::JSON_MALFORMED.rows() {
        let expected = match cell(&row, "expected_error") {
            "Malformed" => ParseError::Malformed,
            "NestingTooDeep" => ParseError::NestingTooDeep,
            other => panic!("unknown error {other}"),
        };
        assert_eq!(read_all(cell(&row, "input").as_bytes()), Err(expected), "{}", cell(&row, "id"));
    }
}

#[test]
fn numbers_parse_to_their_values() {
    for row in vectors::rpc::JSON_NUMBER.rows() {
        let input = cell(&row, "input");
        let value = row.get("value").expect("value").parse_signed().expect("integer");
        let tokens = read_all(input.as_bytes()).expect("a number");
        assert_eq!(tokens, [Token::Number(input.as_bytes())]);
        assert_eq!(reader::parse_i64(input.as_bytes()).map(i128::from), Some(value));
        assert_eq!(
            reader::parse_u64(input.as_bytes()).map(i128::from),
            u64::try_from(value).ok().map(i128::from)
        );
    }
}

#[test]
fn texts_read_as_their_token_kinds() {
    for row in vectors::rpc::JSON_TOKEN.rows() {
        let tokens = read_all(cell(&row, "input").as_bytes()).expect("valid JSON");
        let kinds: Vec<&str> = tokens.iter().map(kind).collect();
        let expected: Vec<&str> = cell(&row, "tokens").split(',').collect();
        assert_eq!(kinds, expected, "{}", cell(&row, "id"));
    }
}

#[test]
fn escapes_decode_to_their_utf8_bytes() {
    for row in vectors::rpc::JSON_UNESCAPE.rows() {
        let raw = cell(&row, "raw").as_bytes();
        let expected = hex::bytes(cell(&row, "utf8"));
        let mut decoded = DecodedString::new(raw);
        let mut bytes = Vec::new();
        while let Some(byte) = decoded.next_byte().expect("a valid escape") {
            bytes.push(byte);
        }
        assert_eq!(bytes, expected, "{}", cell(&row, "id"));
        assert_eq!(reader::string_eq(raw, &expected), Ok(true));
    }
}
