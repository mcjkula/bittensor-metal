#include "c_api_kat.h"

#define HASH_TEXT "0x1111111111111111111111111111111111111111111111111111111111111111"
#define ADDRESS_TEXT "0x1111111111111111111111111111111111111111"
#define SENDER "5FA9nQDVg267DEd8m1ZypXLBnvN7SFxYwV7ndqSYGiN9TTpu"
#define HEADER_JSON "{\"parentHash\":\"" HASH_TEXT "\",\"number\":\"0x2a\"," \
  "\"stateRoot\":\"" HASH_TEXT "\",\"extrinsicsRoot\":\"" HASH_TEXT \
  "\",\"digest\":{\"logs\":[\"0x0102\",\"0x03\"]}}"

int rpc_kat(void) {
  uint8_t output[1024], packed[16];
  size_t written = 0u;
  const uint8_t bytes[] = {0xdeu, 0xadu};
  const BtSlice keys[] = {INPUT(bytes)};
  const BtSliceSlice key_list = {keys, 1u};
  const BtSlice subscription = BT_LIT("sub-7");
  uint64_t number = 42u;
  BtH256 hash;
  BtH160 address;
  BtRpcBlockNumberOrHash latest = {0};
  BtRpcEvmCall call = {0};
  memset(hash.bytes, 0x11, 32u);
  memset(address.bytes, 0x11, 20u);
  latest.kind = BT_RPC_BLOCK_NUMBER_OR_HASH_LATEST;
  call.to.present = BT_BOOL_TRUE;
  call.to.value = address;
  call.data = INPUT(bytes);
  call.value_present = BT_BOOL_TRUE;
  call.value_le.bytes[0] = 1u;

#define REQUEST(method, params, expression) do { \
    const char expected[] = "{\"jsonrpc\":\"2.0\",\"id\":7,\"method\":\"" method "\",\"params\":" params "}"; \
    OK(expression); \
    CHECK(written == sizeof(expected) - 1u && memcmp(output, expected, written) == 0); \
  } while (0)
  REQUEST("eth_getTransactionCount", "[\"" ADDRESS_TEXT "\",\"latest\"]",
      bt_rpc_eth_get_transaction_count_request_encode(&address, &latest, 7u, BT_MUT_ARRAY(output), &written));
  REQUEST("eth_gasPrice", "[]",
      bt_rpc_eth_gas_price_request_encode(7u, BT_MUT_ARRAY(output), &written));
  REQUEST("eth_estimateGas", "[{\"to\":\"" ADDRESS_TEXT "\",\"value\":\"0x1\",\"data\":\"0xdead\"},\"latest\"]",
      bt_rpc_eth_estimate_gas_request_encode(&call, &latest, 7u, BT_MUT_ARRAY(output), &written));
  REQUEST("eth_call", "[{\"to\":\"" ADDRESS_TEXT "\",\"value\":\"0x1\",\"data\":\"0xdead\"},\"latest\"]",
      bt_rpc_eth_call_request_encode(&call, &latest, 7u, BT_MUT_ARRAY(output), &written));
  REQUEST("eth_sendRawTransaction", "[\"0xdead\"]",
      bt_rpc_eth_send_raw_transaction_request_encode(INPUT(bytes), 7u, BT_MUT_ARRAY(output), &written));
  REQUEST("author_submitExtrinsic", "[\"0xdead\"]",
      bt_rpc_author_submit_extrinsic_request_encode(INPUT(bytes), 7u, BT_MUT_ARRAY(output), &written));
  REQUEST("author_submitAndWatchExtrinsic", "[\"0xdead\"]",
      bt_rpc_author_submit_and_watch_extrinsic_request_encode(INPUT(bytes), 7u, BT_MUT_ARRAY(output), &written));
  REQUEST("author_unwatchExtrinsic", "[\"sub-7\"]",
      bt_rpc_author_unwatch_extrinsic_request_encode(subscription, 7u, BT_MUT_ARRAY(output), &written));
  REQUEST("chain_subscribeFinalizedHeads", "[]",
      bt_rpc_chain_subscribe_finalized_heads_request_encode(7u, BT_MUT_ARRAY(output), &written));
  REQUEST("chain_unsubscribeFinalizedHeads", "[\"sub-7\"]",
      bt_rpc_chain_unsubscribe_finalized_heads_request_encode(subscription, 7u, BT_MUT_ARRAY(output), &written));
  REQUEST("system_properties", "[]",
      bt_rpc_system_properties_request_encode(7u, BT_MUT_ARRAY(output), &written));
  REQUEST("state_getStorage", "[\"0xdead\",\"" HASH_TEXT "\"]",
      bt_rpc_state_get_storage_request_encode(INPUT(bytes), &hash, 7u, BT_MUT_ARRAY(output), &written));
  REQUEST("state_getRuntimeVersion", "[\"" HASH_TEXT "\"]",
      bt_rpc_state_get_runtime_version_request_encode(&hash, 7u, BT_MUT_ARRAY(output), &written));
  REQUEST("system_accountNextIndex", "[\"" SENDER "\"]",
      bt_rpc_system_account_next_index_request_encode(BT_LIT(SENDER), 7u, BT_MUT_ARRAY(output), &written));
  REQUEST("chain_getBlockHash", "[42]",
      bt_rpc_chain_get_block_hash_request_encode(&number, 7u, BT_MUT_ARRAY(output), &written));
  REQUEST("chain_getFinalizedHead", "[]",
      bt_rpc_chain_get_finalized_head_request_encode(7u, BT_MUT_ARRAY(output), &written));
  REQUEST("chain_getHeader", "[\"" HASH_TEXT "\"]",
      bt_rpc_chain_get_header_request_encode(&hash, 7u, BT_MUT_ARRAY(output), &written));
  REQUEST("chain_getBlock", "[\"" HASH_TEXT "\"]",
      bt_rpc_chain_get_block_request_encode(&hash, 7u, BT_MUT_ARRAY(output), &written));
  REQUEST("state_getKeysPaged", "[\"0xdead\",42,null,\"" HASH_TEXT "\"]",
      bt_rpc_state_get_keys_paged_request_encode(INPUT(bytes), 42u, NULL, &hash, 7u, BT_MUT_ARRAY(output), &written));
  REQUEST("state_queryStorageAt", "[[\"0xdead\"],\"" HASH_TEXT "\"]",
      bt_rpc_state_query_storage_at_request_encode(key_list, &hash, 7u, BT_MUT_ARRAY(output), &written));
  REQUEST("state_getReadProof", "[[\"0xdead\"],\"" HASH_TEXT "\"]",
      bt_rpc_state_get_read_proof_request_encode(key_list, &hash, 7u, BT_MUT_ARRAY(output), &written));
  REQUEST("state_call", "[\"Metadata_metadata_at_version\",\"0x10000000\",\"" HASH_TEXT "\"]",
      bt_rpc_metadata_at_version_request_encode(16u, &hash, 7u, BT_MUT_ARRAY(output), &written));
  REQUEST("payment_queryInfo", "[\"0xdead\",\"" HASH_TEXT "\"]",
      bt_rpc_payment_query_info_request_encode(INPUT(bytes), &hash, 7u, BT_MUT_ARRAY(output), &written));
  call.to.present = BT_BOOL_FALSE;
  call.value_present = BT_BOOL_FALSE;
  REQUEST("eth_call", "[{\"data\":\"0xdead\"},\"latest\"]",
      bt_rpc_eth_call_request_encode(&call, &latest, 7u, BT_MUT_ARRAY(output), &written));
  call.value_present = BT_BOOL_TRUE;
  call.value_le.bytes[0] = 0u;
  REQUEST("eth_call", "[{\"value\":\"0x0\",\"data\":\"0xdead\"},\"latest\"]",
      bt_rpc_eth_call_request_encode(&call, &latest, 7u, BT_MUT_ARRAY(output), &written));
  call.from.present = BT_BOOL_TRUE;
  call.from.value = address;
  REQUEST("eth_call", "[{\"from\":\"" ADDRESS_TEXT "\",\"value\":\"0x0\",\"data\":\"0xdead\"},\"latest\"]",
      bt_rpc_eth_call_request_encode(&call, &latest, 7u, BT_MUT_ARRAY(output), &written));
  REQUEST("state_getStorage", "[\"0xdead\",null]",
      bt_rpc_state_get_storage_request_encode(INPUT(bytes), NULL, 7u, BT_MUT_ARRAY(output), &written));
  {
    BtBool *const presence[] = {&call.from.present, &call.to.present, &call.value_present};
    for (size_t i = 0u; i < sizeof(presence) / sizeof(presence[0]); ++i) {
      const BtBool valid = *presence[i];
      for (unsigned int bad = 2u; bad <= 255u; bad += 253u) {
        *presence[i] = (BtBool)bad;
        memset(output, 0xa5, sizeof(output));
        written = 0xa5u;
        CHECK(bt_rpc_eth_call_request_encode(&call, &latest, 7u, BT_MUT_ARRAY(output), &written)
            == BT_STATUS_INVALID_ARGUMENT);
        CHECK(written == 0xa5u);
        for (size_t j = 0u; j < sizeof(output); ++j) CHECK(output[j] == 0xa5u);
      }
      *presence[i] = valid;
    }
  }
