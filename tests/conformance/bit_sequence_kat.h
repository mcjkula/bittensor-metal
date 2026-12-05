#ifndef BIT_SEQUENCE_KAT_H
#define BIT_SEQUENCE_KAT_H
#include "c_api_kat.h"
#ifdef __cplusplus
extern "C" {
#endif
#include "c_fixtures.h"
#ifdef __cplusplus
}
#endif
#include <stdlib.h>

static int bit_sequence_node_check(const BitSequenceFixture *row,
    const BittensorMetalCursorNode *node, BittensorMetalSlice encoded) {
  CHECK(node->value.kind == BITTENSOR_METAL_VALUE_KIND_BIT_SEQUENCE);
  CHECK(node->value.child_count == 0u);
  const BittensorMetalBitSequenceFormat format = node->value.bit_sequence_format;
  const BittensorMetalBitSequence bits = node->value.primitive_value.bit_sequence;
  CHECK(format.store == row->format.store && format.order == row->format.order);
  CHECK(bits.bit_len == row->bit_len && bits.bytes.len == row->storage.len);
  CHECK(node->encoded.len == encoded.len && memcmp(node->encoded.ptr, encoded.ptr, encoded.len) == 0);
  if (bits.bytes.len != 0u) {
    CHECK(memcmp(bits.bytes.ptr, row->storage.ptr, bits.bytes.len) == 0);
    CHECK(bits.bytes.ptr == encoded.ptr + encoded.len - bits.bytes.len);
  }
  CHECK(row->bits.len == bits.bit_len);
  const size_t width = format.store;
  for (size_t i = 0u; i < bits.bit_len; ++i) {
    const size_t position = i % width;
    const size_t numeric = format.order == BITTENSOR_METAL_BIT_ORDER_LSB0 ? position : width - 1u - position;
    const size_t byte = (i / width) * (width / 8u) + numeric / 8u;
    const uint8_t bit = (uint8_t)((bits.bytes.ptr[byte] >> (numeric % 8u)) & 1u);
    CHECK(row->bits.ptr[i] == (uint8_t)('0' + bit));
  }
  return 0;
}

static int bit_sequence_cursor_check(BittensorMetalValueCursor *cursor,
    const BitSequenceFixture *row, BittensorMetalSlice encoded) {
  BittensorMetalValueCursor copied = *cursor;
  size_t found = 0u;
  BittensorMetalCursorNode node;
  BittensorMetalBool present = 0xa5u;
  do {
    OK(bittensor_metal_metadata_value_cursor_next(cursor, &node, &present));
    if (present != 0u && node.value.kind == BITTENSOR_METAL_VALUE_KIND_BIT_SEQUENCE) {
      const int result = bit_sequence_node_check(row, &node, encoded);
      if (result != 0) return result;
      ++found;
    }
  } while (present != 0u);
  CHECK(found == 1u);
  found = 0u;
  BittensorMetalCursorNode nodes[4];
  BittensorMetalBool done = 0xa5u;
  do {
    size_t written = 0u;
    const BittensorMetalCursorNodeMutSlice scratch = {nodes, 4u};
    OK(bittensor_metal_metadata_value_cursor_next_many(&copied, scratch, &written, &done));
    for (size_t i = 0u; i < written; ++i) {
      if (nodes[i].value.kind == BITTENSOR_METAL_VALUE_KIND_BIT_SEQUENCE) {
        const int result = bit_sequence_node_check(row, &nodes[i], encoded);
        if (result != 0) return result;
        ++found;
      }
    }
  } while (done == 0u);
  CHECK(found == 1u);
  return 0;
}

static int bit_sequence_failure(const BittensorMetalMetadata *metadata,
    uint32_t type_id, BittensorMetalSlice encoded) {
  BittensorMetalValueCursor cursor;
  OK(bittensor_metal_metadata_value_cursor_type_init(metadata, type_id, encoded, &cursor));
  const BittensorMetalValueCursor before = cursor;
  BittensorMetalCursorNode node;
  memset(&node, 0xa5, sizeof(node));
  const BittensorMetalCursorNode node_before = node;
  BittensorMetalBool present = 0xa5u;
  CHECK(bittensor_metal_metadata_value_cursor_next(&cursor, &node, &present) == BITTENSOR_METAL_STATUS_METADATA_MALFORMED);
  CHECK(present == 0xa5u && memcmp(&node, &node_before, sizeof(node)) == 0 && memcmp(&cursor, &before, sizeof(cursor)) == 0);
  const BittensorMetalCursorNodeMutSlice scratch = {&node, 1u};
  size_t written = 0xa5u;
  BittensorMetalBool done = 0xa5u;
  CHECK(bittensor_metal_metadata_value_cursor_next_many(&cursor, scratch, &written, &done) == BITTENSOR_METAL_STATUS_METADATA_MALFORMED);
  CHECK(written == 0xa5u && done == 0xa5u && memcmp(&node, &node_before, sizeof(node)) == 0 && memcmp(&cursor, &before, sizeof(cursor)) == 0);
  return 0;
}

