#include "c_api_kat.h"
#include "c_fixtures.h"
#include <stdlib.h>

int versioned_order_kat(const BtMetadata *metadata) {
  BT_ALIGN(8) uint8_t workspace[65536];
  BT_ALIGN(BT_SUBTENSOR_VERSIONED_ORDER_ALIGNMENT)
  uint8_t order_workspace[BT_SUBTENSOR_VERSIONED_ORDER_BYTES];
  uint8_t envelope[16384], digest[32], output[1024], message[1024];
  size_t scratch_size = 0u, required = 0u, envelope_len = 0u, written = 0u, message_len = 0u;
  OK(bt_metadata_proof_encode_scratch_size(metadata, &scratch_size));
  uint8_t *scratch = malloc(scratch_size);
  CHECK(scratch != NULL);
  for (size_t i = 0u; i < sizeof(order_fixtures) / sizeof(order_fixtures[0]); ++i) {
    const OrderFixture *row = &order_fixtures[i];
    uint8_t *encoded = malloc(row->encoded.len);
    CHECK(encoded != NULL);
    memcpy(encoded, row->encoded.ptr, row->encoded.len);
    BtAccountId32 signer;
    memcpy(signer.bytes, row->signer.ptr, 32u);
    const BtMetadataProofTypeInput proof_type_input = {
        394u, row->encoded, 9u, BT_LIT("TAO")};
    OK(bt_metadata_proof_value_encode(metadata, &proof_type_input,
        (BtScratch){scratch, scratch_size}, &required, BT_MUT_ARRAY(envelope), &envelope_len, digest));
    CHECK(memcmp(digest, metadata_digest, 32u) == 0);
    for (uint8_t form = 0u; form < 3u; ++form) {
      const BtSlice payloads[3] = {row->encoded, row->wrapped, row->readable_payload};
      const BtSlice messages[3] = {row->encoded, row->wrapped, row->readable_message};
      BtMetadataProofValue *value = NULL;
      BtSubtensorVersionedOrder *order = NULL;
      BtSubtensorVersionedOrderSigningForm returned_form = 255u;
      BtValueCursor cursor;
      BtCursorNode node;
      BtBool has_value = 0u;
      BtH256 returned_digest;
      OK(bt_metadata_proof_value_init(BT_SLICE(envelope, envelope_len),
          BT_SLICE(encoded, row->encoded.len), BT_MUT_ARRAY(workspace), &required, &value));
      if (form == 0u) {
        BtAccountId32 wrong_signer = signer;
        wrong_signer.bytes[0] ^= 1u;
        memset(order_workspace, 0xa5, sizeof(order_workspace));
        CHECK(bt_subtensor_versioned_order_init(value, &wrong_signer, form, BT_MUT_ARRAY(order_workspace), &order) == BT_STATUS_SUBTENSOR_VERSIONED_ORDER_SIGNER_MISMATCH);
        CHECK(order == NULL);
        for (size_t j = 0u; j < sizeof(order_workspace); ++j) CHECK(order_workspace[j] == 0xa5u);
        CHECK(bt_subtensor_versioned_order_init(value, &signer, 255u, BT_MUT_ARRAY(order_workspace), &order) == BT_STATUS_INVALID_ARGUMENT);
        CHECK(order == NULL);
        for (size_t j = 0u; j < sizeof(order_workspace); ++j) CHECK(order_workspace[j] == 0xa5u);
        OK(bt_metadata_proof_value_digest(value, &returned_digest));
        CHECK(memcmp(returned_digest.bytes, metadata_digest, 32u) == 0);
      }
      OK(bt_subtensor_versioned_order_init(value, &signer, form, BT_MUT_ARRAY(order_workspace), &order));
      uint8_t *const backings[] = {workspace, envelope, encoded, order_workspace};
      for (size_t j = 0u; j < sizeof(backings) / sizeof(backings[0]); ++j) {
        const uint8_t before = backings[j][0];
        const BtStatus status = bt_subtensor_versioned_order_signing_form(order, backings[j]);
        if (status != BT_STATUS_OVERLAPPING_RANGES)
          fprintf(stderr, "order retained backing %zu: expected overlap 2, got %u\n", j, (unsigned)status);
        CHECK(status == BT_STATUS_OVERLAPPING_RANGES);
        CHECK(backings[j][0] == before);
      }
      OK(bt_subtensor_versioned_order_signing_form(order, &returned_form));
      CHECK(returned_form == form);
      CHECK(bt_subtensor_versioned_order_signing_payload_encode(order, (BtMutSlice){NULL, 0u}, &written) == BT_STATUS_OUTPUT_TOO_SMALL);
      CHECK(written == payloads[form].len);
      OK(bt_subtensor_versioned_order_signing_payload_encode(order, BT_MUT_ARRAY(output), &written));
      CHECK(written == payloads[form].len && memcmp(output, payloads[form].ptr, written) == 0);
      CHECK(bt_subtensor_versioned_order_signing_message_encode(order, (BtMutSlice){NULL, 0u}, &message_len) == BT_STATUS_OUTPUT_TOO_SMALL);
      CHECK(message_len == messages[form].len);
      OK(bt_subtensor_versioned_order_signing_message_encode(order, BT_MUT_ARRAY(message), &message_len));
      CHECK(message_len == messages[form].len && memcmp(message, messages[form].ptr, message_len) == 0);
      OK(bt_subtensor_versioned_order_value_cursor_init(order, &cursor));
      if (i == 0u && form == 0u) {
        BtValueCursor forged = {0};
        BtCursorNode staged, before_node;
        BtBool present = 0xa5u, done = 0xa5u, skipped = 0xa5u;
        size_t count = 0xa5u;
        memcpy(forged.storage, cursor.storage, sizeof(uint32_t));
        const BtValueCursor before = forged;
        memset(&staged, 0xa5, sizeof(staged));
        memcpy(&before_node, &staged, sizeof(staged));
        CHECK(bt_value_cursor_next(&forged, &staged, &present) == BT_STATUS_INVALID_ARGUMENT);
        CHECK(present == 0xa5u && memcmp(&staged, &before_node, sizeof(staged)) == 0);
        CHECK(bt_value_cursor_next_many(&forged, (BtCursorNodeMutSlice){&staged, 1u}, &count, &done) == BT_STATUS_INVALID_ARGUMENT);
        CHECK(count == 0xa5u && done == 0xa5u && memcmp(&staged, &before_node, sizeof(staged)) == 0);
        CHECK(bt_value_cursor_skip(&forged, &skipped) == BT_STATUS_INVALID_ARGUMENT);
        CHECK(skipped == 0xa5u && memcmp(&forged, &before, sizeof(forged)) == 0);
      }
      {
        BtValueCursor grammar = cursor;
        BtCursorNode grammar_node;
        BtBool grammar_present = 0u;
        size_t grammar_nodes = 0u;
        do {
          OK(bt_value_cursor_next(&grammar, &grammar_node, &grammar_present));
          if (grammar_present != 0u) {
            CHECK(grammar_node.value.kind != BT_VALUE_KIND_BIT_SEQUENCE);
            ++grammar_nodes;
          }
        } while (grammar_present != 0u);
        CHECK(grammar_nodes != 0u);
      }

      OK(bt_value_cursor_next(&cursor, &node, &has_value));
      CHECK(has_value == 1u && node.value.kind == BT_VALUE_KIND_VARIANT && node.encoded.len == 1u && node.encoded.ptr[0] == row->encoded.ptr[0]);
      BtValueCursor copied = cursor;
      {
        BT_ALIGN(8) BtValueCursor batch = cursor, skipped_cursor = cursor, single = cursor;
        BtCursorNode nodes[1], expected_node;
        BtBool done = 0xa5u, skipped = 0xa5u;
        size_t count = 0xa5u;
        memset(nodes, 0xa5, sizeof(nodes));
        CHECK(bt_value_cursor_next_many(&batch, (BtCursorNodeMutSlice){NULL, 0u}, &count, &done) == BT_STATUS_INVALID_ARGUMENT);
        CHECK(count == 0xa5u && done == 0xa5u && memcmp(&batch, &cursor, sizeof(cursor)) == 0);
        CHECK(bt_value_cursor_next(&batch, (BtCursorNode *)(void *)&batch, &has_value) == BT_STATUS_OVERLAPPING_RANGES);
        CHECK(memcmp(&batch, &cursor, sizeof(cursor)) == 0);
        CHECK(bt_value_cursor_next(&batch, (BtCursorNode *)(void *)order_workspace, &has_value) == BT_STATUS_OVERLAPPING_RANGES);
        CHECK(memcmp(&batch, &cursor, sizeof(cursor)) == 0);
        OK(bt_value_cursor_next_many(&batch, (BtCursorNodeMutSlice){nodes, 1u}, &count, &done));
        CHECK(count == 1u && done == 0u);
        OK(bt_value_cursor_next(&single, &expected_node, &has_value));
        CHECK(has_value == 1u && memcmp(nodes, &expected_node, sizeof(expected_node)) == 0);
        OK(bt_value_cursor_skip(&skipped_cursor, &skipped));
        CHECK(skipped == 1u);
      }
      uint8_t multisignature[BT_SUBTENSOR_VERSIONED_ORDER_MULTISIGNATURE_ENCODED_BYTES + 1u];
      memset(multisignature, 0xa5, sizeof(multisignature));
      if (i == 2u) {
        BtSr25519MiniSecret secret;
        BtSr25519Keypair keypair;
        BtSr25519Signature signature;
        const BtSr25519SigningEntropy entropy = {{7u}};
        const BtSr25519SignInput input = {BT_LIT("substrate"), BT_SLICE(message, message_len)};
        memset(secret.bytes, 1, sizeof(secret.bytes));
        OK(bt_crypto_sr25519_keypair_from_mini_secret(&secret, &keypair));
        OK(bt_crypto_sr25519_sign(&keypair, &input, &entropy, &signature));
        OK(bt_subtensor_versioned_order_multisignature_sr25519_encode(order, &signature, multisignature));
        CHECK(multisignature[0] == 1u && memcmp(multisignature + 1, signature.bytes, 64u) == 0);
      } else if (form == 2u || i == 0u) {
        BtEd25519Signature signature;
        if (form == 2u) {
          CHECK(row->readable_ed25519_signature.len == 64u);
          memcpy(signature.bytes, row->readable_ed25519_signature.ptr, 64u);
        } else {
          BtEd25519Seed seed;
          for (uint8_t j = 0u; j < 32u; ++j) seed.bytes[j] = (uint8_t)(j + 1u);
          OK(bt_crypto_ed25519_sign(&seed, BT_SLICE(message, message_len), &signature));
        }
        BtEd25519Signature invalid = signature;
        invalid.bytes[32] ^= 1u;
        CHECK(bt_subtensor_versioned_order_multisignature_ed25519_encode(order, &invalid, multisignature) == BT_STATUS_CRYPTO_VERIFICATION_FAILED);
        for (size_t j = 0u; j < sizeof(multisignature); ++j) CHECK(multisignature[j] == 0xa5u);
        OK(bt_subtensor_versioned_order_multisignature_ed25519_encode(order, &signature, multisignature));
        CHECK(multisignature[0] == 0u && memcmp(multisignature + 1, signature.bytes, 64u) == 0);
      } else {
        continue;
      }
      CHECK(multisignature[65] == 0xa5u);
      CHECK(bt_subtensor_versioned_order_signing_form(order, &returned_form) == BT_STATUS_CONSUMED);
      CHECK(bt_value_cursor_next(&cursor, &node, &has_value) == BT_STATUS_CONSUMED);
      CHECK(bt_value_cursor_next(&copied, &node, &has_value) == BT_STATUS_CONSUMED);
      CHECK(bt_metadata_proof_value_digest(value, &returned_digest) == BT_STATUS_CONSUMED);
      {
        BtCursorNode staged;
        BtBool done = 0xa5u, skipped = 0xa5u;
        size_t count = 0xa5u;
        BtValueCursor unchanged = copied;
        memset(&staged, 0xa5, sizeof(staged));
        CHECK(bt_value_cursor_next_many(&copied, (BtCursorNodeMutSlice){&staged, 1u}, &count, &done) == BT_STATUS_CONSUMED);
        CHECK(bt_value_cursor_skip(&copied, &skipped) == BT_STATUS_CONSUMED);
        CHECK(count == 0xa5u && done == 0xa5u && skipped == 0xa5u && memcmp(&copied, &unchanged, sizeof(copied)) == 0);
        const uint8_t *staged_bytes = (const uint8_t *)&staged;
        for (size_t j = 0u; j < sizeof(staged); ++j) CHECK(staged_bytes[j] == 0xa5u);
      }
    }
    free(encoded);
  }
  free(scratch);
  return 0;
}
