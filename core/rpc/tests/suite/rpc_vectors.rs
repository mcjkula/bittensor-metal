//! The request and response table of `rpc_vectors.zon`, captured from FINNEY.

use rpc::request::{self, StateCall};
use rpc::response::{self, Response, results};
use vectors::table::Row;

use crate::hex;

/// The text of the cell `field` of `row`.
fn cell(row: &Row, field: &str) -> &'static str {
    row.get(field).expect("the table has the field").as_str()
}

/// The result JSON of the response `input` to the request `id`.
fn result_json(input: &[u8], id: u64) -> &[u8] {
    match response::parse(input, id) {
        Ok(Response::Result(json)) => json,
        other => panic!("expected a result, got {other:?}"),
    }
}

#[test]
fn typed_requests_match_frozen_finney_rows() {
    for row in vectors::rpc::CALL.rows() {
        let id = u64::try_from(row.get("request_id").expect("id").parse_unsigned().expect("id"))
            .expect("u64 id");
        let param = hex::bytes(cell(&row, "hex_param"));
        let text = cell(&row, "text_param").as_bytes();
        let (api_name, method_name) = match text.iter().position(|&byte| byte == b'_') {
            Some(separator) => (&text[..separator], &text[separator + 1..]),
            None => (&text[..0], text),
        };
        let call = StateCall { api_name, method_name, encoded_params: &param, at: None };
        let built = match cell(&row, "method") {
            "state_call" => request::state_call(&call, id),
            "state_getStorage" => request::state_get_storage(&param, None, id),
            "state_getRuntimeVersion" => request::state_get_runtime_version(None, id),
            "author_submitExtrinsic" => request::author_submit_extrinsic(&param, id),
            other => panic!("unmapped method {other}"),
        };
        let expected = cell(&row, "request").as_bytes();
        let plan = built.measure().expect("a valid request");
        assert_eq!(plan.len(), expected.len(), "{}", cell(&row, "id"));
        let mut output = vec![0_u8; expected.len()];
        assert_eq!(plan.write(&mut output), Some(expected.len()));
        assert_eq!(output, expected);
    }
}

#[test]
fn responses_yield_frozen_bytes() {
    for row in vectors::rpc::CALL.rows() {
        let id = u64::try_from(row.get("request_id").expect("id").parse_unsigned().expect("id"))
            .expect("u64 id");
        let json = result_json(cell(&row, "response").as_bytes(), id);
        let result = cell(&row, "result");
        let Some(digits) = result.strip_prefix("0x") else {
            assert_eq!(json, result.as_bytes());
            let version =
                results::decode_state_get_runtime_version_result(json).expect("a version");
            assert_eq!(version.spec_name_escaped, b"node-subtensor");
            continue;
        };
        let expected = hex::bytes(digits);
        let mut output = vec![0_u8; expected.len()];
        match cell(&row, "method") {
            "state_call" => assert_eq!(
                results::decode_state_call_result(json, Some(&mut output)),
                Ok(expected.len())
            ),
            "state_getStorage" => assert_eq!(
                results::decode_state_get_storage_result(json, Some(&mut output)),
                Ok(Some(expected.len()))
            ),
            "author_submitExtrinsic" => {
                let hash = results::decode_author_submit_extrinsic_result(json).expect("a hash");
                output = Vec::from(hash);
            }
            other => panic!("unmapped method {other}"),
        }
        assert_eq!(output, expected, "{}", cell(&row, "id"));
    }
}

#[test]
fn producer_hashes_decode_as_block_hash_results() {
    for row in vectors::rpc::PRODUCER.rows() {
        assert!(cell(&row, "endpoint").starts_with("https://"));
        for field in ["capture_finalized_head_after_reads", "author_extrinsic_block"] {
            let text = cell(&row, field);
            let quoted = format!("\"{text}\"");
            let expected: [u8; 32] = hex::array(text.strip_prefix("0x").expect("0x"));
            assert_eq!(
                results::decode_chain_get_block_hash_result(quoted.as_bytes()),
                Ok(Some(expected))
            );
            assert_eq!(
                results::decode_chain_get_finalized_head_result(quoted.as_bytes()),
                Ok(expected)
            );
        }
    }
}
