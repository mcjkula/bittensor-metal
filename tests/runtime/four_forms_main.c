#include "bittensor_forms.h"
#include <stdint.h>
#include <string.h>
#define REQUIRE(x) do { if (!(x)) return __LINE__; } while (0)

int generated_forms_c_consumer(void) {
  uint8_t out[8];
  size_t written = 0;
  BtFormsCharacterArgs character = {UINT32_C(0x10ffff)};
  const uint8_t expected_character[] = {1, 2, 255, 255, 16, 0};
  REQUIRE(bt_forms_call_character_encode(&character, out) == BT_STATUS_OK);
  REQUIRE(memcmp(out, expected_character, sizeof expected_character) == 0);
  const uint32_t invalid_characters[] = {UINT32_C(0xd800), UINT32_C(0x110000)};
  for (size_t i = 0; i < 2; ++i) {
    character.value = invalid_characters[i];
    memset(out, 0xa5, sizeof out);
    REQUIRE(bt_forms_call_character_encode(&character, out) == BT_STATUS_RUNTIME_ENCODE_MISMATCH);
    for (size_t j = 0; j < sizeof out; ++j) REQUIRE(out[j] == 0xa5);
  }
  uint32_t decoded_character = 0;
  REQUIRE(bt_forms_api_forms_character_decode((BtSlice){expected_character + 2, 4}, &decoded_character) == BT_STATUS_OK);
  REQUIRE(decoded_character == UINT32_C(0x10ffff));
  const uint8_t surrogate[] = {0, 216, 0, 0};
  decoded_character = UINT32_C(0xa5a5a5a5);
  REQUIRE(bt_forms_api_forms_character_decode((BtSlice){surrogate, sizeof surrogate}, &decoded_character) == BT_STATUS_RUNTIME_DECODE_MALFORMED);
  REQUIRE(decoded_character == UINT32_C(0xa5a5a5a5));

  const uint8_t packed[] = {5}, invalid_packed[] = {133};
  BtFormsBitsArgs bits = {{3, {packed, sizeof packed}}};
  const uint8_t expected_bits[] = {1, 3, 12, 5};
  REQUIRE(bt_forms_call_bits_encode(&bits, (BtMutSlice){out, 4}, &written) == BT_STATUS_OK);
  REQUIRE(written == 4 && memcmp(out, expected_bits, written) == 0);
  bits.value.storage = (BtSlice){invalid_packed, sizeof invalid_packed};
  memset(out, 0xa5, sizeof out);
  written = 0xa5;
  REQUIRE(bt_forms_call_bits_encode(&bits, (BtMutSlice){out, sizeof out}, &written) == BT_STATUS_RUNTIME_ENCODE_MISMATCH);
  REQUIRE(written == 0xa5);
  for (size_t i = 0; i < sizeof out; ++i) REQUIRE(out[i] == 0xa5);
  bits.value.storage = (BtSlice){packed, sizeof packed};
  REQUIRE(bt_forms_call_bits_encode(&bits, (BtMutSlice){out, 3}, &written) == BT_STATUS_OUTPUT_TOO_SMALL);
  REQUIRE(written == 4);
  for (size_t i = 0; i < sizeof out; ++i) REQUIRE(out[i] == 0xa5);
  BtFormsBits bit_view;
  REQUIRE(bt_forms_api_forms_bits_decode((BtSlice){expected_bits + 2, 2}, &bit_view) == BT_STATUS_OK);
  REQUIRE(bit_view.bit_length == 3 && bit_view.storage.ptr == expected_bits + 3 && bit_view.storage.len == 1);
  const uint8_t invalid_bits[][3] = {{12, 133, 0}, {12, 0, 0}, {13, 0, 5}, {12, 5, 0}};
  const size_t invalid_bits_lengths[] = {2, 1, 3, 3};
  for (size_t i = 0; i < 4; ++i) {
    memset(&bit_view, 0xa5, sizeof bit_view);
    unsigned char saved[sizeof bit_view];
    memcpy(saved, &bit_view, sizeof saved);
    REQUIRE(bt_forms_api_forms_bits_decode((BtSlice){invalid_bits[i], invalid_bits_lengths[i]}, &bit_view) == BT_STATUS_RUNTIME_DECODE_MALFORMED);
    REQUIRE(memcmp(saved, &bit_view, sizeof saved) == 0);
  }

  BtFormsDynamicArrayCursor array;
  REQUIRE(bt_forms_custom_dynamic_array_decode(&array) == BT_STATUS_OK);
  const uint8_t expected_elements[] = {1, 2, 3};
  size_t offset = 0;
  for (size_t i = 0; i < 2; ++i) {
    BtSlice inner = {0};
    BtBool has = 0;
    REQUIRE(bt_forms_dynamic_array_cursor_next(&array, &inner, &has) == BT_STATUS_OK && has == BT_BOOL_TRUE);
    REQUIRE(inner.len == (i == 0 ? 2u : 1u));
    for (size_t j = 0; j < inner.len; ++j) REQUIRE(inner.ptr[j] == expected_elements[offset++]);
  }
  REQUIRE(offset == sizeof expected_elements);
  BtSlice inner;
  memset(&inner, 0xa5, sizeof inner);
  unsigned char saved_end[sizeof inner];
  memcpy(saved_end, &inner, sizeof saved_end);
  BtBool has = BT_BOOL_TRUE;
  REQUIRE(bt_forms_dynamic_array_cursor_next(&array, &inner, &has) == BT_STATUS_OK && has == BT_BOOL_FALSE);
  REQUIRE(memcmp(saved_end, &inner, sizeof saved_end) == 0);
  const uint8_t late_bad_array[] = {8, 1, 2, 8, 3};
  memset(&array, 0xa5, sizeof array);
  unsigned char saved_array[sizeof array];
  memcpy(saved_array, &array, sizeof array);
  REQUIRE(bt_forms_api_forms_dynamic_array_decode((BtSlice){late_bad_array, sizeof late_bad_array}, &array) == BT_STATUS_RUNTIME_DECODE_MALFORMED);
  REQUIRE(memcmp(saved_array, &array, sizeof array) == 0);
  REQUIRE(bt_forms_custom_dynamic_array_decode(&array) == BT_STATUS_OK);
  array.storage[0] ^= 0xffu;
  has = 0xa5;
  memset(&inner, 0xa5, sizeof inner);
  unsigned char saved_inner[sizeof inner];
  memcpy(saved_inner, &inner, sizeof saved_inner);
  REQUIRE(bt_forms_dynamic_array_cursor_next(&array, &inner, &has) == BT_STATUS_INVALID_ARGUMENT);
  REQUIRE(has == 0xa5 && memcmp(saved_inner, &inner, sizeof saved_inner) == 0);

  BtFormsNamedCompactArgs compact = {{63}};
  const uint8_t expected_compact[] = {1, 4, 252};
  REQUIRE(bt_forms_call_named_compact_encode(&compact, (BtMutSlice){out, sizeof out}, &written) == BT_STATUS_OK);
  REQUIRE(written == sizeof expected_compact && memcmp(out, expected_compact, written) == 0);
  compact.value.value = UINT32_MAX;
  const uint8_t expected_maximum[] = {1, 4, 3, 255, 255, 255, 255};
  REQUIRE(bt_forms_call_named_compact_encode(&compact, (BtMutSlice){out, 7}, &written) == BT_STATUS_OK);
  REQUIRE(written == sizeof expected_maximum && memcmp(out, expected_maximum, written) == 0);
  memset(out, 0xa5, sizeof out);
  written = 0xa5;
  REQUIRE(bt_forms_call_named_compact_encode(&compact, (BtMutSlice){out, 6}, &written) == BT_STATUS_OUTPUT_TOO_SMALL);
  REQUIRE(written == 7);
  for (size_t i = 0; i < sizeof out; ++i) REQUIRE(out[i] == 0xa5);
  BtFormsCompactAmount compact_value;
  REQUIRE(bt_forms_api_forms_named_compact_decode((BtSlice){expected_compact + 2, 1}, &compact_value) == BT_STATUS_OK && compact_value.value == 63);
  const uint8_t invalid_compact[][2] = {{253, 0}, {252, 0}, {255, 0}};
  const size_t invalid_compact_lengths[] = {2, 2, 1};
  for (size_t i = 0; i < 3; ++i) {
    memset(&compact_value, 0xa5, sizeof compact_value);
    unsigned char saved[sizeof compact_value];
    memcpy(saved, &compact_value, sizeof saved);
    REQUIRE(bt_forms_api_forms_named_compact_decode((BtSlice){invalid_compact[i], invalid_compact_lengths[i]}, &compact_value) == BT_STATUS_RUNTIME_DECODE_MALFORMED);
    REQUIRE(memcmp(saved, &compact_value, sizeof saved) == 0);
  }

  BtFormsNestedArrayArgs nested = {{{{1, 2}}, {{3, 4}}}};
  uint8_t nested_out[18];
  const uint8_t expected_nested[] = {1, 5, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0, 4, 0, 0, 0};
  REQUIRE(bt_forms_call_nested_array_encode(&nested, nested_out) == BT_STATUS_OK);
  REQUIRE(memcmp(nested_out, expected_nested, sizeof expected_nested) == 0);
  BtFormsNestedArray decoded_nested;
  REQUIRE(bt_forms_api_forms_nested_array_decode((BtSlice){nested_out + 2, 16}, &decoded_nested) == BT_STATUS_OK);
  REQUIRE(decoded_nested.items[0].items[0] == 1 && decoded_nested.items[1].items[1] == 4);
  memset(&decoded_nested, 0xa5, sizeof decoded_nested);
  unsigned char saved_nested[sizeof decoded_nested];
  memcpy(saved_nested, &decoded_nested, sizeof saved_nested);
  REQUIRE(bt_forms_api_forms_nested_array_decode((BtSlice){nested_out + 2, 15}, &decoded_nested) == BT_STATUS_RUNTIME_DECODE_MALFORMED);
  REQUIRE(memcmp(saved_nested, &decoded_nested, sizeof saved_nested) == 0);

  for (size_t length = 0; length <= 3; length += 3) {
    BtFormsUnitSequenceArgs empty_tuple = {{length}};
    BtFormsNamedUnitSequenceArgs empty_record = {{length}};
    const uint8_t expected_tuple[] = {1, 6, (uint8_t)(length * 4)};
    const uint8_t expected_record[] = {1, 7, (uint8_t)(length * 4)};
    memset(out, 0xa5, sizeof out);
    written = 0xa5;
    REQUIRE(bt_forms_call_unit_sequence_encode(&empty_tuple, (BtMutSlice){out, sizeof out}, &written) == BT_STATUS_OK);
    REQUIRE(written == sizeof expected_tuple && memcmp(out, expected_tuple, written) == 0 && out[written] == 0xa5);
    memset(out, 0xa5, sizeof out);
    written = 0xa5;
    REQUIRE(bt_forms_call_named_unit_sequence_encode(&empty_record, (BtMutSlice){out, sizeof out}, &written) == BT_STATUS_OK);
    REQUIRE(written == sizeof expected_record && memcmp(out, expected_record, written) == 0 && out[written] == 0xa5);
    memset(out, 0xa5, sizeof out);
    written = 0xa5;
    REQUIRE(bt_forms_call_named_unit_sequence_encode(&empty_record, (BtMutSlice){out, 2}, &written) == BT_STATUS_OUTPUT_TOO_SMALL);
    REQUIRE(written == 3);
    for (size_t i = 0; i < sizeof out; ++i) REQUIRE(out[i] == 0xa5);
  }
  return 0;
}
