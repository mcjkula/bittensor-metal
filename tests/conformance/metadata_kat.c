#include "c_api_kat.h"
#include "bit_sequence_kat.h"
#include "c_fixtures.h"

#include <stddef.h>
#include <stdlib.h>

#if UINTPTR_MAX == UINT64_MAX
_Static_assert(sizeof(BtValueNode) == 40u, "BtValueNode size");
_Static_assert(_Alignof(BtValueNode) == 8u, "BtValueNode alignment");
_Static_assert(offsetof(BtValueNode, child_count) == 0u, "child_count offset");
_Static_assert(offsetof(BtValueNode, kind) == 4u, "kind offset");
_Static_assert(offsetof(BtValueNode, primitive) == 5u, "primitive offset");
_Static_assert(offsetof(BtValueNode, compact_kind) == 5u, "compact_kind offset");
_Static_assert(offsetof(BtValueNode, variant_index) == 5u, "variant_index offset");
_Static_assert(offsetof(BtValueNode, primitive_value) == 8u, "primitive_value offset");
_Static_assert(offsetof(BtValueNode, compact_le) == 8u, "compact_le offset");
_Static_assert(sizeof(BtCursorNode) == 112u, "BtCursorNode size");
_Static_assert(_Alignof(BtCursorNode) == 8u, "BtCursorNode alignment");
_Static_assert(offsetof(BtCursorNode, value) == 0u, "value offset");
_Static_assert(offsetof(BtCursorNode, encoded) == 40u, "encoded offset");
_Static_assert(offsetof(BtCursorNode, field_name) == 56u, "field_name offset");
_Static_assert(offsetof(BtCursorNode, type_name) == 72u, "type_name offset");
_Static_assert(offsetof(BtCursorNode, variant_name) == 88u, "variant_name offset");
_Static_assert(offsetof(BtCursorNode, type_id) == 104u, "type_id offset");
_Static_assert(offsetof(BtCursorNode, depth) == 108u, "depth offset");
#endif

