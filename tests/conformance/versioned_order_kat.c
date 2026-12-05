#include "c_api_kat.h"
#include "c_fixtures.h"
#include <stdlib.h>

int versioned_order_kat(const BittensorMetalMetadata *metadata) {
  BITTENSOR_METAL_ALIGN(8) uint8_t workspace[65536];
  BITTENSOR_METAL_ALIGN(BITTENSOR_METAL_SUBTENSOR_VERSIONED_ORDER_ALIGNMENT)
  uint8_t order_workspace[BITTENSOR_METAL_SUBTENSOR_VERSIONED_ORDER_BYTES];
  uint8_t envelope[16384], digest[32], output[1024], message[1024];
  size_t scratch_size = 0u, required = 0u, envelope_len = 0u, written = 0u, message_len = 0u;
  OK(bittensor_metal_metadata_proof_encode_scratch_size(metadata, &scratch_size));
  uint8_t *scratch = malloc(scratch_size);
  CHECK(scratch != NULL);
  for (size_t i = 0u; i < sizeof(order_fixtures) / sizeof(order_fixtures[0]); ++i) {
    const OrderFixture *row = &order_fixtures[i];
    uint8_t *encoded = malloc(row->encoded.len);
    CHECK(encoded != NULL);
    memcpy(encoded, row->encoded.ptr, row->encoded.len);
    BittensorMetalAccountId32 signer;
    memcpy(signer.bytes, row->signer.ptr, 32u);
    const BittensorMetalMetadataProofTypeInput proof_type_input = {
        394u, row->encoded, 9u, BITTENSOR_METAL_LIT("TAO")};
    OK(bittensor_metal_metadata_proof_value_encode(metadata, &proof_type_input,
        (BittensorMetalScratch){scratch, scratch_size}, &required, BITTENSOR_METAL_BUF(envelope), &envelope_len, digest));
    CHECK(memcmp(digest, metadata_digest, 32u) == 0);
    for (uint8_t form = 0u; form < 3u; ++form) {
      const BittensorMetalSlice payloads[3] = {row->encoded, row->wrapped, row->readable_payload};
      const BittensorMetalSlice messages[3] = {row->encoded, row->wrapped, row->readable_message};
      BittensorMetalMetadataProofValueCursor *value = NULL;
      BittensorMetalSubtensorVersionedOrder *order = NULL;
      BittensorMetalSubtensorVersionedOrderSigningForm returned_form = 255u;
      BittensorMetalSubtensorVersionedOrderValueCursor cursor;
      BittensorMetalCursorNode node;
      BittensorMetalBool has_value = 0u;
      BittensorMetalH256 returned_digest;
      OK(bittensor_metal_metadata_proof_value_init(BITTENSOR_METAL_SLICE(envelope, envelope_len),
          BITTENSOR_METAL_SLICE(encoded, row->encoded.len), BITTENSOR_METAL_BUF(workspace), &required, &value));
      if (form == 0u) {
        BittensorMetalAccountId32 wrong_signer = signer;
        wrong_signer.bytes[0] ^= 1u;
        memset(order_workspace, 0xa5, sizeof(order_workspace));
        CHECK(bittensor_metal_subtensor_versioned_order_init(value, &wrong_signer, form, BITTENSOR_METAL_BUF(order_workspace), &order) == BITTENSOR_METAL_STATUS_SUBTENSOR_VERSIONED_ORDER_SIGNER_MISMATCH);
        CHECK(order == NULL);
        for (size_t j = 0u; j < sizeof(order_workspace); ++j) CHECK(order_workspace[j] == 0xa5u);
        CHECK(bittensor_metal_subtensor_versioned_order_init(value, &signer, 255u, BITTENSOR_METAL_BUF(order_workspace), &order) == BITTENSOR_METAL_STATUS_INVALID_ARGUMENT);
        CHECK(order == NULL);
        for (size_t j = 0u; j < sizeof(order_workspace); ++j) CHECK(order_workspace[j] == 0xa5u);
        OK(bittensor_metal_metadata_proof_value_digest(value, &returned_digest));
        CHECK(memcmp(returned_digest.bytes, metadata_digest, 32u) == 0);
      }
      OK(bittensor_metal_subtensor_versioned_order_init(value, &signer, form, BITTENSOR_METAL_BUF(order_workspace), &order));
      uint8_t *const backings[] = {workspace, envelope, encoded, order_workspace};
      for (size_t j = 0u; j < sizeof(backings) / sizeof(backings[0]); ++j) {
        const uint8_t before = backings[j][0];
        const BittensorMetalStatus status = bittensor_metal_subtensor_versioned_order_signing_form(order, backings[j]);
        if (status != BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES)
          fprintf(stderr, "order retained backing %zu: expected overlap 2, got %u\n", j, (unsigned)status);
        CHECK(status == BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES);
        CHECK(backings[j][0] == before);
      }
      OK(bittensor_metal_subtensor_versioned_order_signing_form(order, &returned_form));
      CHECK(returned_form == form);
      CHECK(bittensor_metal_subtensor_versioned_order_signing_payload_encode(order, (BittensorMetalMutSlice){NULL, 0u}, &written) == BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL);
      CHECK(written == payloads[form].len);
      OK(bittensor_metal_subtensor_versioned_order_signing_payload_encode(order, BITTENSOR_METAL_BUF(output), &written));
      CHECK(written == payloads[form].len && memcmp(output, payloads[form].ptr, written) == 0);
      CHECK(bittensor_metal_subtensor_versioned_order_signing_message_encode(order, (BittensorMetalMutSlice){NULL, 0u}, &message_len) == BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL);
      CHECK(message_len == messages[form].len);
      OK(bittensor_metal_subtensor_versioned_order_signing_message_encode(order, BITTENSOR_METAL_BUF(message), &message_len));
      CHECK(message_len == messages[form].len && memcmp(message, messages[form].ptr, message_len) == 0);
      OK(bittensor_metal_subtensor_versioned_order_value_cursor_init(order, &cursor));
      if (i == 0u && form == 0u) {
        BittensorMetalSubtensorVersionedOrderValueCursor forged = {0};
        BittensorMetalCursorNode staged, before_node;
        BittensorMetalBool present = 0xa5u, done = 0xa5u, skipped = 0xa5u;
        size_t count = 0xa5u;
        memcpy(forged.storage, cursor.storage, sizeof(uint32_t));
        const BittensorMetalSubtensorVersionedOrderValueCursor before = forged;
        memset(&staged, 0xa5, sizeof(staged));
        memcpy(&before_node, &staged, sizeof(staged));
        CHECK(bittensor_metal_subtensor_versioned_order_value_cursor_next(&forged, &staged, &present) == BITTENSOR_METAL_STATUS_INVALID_ARGUMENT);
        CHECK(present == 0xa5u && memcmp(&staged, &before_node, sizeof(staged)) == 0);
        CHECK(bittensor_metal_subtensor_versioned_order_value_cursor_next_many(&forged, (BittensorMetalCursorNodeMutSlice){&staged, 1u}, &count, &done) == BITTENSOR_METAL_STATUS_INVALID_ARGUMENT);
        CHECK(count == 0xa5u && done == 0xa5u && memcmp(&staged, &before_node, sizeof(staged)) == 0);
        CHECK(bittensor_metal_subtensor_versioned_order_value_cursor_skip(&forged, &skipped) == BITTENSOR_METAL_STATUS_INVALID_ARGUMENT);
        CHECK(skipped == 0xa5u && memcmp(&forged, &before, sizeof(forged)) == 0);
      }
      {
        BittensorMetalSubtensorVersionedOrderValueCursor grammar = cursor;
        BittensorMetalCursorNode grammar_node;
        BittensorMetalBool grammar_present = 0u;
        size_t grammar_nodes = 0u;
        do {
          OK(bittensor_metal_subtensor_versioned_order_value_cursor_next(&grammar, &grammar_node, &grammar_present));
          if (grammar_present != 0u) {
            CHECK(grammar_node.value.kind != BITTENSOR_METAL_VALUE_KIND_BIT_SEQUENCE);
            ++grammar_nodes;
          }
        } while (grammar_present != 0u);
        CHECK(grammar_nodes != 0u);
      }

      OK(bittensor_metal_subtensor_versioned_order_value_cursor_next(&cursor, &node, &has_value));
      CHECK(has_value == 1u && node.value.kind == BITTENSOR_METAL_VALUE_KIND_VARIANT && node.encoded.len == 1u && node.encoded.ptr[0] == row->encoded.ptr[0]);
      BittensorMetalSubtensorVersionedOrderValueCursor copied = cursor;
      {
        BITTENSOR_METAL_ALIGN(8) BittensorMetalSubtensorVersionedOrderValueCursor batch = cursor, skipped_cursor = cursor, single = cursor;
        BittensorMetalCursorNode nodes[1], expected_node;
        BittensorMetalBool done = 0xa5u, skipped = 0xa5u;
        size_t count = 0xa5u;
        memset(nodes, 0xa5, sizeof(nodes));
        CHECK(bittensor_metal_metadata_value_cursor_next((BittensorMetalValueCursor *)(void *)&batch, &expected_node, &has_value) == BITTENSOR_METAL_STATUS_INVALID_ARGUMENT);
        CHECK(bittensor_metal_subtensor_versioned_order_value_cursor_next_many(&batch, (BittensorMetalCursorNodeMutSlice){NULL, 0u}, &count, &done) == BITTENSOR_METAL_STATUS_INVALID_ARGUMENT);
        CHECK(count == 0xa5u && done == 0xa5u && memcmp(&batch, &cursor, sizeof(cursor)) == 0);
        CHECK(bittensor_metal_subtensor_versioned_order_value_cursor_next(&batch, (BittensorMetalCursorNode *)(void *)&batch, &has_value) == BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES);
        CHECK(memcmp(&batch, &cursor, sizeof(cursor)) == 0);
        CHECK(bittensor_metal_subtensor_versioned_order_value_cursor_next(&batch, (BittensorMetalCursorNode *)(void *)order_workspace, &has_value) == BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES);
        CHECK(memcmp(&batch, &cursor, sizeof(cursor)) == 0);
        OK(bittensor_metal_subtensor_versioned_order_value_cursor_next_many(&batch, (BittensorMetalCursorNodeMutSlice){nodes, 1u}, &count, &done));
        CHECK(count == 1u && done == 0u);
        OK(bittensor_metal_subtensor_versioned_order_value_cursor_next(&single, &expected_node, &has_value));
        CHECK(has_value == 1u && memcmp(nodes, &expected_node, sizeof(expected_node)) == 0);
        OK(bittensor_metal_subtensor_versioned_order_value_cursor_skip(&skipped_cursor, &skipped));
        CHECK(skipped == 1u);
      }
      uint8_t multisignature[BITTENSOR_METAL_SUBTENSOR_VERSIONED_ORDER_MULTISIGNATURE_ENCODED_BYTES + 1u];
      memset(multisignature, 0xa5, sizeof(multisignature));
      if (i == 2u) {
        BittensorMetalSr25519MiniSecret secret;
        BittensorMetalSr25519Keypair keypair;
        BittensorMetalSr25519Signature signature;
        const BittensorMetalSr25519SigningEntropy entropy = {{7u}};
        const BittensorMetalSr25519SignInput input = {BITTENSOR_METAL_LIT("substrate"), BITTENSOR_METAL_SLICE(message, message_len)};
        memset(secret.bytes, 1, sizeof(secret.bytes));
        OK(bittensor_metal_crypto_sr25519_keypair_from_mini_secret(&secret, &keypair));
        OK(bittensor_metal_crypto_sr25519_sign(&keypair, &input, &entropy, &signature));
        OK(bittensor_metal_subtensor_versioned_order_multisignature_sr25519_encode(order, &signature, multisignature));
        CHECK(multisignature[0] == 1u && memcmp(multisignature + 1, signature.bytes, 64u) == 0);
      } else if (form == 2u || i == 0u) {
        BittensorMetalEd25519Signature signature;
        if (form == 2u) {
          CHECK(row->readable_ed25519_signature.len == 64u);
          memcpy(signature.bytes, row->readable_ed25519_signature.ptr, 64u);
        } else {
          BittensorMetalEd25519Seed seed;
          for (uint8_t j = 0u; j < 32u; ++j) seed.bytes[j] = (uint8_t)(j + 1u);
          OK(bittensor_metal_crypto_ed25519_sign(&seed, BITTENSOR_METAL_SLICE(message, message_len), &signature));
        }
        BittensorMetalEd25519Signature invalid = signature;
        invalid.bytes[32] ^= 1u;
        CHECK(bittensor_metal_subtensor_versioned_order_multisignature_ed25519_encode(order, &invalid, multisignature) == BITTENSOR_METAL_STATUS_CRYPTO_VERIFICATION_FAILED);
        for (size_t j = 0u; j < sizeof(multisignature); ++j) CHECK(multisignature[j] == 0xa5u);
        OK(bittensor_metal_subtensor_versioned_order_multisignature_ed25519_encode(order, &signature, multisignature));
        CHECK(multisignature[0] == 0u && memcmp(multisignature + 1, signature.bytes, 64u) == 0);
      } else {
        continue;
      }
      CHECK(multisignature[65] == 0xa5u);
      CHECK(bittensor_metal_subtensor_versioned_order_signing_form(order, &returned_form) == BITTENSOR_METAL_STATUS_CONSUMED);
      CHECK(bittensor_metal_subtensor_versioned_order_value_cursor_next(&cursor, &node, &has_value) == BITTENSOR_METAL_STATUS_CONSUMED);
      CHECK(bittensor_metal_subtensor_versioned_order_value_cursor_next(&copied, &node, &has_value) == BITTENSOR_METAL_STATUS_CONSUMED);
      CHECK(bittensor_metal_metadata_proof_value_digest(value, &returned_digest) == BITTENSOR_METAL_STATUS_CONSUMED);
      {
        BittensorMetalCursorNode staged;
        BittensorMetalBool done = 0xa5u, skipped = 0xa5u;
        size_t count = 0xa5u;
        BittensorMetalSubtensorVersionedOrderValueCursor unchanged = copied;
        memset(&staged, 0xa5, sizeof(staged));
        CHECK(bittensor_metal_subtensor_versioned_order_value_cursor_next_many(&copied, (BittensorMetalCursorNodeMutSlice){&staged, 1u}, &count, &done) == BITTENSOR_METAL_STATUS_CONSUMED);
        CHECK(bittensor_metal_subtensor_versioned_order_value_cursor_skip(&copied, &skipped) == BITTENSOR_METAL_STATUS_CONSUMED);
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
