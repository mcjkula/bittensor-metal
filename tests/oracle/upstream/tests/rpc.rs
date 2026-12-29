//! The JSON-RPC response envelope against serde_json on drawn JSON: a drawn result or error
//! within the nesting limit parses to what serde_json reads from the same text, one past it is
//! rejected, and a mutated text the envelope accepts is JSON serde_json accepts too.

use bittensor_rpc::json::reader::{MAX_JSON_DEPTH, ParseError};
use bittensor_rpc::response::{self, Response, ResponseError};
use serde_json::{Map, Value};
use testing::SplitMix64;

const SEED: u64 = 0x2BC0_0000_0009_0003;
const DRAWS: usize = 20_000;

fn below(random: &mut SplitMix64, bound: u64) -> u64 {
    random.draw() % bound
}

fn text(random: &mut SplitMix64) -> String {
    let pieces = ["a", "TAO", "\"", "\\", "\n", "\u{e9}", "\u{1F600}", "\u{0}", "/", " ", "\u{7f}"];
    (0..below(random, 4)).map(|_| pieces[below(random, pieces.len() as u64) as usize]).collect()
}

fn number(random: &mut SplitMix64) -> Value {
    match below(random, 4) {
        0 => Value::from(random.draw()),
        1 => Value::from(random.draw() as i64),
        2 => Value::from(f64::from(random.draw() as u32) / 8.0),
        _ => Value::from(below(random, 100)),
    }
}

/// A value nested at most `depth` arrays or objects deep.
fn value(random: &mut SplitMix64, depth: usize) -> Value {
    let kinds = if depth == 0 { 5 } else { 7 };
    match below(random, kinds) {
        0 => Value::Null,
        1 => Value::Bool(random.draw() & 1 == 1),
        2 => number(random),
        3 | 4 => Value::String(text(random)),
        5 => Value::Array((0..below(random, 4)).map(|_| value(random, depth - 1)).collect()),
        _ => {
            let mut object = Map::new();
            for index in 0..below(random, 4) {
                object.insert(format!("{}{index}", text(random)), value(random, depth - 1));
            }
            Value::Object(object)
        }
    }
}

/// How many arrays and objects deep `value` nests.
fn depth(value: &Value) -> usize {
    match value {
        Value::Array(items) => 1 + items.iter().map(depth).max().unwrap_or(0),
        Value::Object(members) => 1 + members.values().map(depth).max().unwrap_or(0),
        _ => 0,
    }
}

/// A value exactly `depth` arrays deep.
fn nested(depth: usize) -> Value {
    (0..depth).fold(Value::Null, |inner, _| Value::Array(vec![inner]))
}

/// The envelope of `id` with the member `name` holding `body`, members in a drawn order.
fn envelope(random: &mut SplitMix64, id: u64, name: &str, body: &Value) -> String {
    let mut members = [
        "\"jsonrpc\":\"2.0\"".to_string(),
        format!("\"id\":{id}"),
        format!("\"{name}\":{}", serde_json::to_string(body).expect("serializable")),
    ];
    let rotation = below(random, 3) as usize;
    members.rotate_left(rotation);
    let space = if random.draw() & 1 == 1 { " " } else { "" };
    format!("{{{space}{}{space}}}", members.join(&format!(",{space}")))
}

fn mutate(random: &mut SplitMix64, text: &str) -> Vec<u8> {
    let mut bytes = text.as_bytes().to_vec();
    let at = below(random, bytes.len() as u64 + 1) as usize;
    match below(random, 4) {
        0 => bytes.truncate(at),
        1 if at < bytes.len() => bytes[at] = b"{}[]\",:0\\ -.e"[below(random, 13) as usize],
        2 => bytes.insert(at, random.draw() as u8),
        _ => bytes.insert(at, b" \t\n\r"[below(random, 4) as usize]),
    }
    bytes
}

#[test]
fn drawn_results_parse_as_serde_json_reads_them() {
    let mut random = SplitMix64::new(SEED);
    let mut checked = 0_usize;
    for _ in 0..DRAWS {
        let result = value(&mut random, MAX_JSON_DEPTH);
        let id = random.draw() >> below(&mut random, 64);
        let text = envelope(&mut random, id, "result", &result);
        let parsed = response::parse(text.as_bytes(), id);
        let read: Value = serde_json::from_str(&text).expect("serde_json reads a drawn envelope");
        if depth(&result) < MAX_JSON_DEPTH {
            let Ok(Response::Result(raw)) = parsed else { panic!("{text}: {parsed:?}") };
            let raw: Value = serde_json::from_slice(raw).expect("the result is JSON");
            assert_eq!(raw, read["result"], "{text}");
            checked += 1;
        } else {
            assert_eq!(parsed, Err(ResponseError::MalformedJson(ParseError::NestingTooDeep)), "{text}");
        }
    }
    println!("upstream: {checked} drawn results agree with serde_json");
}

#[test]
fn nesting_limit_rejects_one_past_it() {
    for result_depth in 0..=MAX_JSON_DEPTH + 1 {
        let text = format!("{{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}}", nested(result_depth));
        let parsed = response::parse(text.as_bytes(), 1);
        serde_json::from_str::<Value>(&text).expect("serde_json nests further");
        if result_depth < MAX_JSON_DEPTH {
            assert!(matches!(parsed, Ok(Response::Result(_))), "{text}");
        } else {
            assert_eq!(parsed, Err(ResponseError::MalformedJson(ParseError::NestingTooDeep)), "{text}");
        }
    }
}

#[test]
fn drawn_errors_parse_as_serde_json_reads_them() {
    let mut random = SplitMix64::new(SEED ^ 1);
    for _ in 0..DRAWS {
        let code = random.draw() as i64 >> below(&mut random, 64);
        let message = text(&mut random);
        let body = serde_json::json!({ "code": code, "message": message });
        let text = envelope(&mut random, 9, "error", &body);
        let Ok(Response::Error(error)) = response::parse(text.as_bytes(), 9) else { panic!("{text}") };
        assert_eq!(error.code, code, "{text}");
        let quoted = [b"\"".as_slice(), error.message, b"\""].concat();
        let read: String = serde_json::from_slice(&quoted).expect("the message is a JSON string body");
        assert_eq!(read, message, "{text}");
    }
}

#[test]
fn mutated_envelopes_accepted_are_json() {
    let mut random = SplitMix64::new(SEED ^ 2);
    let mut accepted = 0_usize;
    for _ in 0..DRAWS {
        let result = value(&mut random, 3);
        let text = envelope(&mut random, 4, "result", &result);
        let mutated = mutate(&mut random, &text);
        if let Ok(Response::Result(raw)) = response::parse(&mutated, 4) {
            let whole = serde_json::from_slice::<Value>(&mutated);
            assert!(whole.is_ok(), "{}: {whole:?}", mutated.escape_ascii());
            let raw = serde_json::from_slice::<Value>(raw).expect("the result is JSON");
            assert_eq!(raw, whole.expect("checked")["result"], "{}", mutated.escape_ascii());
            accepted += 1;
        }
    }
    println!("upstream: {accepted} mutated envelopes accepted, each JSON to serde_json");
}
