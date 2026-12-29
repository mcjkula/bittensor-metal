#include "bittensor.h"

#include <string.h>

int main(void) {
  if (bt_shield_scratch_len() == 0u ||
      bt_shield_scratch_align() == 0u ||
      bt_timelock_scratch_len() == 0u ||
      bt_timelock_scratch_align() == 0u ||
      bt_timelock_decrypt_scratch_len() == 0u ||
      bt_timelock_decrypt_scratch_align() == 0u ||
      bt_timelock_pulse_scratch_len() == 0u ||
      bt_timelock_pulse_scratch_align() == 0u ||
      bt_metadata_workspace_align() == 0u ||
      bt_metadata_proof_transaction_workspace_align() == 0u ||
      bt_metadata_proof_value_workspace_align() == 0u ||
      bt_shield_transaction_workspace_align() == 0u ||
      bt_subtensor_signing_transaction_workspace_align() == 0u ||
      bt_subtensor_weights_derive_scratch_len() == 0u ||
      bt_subtensor_weights_derive_scratch_align() == 0u ||
      bt_subtensor_hashed_message_scratch_align() == 0u ||
      bt_version() == NULL ||
      bt_status_name(BT_STATUS_OK) == NULL ||
      sizeof(BtValueCursor) == 0u || sizeof(BtExtrinsicCursor) == 0u) {
    return 1;
  }

  {
    const uint8_t address[] = "5GrwvaEF5zXb26Fz9rcQpDWS57CtERHpNehXCPcNoHGKutQY";
    const char expected[] = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"system_accountNextIndex\","
                            "\"params\":[\"5GrwvaEF5zXb26Fz9rcQpDWS57CtERHpNehXCPcNoHGKutQY\"]}";
    uint8_t request[sizeof(expected) - 1u];
    size_t written = 0u;
    uint64_t index = 0u;
    BtStatus status = bt_rpc_system_account_next_index_request_encode(
        (BtSlice){address, sizeof(address) - 1u},
        UINT64_C(1),
        (BtMutSlice){request, sizeof(request)},
        &written);
    if (status != BT_STATUS_OK || written != sizeof(request) ||
        memcmp(request, expected, sizeof(request)) != 0) {
      return 2;
    }
    status = bt_rpc_system_account_next_index_result_decode(
        (BtSlice){(const uint8_t *)"42", 2u},
        &index);
    if (status != BT_STATUS_OK || index != UINT64_C(42)) {
      return 3;
    }
  }

  {
    const char expected[] = "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"chain_getBlockHash\","
                            "\"params\":[null]}";
    uint8_t request[sizeof(expected) - 1u];
    size_t written = 0u;
    BtStatus status = bt_rpc_chain_get_block_hash_request_encode(
        NULL,
        UINT64_C(2),
        (BtMutSlice){request, sizeof(request)},
        &written);
    if (status != BT_STATUS_OK || written != sizeof(request) ||
        memcmp(request, expected, sizeof(request)) != 0) {
      return 4;
    }
  }

  {
    const uint8_t key[] = {0xdeu, 0xadu};
    const char expected[] = "{\"jsonrpc\":\"2.0\",\"id\":3,\"method\":\"state_getStorage\","
                            "\"params\":[\"0xdead\",null]}";
    uint8_t request[sizeof(expected) - 1u];
    size_t written = 0u;
    BtStatus status = bt_rpc_state_get_storage_request_encode(
        (BtSlice){key, sizeof(key)},
        NULL,
        UINT64_C(3),
        (BtMutSlice){request, sizeof(request)},
        &written);
    if (status != BT_STATUS_OK || written != sizeof(request) ||
        memcmp(request, expected, sizeof(request)) != 0) {
      return 5;
    }
  }

  {
    const uint8_t first_key[] = {0xaau, 0xbbu};
    const uint8_t second_key[] = {0xccu};
    const BtSlice keys[] = {
        {first_key, sizeof(first_key)},
        {second_key, sizeof(second_key)},
    };
    const char expected[] = "{\"jsonrpc\":\"2.0\",\"id\":4,\"method\":\"state_getReadProof\","
                            "\"params\":[[\"0xaabb\",\"0xcc\"],null]}";
    uint8_t request[sizeof(expected) - 1u];
    size_t written = 0u;
    BtStatus status = bt_rpc_state_get_read_proof_request_encode(
        (BtSliceSlice){keys, sizeof(keys) / sizeof(keys[0])},
        NULL,
        UINT64_C(4),
        (BtMutSlice){request, sizeof(request)},
        &written);
    if (status != BT_STATUS_OK || written != sizeof(request) ||
        memcmp(request, expected, sizeof(request)) != 0) {
      return 6;
    }
  }

  {
    const char json[] = "{\"code\":-32601,\"message\":\"method not found\"}";
    const char malformed[] = "{\"code\":-32601}";
    BtRpcError error = {0};
    BtStatus status = bt_rpc_error_result_decode(
        (BtSlice){(const uint8_t *)json, sizeof(json) - 1u},
        &error);
    if (status != BT_STATUS_OK || error.code != INT64_C(-32601) ||
        error.message.len != sizeof("method not found") - 1u ||
        memcmp(error.message.ptr, "method not found", error.message.len) != 0) {
      return 7;
    }
    error.code = INT64_C(0x5a);
    error.message = (BtSlice){NULL, SIZE_MAX};
    status = bt_rpc_error_result_decode(
        (BtSlice){(const uint8_t *)malformed, sizeof(malformed) - 1u},
        &error);
    if (status != BT_STATUS_RPC_RESULT_MALFORMED || error.code != INT64_C(0x5a) ||
        error.message.ptr != NULL || error.message.len != SIZE_MAX) {
      return 8;
    }
  }

  {
    const uint8_t malformed_proof[] = {0u};
    size_t required = SIZE_MAX;
    BtMetadataProofTransaction *transaction =
        (BtMetadataProofTransaction *)(uintptr_t)8u;
    const BtStatus status = bt_metadata_proof_transaction_init(
        (BtSlice){malformed_proof, sizeof(malformed_proof)},
        (BtSlice){NULL, 0u},
        (BtSlice){NULL, 0u},
        (BtSlice){NULL, 0u},
        (BtMutSlice){NULL, 0u},
        &required,
        &transaction);
    if (status != BT_STATUS_METADATA_MALFORMED || required != SIZE_MAX ||
        transaction != (BtMetadataProofTransaction *)(uintptr_t)8u) {
      return 9;
    }
  }

  return 0;
}
