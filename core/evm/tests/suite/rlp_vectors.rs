//! Every row of `vectors::evm::RLP`.

use bittensor_evm::rlp::{self, Item};

use crate::support;

/// The number of items in the payload of a list.
fn item_count(mut payload: &[u8]) -> u128 {
    let mut count = 0_u128;
    while !payload.is_empty() {
        let (_, rest) = rlp::decode_item(payload).unwrap();
        payload = rest;
        count = count.checked_add(1).unwrap();
    }
    count
}

#[test]
fn rlp_rows_encode_and_decode_their_input() {
    assert_eq!(vectors::evm::RLP.rows().count(), 7);
    for row in vectors::evm::RLP.rows() {
        let input = support::bytes(&row, "input");
        let encoded = support::bytes(&row, "encoded");
        match row.get("kind").unwrap().as_str() {
            "bytes" => {
                let mut expected: Vec<u8> = Vec::new();
                expected.extend_from_slice(rlp::bytes_prefix(&input).as_bytes());
                expected.extend_from_slice(&input);
                assert_eq!(expected, encoded);
                assert_eq!(rlp::encoded_bytes_len(&input), Ok(encoded.len()));
                assert_eq!(rlp::decode(&encoded), Ok(Item::Bytes(&input)));
                assert_eq!(support::unsigned(&row, "item_count"), 0);
            }
            "list" => {
                let mut expected: Vec<u8> = Vec::new();
                expected.extend_from_slice(rlp::list_prefix(input.len()).as_bytes());
                expected.extend_from_slice(&input);
                assert_eq!(expected, encoded);
                assert_eq!(rlp::encoded_list_len(input.len()), Ok(encoded.len()));
                assert_eq!(rlp::decode(&encoded), Ok(Item::List(&input)));
                assert_eq!(item_count(&input), support::unsigned(&row, "item_count"));
            }
            kind => panic!("unknown RLP kind {kind}"),
        }
    }
}
