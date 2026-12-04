#include "bittensor_metal_forms.h"
#include <stdint.h>
#include <string.h>
#define REQUIRE(x) do { if (!(x)) return __LINE__; } while (0)

int generated_forms_c_consumer(void) {
  uint8_t out[8];
  size_t written = 0;
  BittensorMetalFormsFormsCharacterArguments character = {{UINT32_C(0x10ffff)}};
  const uint8_t expected_character[] = {1, 2, 255, 255, 16, 0};
  REQUIRE(bittensor_metal_forms_call_forms_character_encode(&character, out) == BITTENSOR_METAL_STATUS_OK);
  REQUIRE(memcmp(out, expected_character, sizeof expected_character) == 0);
  const uint32_t invalid_characters[] = {UINT32_C(0xd800), UINT32_C(0x110000)};
  for (size_t i = 0; i < 2; ++i) {
    character.value.value = invalid_characters[i];
    memset(out, 0xa5, sizeof out);
    REQUIRE(bittensor_metal_forms_call_forms_character_encode(&character, out) == BITTENSOR_METAL_STATUS_RUNTIME_ENCODE_MISMATCH);
    for (size_t j = 0; j < sizeof out; ++j) REQUIRE(out[j] == 0xa5);
  }
  BittensorMetalFormsChar decoded_character = {0};
  REQUIRE(bittensor_metal_forms_runtime_api_forms_character_decode((BittensorMetalSlice){expected_character + 2, 4}, &decoded_character) == BITTENSOR_METAL_STATUS_OK);
  REQUIRE(decoded_character.value == UINT32_C(0x10ffff));
  const uint8_t surrogate[] = {0, 216, 0, 0};
  decoded_character.value = UINT32_C(0xa5a5a5a5);
  REQUIRE(bittensor_metal_forms_runtime_api_forms_character_decode((BittensorMetalSlice){surrogate, sizeof surrogate}, &decoded_character) == BITTENSOR_METAL_STATUS_RUNTIME_DECODE_MALFORMED);
  REQUIRE(decoded_character.value == UINT32_C(0xa5a5a5a5));

  const uint8_t packed[] = {5}, invalid_packed[] = {133};
  BittensorMetalFormsFormsBitsArguments bits = {{3, {packed, sizeof packed}}};
  const uint8_t expected_bits[] = {1, 3, 12, 5};
  REQUIRE(bittensor_metal_forms_call_forms_bits_encode(&bits, (BittensorMetalMutSlice){out, 4}, &written) == BITTENSOR_METAL_STATUS_OK);
  REQUIRE(written == 4 && memcmp(out, expected_bits, written) == 0);
  bits.value.storage = (BittensorMetalSlice){invalid_packed, sizeof invalid_packed};
  memset(out, 0xa5, sizeof out); written = 0xa5;
  REQUIRE(bittensor_metal_forms_call_forms_bits_encode(&bits, (BittensorMetalMutSlice){out, sizeof out}, &written) == BITTENSOR_METAL_STATUS_RUNTIME_ENCODE_MISMATCH);
  REQUIRE(written == 0xa5);
  for (size_t i = 0; i < sizeof out; ++i) REQUIRE(out[i] == 0xa5);
  bits.value.storage = (BittensorMetalSlice){packed, sizeof packed};
  REQUIRE(bittensor_metal_forms_call_forms_bits_encode(&bits, (BittensorMetalMutSlice){out, 3}, &written) == BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL);
  REQUIRE(written == 4);
  for (size_t i = 0; i < sizeof out; ++i) REQUIRE(out[i] == 0xa5);
  BittensorMetalFormsBitsView bit_view;
  REQUIRE(bittensor_metal_forms_runtime_api_forms_bits_decode((BittensorMetalSlice){expected_bits + 2, 2}, &bit_view) == BITTENSOR_METAL_STATUS_OK);
  REQUIRE(bit_view.bit_length == 3 && bit_view.storage.ptr == expected_bits + 3 && bit_view.storage.len == 1);
  const uint8_t invalid_bits[][3] = {{12, 133, 0}, {12, 0, 0}, {13, 0, 5}, {12, 5, 0}};
  const size_t invalid_bits_lengths[] = {2, 1, 3, 3};
  for (size_t i = 0; i < 4; ++i) {
    memset(&bit_view, 0xa5, sizeof bit_view);
    unsigned char saved[sizeof bit_view]; memcpy(saved, &bit_view, sizeof saved);
    REQUIRE(bittensor_metal_forms_runtime_api_forms_bits_decode((BittensorMetalSlice){invalid_bits[i], invalid_bits_lengths[i]}, &bit_view) == BITTENSOR_METAL_STATUS_RUNTIME_DECODE_MALFORMED);
    REQUIRE(memcmp(saved, &bit_view, sizeof saved) == 0);
  }

  BittensorMetalFormsDynamicArrayCursor array;
  REQUIRE(bittensor_metal_forms_custom_dynamic_array_decode(&array) == BITTENSOR_METAL_STATUS_OK && array.length == 2);
  const uint8_t expected_elements[] = {1, 2, 3};
  size_t offset = 0;
  for (size_t i = 0; i < 2; ++i) {
    BittensorMetalFormsDynamicArrayItemCursor inner;
    BittensorMetalBool has = 0;
    REQUIRE(bittensor_metal_forms_dynamic_array_cursor_next(&array, &inner, &has) == BITTENSOR_METAL_STATUS_OK && has == 1);
    REQUIRE(inner.length == (i == 0 ? 2u : 1u));
    for (size_t j = 0; j < inner.length; ++j) {
      uint8_t item = 0;
      REQUIRE(bittensor_metal_forms_dynamic_array_item_cursor_next(&inner, &item, &has) == BITTENSOR_METAL_STATUS_OK && has == 1);
      REQUIRE(item == expected_elements[offset++]);
    }
    uint8_t item = 0xa5;
    REQUIRE(bittensor_metal_forms_dynamic_array_item_cursor_next(&inner, &item, &has) == BITTENSOR_METAL_STATUS_OK && has == 0 && item == 0xa5);
  }
  REQUIRE(offset == sizeof expected_elements);
  BittensorMetalFormsDynamicArrayItemCursor inner;
  BittensorMetalBool has = 1;
  REQUIRE(bittensor_metal_forms_dynamic_array_cursor_next(&array, &inner, &has) == BITTENSOR_METAL_STATUS_OK && has == 0);
  const uint8_t late_bad_array[] = {8, 1, 2, 8, 3};
  memset(&array, 0xa5, sizeof array);
  unsigned char saved_array[sizeof array]; memcpy(saved_array, &array, sizeof array);
  REQUIRE(bittensor_metal_forms_runtime_api_forms_dynamic_array_decode((BittensorMetalSlice){late_bad_array, sizeof late_bad_array}, &array) == BITTENSOR_METAL_STATUS_RUNTIME_DECODE_MALFORMED);
  REQUIRE(memcmp(saved_array, &array, sizeof array) == 0);
  REQUIRE(bittensor_metal_forms_custom_dynamic_array_decode(&array) == BITTENSOR_METAL_STATUS_OK);
  array.length = 3; has = 0xa5; memset(&inner, 0xa5, sizeof inner);
  unsigned char saved_inner[sizeof inner]; memcpy(saved_inner, &inner, sizeof inner);
  REQUIRE(bittensor_metal_forms_dynamic_array_cursor_next(&array, &inner, &has) == BITTENSOR_METAL_STATUS_INVALID_ARGUMENT);
  REQUIRE(has == 0xa5 && memcmp(saved_inner, &inner, sizeof inner) == 0);

  BittensorMetalFormsFormsNamedCompactArguments compact = {{{63}}};
  const uint8_t expected_compact[] = {1, 4, 252};
  REQUIRE(bittensor_metal_forms_call_forms_named_compact_encode(&compact, (BittensorMetalMutSlice){out, sizeof out}, &written) == BITTENSOR_METAL_STATUS_OK);
  REQUIRE(written == sizeof expected_compact && memcmp(out, expected_compact, written) == 0);
  compact.value.value.value = UINT32_MAX;
  const uint8_t expected_maximum[] = {1, 4, 3, 255, 255, 255, 255};
  REQUIRE(bittensor_metal_forms_call_forms_named_compact_encode(&compact, (BittensorMetalMutSlice){out, 7}, &written) == BITTENSOR_METAL_STATUS_OK);
  REQUIRE(written == sizeof expected_maximum && memcmp(out, expected_maximum, written) == 0);
  memset(out, 0xa5, sizeof out); written = 0xa5;
  REQUIRE(bittensor_metal_forms_call_forms_named_compact_encode(&compact, (BittensorMetalMutSlice){out, 6}, &written) == BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL);
  REQUIRE(written == 7);
  for (size_t i = 0; i < sizeof out; ++i) REQUIRE(out[i] == 0xa5);
  BittensorMetalFormsNamedCompactValue compact_value;
  REQUIRE(bittensor_metal_forms_runtime_api_forms_named_compact_decode((BittensorMetalSlice){expected_compact + 2, 1}, &compact_value) == BITTENSOR_METAL_STATUS_OK && compact_value.value.value == 63);
  const uint8_t invalid_compact[][2] = {{253, 0}, {252, 0}, {255, 0}};
  const size_t invalid_compact_lengths[] = {2, 2, 1};
  for (size_t i = 0; i < 3; ++i) {
    memset(&compact_value, 0xa5, sizeof compact_value);
    unsigned char saved[sizeof compact_value]; memcpy(saved, &compact_value, sizeof saved);
    REQUIRE(bittensor_metal_forms_runtime_api_forms_named_compact_decode((BittensorMetalSlice){invalid_compact[i], invalid_compact_lengths[i]}, &compact_value) == BITTENSOR_METAL_STATUS_RUNTIME_DECODE_MALFORMED);
    REQUIRE(memcmp(saved, &compact_value, sizeof saved) == 0);
  }
  BittensorMetalFormsFormsNestedArrayArguments nested = {{{1, 2, 3, 4}}};
  uint8_t nested_out[18];
  const uint8_t expected_nested[] = {1, 5, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0, 4, 0, 0, 0};
  REQUIRE(bittensor_metal_forms_call_forms_nested_array_encode(&nested, nested_out) == BITTENSOR_METAL_STATUS_OK);
  REQUIRE(memcmp(nested_out, expected_nested, sizeof expected_nested) == 0);
  BittensorMetalFormsNestedArray decoded_nested;
  REQUIRE(bittensor_metal_forms_runtime_api_forms_nested_array_decode((BittensorMetalSlice){nested_out + 2, 16}, &decoded_nested) == BITTENSOR_METAL_STATUS_OK);
  REQUIRE(decoded_nested.value[0] == 1 && decoded_nested.value[3] == 4);
  memset(&decoded_nested, 0xa5, sizeof decoded_nested);
  unsigned char saved_nested[sizeof decoded_nested]; memcpy(saved_nested, &decoded_nested, sizeof saved_nested);
  REQUIRE(bittensor_metal_forms_runtime_api_forms_nested_array_decode((BittensorMetalSlice){nested_out + 2, 15}, &decoded_nested) == BITTENSOR_METAL_STATUS_RUNTIME_DECODE_MALFORMED);
  REQUIRE(memcmp(saved_nested, &decoded_nested, sizeof saved_nested) == 0);
  const uint8_t unit = 0;
  for (size_t length = 0; length <= 3; length += 3) {
    BittensorMetalFormsFormsUnitSequenceArguments empty_tuple = {{&unit, length}};
    BittensorMetalFormsFormsNamedUnitSequenceArguments empty_record = {{&unit, length}};
    const uint8_t expected_tuple[] = {1, 6, (uint8_t)(length * 4)};
    const uint8_t expected_record[] = {1, 7, (uint8_t)(length * 4)};
    memset(out, 0xa5, sizeof out); written = 0xa5;
    REQUIRE(bittensor_metal_forms_call_forms_unit_sequence_encode(&empty_tuple, (BittensorMetalMutSlice){out, sizeof out}, &written) == BITTENSOR_METAL_STATUS_OK);
    REQUIRE(written == sizeof expected_tuple && memcmp(out, expected_tuple, written) == 0 && out[written] == 0xa5);
    memset(out, 0xa5, sizeof out); written = 0xa5;
    REQUIRE(bittensor_metal_forms_call_forms_named_unit_sequence_encode(&empty_record, (BittensorMetalMutSlice){out, sizeof out}, &written) == BITTENSOR_METAL_STATUS_OK);
    REQUIRE(written == sizeof expected_record && memcmp(out, expected_record, written) == 0 && out[written] == 0xa5);
    memset(out, 0xa5, sizeof out); written = 0xa5;
    REQUIRE(bittensor_metal_forms_call_forms_named_unit_sequence_encode(&empty_record, (BittensorMetalMutSlice){out, 2}, &written) == BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL);
    REQUIRE(written == 3);
    for (size_t i = 0; i < sizeof out; ++i) REQUIRE(out[i] == 0xa5);
  }
  return 0;
}
