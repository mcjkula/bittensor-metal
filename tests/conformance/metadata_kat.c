#include "c_api_kat.h"
#include "bit_sequence_kat.h"
#include "c_fixtures.h"

#include <stddef.h>
#include <stdlib.h>

#if UINTPTR_MAX == UINT64_MAX
_Static_assert(sizeof(BittensorMetalValueNode) == 40u, "BittensorMetalValueNode size");
_Static_assert(_Alignof(BittensorMetalValueNode) == 8u, "BittensorMetalValueNode alignment");
_Static_assert(offsetof(BittensorMetalValueNode, child_count) == 0u, "child_count offset");
_Static_assert(offsetof(BittensorMetalValueNode, kind) == 4u, "kind offset");
_Static_assert(offsetof(BittensorMetalValueNode, primitive) == 5u, "primitive offset");
_Static_assert(offsetof(BittensorMetalValueNode, compact_kind) == 5u, "compact_kind offset");
_Static_assert(offsetof(BittensorMetalValueNode, variant_index) == 5u, "variant_index offset");
_Static_assert(offsetof(BittensorMetalValueNode, primitive_value) == 8u, "primitive_value offset");
_Static_assert(offsetof(BittensorMetalValueNode, compact_le) == 8u, "compact_le offset");
_Static_assert(sizeof(BittensorMetalCursorNode) == 112u, "BittensorMetalCursorNode size");
_Static_assert(_Alignof(BittensorMetalCursorNode) == 8u, "BittensorMetalCursorNode alignment");
_Static_assert(offsetof(BittensorMetalCursorNode, value) == 0u, "value offset");
_Static_assert(offsetof(BittensorMetalCursorNode, encoded) == 40u, "encoded offset");
_Static_assert(offsetof(BittensorMetalCursorNode, field_name) == 56u, "field_name offset");
_Static_assert(offsetof(BittensorMetalCursorNode, type_name) == 72u, "type_name offset");
_Static_assert(offsetof(BittensorMetalCursorNode, variant_name) == 88u, "variant_name offset");
_Static_assert(offsetof(BittensorMetalCursorNode, type_id) == 104u, "type_id offset");
_Static_assert(offsetof(BittensorMetalCursorNode, depth) == 108u, "depth offset");
#endif

