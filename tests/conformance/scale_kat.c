#include "c_api_kat.h"

int scale_kat(void) {
  uint8_t encoded[128];
  size_t written = 0u, consumed = 0u, count = 0u;
  BtSlice borrowed;

#define FIXED(kind, type, number, ...) do { \
    const uint8_t expected[] = {__VA_ARGS__}; \
    type decoded = 0; \
    CHECK(bt_scale_##kind##_encode(number, NULL) == BT_STATUS_INVALID_ARGUMENT); \
    CHECK(bt_scale_##kind##_decode(NULL, &decoded) == BT_STATUS_INVALID_ARGUMENT); \
    CHECK(decoded == 0); \
    OK(bt_scale_##kind##_encode(number, encoded)); \
    CHECK(memcmp(encoded, expected, sizeof(expected)) == 0); \
    OK(bt_scale_##kind##_decode(encoded, &decoded)); \
    CHECK(decoded == (number)); \
  } while (0)
  FIXED(bool, BtBool, BT_BOOL_TRUE, 1u);
  FIXED(u8, uint8_t, 0xa5u, 0xa5u);
  FIXED(i8, int8_t, -2, 0xfeu);
  FIXED(u16, uint16_t, 0x1234u, 0x34u, 0x12u);
  FIXED(i16, int16_t, -2, 0xfeu, 0xffu);
  FIXED(u32, uint32_t, UINT32_C(0x12345678), 0x78u, 0x56u, 0x34u, 0x12u);
  FIXED(i32, int32_t, -2, 0xfeu, 0xffu, 0xffu, 0xffu);
  FIXED(u64, uint64_t, UINT64_C(0x0123456789abcdef),
        0xefu, 0xcdu, 0xabu, 0x89u, 0x67u, 0x45u, 0x23u, 1u);
  FIXED(i64, int64_t, -2, 0xfeu, 0xffu, 0xffu, 0xffu, 0xffu, 0xffu, 0xffu, 0xffu);
#undef FIXED

  OK(bt_scale_compact_u64_encode(16384u, BT_MUT_ARRAY(encoded), &written));
  CHECK(written == 4u && memcmp(encoded, "\x02\x00\x01\x00", 4u) == 0);
#define COMPACT(kind, type, number, ...) do { \
    const uint8_t expected[] = {__VA_ARGS__}; \
    type decoded = 0; \
    OK(bt_scale_compact_u64_encode(number, BT_MUT_ARRAY(encoded), &written)); \
    CHECK(written == sizeof(expected) && memcmp(encoded, expected, sizeof(expected)) == 0); \
    OK(bt_scale_compact_##kind##_decode( \
        BT_SLICE(encoded, written), &decoded, &consumed)); \
    CHECK(decoded == (number) && consumed == written); \
  } while (0)
  COMPACT(u8, uint8_t, UINT8_MAX, 0xfdu, 0x03u);
  COMPACT(u16, uint16_t, UINT16_MAX, 0xfeu, 0xffu, 0x03u, 0x00u);
  COMPACT(u32, uint32_t, UINT32_MAX, 0x03u, 0xffu, 0xffu, 0xffu, 0xffu);
  COMPACT(u64, uint64_t, UINT64_MAX, 0x13u, 0xffu, 0xffu, 0xffu, 0xffu, 0xffu, 0xffu, 0xffu, 0xffu);
#undef COMPACT
  {
    BtU128 maximum, decoded;
    memset(&maximum, 0xff, sizeof(maximum));
    OK(bt_scale_compact_u128_encode(&maximum, BT_MUT_ARRAY(encoded), &written));
    CHECK(written == 17u && encoded[0] == 0x33u);
    CHECK(memcmp(encoded + 1u, maximum.bytes, 16u) == 0);
    OK(bt_scale_compact_u128_decode(
        BT_SLICE(encoded, written), &decoded, &consumed));
    CHECK(consumed == written && memcmp(&maximum, &decoded, sizeof(maximum)) == 0);
  }

#define SEQUENCE(kind, type, slice_type, mut_slice_type, expected_bytes, ...) do { \
    const uint8_t expected[] = expected_bytes; \
    const type values[] = {__VA_ARGS__}; \
    type decoded[sizeof(values) / sizeof(values[0])]; \
    OK(bt_scale_##kind##_sequence_encode( \
        (slice_type){values, sizeof(values) / sizeof(values[0])}, BT_MUT_ARRAY(encoded), &written)); \
    CHECK(encoded[0] == 12u && written == 1u + sizeof(values)); \
    CHECK(written == sizeof(expected) && memcmp(encoded + 1u, expected, sizeof(expected) - 1u) == 0); \
    OK(bt_scale_##kind##_sequence_decode( \
        BT_SLICE(encoded, written), \
        (mut_slice_type){decoded, sizeof(decoded) / sizeof(decoded[0])}, &count, &consumed)); \
    CHECK(count == 3u && consumed == written && memcmp(values, decoded, sizeof(values)) == 0); \
    enum { alias_count = 2u + (sizeof(size_t) + sizeof(type) - 1u) / sizeof(type), \
           scalar_index = (sizeof(type) + sizeof(size_t) - 1u) / sizeof(size_t) }; \
    union { type values[alias_count]; size_t scalars[scalar_index + 1u]; } aliased; \
    for (size_t i = 0u; i < alias_count; ++i) aliased.values[i] = values[i % 3u]; \
    uint8_t before[sizeof(aliased)], alias_encoded[1u + sizeof(aliased.values)]; \
    memcpy(before, &aliased, sizeof(before)); \
    memset(alias_encoded, 0xa5, sizeof(alias_encoded)); \
    CHECK(bt_scale_##kind##_sequence_encode((slice_type){aliased.values, alias_count}, \
        BT_MUT_ARRAY(alias_encoded), &aliased.scalars[scalar_index]) == BT_STATUS_OVERLAPPING_RANGES); \
    CHECK(memcmp(before, &aliased, sizeof(before)) == 0); \
    for (size_t i = 0u; i < sizeof(alias_encoded); ++i) CHECK(alias_encoded[i] == 0xa5u); \
    for (unsigned scalar = 0u; scalar < 2u; ++scalar) { \
      memset(&aliased, 0xa5, sizeof(aliased)); \
      memcpy(before, &aliased, sizeof(before)); \
      count = 0xa5u; consumed = 0xa5u; \
      CHECK(bt_scale_##kind##_sequence_decode(BT_SLICE(encoded, written), \
          (mut_slice_type){aliased.values, alias_count}, scalar == 0u ? &aliased.scalars[scalar_index] : &count, \
          scalar == 1u ? &aliased.scalars[scalar_index] : &consumed) == BT_STATUS_OVERLAPPING_RANGES); \
      CHECK(memcmp(before, &aliased, sizeof(before)) == 0 && count == 0xa5u && consumed == 0xa5u); \
    } \
  } while (0)
  SEQUENCE(bool, BtBool, BtBoolSlice, BtBoolMutSlice, "\x00\x01\x00", 0u, 1u, 0u);
  SEQUENCE(u16, uint16_t, BtU16Slice, BtU16MutSlice, "\x00\x00\x34\x12\xff\xff", 0u, 0x1234u, UINT16_MAX);
  SEQUENCE(u32, uint32_t, BtU32Slice, BtU32MutSlice, "\x00\x00\x00\x00\x78\x56\x34\x12\xff\xff\xff\xff", 0u, UINT32_C(0x12345678), UINT32_MAX);
  SEQUENCE(u64, uint64_t, BtU64Slice, BtU64MutSlice, "\x00\x00\x00\x00\x00\x00\x00\x00\xef\xcd\xab\x89\x67\x45\x23\x01\xff\xff\xff\xff\xff\xff\xff\xff", 0u, UINT64_C(0x0123456789abcdef), UINT64_MAX);
  SEQUENCE(i8, int8_t, BtI8Slice, BtI8MutSlice, "\x80\xff\x7f", INT8_MIN, -1, INT8_MAX);
  SEQUENCE(i16, int16_t, BtI16Slice, BtI16MutSlice, "\x00\x80\xff\xff\xff\x7f", INT16_MIN, -1, INT16_MAX);
  SEQUENCE(i32, int32_t, BtI32Slice, BtI32MutSlice, "\x00\x00\x00\x80\xff\xff\xff\xff\xff\xff\xff\x7f", INT32_MIN, -1, INT32_MAX);
  SEQUENCE(i64, int64_t, BtI64Slice, BtI64MutSlice, "\x00\x00\x00\x00\x00\x00\x00\x80\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\x7f", INT64_MIN, -1, INT64_MAX);
  SEQUENCE(char, uint32_t, BtU32Slice, BtU32MutSlice, "\x41\x00\x00\x00\xbb\x03\x00\x00\xff\xff\x10\x00", 0x41u, 0x03bbu, 0x10ffffu);
  SEQUENCE(u128, BtU128, BtU128Slice, BtU128MutSlice, "\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\xa5\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\xff\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00", {{0u}}, {{0xa5u}}, {{0xffu}});
  SEQUENCE(u256, BtU256, BtU256Slice, BtU256MutSlice, "\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\xa5\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\xff\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00", {{0u}}, {{0xa5u}}, {{0xffu}});
  SEQUENCE(i128, BtI128, BtI128Slice, BtI128MutSlice, "\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\xa5\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\xff\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00", {{0u}}, {{0xa5u}}, {{0xffu}});
  SEQUENCE(i256, BtI256, BtI256Slice, BtI256MutSlice, "\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\xa5\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\xff\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00", {{0u}}, {{0xa5u}}, {{0xffu}});
