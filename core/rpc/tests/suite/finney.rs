//! FINNEY RPC frames and btauth payload known-answer tests through the crate.

use core::error::Error;

use bittensor_crypto::{ed25519, sr25519, ss58};
use bittensor_rpc::btauth::{self, Headers, Payload, SignatureScheme};
use bittensor_rpc::json;
use bittensor_rpc::request::{self, KeysPaged, RequestError};
use bittensor_rpc::response::{self, Response, results, sequences};

use crate::hex;

const SYSTEM_NUMBER_KEY: &str = "26aa394eea5630e07c48ae0c9558cef702a5c1b19ab7a04f536c519aca4983ac";
const GENESIS_HASH: &str = "2f0555cc76fc2840a25a6ea3b9637146806f1f44b090c175ffde2a7e5ab36c03";
const FINALIZED_BLOCK_NUMBER: u64 = 8_642_059;
const FINALIZED_HASH: &str = "fa97d04459f8672e51431c5511cf7a6c7bdef37de0f2157142bdff7d78d6182d";
const SIGNED_EXTRINSIC: &str = "1503051a008d6d830004e09ecf0100000000807a60a11ab111285777df9657149ae4abc46a8b7f1e97c078889e08e69a7fb8ecc081a6b2de46036e145414b13a8eedd7d6fc612515edcc87cab584617fe5d5b92bc60550b0563491e29a03d86004aed33401923fc2af16b838de1ba9d3934555a73acbe3aff5a4d4304a1b45787358d6127901014a0ef65a0d3851f8419bf2c11f61ee264ff9e15105423714f8f7fedea32b771d4a6c5c4b405b13449e5fbfd50b7e7e49870b9084028116d3f31a8a492e266882";
const SENDER: &[u8] = b"5FA9nQDVg267DEd8m1ZypXLBnvN7SFxYwV7ndqSYGiN9TTpu";
const RECEIVER: &[u8] = b"5FHneW46xGXgs5mUiveU4sbTyGBzmstUspZC92UhjJM694ty";

/// The text `request` writes.
fn written(request: &request::Request<'_>) -> String {
    let plan = request.measure().expect("a valid request");
    let mut output = vec![0_u8; plan.len()];
    assert_eq!(plan.write(&mut output), Some(output.len()));
    String::from_utf8(output).expect("JSON is UTF-8")
}

/// The result JSON of the response `input` to the request `id`.
fn result_json(input: &[u8], id: u64) -> &[u8] {
    match response::parse(input, id) {
        Ok(Response::Result(json)) => json,
        other => panic!("expected a result, got {other:?}"),
    }
}

