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
  const BittensorMetalSlice keys[] = {INPUT(bytes)};
  const BittensorMetalSliceSlice key_list = {keys, 1u};
  const BittensorMetalSlice subscription = BITTENSOR_METAL_LIT("sub-7");
  uint64_t number = 42u;
  BittensorMetalH256 hash;
  BittensorMetalH160 address;
  BittensorMetalRpcBlockNumberOrHash latest = {0};
  BittensorMetalRpcEvmCall call = {0};
  memset(hash.bytes, 0x11, 32u);
  memset(address.bytes, 0x11, 20u);
  latest.kind = BITTENSOR_METAL_RPC_BLOCK_NUMBER_OR_HASH_LATEST;
  call.to.present = BITTENSOR_METAL_TRUE;
  call.to.value = address;
  call.data = INPUT(bytes);
  call.value_present = BITTENSOR_METAL_TRUE;
  call.value_le.bytes[0] = 1u;

#define REQUEST(method, params, expression) do { \
    const char expected[] = "{\"jsonrpc\":\"2.0\",\"id\":7,\"method\":\"" method "\",\"params\":" params "}"; \
    OK(expression); \
    CHECK(written == sizeof(expected) - 1u && memcmp(output, expected, written) == 0); \
  } while (0)
  REQUEST("eth_getTransactionCount", "[\"" ADDRESS_TEXT "\",\"latest\"]",
      bittensor_metal_rpc_eth_get_transaction_count_request_encode(&address, &latest, 7u, BITTENSOR_METAL_BUF(output), &written));
  REQUEST("eth_gasPrice", "[]",
      bittensor_metal_rpc_eth_gas_price_request_encode(7u, BITTENSOR_METAL_BUF(output), &written));
  REQUEST("eth_estimateGas", "[{\"to\":\"" ADDRESS_TEXT "\",\"value\":\"0x1\",\"data\":\"0xdead\"},\"latest\"]",
      bittensor_metal_rpc_eth_estimate_gas_request_encode(&call, &latest, 7u, BITTENSOR_METAL_BUF(output), &written));
  REQUEST("eth_call", "[{\"to\":\"" ADDRESS_TEXT "\",\"value\":\"0x1\",\"data\":\"0xdead\"},\"latest\"]",
      bittensor_metal_rpc_eth_call_request_encode(&call, &latest, 7u, BITTENSOR_METAL_BUF(output), &written));
  REQUEST("eth_sendRawTransaction", "[\"0xdead\"]",
      bittensor_metal_rpc_eth_send_raw_transaction_request_encode(INPUT(bytes), 7u, BITTENSOR_METAL_BUF(output), &written));
  REQUEST("author_submitExtrinsic", "[\"0xdead\"]",
      bittensor_metal_rpc_author_submit_extrinsic_request_encode(INPUT(bytes), 7u, BITTENSOR_METAL_BUF(output), &written));
  REQUEST("author_submitAndWatchExtrinsic", "[\"0xdead\"]",
      bittensor_metal_rpc_author_submit_and_watch_extrinsic_request_encode(INPUT(bytes), 7u, BITTENSOR_METAL_BUF(output), &written));
  REQUEST("author_unwatchExtrinsic", "[\"sub-7\"]",
      bittensor_metal_rpc_author_unwatch_extrinsic_request_encode(subscription, 7u, BITTENSOR_METAL_BUF(output), &written));
  REQUEST("chain_subscribeFinalizedHeads", "[]",
      bittensor_metal_rpc_chain_subscribe_finalized_heads_request_encode(7u, BITTENSOR_METAL_BUF(output), &written));
  REQUEST("chain_unsubscribeFinalizedHeads", "[\"sub-7\"]",
      bittensor_metal_rpc_chain_unsubscribe_finalized_heads_request_encode(subscription, 7u, BITTENSOR_METAL_BUF(output), &written));
  REQUEST("system_properties", "[]",
      bittensor_metal_rpc_system_properties_request_encode(7u, BITTENSOR_METAL_BUF(output), &written));
  REQUEST("state_getStorage", "[\"0xdead\",\"" HASH_TEXT "\"]",
      bittensor_metal_rpc_state_get_storage_request_encode(INPUT(bytes), &hash, 7u, BITTENSOR_METAL_BUF(output), &written));
  REQUEST("state_getRuntimeVersion", "[\"" HASH_TEXT "\"]",
      bittensor_metal_rpc_state_get_runtime_version_request_encode(&hash, 7u, BITTENSOR_METAL_BUF(output), &written));
  REQUEST("system_accountNextIndex", "[\"" SENDER "\"]",
      bittensor_metal_rpc_system_account_next_index_request_encode(BITTENSOR_METAL_LIT(SENDER), 7u, BITTENSOR_METAL_BUF(output), &written));
  REQUEST("chain_getBlockHash", "[42]",
      bittensor_metal_rpc_chain_get_block_hash_request_encode(&number, 7u, BITTENSOR_METAL_BUF(output), &written));
  REQUEST("chain_getFinalizedHead", "[]",
      bittensor_metal_rpc_chain_get_finalized_head_request_encode(7u, BITTENSOR_METAL_BUF(output), &written));
  REQUEST("chain_getHeader", "[\"" HASH_TEXT "\"]",
      bittensor_metal_rpc_chain_get_header_request_encode(&hash, 7u, BITTENSOR_METAL_BUF(output), &written));
  REQUEST("chain_getBlock", "[\"" HASH_TEXT "\"]",
      bittensor_metal_rpc_chain_get_block_request_encode(&hash, 7u, BITTENSOR_METAL_BUF(output), &written));
  REQUEST("state_getKeysPaged", "[\"0xdead\",42,null,\"" HASH_TEXT "\"]",
      bittensor_metal_rpc_state_get_keys_paged_request_encode(INPUT(bytes), 42u, NULL, &hash, 7u, BITTENSOR_METAL_BUF(output), &written));
  REQUEST("state_queryStorageAt", "[[\"0xdead\"],\"" HASH_TEXT "\"]",
      bittensor_metal_rpc_state_query_storage_at_request_encode(key_list, &hash, 7u, BITTENSOR_METAL_BUF(output), &written));
  REQUEST("state_getReadProof", "[[\"0xdead\"],\"" HASH_TEXT "\"]",
      bittensor_metal_rpc_state_get_read_proof_request_encode(key_list, &hash, 7u, BITTENSOR_METAL_BUF(output), &written));
  REQUEST("state_call", "[\"Metadata_metadata_at_version\",\"0x10000000\",\"" HASH_TEXT "\"]",
      bittensor_metal_rpc_metadata_at_version_request_encode(16u, &hash, 7u, BITTENSOR_METAL_BUF(output), &written));
  REQUEST("payment_queryInfo", "[\"0xdead\",\"" HASH_TEXT "\"]",
      bittensor_metal_rpc_payment_query_info_request_encode(INPUT(bytes), &hash, 7u, BITTENSOR_METAL_BUF(output), &written));
  call.to.present = BITTENSOR_METAL_FALSE;
  call.value_present = BITTENSOR_METAL_FALSE;
  REQUEST("eth_call", "[{\"data\":\"0xdead\"},\"latest\"]",
      bittensor_metal_rpc_eth_call_request_encode(&call, &latest, 7u, BITTENSOR_METAL_BUF(output), &written));
  call.value_present = BITTENSOR_METAL_TRUE;
  call.value_le.bytes[0] = 0u;
  REQUEST("eth_call", "[{\"value\":\"0x0\",\"data\":\"0xdead\"},\"latest\"]",
      bittensor_metal_rpc_eth_call_request_encode(&call, &latest, 7u, BITTENSOR_METAL_BUF(output), &written));
  call.from.present = BITTENSOR_METAL_TRUE;
  call.from.value = address;
  REQUEST("eth_call", "[{\"from\":\"" ADDRESS_TEXT "\",\"value\":\"0x0\",\"data\":\"0xdead\"},\"latest\"]",
      bittensor_metal_rpc_eth_call_request_encode(&call, &latest, 7u, BITTENSOR_METAL_BUF(output), &written));
  REQUEST("state_getStorage", "[\"0xdead\",null]",
      bittensor_metal_rpc_state_get_storage_request_encode(INPUT(bytes), NULL, 7u, BITTENSOR_METAL_BUF(output), &written));
  {
    BittensorMetalBool *const presence[] = {&call.from.present, &call.to.present, &call.value_present};
    for (size_t i = 0u; i < sizeof(presence) / sizeof(presence[0]); ++i) {
      const BittensorMetalBool valid = *presence[i];
      for (unsigned int bad = 2u; bad <= 255u; bad += 253u) {
        *presence[i] = (BittensorMetalBool)bad;
        memset(output, 0xa5, sizeof(output));
        written = 0xa5u;
        CHECK(bittensor_metal_rpc_eth_call_request_encode(&call, &latest, 7u, BITTENSOR_METAL_BUF(output), &written)
            == BITTENSOR_METAL_STATUS_INVALID_ARGUMENT);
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
      OK(bittensor_metal_rpc_chain_get_block_hash_request_encode(&boundary_number, value, BITTENSOR_METAL_BUF(output), &written)); \
      CHECK(written == sizeof(request) - 1u && memcmp(output, request, written) == 0); \
      const BittensorMetalRpcBtauthRequest btauth_request = { \
          BITTENSOR_METAL_LIT("post"), BITTENSOR_METAL_LIT("/"), \
          BITTENSOR_METAL_LIT(""), value, BITTENSOR_METAL_LIT(SENDER), NULL}; \
      OK(bittensor_metal_rpc_btauth_payload_ed25519_encode(&btauth_request, BITTENSOR_METAL_BUF(output), &written)); \
      CHECK(written == sizeof(payload) - 1u && memcmp(output, payload, written) == 0); \
    } while (0)
    DECIMAL_BOUNDARY(0u, "0");
    DECIMAL_BOUNDARY(UINT64_MAX, "18446744073709551615");
#undef DECIMAL_BOUNDARY
  }

  OK(bittensor_metal_rpc_hex_encode(INPUT(bytes), BITTENSOR_METAL_BUF(output), &written));
  CHECK(written == 4u && memcmp(output, "dead", 4u) == 0);
  OK(bittensor_metal_rpc_hex_decode(BITTENSOR_METAL_SLICE(output, written), BITTENSOR_METAL_BUF(packed), &written));
  CHECK(written == 2u && memcmp(packed, bytes, 2u) == 0);
  {
    uint8_t rejected[2] = {0xa5u, 0xa5u};
    CHECK(bittensor_metal_rpc_hex_decode(BITTENSOR_METAL_LIT("00ff"),
        BITTENSOR_METAL_BUF(rejected), NULL) == BITTENSOR_METAL_STATUS_INVALID_ARGUMENT);
    CHECK(rejected[0] == 0xa5u && rejected[1] == 0xa5u);
  }
  {
    const BittensorMetalSlice malformed[] = {
        BITTENSOR_METAL_LIT("0"), BITTENSOR_METAL_LIT("0x0"),
        BITTENSOR_METAL_LIT("0xgg"), BITTENSOR_METAL_LIT("00ffgg")};
    for (size_t i = 0u; i < sizeof(malformed) / sizeof(malformed[0]); ++i) {
      uint8_t rejected[4] = {0xa5u, 0xa5u, 0xa5u, 0xa5u};
      const uint8_t before[4] = {0xa5u, 0xa5u, 0xa5u, 0xa5u};
      size_t unchanged = 999u;
      CHECK(bittensor_metal_rpc_hex_decode(malformed[i],
          BITTENSOR_METAL_BUF(rejected), &unchanged) ==
          BITTENSOR_METAL_STATUS_RPC_RESULT_MALFORMED);
      CHECK(unchanged == 999u && memcmp(rejected, before, sizeof(before)) == 0);
    }
  }
  {
    BittensorMetalU256 quantity;
#define QUANTITY(name) do { \
      OK(bittensor_metal_rpc_##name##_result_decode(BITTENSOR_METAL_LIT("\"0x1234\""), &quantity)); \
      CHECK(quantity.bytes[0] == 0x34u && quantity.bytes[1] == 0x12u); \
      for (size_t i = 2u; i < 32u; ++i) CHECK(quantity.bytes[i] == 0u); \
    } while (0)
    QUANTITY(eth_get_transaction_count);
    QUANTITY(eth_gas_price);
    QUANTITY(eth_estimate_gas);
#undef QUANTITY
  }
#define DECODE_BYTES(name, json) do { \
    OK(bittensor_metal_rpc_##name##_result_decode(BITTENSOR_METAL_LIT(json), BITTENSOR_METAL_BUF(packed), &written)); \
    CHECK(written == 2u && memcmp(packed, bytes, 2u) == 0); \
  } while (0)
  DECODE_BYTES(eth_call, "\"0xdead\"");
  DECODE_BYTES(state_call, "\"0xdead\"");
  DECODE_BYTES(metadata_at_version, "\"0xdead\"");
#undef DECODE_BYTES
  {
    BittensorMetalH256 decoded;
#define DECODE_HASH(name) do { \
      OK(bittensor_metal_rpc_##name##_result_decode(BITTENSOR_METAL_LIT("\"" HASH_TEXT "\""), &decoded)); \
      CHECK(memcmp(decoded.bytes, hash.bytes, 32u) == 0); \
    } while (0)
    DECODE_HASH(eth_send_raw_transaction);
    DECODE_HASH(author_submit_extrinsic);
    DECODE_HASH(chain_get_finalized_head);
#undef DECODE_HASH
    BittensorMetalOptionalH256 optional;
    OK(bittensor_metal_rpc_chain_get_block_hash_result_decode(BITTENSOR_METAL_LIT("\"" HASH_TEXT "\""), &optional));
    CHECK(optional.present == BITTENSOR_METAL_TRUE && memcmp(optional.value.bytes, hash.bytes, 32u) == 0);
  }
  {
    BittensorMetalSlice id;
    BittensorMetalBool removed = BITTENSOR_METAL_FALSE;
    OK(bittensor_metal_rpc_author_submit_and_watch_extrinsic_result_decode(BITTENSOR_METAL_LIT("\"sub-7\""), &id));
    CHECK(id.len == subscription.len && memcmp(id.ptr, subscription.ptr, id.len) == 0);
    OK(bittensor_metal_rpc_chain_subscribe_finalized_heads_result_decode(BITTENSOR_METAL_LIT("\"sub-7\""), &id));
    CHECK(id.len == subscription.len && memcmp(id.ptr, subscription.ptr, id.len) == 0);
    OK(bittensor_metal_rpc_author_unwatch_extrinsic_result_decode(BITTENSOR_METAL_LIT("true"), &removed));
    CHECK(removed == BITTENSOR_METAL_TRUE);
    OK(bittensor_metal_rpc_chain_unsubscribe_finalized_heads_result_decode(BITTENSOR_METAL_LIT("false"), &removed));
    CHECK(removed == BITTENSOR_METAL_FALSE);
    OK(bittensor_metal_rpc_system_account_next_index_result_decode(BITTENSOR_METAL_LIT("123"), &number));
    CHECK(number == 123u);
  }
  {
    BittensorMetalRpcResponse response;
    BittensorMetalRpcNotification notification;
    BittensorMetalRpcError error;
    BittensorMetalRpcSystemProperties properties;
    BittensorMetalRpcOptionalStorageValueExtent storage;
    OK(bittensor_metal_rpc_response_decode(BITTENSOR_METAL_LIT("{\"jsonrpc\":\"2.0\",\"id\":7,\"result\":42}"), 7u, &response));
    CHECK(response.kind == BITTENSOR_METAL_RPC_RESPONSE_RESULT && response.error_code == 0 && response.json.len == 2u);
    CHECK(memcmp(response.json.ptr, "42", 2u) == 0);
    OK(bittensor_metal_rpc_notification_decode(BITTENSOR_METAL_LIT(
        "{\"jsonrpc\":\"2.0\",\"method\":\"chain_finalizedHead\",\"params\":{\"subscription\":\"sub-7\",\"result\":42}}"), &notification));
    CHECK(notification.subscription.len == subscription.len && notification.result_json.len == 2u);
    CHECK(memcmp(notification.result_json.ptr, "42", 2u) == 0);
    OK(bittensor_metal_rpc_error_result_decode(BITTENSOR_METAL_LIT("{\"code\":-32601,\"message\":\"missing\"}"), &error));
    CHECK(error.code == -32601 && error.message.len == 7u && memcmp(error.message.ptr, "missing", 7u) == 0);
    OK(bittensor_metal_rpc_system_properties_result_decode(BITTENSOR_METAL_LIT(
        "{\"tokenSymbol\":\"TAO\",\"tokenDecimals\":9,\"ss58Format\":42}"), &properties));
    CHECK(properties.token_decimals == 9u && properties.ss58_format_present == 1u && properties.ss58_format == 42u);
    CHECK(properties.token_symbol_escaped.len == 3u && memcmp(properties.token_symbol_escaped.ptr, "TAO", 3u) == 0);
    OK(bittensor_metal_rpc_system_properties_result_decode(BITTENSOR_METAL_LIT(
        "{\"tokenSymbol\":\"TAO\",\"tokenDecimals\":9}"), &properties));
    CHECK(properties.ss58_format_present == BITTENSOR_METAL_FALSE && properties.ss58_format == 0u);
    OK(bittensor_metal_rpc_system_properties_result_decode(BITTENSOR_METAL_LIT(
        "{\"tokenSymbol\":\"TAO\",\"tokenDecimals\":9,\"ss58Format\":0}"), &properties));
    CHECK(properties.ss58_format_present == BITTENSOR_METAL_TRUE && properties.ss58_format == 0u);
    OK(bittensor_metal_rpc_state_get_storage_result_decode(BITTENSOR_METAL_LIT("\"0xdead\""), BITTENSOR_METAL_BUF(packed), &storage));
    CHECK(storage.present == 1u && storage.byte_count == 2u && memcmp(packed, bytes, 2u) == 0);
    OK(bittensor_metal_rpc_state_get_storage_result_decode(BITTENSOR_METAL_LIT("null"), BITTENSOR_METAL_BUF(packed), &storage));
    CHECK(storage.present == 0u && storage.byte_count == 0u);
  }
  {
    BittensorMetalRpcOptionalHeader header;
    BittensorMetalRpcOptionalBlock block;
    BittensorMetalRpcRuntimeDispatch payment;
    BittensorMetalByteSequenceExtent extent;
    BittensorMetalRpcReadProof proof;
    BittensorMetalRpcRuntimeVersion version;
    uint8_t extrinsics[4];
    size_t lengths[2], extrinsic_lengths[2];
    BittensorMetalSizeMutSlice length_output = {lengths, 2u};
    OK(bittensor_metal_rpc_chain_get_header_result_decode(BITTENSOR_METAL_LIT(HEADER_JSON), BITTENSOR_METAL_BUF(packed), length_output, &header));
    CHECK(header.present == 1u && header.value.number == 42u && header.value.digest.count == 2u);
    CHECK(header.value.digest.byte_count == 3u && lengths[0] == 2u && lengths[1] == 1u);
    CHECK(memcmp(packed, "\x01\x02\x03", 3u) == 0);
    OK(bittensor_metal_rpc_chain_get_block_result_decode(BITTENSOR_METAL_LIT(
        "{\"block\":{\"header\":" HEADER_JSON ",\"extrinsics\":[\"0xaabb\",\"0xcc\"]},\"justifications\":null}"),
        BITTENSOR_METAL_BUF(packed), length_output, BITTENSOR_METAL_BUF(extrinsics), (BittensorMetalSizeMutSlice){extrinsic_lengths, 2u}, &block));
    CHECK(block.present == 1u && block.value.header.number == 42u && block.value.extrinsics.count == 2u);
    CHECK(block.value.extrinsics.byte_count == 3u && extrinsic_lengths[0] == 2u && extrinsic_lengths[1] == 1u && memcmp(extrinsics, "\xaa\xbb\xcc", 3u) == 0);
    OK(bittensor_metal_rpc_payment_query_info_result_decode(BITTENSOR_METAL_LIT(
        "{\"weight\":{\"refTime\":\"123\",\"proofSize\":7},\"class\":\"normal\",\"partialFee\":\"9\"}"), &payment));
    CHECK(payment.ref_time == 123u && payment.proof_size == 7u && payment.class_ == BITTENSOR_METAL_RPC_DISPATCH_CLASS_NORMAL);
    CHECK(payment.partial_fee.bytes[0] == 9u && payment.partial_fee.bytes[1] == 0u);
    OK(bittensor_metal_rpc_state_get_keys_paged_result_decode(BITTENSOR_METAL_LIT("[\"0x0102\",\"0x03\"]"), BITTENSOR_METAL_BUF(packed), length_output, &extent));
    CHECK(extent.count == 2u && extent.byte_count == 3u && lengths[0] == 2u && lengths[1] == 1u && memcmp(packed, "\x01\x02\x03", 3u) == 0);
    OK(bittensor_metal_rpc_state_get_read_proof_result_decode(BITTENSOR_METAL_LIT(
        "{\"at\":\"" HASH_TEXT "\",\"proof\":[\"0x0102\",\"0x03\"]}"), BITTENSOR_METAL_BUF(packed), length_output, &proof));
    CHECK(memcmp(proof.at.bytes, hash.bytes, 32u) == 0 && proof.proof.count == 2u && proof.proof.byte_count == 3u);
    CHECK(lengths[0] == 2u && lengths[1] == 1u && memcmp(packed, "\x01\x02\x03", 3u) == 0);
    OK(bittensor_metal_rpc_state_get_runtime_version_result_decode(BITTENSOR_METAL_LIT(
        "{\"specName\":\"node-subtensor\",\"implName\":\"test\",\"authoringVersion\":1,\"specVersion\":452,"
        "\"implVersion\":0,\"apis\":[],\"transactionVersion\":1,\"systemVersion\":1}"), &version));
    CHECK(version.spec_version == 452u && version.api_count == 0u && version.spec_name_escaped.len == 14u);
    CHECK(memcmp(version.spec_name_escaped.ptr, "node-subtensor", 14u) == 0);
  }
  {
    BittensorMetalH256 blocks[1];
    BittensorMetalRpcStorageChange changes[2];
    BittensorMetalRpcStorageChangeExtent extent;
    OK(bittensor_metal_rpc_state_query_storage_at_result_decode(BITTENSOR_METAL_LIT(
        "[{\"block\":\"" HASH_TEXT "\",\"changes\":[[\"0x01\",\"0xdead\"],[\"0x04\",null]]}]"),
        (BittensorMetalH256MutSlice){blocks, 1u}, (BittensorMetalRpcStorageChangeMutSlice){changes, 2u}, BITTENSOR_METAL_BUF(packed), &extent));
    CHECK(extent.block_count == 1u && extent.change_count == 2u && extent.byte_count == 4u);
    CHECK(memcmp(blocks[0].bytes, hash.bytes, 32u) == 0 && changes[0].key_size == 1u && changes[0].value_size == 2u);
    CHECK(changes[0].value_present == 1u && changes[1].block_index == 0u && changes[1].key_size == 1u && changes[1].value_size == 0u && changes[1].value_present == BITTENSOR_METAL_FALSE);
    CHECK(memcmp(packed, "\x01\xde\xad\x04", 4u) == 0);
    OK(bittensor_metal_rpc_state_query_storage_at_result_decode(BITTENSOR_METAL_LIT(
        "[{\"block\":\"" HASH_TEXT "\",\"changes\":[[\"0x01\",\"0x\"]]}]"),
        (BittensorMetalH256MutSlice){blocks, 1u}, (BittensorMetalRpcStorageChangeMutSlice){changes, 1u}, BITTENSOR_METAL_BUF(packed), &extent));
    CHECK(changes[0].value_present == BITTENSOR_METAL_TRUE && changes[0].value_size == 0u && extent.byte_count == 1u);
    OK(bittensor_metal_rpc_state_query_storage_at_result_decode(BITTENSOR_METAL_LIT(
        "[{\"block\":\"" HASH_TEXT "\",\"changes\":[[\"0x01\",null]]}]"),
        (BittensorMetalH256MutSlice){blocks, 1u}, (BittensorMetalRpcStorageChangeMutSlice){changes, 1u}, BITTENSOR_METAL_BUF(packed), &extent));
    CHECK(changes[0].value_present == BITTENSOR_METAL_FALSE && changes[0].value_size == 0u && extent.byte_count == 1u);
  }
  {
    BittensorMetalEd25519Signature ed = {{0}};
    BittensorMetalSr25519Signature sr = {{0}};
    const char tail[] = "POST\n/\ne3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855\n7\n" SENDER "\n-";
    const BittensorMetalRpcBtauthRequest btauth_request = {
        BITTENSOR_METAL_LIT("post"), BITTENSOR_METAL_LIT("/"),
        BITTENSOR_METAL_LIT(""), 7u, BITTENSOR_METAL_LIT(SENDER), NULL};
    OK(bittensor_metal_rpc_btauth_payload_ed25519_encode(&btauth_request, BITTENSOR_METAL_BUF(output), &written));
    CHECK(written == 17u + sizeof(tail) - 1u && memcmp(output, "btauth/1\ned25519\n", 17u) == 0);
    CHECK(memcmp(output + 17u, tail, sizeof(tail) - 1u) == 0);
    OK(bittensor_metal_rpc_btauth_payload_sr25519_encode(&btauth_request, BITTENSOR_METAL_BUF(output), &written));
    CHECK(written == 17u + sizeof(tail) - 1u && memcmp(output, "btauth/1\nsr25519\n", 17u) == 0);
    CHECK(memcmp(output + 17u, tail, sizeof(tail) - 1u) == 0);
    const struct {
      BittensorMetalSlice method;
      BittensorMetalSlice uppercase;
    } methods[] = {
      {BITTENSOR_METAL_LIT("pOsT"), BITTENSOR_METAL_LIT("POST")},
      {BITTENSOR_METAL_LIT("p! #"), BITTENSOR_METAL_LIT("P! #")},
      {BITTENSOR_METAL_LIT("stra\xc3\x9f" "e\xce\x90\xf0\x90\x90\xa8\xc9\xa4"),
       BITTENSOR_METAL_LIT("STRASSE\xce\x99\xcc\x88\xcc\x81\xf0\x90\x90\x80\xea\x9f\x8b")},
    };
    for (size_t i = 0; i < sizeof(methods) / sizeof(methods[0]); ++i) {
      const size_t tail_offset = sizeof("POST") - 1u;
      const size_t tail_size = sizeof(tail) - 1u - tail_offset;
      const BittensorMetalRpcBtauthRequest method_request = {
          methods[i].method, BITTENSOR_METAL_LIT("/"),
          BITTENSOR_METAL_LIT(""), 7u, BITTENSOR_METAL_LIT(SENDER), NULL};
      OK(bittensor_metal_rpc_btauth_payload_ed25519_encode(&method_request, BITTENSOR_METAL_BUF(output), &written));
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
    OK(bittensor_metal_rpc_btauth_headers_ed25519_encode(7u, BITTENSOR_METAL_LIT(SENDER), NULL, &ed, BITTENSOR_METAL_BUF(output), &written));
    CHECK(written == sizeof(expected_ed) - 1u && memcmp(output, expected_ed, written) == 0);
    OK(bittensor_metal_rpc_btauth_headers_sr25519_encode(7u, BITTENSOR_METAL_LIT(SENDER), NULL, &sr, BITTENSOR_METAL_BUF(output), &written));
    CHECK(written == sizeof(expected_sr) - 1u && memcmp(output, expected_sr, written) == 0);
    OK(bittensor_metal_rpc_btauth_payload_hashed_encode(&btauth_request, BITTENSOR_METAL_BUF(output), &written));
    CHECK(written == 16u + sizeof(tail) - 1u && memcmp(output, "btauth/1\nhashed\n", 16u) == 0);
    OK(bittensor_metal_rpc_btauth_payload_hashed_ed25519_encode(&btauth_request, BITTENSOR_METAL_BUF(output), &written));
    CHECK(written == 24u + sizeof(tail) - 1u && memcmp(output, "btauth/1\nhashed-ed25519\n", 24u) == 0);
    {
      BittensorMetalEd25519Seed ed_seed;
      BittensorMetalEd25519PublicKey ed_pk;
      BittensorMetalAccountId32 ed_acct;
      uint8_t sender_ss58[BITTENSOR_METAL_CRYPTO_SS58_MAX_BYTES];
      size_t sender_len = 0u;
      uint8_t payload_buf[256];
      size_t payload_len = 0u;
      BittensorMetalEd25519Signature real_sig;
      uint8_t headers_buf[512];
      size_t headers_len = 0u;
      uint8_t decoded_sig_buf[BITTENSOR_METAL_RPC_BTAUTH_HASHED_SIGNATURE_BYTES];
      BittensorMetalRpcBtauthDecodedHeaders decoded_hdr;
      uint8_t verify_scratch[512];
      size_t scratch_req = 0u;
      memset(ed_seed.bytes, 0x33, sizeof(ed_seed.bytes));
      OK(bittensor_metal_crypto_ed25519_public_key_derive(&ed_seed, &ed_pk));
      memcpy(ed_acct.bytes, ed_pk.bytes, 32u);
      OK(bittensor_metal_crypto_ss58_encode(&ed_acct, 42u, BITTENSOR_METAL_BUF(sender_ss58), &sender_len));
      const BittensorMetalRpcBtauthRequest real_req = {
          BITTENSOR_METAL_LIT("POST"), BITTENSOR_METAL_LIT("/v1/ping"),
          BITTENSOR_METAL_LIT("body"), 42u,
          BITTENSOR_METAL_SLICE(sender_ss58, sender_len), NULL};
      OK(bittensor_metal_rpc_btauth_payload_ed25519_encode(&real_req, BITTENSOR_METAL_BUF(payload_buf), &payload_len));
      OK(bittensor_metal_crypto_ed25519_sign(&ed_seed, BITTENSOR_METAL_SLICE(payload_buf, payload_len), &real_sig));
      OK(bittensor_metal_rpc_btauth_headers_ed25519_encode(42u, BITTENSOR_METAL_SLICE(sender_ss58, sender_len), NULL, &real_sig, BITTENSOR_METAL_BUF(headers_buf), &headers_len));
      OK(bittensor_metal_rpc_btauth_headers_decode(BITTENSOR_METAL_SLICE(headers_buf, headers_len), BITTENSOR_METAL_BUF(decoded_sig_buf), &decoded_hdr));
      CHECK(decoded_hdr.nonce_ns == 42u && decoded_hdr.scheme == BITTENSOR_METAL_RPC_BTAUTH_SCHEME_ED25519 && decoded_hdr.has_receiver == BITTENSOR_METAL_FALSE);
      const BittensorMetalRpcBtauthVerifyRequest verify_req = {
          BITTENSOR_METAL_LIT("POST"), BITTENSOR_METAL_LIT("/v1/ping"),
          BITTENSOR_METAL_LIT("body"), BITTENSOR_METAL_LIT(SENDER),
          BITTENSOR_METAL_RPC_BTAUTH_SCHEME_ED25519, BITTENSOR_METAL_RPC_BTAUTH_RECEIVER_OPTIONAL};
      OK(bittensor_metal_rpc_btauth_request_verify(&verify_req, &decoded_hdr, (BittensorMetalScratch){verify_scratch, sizeof(verify_scratch)}, &scratch_req));
      CHECK(scratch_req == payload_len);
    }
    {
      BittensorMetalSubtensorMasterSeed master;
      BittensorMetalSubtensorDerivedSeed gen0_seed;
      BittensorMetalEd25519Seed ed_seed;
      BittensorMetalEd25519PublicKey ed_pk;
      BittensorMetalSubtensorHashedCommitment init_commit;
      BittensorMetalAccountId32 hashed_acct;
      uint8_t sender_ss58[BITTENSOR_METAL_CRYPTO_SS58_MAX_BYTES];
      size_t sender_len = 0u;
      uint8_t payload_buf[256];
      size_t payload_len = 0u;
      uint8_t msg_scratch[512];
      BittensorMetalSubtensorHashedMessageEnvelope msg_env;
      BittensorMetalRpcBtauthHashedEnvelopeInput env_in;
      BittensorMetalRpcBtauthHashedSignature env_out;
      BittensorMetalAccountId32 env_acct;
      uint8_t headers_buf[768];
      size_t headers_len = 0u;
      uint8_t decoded_sig_buf[BITTENSOR_METAL_RPC_BTAUTH_HASHED_SIGNATURE_BYTES];
      BittensorMetalRpcBtauthDecodedHeaders decoded_hdr;
      uint8_t verify_scratch[768];
      size_t scratch_req = 0u;
      memset(master.bytes, 0x55, sizeof(master.bytes));
      OK(bittensor_metal_subtensor_hashed_v1_derive_seed(&master, BITTENSOR_METAL_SUBTENSOR_PROFILE_HASHED_ED25519, 0u, &gen0_seed));
      memcpy(ed_seed.bytes, gen0_seed.bytes, 32u);
      OK(bittensor_metal_crypto_ed25519_public_key_derive(&ed_seed, &ed_pk));
      OK(bittensor_metal_subtensor_hashed_v1_commitment(BITTENSOR_METAL_SUBTENSOR_PROFILE_HASHED_ED25519, ed_pk.bytes, &init_commit));
      OK(bittensor_metal_subtensor_hashed_v1_account_id(BITTENSOR_METAL_SUBTENSOR_PROFILE_HASHED_ED25519, &init_commit, &hashed_acct));
      OK(bittensor_metal_crypto_ss58_encode(&hashed_acct, 42u, BITTENSOR_METAL_BUF(sender_ss58), &sender_len));
      const BittensorMetalRpcBtauthRequest hashed_req = {
          BITTENSOR_METAL_LIT("POST"), BITTENSOR_METAL_LIT("/v1/hashed"),
          BITTENSOR_METAL_LIT("hello"), 99u,
          BITTENSOR_METAL_SLICE(sender_ss58, sender_len), NULL};
      OK(bittensor_metal_rpc_btauth_payload_hashed_ed25519_encode(&hashed_req, BITTENSOR_METAL_BUF(payload_buf), &payload_len));
      OK(bittensor_metal_subtensor_hashed_message_sign_ed25519(&master, 1u, BITTENSOR_METAL_SLICE(payload_buf, payload_len), (BittensorMetalScratch){msg_scratch, sizeof(msg_scratch)}, &msg_env));
      env_in.generation = 1u;
      env_in.initial_commitment = init_commit;
      memcpy(env_in.public_key, ed_pk.bytes, 32u);
      memcpy(env_in.signature, msg_env.bytes + 74u, 64u);
      env_in.scheme = BITTENSOR_METAL_RPC_BTAUTH_SCHEME_HASHED_ED25519;
      env_in.reserved = 0u;
      OK(bittensor_metal_rpc_btauth_hashed_envelope_encode(&env_in, &env_out, &env_acct));
      CHECK(memcmp(env_out.bytes, msg_env.bytes, sizeof(env_out.bytes)) == 0);
      CHECK(memcmp(env_acct.bytes, hashed_acct.bytes, 32u) == 0);
      OK(bittensor_metal_rpc_btauth_headers_hashed_ed25519_encode(99u, BITTENSOR_METAL_SLICE(sender_ss58, sender_len), NULL, &env_out, BITTENSOR_METAL_BUF(headers_buf), &headers_len));
      OK(bittensor_metal_rpc_btauth_headers_decode(BITTENSOR_METAL_SLICE(headers_buf, headers_len), BITTENSOR_METAL_BUF(decoded_sig_buf), &decoded_hdr));
      CHECK(decoded_hdr.scheme == BITTENSOR_METAL_RPC_BTAUTH_SCHEME_HASHED_ED25519 && decoded_hdr.signature.len == BITTENSOR_METAL_RPC_BTAUTH_HASHED_SIGNATURE_BYTES);
      const BittensorMetalRpcBtauthVerifyRequest verify_req = {
          BITTENSOR_METAL_LIT("POST"), BITTENSOR_METAL_LIT("/v1/hashed"),
          BITTENSOR_METAL_LIT("hello"), BITTENSOR_METAL_LIT(SENDER),
          BITTENSOR_METAL_RPC_BTAUTH_SCHEME_HASHED_ED25519, BITTENSOR_METAL_RPC_BTAUTH_RECEIVER_OPTIONAL};
      OK(bittensor_metal_rpc_btauth_request_verify(&verify_req, &decoded_hdr, (BittensorMetalScratch){verify_scratch, sizeof(verify_scratch)}, &scratch_req));
      CHECK(scratch_req > payload_len);
    }
  }
  {
    uint64_t index = UINT64_MAX;
    OK(bittensor_metal_rpc_system_account_next_index_result_decode(BITTENSOR_METAL_LIT("0"), &index));
    CHECK(index == 0u);
    const char expected[] = "{\"jsonrpc\":\"2.0\",\"id\":7,\"method\":\"system_accountNextIndex\",\"params\":[\"" SENDER "\"]}";
    OK(bittensor_metal_rpc_system_account_next_index_request_encode(BITTENSOR_METAL_LIT(SENDER),
        7u, BITTENSOR_METAL_BUF(output), &written));
    CHECK(written == sizeof(expected) - 1u && memcmp(output, expected, written) == 0);
  }
  return 0;
}
