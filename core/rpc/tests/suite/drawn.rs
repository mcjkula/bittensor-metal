//! Drawn inputs: hex round trips, request ids through the envelope, and quantities.

use core::fmt::Write as _;
use core::iter;

use rpc::json::hex;
use rpc::request;
use rpc::response::{self, Response, results};
use testing::SplitMix64;

const DRAWS: usize = 2_000;

/// `count` drawn bytes.
fn drawn_bytes(random: &mut SplitMix64, count: usize) -> Vec<u8> {
    iter::repeat_with(|| random.draw().to_le_bytes()[0]).take(count).collect()
}

#[test]
fn hex_round_trips_drawn_bytes() {
    let mut random = SplitMix64::new(0x7270_635F_6865_7801);
    for _ in 0..DRAWS {
        let length = usize::try_from(random.draw() % 70).expect("small");
        let bytes = drawn_bytes(&mut random, length);
        let mut text = vec![0_u8; hex::encoded_len(length).expect("small")];
        assert_eq!(hex::encode(&bytes, &mut text), Ok(text.len()));
        let mut decoded = vec![0_u8; length];
        assert_eq!(hex::decode(&text, &mut decoded), Ok(length));
        assert_eq!(decoded, bytes);
        let json = format!("\"0x{}\"", String::from_utf8(text).expect("ASCII"));
        let mut result = vec![0_u8; length];
        assert_eq!(
            results::decode_state_call_result(json.as_bytes(), Some(&mut result)),
            Ok(length)
        );
        assert_eq!(result, bytes);
    }
}

#[test]
fn drawn_request_ids_match_only_their_response() {
    let mut random = SplitMix64::new(0x7270_635F_6964_7302);
    for _ in 0..DRAWS {
        let id = random.draw();
        let plan_request = request::chain_get_finalized_head(id);
        let plan = plan_request.measure().expect("a valid request");
        let mut output = vec![0_u8; plan.len()];
        assert_eq!(plan.write(&mut output), Some(output.len()));
        let text = String::from_utf8(output).expect("JSON is UTF-8");
        assert!(text.contains(&format!("\"id\":{id},")));
        let response_text = format!(r#"{{"jsonrpc":"2.0","id":{id},"result":null}}"#);
        assert_eq!(response::parse(response_text.as_bytes(), id), Ok(Response::Result(b"null")));
        assert_eq!(
            response::parse(response_text.as_bytes(), id.wrapping_add(1)),
            Err(response::ResponseError::IdMismatch)
        );
    }
}

#[test]
fn drawn_quantities_decode_little_endian() {
    let mut random = SplitMix64::new(0x7270_635F_7175_6103);
    for _ in 0..DRAWS {
        let mut value = [0_u8; 32];
        for chunk in value.as_chunks_mut::<8>().0 {
            *chunk = random.draw().to_le_bytes();
        }
        let top = usize::try_from(random.draw() % 33).expect("small");
        for byte in value.iter_mut().skip(top) {
            *byte = 0;
        }
        let mut digits = String::new();
        for byte in value.iter().rev() {
            write!(digits, "{byte:02x}").expect("a String takes every write");
        }
        let trimmed = digits.trim_start_matches('0');
        let json = format!("\"0x{}\"", if trimmed.is_empty() { "0" } else { trimmed });
        assert_eq!(results::decode_eth_quantity_result(json.as_bytes()), Ok(value), "{json}");
    }
}
