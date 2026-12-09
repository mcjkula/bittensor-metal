//! JSON-RPC responses and results over any input: totality of every response and result
//! decoder.

#![no_main]

use rpc::response::results::*;
use rpc::response::sequences::*;
use rpc::response::{decode_error, parse, parse_notification};

/// Bytes of each output.
const OUTPUT_BYTES: usize = 16 * 1024;

/// Slots of each length output.
const LENGTHS: usize = 256;

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let mut output = vec![0_u8; OUTPUT_BYTES];
    let mut secondary = vec![0_u8; OUTPUT_BYTES];
    let mut lengths = [0_usize; LENGTHS];
    let mut secondary_lengths = [0_usize; LENGTHS];
    let mut blocks = [[0_u8; 32]; 64];
    let mut changes =
        [StorageChange { block_index: 0, key_size: 0, value_size: 0, value_present: false }; LENGTHS];
    let _: Result<_, _> = parse(input, 0);
    let _: Result<_, _> = parse_notification(input);
    let _: Result<_, _> = decode_error(input);
    let _: Result<_, _> = decode_subscription_result(input);
    let _: Result<_, _> = decode_boolean_result(input);
    let _: Result<_, _> = decode_eth_quantity_result(input);
    let _: Result<_, _> = decode_eth_call_result(input, Some(&mut output));
    let _: Result<_, _> = decode_eth_send_raw_transaction_result(input);
    let _: Result<_, _> = decode_system_properties_result(input);
    let _: Result<_, _> = decode_payment_query_info_result(input);
    let _: Result<_, _> = decode_state_get_runtime_version_result(input);
    let _: Result<_, _> =
        decode_chain_get_header_result(input, Some(&mut output), Some(&mut lengths));
    let _: Result<_, _> = decode_chain_get_block_result(
        input,
        Some(&mut output),
        Some(&mut lengths),
        Some(&mut secondary),
        Some(&mut secondary_lengths),
    );
    let _: Result<_, _> =
        decode_state_get_keys_paged_result(input, Some(&mut output), Some(&mut lengths));
    let _: Result<_, _> = decode_state_query_storage_at_result(
        input,
        Some(&mut blocks),
        Some(&mut changes[..]),
        Some(&mut output),
    );
    let _: Result<_, _> =
        decode_state_get_read_proof_result(input, Some(&mut output), Some(&mut lengths));
    let _: Result<_, _> = decode_metadata_at_version_result(input, Some(&mut output));
    let _: Result<_, _> = decode_state_call_result(input, Some(&mut output));
    let _: Result<_, _> = decode_state_get_storage_result(input, Some(&mut output));
    let _: Result<_, _> = decode_author_submit_extrinsic_result(input);
    let _: Result<_, _> = decode_system_account_next_index_result(input);
    let _: Result<_, _> = decode_chain_get_block_hash_result(input);
    let _: Result<_, _> = decode_chain_get_finalized_head_result(input);
});