#undef REQUEST

  {
#define DECIMAL_BOUNDARY(value, text) do { \
      const uint64_t boundary_number = (value); \
      const char request[] = "{\"jsonrpc\":\"2.0\",\"id\":" text ",\"method\":\"chain_getBlockHash\",\"params\":[" text "]}"; \
      const char payload[] = "btauth/1\ned25519\nPOST\n/\ne3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855\n" text "\n" SENDER "\n-"; \
      OK(bt_rpc_chain_get_block_hash_request_encode(&boundary_number, value, BT_MUT_ARRAY(output), &written)); \
      CHECK(written == sizeof(request) - 1u && memcmp(output, request, written) == 0); \
      const BtRpcBtauthRequest btauth_request = { \
          BT_LIT("post"), BT_LIT("/"), \
          BT_LIT(""), value, BT_LIT(SENDER), NULL}; \
      OK(bt_rpc_btauth_payload_ed25519_encode(&btauth_request, BT_MUT_ARRAY(output), &written)); \
      CHECK(written == sizeof(payload) - 1u && memcmp(output, payload, written) == 0); \
    } while (0)
    DECIMAL_BOUNDARY(0u, "0");
    DECIMAL_BOUNDARY(UINT64_MAX, "18446744073709551615");
#undef DECIMAL_BOUNDARY
  }

  OK(bt_rpc_hex_encode(INPUT(bytes), BT_MUT_ARRAY(output), &written));
  CHECK(written == 4u && memcmp(output, "dead", 4u) == 0);
  OK(bt_rpc_hex_decode(BT_SLICE(output, written), BT_MUT_ARRAY(packed), &written));
  CHECK(written == 2u && memcmp(packed, bytes, 2u) == 0);
  {
    uint8_t rejected[2] = {0xa5u, 0xa5u};
    CHECK(bt_rpc_hex_decode(BT_LIT("00ff"),
        BT_MUT_ARRAY(rejected), NULL) == BT_STATUS_INVALID_ARGUMENT);
    CHECK(rejected[0] == 0xa5u && rejected[1] == 0xa5u);
  }
  {
    const BtSlice malformed[] = {
        BT_LIT("0"), BT_LIT("0x0"),
        BT_LIT("0xgg"), BT_LIT("00ffgg")};
    for (size_t i = 0u; i < sizeof(malformed) / sizeof(malformed[0]); ++i) {
      uint8_t rejected[4] = {0xa5u, 0xa5u, 0xa5u, 0xa5u};
      const uint8_t before[4] = {0xa5u, 0xa5u, 0xa5u, 0xa5u};
      size_t unchanged = 999u;
      CHECK(bt_rpc_hex_decode(malformed[i],
          BT_MUT_ARRAY(rejected), &unchanged) ==
          BT_STATUS_RPC_RESULT_MALFORMED);
      CHECK(unchanged == 999u && memcmp(rejected, before, sizeof(before)) == 0);
    }
  }
  {
    BtU256 quantity;
#define QUANTITY(name) do { \
      OK(bt_rpc_##name##_result_decode(BT_LIT("\"0x1234\""), &quantity)); \
      CHECK(quantity.bytes[0] == 0x34u && quantity.bytes[1] == 0x12u); \
      for (size_t i = 2u; i < 32u; ++i) CHECK(quantity.bytes[i] == 0u); \
    } while (0)
    QUANTITY(eth_get_transaction_count);
    QUANTITY(eth_gas_price);
    QUANTITY(eth_estimate_gas);
#undef QUANTITY
  }