static int bit_sequence_kat(void) {
  size_t cases = 0u, truncations = 0u, padding = 0u, transactions = 0u;
  for (size_t m = 0u; m < sizeof(bit_metadata_fixtures) / sizeof(bit_metadata_fixtures[0]); ++m) {
    const BitMetadataFixture *fixture = &bit_metadata_fixtures[m];
    uint8_t *metadata_source = (uint8_t *)malloc(fixture->metadata_len);
    CHECK(metadata_source != NULL);
    bit_metadata_copy(fixture, metadata_source);
    const BittensorMetalSlice encoded_metadata = {metadata_source, fixture->metadata_len};
    size_t required = 0u;
    const BittensorMetalMetadata *metadata = NULL;
    const BittensorMetalMutSlice empty = {NULL, 0u};
    CHECK(bittensor_metal_metadata_init(encoded_metadata, empty, &required, &metadata) == BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE);
    uint8_t *metadata_bytes_work = (uint8_t *)malloc(required);
    CHECK(metadata_bytes_work != NULL);
    const BittensorMetalMutSlice metadata_workspace = {metadata_bytes_work, required};
    OK(bittensor_metal_metadata_init(encoded_metadata, metadata_workspace, &required, &metadata));
    const uint8_t empty_call[] = {fixture->call_prefix[0], fixture->call_prefix[1], 0u};
    const BittensorMetalSlice empty_value = {empty_call, sizeof(empty_call)};
    BittensorMetalMetadataProofValueCursor *value = NULL;
    CHECK(bittensor_metal_metadata_proof_value_init(fixture->value_proof, empty_value, empty, &required, &value) == BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE);
    uint8_t *value_bytes_work = (uint8_t *)malloc(required);
    CHECK(value_bytes_work != NULL);
    const BittensorMetalMutSlice value_workspace = {value_bytes_work, required};
    size_t matched = 0u;
    for (size_t v = 0u; v < sizeof(bit_sequence_fixtures) / sizeof(bit_sequence_fixtures[0]); ++v) {
      const BitSequenceFixture *row = &bit_sequence_fixtures[v];
      if (row->format.store != fixture->format.store || row->format.order != fixture->format.order) continue;
      BittensorMetalValueCursor cursor;
      OK(bittensor_metal_metadata_value_cursor_type_init(metadata, fixture->type_id, row->encoded, &cursor));
      int result = bit_sequence_cursor_check(&cursor, row, row->encoded);
      if (result != 0) return result;
      uint8_t encoded[32];
      const BittensorMetalMutSlice output = {encoded, sizeof(encoded)};
      const BittensorMetalBitSequenceInput input = {row->bit_len, row->storage};
      BittensorMetalValueEncoderCursor encoder;
      size_t written = 0u;
      uint32_t error_offset = 0u;
      OK(bittensor_metal_metadata_value_encoder_cursor_type_init(metadata, fixture->type_id, output, &encoder));
      OK(bittensor_metal_metadata_value_encoder_cursor_bit_sequence_push(&encoder, &input, &written));
      OK(bittensor_metal_metadata_value_encode(&encoder, &written, &error_offset));
      CHECK(written == row->encoded.len && memcmp(encoded, row->encoded.ptr, written) == 0);
      uint8_t call[64];
      CHECK(row->encoded.len + 2u <= sizeof(call));
      memcpy(call, fixture->call_prefix, 2u);
      memcpy(call + 2u, row->encoded.ptr, row->encoded.len);
      const BittensorMetalSlice call_value = {call, row->encoded.len + 2u};
      const BittensorMetalSlice bit_value = {call + 2u, row->encoded.len};
      OK(bittensor_metal_metadata_proof_value_init(fixture->value_proof, call_value, value_workspace, &required, &value));
      BittensorMetalH256 digest;
      OK(bittensor_metal_metadata_proof_value_digest(value, &digest));
      CHECK(memcmp(digest.bytes, fixture->digest, sizeof(digest.bytes)) == 0);
      OK(bittensor_metal_metadata_proof_value_cursor_init(value, &cursor));
      result = bit_sequence_cursor_check(&cursor, row, bit_value);
      if (result != 0) return result;
      for (size_t length = 0u; length < row->encoded.len; ++length) {
        const BittensorMetalSlice truncated = {row->encoded.ptr, length};
        result = bit_sequence_failure(metadata, fixture->type_id, truncated);
        if (result != 0) return result;
        const BittensorMetalSlice truncated_call = {call, length + 2u};
        size_t rejected_required = 0xa5u;
        BittensorMetalMetadataProofValueCursor *rejected = (BittensorMetalMetadataProofValueCursor *)(uintptr_t)8u;
        CHECK(bittensor_metal_metadata_proof_value_init(fixture->value_proof, truncated_call, value_workspace,
            &rejected_required, &rejected) == BITTENSOR_METAL_STATUS_RUNTIME_ENCODE_MISMATCH);
        CHECK(rejected_required == 0xa5u && rejected == (BittensorMetalMetadataProofValueCursor *)(uintptr_t)8u);
        ++truncations;
      }
      if (row->bit_len % row->format.store != 0u) {
        uint8_t invalid[32];
        memcpy(invalid, row->encoded.ptr, row->encoded.len);
        const size_t first = row->encoded.len - row->format.store / 8u;
        const size_t numeric = row->format.order == BITTENSOR_METAL_BIT_ORDER_LSB0 ? row->bit_len % row->format.store : 0u;
        invalid[first + numeric / 8u] |= (uint8_t)(1u << (numeric % 8u));
        const BittensorMetalSlice malformed = {invalid, row->encoded.len};
        result = bit_sequence_failure(metadata, fixture->type_id, malformed);
        if (result != 0) return result;
        uint8_t invalid_call[64];
        memcpy(invalid_call, fixture->call_prefix, 2u);
        memcpy(invalid_call + 2u, invalid, row->encoded.len);
        const BittensorMetalSlice malformed_call = {invalid_call, row->encoded.len + 2u};
        size_t rejected_required = 0xa5u;
        BittensorMetalMetadataProofValueCursor *rejected = (BittensorMetalMetadataProofValueCursor *)(uintptr_t)8u;
        CHECK(bittensor_metal_metadata_proof_value_init(fixture->value_proof, malformed_call, value_workspace,
            &rejected_required, &rejected) == BITTENSOR_METAL_STATUS_RUNTIME_ENCODE_MISMATCH);
        CHECK(rejected_required == 0xa5u && rejected == (BittensorMetalMetadataProofValueCursor *)(uintptr_t)8u);
        ++padding;
      }
      uint8_t trailing[32];
      memcpy(trailing, row->encoded.ptr, row->encoded.len);
      trailing[row->encoded.len] = 0u;
      const BittensorMetalSlice trailing_value = {trailing, row->encoded.len + 1u};
      OK(bittensor_metal_metadata_value_cursor_type_init(metadata, fixture->type_id, trailing_value, &cursor));
      BittensorMetalCursorNode first_node;
      BittensorMetalBool first_present = 0u;
      OK(bittensor_metal_metadata_value_cursor_next(&cursor, &first_node, &first_present));
      CHECK(first_present == BITTENSOR_METAL_TRUE);
      const BittensorMetalCursorNode before_terminal_node = first_node;
      CHECK(bittensor_metal_metadata_value_cursor_next(&cursor, &first_node, &first_present) == BITTENSOR_METAL_STATUS_METADATA_MALFORMED);
      CHECK(memcmp(&first_node, &before_terminal_node, sizeof(first_node)) == 0);
      uint8_t trailing_call[64];
      memcpy(trailing_call, call, call_value.len);
      trailing_call[call_value.len] = 0u;
      const BittensorMetalSlice trailing_call_value = {trailing_call, call_value.len + 1u};
      size_t rejected_required = 0xa5u;
      BittensorMetalMetadataProofValueCursor *rejected = (BittensorMetalMetadataProofValueCursor *)(uintptr_t)8u;
      CHECK(bittensor_metal_metadata_proof_value_init(fixture->value_proof, trailing_call_value, value_workspace,
          &rejected_required, &rejected) == BITTENSOR_METAL_STATUS_RUNTIME_ENCODE_MISMATCH);
      CHECK(rejected_required == 0xa5u && rejected == (BittensorMetalMetadataProofValueCursor *)(uintptr_t)8u);
      ++cases;
      ++matched;
    }
    CHECK(matched == 18u);
    const BitSequenceFixture *row = &bit_sequence_fixtures[fixture->vector_index];
    uint8_t call[64];
    memcpy(call, fixture->call_prefix, 2u);
    memcpy(call + 2u, row->encoded.ptr, row->encoded.len);
    const BittensorMetalSlice call_value = {call, row->encoded.len + 2u};
    const BittensorMetalSlice bit_value = {call + 2u, row->encoded.len};
    BITTENSOR_METAL_ALIGN(8) uint8_t overlap[sizeof(BittensorMetalCursorNode) + 64u];
    memset(overlap, 0xa5, sizeof(overlap));
    memcpy(overlap, row->encoded.ptr, row->encoded.len);
    const BittensorMetalSlice overlap_value = {overlap, row->encoded.len};
    BittensorMetalValueCursor overlap_cursor;
    OK(bittensor_metal_metadata_value_cursor_type_init(metadata, fixture->type_id, overlap_value, &overlap_cursor));
    const BittensorMetalValueCursor overlap_before = overlap_cursor;
    uint8_t overlap_before_bytes[sizeof(overlap)];
    memcpy(overlap_before_bytes, overlap, sizeof(overlap));
    BittensorMetalBool overlap_present = 0xa5u;
    CHECK(bittensor_metal_metadata_value_cursor_next(&overlap_cursor,
        (BittensorMetalCursorNode *)(void *)overlap, &overlap_present) == BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES);
    CHECK(memcmp(overlap, overlap_before_bytes, sizeof(overlap)) == 0 && overlap_present == 0xa5u);
    CHECK(memcmp(&overlap_cursor, &overlap_before, sizeof(overlap_cursor)) == 0);
    BittensorMetalMetadataProofTransaction *transaction = NULL;
    CHECK(bittensor_metal_metadata_proof_transaction_init(fixture->transaction_proof, call_value, fixture->extension, fixture->implicit, empty, &required, &transaction) == BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE);
    uint8_t *transaction_bytes_work = (uint8_t *)malloc(required);
    CHECK(transaction_bytes_work != NULL);
    const BittensorMetalMutSlice transaction_workspace = {transaction_bytes_work, required};
    OK(bittensor_metal_metadata_proof_transaction_init(fixture->transaction_proof, call_value, fixture->extension, fixture->implicit, transaction_workspace, &required, &transaction));
    BittensorMetalValueCursor cursor;
    OK(bittensor_metal_metadata_proof_transaction_value_cursor_call_init(transaction, &cursor));
    int result = bit_sequence_cursor_check(&cursor, row, bit_value);
    if (result != 0) return result;
    const BittensorMetalSlice extension_bits = {fixture->extension.ptr + fixture->extension.len - row->encoded.len, row->encoded.len};
    OK(bittensor_metal_metadata_proof_transaction_value_cursor_extension_init(transaction, fixture->extension_index, &cursor));
    result = bit_sequence_cursor_check(&cursor, row, extension_bits);
    if (result != 0) return result;
    const BittensorMetalSlice implicit_bits = {fixture->implicit.ptr + fixture->implicit.len - row->encoded.len, row->encoded.len};
    OK(bittensor_metal_metadata_proof_transaction_value_cursor_implicit_init(transaction, fixture->extension_index, &cursor));
    result = bit_sequence_cursor_check(&cursor, row, implicit_bits);
    if (result != 0) return result;
    BittensorMetalMetadataProofValueCursor *unchanged = (BittensorMetalMetadataProofValueCursor *)(uintptr_t)8u;
    const size_t before_required = required;
    CHECK(bittensor_metal_metadata_proof_value_init(fixture->incomplete_proof, call_value, value_workspace, &required, &unchanged) == BITTENSOR_METAL_STATUS_METADATA_PROOF_INCOMPLETE);
    CHECK(unchanged == (BittensorMetalMetadataProofValueCursor *)(uintptr_t)8u && required == before_required);
    ++transactions;
    free(transaction_bytes_work);
    free(value_bytes_work);
    free(metadata_bytes_work);
    free(metadata_source);
  }
  CHECK(cases == 288u && truncations == 2500u && padding == 200u && transactions == 16u);
  return 0;
}
#endif