int metadata_kat(void) {
  BT_ALIGN(8)
  uint8_t workspace[sizeof(size_t) == 8u ? 148850u : 137302u];
  const BtMetadata *metadata = NULL;
  uint8_t output[256], decoded[64];
  uint32_t type_id = 0u, error_offset = 0u, version = 0u;
  uint16_t prefix = 0u;
  uint8_t index = 0u;
  size_t required = 0u, written = 0u;
  BtBool has_value = BT_BOOL_FALSE;
  BtSlice name;
  BtValueCursor cursor;
  BtValueEncoderCursor encoder;
  BtCursorNode node;
  BtTypePathCursor path;
  const BtMetadataCall call = {BT_LIT("System"), BT_LIT("remark")};
  const BtMetadataStorageEntry entry = {BT_LIT("System"), BT_LIT("Account")};
  const BtMetadataConstant constant = {BT_LIT("System"), BT_LIT("SS58Prefix")};
  const BtMetadataRuntimeApiMethod api = {BT_LIT("AccountNonceApi"), BT_LIT("account_nonce")};
  const BtMetadataViewFunction view = {BT_LIT("Proxy"), BT_LIT("is_superset")};
  const uint8_t account[32] = {1u};
  const uint8_t u32_value[] = {42u, 0u, 0u, 0u};
  const uint8_t zero[] = {0u};

  CHECK(bt_metadata_workspace_align() == sizeof(size_t));
  CHECK(bt_metadata_init(INPUT(metadata_bytes), (BtMutSlice){NULL, 0u}, &required, &metadata) ==
        BT_STATUS_INSUFFICIENT_WORKSPACE);
  CHECK(required <= sizeof(workspace) && metadata == NULL);
  OK(bt_metadata_init(INPUT(metadata_bytes), BT_MUT_ARRAY(workspace), &required, &metadata));
  CHECK(metadata != NULL);
  OK(bt_metadata_ss58_prefix(metadata, &prefix));
  CHECK(prefix == 42u);
  OK(bt_metadata_spec_version(metadata, &version));
  CHECK(version == 499u);
  OK(bt_metadata_transaction_version(metadata, &version));
  CHECK(version == 2u);
  OK(bt_metadata_call_type_id(metadata, &call, &type_id));
  CHECK(type_id == 149u);
  OK(bt_metadata_variant_index(metadata, type_id, BT_LIT("System"), &index));
  CHECK(index == 0u);
  OK(bt_metadata_variant_name(metadata, type_id, index, &name));
  CHECK(name.len == 6u && memcmp(name.ptr, "System", 6u) == 0);
  OK(bt_metadata_pallet_name(metadata, 0u, &name));
  CHECK(name.len == 6u && memcmp(name.ptr, "System", 6u) == 0);
  OK(bt_metadata_type_path_cursor_type_init(metadata, type_id, &path));
  OK(bt_type_path_cursor_next(&path, &name, &has_value));
  CHECK(has_value == 1u && name.len == 22u && memcmp(name.ptr, "node_subtensor_runtime", 22u) == 0);

  OK(bt_metadata_storage_entry_type_id(metadata, &entry, &type_id));
  CHECK(type_id == 3u);
  OK(bt_metadata_constant_type_id(metadata, &constant, &type_id));
  OK(bt_metadata_value_cursor_constant_init(metadata, &constant, &cursor, &name));
  CHECK(name.len == 2u && memcmp(name.ptr, "\x2a\x00", 2u) == 0);
  OK(bt_value_cursor_next(&cursor, &node, &has_value));
  CHECK(has_value == 1u && node.type_id == type_id && node.value.primitive_value.u16 == 42u);
  OK(bt_metadata_runtime_api_method_type_id(metadata, &api, &type_id));
  OK(bt_metadata_value_cursor_runtime_api_result_init(metadata, &api, INPUT(u32_value), &cursor));
  OK(bt_value_cursor_next(&cursor, &node, &has_value));
  CHECK(has_value == 1u && node.type_id == type_id && node.value.primitive_value.u32 == 42u);
  OK(bt_metadata_pallet_event_type_id(metadata, BT_LIT("System"), &type_id));
  OK(bt_metadata_variant_index(metadata, type_id, BT_LIT("CodeUpdated"), &index));
  OK(bt_metadata_value_cursor_event_init(metadata, BT_LIT("System"), BT_SLICE(&index, 1u), &cursor));
  OK(bt_value_cursor_next(&cursor, &node, &has_value));
  CHECK(has_value == 1u && node.variant_name.len == 11u && memcmp(node.variant_name.ptr, "CodeUpdated", 11u) == 0);
  OK(bt_metadata_pallet_error_type_id(metadata, BT_LIT("Balances"), &type_id));
  OK(bt_metadata_variant_index(metadata, type_id, BT_LIT("InsufficientBalance"), &index));
  OK(bt_metadata_value_cursor_pallet_error_init(metadata, BT_LIT("Balances"), BT_SLICE(&index, 1u), &cursor));
  OK(bt_value_cursor_next(&cursor, &node, &has_value));
  CHECK(has_value == 1u && node.variant_name.len == 19u && memcmp(node.variant_name.ptr, "InsufficientBalance", 19u) == 0);

  OK(bt_metadata_value_encoder_cursor_call_init(metadata, &call, BT_MUT_ARRAY(output), &encoder));
  OK(bt_metadata_value_encoder_cursor_encoded_push(&encoder, BT_LIT("\x0c\x01\x02\x03"), &written));
  OK(bt_metadata_value_encode(&encoder, &written, &error_offset));
  CHECK(written == sizeof(metadata_call) && memcmp(output, metadata_call, written) == 0);
  OK(bt_metadata_value_cursor_call_init(metadata, BT_SLICE(output, written), &cursor));
  OK(bt_value_cursor_next(&cursor, &node, &has_value));
  CHECK(has_value == 1u && node.value.kind == BT_VALUE_KIND_VARIANT);
  {
    BtValueCursor copied = cursor;
    BtCursorNode nodes[8];
    BtBool done = 0u, skipped = 0u;
    OK(bt_value_cursor_next_many(&copied, (BtCursorNodeMutSlice){nodes, 8u}, &required, &done));
    CHECK(required == 5u && done == 1u);
    OK(bt_value_cursor_skip(&cursor, &skipped));
    CHECK(skipped == 1u);
    OK(bt_value_cursor_next(&cursor, &node, &has_value));
    CHECK(has_value == 0u);
  }
  OK(bt_metadata_value_encoder_cursor_storage_key_init(metadata, &entry, BT_MUT_ARRAY(output), &encoder));
  OK(bt_metadata_value_encoder_cursor_encoded_push(&encoder, INPUT(account), &written));
  OK(bt_metadata_value_encode(&encoder, &written, &error_offset));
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
    BtByteSequenceExtent parts;
    lengths[0] = SIZE_MAX;
    memset(decoded, 0xa5, sizeof(decoded));
    CHECK(bt_metadata_storage_key_decode(metadata, &entry, BT_SLICE(output, written),
        (BtMutSlice){NULL, 0u}, (BtSizeMutSlice){lengths, 1u},
        &parts) == BT_STATUS_OUTPUT_TOO_SMALL);
    CHECK(parts.count == 1u && parts.byte_count == 32u && lengths[0] == SIZE_MAX);
    for (size_t i = 0u; i < sizeof(decoded); ++i) CHECK(decoded[i] == 0xa5u);
    OK(bt_metadata_storage_key_decode(metadata, &entry, BT_SLICE(output, written), BT_MUT_ARRAY(decoded),
        (BtSizeMutSlice){lengths, 1u}, &parts));
    CHECK(parts.count == 1u && parts.byte_count == 32u && lengths[0] == 32u && memcmp(decoded, account, 32u) == 0);
  }
  OK(bt_metadata_value_encoder_cursor_runtime_api_input_init(metadata, &api, BT_MUT_ARRAY(output), &encoder));
  OK(bt_metadata_value_encoder_cursor_encoded_push(&encoder, INPUT(account), &written));
  OK(bt_metadata_value_encode(&encoder, &written, &error_offset));
  CHECK(written == 32u && memcmp(output, account, 32u) == 0);
  {
    uint8_t request[256];
    const char expected[] = "{\"jsonrpc\":\"2.0\",\"id\":7,\"method\":\"state_call\",\"params\":[\"AccountNonceApi_account_nonce\","
      "\"0x0100000000000000000000000000000000000000000000000000000000000000\",null]}";
    OK(bt_rpc_state_call_request_encode(&api, BT_SLICE(output, written), NULL, 7u, BT_MUT_ARRAY(request), &required));
    CHECK(required == sizeof(expected) - 1u && memcmp(request, expected, required) == 0);
  }

  OK(bt_metadata_value_encoder_cursor_view_function_input_init(metadata, &view, BT_MUT_ARRAY(output), &encoder));
  OK(bt_metadata_value_encoder_cursor_encoded_push(&encoder, INPUT(zero), &written));
  OK(bt_metadata_value_encoder_cursor_encoded_push(&encoder, INPUT(zero), &written));
  OK(bt_metadata_value_encode(&encoder, &written, &error_offset));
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
    OK(bt_metadata_value_cursor_view_function_result_init(metadata, &view, BT_SLICE(&boolean, 1u), &cursor));
    OK(bt_value_cursor_next(&cursor, &node, &has_value));
    CHECK(has_value == 1u && node.value.primitive_value.boolean == boolean);
  }

  OK(bt_metadata_value_encoder_cursor_type_init(metadata, 6u, BT_MUT_ARRAY(output), &encoder));
  OK(bt_metadata_value_encoder_cursor_composite_push(&encoder, &written));
  {
    const BtPrimitive value = {.u64 = 42u};
    OK(bt_metadata_value_encoder_cursor_primitive_push(&encoder, BT_PRIMITIVE_KIND_U64, &value, &written));
  }
  OK(bt_metadata_value_encode(&encoder, &written, &error_offset));
  CHECK(written == 8u && memcmp(output, "\x2a\x00\x00\x00\x00\x00\x00\x00", 8u) == 0);
  OK(bt_metadata_value_encoder_cursor_type_init(metadata, 1u, BT_MUT_ARRAY(output), &encoder));
  OK(bt_metadata_value_encoder_cursor_bytes_push(&encoder, INPUT(account), &written));
  OK(bt_metadata_value_encode(&encoder, &written, &error_offset));
  CHECK(written == 32u && memcmp(output, account, 32u) == 0);
  OK(bt_metadata_value_cursor_type_init(metadata, 0u, BT_SLICE(output, written), &cursor));
  OK(bt_value_cursor_next(&cursor, &node, &has_value));
  CHECK(has_value == 1u && node.type_id == 0u && node.value.kind == BT_VALUE_KIND_COMPOSITE && node.value.child_count == 1u);
  OK(bt_metadata_value_encoder_cursor_type_init(metadata, 19u, BT_MUT_ARRAY(output), &encoder));
  OK(bt_metadata_value_encoder_cursor_array_push(&encoder, &written));
  for (uint8_t i = 0u; i < 4u; ++i) {
    const BtPrimitive value = {.u8 = i};
    OK(bt_metadata_value_encoder_cursor_primitive_push(&encoder, BT_PRIMITIVE_KIND_U8, &value, &written));
  }
  OK(bt_metadata_value_encode(&encoder, &written, &error_offset));
  CHECK(written == 4u && memcmp(output, "\x00\x01\x02\x03", 4u) == 0);
  OK(bt_metadata_value_encoder_cursor_type_init(metadata, 48u, BT_MUT_ARRAY(output), &encoder));
  OK(bt_metadata_value_encoder_cursor_tuple_push(&encoder, &written));
  OK(bt_metadata_value_encode(&encoder, &written, &error_offset));
  CHECK(written == 0u);
  OK(bt_metadata_value_encoder_cursor_type_init(metadata, 15u, BT_MUT_ARRAY(output), &encoder));
  OK(bt_metadata_value_encoder_cursor_sequence_push(&encoder, 1u, &written));
  {
    const BtPrimitive value = {.u8 = 1u};
    OK(bt_metadata_value_encoder_cursor_primitive_push(&encoder, BT_PRIMITIVE_KIND_U8, &value, &written));
  }
  OK(bt_metadata_value_encode(&encoder, &written, &error_offset));
  CHECK(written == 2u && output[0] == 4u && output[1] == 1u);
  OK(bt_metadata_value_encoder_cursor_type_init(metadata, 130u, BT_MUT_ARRAY(output), &encoder));
  {
    const uint8_t integer[16] = {42u};
    OK(bt_metadata_value_encoder_cursor_compact_push(&encoder, BT_COMPACT_KIND_U32, integer, &written));
    OK(bt_metadata_value_encode(&encoder, &written, &error_offset));
    CHECK(written == 1u && output[0] == 168u);
  }
  OK(bt_metadata_pallet_error_type_id(metadata, BT_LIT("Balances"), &type_id));
  OK(bt_metadata_value_encoder_cursor_type_init(metadata, type_id, BT_MUT_ARRAY(output), &encoder));
  OK(bt_metadata_value_encoder_cursor_variant_push(&encoder, index, &written));
  OK(bt_metadata_value_encode(&encoder, &written, &error_offset));
  CHECK(written == 1u && output[0] == index);
  {
    const BtMetadataStorageEntry issuance = {BT_LIT("Balances"), BT_LIT("TotalIssuance")};
    const uint8_t value[8] = {42u};
    OK(bt_metadata_value_cursor_storage_init(metadata, &issuance, INPUT(value), &cursor));
    OK(bt_value_cursor_next(&cursor, &node, &has_value));
    CHECK(has_value == 1u && node.value.kind == BT_VALUE_KIND_COMPOSITE);
    OK(bt_value_cursor_next(&cursor, &node, &has_value));
    CHECK(has_value == 1u && node.value.primitive_value.u64 == 42u && node.encoded.len == 8u && memcmp(node.encoded.ptr, value, 8u) == 0);
  }
  {
    BtH256 root;
    memcpy(root.bytes, state_root, 32u);
    OK(bt_metadata_storage_proof_verify(&root, INPUT(storage_key),
        (BtSliceSlice){state_nodes, sizeof(state_nodes) / sizeof(state_nodes[0])}, &name));
    CHECK(name.len == sizeof(storage_value) && memcmp(name.ptr, storage_value, name.len) == 0);
    const BtSlice before = name;
    const size_t node_count = sizeof(state_nodes) / sizeof(state_nodes[0]);
    BtSlice *nodes = malloc(sizeof(state_nodes));
    uint8_t *nested = malloc(1u);
    CHECK(nodes != NULL && nested != NULL && node_count >= 2u);
    memcpy(nodes, state_nodes, sizeof(state_nodes));
    *nested = 0xa5u;
    for (size_t record = 0u; record < 2u; ++record) {
      const BtSlice saved = nodes[record];
      for (size_t invalid = 0u; invalid < 3u; ++invalid) {
        nodes[record] = (BtSlice){invalid == 0u ? (const uint8_t *)&name : invalid == 1u ? NULL : nested, invalid == 2u ? SIZE_MAX : 1u};
        CHECK(bt_metadata_storage_proof_verify(&root, INPUT(storage_key),
            (BtSliceSlice){nodes, node_count}, &name) == (invalid == 0u ? BT_STATUS_OVERLAPPING_RANGES : BT_STATUS_INVALID_ARGUMENT));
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
    const BtBitSequenceInput input = {1u, INPUT(bits)};
    OK(bt_metadata_value_encoder_cursor_type_init(metadata, 10u, BT_MUT_ARRAY(encoded), &encoder));
    BtValueEncoderCursor invalid = {0};
    const BtValueEncoderCursor invalid_before = invalid;
    written = 99u;
    CHECK(bt_metadata_value_encoder_cursor_bit_sequence_push(&invalid, &input, &written) == BT_STATUS_INVALID_ARGUMENT);
    CHECK(written == 99u && memcmp(&invalid, &invalid_before, sizeof(invalid)) == 0);
    const BtValueEncoderCursor before = encoder;
    written = 99u;
    CHECK(bt_metadata_value_encoder_cursor_bit_sequence_push(&encoder, &input, &written) == BT_STATUS_RUNTIME_ENCODE_MISMATCH);
    CHECK(written == 99u && encoded[0] == 0xa5u && memcmp(&encoder, &before, sizeof(encoder)) == 0);
    const BtPrimitive value = {.boolean = 1u};
    OK(bt_metadata_value_encoder_cursor_primitive_push(&encoder, BT_PRIMITIVE_KIND_BOOL, &value, &written));
    OK(bt_metadata_value_encode(&encoder, &written, &error_offset));
    CHECK(written == 1u && encoded[0] == 1u);
  }
  const int proof_result = metadata_proof_kat(metadata);
  if (proof_result != 0) return proof_result;
  const int runtime_result = runtime_kat(metadata);
  if (runtime_result != 0) return runtime_result;
  {
    const uint8_t bits[] = {0xffu, 1u};
    const BtBitSequenceInput input = {9u, INPUT(bits)};
    metadata = NULL;
    CHECK(bt_metadata_init(INPUT(rococo_v15), (BtMutSlice){NULL, 0u}, &required, &metadata) ==
          BT_STATUS_INSUFFICIENT_WORKSPACE);
    CHECK(required <= sizeof(workspace) && metadata == NULL);
    OK(bt_metadata_init(INPUT(rococo_v15), BT_MUT_ARRAY(workspace), &required, &metadata));
    OK(bt_metadata_value_encoder_cursor_type_init(metadata, 225u, BT_MUT_ARRAY(output), &encoder));
    OK(bt_metadata_value_encoder_cursor_bit_sequence_push(&encoder, &input, &written));
    OK(bt_metadata_value_encode(&encoder, &written, &error_offset));
    CHECK(written == 3u && memcmp(output, "\x24\xff\x01", 3u) == 0);
    OK(bt_metadata_value_cursor_type_init(metadata, 225u, BT_SLICE(output, written), &cursor));
    OK(bt_value_cursor_next(&cursor, &node, &has_value));
    CHECK(has_value == 1u && node.value.kind == BT_VALUE_KIND_BIT_SEQUENCE);
    CHECK(node.value.primitive_value.bit_sequence.bit_len == 9u && node.value.primitive_value.bit_sequence.bytes.len == 2u && memcmp(node.value.primitive_value.bit_sequence.bytes.ptr, bits, 2u) == 0);
  }
  const int bit_sequence_result = bit_sequence_kat();
  if (bit_sequence_result != 0) return bit_sequence_result;
  return 0;
}