int metadata_kat(void) {
  BITTENSOR_METAL_ALIGN(8)
  uint8_t workspace[sizeof(size_t) == 8u ? 148850u : 137302u];
  const BittensorMetalMetadata *metadata = NULL;
  uint8_t output[256], decoded[64];
  uint32_t type_id = 0u, error_offset = 0u, version = 0u;
  uint16_t prefix = 0u;
  uint8_t index = 0u;
  size_t required = 0u, written = 0u;
  BittensorMetalBool has_value = BITTENSOR_METAL_FALSE;
  BittensorMetalSlice name;
  BittensorMetalValueCursor cursor;
  BittensorMetalValueEncoderCursor encoder;
  BittensorMetalCursorNode node;
  BittensorMetalTypePathCursor path;
  const BittensorMetalMetadataCall call = {BITTENSOR_METAL_LIT("System"), BITTENSOR_METAL_LIT("remark")};
  const BittensorMetalMetadataStorageEntry entry = {BITTENSOR_METAL_LIT("System"), BITTENSOR_METAL_LIT("Account")};
  const BittensorMetalMetadataConstant constant = {BITTENSOR_METAL_LIT("System"), BITTENSOR_METAL_LIT("SS58Prefix")};
  const BittensorMetalMetadataRuntimeApiMethod api = {BITTENSOR_METAL_LIT("AccountNonceApi"), BITTENSOR_METAL_LIT("account_nonce")};
  const BittensorMetalMetadataViewFunction view = {BITTENSOR_METAL_LIT("Proxy"), BITTENSOR_METAL_LIT("is_superset")};
  const uint8_t account[32] = {1u};
  const uint8_t u32_value[] = {42u, 0u, 0u, 0u};
  const uint8_t zero[] = {0u};

  CHECK(bittensor_metal_metadata_workspace_align() == sizeof(size_t));
  CHECK(bittensor_metal_metadata_init(INPUT(metadata_bytes), (BittensorMetalMutSlice){NULL, 0u}, &required, &metadata) ==
        BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE);
  CHECK(required <= sizeof(workspace) && metadata == NULL);
  OK(bittensor_metal_metadata_init(INPUT(metadata_bytes), BITTENSOR_METAL_BUF(workspace), &required, &metadata));
  CHECK(metadata != NULL);
  OK(bittensor_metal_metadata_ss58_prefix(metadata, &prefix));
  CHECK(prefix == 42u);
  OK(bittensor_metal_metadata_spec_version(metadata, &version));
  CHECK(version == 499u);
  OK(bittensor_metal_metadata_transaction_version(metadata, &version));
  CHECK(version == 2u);
  OK(bittensor_metal_metadata_call_type_id(metadata, &call, &type_id));
  CHECK(type_id == 149u);
  OK(bittensor_metal_metadata_variant_index(metadata, type_id, BITTENSOR_METAL_LIT("System"), &index));
  CHECK(index == 0u);
  OK(bittensor_metal_metadata_variant_name(metadata, type_id, index, &name));
  CHECK(name.len == 6u && memcmp(name.ptr, "System", 6u) == 0);
  OK(bittensor_metal_metadata_pallet_name(metadata, 0u, &name));
  CHECK(name.len == 6u && memcmp(name.ptr, "System", 6u) == 0);
  OK(bittensor_metal_metadata_type_path_cursor_type_init(metadata, type_id, &path));
  OK(bittensor_metal_metadata_type_path_cursor_next(&path, &name, &has_value));
  CHECK(has_value == 1u && name.len == 22u && memcmp(name.ptr, "node_subtensor_runtime", 22u) == 0);

  OK(bittensor_metal_metadata_storage_entry_type_id(metadata, &entry, &type_id));
  CHECK(type_id == 3u);
  OK(bittensor_metal_metadata_constant_type_id(metadata, &constant, &type_id));
  OK(bittensor_metal_metadata_value_cursor_constant_init(metadata, &constant, &cursor, &name));
  CHECK(name.len == 2u && memcmp(name.ptr, "\x2a\x00", 2u) == 0);
  OK(bittensor_metal_metadata_value_cursor_next(&cursor, &node, &has_value));
  CHECK(has_value == 1u && node.type_id == type_id && node.value.primitive_value.u16 == 42u);
  OK(bittensor_metal_metadata_runtime_api_method_type_id(metadata, &api, &type_id));
  OK(bittensor_metal_metadata_value_cursor_runtime_api_result_init(metadata, &api, INPUT(u32_value), &cursor));
  OK(bittensor_metal_metadata_value_cursor_next(&cursor, &node, &has_value));
  CHECK(has_value == 1u && node.type_id == type_id && node.value.primitive_value.u32 == 42u);
  OK(bittensor_metal_metadata_pallet_event_type_id(metadata, BITTENSOR_METAL_LIT("System"), &type_id));
  OK(bittensor_metal_metadata_variant_index(metadata, type_id, BITTENSOR_METAL_LIT("CodeUpdated"), &index));
  OK(bittensor_metal_metadata_value_cursor_event_init(metadata, BITTENSOR_METAL_LIT("System"), BITTENSOR_METAL_SLICE(&index, 1u), &cursor));
  OK(bittensor_metal_metadata_value_cursor_next(&cursor, &node, &has_value));
  CHECK(has_value == 1u && node.variant_name.len == 11u && memcmp(node.variant_name.ptr, "CodeUpdated", 11u) == 0);
  OK(bittensor_metal_metadata_pallet_error_type_id(metadata, BITTENSOR_METAL_LIT("Balances"), &type_id));
  OK(bittensor_metal_metadata_variant_index(metadata, type_id, BITTENSOR_METAL_LIT("InsufficientBalance"), &index));
  OK(bittensor_metal_metadata_value_cursor_pallet_error_init(metadata, BITTENSOR_METAL_LIT("Balances"), BITTENSOR_METAL_SLICE(&index, 1u), &cursor));
  OK(bittensor_metal_metadata_value_cursor_next(&cursor, &node, &has_value));
  CHECK(has_value == 1u && node.variant_name.len == 19u && memcmp(node.variant_name.ptr, "InsufficientBalance", 19u) == 0);

  OK(bittensor_metal_metadata_value_encoder_cursor_call_init(metadata, &call, BITTENSOR_METAL_BUF(output), &encoder));
  OK(bittensor_metal_metadata_value_encoder_cursor_encoded_push(&encoder, BITTENSOR_METAL_LIT("\x0c\x01\x02\x03"), &written));
  OK(bittensor_metal_metadata_value_encode(&encoder, &written, &error_offset));
  CHECK(written == sizeof(metadata_call) && memcmp(output, metadata_call, written) == 0);
  OK(bittensor_metal_metadata_value_cursor_call_init(metadata, BITTENSOR_METAL_SLICE(output, written), &cursor));
  OK(bittensor_metal_metadata_value_cursor_next(&cursor, &node, &has_value));
  CHECK(has_value == 1u && node.value.kind == BITTENSOR_METAL_VALUE_KIND_VARIANT);
  {
    BittensorMetalValueCursor copied = cursor;
    BittensorMetalCursorNode nodes[8];
    BittensorMetalBool done = 0u, skipped = 0u;
    OK(bittensor_metal_metadata_value_cursor_next_many(&copied, (BittensorMetalCursorNodeMutSlice){nodes, 8u}, &required, &done));
    CHECK(required == 5u && done == 1u);
    OK(bittensor_metal_metadata_value_cursor_skip(&cursor, &skipped));
    CHECK(skipped == 1u);
    OK(bittensor_metal_metadata_value_cursor_next(&cursor, &node, &has_value));
    CHECK(has_value == 0u);
  }
  OK(bittensor_metal_metadata_value_encoder_cursor_storage_key_init(metadata, &entry, BITTENSOR_METAL_BUF(output), &encoder));
  OK(bittensor_metal_metadata_value_encoder_cursor_encoded_push(&encoder, INPUT(account), &written));
  OK(bittensor_metal_metadata_value_encode(&encoder, &written, &error_offset));
  {
    static const uint8_t expected[80] = {
      0x26u, 0xaau, 0x39u, 0x4eu, 0xeau, 0x56u, 0x30u, 0xe0u,
      0x7cu, 0x48u, 0xaeu, 0x0cu, 0x95u, 0x58u, 0xceu, 0xf7u,
      0xb9u, 0x9du, 0x88u, 0x0eu, 0xc6u, 0x81u, 0x79u, 0x9cu,
      0x0cu, 0xf3u, 0x0eu, 0x88u, 0x86u, 0x37u, 0x1du, 0xa9u,
      0xbcu, 0x14u, 0x83u, 0x35u, 0xf9u, 0x35u, 0x6au, 0xdcu,
      0xdeu, 0xeau, 0xf0u, 0xb4u, 0x81u, 0xe3u, 0x1du, 0xeau,
      0x01u, 0x00u, 0x00u, 0x00u, 0x00u, 0x00u, 0x00u, 0x00u,
      0x00u, 0x00u, 0x00u, 0x00u, 0x00u, 0x00u, 0x00u, 0x00u,
      0x00u, 0x00u, 0x00u, 0x00u, 0x00u, 0x00u, 0x00u, 0x00u,
      0x00u, 0x00u, 0x00u, 0x00u, 0x00u, 0x00u, 0x00u, 0x00u
    };
    CHECK(written == sizeof(expected) && memcmp(output, expected, sizeof(expected)) == 0);
  }
  {
    size_t lengths[1];
    BittensorMetalByteSequenceExtent parts;
    lengths[0] = SIZE_MAX;
    memset(decoded, 0xa5, sizeof(decoded));
    CHECK(bittensor_metal_metadata_storage_key_decode(metadata, &entry, BITTENSOR_METAL_SLICE(output, written),
        (BittensorMetalMutSlice){NULL, 0u}, (BittensorMetalSizeMutSlice){lengths, 1u},
        &parts) == BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL);
    CHECK(parts.count == 1u && parts.byte_count == 32u && lengths[0] == SIZE_MAX);
    for (size_t i = 0u; i < sizeof(decoded); ++i) CHECK(decoded[i] == 0xa5u);
    OK(bittensor_metal_metadata_storage_key_decode(metadata, &entry, BITTENSOR_METAL_SLICE(output, written), BITTENSOR_METAL_BUF(decoded),
        (BittensorMetalSizeMutSlice){lengths, 1u}, &parts));
    CHECK(parts.count == 1u && parts.byte_count == 32u && lengths[0] == 32u && memcmp(decoded, account, 32u) == 0);
  }
  OK(bittensor_metal_metadata_value_encoder_cursor_runtime_api_input_init(metadata, &api, BITTENSOR_METAL_BUF(output), &encoder));
  OK(bittensor_metal_metadata_value_encoder_cursor_encoded_push(&encoder, INPUT(account), &written));
  OK(bittensor_metal_metadata_value_encode(&encoder, &written, &error_offset));
  CHECK(written == 32u && memcmp(output, account, 32u) == 0);
  {
    uint8_t request[256];
    const char expected[] = "{\"jsonrpc\":\"2.0\",\"id\":7,\"method\":\"state_call\",\"params\":[\"AccountNonceApi_account_nonce\","
      "\"0x0100000000000000000000000000000000000000000000000000000000000000\",null]}";
    OK(bittensor_metal_rpc_state_call_request_encode(&api, BITTENSOR_METAL_SLICE(output, written), NULL, 7u, BITTENSOR_METAL_BUF(request), &required));
    CHECK(required == sizeof(expected) - 1u && memcmp(request, expected, required) == 0);
  }

  OK(bittensor_metal_metadata_value_encoder_cursor_view_function_input_init(metadata, &view, BITTENSOR_METAL_BUF(output), &encoder));
  OK(bittensor_metal_metadata_value_encoder_cursor_encoded_push(&encoder, INPUT(zero), &written));
  OK(bittensor_metal_metadata_value_encoder_cursor_encoded_push(&encoder, INPUT(zero), &written));
  OK(bittensor_metal_metadata_value_encode(&encoder, &written, &error_offset));
  {
    static const uint8_t expected[34] = {
      0x18u, 0x09u, 0xd7u, 0x83u, 0x46u, 0x72u, 0x7au, 0x0eu,
      0xf5u, 0x8cu, 0x0fu, 0xa0u, 0x3bu, 0xafu, 0xa3u, 0x23u,
      0x17u, 0x14u, 0xb0u, 0x60u, 0x7du, 0x62u, 0xafu, 0x0au,
      0x3bu, 0x3bu, 0x0au, 0xd2u, 0xc5u, 0xd5u, 0x5cu, 0x58u,
      0x00u, 0x00u
    };
    CHECK(written == sizeof(expected) && memcmp(output, expected, sizeof(expected)) == 0);
  }
  for (uint8_t boolean = 0u; boolean <= 1u; ++boolean) {
    OK(bittensor_metal_metadata_value_cursor_view_function_result_init(metadata, &view, BITTENSOR_METAL_SLICE(&boolean, 1u), &cursor));
    OK(bittensor_metal_metadata_value_cursor_next(&cursor, &node, &has_value));
    CHECK(has_value == 1u && node.value.primitive_value.boolean == boolean);
  }

  OK(bittensor_metal_metadata_value_encoder_cursor_type_init(metadata, 6u, BITTENSOR_METAL_BUF(output), &encoder));
  OK(bittensor_metal_metadata_value_encoder_cursor_composite_push(&encoder, &written));
  {
    const BittensorMetalPrimitive value = {.u64 = 42u};
    OK(bittensor_metal_metadata_value_encoder_cursor_primitive_push(&encoder, BITTENSOR_METAL_PRIMITIVE_KIND_U64, &value, &written));
  }
  OK(bittensor_metal_metadata_value_encode(&encoder, &written, &error_offset));
  CHECK(written == 8u && memcmp(output, "\x2a\x00\x00\x00\x00\x00\x00\x00", 8u) == 0);
  OK(bittensor_metal_metadata_value_encoder_cursor_type_init(metadata, 1u, BITTENSOR_METAL_BUF(output), &encoder));
  OK(bittensor_metal_metadata_value_encoder_cursor_bytes_push(&encoder, INPUT(account), &written));
  OK(bittensor_metal_metadata_value_encode(&encoder, &written, &error_offset));
  CHECK(written == 32u && memcmp(output, account, 32u) == 0);
  OK(bittensor_metal_metadata_value_cursor_type_init(metadata, 0u, BITTENSOR_METAL_SLICE(output, written), &cursor));
  OK(bittensor_metal_metadata_value_cursor_next(&cursor, &node, &has_value));
  CHECK(has_value == 1u && node.type_id == 0u && node.value.kind == BITTENSOR_METAL_VALUE_KIND_COMPOSITE && node.value.child_count == 1u);
  OK(bittensor_metal_metadata_value_encoder_cursor_type_init(metadata, 19u, BITTENSOR_METAL_BUF(output), &encoder));
  OK(bittensor_metal_metadata_value_encoder_cursor_array_push(&encoder, &written));
  for (uint8_t i = 0u; i < 4u; ++i) {
    const BittensorMetalPrimitive value = {.u8 = i};
    OK(bittensor_metal_metadata_value_encoder_cursor_primitive_push(&encoder, BITTENSOR_METAL_PRIMITIVE_KIND_U8, &value, &written));
  }
  OK(bittensor_metal_metadata_value_encode(&encoder, &written, &error_offset));
  CHECK(written == 4u && memcmp(output, "\x00\x01\x02\x03", 4u) == 0);
  OK(bittensor_metal_metadata_value_encoder_cursor_type_init(metadata, 48u, BITTENSOR_METAL_BUF(output), &encoder));
  OK(bittensor_metal_metadata_value_encoder_cursor_tuple_push(&encoder, &written));
  OK(bittensor_metal_metadata_value_encode(&encoder, &written, &error_offset));
  CHECK(written == 0u);
  OK(bittensor_metal_metadata_value_encoder_cursor_type_init(metadata, 15u, BITTENSOR_METAL_BUF(output), &encoder));
  OK(bittensor_metal_metadata_value_encoder_cursor_sequence_push(&encoder, 1u, &written));
  {
    const BittensorMetalPrimitive value = {.u8 = 1u};
    OK(bittensor_metal_metadata_value_encoder_cursor_primitive_push(&encoder, BITTENSOR_METAL_PRIMITIVE_KIND_U8, &value, &written));
  }
  OK(bittensor_metal_metadata_value_encode(&encoder, &written, &error_offset));
  CHECK(written == 2u && output[0] == 4u && output[1] == 1u);
  OK(bittensor_metal_metadata_value_encoder_cursor_type_init(metadata, 130u, BITTENSOR_METAL_BUF(output), &encoder));
  {
    const uint8_t integer[16] = {42u};
    OK(bittensor_metal_metadata_value_encoder_cursor_compact_push(&encoder, BITTENSOR_METAL_COMPACT_KIND_U32, integer, &written));
    OK(bittensor_metal_metadata_value_encode(&encoder, &written, &error_offset));
    CHECK(written == 1u && output[0] == 168u);
  }
  OK(bittensor_metal_metadata_pallet_error_type_id(metadata, BITTENSOR_METAL_LIT("Balances"), &type_id));
  OK(bittensor_metal_metadata_value_encoder_cursor_type_init(metadata, type_id, BITTENSOR_METAL_BUF(output), &encoder));
  OK(bittensor_metal_metadata_value_encoder_cursor_variant_push(&encoder, index, &written));
  OK(bittensor_metal_metadata_value_encode(&encoder, &written, &error_offset));
  CHECK(written == 1u && output[0] == index);
  {
    const BittensorMetalMetadataStorageEntry issuance = {BITTENSOR_METAL_LIT("Balances"), BITTENSOR_METAL_LIT("TotalIssuance")};
    const uint8_t value[8] = {42u};
    OK(bittensor_metal_metadata_value_cursor_storage_init(metadata, &issuance, INPUT(value), &cursor));
    OK(bittensor_metal_metadata_value_cursor_next(&cursor, &node, &has_value));
    CHECK(has_value == 1u && node.value.kind == BITTENSOR_METAL_VALUE_KIND_COMPOSITE);
    OK(bittensor_metal_metadata_value_cursor_next(&cursor, &node, &has_value));
    CHECK(has_value == 1u && node.value.primitive_value.u64 == 42u && node.encoded.len == 8u && memcmp(node.encoded.ptr, value, 8u) == 0);
  }
  {
    BittensorMetalH256 root;
    memcpy(root.bytes, state_root, 32u);
    OK(bittensor_metal_metadata_storage_proof_verify(&root, INPUT(storage_key),
        (BittensorMetalSliceSlice){state_nodes, sizeof(state_nodes) / sizeof(state_nodes[0])}, &name));
    CHECK(name.len == sizeof(storage_value) && memcmp(name.ptr, storage_value, name.len) == 0);
    const BittensorMetalSlice before = name;
    const size_t node_count = sizeof(state_nodes) / sizeof(state_nodes[0]);
    BittensorMetalSlice *nodes = malloc(sizeof(state_nodes));
    uint8_t *nested = malloc(1u);
    CHECK(nodes != NULL && nested != NULL && node_count >= 2u);
    memcpy(nodes, state_nodes, sizeof(state_nodes));
    *nested = 0xa5u;
    for (size_t record = 0u; record < 2u; ++record) {
      const BittensorMetalSlice saved = nodes[record];
      for (size_t invalid = 0u; invalid < 3u; ++invalid) {
        nodes[record] = (BittensorMetalSlice){invalid == 0u ? (const uint8_t *)&name : invalid == 1u ? NULL : nested, invalid == 2u ? SIZE_MAX : 1u};
        CHECK(bittensor_metal_metadata_storage_proof_verify(&root, INPUT(storage_key),
            (BittensorMetalSliceSlice){nodes, node_count}, &name) == (invalid == 0u ? BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES : BITTENSOR_METAL_STATUS_INVALID_ARGUMENT));
        CHECK(name.ptr == before.ptr && name.len == before.len && *nested == 0xa5u);
        CHECK(nodes[record].ptr == (invalid == 0u ? (const uint8_t *)&name : invalid == 1u ? NULL : nested) && nodes[record].len == (invalid == 2u ? SIZE_MAX : 1u));
      }
      nodes[record] = saved;
    }
    free(nested);
    free(nodes);
  }
  {
    uint8_t encoded[1] = {0xa5u};
    const uint8_t bits[1] = {1u};
    const BittensorMetalBitSequenceInput input = {1u, INPUT(bits)};
    OK(bittensor_metal_metadata_value_encoder_cursor_type_init(metadata, 10u, BITTENSOR_METAL_BUF(encoded), &encoder));
    BittensorMetalValueEncoderCursor invalid = {0};
    const BittensorMetalValueEncoderCursor invalid_before = invalid;
    written = 99u;
    CHECK(bittensor_metal_metadata_value_encoder_cursor_bit_sequence_push(&invalid, &input, &written) == BITTENSOR_METAL_STATUS_INVALID_ARGUMENT);
    CHECK(written == 99u && memcmp(&invalid, &invalid_before, sizeof(invalid)) == 0);
    const BittensorMetalValueEncoderCursor before = encoder;
    written = 99u;
    CHECK(bittensor_metal_metadata_value_encoder_cursor_bit_sequence_push(&encoder, &input, &written) == BITTENSOR_METAL_STATUS_RUNTIME_ENCODE_MISMATCH);
    CHECK(written == 99u && encoded[0] == 0xa5u && memcmp(&encoder, &before, sizeof(encoder)) == 0);
    const BittensorMetalPrimitive value = {.boolean = 1u};
    OK(bittensor_metal_metadata_value_encoder_cursor_primitive_push(&encoder, BITTENSOR_METAL_PRIMITIVE_KIND_BOOL, &value, &written));
    OK(bittensor_metal_metadata_value_encode(&encoder, &written, &error_offset));
    CHECK(written == 1u && encoded[0] == 1u);
  }
  const int proof_result = metadata_proof_kat(metadata);
  if (proof_result != 0) return proof_result;
  const int runtime_result = runtime_kat(metadata);
  if (runtime_result != 0) return runtime_result;
  {
    const uint8_t bits[] = {0xffu, 1u};
    const BittensorMetalBitSequenceInput input = {9u, INPUT(bits)};
    metadata = NULL;
    CHECK(bittensor_metal_metadata_init(INPUT(rococo_v15), (BittensorMetalMutSlice){NULL, 0u}, &required, &metadata) ==
          BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE);
    CHECK(required <= sizeof(workspace) && metadata == NULL);
    OK(bittensor_metal_metadata_init(INPUT(rococo_v15), BITTENSOR_METAL_BUF(workspace), &required, &metadata));
    OK(bittensor_metal_metadata_value_encoder_cursor_type_init(metadata, 225u, BITTENSOR_METAL_BUF(output), &encoder));
    OK(bittensor_metal_metadata_value_encoder_cursor_bit_sequence_push(&encoder, &input, &written));
    OK(bittensor_metal_metadata_value_encode(&encoder, &written, &error_offset));
    CHECK(written == 3u && memcmp(output, "\x24\xff\x01", 3u) == 0);
    OK(bittensor_metal_metadata_value_cursor_type_init(metadata, 225u, BITTENSOR_METAL_SLICE(output, written), &cursor));
    OK(bittensor_metal_metadata_value_cursor_next(&cursor, &node, &has_value));
    CHECK(has_value == 1u && node.value.kind == BITTENSOR_METAL_VALUE_KIND_BIT_SEQUENCE);
    CHECK(node.value.primitive_value.bit_sequence.bit_len == 9u && node.value.primitive_value.bit_sequence.bytes.len == 2u && memcmp(node.value.primitive_value.bit_sequence.bytes.ptr, bits, 2u) == 0);
  }
  const int bit_sequence_result = bit_sequence_kat();
  if (bit_sequence_result != 0) return bit_sequence_result;
  return 0;
}
