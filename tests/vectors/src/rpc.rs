//! JSON-RPC request and response vectors of `rpc_vectors.zon`.

use crate::table::Table;

/// JSON-RPC requests and the responses FINNEY returned.
pub static CALL: Table = Table::from_text(include_str!("../rpc_vectors.rpc_kat.tsv"));

/// JSON texts that the reader rejects, with the error.
pub static JSON_MALFORMED: Table =
    Table::from_text(include_str!("../rpc_vectors.json_malformed_kat.tsv"));

/// JSON numbers and their `i64` values.
pub static JSON_NUMBER: Table =
    Table::from_text(include_str!("../rpc_vectors.json_number_kat.tsv"));

/// JSON texts and the kinds of their tokens.
pub static JSON_TOKEN: Table = Table::from_text(include_str!("../rpc_vectors.json_token_kat.tsv"));

/// JSON string escapes and their UTF-8 bytes.
pub static JSON_UNESCAPE: Table =
    Table::from_text(include_str!("../rpc_vectors.json_unescape_kat.tsv"));

/// Endpoint and blocks of the JSON-RPC capture.
pub static PRODUCER: Table = Table::from_text(include_str!("../rpc_vectors.producer.tsv"));
