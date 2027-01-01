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

  {
    /* Light-client & ML-DSA-87 C11 smoke checks. */
    if (bt_crypto_mldsa87_verify_scratch_len() != 9216u ||
        bt_crypto_mldsa87_verify_scratch_align() != 4u ||
        bt_runtime_grandpa_workspace_align() != 1u ||
        bt_subtensor_grandpa_scratch_len() != 9216u ||
        bt_subtensor_grandpa_scratch_align() != 4u ||
        bt_subtensor_grandpa_workspace_align() != 1u ||
        sizeof(BtRuntimeDigestCursor) != 40u) {
      return 10;
    }
    BtMlDsa87PublicKey pk;
    BtMlDsa87Tr tr;
    BtMlDsa87Mu mu;
    BtMlDsa87Signature sig;
    BT_ALIGN(4) uint8_t ml87_scratch[9216];
    memset(&pk, 0x11, sizeof(pk));
    memset(&sig, 0, sizeof(sig));
    if (bt_crypto_mldsa87_compute_tr(&pk, &tr) != BT_STATUS_OK ||
        bt_crypto_mldsa87_compute_mu(
            &tr,
            (BtSlice){(const uint8_t *)BT_SUBTENSOR_GRANDPA_CONTEXT,
                      BT_SUBTENSOR_GRANDPA_CONTEXT_BYTES},
            (BtSlice){(const uint8_t *)"msg", 3u},
            &mu) != BT_STATUS_OK ||
        bt_crypto_mldsa87_verify_mu(
            &sig, &pk, &mu, (BtScratch){ml87_scratch, sizeof(ml87_scratch)}) !=
            BT_STATUS_CRYPTO_VERIFICATION_FAILED) {
      return 11;
    }
  }

  {
    /* Header decode, hash, digest cursor, extrinsics_root, and GRANDPA workspace sizing. */
    uint8_t header[109];
    size_t pos = 0u;
    memset(header + pos, 0x11, 32u); pos += 32u;
    header[pos++] = (uint8_t)(7u << 2);
    memset(header + pos, 0x22, 32u); pos += 32u;
    memset(header + pos, 0x33, 32u); pos += 32u;
    header[pos++] = (uint8_t)(1u << 2);
    header[pos++] = BT_RUNTIME_DIGEST_CONSENSUS;
    memcpy(header + pos, "FRNK", 4u); pos += 4u;
    header[pos++] = (uint8_t)(3u << 2);
    memcpy(header + pos, "abc", 3u); pos += 3u;

    BtRuntimeHeaderView view;
    BtH256 hdr_hash;
    BtRuntimeDigestCursor cursor;
    BtRuntimeDigestItem item;
    BtBool present = BT_BOOL_FALSE;
    if (bt_runtime_header_decode((BtSlice){header, pos}, &view) != BT_STATUS_OK ||
        view.number != 7u || view.digest_count != 1u ||
        bt_runtime_header_hash((BtSlice){header, pos}, &hdr_hash) != BT_STATUS_OK ||
        bt_runtime_header_digest_cursor_init((BtSlice){header, pos}, &cursor) != BT_STATUS_OK ||
        bt_runtime_digest_cursor_next(&cursor, &item, &present) != BT_STATUS_OK ||
        present != BT_BOOL_TRUE || item.kind != BT_RUNTIME_DIGEST_CONSENSUS ||
        memcmp(item.engine_id, "FRNK", 4u) != 0 || item.data.len != 3u ||
        memcmp(item.data.ptr, "abc", 3u) != 0 ||
        bt_runtime_digest_cursor_next(&cursor, &item, &present) != BT_STATUS_OK ||
        present != BT_BOOL_FALSE) {
      return 12;
    }

    const uint8_t ext[] = {0x01u, 0x02u, 0x03u};
    const BtSlice exts[] = {{ext, sizeof(ext)}};
    BtH256 ext_root;
    if (bt_runtime_extrinsics_root_compute(
            (BtSliceSlice){exts, 1u}, BT_RUNTIME_STATE_VERSION_V1, &ext_root) != BT_STATUS_OK ||
        bt_runtime_extrinsics_root_verify(
            &ext_root, (BtSliceSlice){exts, 1u}, BT_RUNTIME_STATE_VERSION_V1) != BT_STATUS_OK) {
      return 13;
    }

    size_t idx_ws = 0u;
    size_t grandpa_ws = 0u;
    size_t subtensor_ws = 0u;
    if (bt_metadata_proof_index_workspace_len(4u, &idx_ws) != BT_STATUS_OK || idx_ws == 0u ||
        bt_runtime_grandpa_workspace_len(4u, 2u, &grandpa_ws) != BT_STATUS_OK ||
        bt_subtensor_grandpa_workspace_len(4u, 2u, &subtensor_ws) != BT_STATUS_OK ||
        grandpa_ws != subtensor_ws || grandpa_ws == 0u) {
      return 14;
    }
  }

  return 0;
}