#define DECODE_BYTES(name, json) do { \
    OK(bt_rpc_##name##_result_decode(BT_LIT(json), BT_MUT_ARRAY(packed), &written)); \
    CHECK(written == 2u && memcmp(packed, bytes, 2u) == 0); \
  } while (0)
  DECODE_BYTES(eth_call, "\"0xdead\"");
  DECODE_BYTES(state_call, "\"0xdead\"");
  DECODE_BYTES(metadata_at_version, "\"0xdead\"");
#undef DECODE_BYTES
  {
    BtH256 decoded;
#define DECODE_HASH(name) do { \
      OK(bt_rpc_##name##_result_decode(BT_LIT("\"" HASH_TEXT "\""), &decoded)); \
      CHECK(memcmp(decoded.bytes, hash.bytes, 32u) == 0); \
    } while (0)
    DECODE_HASH(eth_send_raw_transaction);
    DECODE_HASH(author_submit_extrinsic);
    DECODE_HASH(chain_get_finalized_head);
#undef DECODE_HASH
    BtOptionalH256 optional;
    OK(bt_rpc_chain_get_block_hash_result_decode(BT_LIT("\"" HASH_TEXT "\""), &optional));
    CHECK(optional.present == BT_BOOL_TRUE && memcmp(optional.value.bytes, hash.bytes, 32u) == 0);
  }
  {
    BtSlice id;
    BtBool removed = BT_BOOL_FALSE;
    OK(bt_rpc_author_submit_and_watch_extrinsic_result_decode(BT_LIT("\"sub-7\""), &id));
    CHECK(id.len == subscription.len && memcmp(id.ptr, subscription.ptr, id.len) == 0);
    OK(bt_rpc_chain_subscribe_finalized_heads_result_decode(BT_LIT("\"sub-7\""), &id));
    CHECK(id.len == subscription.len && memcmp(id.ptr, subscription.ptr, id.len) == 0);
    OK(bt_rpc_author_unwatch_extrinsic_result_decode(BT_LIT("true"), &removed));
    CHECK(removed == BT_BOOL_TRUE);
    OK(bt_rpc_chain_unsubscribe_finalized_heads_result_decode(BT_LIT("false"), &removed));
    CHECK(removed == BT_BOOL_FALSE);
    OK(bt_rpc_system_account_next_index_result_decode(BT_LIT("123"), &number));
    CHECK(number == 123u);
  }
  {
    BtRpcResponse response;
    BtRpcNotification notification;
    BtRpcError error;
    BtRpcSystemProperties properties;
    BtRpcOptionalStorageValueExtent storage;
    OK(bt_rpc_response_decode(BT_LIT("{\"jsonrpc\":\"2.0\",\"id\":7,\"result\":42}"), 7u, &response));
    CHECK(response.kind == BT_RPC_RESPONSE_RESULT && response.error_code == 0 && response.json.len == 2u);
    CHECK(memcmp(response.json.ptr, "42", 2u) == 0);
    OK(bt_rpc_notification_decode(BT_LIT(
        "{\"jsonrpc\":\"2.0\",\"method\":\"chain_finalizedHead\",\"params\":{\"subscription\":\"sub-7\",\"result\":42}}"), &notification));
    CHECK(notification.subscription.len == subscription.len && notification.result_json.len == 2u);
    CHECK(memcmp(notification.result_json.ptr, "42", 2u) == 0);
    OK(bt_rpc_error_result_decode(BT_LIT("{\"code\":-32601,\"message\":\"missing\"}"), &error));
    CHECK(error.code == -32601 && error.message.len == 7u && memcmp(error.message.ptr, "missing", 7u) == 0);
    OK(bt_rpc_system_properties_result_decode(BT_LIT(
        "{\"tokenSymbol\":\"TAO\",\"tokenDecimals\":9,\"ss58Format\":42}"), &properties));
    CHECK(properties.token_decimals == 9u && properties.ss58_format_present == 1u && properties.ss58_format == 42u);
    CHECK(properties.token_symbol_escaped.len == 3u && memcmp(properties.token_symbol_escaped.ptr, "TAO", 3u) == 0);
    OK(bt_rpc_system_properties_result_decode(BT_LIT(
        "{\"tokenSymbol\":\"TAO\",\"tokenDecimals\":9}"), &properties));
    CHECK(properties.ss58_format_present == BT_BOOL_FALSE && properties.ss58_format == 0u);
    OK(bt_rpc_system_properties_result_decode(BT_LIT(
        "{\"tokenSymbol\":\"TAO\",\"tokenDecimals\":9,\"ss58Format\":0}"), &properties));
    CHECK(properties.ss58_format_present == BT_BOOL_TRUE && properties.ss58_format == 0u);
    OK(bt_rpc_state_get_storage_result_decode(BT_LIT("\"0xdead\""), BT_MUT_ARRAY(packed), &storage));
    CHECK(storage.present == 1u && storage.byte_count == 2u && memcmp(packed, bytes, 2u) == 0);
    OK(bt_rpc_state_get_storage_result_decode(BT_LIT("null"), BT_MUT_ARRAY(packed), &storage));
    CHECK(storage.present == 0u && storage.byte_count == 0u);
  }
  {
    BtRpcOptionalHeader header;
    BtRpcOptionalBlock block;
    BtRpcRuntimeDispatch payment;
    BtByteSequenceExtent extent;
    BtRpcReadProof proof;
    BtRpcRuntimeVersion version;
    uint8_t extrinsics[4];
    size_t lengths[2], extrinsic_lengths[2];
    BtSizeMutSlice length_output = {lengths, 2u};
    OK(bt_rpc_chain_get_header_result_decode(BT_LIT(HEADER_JSON), BT_MUT_ARRAY(packed), length_output, &header));
    CHECK(header.present == 1u && header.value.number == 42u && header.value.digest.count == 2u);
    CHECK(header.value.digest.byte_count == 3u && lengths[0] == 2u && lengths[1] == 1u);
    CHECK(memcmp(packed, "\x01\x02\x03", 3u) == 0);
    OK(bt_rpc_chain_get_block_result_decode(BT_LIT(
        "{\"block\":{\"header\":" HEADER_JSON ",\"extrinsics\":[\"0xaabb\",\"0xcc\"]},\"justifications\":null}"),
        BT_MUT_ARRAY(packed), length_output, BT_MUT_ARRAY(extrinsics), (BtSizeMutSlice){extrinsic_lengths, 2u}, &block));
    CHECK(block.present == 1u && block.value.header.number == 42u && block.value.extrinsics.count == 2u);
    CHECK(block.value.extrinsics.byte_count == 3u && extrinsic_lengths[0] == 2u && extrinsic_lengths[1] == 1u && memcmp(extrinsics, "\xaa\xbb\xcc", 3u) == 0);
    OK(bt_rpc_payment_query_info_result_decode(BT_LIT(
        "{\"weight\":{\"refTime\":\"123\",\"proofSize\":7},\"class\":\"normal\",\"partialFee\":\"9\"}"), &payment));
    CHECK(payment.ref_time == 123u && payment.proof_size == 7u && payment.class_ == BT_RPC_DISPATCH_CLASS_NORMAL);
    CHECK(payment.partial_fee.bytes[0] == 9u && payment.partial_fee.bytes[1] == 0u);
    OK(bt_rpc_state_get_keys_paged_result_decode(BT_LIT("[\"0x0102\",\"0x03\"]"), BT_MUT_ARRAY(packed), length_output, &extent));
    CHECK(extent.count == 2u && extent.byte_count == 3u && lengths[0] == 2u && lengths[1] == 1u && memcmp(packed, "\x01\x02\x03", 3u) == 0);
    OK(bt_rpc_state_get_read_proof_result_decode(BT_LIT(
        "{\"at\":\"" HASH_TEXT "\",\"proof\":[\"0x0102\",\"0x03\"]}"), BT_MUT_ARRAY(packed), length_output, &proof));
    CHECK(memcmp(proof.at.bytes, hash.bytes, 32u) == 0 && proof.proof.count == 2u && proof.proof.byte_count == 3u);
    CHECK(lengths[0] == 2u && lengths[1] == 1u && memcmp(packed, "\x01\x02\x03", 3u) == 0);
    OK(bt_rpc_state_get_runtime_version_result_decode(BT_LIT(
        "{\"specName\":\"node-subtensor\",\"implName\":\"test\",\"authoringVersion\":1,\"specVersion\":452,"
        "\"implVersion\":0,\"apis\":[],\"transactionVersion\":1,\"systemVersion\":1}"), &version));
    CHECK(version.spec_version == 452u && version.api_count == 0u && version.spec_name_escaped.len == 14u);
    CHECK(memcmp(version.spec_name_escaped.ptr, "node-subtensor", 14u) == 0);
  }
  {
    BtH256 blocks[1];
    BtRpcStorageChange changes[2];
    BtRpcStorageChangeExtent extent;
    OK(bt_rpc_state_query_storage_at_result_decode(BT_LIT(
        "[{\"block\":\"" HASH_TEXT "\",\"changes\":[[\"0x01\",\"0xdead\"],[\"0x04\",null]]}]"),
        (BtH256MutSlice){blocks, 1u}, (BtRpcStorageChangeMutSlice){changes, 2u}, BT_MUT_ARRAY(packed), &extent));
    CHECK(extent.block_count == 1u && extent.change_count == 2u && extent.byte_count == 4u);
    CHECK(memcmp(blocks[0].bytes, hash.bytes, 32u) == 0 && changes[0].key_size == 1u && changes[0].value_size == 2u);
    CHECK(changes[0].value_present == 1u && changes[1].block_index == 0u && changes[1].key_size == 1u && changes[1].value_size == 0u && changes[1].value_present == BT_BOOL_FALSE);
    CHECK(memcmp(packed, "\x01\xde\xad\x04", 4u) == 0);
    OK(bt_rpc_state_query_storage_at_result_decode(BT_LIT(
        "[{\"block\":\"" HASH_TEXT "\",\"changes\":[[\"0x01\",\"0x\"]]}]"),
        (BtH256MutSlice){blocks, 1u}, (BtRpcStorageChangeMutSlice){changes, 1u}, BT_MUT_ARRAY(packed), &extent));
    CHECK(changes[0].value_present == BT_BOOL_TRUE && changes[0].value_size == 0u && extent.byte_count == 1u);
    OK(bt_rpc_state_query_storage_at_result_decode(BT_LIT(
        "[{\"block\":\"" HASH_TEXT "\",\"changes\":[[\"0x01\",null]]}]"),
        (BtH256MutSlice){blocks, 1u}, (BtRpcStorageChangeMutSlice){changes, 1u}, BT_MUT_ARRAY(packed), &extent));
    CHECK(changes[0].value_present == BT_BOOL_FALSE && changes[0].value_size == 0u && extent.byte_count == 1u);
  }
  {
    BtEd25519Signature ed = {{0}};
    BtSr25519Signature sr = {{0}};
    const char tail[] = "POST\n/\ne3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855\n7\n" SENDER "\n-";
    const BtRpcBtauthRequest btauth_request = {
        BT_LIT("post"), BT_LIT("/"),
        BT_LIT(""), 7u, BT_LIT(SENDER), NULL};
    OK(bt_rpc_btauth_payload_ed25519_encode(&btauth_request, BT_MUT_ARRAY(output), &written));
    CHECK(written == 17u + sizeof(tail) - 1u && memcmp(output, "btauth/1\ned25519\n", 17u) == 0);
    CHECK(memcmp(output + 17u, tail, sizeof(tail) - 1u) == 0);
    OK(bt_rpc_btauth_payload_sr25519_encode(&btauth_request, BT_MUT_ARRAY(output), &written));
    CHECK(written == 17u + sizeof(tail) - 1u && memcmp(output, "btauth/1\nsr25519\n", 17u) == 0);
    CHECK(memcmp(output + 17u, tail, sizeof(tail) - 1u) == 0);
    const struct {
      BtSlice method;
      BtSlice uppercase;
    } methods[] = {
      {BT_LIT("pOsT"), BT_LIT("POST")},
      {BT_LIT("p! #"), BT_LIT("P! #")},
      {BT_LIT("stra\xc3\x9f" "e\xce\x90\xf0\x90\x90\xa8\xc9\xa4"),
       BT_LIT("STRASSE\xce\x99\xcc\x88\xcc\x81\xf0\x90\x90\x80\xea\x9f\x8b")},
    };
    for (size_t i = 0; i < sizeof(methods) / sizeof(methods[0]); ++i) {
      const size_t tail_offset = sizeof("POST") - 1u;
      const size_t tail_size = sizeof(tail) - 1u - tail_offset;
      const BtRpcBtauthRequest method_request = {
          methods[i].method, BT_LIT("/"),
          BT_LIT(""), 7u, BT_LIT(SENDER), NULL};
      OK(bt_rpc_btauth_payload_ed25519_encode(&method_request, BT_MUT_ARRAY(output), &written));
      CHECK(written == 17u + methods[i].uppercase.len + tail_size);
      CHECK(memcmp(output, "btauth/1\ned25519\n", 17u) == 0);
      CHECK(memcmp(output + 17u, methods[i].uppercase.ptr, methods[i].uppercase.len) == 0);
      CHECK(memcmp(output + 17u + methods[i].uppercase.len, tail + tail_offset, tail_size) == 0);
    }
    const char expected_ed[] = "X-Bittensor-Version: 1\r\nX-Bittensor-Hotkey: " SENDER
        "\r\nX-Bittensor-Nonce: 7\r\nX-Bittensor-Crypto: ed25519\r\nX-Bittensor-Signature: 0x"
        "00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000";
    const char expected_sr[] = "X-Bittensor-Version: 1\r\nX-Bittensor-Hotkey: " SENDER
        "\r\nX-Bittensor-Nonce: 7\r\nX-Bittensor-Signature: 0x"
        "00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000";
    OK(bt_rpc_btauth_headers_ed25519_encode(7u, BT_LIT(SENDER), NULL, &ed, BT_MUT_ARRAY(output), &written));
    CHECK(written == sizeof(expected_ed) - 1u && memcmp(output, expected_ed, written) == 0);
    OK(bt_rpc_btauth_headers_sr25519_encode(7u, BT_LIT(SENDER), NULL, &sr, BT_MUT_ARRAY(output), &written));
    CHECK(written == sizeof(expected_sr) - 1u && memcmp(output, expected_sr, written) == 0);
    OK(bt_rpc_btauth_payload_hashed_encode(&btauth_request, BT_MUT_ARRAY(output), &written));
    CHECK(written == 16u + sizeof(tail) - 1u && memcmp(output, "btauth/1\nhashed\n", 16u) == 0);
    OK(bt_rpc_btauth_payload_hashed_ed25519_encode(&btauth_request, BT_MUT_ARRAY(output), &written));
    CHECK(written == 24u + sizeof(tail) - 1u && memcmp(output, "btauth/1\nhashed-ed25519\n", 24u) == 0);
    {
      BtEd25519Seed ed_seed;
      BtEd25519PublicKey ed_pk;
      BtAccountId32 ed_acct;
      uint8_t sender_ss58[BT_CRYPTO_SS58_MAX_BYTES];
      size_t sender_len = 0u;
      uint8_t payload_buf[256];
      size_t payload_len = 0u;
      BtEd25519Signature real_sig;
      uint8_t headers_buf[512];
      size_t headers_len = 0u;
      uint8_t decoded_sig_buf[BT_SUBTENSOR_HASHED_MESSAGE_ENVELOPE_BYTES];
      BtRpcBtauthDecodedHeaders decoded_hdr;
      uint8_t verify_scratch[512];
      size_t scratch_req = 0u;
      memset(ed_seed.bytes, 0x33, sizeof(ed_seed.bytes));
      OK(bt_crypto_ed25519_public_key_derive(&ed_seed, &ed_pk));
      memcpy(ed_acct.bytes, ed_pk.bytes, 32u);
      OK(bt_crypto_ss58_encode(&ed_acct, 42u, BT_MUT_ARRAY(sender_ss58), &sender_len));
      const BtRpcBtauthRequest real_req = {
          BT_LIT("POST"), BT_LIT("/v1/ping"),
          BT_LIT("body"), 42u,
          BT_SLICE(sender_ss58, sender_len), NULL};
      OK(bt_rpc_btauth_payload_ed25519_encode(&real_req, BT_MUT_ARRAY(payload_buf), &payload_len));
      OK(bt_crypto_ed25519_sign(&ed_seed, BT_SLICE(payload_buf, payload_len), &real_sig));
      OK(bt_rpc_btauth_headers_ed25519_encode(42u, BT_SLICE(sender_ss58, sender_len), NULL, &real_sig, BT_MUT_ARRAY(headers_buf), &headers_len));
      OK(bt_rpc_btauth_headers_decode(BT_SLICE(headers_buf, headers_len), BT_MUT_ARRAY(decoded_sig_buf), &decoded_hdr));
      CHECK(decoded_hdr.nonce_ns == 42u && decoded_hdr.scheme == BT_RPC_BTAUTH_SCHEME_ED25519 && decoded_hdr.has_receiver == BT_BOOL_FALSE);
      const BtRpcBtauthVerifyRequest verify_req = {
          BT_LIT("POST"), BT_LIT("/v1/ping"),
          BT_LIT("body"), BT_LIT(SENDER),
          BT_RPC_BTAUTH_SCHEME_ED25519, BT_RPC_BTAUTH_RECEIVER_OPTIONAL};
      OK(bt_rpc_btauth_request_verify(&verify_req, &decoded_hdr, BT_SCRATCH_ARRAY(verify_scratch), &scratch_req));
      CHECK(scratch_req == payload_len);
    }
    {
      BtSubtensorMasterSeed master;
      BtSubtensorDerivedSeed gen0_seed;
      BtEd25519Seed ed_seed;
      BtEd25519PublicKey ed_pk;
      BtSubtensorHashedCommitment init_commit;
      BtAccountId32 hashed_acct;
      uint8_t sender_ss58[BT_CRYPTO_SS58_MAX_BYTES];
      size_t sender_len = 0u;
      uint8_t payload_buf[256];
      size_t payload_len = 0u;
      uint8_t msg_scratch[512];
      size_t msg_scratch_len = 0u;
      BtSubtensorHashedMessageEnvelope msg_env;
      BtRpcBtauthHashedEnvelopeInput env_in;
      BtSubtensorHashedMessageEnvelope env_out;
      BtAccountId32 env_acct;
      uint8_t headers_buf[768];
      size_t headers_len = 0u;
      uint8_t decoded_sig_buf[BT_SUBTENSOR_HASHED_MESSAGE_ENVELOPE_BYTES];
      BtRpcBtauthDecodedHeaders decoded_hdr;
      uint8_t verify_scratch[768];
      size_t scratch_req = 0u;
      memset(master.bytes, 0x55, sizeof(master.bytes));
      OK(bt_subtensor_hashed_v1_derive_seed(&master, BT_SUBTENSOR_PROFILE_HASHED_ED25519, 0u, &gen0_seed));
      memcpy(ed_seed.bytes, gen0_seed.bytes, 32u);
      OK(bt_crypto_ed25519_public_key_derive(&ed_seed, &ed_pk));
      OK(bt_subtensor_hashed_v1_commitment(BT_SUBTENSOR_PROFILE_HASHED_ED25519, ed_pk.bytes, &init_commit));
      OK(bt_subtensor_hashed_v1_account_id(BT_SUBTENSOR_PROFILE_HASHED_ED25519, &init_commit, &hashed_acct));
      OK(bt_crypto_ss58_encode(&hashed_acct, 42u, BT_MUT_ARRAY(sender_ss58), &sender_len));
      const BtRpcBtauthRequest hashed_req = {
          BT_LIT("POST"), BT_LIT("/v1/hashed"),
          BT_LIT("hello"), 99u,
          BT_SLICE(sender_ss58, sender_len), NULL};
      OK(bt_rpc_btauth_payload_hashed_ed25519_encode(&hashed_req, BT_MUT_ARRAY(payload_buf), &payload_len));
      CHECK(bt_subtensor_hashed_message_scratch_align() == 1u);
      CHECK(bt_subtensor_hashed_message_scratch_len(payload_len, NULL) == BT_STATUS_INVALID_ARGUMENT);
      CHECK(bt_subtensor_hashed_message_scratch_len(SIZE_MAX, &msg_scratch_len) == BT_STATUS_INVALID_ARGUMENT);
      OK(bt_subtensor_hashed_message_scratch_len(payload_len, &msg_scratch_len));
      CHECK(msg_scratch_len > payload_len && msg_scratch_len <= sizeof(msg_scratch));
      CHECK(bt_subtensor_hashed_message_sign_ed25519(&master, 1u, BT_SLICE(payload_buf, payload_len),
          BT_SCRATCH(msg_scratch, msg_scratch_len - 1u), &msg_env) == BT_STATUS_INSUFFICIENT_SCRATCH);
      OK(bt_subtensor_hashed_message_sign_ed25519(&master, 1u, BT_SLICE(payload_buf, payload_len),
          BT_SCRATCH(msg_scratch, msg_scratch_len), &msg_env));
      CHECK(bt_subtensor_hashed_message_verify_ed25519(&msg_env, &hashed_acct, BT_SLICE(payload_buf, payload_len),
          BT_SCRATCH(msg_scratch, msg_scratch_len - 1u)) == BT_STATUS_INSUFFICIENT_SCRATCH);
      OK(bt_subtensor_hashed_message_verify_ed25519(&msg_env, &hashed_acct, BT_SLICE(payload_buf, payload_len),
          BT_SCRATCH(msg_scratch, msg_scratch_len)));
      env_in.generation = 1u;
      env_in.initial_commitment = init_commit;
      memcpy(env_in.public_key, ed_pk.bytes, 32u);
      memcpy(env_in.signature, msg_env.bytes + 74u, 64u);
      env_in.scheme = BT_RPC_BTAUTH_SCHEME_HASHED_ED25519;
      OK(bt_rpc_btauth_hashed_envelope_encode(&env_in, &env_out, &env_acct));
      CHECK(memcmp(env_out.bytes, msg_env.bytes, sizeof(env_out.bytes)) == 0);
      CHECK(memcmp(env_acct.bytes, hashed_acct.bytes, 32u) == 0);
      OK(bt_rpc_btauth_headers_hashed_ed25519_encode(99u, BT_SLICE(sender_ss58, sender_len), NULL, &env_out, BT_MUT_ARRAY(headers_buf), &headers_len));
      OK(bt_rpc_btauth_headers_decode(BT_SLICE(headers_buf, headers_len), BT_MUT_ARRAY(decoded_sig_buf), &decoded_hdr));
      CHECK(decoded_hdr.scheme == BT_RPC_BTAUTH_SCHEME_HASHED_ED25519 && decoded_hdr.signature.len == BT_SUBTENSOR_HASHED_MESSAGE_ENVELOPE_BYTES);
      const BtRpcBtauthVerifyRequest verify_req = {
          BT_LIT("POST"), BT_LIT("/v1/hashed"),
          BT_LIT("hello"), BT_LIT(SENDER),
          BT_RPC_BTAUTH_SCHEME_HASHED_ED25519, BT_RPC_BTAUTH_RECEIVER_OPTIONAL};
      OK(bt_rpc_btauth_request_verify(&verify_req, &decoded_hdr, BT_SCRATCH_ARRAY(verify_scratch), &scratch_req));
      CHECK(scratch_req > payload_len);
    }
  }
  {
    uint64_t index = UINT64_MAX;
    OK(bt_rpc_system_account_next_index_result_decode(BT_LIT("0"), &index));
    CHECK(index == 0u);
    const char expected[] = "{\"jsonrpc\":\"2.0\",\"id\":7,\"method\":\"system_accountNextIndex\",\"params\":[\"" SENDER "\"]}";
    OK(bt_rpc_system_account_next_index_request_encode(BT_LIT(SENDER),
        7u, BT_MUT_ARRAY(output), &written));
    CHECK(written == sizeof(expected) - 1u && memcmp(output, expected, written) == 0);
  }
  return 0;
}