#[test]
fn block_hashes_finalized_head_and_metadata_framing() {
    assert_eq!(
        written(&request::chain_get_block_hash(Some(0), 22)),
        r#"{"jsonrpc":"2.0","id":22,"method":"chain_getBlockHash","params":[0]}"#
    );
    let genesis_response = format!(r#"{{"jsonrpc":"2.0","id":22,"result":"0x{GENESIS_HASH}"}}"#);
    assert_eq!(
        results::decode_chain_get_block_hash_result(result_json(genesis_response.as_bytes(), 22)),
        Ok(Some(hex::array(GENESIS_HASH)))
    );
    assert_eq!(
        written(&request::chain_get_block_hash(Some(FINALIZED_BLOCK_NUMBER), 24)),
        r#"{"jsonrpc":"2.0","id":24,"method":"chain_getBlockHash","params":[8642059]}"#
    );
    assert_eq!(
        written(&request::chain_get_finalized_head(20)),
        r#"{"jsonrpc":"2.0","id":20,"method":"chain_getFinalizedHead","params":[]}"#
    );
    let head_response = format!(r#"{{"jsonrpc":"2.0","id":20,"result":"0x{FINALIZED_HASH}"}}"#);
    assert_eq!(
        results::decode_chain_get_finalized_head_result(result_json(head_response.as_bytes(), 20)),
        Ok(hex::array(FINALIZED_HASH))
    );
}

#[test]
fn structured_finney_methods_write_exact_request_frames() {
    let genesis: [u8; 32] = hex::array(GENESIS_HASH);
    let at: [u8; 32] = hex::array(FINALIZED_HASH);
    let key = hex::bytes(SYSTEM_NUMBER_KEY);
    let extrinsic = hex::bytes(SIGNED_EXTRINSIC);
    let keys: &[&[u8]] = &[&key];
    assert_eq!(
        written(&request::chain_get_header(Some(&genesis), 23)),
        format!(
            r#"{{"jsonrpc":"2.0","id":23,"method":"chain_getHeader","params":["0x{GENESIS_HASH}"]}}"#
        )
    );
    assert_eq!(
        written(&request::chain_get_block(Some(&genesis), 26)),
        format!(
            r#"{{"jsonrpc":"2.0","id":26,"method":"chain_getBlock","params":["0x{GENESIS_HASH}"]}}"#
        )
    );
    let paged = KeysPaged { prefix: &key, count: 1, start_key: None, at: Some(&at) };
    assert_eq!(
        written(&request::state_get_keys_paged(&paged, 28)),
        format!(
            r#"{{"jsonrpc":"2.0","id":28,"method":"state_getKeysPaged","params":["0x{SYSTEM_NUMBER_KEY}",1,null,"0x{FINALIZED_HASH}"]}}"#
        )
    );
    assert_eq!(
        written(&request::state_query_storage_at(&keys, Some(&at), 29)),
        format!(
            r#"{{"jsonrpc":"2.0","id":29,"method":"state_queryStorageAt","params":[["0x{SYSTEM_NUMBER_KEY}"],"0x{FINALIZED_HASH}"]}}"#
        )
    );
    assert_eq!(
        written(&request::state_get_read_proof(&keys, Some(&at), 31)),
        format!(
            r#"{{"jsonrpc":"2.0","id":31,"method":"state_getReadProof","params":[["0x{SYSTEM_NUMBER_KEY}"],"0x{FINALIZED_HASH}"]}}"#
        )
    );
    assert_eq!(
        written(&request::metadata_at_version(16, None, 32)),
        r#"{"jsonrpc":"2.0","id":32,"method":"state_call","params":["Metadata_metadata_at_version","0x10000000",null]}"#
    );
    assert_eq!(
        written(&request::payment_query_info(&extrinsic, Some(&at), 30)),
        format!(
            r#"{{"jsonrpc":"2.0","id":30,"method":"payment_queryInfo","params":["0x{SIGNED_EXTRINSIC}","0x{FINALIZED_HASH}"]}}"#
        )
    );
}

#[test]
fn system_account_next_index_request_and_result() {
    assert_eq!(
        written(&request::system_account_next_index(
            b"5GrwvaEF5zXb26Fz9rcQpDWS57CtERHpNehXCPcNoHGKutQY",
            21
        )),
        r#"{"jsonrpc":"2.0","id":21,"method":"system_accountNextIndex","params":["5GrwvaEF5zXb26Fz9rcQpDWS57CtERHpNehXCPcNoHGKutQY"]}"#
    );
    assert!(matches!(
        request::system_account_next_index(b"5GrwvaEF", 21).measure(),
        Err(RequestError::InvalidAddress(_))
    ));
    assert_eq!(results::decode_system_account_next_index_result(b"42"), Ok(42));
}

#[test]
fn result_decoders_preserve_canonical_response_bytes() {
    let storage_json = result_json(br#"{"jsonrpc":"2.0","id":33,"result":"0x986d8300"}"#, 33);
    let mut storage = [0_u8; 4];
    assert_eq!(results::decode_state_get_storage_result(storage_json, &mut storage), Ok(Some(4)));
    assert_eq!(storage, [0x98, 0x6D, 0x83, 0x00]);
}

#[test]
fn btauth_payload_and_headers_match_the_frozen_frames() {
    let payload = Payload {
        scheme: SignatureScheme::Ed25519,
        method: b"post",
        target: b"/generate?stream=false",
        body: br#"{"prompt": "hello"}"#,
        nonce_ns: 1_752_076_800_000_000_000,
        sender: SENDER,
        receiver: Some(RECEIVER),
    };
    let plan = payload.measure().expect("a valid payload");
    let mut output = vec![0_u8; plan.len()];
    assert_eq!(plan.write(&mut output), Some(output.len()));
    let expected_head: &[u8] = b"btauth/1\ned25519\nPOST\n/generate?stream=false\n341c57448e531310fbbe83f44cea2a5e838bd9e8a6b82b269f01d0dbbc23c3cc\n1752076800000000000\n";
    let mut expected = Vec::from(expected_head);
    expected.extend_from_slice(SENDER);
    expected.push(b'\n');
    expected.extend_from_slice(RECEIVER);
    assert_eq!(output, expected);

    let signature = [0x5A_u8; 64];
    let headers = Headers {
        scheme: SignatureScheme::Sr25519,
        nonce_ns: 7,
        sender: SENDER,
        receiver: None,
        signature: &signature,
    };
    let headers_plan = headers.measure().expect("valid headers");
    let mut headers_output = vec![0_u8; headers_plan.len()];
    assert_eq!(headers_plan.write(&mut headers_output), Some(headers_output.len()));
    assert!(headers_output.ends_with(&b"5a".repeat(64)));
}

#[test]
fn btauth_short_output_reports_its_extent_atomically() {
    let payload = Payload {
        scheme: SignatureScheme::Sr25519,
        method: b"post",
        target: b"/",
        body: b"",
        nonce_ns: 0,
        sender: SENDER,
        receiver: None,
    };
    let plan = payload.measure().expect("a valid payload");
    let mut short = [0xA5_u8; 10];
    assert!(plan.len() > short.len());
    assert_eq!(plan.write(&mut short), None);
    assert_eq!(short, [0xA5; 10]);

    let signature = [0x5A_u8; 64];
    let headers = Headers {
        scheme: SignatureScheme::Sr25519,
        nonce_ns: 0,
        sender: SENDER,
        receiver: None,
        signature: &signature,
    };
    let headers_plan = headers.measure().expect("valid headers");
    assert!(headers_plan.len() > short.len());
    assert_eq!(headers_plan.write(&mut short), None);
    assert_eq!(short, [0xA5; 10]);
}

/// Checks `Display` formatting rules for `error` and verifies it carries no inner source.
fn assert_leaf_error(error: &dyn Error) {
    let text = format!("{error}");
    assert_ne!(text, "");
    assert!(!text.ends_with('.'), "trailing period in `{text}`");
    assert!(error.source().is_none(), "unexpected source for `{text}`");
}

/// Checks `Display` formatting rules for `error` and verifies it exposes an inner source.
fn assert_wrapping_error(error: &dyn Error) {
    let text = format!("{error}");
    assert_ne!(text, "");
    assert!(!text.ends_with('.'), "trailing period in `{text}`");
    assert!(error.source().is_some(), "missing source for `{text}`");
}

#[test]
fn public_error_enums_implement_display_source_and_from() {
    let ss58_err = ss58::DecodeError::InvalidAddress;
    let ed_err = ed25519::VerifyError::NonCanonical;
    let sr_err = sr25519::VerifyError::MissingMarker;
    let parse_err = json::reader::ParseError::Malformed;
    let scheme_err = btauth::SchemeError::UnsupportedPostQuantum;
    let encode_err = btauth::EncodeError::from(ss58_err);
    let extent = sequences::ByteSequenceExtent { count: 1, byte_count: 2 };
    let storage_extent =
        sequences::StorageChangeExtent { block_count: 1, change_count: 1, byte_count: 2 };

    assert_leaf_error(&json::hex::EncodeError::OutputTooSmall);
    assert_leaf_error(&json::hex::DecodeError::Malformed);
    assert_leaf_error(&parse_err);
    assert_leaf_error(&json::reader::UnescapeError::Malformed);
    assert_wrapping_error(&RequestError::from(ss58_err));
    assert_leaf_error(&RequestError::OutputTooSmall { required: 4 });
    assert_wrapping_error(&encode_err);
    assert_leaf_error(&btauth::EncodeError::OutputTooSmall { required: 8 });
    assert_leaf_error(&scheme_err);
    assert_wrapping_error(&btauth::DecodeError::from(ss58_err));
    assert_wrapping_error(&btauth::DecodeError::from(scheme_err));
    assert_leaf_error(&btauth::DecodeError::OutputTooSmall);
    assert_leaf_error(&btauth::EnvelopeError::InvalidGeneration);
    assert_wrapping_error(&btauth::VerifyError::from(ed_err));
    assert_wrapping_error(&btauth::VerifyError::from(encode_err));
    assert_wrapping_error(&btauth::VerifyError::from(sr_err));
    assert_leaf_error(&btauth::VerifyError::SignatureMismatch);
    assert_wrapping_error(&response::ResponseError::from(parse_err));
    assert_leaf_error(&response::ResponseError::IdMismatch);
    assert_wrapping_error(&results::BytesDecodeError::from(parse_err));
    assert_leaf_error(&results::BytesDecodeError::OutputTooSmall { required: 4 });
    assert_wrapping_error(&sequences::SequenceDecodeError::from(parse_err));
    assert_leaf_error(&sequences::SequenceDecodeError::OutputTooSmall { required: extent });
    assert_wrapping_error(&sequences::BlockDecodeError::from(parse_err));
    assert_leaf_error(&sequences::BlockDecodeError::OutputTooSmall {
        digest: extent,
        extrinsics: extent,
    });
    assert_wrapping_error(&sequences::StorageChangeDecodeError::from(parse_err));
    assert_leaf_error(&sequences::StorageChangeDecodeError::OutputTooSmall {
        required: storage_extent,
    });
}