#undef SEQUENCE
  {
    const uint32_t values[] = {1u, 2u};
    uint32_t decoded[2] = {0xa5u, 0xa5u};
    uint8_t short_output[1] = {0xa5u};
    written = 0xa5u;
    CHECK(bt_scale_u32_sequence_encode((BtU32Slice){values, 2u},
        BT_MUT_ARRAY(short_output), &written) == BT_STATUS_OUTPUT_TOO_SMALL);
    CHECK(written == 9u && short_output[0] == 0xa5u);
    OK(bt_scale_u32_sequence_encode((BtU32Slice){values, 2u}, BT_MUT_ARRAY(encoded), &written));
    count = 0xa5u; consumed = 0xa5u;
    CHECK(bt_scale_u32_sequence_decode(BT_SLICE(encoded, written),
        (BtU32MutSlice){decoded, 1u}, &count, &consumed) == BT_STATUS_OUTPUT_TOO_SMALL);
    CHECK(count == 2u && consumed == 0xa5u && decoded[0] == 0xa5u && decoded[1] == 0xa5u);
    count = 0xa5u;
    CHECK(bt_scale_u32_sequence_decode(BT_SLICE(encoded, written),
        (BtU32MutSlice){NULL, 0u}, &count, &consumed) == BT_STATUS_OUTPUT_TOO_SMALL);
    CHECK(count == 2u && consumed == 0xa5u);
    written = 0xa5u;
    CHECK(bt_scale_u32_sequence_encode((BtU32Slice){values, SIZE_MAX},
        BT_MUT_ARRAY(short_output), &written) == BT_STATUS_INVALID_ARGUMENT);
    CHECK(written == 0xa5u && short_output[0] == 0xa5u);
    count = 0xa5u;
    CHECK(bt_scale_u32_sequence_decode(BT_SLICE(encoded, 9u),
        (BtU32MutSlice){decoded, SIZE_MAX}, &count, &consumed) == BT_STATUS_INVALID_ARGUMENT);
    CHECK(count == 0xa5u && consumed == 0xa5u && decoded[0] == 0xa5u && decoded[1] == 0xa5u);
    OK(bt_scale_u32_sequence_encode((BtU32Slice){NULL, 0u}, BT_MUT_ARRAY(short_output), &written));
    CHECK(written == 1u && short_output[0] == 0u);
    OK(bt_scale_u32_sequence_decode(INPUT(short_output), (BtU32MutSlice){NULL, 0u}, &count, &consumed));
    CHECK(count == 0u && consumed == 1u);
  }

  OK(bt_scale_sequence_header_encode(64u, BT_MUT_ARRAY(encoded), &written));
  CHECK(written == 2u && encoded[0] == 1u && encoded[1] == 1u);
  {
    const uint8_t bytes[] = {0xffu, 0u, 0x7fu};
    uint8_t copy[sizeof(bytes)];
    OK(bt_scale_array_encode(INPUT(bytes), BT_MUT_ARRAY(copy)));
    CHECK(memcmp(bytes, copy, sizeof(copy)) == 0);
    memset(copy, 0u, sizeof(copy));
    OK(bt_scale_array_decode(INPUT(bytes), BT_MUT_ARRAY(copy)));
    CHECK(memcmp(bytes, copy, sizeof(copy)) == 0);
    OK(bt_scale_bytes_encode(INPUT(bytes), BT_MUT_ARRAY(encoded), &written));
    CHECK(written == 4u && encoded[0] == 12u && memcmp(encoded + 1u, bytes, 3u) == 0);
    OK(bt_scale_bytes_decode(BT_SLICE(encoded, written), &borrowed, &consumed));
    CHECK(consumed == written && borrowed.ptr == encoded + 1u && borrowed.len == 3u);
    CHECK(memcmp(borrowed.ptr, bytes, 3u) == 0);
  }
  OK(bt_scale_string_encode(BT_LIT("\xce\xbb"), BT_MUT_ARRAY(encoded), &written));
  CHECK(written == 3u && memcmp(encoded, "\x08\xce\xbb", 3u) == 0);
  OK(bt_scale_string_decode(BT_SLICE(encoded, written), &borrowed, &consumed));
  CHECK(consumed == 3u && borrowed.len == 2u && memcmp(borrowed.ptr, "\xce\xbb", 2u) == 0);
  {
    BtU128 a;
    BtU256 b;
    uint64_t value = 0u;
    OK(bt_scale_u128_from_u64(UINT64_MAX, &a));
    CHECK(a.bytes[0] == 0xffu && a.bytes[7] == 0xffu && a.bytes[8] == 0u);
    OK(bt_scale_u64_from_u128(&a, &value));
    CHECK(value == UINT64_MAX);
    OK(bt_scale_u256_from_u64(UINT64_MAX, &b));
    CHECK(b.bytes[0] == 0xffu && b.bytes[7] == 0xffu && b.bytes[8] == 0u);
    value = 0u;
    OK(bt_scale_u64_from_u256(&b, &value));
    CHECK(value == UINT64_MAX);
  }
  encoded[0] = 0xa5u;
  written = 0u;
  CHECK(bt_scale_compact_u64_encode(64u,
        (BtMutSlice){encoded, 1u}, &written) == BT_STATUS_OUTPUT_TOO_SMALL);
  CHECK(written == 2u && encoded[0] == 0xa5u);
  {
    memset(encoded, 0xa5, sizeof(encoded));
    written = SIZE_MAX;
    CHECK(bt_scale_bytes_encode((BtSlice){NULL, 1u},
        BT_MUT_ARRAY(encoded), &written) == BT_STATUS_INVALID_ARGUMENT);
    CHECK(written == SIZE_MAX);
    for (size_t i = 0u; i < sizeof(encoded); ++i) CHECK(encoded[i] == 0xa5u);
    CHECK(bt_scale_array_decode(BT_LIT("a"),
        (BtMutSlice){NULL, 1u}) == BT_STATUS_INVALID_ARGUMENT);
  }
  return 0;
}
