#include "bittensor_metal.h"

#include <string.h>

int main(void) {
  if (bittensor_metal_shield_scratch_len() == 0u ||
      bittensor_metal_shield_scratch_align() == 0u ||
      bittensor_metal_timelock_scratch_len() == 0u ||
      bittensor_metal_timelock_scratch_align() == 0u ||
      bittensor_metal_timelock_decrypt_scratch_len() == 0u ||
      bittensor_metal_timelock_decrypt_scratch_align() == 0u ||
      bittensor_metal_timelock_pulse_scratch_len() == 0u ||
      bittensor_metal_timelock_pulse_scratch_align() == 0u ||
      bittensor_metal_metadata_workspace_align() == 0u ||
      bittensor_metal_metadata_proof_transaction_workspace_align() == 0u ||
      bittensor_metal_metadata_proof_value_workspace_align() == 0u ||
      bittensor_metal_shield_transaction_workspace_align() == 0u ||
      bittensor_metal_subtensor_signing_transaction_workspace_align() == 0u ||
      bittensor_metal_subtensor_weights_derive_scratch_len() == 0u ||
      sizeof(BittensorMetalValueCursor) == 0u || sizeof(BittensorMetalExtrinsicCursor) == 0u) {
    return 1;
  }

  {
    const uint8_t address[] = "5GrwvaEF5zXb26Fz9rcQpDWS57CtERHpNehXCPcNoHGKutQY";
    const char expected[] = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"system_accountNextIndex\","
                            "\"params\":[\"5GrwvaEF5zXb26Fz9rcQpDWS57CtERHpNehXCPcNoHGKutQY\"]}";
    uint8_t request[sizeof(expected) - 1u];
    size_t written = 0u;
    uint64_t index = 0u;
    BittensorMetalStatus status = bittensor_metal_rpc_system_account_next_index_request_encode(
        (BittensorMetalSlice){address, sizeof(address) - 1u},
        UINT64_C(1),
        (BittensorMetalMutSlice){request, sizeof(request)},
        &written);
    if (status != BITTENSOR_METAL_STATUS_OK || written != sizeof(request) ||
        memcmp(request, expected, sizeof(request)) != 0) {
      return 2;
    }
    status = bittensor_metal_rpc_system_account_next_index_result_decode(
        (BittensorMetalSlice){(const uint8_t *)"42", 2u},
        &index);
    if (status != BITTENSOR_METAL_STATUS_OK || index != UINT64_C(42)) {
      return 3;
    }
  }

  {
    const char expected[] = "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"chain_getBlockHash\","
                            "\"params\":[null]}";
    uint8_t request[sizeof(expected) - 1u];
    size_t written = 0u;
    BittensorMetalStatus status = bittensor_metal_rpc_chain_get_block_hash_request_encode(
        NULL,
        UINT64_C(2),
        (BittensorMetalMutSlice){request, sizeof(request)},
        &written);
    if (status != BITTENSOR_METAL_STATUS_OK || written != sizeof(request) ||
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
    BittensorMetalStatus status = bittensor_metal_rpc_state_get_storage_request_encode(
        (BittensorMetalSlice){key, sizeof(key)},
        NULL,
        UINT64_C(3),
        (BittensorMetalMutSlice){request, sizeof(request)},
        &written);
    if (status != BITTENSOR_METAL_STATUS_OK || written != sizeof(request) ||
        memcmp(request, expected, sizeof(request)) != 0) {
      return 5;
    }
  }

  {
    const uint8_t first_key[] = {0xaau, 0xbbu};
    const uint8_t second_key[] = {0xccu};
    const BittensorMetalSlice keys[] = {
        {first_key, sizeof(first_key)},
        {second_key, sizeof(second_key)},
    };
    const char expected[] = "{\"jsonrpc\":\"2.0\",\"id\":4,\"method\":\"state_getReadProof\","
                            "\"params\":[[\"0xaabb\",\"0xcc\"],null]}";
    uint8_t request[sizeof(expected) - 1u];
    size_t written = 0u;
    BittensorMetalStatus status = bittensor_metal_rpc_state_get_read_proof_request_encode(
        (BittensorMetalSliceSlice){keys, sizeof(keys) / sizeof(keys[0])},
        NULL,
        UINT64_C(4),
        (BittensorMetalMutSlice){request, sizeof(request)},
        &written);
    if (status != BITTENSOR_METAL_STATUS_OK || written != sizeof(request) ||
        memcmp(request, expected, sizeof(request)) != 0) {
      return 6;
    }
  }

  {
    const char json[] = "{\"code\":-32601,\"message\":\"method not found\"}";
    const char malformed[] = "{\"code\":-32601}";
    BittensorMetalRpcError error = {0};
    BittensorMetalStatus status = bittensor_metal_rpc_error_result_decode(
        (BittensorMetalSlice){(const uint8_t *)json, sizeof(json) - 1u},
        &error);
    if (status != BITTENSOR_METAL_STATUS_OK || error.code != INT64_C(-32601) ||
        error.message.len != sizeof("method not found") - 1u ||
        memcmp(error.message.ptr, "method not found", error.message.len) != 0) {
      return 7;
    }
    error.code = INT64_C(0x5a);
    error.message = (BittensorMetalSlice){NULL, SIZE_MAX};
    status = bittensor_metal_rpc_error_result_decode(
        (BittensorMetalSlice){(const uint8_t *)malformed, sizeof(malformed) - 1u},
        &error);
    if (status != BITTENSOR_METAL_STATUS_RPC_RESULT_MALFORMED || error.code != INT64_C(0x5a) ||
        error.message.ptr != NULL || error.message.len != SIZE_MAX) {
      return 8;
    }
  }

  {
    const uint8_t malformed_proof[] = {0u};
    size_t required = SIZE_MAX;
    BittensorMetalMetadataProofTransaction *transaction =
        (BittensorMetalMetadataProofTransaction *)(uintptr_t)8u;
    const BittensorMetalStatus status = bittensor_metal_metadata_proof_transaction_init(
        (BittensorMetalSlice){malformed_proof, sizeof(malformed_proof)},
        (BittensorMetalSlice){NULL, 0u},
        (BittensorMetalSlice){NULL, 0u},
        (BittensorMetalSlice){NULL, 0u},
        (BittensorMetalMutSlice){NULL, 0u},
        &required,
        &transaction);
    if (status != BITTENSOR_METAL_STATUS_METADATA_MALFORMED || required != SIZE_MAX ||
        transaction != (BittensorMetalMetadataProofTransaction *)(uintptr_t)8u) {
      return 9;
    }
  }

  return 0;
}
