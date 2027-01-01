#ifndef BITTENSOR_H
#define BITTENSOR_H

/**
 * @file bittensor.h
 * Bittensor Metal C API.
 *
 * The application provides every input, output, scratch buffer, and workspace.
 * A null slice pointer is valid only when its length is zero. A failed function
 * leaves its published outputs unchanged unless its declaration reports a required size.
 * Scratch and construction workspace may change on any return unless the
 * declaration promises preservation. Secret-erasure requirements still apply.
 * Keep borrowed inputs and workspaces unchanged while a returned handle, cursor,
 * or slice uses them.
 * Reinitializing, overwriting, or releasing backing ends its old lifetime;
 * discard all dependent handles, cursors, and slices before reuse. Metal does
 * not diagnose use after that lifetime ends.
 * Retained signing construction transfers signing ownership but preserves
 * review. Terminal success consumes the chain; handles and cursors report
 * `BT_STATUS_CONSUMED` while their owner storage remains intact.
 *
 * Metal does not call an allocator or share mutable global state. Independent
 * calls are reentrant when their writable ranges do not overlap and no call
 * changes a range another call borrows. Variable-output functions accept
 * `{NULL, 0}` as a sizing probe (encoder cursors are documented separately):
 * a nonempty result returns `BT_STATUS_OUTPUT_TOO_SMALL` and reports the
 * required size.
 * Text returned through a slice is counted and never NUL-terminated.
 * Static strings returned as `const char *` (`bt_version`, `bt_status_name`)
 * are NUL-terminated.
 */

#include <stddef.h>
#include <stdint.h>

#if defined(__cplusplus) && __cplusplus >= 201703L
#if defined(__has_include)
#if __has_include(<cstddef>)
#include <cstddef>
#endif
#if __has_include(<string_view>)
#include <string_view>
#endif
#if __has_include(<array>)
#include <array>
#endif
#endif
#endif

#if defined(BT_STATIC)
#define BT_API
#elif defined(_WIN32) && defined(BT_BUILDING_DLL)
#define BT_API __declspec(dllexport)
#elif defined(_WIN32) && defined(BT_DLL)
#define BT_API __declspec(dllimport)
#elif defined(__GNUC__) || defined(__clang__)
#define BT_API __attribute__((visibility("default")))
#else
#define BT_API
#endif

#if defined(__cplusplus) && __cplusplus >= 201703L
#define BT_NODISCARD [[nodiscard]]
#elif defined(__STDC_VERSION__) && __STDC_VERSION__ >= 202311L
#define BT_NODISCARD [[nodiscard]]
#elif defined(_MSC_VER)
#include <sal.h>
#define BT_NODISCARD _Check_return_
#elif defined(__GNUC__) || defined(__clang__)
#define BT_NODISCARD __attribute__((warn_unused_result))
#else
#define BT_NODISCARD
#endif

#if defined(__cplusplus)
#define BT_ALIGN(N) alignas(N)
#define BT_ALIGNOF(T) alignof(T)
#elif defined(__STDC_VERSION__) && __STDC_VERSION__ >= 201112L
#define BT_ALIGN(N) _Alignas(N)
#define BT_ALIGNOF(T) _Alignof(T)
#elif defined(_MSC_VER)
#define BT_ALIGN(N) __declspec(align(N))
#define BT_ALIGNOF(T) __alignof(T)
#elif defined(__GNUC__) || defined(__clang__)
#define BT_ALIGN(N) __attribute__((aligned(N)))
#define BT_ALIGNOF(T) __alignof__(T)
#else
#error "Bittensor Metal requires compiler alignment support"
#endif

#ifdef __cplusplus
extern "C" {
#endif

/* ========================================================================= */
/* 1. Version, Status & Slices                                               */
/* ========================================================================= */

#define BT_VERSION_MAJOR 0u
#define BT_VERSION_MINOR 2u
#define BT_VERSION_PATCH 2u
#define BT_VERSION_STRING "0.2.2"

typedef uint8_t BtBool;
#define BT_BOOL_FALSE 0u
#define BT_BOOL_TRUE 1u

typedef uint32_t BtStatus;

/* General statuses (0..7). */
#define BT_STATUS_OK 0u
#define BT_STATUS_INVALID_ARGUMENT 1u
#define BT_STATUS_OVERLAPPING_RANGES 2u
#define BT_STATUS_OUTPUT_TOO_SMALL 3u
#define BT_STATUS_INSUFFICIENT_SCRATCH 4u
#define BT_STATUS_INSUFFICIENT_WORKSPACE 5u
#define BT_STATUS_MISALIGNED_BUFFER 6u
#define BT_STATUS_CONSUMED 7u

/* SCALE statuses (10..11). */
#define BT_STATUS_SCALE_END_OF_INPUT 10u
#define BT_STATUS_SCALE_MALFORMED 11u

/* Cryptography statuses (20..24). */
#define BT_STATUS_CRYPTO_MALFORMED 20u
#define BT_STATUS_CRYPTO_SOFT_KEY_IN_PATH 21u
#define BT_STATUS_CRYPTO_VERIFICATION_FAILED 22u
#define BT_STATUS_CRYPTO_SIGNATORIES_OUT_OF_ORDER 23u
#define BT_STATUS_CRYPTO_DUPLICATE_SIGNATORY 24u

/* Timelock statuses (30..36). */
#define BT_STATUS_TIMELOCK_INVALID_ROUND 30u
#define BT_STATUS_TIMELOCK_MALFORMED 31u
#define BT_STATUS_TIMELOCK_VERIFICATION_FAILED 32u
#define BT_STATUS_TIMELOCK_AUTHENTICATION_FAILED 33u
#define BT_STATUS_TIMELOCK_FULL_IDENT_MISMATCH 34u
#define BT_STATUS_TIMELOCK_ARITHMETIC_FAILED 35u
#define BT_STATUS_TIMELOCK_INVALID_SCALAR 36u

/* MEV Shield statuses (40..46). */
#define BT_STATUS_SHIELD_INVALID_KEY 40u
#define BT_STATUS_SHIELD_CIPHERTEXT_MALFORMED 41u
#define BT_STATUS_SHIELD_AUTHENTICATION_FAILED 42u
#define BT_STATUS_SHIELD_KEY_HASH_MISMATCH 43u
#define BT_STATUS_SHIELD_KEY_EXPIRED 44u
#define BT_STATUS_SHIELD_NONCE_MISMATCH 45u
#define BT_STATUS_SHIELD_VALIDITY_MISMATCH 46u

/* Metadata V16 & proof statuses (50..58). */
#define BT_STATUS_METADATA_MALFORMED 50u
#define BT_STATUS_METADATA_UNSUPPORTED_VERSION 51u
#define BT_STATUS_METADATA_HASH_MISMATCH 52u
#define BT_STATUS_METADATA_UNKNOWN_OBJECT 53u
#define BT_STATUS_METADATA_TYPE_NOT_VARIANT 54u
#define BT_STATUS_METADATA_UNKNOWN_VARIANT 55u
#define BT_STATUS_METADATA_STORAGE_ABSENT 56u
#define BT_STATUS_METADATA_NESTING_TOO_DEEP 57u
#define BT_STATUS_METADATA_PROOF_INCOMPLETE 58u

/* Runtime extrinsic statuses (60..72). */
#define BT_STATUS_RUNTIME_UNKNOWN_CALL 60u
#define BT_STATUS_RUNTIME_UNKNOWN_STORAGE_ENTRY 61u
#define BT_STATUS_RUNTIME_UNKNOWN_API_METHOD 62u
#define BT_STATUS_RUNTIME_UNKNOWN_CONSTANT 63u
#define BT_STATUS_RUNTIME_UNKNOWN_TYPE 64u
#define BT_STATUS_RUNTIME_UNKNOWN_VIEW_FUNCTION 65u
#define BT_STATUS_RUNTIME_UNKNOWN_TRANSACTION_EXTENSION 66u
#define BT_STATUS_RUNTIME_OPAQUE_STORAGE_KEY 67u
#define BT_STATUS_RUNTIME_ENCODE_MISMATCH 68u
#define BT_STATUS_RUNTIME_DECODE_MALFORMED 69u
#define BT_STATUS_RUNTIME_UNSUPPORTED_EXTRINSIC_VERSION 70u
#define BT_STATUS_RUNTIME_NESTING_TOO_DEEP 71u
#define BT_STATUS_RUNTIME_METADATA_MISMATCH 72u

/* EVM statuses (80..83). */
#define BT_STATUS_EVM_INVALID_INPUT 80u
#define BT_STATUS_EVM_INVALID_SIGNATURE 81u
#define BT_STATUS_EVM_TRANSACTION_MALFORMED 82u
#define BT_STATUS_EVM_UNSUPPORTED_TRANSACTION_TYPE 83u

/* JSON-RPC & btauth statuses (90..94). */
#define BT_STATUS_RPC_JSON_MALFORMED 90u
#define BT_STATUS_RPC_NESTING_TOO_DEEP 91u
#define BT_STATUS_RPC_ID_MISMATCH 92u
#define BT_STATUS_RPC_INVALID_ENVELOPE 93u
#define BT_STATUS_RPC_RESULT_MALFORMED 94u

/* Subtensor statuses (100..116). */
#define BT_STATUS_SUBTENSOR_WEIGHT_VEC_NOT_EQUAL_SIZE 100u
#define BT_STATUS_SUBTENSOR_DUPLICATE_UIDS 101u
#define BT_STATUS_SUBTENSOR_MAX_WEIGHT_EXCEEDED 102u
#define BT_STATUS_SUBTENSOR_WEIGHT_VEC_LENGTH_IS_LOW 103u
#define BT_STATUS_SUBTENSOR_INVALID_MECHANISM 104u
#define BT_STATUS_SUBTENSOR_INVALID_NETUID 105u
#define BT_STATUS_SUBTENSOR_BLOCK_HASH_MISMATCH 106u
#define BT_STATUS_SUBTENSOR_ERA_BIRTH_MISMATCH 107u
#define BT_STATUS_SUBTENSOR_GENESIS_HASH_MISMATCH 108u
#define BT_STATUS_SUBTENSOR_CALL_PREIMAGE_METADATA_MISMATCH 109u
#define BT_STATUS_SUBTENSOR_CALL_PREIMAGE_ROOT_MISMATCH 110u
#define BT_STATUS_SUBTENSOR_CALL_PREIMAGE_UNRELATED 111u
#define BT_STATUS_SUBTENSOR_CALL_PREIMAGE_DUPLICATE 112u
#define BT_STATUS_SUBTENSOR_CALL_PREIMAGE_HASH_COLLISION 113u
#define BT_STATUS_SUBTENSOR_VERSIONED_ORDER_INVALID 114u
#define BT_STATUS_SUBTENSOR_VERSIONED_ORDER_SIGNER_MISMATCH 115u
#define BT_STATUS_SUBTENSOR_UNSUPPORTED_VERSIONED_ORDER_VARIANT 116u

/** Immutable caller-owned byte slice. */
typedef struct BtSlice {
  const uint8_t *ptr;
  size_t len;
} BtSlice;

/** Mutable caller-owned byte slice. */
typedef struct BtMutSlice {
  uint8_t *ptr;
  size_t len;
} BtMutSlice;

/** Caller-owned transient scratch buffer; contents may be modified on any return. */
typedef struct BtScratch {
  uint8_t *ptr;
  size_t len;
} BtScratch;

/** Immutable slice of byte slices. */
typedef struct BtSliceSlice {
  const BtSlice *ptr;
  size_t len;
} BtSliceSlice;

/** Borrowed byte slice paired with a presence flag. */
typedef struct BtOptionalSlice {
  BtSlice value;
  BtBool present;
} BtOptionalSlice;

/** Mutable slice of optional borrowed byte slices. */
typedef struct BtOptionalSliceMutSlice {
  BtOptionalSlice *ptr;
  size_t len;
} BtOptionalSliceMutSlice;

/** Immutable slice of element lengths. */
typedef struct BtSizeSlice {
  const size_t *ptr;
  size_t len;
} BtSizeSlice;

/** Mutable slice of element lengths. */
typedef struct BtSizeMutSlice {
  size_t *ptr;
  size_t len;
} BtSizeMutSlice;

/** Aggregate item count and packed byte length for a sequence of byte slices. */
typedef struct BtByteSequenceExtent {
  size_t count;
  size_t byte_count;
} BtByteSequenceExtent;

#if !defined(__cplusplus)
#define BT_SLICE(p, n)                                                                             \
  ((BtSlice){_Generic((p),                                                                         \
                      uint8_t *: (const uint8_t *)(p),                                             \
                      const uint8_t *: (const uint8_t *)(p),                                       \
                      char *: (const uint8_t *)(p),                                                \
                      const char *: (const uint8_t *)(p),                                          \
                      void *: (const uint8_t *)(p),                                                \
                      const void *: (const uint8_t *)(p)),                                         \
             (size_t)(n)})
#define BT_MUT_SLICE(p, n)                                                                         \
  ((BtMutSlice){_Generic((p), uint8_t *: (uint8_t *)(p), void *: (uint8_t *)(p)), (size_t)(n)})
#define BT_SCRATCH(p, n)                                                                           \
  ((BtScratch){_Generic((p), uint8_t *: (uint8_t *)(p), void *: (uint8_t *)(p)), (size_t)(n)})
#define BT_LIT(s) ((BtSlice){(const uint8_t *)("" s), sizeof("" s) - 1u})
#define BT_ARRAY(a)                                                                                \
  ((BtSlice){_Generic(&(a),                                                                        \
                      uint8_t (*)[]: (const uint8_t *)(a),                                         \
                      const uint8_t (*)[]: (const uint8_t *)(a)),                                  \
             sizeof(a)})
#define BT_MUT_ARRAY(a)                                                                            \
  ((BtMutSlice){_Generic(&(a), uint8_t (*)[]: (uint8_t *)(a)), sizeof(a)})
#define BT_SCRATCH_ARRAY(a)                                                                        \
  ((BtScratch){_Generic(&(a), uint8_t (*)[]: (uint8_t *)(a)), sizeof(a)})
#endif

/** Return the static NUL-terminated library version string. */
BT_NODISCARD BT_API const char *bt_version(void);

/** Return the static NUL-terminated `BT_STATUS_*` name, or `NULL` if `status` is unknown. */
BT_NODISCARD BT_API const char *bt_status_name(BtStatus status);

/* ========================================================================= */
/* 2. SCALE Codec                                                            */
/* ========================================================================= */
#define BT_SCALE_U128_BYTES 16u

#define BT_SCALE_U256_BYTES 32u

#define BT_SCALE_COMPACT_MAX_BYTES 17u

/** Wide integers are little-endian. Signed values use two's complement. */
typedef struct BtU128 {
  uint8_t bytes[BT_SCALE_U128_BYTES];
} BtU128;

typedef struct BtU256 {
  uint8_t bytes[BT_SCALE_U256_BYTES];
} BtU256;

typedef struct BtI128 {
  uint8_t bytes[BT_SCALE_U128_BYTES];
} BtI128;

typedef struct BtI256 {
  uint8_t bytes[BT_SCALE_U256_BYTES];
} BtI256;

typedef struct BtBoolSlice {
  const BtBool *ptr;
  size_t len;
} BtBoolSlice;

typedef struct BtBoolMutSlice {
  BtBool *ptr;
  size_t len;
} BtBoolMutSlice;

typedef struct BtU16Slice {
  const uint16_t *ptr;
  size_t len;
} BtU16Slice;

typedef struct BtU16MutSlice {
  uint16_t *ptr;
  size_t len;
} BtU16MutSlice;

typedef struct BtU32Slice {
  const uint32_t *ptr;
  size_t len;
} BtU32Slice;

typedef struct BtU32MutSlice {
  uint32_t *ptr;
  size_t len;
} BtU32MutSlice;

typedef struct BtU64Slice {
  const uint64_t *ptr;
  size_t len;
} BtU64Slice;

typedef struct BtU64MutSlice {
  uint64_t *ptr;
  size_t len;
} BtU64MutSlice;

typedef struct BtU128Slice {
  const BtU128 *ptr;
  size_t len;
} BtU128Slice;

typedef struct BtU128MutSlice {
  BtU128 *ptr;
  size_t len;
} BtU128MutSlice;

typedef struct BtU256Slice {
  const BtU256 *ptr;
  size_t len;
} BtU256Slice;

typedef struct BtU256MutSlice {
  BtU256 *ptr;
  size_t len;
} BtU256MutSlice;

typedef struct BtI8Slice {
  const int8_t *ptr;
  size_t len;
} BtI8Slice;

typedef struct BtI8MutSlice {
  int8_t *ptr;
  size_t len;
} BtI8MutSlice;

typedef struct BtI16Slice {
  const int16_t *ptr;
  size_t len;
} BtI16Slice;

typedef struct BtI16MutSlice {
  int16_t *ptr;
  size_t len;
} BtI16MutSlice;

typedef struct BtI32Slice {
  const int32_t *ptr;
  size_t len;
} BtI32Slice;

typedef struct BtI32MutSlice {
  int32_t *ptr;
  size_t len;
} BtI32MutSlice;

typedef struct BtI64Slice {
  const int64_t *ptr;
  size_t len;
} BtI64Slice;

typedef struct BtI64MutSlice {
  int64_t *ptr;
  size_t len;
} BtI64MutSlice;

typedef struct BtI128Slice {
  const BtI128 *ptr;
  size_t len;
} BtI128Slice;

typedef struct BtI128MutSlice {
  BtI128 *ptr;
  size_t len;
} BtI128MutSlice;

typedef struct BtI256Slice {
  const BtI256 *ptr;
  size_t len;
} BtI256Slice;

typedef struct BtI256MutSlice {
  BtI256 *ptr;
  size_t len;
} BtI256MutSlice;

/** Encodes `value` as a compact integer. */
BT_NODISCARD BT_API BtStatus
bt_scale_compact_u64_encode(uint64_t value,
                                         BtMutSlice out,
                                         size_t *out_written);

/** Encodes `*value` as a compact integer. */
BT_NODISCARD BT_API BtStatus
bt_scale_compact_u128_encode(const BtU128 *value,
                                          BtMutSlice out,
                                          size_t *out_written);

/** Compact encoding is determined by the value, while decoding must reject a
 *  value outside the destination integer's declared range. */
BT_NODISCARD BT_API BtStatus
bt_scale_compact_u8_decode(BtSlice encoded,
                                        uint8_t *out_value,
                                        size_t *out_consumed);

/** SCALE-decode a compact `u16` integer. */
BT_NODISCARD BT_API BtStatus
bt_scale_compact_u16_decode(BtSlice encoded,
                                         uint16_t *out_value,
                                         size_t *out_consumed);

/** SCALE-decode a compact `u32` integer. */
BT_NODISCARD BT_API BtStatus
bt_scale_compact_u32_decode(BtSlice encoded,
                                         uint32_t *out_value,
                                         size_t *out_consumed);

/** SCALE-decode a compact `u64` integer. */
BT_NODISCARD BT_API BtStatus
bt_scale_compact_u64_decode(BtSlice encoded,
                                         uint64_t *out_value,
                                         size_t *out_consumed);

/** Decodes a canonical compact `u128` from the front of `encoded`. */
BT_NODISCARD BT_API BtStatus
bt_scale_compact_u128_decode(BtSlice encoded,
                                          BtU128 *out_value,
                                          size_t *out_consumed);

/** Encode SCALE bool, also the 0/1 tags for Option::None/Some.
 *  Option<bool> is the exception: SCALE folds it into one 0/1/2 byte.
 */
BT_NODISCARD BT_API BtStatus
bt_scale_bool_encode(
    BtBool value,
    uint8_t out[sizeof(BtBool)]);

/** Decodes one boolean byte. */
BT_NODISCARD BT_API BtStatus
bt_scale_bool_decode(
    const uint8_t encoded[sizeof(BtBool)],
    BtBool *out_value);

/** Encodes UTF-8 `value` as a SCALE string, checking output capacity before UTF-8 validation. */
BT_NODISCARD BT_API BtStatus
bt_scale_string_encode(BtSlice value,
                                    BtMutSlice out,
                                    size_t *out_written);

/** Decode a SCALE string without copying its payload.
 *
 *  `out_value` points into `encoded` and remains valid while `encoded` remains
 *  unchanged. */
BT_NODISCARD BT_API BtStatus
bt_scale_string_decode(BtSlice encoded,
                                    BtSlice *out_value,
                                    size_t *out_consumed);

/** Encodes `value` as a SCALE byte sequence. */
BT_NODISCARD BT_API BtStatus
bt_scale_bytes_encode(BtSlice value,
                                   BtMutSlice out,
                                   size_t *out_written);

/** Decode SCALE bytes without copying the payload.
 *
 *  `out_value` points into `encoded` and remains valid while `encoded` remains
 *  unchanged. */
BT_NODISCARD BT_API BtStatus
bt_scale_bytes_decode(BtSlice encoded,
                                   BtSlice *out_value,
                                   size_t *out_consumed);

/** Encodes `values` (bytes of `0` or `1`) with their compact length. */
BT_NODISCARD BT_API BtStatus
bt_scale_bool_sequence_encode(BtBoolSlice values,
                                           BtMutSlice out,
                                           size_t *out_written);

/** Decodes a length-prefixed boolean sequence from the front of `encoded` into `output_values`. */
BT_NODISCARD BT_API BtStatus
bt_scale_bool_sequence_decode(BtSlice encoded,
                                           BtBoolMutSlice out_values,
                                           size_t *out_length,
                                           size_t *out_consumed);

/** SCALE-encode a length-prefixed sequence of `u16` values. */
BT_NODISCARD BT_API BtStatus
bt_scale_u16_sequence_encode(BtU16Slice values,
                                          BtMutSlice out,
                                          size_t *out_written);

/** SCALE-decode a length-prefixed sequence of `u16` values. */
BT_NODISCARD BT_API BtStatus
bt_scale_u16_sequence_decode(BtSlice encoded,
                                          BtU16MutSlice out_values,
                                          size_t *out_length,
                                          size_t *out_consumed);

/** SCALE-encode a length-prefixed sequence of `u32` values. */
BT_NODISCARD BT_API BtStatus
bt_scale_u32_sequence_encode(BtU32Slice values,
                                          BtMutSlice out,
                                          size_t *out_written);

/** SCALE-decode a length-prefixed sequence of `u32` values. */
BT_NODISCARD BT_API BtStatus
bt_scale_u32_sequence_decode(BtSlice encoded,
                                          BtU32MutSlice out_values,
                                          size_t *out_length,
                                          size_t *out_consumed);

/** SCALE-encode a length-prefixed sequence of `u64` values. */
BT_NODISCARD BT_API BtStatus
bt_scale_u64_sequence_encode(BtU64Slice values,
                                          BtMutSlice out,
                                          size_t *out_written);

/** SCALE-decode a length-prefixed sequence of `u64` values. */
BT_NODISCARD BT_API BtStatus
bt_scale_u64_sequence_decode(BtSlice encoded,
                                          BtU64MutSlice out_values,
                                          size_t *out_length,
                                          size_t *out_consumed);

/** SCALE-encode a length-prefixed sequence of `u128` values. */
BT_NODISCARD BT_API BtStatus
bt_scale_u128_sequence_encode(BtU128Slice values,
                                           BtMutSlice out,
                                           size_t *out_written);

/** SCALE-decode a length-prefixed sequence of `u128` values. */
BT_NODISCARD BT_API BtStatus
bt_scale_u128_sequence_decode(BtSlice encoded,
                                           BtU128MutSlice out_values,
                                           size_t *out_length,
                                           size_t *out_consumed);

/** SCALE-encode a length-prefixed sequence of `u256` values. */
BT_NODISCARD BT_API BtStatus
bt_scale_u256_sequence_encode(BtU256Slice values,
                                           BtMutSlice out,
                                           size_t *out_written);

/** SCALE-decode a length-prefixed sequence of `u256` values. */
BT_NODISCARD BT_API BtStatus
bt_scale_u256_sequence_decode(BtSlice encoded,
                                           BtU256MutSlice out_values,
                                           size_t *out_length,
                                           size_t *out_consumed);

/** SCALE-encode a length-prefixed sequence of `i8` values. */
BT_NODISCARD BT_API BtStatus
bt_scale_i8_sequence_encode(BtI8Slice values,
                                         BtMutSlice out,
                                         size_t *out_written);

/** SCALE-decode a length-prefixed sequence of `i8` values. */
BT_NODISCARD BT_API BtStatus
bt_scale_i8_sequence_decode(BtSlice encoded,
                                         BtI8MutSlice out_values,
                                         size_t *out_length,
                                         size_t *out_consumed);

/** SCALE-encode a length-prefixed sequence of `i16` values. */
BT_NODISCARD BT_API BtStatus
bt_scale_i16_sequence_encode(BtI16Slice values,
                                          BtMutSlice out,
                                          size_t *out_written);

/** SCALE-decode a length-prefixed sequence of `i16` values. */
BT_NODISCARD BT_API BtStatus
bt_scale_i16_sequence_decode(BtSlice encoded,
                                          BtI16MutSlice out_values,
                                          size_t *out_length,
                                          size_t *out_consumed);

/** SCALE-encode a length-prefixed sequence of `i32` values. */
BT_NODISCARD BT_API BtStatus
bt_scale_i32_sequence_encode(BtI32Slice values,
                                          BtMutSlice out,
                                          size_t *out_written);

/** SCALE-decode a length-prefixed sequence of `i32` values. */
BT_NODISCARD BT_API BtStatus
bt_scale_i32_sequence_decode(BtSlice encoded,
                                          BtI32MutSlice out_values,
                                          size_t *out_length,
                                          size_t *out_consumed);

/** SCALE-encode a length-prefixed sequence of `i64` values. */
BT_NODISCARD BT_API BtStatus
bt_scale_i64_sequence_encode(BtI64Slice values,
                                          BtMutSlice out,
                                          size_t *out_written);

/** SCALE-decode a length-prefixed sequence of `i64` values. */
BT_NODISCARD BT_API BtStatus
bt_scale_i64_sequence_decode(BtSlice encoded,
                                          BtI64MutSlice out_values,
                                          size_t *out_length,
                                          size_t *out_consumed);

/** SCALE-encode a length-prefixed sequence of `i128` values. */
BT_NODISCARD BT_API BtStatus
bt_scale_i128_sequence_encode(BtI128Slice values,
                                           BtMutSlice out,
                                           size_t *out_written);

/** SCALE-decode a length-prefixed sequence of `i128` values. */
BT_NODISCARD BT_API BtStatus
bt_scale_i128_sequence_decode(BtSlice encoded,
                                           BtI128MutSlice out_values,
                                           size_t *out_length,
                                           size_t *out_consumed);

/** SCALE-encode a length-prefixed sequence of `i256` values. */
BT_NODISCARD BT_API BtStatus
bt_scale_i256_sequence_encode(BtI256Slice values,
                                           BtMutSlice out,
                                           size_t *out_written);

/** SCALE-decode a length-prefixed sequence of `i256` values. */
BT_NODISCARD BT_API BtStatus
bt_scale_i256_sequence_decode(BtSlice encoded,
                                           BtI256MutSlice out_values,
                                           size_t *out_length,
                                           size_t *out_consumed);

/** Encodes `values` (Unicode scalar values as `u32`) with their compact length. */
BT_NODISCARD BT_API BtStatus
bt_scale_char_sequence_encode(BtU32Slice values,
                                           BtMutSlice out,
                                           size_t *out_written);

/** Decodes a length-prefixed Unicode scalar sequence from the front of `encoded` into
 *  `out_values`. */
BT_NODISCARD BT_API BtStatus
bt_scale_char_sequence_decode(BtSlice encoded,
                                           BtU32MutSlice out_values,
                                           size_t *out_length,
                                           size_t *out_consumed);

/** SCALE-encode a fixed-width `u8` value. */
BT_NODISCARD BT_API BtStatus
bt_scale_u8_encode(
    uint8_t value,
    uint8_t out[sizeof(uint8_t)]);

/** SCALE-decode a fixed-width `u8` value. */
BT_NODISCARD BT_API BtStatus
bt_scale_u8_decode(
    const uint8_t encoded[sizeof(uint8_t)],
    uint8_t *out_value);

/** SCALE-encode a fixed-width `i8` value. */
BT_NODISCARD BT_API BtStatus
bt_scale_i8_encode(
    int8_t value,
    uint8_t out[sizeof(int8_t)]);

/** SCALE-decode a fixed-width `i8` value. */
BT_NODISCARD BT_API BtStatus
bt_scale_i8_decode(
    const uint8_t encoded[sizeof(int8_t)],
    int8_t *out_value);

/** SCALE-encode a fixed-width `u16` value. */
BT_NODISCARD BT_API BtStatus
bt_scale_u16_encode(
    uint16_t value,
    uint8_t out[sizeof(uint16_t)]);

/** SCALE-decode a fixed-width `u16` value. */
BT_NODISCARD BT_API BtStatus
bt_scale_u16_decode(
    const uint8_t encoded[sizeof(uint16_t)],
    uint16_t *out_value);

/** SCALE-encode a fixed-width `i16` value. */
BT_NODISCARD BT_API BtStatus
bt_scale_i16_encode(
    int16_t value,
    uint8_t out[sizeof(int16_t)]);

/** SCALE-decode a fixed-width `i16` value. */
BT_NODISCARD BT_API BtStatus
bt_scale_i16_decode(
    const uint8_t encoded[sizeof(int16_t)],
    int16_t *out_value);

/** SCALE-encode a fixed-width `u32` value. */
BT_NODISCARD BT_API BtStatus
bt_scale_u32_encode(
    uint32_t value,
    uint8_t out[sizeof(uint32_t)]);

/** SCALE-decode a fixed-width `u32` value. */
BT_NODISCARD BT_API BtStatus
bt_scale_u32_decode(
    const uint8_t encoded[sizeof(uint32_t)],
    uint32_t *out_value);

/** SCALE-encode a fixed-width `i32` value. */
BT_NODISCARD BT_API BtStatus
bt_scale_i32_encode(
    int32_t value,
    uint8_t out[sizeof(int32_t)]);

/** SCALE-decode a fixed-width `i32` value. */
BT_NODISCARD BT_API BtStatus
bt_scale_i32_decode(
    const uint8_t encoded[sizeof(int32_t)],
    int32_t *out_value);

/** SCALE-encode a fixed-width `u64` value. */
BT_NODISCARD BT_API BtStatus
bt_scale_u64_encode(
    uint64_t value,
    uint8_t out[sizeof(uint64_t)]);

/** SCALE-decode a fixed-width `u64` value. */
BT_NODISCARD BT_API BtStatus
bt_scale_u64_decode(
    const uint8_t encoded[sizeof(uint64_t)],
    uint64_t *out_value);

/** SCALE-encode a fixed-width `i64` value. */
BT_NODISCARD BT_API BtStatus
bt_scale_i64_encode(
    int64_t value,
    uint8_t out[sizeof(int64_t)]);

/** SCALE-decode a fixed-width `i64` value. */
BT_NODISCARD BT_API BtStatus
bt_scale_i64_decode(
    const uint8_t encoded[sizeof(int64_t)],
    int64_t *out_value);

/** Encodes the compact length prefix of a sequence of `length` elements. */
BT_NODISCARD BT_API BtStatus
bt_scale_sequence_header_encode(size_t length,
                                             BtMutSlice out,
                                             size_t *out_written);

/** Copies a fixed-size byte array: `output` must hold exactly the bytes of `value`. */
BT_NODISCARD BT_API BtStatus
bt_scale_array_encode(BtSlice value,
                                   BtMutSlice out);

/** Decodes a fixed-size byte array: `encoded` must hold exactly the bytes of `output_value`. */
BT_NODISCARD BT_API BtStatus
bt_scale_array_decode(BtSlice encoded,
                                   BtMutSlice out_value);

/** Widens `value` to a `BtU128`. */
BT_NODISCARD BT_API BtStatus
bt_scale_u128_from_u64(uint64_t value, BtU128 *out_value);

/** Widens `value` to a `BtU256`. */
BT_NODISCARD BT_API BtStatus
bt_scale_u256_from_u64(uint64_t value, BtU256 *out_value);

/** Narrows a `BtU128` to a `u64` when it fits. */
BT_NODISCARD BT_API BtStatus
bt_scale_u64_from_u128(const BtU128 *value, uint64_t *out_value);

/** Narrows a `BtU256` to a `u64` when it fits. */
BT_NODISCARD BT_API BtStatus
bt_scale_u64_from_u256(const BtU256 *value, uint64_t *out_value);

/* ========================================================================= */
/* 3. Cryptography, Accounts & Post-Quantum Signatures                       */
/* ========================================================================= */
typedef struct BtH160 {
  uint8_t bytes[20];
} BtH160;

#define BT_CRYPTO_HASH256_BYTES 32u
#define BT_CRYPTO_HASH384_BYTES 48u

typedef struct BtH256 {
  uint8_t bytes[32];
} BtH256;

typedef struct BtH160Slice {
  const BtH160 *ptr;
  size_t len;
} BtH160Slice;

typedef struct BtH256Slice {
  const BtH256 *ptr;
  size_t len;
} BtH256Slice;

#define BT_CRYPTO_ACCOUNT_ID_BYTES 32u

#define BT_CRYPTO_HASH128_BYTES 16u

#define BT_CRYPTO_HASH64_BYTES 8u

#define BT_CRYPTO_PUBLIC_KEY_BYTES 32u

#define BT_CRYPTO_CHAIN_CODE_BYTES 32u

#define BT_CRYPTO_SIGNATURE_BYTES 64u

#define BT_CRYPTO_ECDSA_SIGNATURE_BYTES 65u

#define BT_CRYPTO_ECDSA_PRIVATE_KEY_BYTES 32u

#define BT_CRYPTO_ED25519_SEED_BYTES 32u

#define BT_CRYPTO_MINI_SECRET_BYTES 32u

#define BT_CRYPTO_SR25519_KEYPAIR_BYTES 96u

#define BT_CRYPTO_SR25519_SIGNING_ENTROPY_BYTES 32u

#define BT_CRYPTO_SS58_MAX_BYTES 50u

#define BT_CRYPTO_MNEMONIC_MAX_BYTES 215u

#define BT_CRYPTO_MNEMONIC_ENTROPY_MAX_BYTES 32u

#define BT_CRYPTO_BIP39_ENGLISH_WORD_COUNT 2048u

#define BT_CRYPTO_SR25519_SUBSTRATE_CONTEXT "substrate"

typedef struct BtBip39EnglishWordRange {
  uint16_t first;
  uint16_t end;
} BtBip39EnglishWordRange;

typedef struct BtAccountId32 {
  uint8_t bytes[BT_CRYPTO_ACCOUNT_ID_BYTES];
} BtAccountId32;

typedef struct BtAccountId32Slice {
  const BtAccountId32 *ptr;
  size_t len;
} BtAccountId32Slice;

typedef struct BtEd25519PublicKey {
  uint8_t bytes[BT_CRYPTO_PUBLIC_KEY_BYTES];
} BtEd25519PublicKey;

typedef struct BtSr25519PublicKey {
  uint8_t bytes[BT_CRYPTO_PUBLIC_KEY_BYTES];
} BtSr25519PublicKey;

typedef struct BtEd25519Signature {
  uint8_t bytes[BT_CRYPTO_SIGNATURE_BYTES];
} BtEd25519Signature;

typedef struct BtSr25519Signature {
  uint8_t bytes[BT_CRYPTO_SIGNATURE_BYTES];
} BtSr25519Signature;

/** Recoverable secp256k1 signature: 32-byte big-endian r, 32-byte big-endian s,
 *  then one operation-specific recovery byte.
 *  `bt_crypto_ecdsa_sign` emits 0..3; EVM transaction signed encoding
 *  accepts only 0/1. EVM association signing emits 27..30, and association recovery
 *  accepts 0..3 or 27..30. */
typedef struct BtEcdsaSignature {
  uint8_t bytes[BT_CRYPTO_ECDSA_SIGNATURE_BYTES];
} BtEcdsaSignature;

/** Secret secp256k1 private key; bytes must be unpredictable, nonzero, and securely erased. */
typedef struct BtEcdsaPrivateKey {
  uint8_t bytes[BT_CRYPTO_ECDSA_PRIVATE_KEY_BYTES];
} BtEcdsaPrivateKey;

typedef struct BtEcdsaPublicKey {
  uint8_t bytes[33];
} BtEcdsaPublicKey;

/** Standard 64-byte BIP-39 PBKDF2-HMAC-SHA512 seed; securely erase it after use. */
typedef struct BtBip39Seed {
  uint8_t bytes[64];
} BtBip39Seed;

#define BT_CRYPTO_MLDSA65_SEED_BYTES 32u

#define BT_CRYPTO_MLDSA65_RANDOMNESS_BYTES 32u

#define BT_CRYPTO_MLDSA65_PUBLIC_KEY_BYTES 1952u

#define BT_CRYPTO_MLDSA65_SECRET_KEY_BYTES 4032u

#define BT_CRYPTO_MLDSA65_SIGNATURE_BYTES 3309u

#define BT_CRYPTO_MLDSA65_TR_BYTES 64u

#define BT_CRYPTO_MLDSA65_MU_BYTES 64u

/** Secret 32-byte FIPS 204 ML-DSA-65 seed; securely erase it after use. */
typedef struct BtMlDsa65Seed {
  uint8_t bytes[BT_CRYPTO_MLDSA65_SEED_BYTES];
} BtMlDsa65Seed;

/** Secret 32-byte ML-DSA-65 signing randomness; securely erase it after use. */
typedef struct BtMlDsa65Randomness {
  uint8_t bytes[BT_CRYPTO_MLDSA65_RANDOMNESS_BYTES];
} BtMlDsa65Randomness;

typedef struct BtMlDsa65PublicKey {
  uint8_t bytes[BT_CRYPTO_MLDSA65_PUBLIC_KEY_BYTES];
} BtMlDsa65PublicKey;

/** Secret 4,032-byte ML-DSA-65 secret key; securely erase it after use. */
typedef struct BtMlDsa65SecretKey {
  uint8_t bytes[BT_CRYPTO_MLDSA65_SECRET_KEY_BYTES];
} BtMlDsa65SecretKey;

typedef struct BtMlDsa65Signature {
  uint8_t bytes[BT_CRYPTO_MLDSA65_SIGNATURE_BYTES];
} BtMlDsa65Signature;

typedef struct BtMlDsa65Tr {
  uint8_t bytes[BT_CRYPTO_MLDSA65_TR_BYTES];
} BtMlDsa65Tr;

typedef struct BtMlDsa65Mu {
  uint8_t bytes[BT_CRYPTO_MLDSA65_MU_BYTES];
} BtMlDsa65Mu;

#define BT_CRYPTO_MLDSA44_SEED_BYTES 32u

#define BT_CRYPTO_MLDSA44_RANDOMNESS_BYTES 32u

#define BT_CRYPTO_MLDSA44_PUBLIC_KEY_BYTES 1312u

#define BT_CRYPTO_MLDSA44_SECRET_KEY_BYTES 2560u

#define BT_CRYPTO_MLDSA44_SIGNATURE_BYTES 2420u

#define BT_CRYPTO_MLDSA44_TR_BYTES 64u

#define BT_CRYPTO_MLDSA44_MU_BYTES 64u

/** Secret 32-byte FIPS 204 ML-DSA-44 seed; securely erase it after use. */
typedef struct BtMlDsa44Seed {
  uint8_t bytes[BT_CRYPTO_MLDSA44_SEED_BYTES];
} BtMlDsa44Seed;

/** Secret 32-byte ML-DSA-44 signing randomness; securely erase it after use. */
typedef struct BtMlDsa44Randomness {
  uint8_t bytes[BT_CRYPTO_MLDSA44_RANDOMNESS_BYTES];
} BtMlDsa44Randomness;

typedef struct BtMlDsa44PublicKey {
  uint8_t bytes[BT_CRYPTO_MLDSA44_PUBLIC_KEY_BYTES];
} BtMlDsa44PublicKey;

/** Secret 2,560-byte ML-DSA-44 secret key; securely erase it after use. */
typedef struct BtMlDsa44SecretKey {
  uint8_t bytes[BT_CRYPTO_MLDSA44_SECRET_KEY_BYTES];
} BtMlDsa44SecretKey;

typedef struct BtMlDsa44Signature {
  uint8_t bytes[BT_CRYPTO_MLDSA44_SIGNATURE_BYTES];
} BtMlDsa44Signature;

typedef struct BtMlDsa44Tr {
  uint8_t bytes[BT_CRYPTO_MLDSA44_TR_BYTES];
} BtMlDsa44Tr;

typedef struct BtMlDsa44Mu {
  uint8_t bytes[BT_CRYPTO_MLDSA44_MU_BYTES];
} BtMlDsa44Mu;

#define BT_CRYPTO_MLDSA87_PUBLIC_KEY_BYTES 2592u

#define BT_CRYPTO_MLDSA87_SIGNATURE_BYTES 4627u

#define BT_CRYPTO_MLDSA87_TR_BYTES 64u

#define BT_CRYPTO_MLDSA87_MU_BYTES 64u

typedef struct BtMlDsa87PublicKey {
  uint8_t bytes[BT_CRYPTO_MLDSA87_PUBLIC_KEY_BYTES];
} BtMlDsa87PublicKey;

typedef struct BtMlDsa87Signature {
  uint8_t bytes[BT_CRYPTO_MLDSA87_SIGNATURE_BYTES];
} BtMlDsa87Signature;

typedef struct BtMlDsa87Tr {
  uint8_t bytes[BT_CRYPTO_MLDSA87_TR_BYTES];
} BtMlDsa87Tr;

typedef struct BtMlDsa87Mu {
  uint8_t bytes[BT_CRYPTO_MLDSA87_MU_BYTES];
} BtMlDsa87Mu;

#define BT_CRYPTO_SLHDSA_SHAKE128S_SEED_BYTES 48u

#define BT_CRYPTO_SLHDSA_SHAKE128S_RANDOMNESS_BYTES 16u

#define BT_CRYPTO_SLHDSA_SHAKE128S_PUBLIC_KEY_BYTES 32u

#define BT_CRYPTO_SLHDSA_SHAKE128S_SECRET_KEY_BYTES 64u

#define BT_CRYPTO_SLHDSA_SHAKE128S_SIGNATURE_BYTES 7856u

/** Secret 48-byte FIPS 205 SLH-DSA-SHAKE-128s seed (`SK.seed || SK.prf || PK.seed`); securely erase it after use. */
typedef struct BtSlhDsaShake128sSeed {
  uint8_t bytes[BT_CRYPTO_SLHDSA_SHAKE128S_SEED_BYTES];
} BtSlhDsaShake128sSeed;

/** Secret 16-byte SLH-DSA-SHAKE-128s hedging randomness `opt_rand`; securely erase it after use. */
typedef struct BtSlhDsaShake128sRandomness {
  uint8_t bytes[BT_CRYPTO_SLHDSA_SHAKE128S_RANDOMNESS_BYTES];
} BtSlhDsaShake128sRandomness;

typedef struct BtSlhDsaShake128sPublicKey {
  uint8_t bytes[BT_CRYPTO_SLHDSA_SHAKE128S_PUBLIC_KEY_BYTES];
} BtSlhDsaShake128sPublicKey;

/** Secret 64-byte SLH-DSA-SHAKE-128s secret key; securely erase it after use. */
typedef struct BtSlhDsaShake128sSecretKey {
  uint8_t bytes[BT_CRYPTO_SLHDSA_SHAKE128S_SECRET_KEY_BYTES];
} BtSlhDsaShake128sSecretKey;

typedef struct BtSlhDsaShake128sSignature {
  uint8_t bytes[BT_CRYPTO_SLHDSA_SHAKE128S_SIGNATURE_BYTES];
} BtSlhDsaShake128sSignature;

#define BT_CRYPTO_P384_PRIVATE_KEY_BYTES 48u

#define BT_CRYPTO_P384_PUBLIC_KEY_BYTES 49u

#define BT_CRYPTO_P384_SIGNATURE_BYTES 96u

#define BT_CRYPTO_P384_PREHASH_BYTES 48u

/** Secret 48-byte big-endian NIST P-384 private key scalar; securely erase it after use. */
typedef struct BtP384PrivateKey {
  uint8_t bytes[BT_CRYPTO_P384_PRIVATE_KEY_BYTES];
} BtP384PrivateKey;

/** 49-byte compressed SEC1 NIST P-384 public key (`0x02`/`0x03` || 48-byte `x`). */
typedef struct BtP384PublicKey {
  uint8_t bytes[BT_CRYPTO_P384_PUBLIC_KEY_BYTES];
} BtP384PublicKey;

/** 96-byte canonical low-S NIST P-384 ECDSA signature (`r[48] || s[48]`). */
typedef struct BtP384Signature {
  uint8_t bytes[BT_CRYPTO_P384_SIGNATURE_BYTES];
} BtP384Signature;

/** 48-byte SHA-384 prehash digest for NIST P-384 ECDSA. */
typedef struct BtP384Prehash {
  uint8_t bytes[BT_CRYPTO_P384_PREHASH_BYTES];
} BtP384Prehash;

#define BT_CRYPTO_FALCON_SEED_BYTES 32u

#define BT_CRYPTO_FALCON512_PUBLIC_KEY_BYTES 897u

#define BT_CRYPTO_FALCON512_SECRET_KEY_BYTES 1281u

#define BT_CRYPTO_FALCON512_SIGNATURE_BYTES 666u

#define BT_CRYPTO_FALCON1024_PUBLIC_KEY_BYTES 1793u

#define BT_CRYPTO_FALCON1024_SECRET_KEY_BYTES 2305u

#define BT_CRYPTO_FALCON1024_SIGNATURE_BYTES 1280u

/** Secret 32-byte Falcon key-generation seed; securely erase it after use. */
typedef struct BtFalconSeed {
  uint8_t bytes[BT_CRYPTO_FALCON_SEED_BYTES];
} BtFalconSeed;

typedef struct BtFalcon512PublicKey {
  uint8_t bytes[BT_CRYPTO_FALCON512_PUBLIC_KEY_BYTES];
} BtFalcon512PublicKey;

/** Secret 1,281-byte Falcon-512 secret key; securely erase it after use. */
typedef struct BtFalcon512SecretKey {
  uint8_t bytes[BT_CRYPTO_FALCON512_SECRET_KEY_BYTES];
} BtFalcon512SecretKey;

typedef struct BtFalcon512Signature {
  uint8_t bytes[BT_CRYPTO_FALCON512_SIGNATURE_BYTES];
} BtFalcon512Signature;

typedef struct BtFalcon1024PublicKey {
  uint8_t bytes[BT_CRYPTO_FALCON1024_PUBLIC_KEY_BYTES];
} BtFalcon1024PublicKey;

/** Secret 2,305-byte Falcon-1024 secret key; securely erase it after use. */
typedef struct BtFalcon1024SecretKey {
  uint8_t bytes[BT_CRYPTO_FALCON1024_SECRET_KEY_BYTES];
} BtFalcon1024SecretKey;

typedef struct BtFalcon1024Signature {
  uint8_t bytes[BT_CRYPTO_FALCON1024_SIGNATURE_BYTES];
} BtFalcon1024Signature;

typedef struct BtChainCode {
  uint8_t bytes[BT_CRYPTO_CHAIN_CODE_BYTES];
} BtChainCode;

/** Secret ed25519 seed; bytes must be unpredictable and must be securely erased after use. */
typedef struct BtEd25519Seed {
  uint8_t bytes[BT_CRYPTO_ED25519_SEED_BYTES];
} BtEd25519Seed;

/** Secret sr25519 mini-secret; bytes must be unpredictable and securely erased after use. */
typedef struct BtSr25519MiniSecret {
  uint8_t bytes[BT_CRYPTO_MINI_SECRET_BYTES];
} BtSr25519MiniSecret;

/** Secret sr25519 keypair produced from a mini-secret; securely erase it after use. */
typedef struct BtSr25519Keypair {
  uint8_t bytes[BT_CRYPTO_SR25519_KEYPAIR_BYTES];
} BtSr25519Keypair;

/** Per-signature sr25519 entropy; bytes must be fresh and unpredictable. */
typedef struct BtSr25519SigningEntropy {
  uint8_t bytes[BT_CRYPTO_SR25519_SIGNING_ENTROPY_BYTES];
} BtSr25519SigningEntropy;

typedef struct BtSr25519SignInput {
  BtSlice context;
  BtSlice message;
} BtSr25519SignInput;

typedef struct BtPureAccountLocation {
  uint32_t block_number;
  uint32_t extrinsic_index;
} BtPureAccountLocation;

typedef struct BtOptionalH160 {
  BtH160 value;
  BtBool present;
} BtOptionalH160;

typedef struct BtOptionalH256 {
  BtH256 value;
  BtBool present;
} BtOptionalH256;

typedef struct BtH256MutSlice {
  BtH256 *ptr;
  size_t len;
} BtH256MutSlice;

/** Overwrite `bytes` without allowing the compiler to remove the write.
 *  @returns `INVALID_ARGUMENT` when a non-empty slice has no address. */
BT_NODISCARD BT_API BtStatus
bt_crypto_zeroize(BtMutSlice bytes);

/** Compare `left` and `right` without secret-dependent timing.
 *
 *  The lengths are not secret and unequal lengths return false.
 */
BT_NODISCARD BT_API BtStatus
bt_crypto_timing_safe_equal(BtSlice left,
                                         BtSlice right,
                                         BtBool *out_equal);

/** Derive FRAME's multisig account from strictly increasing unique signatories.
 *  The count must fit SCALE Compact<u32>. The u16 threshold is encoded verbatim;
 *  derivation does not validate chain dispatch or spending conditions. */
BT_NODISCARD BT_API BtStatus
bt_crypto_multi_account_id_derive(BtAccountId32Slice signatories,
                                        uint16_t threshold,
                                        BtAccountId32 *out_account_id);

/** Writes to `out_account_id` the derivative account of `who` at `index`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_derivative_account_id_derive(const BtAccountId32 *who,
                                             uint16_t index,
                                             BtAccountId32 *out_account_id);

/** Derive pallet-proxy's pure AccountId32 for a runtime with u32 block numbers.
 *  `proxy_type` must contain the complete canonical SCALE encoding of that
 *  runtime's ProxyType, including its variant index and any fields. Obtain it
 *  through the owning metadata-backed or generated interface. This raw tuple
 *  derivation does not validate the encoded proxy type or runtime block width.
 */
BT_NODISCARD BT_API BtStatus
bt_crypto_pure_account_id_derive(const BtAccountId32 *who,
                                       const BtPureAccountLocation *location,
                                       BtSlice proxy_type,
                                       uint16_t index,
                                       BtAccountId32 *out_account_id);

/** Encode an AccountId as counted, non-NUL-terminated SS58 text.
 *
 *  `prefix` must be at most 16383 and must not be 46 or 47. Obtain the active
 *  chain prefix with `bt_metadata_ss58_prefix`. The output is at
 *  most `BT_CRYPTO_SS58_MAX_BYTES`.
 */
BT_NODISCARD BT_API BtStatus
bt_crypto_ss58_encode(const BtAccountId32 *account_id,
                                   uint16_t prefix,
                                   BtMutSlice out,
                                   size_t *out_written);

/** @param out_prefix Optionally receives the decoded network prefix; may be NULL. */
BT_NODISCARD BT_API BtStatus
bt_crypto_ss58_decode(BtSlice address,
                                   BtAccountId32 *out_account_id,
                                   uint16_t *out_prefix);

/** Compute the 32-byte BLAKE2b-256 hash of `input`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_blake2_256_hash(
    BtSlice input,
    uint8_t out[BT_CRYPTO_HASH256_BYTES]);

/** Compute the 16-byte BLAKE2b-128 hash of `input`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_blake2_128_hash(
    BtSlice input,
    uint8_t out[BT_CRYPTO_HASH128_BYTES]);

/** Compute the 32-byte Keccak-256 hash of `input`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_keccak_256_hash(
    BtSlice input,
    uint8_t out[BT_CRYPTO_HASH256_BYTES]);

/** Compute the 32-byte SHA-256 hash of `input`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_sha2_256_hash(
    BtSlice input,
    uint8_t out[BT_CRYPTO_HASH256_BYTES]);

/** Compute the 48-byte SHA-384 hash of `input`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_sha2_384_hash(
    BtSlice input,
    uint8_t out[BT_CRYPTO_HASH384_BYTES]);

/** Compute the 32-byte SHA3-256 hash of `input`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_sha3_256_hash(
    BtSlice input,
    uint8_t out[BT_CRYPTO_HASH256_BYTES]);

/** Compute the 16-byte TwoX-128 hash of `input`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_twox_128_hash(
    BtSlice input,
    uint8_t out[BT_CRYPTO_HASH128_BYTES]);

/** Compute the 8-byte TwoX-64 hash of `input`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_twox_64_hash(
    BtSlice input,
    uint8_t out[BT_CRYPTO_HASH64_BYTES]);

/** Compute the 32-byte TwoX-256 hash of `input`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_twox_256_hash(
    BtSlice input,
    uint8_t out[BT_CRYPTO_HASH256_BYTES]);

/** Derive a Substrate mini-secret with verbatim password bytes.
 *  The mnemonic grammar matches entropy_from_mnemonic; no Unicode normalization. */
BT_NODISCARD BT_API BtStatus
bt_crypto_mini_secret_from_mnemonic(BtSlice mnemonic,
                                                 BtSlice password,
                                                 BtSr25519MiniSecret *out_mini_secret);

/** Convert entropy to counted, non-NUL-terminated English BIP-39 mnemonic text.
 *
 *  Entropy is at most `BT_CRYPTO_MNEMONIC_ENTROPY_MAX_BYTES`; the
 *  mnemonic is at most `BT_CRYPTO_MNEMONIC_MAX_BYTES`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_mnemonic_from_entropy(BtSlice entropy,
                                             BtMutSlice out,
                                             size_t *out_written);

/** Convert counted English BIP-39 mnemonic text to entropy.
 *
 *  Lowercase English words are separated by ASCII spaces; leading, trailing
 *  and repeated spaces are accepted within the byte bound. Other whitespace
 *  and Unicode normalization are not supported.
 *  `mnemonic` is at most `BT_CRYPTO_MNEMONIC_MAX_BYTES`; decoded
 *  entropy is at most `BT_CRYPTO_MNEMONIC_ENTROPY_MAX_BYTES`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_entropy_from_mnemonic(BtSlice mnemonic,
                                             BtMutSlice out,
                                             size_t *out_written);

/** Borrow one counted English BIP-39 word for the linked artifact's lifetime. */
BT_NODISCARD BT_API BtStatus
bt_crypto_bip39_english_word(uint16_t index,
                                          BtSlice *out_word);

/** Return the half-open sorted range matching a lowercase ASCII prefix. */
BT_NODISCARD BT_API BtStatus
bt_crypto_bip39_english_prefix_range(
    BtSlice prefix,
    BtBip39EnglishWordRange *out_range);

/** Writes to `out_public_key` the public key of `*seed`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_ed25519_public_key_derive(const BtEd25519Seed *seed,
                                          BtEd25519PublicKey *out_public_key);

/** Writes to `out_seed` the hard child of `*seed` at `*chain_code`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_ed25519_hard_derive(const BtEd25519Seed *seed,
                                           const BtChainCode *chain_code,
                                           BtEd25519Seed *out_seed);

/** Derive an ed25519 seed from the SURI grammar in `docs/C_API.md`.
 *
 *  `uri` must be nonempty and every path junction must be nonempty. ed25519
 *  rejects soft `/junction` components. */
BT_NODISCARD BT_API BtStatus
bt_crypto_ed25519_seed_from_uri(BtSlice uri,
                                             BtEd25519Seed *out_seed);

/** Derive an ed25519 seed along the path grammar in `docs/C_API.md`.
 *
 *  The path may be empty; each present junction must be nonempty and hard. */
BT_NODISCARD BT_API BtStatus
bt_crypto_ed25519_path_derive(const BtEd25519Seed *seed,
                                           BtSlice path,
                                           BtEd25519Seed *out_seed);

/** Writes to `out_signature` the signature of `*seed` on `message`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_ed25519_sign(const BtEd25519Seed *seed,
                                    BtSlice message,
                                    BtEd25519Signature *out_signature);

/** Verifies `*signature` on `message` under `*public_key`: `Ok` when it holds,
 *  `CryptoVerificationFailed` when it is well formed and does not. */
BT_NODISCARD BT_API BtStatus
bt_crypto_ed25519_verify(const BtEd25519Signature *signature,
                                      const BtEd25519PublicKey *public_key,
                                      BtSlice message);

/** Derive the 33-byte compressed secp256k1 public key from a private key. */
BT_NODISCARD BT_API BtStatus
bt_crypto_ecdsa_public_key_derive(const BtEcdsaPrivateKey *private_key,
                                  BtEcdsaPublicKey *out_public_key);

/** Sign a 32-byte message hash with deterministic RFC 6979 nonces and low-S output.
 *
 *  The private key is a big-endian scalar in [1, secp256k1 order); otherwise
 *  returns CRYPTO_MALFORMED. Inputs remain borrowed for this call, must be
 *  disjoint from the signature output, and remain the caller's erasure duty.
 *  Failure leaves the signature unchanged. */
BT_NODISCARD BT_API BtStatus
bt_crypto_ecdsa_sign(const BtEcdsaPrivateKey *private_key,
                                  const BtH256 *message_hash,
                                  BtEcdsaSignature *out_signature);

/** Verify a 65-byte recoverable secp256k1 ECDSA signature against a compressed public key and 32-byte message hash. */
BT_NODISCARD BT_API BtStatus
bt_crypto_ecdsa_verify(const BtEcdsaSignature *signature,
                       const BtEcdsaPublicKey *public_key,
                       const BtH256 *message_hash);

/** Writes to `out_keypair` the keypair of `mini_secret`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_sr25519_keypair_from_mini_secret(
    const BtSr25519MiniSecret *mini_secret,
    BtSr25519Keypair *out_keypair);

/** Writes to `out_public_key` the public key of `*keypair`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_sr25519_public_key(const BtSr25519Keypair *keypair,
                                          BtSr25519PublicKey *out_public_key);

/** Writes to `out_chain_code` the chain code of the junction text `junction`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_junction_chain_code_derive(BtSlice junction,
                                           BtChainCode *out_chain_code);

/** Derive an sr25519 keypair from the SURI grammar in `docs/C_API.md`.
 *
 *  `uri` must be nonempty and every path junction must be nonempty. */
BT_NODISCARD BT_API BtStatus
bt_crypto_sr25519_keypair_from_uri(BtSlice uri,
                                                BtSr25519Keypair *out_keypair);

/** Derive an sr25519 keypair along the path grammar in `docs/C_API.md`.
 *
 *  The path may be empty; each present hard or soft junction must be nonempty. */
BT_NODISCARD BT_API BtStatus
bt_crypto_sr25519_path_derive(const BtSr25519Keypair *keypair,
                                           BtSlice path,
                                           BtSr25519Keypair *out_keypair);

/** Writes to `out_keypair` the hard child of `*keypair` at `*chain_code`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_sr25519_hard_derive(const BtSr25519Keypair *keypair,
                                           const BtChainCode *chain_code,
                                           BtSr25519Keypair *out_keypair);

/** Writes to `out_keypair` the soft child of `*keypair` at `*chain_code`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_sr25519_soft_derive(const BtSr25519Keypair *keypair,
                                           const BtChainCode *chain_code,
                                           BtSr25519Keypair *out_keypair);

/** `context` is part of the signing transcript. Use
 *  `BT_LIT(BT_CRYPTO_SR25519_SUBSTRATE_CONTEXT)` for Substrate; a
 *  signature made with another context can verify locally under that same
 *  context yet be rejected on-chain.
 */
BT_NODISCARD BT_API BtStatus
bt_crypto_sr25519_sign(const BtSr25519Keypair *keypair,
                                    const BtSr25519SignInput *signing,
                                    const BtSr25519SigningEntropy *entropy,
                                    BtSr25519Signature *out_signature);

/** Use `BT_LIT(BT_CRYPTO_SR25519_SUBSTRATE_CONTEXT)` when verifying a
 *  Substrate signature; `context` is part of the signed transcript. */
BT_NODISCARD BT_API BtStatus
bt_crypto_sr25519_verify(const BtSr25519Signature *signature,
                                      const BtSr25519PublicKey *public_key,
                                      const BtSr25519SignInput *signing);

/** Derives `output.len` bytes via one-shot RFC 5869 `HKDF-SHA-256(salt, ikm, info)` into
 *  `output`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_hkdf_sha256_derive(BtSlice salt,
                                          BtSlice ikm,
                                          BtSlice info,
                                          BtMutSlice out);

/** Derives `output.len` bytes via one-shot RFC 5869 `HKDF-SHA-512(salt, ikm, info)` into
 *  `output`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_hkdf_sha512_derive(BtSlice salt,
                                          BtSlice ikm,
                                          BtSlice info,
                                          BtMutSlice out);

/** Writes to `output_seed` the 64-byte standard BIP-39 seed of `mnemonic` under `passphrase`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_bip39_standard_seed(BtSlice mnemonic,
                                           BtSlice passphrase,
                                           BtBip39Seed *out_seed);

/** Writes to `output_is_small_order` whether `*public_key` is one of the 14 small-order
 *  Edwards25519 encodings (`BT_BOOL_TRUE` or `BT_BOOL_FALSE`). */
BT_NODISCARD BT_API BtStatus
bt_crypto_ed25519_is_small_order_encoding(
    const BtEd25519PublicKey *public_key,
    BtBool *out_is_small_order);

/** Writes to `output_rejected` whether `*account_id` is rejected by both legacy Curve25519
 *  public-key decoders (ZIP-215 Edwards25519 and canonical ristretto255). */
BT_NODISCARD BT_API BtStatus
bt_crypto_curve25519_rejects_legacy_public_keys(
    const BtAccountId32 *account_id,
    BtBool *out_rejected);

/** Writes to `output_account_id` the Substrate account id of compressed SEC1 public key
 *  `*compressed_public_key`: `blake2_256(compressed_public_key)`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_ecdsa_account_id(const BtEcdsaPublicKey *compressed_public_key,
                                        BtAccountId32 *out_account_id);

/** Writes to `output_account_id` the off-curve safe multisig account of strictly ascending
 *  `signatories` (`2..=100`) under `threshold` (`1..=signatories.len`). */
BT_NODISCARD BT_API BtStatus
bt_crypto_safe_multi_account_id(BtAccountId32Slice signatories,
                                             uint16_t threshold,
                                             BtAccountId32 *out_account_id);

/** Writes to `output_account_id` the off-curve safe derivative account of `*who` at `index`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_safe_derivative_account_id(const BtAccountId32 *who,
                                                  uint16_t index,
                                                  BtAccountId32 *out_account_id);

/** Writes to `output_account_id` the off-curve safe pure proxy account `*who` created at
 *  `*location` with SCALE-encoded `proxy_type` and `index`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_safe_pure_account_id(const BtAccountId32 *who,
                                            const BtPureAccountLocation *location,
                                            BtSlice proxy_type,
                                            uint16_t index,
                                            BtAccountId32 *out_account_id);

/** Returns the ML-DSA-65 key-generation scratch size in bytes (`6,144`). */
BT_NODISCARD BT_API size_t
bt_crypto_mldsa65_keygen_scratch_len(void);

/** Returns the ML-DSA-65 key-generation scratch alignment in bytes (`4`). */
BT_NODISCARD BT_API size_t
bt_crypto_mldsa65_keygen_scratch_align(void);

/** Returns the ML-DSA-65 signing scratch size in bytes (`8,192`). */
BT_NODISCARD BT_API size_t
bt_crypto_mldsa65_sign_scratch_len(void);

/** Returns the ML-DSA-65 signing scratch alignment in bytes (`4`). */
BT_NODISCARD BT_API size_t
bt_crypto_mldsa65_sign_scratch_align(void);

/** Returns the ML-DSA-65 verification scratch size in bytes (`7,168`). */
BT_NODISCARD BT_API size_t
bt_crypto_mldsa65_verify_scratch_len(void);

/** Returns the ML-DSA-65 verification scratch alignment in bytes (`4`). */
BT_NODISCARD BT_API size_t
bt_crypto_mldsa65_verify_scratch_align(void);

/** Derives an ML-DSA-65 key pair from `*seed`, using `scratch` as working memory, which is
 *  wiped. Scratch requires `bt_crypto_mldsa65_keygen_scratch_len()` bytes aligned to
 *  `bt_crypto_mldsa65_keygen_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_mldsa65_keygen(const BtMlDsa65Seed *seed,
                                      BtScratch scratch,
                                      BtMlDsa65PublicKey *out_public_key,
                                      BtMlDsa65SecretKey *out_secret_key);

/** Computes `tr = SHAKE256(public_key, 64)` into `output_tr`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_mldsa65_compute_tr(const BtMlDsa65PublicKey *public_key,
                                          BtMlDsa65Tr *out_tr);

/** Computes the FIPS 204 pure-mode message representative `mu` into `output_mu`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_mldsa65_compute_mu(const BtMlDsa65Tr *tr,
                                          BtSlice context,
                                          BtSlice message,
                                          BtMlDsa65Mu *out_mu);

/** Signs `message` under pure-mode `context` with `*secret_key` and `*randomness` into
 *  `output_signature`, using `scratch` as working memory, which is wiped. Scratch requires
 *  `bt_crypto_mldsa65_sign_scratch_len()` bytes aligned to
 *  `bt_crypto_mldsa65_sign_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_mldsa65_sign(const BtMlDsa65SecretKey *secret_key,
                                    BtSlice context,
                                    BtSlice message,
                                    const BtMlDsa65Randomness *randomness,
                                    BtScratch scratch,
                                    BtMlDsa65Signature *out_signature);

/** Signs a precomputed 64-byte message representative `*mu` with `*secret_key` and
 *  `*randomness` into `output_signature`, using `scratch` as working memory, which is wiped.
 *  Scratch requires `bt_crypto_mldsa65_sign_scratch_len()` bytes aligned to
 *  `bt_crypto_mldsa65_sign_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_mldsa65_sign_mu(const BtMlDsa65SecretKey *secret_key,
                                       const BtMlDsa65Mu *mu,
                                       const BtMlDsa65Randomness *randomness,
                                       BtScratch scratch,
                                       BtMlDsa65Signature *out_signature);

/** Verify an ML-DSA-65 signature over `context` and `message`.
 *  Scratch requires `bt_crypto_mldsa65_verify_scratch_len()` bytes aligned to `bt_crypto_mldsa65_verify_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_mldsa65_verify(const BtMlDsa65Signature *signature,
                         const BtMlDsa65PublicKey *public_key,
                         BtSlice context,
                         BtSlice message,
                         BtScratch scratch);

/** Verify an ML-DSA-65 signature over a precomputed `mu` message representative.
 *  Scratch requires `bt_crypto_mldsa65_verify_scratch_len()` bytes aligned to `bt_crypto_mldsa65_verify_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_mldsa65_verify_mu(const BtMlDsa65Signature *signature,
                            const BtMlDsa65PublicKey *public_key,
                            const BtMlDsa65Mu *mu,
                            BtScratch scratch);

/** Returns the ML-DSA-44 key-generation scratch size in bytes (`5,120`). */
BT_NODISCARD BT_API size_t
bt_crypto_mldsa44_keygen_scratch_len(void);

/** Returns the ML-DSA-44 key-generation scratch alignment in bytes (`4`). */
BT_NODISCARD BT_API size_t
bt_crypto_mldsa44_keygen_scratch_align(void);

/** Returns the ML-DSA-44 signing scratch size in bytes (`6,144`). */
BT_NODISCARD BT_API size_t
bt_crypto_mldsa44_sign_scratch_len(void);

/** Returns the ML-DSA-44 signing scratch alignment in bytes (`4`). */
BT_NODISCARD BT_API size_t
bt_crypto_mldsa44_sign_scratch_align(void);

/** Returns the ML-DSA-44 verification scratch size in bytes (`6,144`). */
BT_NODISCARD BT_API size_t
bt_crypto_mldsa44_verify_scratch_len(void);

/** Returns the ML-DSA-44 verification scratch alignment in bytes (`4`). */
BT_NODISCARD BT_API size_t
bt_crypto_mldsa44_verify_scratch_align(void);

/** Derives an ML-DSA-44 key pair from `*seed`, using `scratch` as working memory, which is
 *  wiped. Scratch requires `bt_crypto_mldsa44_keygen_scratch_len()` bytes aligned to
 *  `bt_crypto_mldsa44_keygen_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_mldsa44_keygen(const BtMlDsa44Seed *seed,
                         BtScratch scratch,
                         BtMlDsa44PublicKey *out_public_key,
                         BtMlDsa44SecretKey *out_secret_key);

/** Computes `tr = SHAKE256(public_key, 64)` into `out_tr`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_mldsa44_compute_tr(const BtMlDsa44PublicKey *public_key,
                             BtMlDsa44Tr *out_tr);

/** Computes the FIPS 204 pure-mode message representative `mu` into `out_mu`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_mldsa44_compute_mu(const BtMlDsa44Tr *tr,
                             BtSlice context,
                             BtSlice message,
                             BtMlDsa44Mu *out_mu);

/** Signs `message` under pure-mode `context` with `*secret_key` and `*randomness` into
 *  `out_signature`, using `scratch` as working memory, which is wiped. Scratch requires
 *  `bt_crypto_mldsa44_sign_scratch_len()` bytes aligned to
 *  `bt_crypto_mldsa44_sign_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_mldsa44_sign(const BtMlDsa44SecretKey *secret_key,
                       BtSlice context,
                       BtSlice message,
                       const BtMlDsa44Randomness *randomness,
                       BtScratch scratch,
                       BtMlDsa44Signature *out_signature);

/** Signs a precomputed 64-byte message representative `*mu` with `*secret_key` and
 *  `*randomness` into `out_signature`, using `scratch` as working memory, which is wiped.
 *  Scratch requires `bt_crypto_mldsa44_sign_scratch_len()` bytes aligned to
 *  `bt_crypto_mldsa44_sign_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_mldsa44_sign_mu(const BtMlDsa44SecretKey *secret_key,
                          const BtMlDsa44Mu *mu,
                          const BtMlDsa44Randomness *randomness,
                          BtScratch scratch,
                          BtMlDsa44Signature *out_signature);

/** Verify an ML-DSA-44 signature over `context` and `message`.
 *  Scratch requires `bt_crypto_mldsa44_verify_scratch_len()` bytes aligned to `bt_crypto_mldsa44_verify_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_mldsa44_verify(const BtMlDsa44Signature *signature,
                         const BtMlDsa44PublicKey *public_key,
                         BtSlice context,
                         BtSlice message,
                         BtScratch scratch);

/** Verify an ML-DSA-44 signature over a precomputed `mu` message representative.
 *  Scratch requires `bt_crypto_mldsa44_verify_scratch_len()` bytes aligned to `bt_crypto_mldsa44_verify_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_mldsa44_verify_mu(const BtMlDsa44Signature *signature,
                            const BtMlDsa44PublicKey *public_key,
                            const BtMlDsa44Mu *mu,
                            BtScratch scratch);

/** Returns the ML-DSA-87 verification scratch size in bytes (`9,216`). */
BT_NODISCARD BT_API size_t
bt_crypto_mldsa87_verify_scratch_len(void);

/** Returns the ML-DSA-87 verification scratch alignment in bytes (`4`). */
BT_NODISCARD BT_API size_t
bt_crypto_mldsa87_verify_scratch_align(void);

/** Computes `tr = SHAKE256(public_key, 64)` into `out_tr`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_mldsa87_compute_tr(const BtMlDsa87PublicKey *public_key,
                             BtMlDsa87Tr *out_tr);

/** Computes the FIPS 204 pure-mode message representative `mu` into `out_mu`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_mldsa87_compute_mu(const BtMlDsa87Tr *tr,
                             BtSlice context,
                             BtSlice message,
                             BtMlDsa87Mu *out_mu);

/** Verify an ML-DSA-87 signature over `context` and `message`.
 *  Scratch requires `bt_crypto_mldsa87_verify_scratch_len()` bytes aligned to `bt_crypto_mldsa87_verify_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_mldsa87_verify(const BtMlDsa87Signature *signature,
                         const BtMlDsa87PublicKey *public_key,
                         BtSlice context,
                         BtSlice message,
                         BtScratch scratch);

/** Verify an ML-DSA-87 signature over a precomputed `mu` message representative.
 *  Scratch requires `bt_crypto_mldsa87_verify_scratch_len()` bytes aligned to `bt_crypto_mldsa87_verify_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_mldsa87_verify_mu(const BtMlDsa87Signature *signature,
                            const BtMlDsa87PublicKey *public_key,
                            const BtMlDsa87Mu *mu,
                            BtScratch scratch);

/** Derives an SLH-DSA-SHAKE-128s key pair from `*seed` (`SK.seed || SK.prf || PK.seed`). */
BT_NODISCARD BT_API BtStatus
bt_crypto_slhdsa_shake128s_keygen(const BtSlhDsaShake128sSeed *seed,
                                  BtSlhDsaShake128sPublicKey *out_public_key,
                                  BtSlhDsaShake128sSecretKey *out_secret_key);

/** Signs `message` deterministically under FIPS 205 pure-mode `context` with `*secret_key`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_slhdsa_shake128s_sign_deterministic(const BtSlhDsaShake128sSecretKey *secret_key,
                                              BtSlice context,
                                              BtSlice message,
                                              BtSlhDsaShake128sSignature *out_signature);

/** Signs `message` under FIPS 205 pure-mode `context` with `*secret_key` and caller `*randomness`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_slhdsa_shake128s_sign_hedged(const BtSlhDsaShake128sSecretKey *secret_key,
                                       BtSlice context,
                                       BtSlice message,
                                       const BtSlhDsaShake128sRandomness *randomness,
                                       BtSlhDsaShake128sSignature *out_signature);

/** Verifies a FIPS 205 pure-mode SLH-DSA-SHAKE-128s signature over `context` and `message`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_slhdsa_shake128s_verify(const BtSlhDsaShake128sSignature *signature,
                                  const BtSlhDsaShake128sPublicKey *public_key,
                                  BtSlice context,
                                  BtSlice message);

/** Derives the 49-byte compressed SEC1 NIST P-384 public key of `*private_key`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_p384_public_key_derive(const BtP384PrivateKey *private_key,
                                 BtP384PublicKey *out_public_key);

/** Validates whether `*public_key` is a valid 49-byte compressed SEC1 NIST P-384 curve point. */
BT_NODISCARD BT_API BtStatus
bt_crypto_p384_public_key_validate(const BtP384PublicKey *public_key);

/** Signs a 48-byte SHA-384 `*prehash` deterministically (RFC 6979 HMAC-SHA-384, canonical low-S). */
BT_NODISCARD BT_API BtStatus
bt_crypto_p384_sign_prehash(const BtP384PrivateKey *private_key,
                            const BtP384Prehash *prehash,
                            BtP384Signature *out_signature);

/** Hashes `message` with SHA-384 and signs the digest deterministically (RFC 6979, low-S). */
BT_NODISCARD BT_API BtStatus
bt_crypto_p384_sign_message(const BtP384PrivateKey *private_key,
                            BtSlice message,
                            BtP384Signature *out_signature);

/** Verifies a canonical low-S NIST P-384 `*signature` over a 48-byte `*prehash`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_p384_verify_prehash(const BtP384Signature *signature,
                              const BtP384PublicKey *public_key,
                              const BtP384Prehash *prehash);

/** Hashes `message` with SHA-384 and verifies a canonical low-S NIST P-384 `*signature`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_p384_verify_message(const BtP384Signature *signature,
                              const BtP384PublicKey *public_key,
                              BtSlice message);

/** Returns the Falcon-512 key-generation scratch size in bytes (`26,624`). */
BT_NODISCARD BT_API size_t
bt_crypto_falcon512_keygen_scratch_len(void);

/** Returns the Falcon-512 key-generation scratch alignment in bytes (`8`). */
BT_NODISCARD BT_API size_t
bt_crypto_falcon512_keygen_scratch_align(void);

/** Returns the Falcon-512 signing and public-key scratch size in bytes (`40,960`). */
BT_NODISCARD BT_API size_t
bt_crypto_falcon512_sign_scratch_len(void);

/** Returns the Falcon-512 signing and public-key scratch alignment in bytes (`8`). */
BT_NODISCARD BT_API size_t
bt_crypto_falcon512_sign_scratch_align(void);

/** Returns the Falcon-512 verification scratch size in bytes (`2,048`). */
BT_NODISCARD BT_API size_t
bt_crypto_falcon512_verify_scratch_len(void);

/** Returns the Falcon-512 verification scratch alignment in bytes (`2`). */
BT_NODISCARD BT_API size_t
bt_crypto_falcon512_verify_scratch_align(void);

/** Derives a deterministic Falcon-512 key pair from `*seed`, using `scratch`, which is wiped.
 *  Scratch requires `bt_crypto_falcon512_keygen_scratch_len()` bytes aligned to
 *  `bt_crypto_falcon512_keygen_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_falcon512_keygen(const BtFalconSeed *seed,
                                        BtScratch scratch,
                                        BtFalcon512PublicKey *out_public_key,
                                        BtFalcon512SecretKey *out_secret_key);

/** Validates `*secret_key` and derives the Falcon-512 public key into `output_public_key`.
 *  Scratch requires `bt_crypto_falcon512_sign_scratch_len()` bytes aligned to
 *  `bt_crypto_falcon512_sign_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_falcon512_public_key(const BtFalcon512SecretKey *secret_key,
                                            BtScratch scratch,
                                            BtFalcon512PublicKey *out_public_key);

/** Signs `message` with Falcon-512 using `*secret_key` and `entropy`, writing
 *  `output_signature`. Scratch requires `bt_crypto_falcon512_sign_scratch_len()` bytes aligned
 *  to `bt_crypto_falcon512_sign_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_falcon512_sign(const BtFalcon512SecretKey *secret_key,
                                      BtSlice message,
                                      BtSlice entropy,
                                      BtScratch scratch,
                                      BtFalcon512Signature *out_signature);

/** Verify a Falcon-512 signature over `message`.
 *  Scratch requires `bt_crypto_falcon512_verify_scratch_len()` bytes aligned to `bt_crypto_falcon512_verify_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_falcon512_verify(const BtFalcon512Signature *signature,
                           const BtFalcon512PublicKey *public_key,
                           BtSlice message,
                           BtScratch scratch);

/** Returns the Falcon-1024 key-generation scratch size in bytes (`53,248`). */
BT_NODISCARD BT_API size_t
bt_crypto_falcon1024_keygen_scratch_len(void);

/** Returns the Falcon-1024 key-generation scratch alignment in bytes (`8`). */
BT_NODISCARD BT_API size_t
bt_crypto_falcon1024_keygen_scratch_align(void);

/** Returns the Falcon-1024 signing and public-key scratch size in bytes (`81,920`). */
BT_NODISCARD BT_API size_t
bt_crypto_falcon1024_sign_scratch_len(void);

/** Returns the Falcon-1024 signing and public-key scratch alignment in bytes (`8`). */
BT_NODISCARD BT_API size_t
bt_crypto_falcon1024_sign_scratch_align(void);

/** Returns the Falcon-1024 verification scratch size in bytes (`4,096`). */
BT_NODISCARD BT_API size_t
bt_crypto_falcon1024_verify_scratch_len(void);

/** Returns the Falcon-1024 verification scratch alignment in bytes (`2`). */
BT_NODISCARD BT_API size_t
bt_crypto_falcon1024_verify_scratch_align(void);

/** Derives a deterministic Falcon-1024 key pair from `*seed`, using `scratch`, which is wiped.
 *  Scratch requires `bt_crypto_falcon1024_keygen_scratch_len()` bytes aligned to
 *  `bt_crypto_falcon1024_keygen_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_falcon1024_keygen(const BtFalconSeed *seed,
                                         BtScratch scratch,
                                         BtFalcon1024PublicKey *out_public_key,
                                         BtFalcon1024SecretKey *out_secret_key);

/** Validates `*secret_key` and derives the Falcon-1024 public key into `output_public_key`.
 *  Scratch requires `bt_crypto_falcon1024_sign_scratch_len()` bytes aligned to
 *  `bt_crypto_falcon1024_sign_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_falcon1024_public_key(const BtFalcon1024SecretKey *secret_key,
                                             BtScratch scratch,
                                             BtFalcon1024PublicKey *out_public_key);

/** Signs `message` with Falcon-1024 using `*secret_key` and `entropy`, writing
 *  `output_signature`. Scratch requires `bt_crypto_falcon1024_sign_scratch_len()` bytes
 *  aligned to `bt_crypto_falcon1024_sign_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_falcon1024_sign(const BtFalcon1024SecretKey *secret_key,
                                       BtSlice message,
                                       BtSlice entropy,
                                       BtScratch scratch,
                                       BtFalcon1024Signature *out_signature);

/** Verify a Falcon-1024 signature over `message`.
 *  Scratch requires `bt_crypto_falcon1024_verify_scratch_len()` bytes aligned to `bt_crypto_falcon1024_verify_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_crypto_falcon1024_verify(const BtFalcon1024Signature *signature,
                            const BtFalcon1024PublicKey *public_key,
                            BtSlice message,
                            BtScratch scratch);

/* ========================================================================= */
/* 4. Timelock Encryption (Drand Quicknet)                                   */
/* ========================================================================= */
#define BT_TIMELOCK_PUBLIC_KEY_BYTES 96u

#define BT_TIMELOCK_SIGNATURE_BYTES 48u

#define BT_TIMELOCK_RANDOMNESS_BYTES 32u

#define BT_TIMELOCK_SCALAR_BYTES 32u

#define BT_TIMELOCK_AES_KEY_BYTES 32u

#define BT_TIMELOCK_NONCE_BYTES 12u

#define BT_TIMELOCK_QUICKNET_GENESIS_TIME UINT64_C(1692803367)

#define BT_TIMELOCK_QUICKNET_PERIOD UINT64_C(3)

#define BT_TIMELOCK_QUICKNET_PUBLIC_KEY_HEX                                           \
  "83cf0f2896adee7eb8b5f01fcad3912212c437e0073e911fb90022d3e760183c8c4b450b6a0a6c3ac6"             \
  "a5776a2d1064510d1fec758c921cc22b0e17e63aaf4bcb5ed66304de9cf809bd274ca73bab4af5a6e9"             \
  "c76a4bc09e76eae8991ef5ece45a"

typedef struct BtDrandPublicKey {
  uint8_t bytes[BT_TIMELOCK_PUBLIC_KEY_BYTES];
} BtDrandPublicKey;

typedef struct BtDrandSignature {
  uint8_t bytes[BT_TIMELOCK_SIGNATURE_BYTES];
} BtDrandSignature;

typedef struct BtDrandRandomness {
  uint8_t bytes[BT_TIMELOCK_RANDOMNESS_BYTES];
} BtDrandRandomness;

typedef struct BtDrandPulse {
  BtDrandPublicKey public_key;
  BtDrandSignature signature;
  uint64_t round;
  BtDrandRandomness randomness;
} BtDrandPulse;

typedef struct BtUid {
  uint16_t value;
} BtUid;

typedef struct BtWeight {
  uint16_t value;
} BtWeight;

typedef struct BtUidSlice {
  const BtUid *ptr;
  size_t len;
} BtUidSlice;

typedef struct BtUidMutSlice {
  BtUid *ptr;
  size_t len;
} BtUidMutSlice;

typedef struct BtWeightSlice {
  const BtWeight *ptr;
  size_t len;
} BtWeightSlice;

typedef struct BtWeightMutSlice {
  BtWeight *ptr;
  size_t len;
} BtWeightMutSlice;

/** Timelock sealing secrets.
 *
 *  `scalar_le` and `aes_key` must be unpredictable. The little-endian scalar
 *  is reduced modulo the BLS12-381 subgroup order; a zero result returns
 *  `BT_STATUS_TIMELOCK_INVALID_SCALAR`. All-zero `aes_key`
 *  returns `BT_STATUS_INVALID_ARGUMENT`.
 *  `nonce` need only be unique for a given `aes_key`. Securely erase all members
 *  after use. */
typedef struct BtTimelockEncryptionEntropy {
  uint8_t scalar_le[BT_TIMELOCK_SCALAR_BYTES];
  uint8_t aes_key[BT_TIMELOCK_AES_KEY_BYTES];
  uint8_t nonce[BT_TIMELOCK_NONCE_BYTES];
} BtTimelockEncryptionEntropy;

/** Returns the timelock encryption scratch size in bytes. */
BT_NODISCARD BT_API size_t bt_timelock_scratch_len(void);

/** Returns the timelock encryption scratch alignment in bytes. */
BT_NODISCARD BT_API size_t
bt_timelock_scratch_align(void);

/** Returns the timelock decryption scratch size in bytes. */
BT_NODISCARD BT_API size_t
bt_timelock_decrypt_scratch_len(void);

/** Returns the timelock decryption scratch alignment in bytes. */
BT_NODISCARD BT_API size_t
bt_timelock_decrypt_scratch_align(void);

/** Returns the timelock pulse verification scratch size in bytes. */
BT_NODISCARD BT_API size_t
bt_timelock_pulse_scratch_len(void);

/** Returns the timelock pulse verification scratch alignment in bytes. */
BT_NODISCARD BT_API size_t
bt_timelock_pulse_scratch_align(void);

/** Return the first Quicknet round published at or after a unix timestamp. */
BT_NODISCARD BT_API BtStatus
bt_timelock_round_derive(uint64_t unix_seconds, uint64_t *out_round);

/** Return the unix timestamp at which a Quicknet round is published. */
BT_NODISCARD BT_API BtStatus
bt_timelock_round_time_derive(uint64_t round, uint64_t *out_unix_seconds);

/** @param scratch `bt_timelock_pulse_scratch_len()` bytes aligned to
 * `bt_timelock_pulse_scratch_align()`.
 */
BT_NODISCARD BT_API BtStatus
bt_timelock_pulse_verify(const BtDrandPublicKey *public_key,
                                      const BtDrandSignature *signature,
                                      uint64_t round,
                                      const BtDrandRandomness *randomness,
                                      BtScratch scratch);

/** Encodes the weights payload of `hotkey`, `uids`, `values` and `version_key`. */
BT_NODISCARD BT_API BtStatus
bt_timelock_weights_payload_encode(const BtAccountId32 *hotkey,
                                                BtUidSlice uids,
                                                BtWeightSlice values,
                                                uint64_t version_key,
                                                BtMutSlice out,
                                                size_t *out_written);

/** On success, `*out_hotkey` borrows unchanged `payload`, or is NULL for legacy format.
 *  OUTPUT_TOO_SMALL reports required UID/value counts through `out_uid_count`
 *  and `out_value_count`; other outputs remain unchanged. */
BT_NODISCARD BT_API BtStatus
bt_timelock_weights_payload_decode(
    BtSlice payload,
    const BtAccountId32 **out_hotkey,
    BtUidMutSlice out_uids,
    BtWeightMutSlice out_values,
    size_t *out_uid_count,
    size_t *out_value_count,
    uint64_t *out_version_key);

/** @param scratch `bt_timelock_scratch_len()` bytes aligned to
 * `bt_timelock_scratch_align()`.
 */
BT_NODISCARD BT_API BtStatus
bt_timelock_encrypt(const BtDrandPublicKey *public_key,
                                 BtSlice plaintext,
                                 uint64_t round,
                                 const BtTimelockEncryptionEntropy *entropy,
                                 BtScratch scratch,
                                 BtMutSlice out,
                                 size_t *out_written);

/** Writes to `out_required` the length of the ciphertext of a message of `plaintext_length`
 *  bytes. */
BT_NODISCARD BT_API BtStatus
bt_timelock_ciphertext_size(size_t plaintext_length, size_t *out_required);

/** Decrypts AES_GCM_ ciphertext; ignores bytes following its envelope or AES body.
 * out_written reports plaintext bytes, not consumed ciphertext bytes.
 * @param scratch `bt_timelock_decrypt_scratch_len()` bytes aligned
 * to `bt_timelock_decrypt_scratch_align()`.
 */
BT_NODISCARD BT_API BtStatus
bt_timelock_decrypt(const BtDrandPulse *pulse,
                                 BtSlice encoded_ciphertext,
                                 BtScratch scratch,
                                 BtMutSlice out,
                                 size_t *out_written);

/* ========================================================================= */
/* 5. Metadata V16, RFC-0078 Proofs & Unified Cursors                        */
/* ========================================================================= */
#define BT_METADATA_HASH_BYTES 32u

#define BT_VALUE_KIND_COMPOSITE 0u

#define BT_VALUE_KIND_VARIANT 1u

#define BT_VALUE_KIND_SEQUENCE 2u

#define BT_VALUE_KIND_ARRAY 3u

#define BT_VALUE_KIND_TUPLE 4u

#define BT_VALUE_KIND_PRIMITIVE 5u

#define BT_VALUE_KIND_COMPACT 6u

#define BT_VALUE_KIND_BIT_SEQUENCE 7u

#define BT_PRIMITIVE_KIND_BOOL 0u

#define BT_PRIMITIVE_KIND_STRING 1u

#define BT_PRIMITIVE_KIND_U8 2u

#define BT_PRIMITIVE_KIND_U16 3u

#define BT_PRIMITIVE_KIND_U32 4u

#define BT_PRIMITIVE_KIND_U64 5u

#define BT_PRIMITIVE_KIND_U128 6u

#define BT_PRIMITIVE_KIND_U256 7u

#define BT_PRIMITIVE_KIND_I8 8u

#define BT_PRIMITIVE_KIND_I16 9u

#define BT_PRIMITIVE_KIND_I32 10u

#define BT_PRIMITIVE_KIND_I64 11u

#define BT_PRIMITIVE_KIND_I128 12u

#define BT_PRIMITIVE_KIND_I256 13u

#define BT_PRIMITIVE_KIND_CHAR 14u

typedef uint8_t BtValueKind;

typedef uint8_t BtPrimitiveKind;

typedef uint8_t BtCompactKind;

#define BT_COMPACT_KIND_UNIT 0u

#define BT_COMPACT_KIND_U8 1u

#define BT_COMPACT_KIND_U16 2u

#define BT_COMPACT_KIND_U32 3u

#define BT_COMPACT_KIND_U64 4u

#define BT_COMPACT_KIND_U128 5u

typedef uint8_t BtBitStore;

typedef uint8_t BtBitOrder;

#define BT_BIT_STORE_U8 8u

#define BT_BIT_STORE_U16 16u

#define BT_BIT_STORE_U32 32u

#define BT_BIT_STORE_U64 64u

#define BT_BIT_ORDER_LSB0 0u

#define BT_BIT_ORDER_MSB0 1u

/** Validated storage width in bits and logical order within each storage word. */
typedef struct BtBitSequenceFormat {
  BtBitStore store;
  BtBitOrder order;
} BtBitSequenceFormat;

/** Complete borrowed storage for exactly `bit_len` logical bits.
 *  `BtValueNode.bit_sequence_format` supplies width W and order when
 *  the value kind is BIT_SEQUENCE. Each W-bit storage word is little-endian.
 *  Logical index i selects word i/W and position p=i%W. Its numeric bit j is
 *  p for LSB0, or W-1-p for MSB0. Read byte (i/W)*(W/8)+j/8, bit j%8.
 *  Storage contains ceil(bit_len/W) complete words; unused final-word bits are
 *  validated zero padding. Empty values retain their format and borrow zero
 *  bytes. TypeIds describe the metadata definitions; format is already resolved.
 */
typedef struct BtBitSequence {
  uint32_t bit_store_type;
  uint32_t bit_order_type;
  uint32_t bit_len;
  BtSlice bytes;
} BtBitSequence;

typedef struct BtBitSequenceInput {
  uint32_t bit_len;
  BtSlice bytes;
} BtBitSequenceInput;

/** Decoded primitive payload selected by `BtPrimitiveKind`. */
typedef union BtPrimitive {
  BtBool boolean;
  BtSlice string;
  uint8_t u8;
  uint16_t u16;
  uint32_t u32;
  uint64_t u64;
  uint8_t u128[BT_SCALE_U128_BYTES];
  uint8_t u256[BT_SCALE_U256_BYTES];
  int8_t i8;
  int16_t i16;
  int32_t i32;
  int64_t i64;
  uint8_t i128[BT_SCALE_U128_BYTES];
  uint8_t i256[BT_SCALE_U256_BYTES];
  uint32_t character;
  BtBitSequence bit_sequence;
} BtPrimitive;

/** Read-only metadata handle backed by caller-owned encoded bytes and workspace.
 *  The handle is address-bound after initialization and must not be copied or moved.
 */
typedef struct BtMetadata BtMetadata;

typedef struct BtMetadataProofTransaction BtMetadataProofTransaction;

typedef struct BtMetadataProofValue BtMetadataProofValue;

typedef struct BtMetadataProofTransactionExtensionCursor {
  BT_ALIGN(8) uint8_t storage[16];
} BtMetadataProofTransactionExtensionCursor;

typedef struct BtMetadataProofTransactionExtrinsicMetadata {
  uint32_t address_type_id;
  uint32_t call_type_id;
  uint32_t signature_type_id;
  size_t extension_count;
  uint8_t version;
} BtMetadataProofTransactionExtrinsicMetadata;

typedef struct BtMetadataProofTransactionExtension {
  BtSlice identifier;
  BtSlice extension;
  BtSlice implicit;
  uint32_t extension_type_id;
  uint32_t implicit_type_id;
} BtMetadataProofTransactionExtension;

typedef struct BtMetadataCall {
  BtSlice pallet_name;
  BtSlice call_name;
} BtMetadataCall;

typedef struct BtMetadataStorageEntry {
  BtSlice pallet_name;
  BtSlice entry_name;
} BtMetadataStorageEntry;

typedef struct BtMetadataConstant {
  BtSlice pallet_name;
  BtSlice constant_name;
} BtMetadataConstant;

typedef struct BtMetadataRuntimeApiMethod {
  BtSlice api_name;
  BtSlice method_name;
} BtMetadataRuntimeApiMethod;

typedef struct BtMetadataViewFunction {
  BtSlice pallet_name;
  BtSlice function_name;
} BtMetadataViewFunction;

/** Caller-owned copyable state for walking one encoded SCALE value. */
typedef struct BtValueCursor {
  BT_ALIGN(8) uint8_t storage[608];
} BtValueCursor;

/** Caller-owned copyable state for constructing one encoded SCALE value. */
typedef struct BtValueEncoderCursor {
  BT_ALIGN(8) uint8_t storage[872];
} BtValueEncoderCursor;

/** Caller-owned copyable state for walking one scale-info type path. */
typedef struct BtTypePathCursor {
  BT_ALIGN(8) uint8_t storage[24];
} BtTypePathCursor;

/** Decoded SCALE value metadata and primitive payload. */
typedef struct BtValueNode {
  uint32_t child_count;
  BtValueKind kind;
  union {
    BtPrimitiveKind primitive;
    BtCompactKind compact_kind;
    uint8_t variant_index;
    /** Selected exactly when kind is BT_VALUE_KIND_BIT_SEQUENCE. */
    BtBitSequenceFormat bit_sequence_format;
  };
  union {
    BtPrimitive primitive_value;
    uint8_t compact_le[BT_SCALE_U128_BYTES];
  };
} BtValueNode;

/** One decoded value node with two independent borrow lifetimes.
 *  `depth` is 0 at the root and at most 64.
 *
 *  `encoded` borrows the node's own encoded header or leaf bytes, not its subtree.
 *  Composite, array, and tuple headers have zero bytes; a variant header is its
 *  index, and a sequence header is its compact length. Nodes are streamed before
 *  the whole value is validated. Accept the complete value only after next
 *  returns has_value=false or next_many returns done=true.
 *  `field_name`, `type_name`, and `variant_name` borrow the cursor owner's
 *  Metadata or proof backing. `type_name` is the authenticated scale-info
 *  field type name; it is not globally unique, and the type path remains the
 *  stronger identity.
 *  Those slices remain valid only while their respective backing ranges remain
 *  unchanged. A null name pointer means absent; a nonnull zero-length slice is
 *  a present empty name. */
typedef struct BtCursorNode {
  BtValueNode value;
  BtSlice encoded;
  BtSlice field_name;
  BtSlice type_name;
  BtSlice variant_name;
  uint32_t type_id;
  uint8_t depth;
} BtCursorNode;

typedef struct BtCursorNodeMutSlice {
  BtCursorNode *ptr;
  size_t len;
} BtCursorNodeMutSlice;

typedef struct BtMetadataProofInput {
  BtSlice call;
  BtSlice extension;
  BtSlice implicit;
  uint8_t decimals;
  BtSlice token_symbol;
} BtMetadataProofInput;

typedef struct BtMetadataProofTypeInput {
  uint32_t root_type_id;
  BtSlice encoded_value;
  uint8_t decimals;
  BtSlice token_symbol;
} BtMetadataProofTypeInput;

/** Returns the alignment a metadata workspace needs. */
BT_NODISCARD BT_API size_t
bt_metadata_workspace_align(void);

/** Returns the alignment a proof transaction workspace needs. */
BT_NODISCARD BT_API size_t
bt_metadata_proof_transaction_workspace_align(void);

/** Verify and bind an RFC-0078 proof and its exact transaction parts.
 *
 *  The returned transaction and values derived from it remain valid only while
 *  the handle, workspace, proof, call, extension, and implicit backings retain
 *  their addresses and contents. On insufficient workspace, only
 *  `out_required` changes and `out_transaction` may be null; the transaction
 *  output is required when construction can succeed.
 */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_transaction_init(
    BtSlice proof,
    BtSlice call,
    BtSlice extension,
    BtSlice implicit,
    BtMutSlice workspace,
    size_t *out_required,
    BtMetadataProofTransaction **out_transaction);

/** Writes the metadata digest the proof of `transaction` rebuilds to `out_digest`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_transaction_digest(
    const BtMetadataProofTransaction *transaction,
    BtH256 *out_digest);

/** Writes the runtime name the proof of `transaction` commits to, to `out_spec_name`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_transaction_spec_name(
    const BtMetadataProofTransaction *transaction,
    BtSlice *out_spec_name);

/** Writes the runtime version the proof of `transaction` commits to, to `out_spec_version`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_transaction_spec_version(
    const BtMetadataProofTransaction *transaction,
    uint32_t *out_spec_version);

/** Writes the SS58 address prefix the proof of `transaction` commits to, to
 *  `out_base58_prefix`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_transaction_base58_prefix(
    const BtMetadataProofTransaction *transaction,
    uint16_t *out_base58_prefix);

/** Writes the token decimals the proof of `transaction` commits to, to `out_decimals`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_transaction_decimals(
    const BtMetadataProofTransaction *transaction,
    uint8_t *out_decimals);

/** Writes the token symbol the proof of `transaction` commits to, to `out_token_symbol`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_transaction_token_symbol(
    const BtMetadataProofTransaction *transaction,
    BtSlice *out_token_symbol);

/** Writes the extrinsic metadata the proof of `transaction` records to
 *  `out_extrinsic_metadata`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_transaction_extrinsic_metadata(
    const BtMetadataProofTransaction *transaction,
    BtMetadataProofTransactionExtrinsicMetadata *out_extrinsic_metadata);

/** Lends the call of `transaction` in `out_call`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_transaction_call(
    const BtMetadataProofTransaction *transaction,
    BtSlice *out_call);

/** Lends the explicit extension values of `transaction` in `output_extension`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_transaction_extension(
    const BtMetadataProofTransaction *transaction,
    BtSlice *out_extension);

/** Lends the implicit extension values of `transaction` in `output_implicit`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_transaction_implicit(
    const BtMetadataProofTransaction *transaction,
    BtSlice *out_implicit);

/** Starts `out_cursor` at the first extension of `transaction`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_transaction_extension_cursor_init(
    const BtMetadataProofTransaction *transaction,
    BtMetadataProofTransactionExtensionCursor *out_cursor);

/** Writes the next extension of `cursor` to `out_extension`, and whether there was one to
 *  `out_has_value`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_transaction_extension_cursor_next(
    BtMetadataProofTransactionExtensionCursor *cursor,
    BtMetadataProofTransactionExtension *out_extension,
    BtBool *out_has_value);

/** Starts `out_cursor` on the call of `transaction`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_transaction_value_cursor_call_init(
    const BtMetadataProofTransaction *transaction,
    BtValueCursor *out_cursor);

/** Starts `out_cursor` on the explicit value of the extension `extension_index` of
 *  `transaction`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_transaction_value_cursor_extension_init(
    const BtMetadataProofTransaction *transaction,
    size_t extension_index,
    BtValueCursor *out_cursor);

/** Starts `output_cursor` on the implicit value of the extension `extension_index` of
 *  `transaction`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_transaction_value_cursor_implicit_init(
    const BtMetadataProofTransaction *transaction,
    size_t extension_index,
    BtValueCursor *out_cursor);

/** Starts `out_cursor` at the first segment of the path of `type_id`, a type the proof of
 *  `transaction` holds. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_transaction_type_path_cursor_type_init(
    const BtMetadataProofTransaction *transaction,
    uint32_t type_id,
    BtTypePathCursor *out_cursor);

/** Returns the alignment a proof value workspace needs. */
BT_NODISCARD BT_API size_t
bt_metadata_proof_value_workspace_align(void);

/** Verify and bind one typed RFC-0078 proof envelope and exact SCALE value.
 *
 *  The returned value remains valid only while its handle, workspace, envelope,
 *  and encoded-value backings retain their addresses and contents. The root is
 *  an authenticated RFC-0078 PerId, not a Metadata TypeId.
 *  On insufficient workspace, only `out_required` changes and `out_value` may
 *  be null; the value output is required when construction can succeed.
 */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_value_init(
    BtSlice envelope,
    BtSlice encoded_value,
    BtMutSlice workspace,
    size_t *out_required,
    BtMetadataProofValue **out_value);

/** Writes the metadata digest the proof of `value` rebuilds to `out_digest`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_value_digest(
    const BtMetadataProofValue *value,
    BtH256 *out_digest);

/** Writes the runtime name the proof of `value` commits to, to `out_spec_name`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_value_spec_name(
    const BtMetadataProofValue *value,
    BtSlice *out_spec_name);

/** Writes the runtime version the proof of `value` commits to, to `out_spec_version`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_value_spec_version(
    const BtMetadataProofValue *value,
    uint32_t *out_spec_version);

/** Writes the SS58 address prefix the proof of `value` commits to, to `output_base58_prefix`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_value_base58_prefix(
    const BtMetadataProofValue *value,
    uint16_t *out_base58_prefix);

/** Writes the token decimals the proof of `value` commits to, to `output_decimals`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_value_decimals(
    const BtMetadataProofValue *value,
    uint8_t *out_decimals);

/** Writes the token symbol the proof of `value` commits to, to `out_token_symbol`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_value_token_symbol(
    const BtMetadataProofValue *value,
    BtSlice *out_token_symbol);

/** Writes the root type of `value` to `out_root_per_id`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_value_root_per_id(
    const BtMetadataProofValue *value,
    uint32_t *out_root_per_id);

/** Lends the encoding of `value` in `output_encoded`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_value_encoded(
    const BtMetadataProofValue *value,
    BtSlice *out_encoded);

/** Starts `out_cursor` on the encoding of `value`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_value_cursor_init(
    const BtMetadataProofValue *value,
    BtValueCursor *out_cursor);

/** Starts `out_cursor` at the first segment of the path of the root type of `value`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_value_root_path_cursor_init(
    const BtMetadataProofValue *value,
    BtTypePathCursor *out_cursor);

/** Starts `out_cursor` at the first segment of the path of `type_id`, a type the proof of
 *  `value` holds. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_value_type_path_cursor_type_init(
    const BtMetadataProofValue *value,
    uint32_t type_id,
    BtTypePathCursor *out_cursor);

/** Size and initialize metadata that borrows `metadata_bytes` and `workspace`.
 *
 *  The handle and every cursor or slice derived from it remain valid only while
 *  both backing ranges remain unchanged. On insufficient workspace, among published
 *  outputs only `out_required` changes and `out_metadata` may be null; the Metadata output
 *  is required when construction can succeed.
 */
BT_NODISCARD BT_API BtStatus
bt_metadata_init(BtSlice metadata_bytes,
                              BtMutSlice workspace,
                              size_t *out_required,
                              const BtMetadata **out_metadata);

/** Writes the SS58 address prefix of `metadata` to `out_prefix`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_ss58_prefix(const BtMetadata *metadata, uint16_t *out_prefix);

/** Writes the runtime version of `metadata` to `output_version`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_spec_version(const BtMetadata *metadata,
                                      uint32_t *out_version);

/** Writes the transaction format version of `metadata` to `output_version`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_transaction_version(const BtMetadata *metadata,
                                             uint32_t *out_version);

/** Returns the type of the call a `call` names, in `out_type_id`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_call_type_id(const BtMetadata *metadata,
                                      const BtMetadataCall *call,
                                      uint32_t *out_type_id);

/** Returns the value type of the storage entry `entry` names, in `output_type_id`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_storage_entry_type_id(const BtMetadata *metadata,
                                               const BtMetadataStorageEntry *entry,
                                               uint32_t *out_type_id);

/** Returns the type of the constant `constant` names, in `output_type_id`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_constant_type_id(const BtMetadata *metadata,
                                          const BtMetadataConstant *constant,
                                          uint32_t *out_type_id);

/** Returns the result type of the runtime API method `method` names, in `output_type_id`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_runtime_api_method_type_id(
    const BtMetadata *metadata,
    const BtMetadataRuntimeApiMethod *method,
    uint32_t *out_type_id);

/** Returns the error type of the pallet `pallet_name`, in `out_type_id`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_pallet_error_type_id(const BtMetadata *metadata,
                                              BtSlice pallet_name,
                                              uint32_t *out_type_id);

/** Returns the event type of the pallet `pallet_name`, in `out_type_id`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_pallet_event_type_id(const BtMetadata *metadata,
                                              BtSlice pallet_name,
                                              uint32_t *out_type_id);

/** Return a variant name borrowed from the metadata's encoded backing bytes.
 *
 *  The slice lives as long as the metadata backing remains unchanged. */
BT_NODISCARD BT_API BtStatus
bt_metadata_variant_name(const BtMetadata *metadata,
                                      uint32_t type_id,
                                      uint8_t variant_index,
                                      BtSlice *out_name);

/** Returns the index of the variant `variant_name` of the enum `type_id`, in
 *  `out_variant_index`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_variant_index(const BtMetadata *metadata,
                                       uint32_t type_id,
                                       BtSlice variant_name,
                                       uint8_t *out_variant_index);

/** Return a pallet name with the same backing lifetime and text contract as
 *  `bt_metadata_variant_name`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_pallet_name(const BtMetadata *metadata,
                                     uint8_t pallet_index,
                                     BtSlice *out_name);

/** Initialize a type-path cursor that borrows the metadata backing. */
BT_NODISCARD BT_API BtStatus
bt_metadata_type_path_cursor_type_init(const BtMetadata *metadata,
                                                    uint32_t type_id,
                                                    BtTypePathCursor *out_cursor);

/** Advance any unified `BtTypePathCursor` by one path segment; `*out_has_value` is
 *  `BT_BOOL_FALSE` at end. */
BT_NODISCARD BT_API BtStatus
bt_type_path_cursor_next(BtTypePathCursor *cursor,
                                               BtSlice *out_segment,
                                               BtBool *out_has_value);

/** Open a value cursor that borrows `encoded` and the metadata backing. */
BT_NODISCARD BT_API BtStatus
bt_metadata_value_cursor_type_init(const BtMetadata *metadata,
                                                uint32_t type_id,
                                                BtSlice encoded,
                                                BtValueCursor *out_cursor);

/** Advance any unified `BtValueCursor` by one node; `*out_has_value` is `BT_BOOL_FALSE` at end. */
BT_NODISCARD BT_API BtStatus
bt_value_cursor_next(BtValueCursor *cursor,
                                           BtCursorNode *out_node,
                                           BtBool *out_has_value);

/** Advance any unified `BtValueCursor` up to `scratch_nodes.len` nodes in one call. */
BT_NODISCARD BT_API BtStatus
bt_value_cursor_next_many(
    BtValueCursor *cursor,
    BtCursorNodeMutSlice scratch_nodes,
    size_t *out_written,
    BtBool *out_done);

/** Skip the current node and its entire subtree in any unified `BtValueCursor`. */
BT_NODISCARD BT_API BtStatus
bt_value_cursor_skip(BtValueCursor *cursor,
                                           BtBool *out_skipped);

/** Initialize a value encoder that borrows the metadata backing. */
BT_NODISCARD BT_API BtStatus
bt_metadata_value_encoder_cursor_type_init(
    const BtMetadata *metadata,
    uint32_t type_id,
    BtMutSlice out,
    BtValueEncoderCursor *out_cursor);

/** Finish the target selected at initialization after every field is complete.
 *  A null, zero-length retained output measures successfully and returns OK.
 *  Nonempty short output returns OUTPUT_TOO_SMALL; out_written receives its
 *  required length. out_error_field may be NULL; incomplete encoding returns
 *  RUNTIME_ENCODE_MISMATCH and writes its zero-based field ordinal, not a byte
 *  offset. Other returns preserve it.
 */
BT_NODISCARD BT_API BtStatus
bt_metadata_value_encode(BtValueEncoderCursor *cursor,
                                      size_t *out_written,
                                      uint32_t *out_error_field);

/** Fixed structural arity comes from retained Metadata; only a sequence takes its length. */
BT_NODISCARD BT_API BtStatus
bt_metadata_value_encoder_cursor_composite_push(
    BtValueEncoderCursor *cursor,
    size_t *out_written);

/** Pushes the variant `variant_index` of an enum, whose fields follow. */
BT_NODISCARD BT_API BtStatus
bt_metadata_value_encoder_cursor_variant_push(BtValueEncoderCursor *cursor,
                                                           uint8_t variant_index,
                                                           size_t *out_written);

/** Pushes a sequence of `length` elements, which follow. */
BT_NODISCARD BT_API BtStatus
bt_metadata_value_encoder_cursor_sequence_push(
    BtValueEncoderCursor *cursor,
    size_t length,
    size_t *out_written);

/** Pushes an array, whose elements follow. */
BT_NODISCARD BT_API BtStatus
bt_metadata_value_encoder_cursor_array_push(BtValueEncoderCursor *cursor,
                                                         size_t *out_written);

/** Pushes a tuple, whose items follow. */
BT_NODISCARD BT_API BtStatus
bt_metadata_value_encoder_cursor_tuple_push(BtValueEncoderCursor *cursor,
                                                         size_t *out_written);

/** Pushes the primitive `primitive` held by `value`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_value_encoder_cursor_primitive_push(
    BtValueEncoderCursor *cursor,
    BtPrimitiveKind primitive,
    const BtPrimitive *value,
    size_t *out_written);

/** Pushes a compact integer of the width `compact_kind`, `little_endian`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_value_encoder_cursor_compact_push(
    BtValueEncoderCursor *cursor,
    BtCompactKind compact_kind,
    const uint8_t little_endian[BT_SCALE_U128_BYTES],
    size_t *out_written);

/** Pushes the bit sequence `bit_sequence`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_value_encoder_cursor_bit_sequence_push(
    BtValueEncoderCursor *cursor,
    const BtBitSequenceInput *bit_sequence,
    size_t *out_written);

/** Pushes `encoded`, a complete value of the expected field, after validating it. */
BT_NODISCARD BT_API BtStatus
bt_metadata_value_encoder_cursor_encoded_push(BtValueEncoderCursor *cursor,
                                                           BtSlice encoded,
                                                           size_t *out_written);

/** Push one metadata-directed `[N]u8` value without one call per byte. */
BT_NODISCARD BT_API BtStatus
bt_metadata_value_encoder_cursor_bytes_push(BtValueEncoderCursor *cursor,
                                                         BtSlice raw,
                                                         size_t *out_written);

/** Return the scratch size shared by metadata hashing and proof encoding. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_encode_scratch_size(const BtMetadata *metadata,
                                                   size_t *out_required);

/** Writes the RFC-0078 digest of `metadata` with the token `decimals` and `token_symbol` to
 *  `out_metadata_hash`, building its tree in `scratch`. Scratch requires
 *  `bt_metadata_proof_encode_scratch_size()` bytes (alignment 1); on
 *  `BT_STATUS_INSUFFICIENT_SCRATCH`, `*out_scratch_required` reports the required byte count. */
BT_NODISCARD BT_API BtStatus bt_metadata_hash(
    const BtMetadata *metadata,
    uint8_t decimals,
    BtSlice token_symbol,
    BtScratch scratch,
    uint8_t out_metadata_hash[BT_METADATA_HASH_BYTES]);

/** Verify storage proof and borrow the matched value from a proof node.
 *
 *  `out_value` remains valid while every slice in `proof_nodes` remains
 *  unchanged. */
BT_NODISCARD BT_API BtStatus
bt_metadata_storage_proof_verify(const BtH256 *state_root,
                                              BtSlice key,
                                              BtSliceSlice proof_nodes,
                                              BtSlice *out_value);

/** Writes the workspace bytes needed to index `node_count` proof nodes for multi-key verification. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_index_workspace_len(size_t node_count,
                                      size_t *out_len);

/** Resolves the 32-byte root of the default child trie `child_storage_key` from `proof_nodes`
 *  against `*state_root`. Returns `BT_STATUS_METADATA_STORAGE_ABSENT` when the child trie is
 *  absent. */
BT_NODISCARD BT_API BtStatus
bt_metadata_child_storage_root_verify(const BtH256 *state_root,
                                      BtSlice child_storage_key,
                                      BtSliceSlice proof_nodes,
                                      BtH256 *out_child_root);

/** Verifies `key` inside default child trie `child_storage_key` from `proof_nodes` against
 *  `*state_root` and borrows the matched value inside `proof_nodes` in `out_value`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_child_storage_proof_verify(const BtH256 *state_root,
                                       BtSlice child_storage_key,
                                       BtSlice key,
                                       BtSliceSlice proof_nodes,
                                       BtSlice *out_value);

/** Verifies every key in `keys` against `*state_root` using one proof index built in `workspace`.
 *  `out_values.len` must equal `keys.len`. Writes `out_values` only after every key verifies. */
BT_NODISCARD BT_API BtStatus
bt_metadata_storage_proof_verify_many(const BtH256 *state_root,
                                      BtSliceSlice keys,
                                      BtSliceSlice proof_nodes,
                                      BtScratch workspace,
                                      BtOptionalSliceMutSlice out_values);

/** Resolves default child trie `child_storage_key` once against `*state_root` using `workspace`
 *  and verifies every key in `keys` into `out_values`. Returns `BT_STATUS_METADATA_STORAGE_ABSENT`
 *  without modifying `out_values` when the child trie itself is absent. */
BT_NODISCARD BT_API BtStatus
bt_metadata_child_storage_proof_verify_many(const BtH256 *state_root,
                                            BtSlice child_storage_key,
                                            BtSliceSlice keys,
                                            BtSliceSlice proof_nodes,
                                            BtScratch workspace,
                                            BtOptionalSliceMutSlice out_values);

/** Starts `out_cursor` on the call `call`, written to `out`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_value_encoder_cursor_call_init(
    const BtMetadata *metadata,
    const BtMetadataCall *call,
    BtMutSlice out,
    BtValueEncoderCursor *out_cursor);

/** Starts `output_cursor` on a key of the storage entry `entry`, written to `output`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_value_encoder_cursor_storage_key_init(
    const BtMetadata *metadata,
    const BtMetadataStorageEntry *entry,
    BtMutSlice out,
    BtValueEncoderCursor *out_cursor);

/** Decode recoverable SCALE key components from one metadata-selected storage key.
 *  OUTPUT_TOO_SMALL sets `out_parts` to required component/byte counts without
 *  changing `out` or `out_lengths`. On success, `out_lengths` contains each
 *  component's encoded byte length. */
BT_NODISCARD BT_API BtStatus
bt_metadata_storage_key_decode(const BtMetadata *metadata,
                                            const BtMetadataStorageEntry *entry,
                                            BtSlice key,
                                            BtMutSlice out,
                                            BtSizeMutSlice out_lengths,
                                            BtByteSequenceExtent *out_parts);

/** Starts `output_cursor` on the parameters of the runtime API method `method`, written to
 *  `output`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_value_encoder_cursor_runtime_api_input_init(
    const BtMetadata *metadata,
    const BtMetadataRuntimeApiMethod *method,
    BtMutSlice out,
    BtValueEncoderCursor *out_cursor);

/** Starts `output_cursor` on the parameters of the view function `function`, written to
 *  `output`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_value_encoder_cursor_view_function_input_init(
    const BtMetadata *metadata,
    const BtMetadataViewFunction *function,
    BtMutSlice out,
    BtValueEncoderCursor *out_cursor);

/** Open a call-value cursor that borrows `encoded` and the metadata backing. */
BT_NODISCARD BT_API BtStatus
bt_metadata_value_cursor_call_init(const BtMetadata *metadata,
                                                BtSlice encoded,
                                                BtValueCursor *out_cursor);

/** Open a pallet-event cursor that borrows `encoded` and the metadata backing. */
BT_NODISCARD BT_API BtStatus
bt_metadata_value_cursor_event_init(const BtMetadata *metadata,
                                                 BtSlice pallet_name,
                                                 BtSlice encoded,
                                                 BtValueCursor *out_cursor);

/** Open a pallet-error cursor that borrows `encoded` and the metadata backing. */
BT_NODISCARD BT_API BtStatus
bt_metadata_value_cursor_pallet_error_init(const BtMetadata *metadata,
                                                        BtSlice pallet_name,
                                                        BtSlice encoded,
                                                        BtValueCursor *out_cursor);

/** Open an API-result cursor that borrows `encoded` and the metadata backing. */
BT_NODISCARD BT_API BtStatus
bt_metadata_value_cursor_runtime_api_result_init(
    const BtMetadata *metadata,
    const BtMetadataRuntimeApiMethod *method,
    BtSlice encoded,
    BtValueCursor *out_cursor);

/** Open a view-result cursor that borrows `encoded` and the metadata backing. */
BT_NODISCARD BT_API BtStatus
bt_metadata_value_cursor_view_function_result_init(
    const BtMetadata *metadata,
    const BtMetadataViewFunction *function,
    BtSlice encoded,
    BtValueCursor *out_cursor);

/** Open a constant-value cursor over bytes borrowed from metadata.
 *
 *  `out_encoded` and every node's encoded range point into the metadata backing
 *  and live while that backing remains unchanged. */
BT_NODISCARD BT_API BtStatus
bt_metadata_value_cursor_constant_init(const BtMetadata *metadata,
                                                    const BtMetadataConstant *constant,
                                                    BtValueCursor *out_cursor,
                                                    BtSlice *out_encoded);

/** Open a storage-value cursor that borrows `encoded` and the metadata backing. */
BT_NODISCARD BT_API BtStatus
bt_metadata_value_cursor_storage_init(const BtMetadata *metadata,
                                                   const BtMetadataStorageEntry *entry,
                                                   BtSlice encoded,
                                                   BtValueCursor *out_cursor);

/** Encode an RFC-0078 metadata proof for a transaction.
 *  Scratch requires `bt_metadata_proof_encode_scratch_size()` bytes (alignment 1).
 *  On `BT_STATUS_OK` or `BT_STATUS_INSUFFICIENT_SCRATCH`, `out_scratch_required`
 *  receives the same requirement as `bt_metadata_proof_encode_scratch_size`.
 *  `out_written` receives the required proof length on those statuses and
 *  `BT_STATUS_OUTPUT_TOO_SMALL`. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_encode(
    const BtMetadata *metadata,
    const BtMetadataProofInput *input,
    BtScratch scratch,
    size_t *out_scratch_required,
    BtMutSlice out,
    size_t *out_written,
    uint8_t out_metadata_hash[BT_METADATA_HASH_BYTES]);

/** Write a proof-bound value envelope for one Metadata-owned root type.
 *  Scratch requires `bt_metadata_proof_encode_scratch_size()` bytes (alignment 1); on `BT_STATUS_INSUFFICIENT_SCRATCH`, `*out_scratch_required` reports the required byte count. */
BT_NODISCARD BT_API BtStatus
bt_metadata_proof_value_encode(
    const BtMetadata *metadata,
    const BtMetadataProofTypeInput *input,
    BtScratch scratch,
    size_t *out_scratch_required,
    BtMutSlice out,
    size_t *out_written,
    uint8_t out_metadata_hash[BT_METADATA_HASH_BYTES]);

/* ========================================================================= */
/* 6. Runtime Extrinsics & Mortality                                         */
/* ========================================================================= */
#define BT_EXTRINSIC_PART_ADDRESS 0u

#define BT_EXTRINSIC_PART_SIGNATURE 1u

#define BT_EXTRINSIC_PART_EXTENSION 2u

#define BT_EXTRINSIC_PART_CALL 3u

typedef uint8_t BtExtrinsicPartKind;

#define BT_RUNTIME_SIGNING_MESSAGE_MAX_BYTES 256u

/** Mortal transaction era; an absent RuntimeOptionalEra represents immortality. */
typedef struct BtRuntimeEra {
  uint64_t period;
  uint64_t phase;
} BtRuntimeEra;

typedef struct BtRuntimeOptionalEra {
  BtRuntimeEra value;
  BtBool present;
} BtRuntimeOptionalEra;

/** One bare-extrinsic component with two independent borrow lifetimes.
 *
 *  `encoded` borrows the extrinsic supplied to the cursor constructor.
 *  `extension_identifier` borrows the metadata handle's encoded bytes. Each
 *  remains valid only while its own backing range remains unchanged. */
typedef struct BtExtrinsicPart {
  BtSlice encoded;
  BtSlice extension_identifier;
  uint32_t type_id;
  BtExtrinsicPartKind kind;
} BtExtrinsicPart;

/** Caller-owned copyable state for walking one bare or signed extrinsic. */
typedef struct BtExtrinsicCursor {
  BT_ALIGN(8) uint8_t storage[48];
} BtExtrinsicCursor;

typedef struct BtRuntimeTransactionExtension {
  BtSlice identifier;
  BtSlice extension;
  BtSlice implicit;
} BtRuntimeTransactionExtension;

typedef struct BtRuntimeTransactionExtensionSlice {
  const BtRuntimeTransactionExtension *ptr;
  size_t len;
} BtRuntimeTransactionExtensionSlice;

typedef struct BtRuntimeEraInput {
  uint64_t period;
  uint64_t current;
} BtRuntimeEraInput;

typedef struct BtRuntimeEraBirth {
  uint64_t birth;
  uint64_t period;
} BtRuntimeEraBirth;

typedef struct BtRuntimeTransaction {
  BtSlice call;
  BtSlice extension;
  BtSlice implicit;
} BtRuntimeTransaction;

typedef uint8_t BtRuntimeSignatureScheme;

#define BT_RUNTIME_SIGNATURE_SCHEME_ED25519 0u

#define BT_RUNTIME_SIGNATURE_SCHEME_SR25519 1u

#define BT_RUNTIME_SIGNATURE_SCHEME_ECDSA 2u

/** Return a mortal era's birth block and effective period.
 *
 *  @param out_birth Receives the block whose hash anchors the era and the
 *  effective quantised period.
 */
BT_NODISCARD BT_API BtStatus
bt_runtime_extrinsic_era_derive(const BtRuntimeEraInput *input,
                                             BtRuntimeEraBirth *out_birth);

/** Encode the canonical two-byte mortal era; period zero rounds to four. */
BT_NODISCARD BT_API BtStatus
bt_runtime_extrinsic_era_mortal_encode(const BtRuntimeEraInput *input,
                                                    uint8_t out[2]);

/** Decode an era; absent means the immortal era.
 *
 *  @param out_era Receives the optional mortal era.
 */
BT_NODISCARD BT_API BtStatus
bt_runtime_extrinsic_era_decode(BtSlice encoded,
                                             BtRuntimeOptionalEra *out_era,
                                             size_t *out_consumed);

/** Open a cursor over a bare or signed extrinsic.
 *
 *  The cursor and each part's `encoded` slice borrow `encoded`; extension
 *  identifiers borrow metadata. Keep both backings unchanged until exhaustion. */
BT_NODISCARD BT_API BtStatus
bt_runtime_extrinsic_cursor_init(const BtMetadata *metadata,
                                              BtSlice encoded,
                                              BtExtrinsicCursor *out_cursor);

/** Advance a Metadata-, proof-, or exact-runtime extrinsic cursor, returning
 *  `BtExtrinsicPart` borrows from its retained backing. */
BT_NODISCARD BT_API BtStatus
bt_runtime_extrinsic_cursor_next(BtExtrinsicCursor *cursor,
                                              BtExtrinsicPart *out_part,
                                              BtBool *out_has_value);

/** Encode the unreduced runtime signing payload. */
BT_NODISCARD BT_API BtStatus
bt_runtime_signing_payload_encode(const BtMetadata *metadata,
                                               BtSlice call,
                                               BtSlice extension,
                                               BtSlice implicit,
                                               BtMutSlice out,
                                               size_t *out_written);

/** Encode the Substrate signing message from an unreduced payload. */
BT_NODISCARD BT_API BtStatus
bt_runtime_signing_message_encode(BtSlice payload,
                                               BtMutSlice out,
                                               size_t *out_written);

/** Validate and encode the reduced signing message for one Metadata transaction. */
BT_NODISCARD BT_API BtStatus
bt_runtime_transaction_signing_message_encode(
    const BtMetadata *metadata,
    BtSlice call,
    BtSlice extension,
    BtSlice implicit,
    BtMutSlice out,
    size_t *out_written);

/** Validate and encode one bare extrinsic, preferring declared v4 over v5. */
BT_NODISCARD BT_API BtStatus
bt_runtime_bare_extrinsic_encode(const BtMetadata *metadata,
                                              BtSlice call,
                                              BtMutSlice out,
                                              size_t *out_written);

/** Emit identified values in the authenticated signed-v4 extension order. */
BT_NODISCARD BT_API BtStatus
bt_runtime_transaction_extensions_encode(
    const BtMetadata *metadata,
    BtRuntimeTransactionExtensionSlice values,
    BtMutSlice out_extension,
    size_t *out_extension_written,
    BtMutSlice out_implicit,
    size_t *out_implicit_written);

/** Open a cursor only when the encoded extrinsic matches the bound transaction.
 *  Signed decoding requires authenticated address and signature types; a proof
 *  omitting a required type or variant returns RUNTIME_UNKNOWN_TYPE.
 */
BT_NODISCARD BT_API BtStatus
bt_runtime_proof_extrinsic_cursor_init(
    const BtMetadataProofTransaction *transaction,
    BtSlice encoded,
    BtExtrinsicCursor *out_cursor);

/** Encode an ed25519-signed v4 extrinsic using its declared extension set. */
BT_NODISCARD BT_API BtStatus
bt_runtime_signed_extrinsic_ed25519_encode(
    const BtMetadata *metadata,
    const BtRuntimeTransaction *transaction,
    const BtAccountId32 *account_id,
    const BtEd25519Signature *signature,
    BtMutSlice out,
    size_t *out_written);

/** Encode an sr25519-signed v4 extrinsic using its declared extension set. */
BT_NODISCARD BT_API BtStatus
bt_runtime_signed_extrinsic_sr25519_encode(
    const BtMetadata *metadata,
    const BtRuntimeTransaction *transaction,
    const BtAccountId32 *account_id,
    const BtSr25519Signature *signature,
    BtMutSlice out,
    size_t *out_written);

/** Encode an ecdsa-signed v4 extrinsic using its declared extension set. */
BT_NODISCARD BT_API BtStatus
bt_runtime_signed_extrinsic_ecdsa_encode(
    const BtMetadata *metadata,
    const BtRuntimeTransaction *transaction,
    const BtAccountId32 *account_id,
    const BtEcdsaSignature *signature,
    BtMutSlice out,
    size_t *out_written);

/** Sign and encode a runtime extrinsic with a local ed25519 seed. */
BT_NODISCARD BT_API BtStatus
bt_runtime_extrinsic_ed25519_sign(const BtMetadata *metadata,
                                               BtSlice call,
                                               BtSlice extension,
                                               BtSlice implicit,
                                               const BtEd25519Seed *seed,
                                               BtMutSlice out,
                                               size_t *out_written);

/** Sign and encode a runtime extrinsic with a local sr25519 keypair. */
BT_NODISCARD BT_API BtStatus
bt_runtime_extrinsic_sr25519_sign(const BtMetadata *metadata,
                                               const BtRuntimeTransaction *transaction,
                                               const BtSr25519Keypair *keypair,
                                               const BtSr25519SigningEntropy *entropy,
                                               BtMutSlice out,
                                               size_t *out_written);

/** Sign and encode a runtime extrinsic with a local secp256k1 key. */
BT_NODISCARD BT_API BtStatus
bt_runtime_extrinsic_ecdsa_sign(const BtMetadata *metadata,
                                             BtSlice call,
                                             BtSlice extension,
                                             BtSlice implicit,
                                             const BtEcdsaPrivateKey *private_key,
                                             BtMutSlice out,
                                             size_t *out_written);

/** Writes whether the metadata's extrinsic `MultiAddress` declares a `Raw(Vec<u8>)` variant
 *  into `output_has_tag`, and its variant tag byte (or `0` when absent) into `output_tag`. */
BT_NODISCARD BT_API BtStatus
bt_runtime_raw_address_tag(const BtMetadata *metadata,
                                        BtBool *out_has_tag,
                                        uint8_t *out_tag);

/** Writes a signed v4 extrinsic carrying `MultiAddress::Raw(raw_address)`. */
BT_NODISCARD BT_API BtStatus
bt_runtime_signed_extrinsic_raw_encode(
    const BtMetadata *metadata,
    const BtRuntimeTransaction *transaction,
    BtSlice raw_address,
    BtRuntimeSignatureScheme signature_scheme,
    BtSlice signature,
    BtMutSlice out,
    size_t *out_written);

typedef uint8_t BtRuntimeDigestKind;

#define BT_RUNTIME_DIGEST_OTHER 0u

#define BT_RUNTIME_DIGEST_CONSENSUS 4u

#define BT_RUNTIME_DIGEST_SEAL 5u

#define BT_RUNTIME_DIGEST_PRE_RUNTIME 6u

#define BT_RUNTIME_DIGEST_RUNTIME_ENVIRONMENT_UPDATED 8u

typedef uint8_t BtRuntimeStateVersion;

#define BT_RUNTIME_STATE_VERSION_V0 0u

#define BT_RUNTIME_STATE_VERSION_V1 1u

/** Decoded view of a canonical Substrate block header. */
typedef struct BtRuntimeHeaderView {
  BtH256 parent_hash;
  BtH256 state_root;
  BtH256 extrinsics_root;
  BtSlice digest_bytes;
  size_t digest_offset;
  size_t digest_count;
  uint32_t number;
} BtRuntimeHeaderView;

/** One decoded Substrate header digest item borrowing the encoded header. */
typedef struct BtRuntimeDigestItem {
  BtSlice data;
  uint8_t engine_id[4];
  BtRuntimeDigestKind kind;
} BtRuntimeDigestItem;

/** Caller-owned copyable cursor over a validated header's digest items. */
typedef struct BtRuntimeDigestCursor {
  BT_ALIGN(8) uint8_t storage[40];
} BtRuntimeDigestCursor;

/** Classical Substrate GRANDPA authority set (`SCALE Vec<([u8; 32], u64)>` + `set_id`). */
typedef struct BtGrandpaAuthoritySet {
  BtSlice authorities_encoded;
  uint64_t set_id;
} BtGrandpaAuthoritySet;

/** Finalized block hash and number proved by a GRANDPA justification. */
typedef struct BtGrandpaTarget {
  BtH256 hash;
  uint32_t number;
} BtGrandpaTarget;

/** Verified outcome of a GRANDPA justification. */
typedef struct BtGrandpaVerifiedJustification {
  uint64_t round;
  size_t precommit_count;
  BtGrandpaTarget target;
} BtGrandpaVerifiedJustification;

/** Verified outcome of a classical GRANDPA warp-sync proof. */
typedef struct BtGrandpaVerifiedWarpProof {
  BtGrandpaAuthoritySet next_set;
  BtSlice last_header_encoded;
  size_t fragment_count;
  BtBool is_finished;
} BtGrandpaVerifiedWarpProof;

/** Decodes a canonical Substrate block header into `out_header`. */
BT_NODISCARD BT_API BtStatus
bt_runtime_header_decode(BtSlice encoded,
                         BtRuntimeHeaderView *out_header);

/** Validates a canonical Substrate block header and writes its BLAKE2b-256 hash to `out_hash`. */
BT_NODISCARD BT_API BtStatus
bt_runtime_header_hash(BtSlice encoded,
                       BtH256 *out_hash);

/** Validates `encoded_header` and initializes `out_cursor` to iterate its digest items. */
BT_NODISCARD BT_API BtStatus
bt_runtime_header_digest_cursor_init(BtSlice encoded_header,
                                     BtRuntimeDigestCursor *out_cursor);

/** Advances `*cursor` by one digest item. Sets `*out_present` to `BT_BOOL_TRUE` when an item was
 *  read, or `BT_BOOL_FALSE` when exhausted. */
BT_NODISCARD BT_API BtStatus
bt_runtime_digest_cursor_next(BtRuntimeDigestCursor *cursor,
                              BtRuntimeDigestItem *out_item,
                              BtBool *out_present);

/** Computes Substrate's ordered `extrinsics_root` over `extrinsics` under `version` into `out_root`. */
BT_NODISCARD BT_API BtStatus
bt_runtime_extrinsics_root_compute(BtSliceSlice extrinsics,
                                   BtRuntimeStateVersion version,
                                   BtH256 *out_root);

/** Verifies that `extrinsics` hash to `*expected_root` under `version`. Returns `BT_STATUS_OK` on
 *  match or `BT_STATUS_CRYPTO_VERIFICATION_FAILED` on mismatch. */
BT_NODISCARD BT_API BtStatus
bt_runtime_extrinsics_root_verify(const BtH256 *expected_root,
                                  BtSliceSlice extrinsics,
                                  BtRuntimeStateVersion version);

/** Writes the workspace bytes needed for classical GRANDPA verification into `out_len`. */
BT_NODISCARD BT_API BtStatus
bt_runtime_grandpa_workspace_len(size_t authority_count,
                                 size_t ancestry_count,
                                 size_t *out_len);

/** Returns the required alignment in bytes of the classical GRANDPA workspace (`1`). */
BT_NODISCARD BT_API size_t
bt_runtime_grandpa_workspace_align(void);

/** Verifies a classical Ed25519 `GrandpaJustification` against `*authority_set` using `workspace`. */
BT_NODISCARD BT_API BtStatus
bt_runtime_grandpa_justification_verify(BtSlice justification,
                                        const BtGrandpaAuthoritySet *authority_set,
                                        BtScratch workspace,
                                        BtGrandpaVerifiedJustification *out_verified);

/** Verifies a classical checkpoint-based `WarpSyncProof` starting at `*initial_set` using
 *  `workspace`. Refuses unauthenticated `ForcedChange` digests. */
BT_NODISCARD BT_API BtStatus
bt_runtime_grandpa_warp_proof_verify(BtSlice warp_proof,
                                     const BtGrandpaAuthoritySet *initial_set,
                                     BtScratch workspace,
                                     BtGrandpaVerifiedWarpProof *out_verified);

/* ========================================================================= */
/* 7. Subtensor Protocol                                                     */
/* ========================================================================= */
typedef struct BtNetUid {
  uint16_t value;
} BtNetUid;

#define BT_SUBTENSOR_CALL_PREIMAGE_RELATION_BYTES 16u

#define BT_SUBTENSOR_CALL_PREIMAGE_RELATION_ALIGNMENT 8u

#define BT_SUBTENSOR_VERSIONED_ORDER_ALIGNMENT BT_ALIGNOF(uint64_t)

#define BT_SUBTENSOR_VERSIONED_ORDER_BYTES \
  (sizeof(void *) == 8u ? 144u : \
   (BT_SUBTENSOR_VERSIONED_ORDER_ALIGNMENT == 8u ? 96u : 92u))

typedef struct BtSubtensorSigningTransaction BtSubtensorSigningTransaction;

typedef struct BtSubtensorVersionedOrder BtSubtensorVersionedOrder;

typedef struct BtNetUidStorageIndex {
  uint16_t value;
} BtNetUidStorageIndex;

/** Both spans are nonempty and remain immutable for the retained lifetime. */
typedef struct BtSubtensorCallPreimageInput {
  BtSlice envelope;
  BtSlice call;
} BtSubtensorCallPreimageInput;

/** Unordered distinct proof-bound RuntimeCalls. Missing preimages are valid;
 *  one input may satisfy multiple authenticated relationships with its hash. */
typedef struct BtSubtensorCallPreimageInputSlice {
  const BtSubtensorCallPreimageInput *ptr;
  size_t len;
} BtSubtensorCallPreimageInputSlice;

typedef struct BtSubtensorCallPreimageCursor {
  BT_ALIGN(8) uint8_t storage[16];
} BtSubtensorCallPreimageCursor;

/** Copyable relation retained by its originating SigningTransaction. */
typedef struct BtSubtensorCallPreimageRelation {
  BT_ALIGN(BT_SUBTENSOR_CALL_PREIMAGE_RELATION_ALIGNMENT)
  uint8_t storage[BT_SUBTENSOR_CALL_PREIMAGE_RELATION_BYTES];
} BtSubtensorCallPreimageRelation;

typedef struct BtSubtensorCallPreimageView {
  BtSlice containing_call;
  BtH256 call_hash;
  BtBool has_preimage;
} BtSubtensorCallPreimageView;

typedef uint8_t BtSubtensorVersionedOrderSigningForm;

#define BT_SUBTENSOR_VERSIONED_ORDER_SIGNING_FORM_RAW 0u

#define BT_SUBTENSOR_VERSIONED_ORDER_SIGNING_FORM_WRAPPED 1u

#define BT_SUBTENSOR_VERSIONED_ORDER_SIGNING_FORM_READABLE 2u

#define BT_SUBTENSOR_VERSIONED_ORDER_MULTISIGNATURE_ENCODED_BYTES 65u

typedef struct BtSubtensorSigningTransactionMeasurement {
  size_t workspace;
  size_t scratch;
  size_t signed_extrinsic_ed25519;
  size_t signed_extrinsic_sr25519;
  size_t signed_extrinsic_ecdsa;
} BtSubtensorSigningTransactionMeasurement;

typedef uint8_t BtSubtensorSigningTransactionMortalityKind;

#define BT_SUBTENSOR_SIGNING_TRANSACTION_MORTALITY_IMMORTAL 0u

#define BT_SUBTENSOR_SIGNING_TRANSACTION_MORTALITY_MORTAL 1u

typedef struct BtSubtensorSigningTransactionMortalityView {
  BtSubtensorSigningTransactionMortalityKind kind;
  struct {
    BtSlice encoded_header;
    BtSlice encoded_digest;
    BtH256 block_hash;
    BtH256 parent_hash;
    BtH256 state_root;
    BtH256 extrinsics_root;
    uint64_t number;
    uint64_t period;
    uint64_t death_exclusive;
  } mortal;
} BtSubtensorSigningTransactionMortalityView;

/** Transfer proof-transaction signing ownership and retain authenticated mortality.
 *
 *  Retains the proof's reconstructed RFC-0078 digest through enabled mode-1
 *  CheckMetadataHash and canonical Some(digest) signing data. The supported
 *  runtime verifies the signature using its own metadata digest: an accepted
 *  transaction cannot acquire a different metadata interpretation from the one
 *  bound into this reviewed authority. This does not independently authenticate
 *  canonical metadata, state, finality, or runtime-code provenance before signing.
 *  Applications may apply an additional digest pin through the proof-transaction
 *  digest accessor before construction. No independent pin is required here.
 *  Copies the account and borrows the proof transaction, mortal header,
 *  preimage envelopes and calls, and workspace at their original addresses and
 *  contents. Immortal input requires an empty header and zero proof nodes.
 *  Proof nodes and scratch are transient. Workspace and nonempty scratch use
 *  the alignment returned above. On insufficient workspace, only
 *  `out_measurement` changes and `out_signing_transaction` may be null. Other
 *  failures leave both outputs unchanged. Success publishes both outputs.
 */
typedef struct BtSubtensorSigningTransactionInput {
  BtAccountId32 account;
  BtSlice encoded_header;
  BtSliceSlice last_runtime_upgrade_proof_nodes;
  BtSubtensorCallPreimageInputSlice preimage_calls;
} BtSubtensorSigningTransactionInput;

#define BT_SUBTENSOR_MASTER_SEED_BYTES 32u

#define BT_SUBTENSOR_DERIVED_SEED_BYTES 32u

#define BT_SUBTENSOR_FALCON_RANDOMNESS_BYTES 32u

#define BT_SUBTENSOR_HASHED_COMMITMENT_BYTES 32u

#define BT_SUBTENSOR_HASHED_DESCRIPTOR_BYTES 34u

#define BT_SUBTENSOR_HASHED_SIGNER_ADDRESS_BYTES 106u

#define BT_SUBTENSOR_HASHED_MESSAGE_ENVELOPE_BYTES 138u

#define BT_SUBTENSOR_HASHED_RECEIVING_ADDRESS_BYTES 60u

#define BT_SUBTENSOR_PQ_COMMITMENT_BYTES 64u

#define BT_SUBTENSOR_PQ_DESCRIPTOR_BYTES 66u

#define BT_SUBTENSOR_PQ_RECEIVING_ADDRESS_BYTES 103u

#define BT_SUBTENSOR_MLDSA65_SIGNER_ADDRESS_BYTES 5367u

#define BT_SUBTENSOR_FALCON512_SIGNER_ADDRESS_BYTES 1669u

#define BT_SUBTENSOR_FALCON1024_SIGNER_ADDRESS_BYTES 3179u

#define BT_SUBTENSOR_EVM_ALIAS_STORAGE_KEY_BYTES 68u

#define BT_SUBTENSOR_PROFILE_HASHED_SR25519 1u

#define BT_SUBTENSOR_PROFILE_HASHED_ED25519 3u

#define BT_SUBTENSOR_PROFILE_MLDSA65_ROTATING 4u

#define BT_SUBTENSOR_PROFILE_MLDSA65_FIXED 5u

#define BT_SUBTENSOR_PROFILE_FALCON512_ROTATING 6u

#define BT_SUBTENSOR_PROFILE_FALCON512_FIXED 7u

#define BT_SUBTENSOR_PROFILE_FALCON1024_ROTATING 8u

#define BT_SUBTENSOR_PROFILE_FALCON1024_FIXED 9u
#define BT_SUBTENSOR_DERIVATION_ROLE_TRANSACTION 0u

typedef uint8_t BtSubtensorEvmBindingKind;

#define BT_SUBTENSOR_EVM_BINDING_LEGACY 0u

#define BT_SUBTENSOR_EVM_BINDING_BOUND 1u

typedef uint8_t BtSubtensorSigningAuthorityKind;

#define BT_SUBTENSOR_SIGNING_AUTHORITY_TRUSTED 0u

#define BT_SUBTENSOR_SIGNING_AUTHORITY_STORAGE_PROOF 1u

#define BT_SUBTENSOR_SIGNING_AUTHORITY_STATELESS_FIXED 2u

/** Secret 32-byte Subtensor master recovery seed; securely erase it after use. */
typedef struct BtSubtensorMasterSeed {
  uint8_t bytes[BT_SUBTENSOR_MASTER_SEED_BYTES];
} BtSubtensorMasterSeed;

/** Secret 32-byte per-generation derived seed; securely erase it after use. */
typedef struct BtSubtensorDerivedSeed {
  uint8_t bytes[BT_SUBTENSOR_DERIVED_SEED_BYTES];
} BtSubtensorDerivedSeed;

/** Secret 32-byte Falcon hedging randomness; securely erase it after use. */
typedef struct BtSubtensorFalconRandomness {
  uint8_t bytes[BT_SUBTENSOR_FALCON_RANDOMNESS_BYTES];
} BtSubtensorFalconRandomness;

typedef struct BtSubtensorHashedCommitment {
  uint8_t bytes[BT_SUBTENSOR_HASHED_COMMITMENT_BYTES];
} BtSubtensorHashedCommitment;

/** Wire format: `version(1) || scheme(1) || initial_commitment(32)`. */
typedef struct BtSubtensorHashedDescriptor {
  uint8_t bytes[BT_SUBTENSOR_HASHED_DESCRIPTOR_BYTES];
} BtSubtensorHashedDescriptor;

typedef struct BtSubtensorHashedSignerAddress {
  uint8_t bytes[BT_SUBTENSOR_HASHED_SIGNER_ADDRESS_BYTES];
} BtSubtensorHashedSignerAddress;

/** Canonical 138-byte `BTHMSG01` envelope shared by Subtensor message auth and btauth/1. */
typedef struct BtSubtensorHashedMessageEnvelope {
  uint8_t bytes[BT_SUBTENSOR_HASHED_MESSAGE_ENVELOPE_BYTES];
} BtSubtensorHashedMessageEnvelope;

typedef struct BtSubtensorPqCommitment {
  uint8_t bytes[BT_SUBTENSOR_PQ_COMMITMENT_BYTES];
} BtSubtensorPqCommitment;

/** Wire format: `version(1) || algorithm(1) || initial_commitment(64)`. */
typedef struct BtSubtensorPqDescriptor {
  uint8_t bytes[BT_SUBTENSOR_PQ_DESCRIPTOR_BYTES];
} BtSubtensorPqDescriptor;

typedef struct BtSubtensorMlDsa65SignerAddress {
  uint8_t bytes[BT_SUBTENSOR_MLDSA65_SIGNER_ADDRESS_BYTES];
} BtSubtensorMlDsa65SignerAddress;

typedef struct BtSubtensorFalcon512SignerAddress {
  uint8_t bytes[BT_SUBTENSOR_FALCON512_SIGNER_ADDRESS_BYTES];
} BtSubtensorFalcon512SignerAddress;

typedef struct BtSubtensorFalcon1024SignerAddress {
  uint8_t bytes[BT_SUBTENSOR_FALCON1024_SIGNER_ADDRESS_BYTES];
} BtSubtensorFalcon1024SignerAddress;

typedef struct BtSubtensorHashedSigningAuthority {
  uint64_t generation;
  BtAccountId32 account;
  BtSubtensorHashedCommitment next_commitment;
} BtSubtensorHashedSigningAuthority;

/** Trusted hashed-v1 verification authority for one generation and expected commitment. */
typedef struct BtSubtensorHashedVerifyAuthority {
  uint64_t generation;
  BtSubtensorHashedDescriptor descriptor;
  BtSubtensorHashedCommitment expected_commitment;
} BtSubtensorHashedVerifyAuthority;

/** Trusted post-quantum verification authority for one generation and expected commitment. */
typedef struct BtSubtensorPqAuthority {
  uint64_t generation;
  BtSubtensorPqDescriptor descriptor;
  BtSubtensorPqCommitment expected_commitment;
} BtSubtensorPqAuthority;

/** Post-quantum transaction authorization signing request. */
typedef struct BtSubtensorPqSignRequest {
  uint64_t generation;
  BtRuntimeTransaction transaction;
  BtAccountId32 account;
  BtSubtensorPqCommitment next_commitment;
  uint8_t profile;
} BtSubtensorPqSignRequest;

/** Key-rotation parameters and hedging randomness for retained-handle ML-DSA-65 signing. */
typedef struct BtSubtensorMlDsa65SigningInput {
  uint64_t generation; /**< 0 for fixed profile 5; active generation for rotating profile 4. */
  BtSubtensorPqCommitment next_commitment; /**< Next commitment (for fixed profile 5, must equal descriptor bytes 2..66). */
  BtMlDsa65Randomness randomness; /**< 32-byte signing randomness (zero for deterministic FIPS 204). */
} BtSubtensorMlDsa65SigningInput;

typedef struct BtSubtensorEvmAccountBinding {
  BtAccountId32 account_id;
  BtSubtensorEvmBindingKind kind;
} BtSubtensorEvmAccountBinding;

/** Signing-transaction authority proof for a hashed-v1 profile. */
typedef struct BtSubtensorSigningHashedAuthority {
  BtSubtensorHashedVerifyAuthority trusted;
  BtSliceSlice proof_nodes;
  BtSubtensorSigningAuthorityKind kind;
} BtSubtensorSigningHashedAuthority;

/** Signing-transaction authority proof for a post-quantum profile. */
typedef struct BtSubtensorSigningPqAuthority {
  BtSubtensorPqAuthority trusted;
  BtSliceSlice proof_nodes;
  BtSubtensorSigningAuthorityKind kind;
} BtSubtensorSigningPqAuthority;

typedef struct BtWeightConstraint {
  uint16_t max_weight_limit;
  uint16_t min_allowed_weights;
} BtWeightConstraint;

/** Bind a proof value to a Subtensor VersionedOrder, signer, and signing form.
 *  The resulting order is address-bound and borrows the proof value for its
 *  lifetime; keep both at their original addresses and contents. Downstream
 *  payload, message, and terminal operations use the retained form. Success
 *  transfers signing ownership; review remains available until terminal success.
 *  Workspace must have the published size and alignment.
 *  Root netuid zero returns SUBTENSOR_INVALID_NETUID without transferring ownership.
 */
BT_NODISCARD BT_API BtStatus
bt_subtensor_versioned_order_init(
    BtMetadataProofValue *value,
    const BtAccountId32 *expected_signer,
    BtSubtensorVersionedOrderSigningForm form,
    BtMutSlice workspace,
    BtSubtensorVersionedOrder **out_order);

/** Writes the signing payload of `order` to `out`, and its length to `out_written`, also when
 *  `out` is too small. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_versioned_order_signing_payload_encode(
    const BtSubtensorVersionedOrder *order,
    BtMutSlice out,
    size_t *out_written);

/** Writes the signing message of `order` to `out`, and its length to `out_written`, also when
 *  `out` is too small. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_versioned_order_signing_message_encode(
    const BtSubtensorVersionedOrder *order,
    BtMutSlice out,
    size_t *out_written);

/** Verify the retained signing message and encode its MultiSignature.
 *  Output may replace consumed envelope/order bytes, but cannot overlap either
 *  retained workspace or the signature. Failure changes neither output nor
 *  ownership.
 *  Success consumes the order and proof value, including copied review cursors.
 */
BT_NODISCARD BT_API BtStatus
bt_subtensor_versioned_order_multisignature_ed25519_encode(
    BtSubtensorVersionedOrder *order,
    const BtEd25519Signature *signature,
    uint8_t out[BT_SUBTENSOR_VERSIONED_ORDER_MULTISIGNATURE_ENCODED_BYTES]);

/** As `bt_subtensor_versioned_order_multisignature_ed25519_encode`, for an sr25519 signature. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_versioned_order_multisignature_sr25519_encode(
    BtSubtensorVersionedOrder *order,
    const BtSr25519Signature *signature,
    uint8_t out[BT_SUBTENSOR_VERSIONED_ORDER_MULTISIGNATURE_ENCODED_BYTES]);

/** Writes the signing form of `order` to `out_form`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_versioned_order_signing_form(
    const BtSubtensorVersionedOrder *order,
    BtSubtensorVersionedOrderSigningForm *out_form);

/** Open the original authenticated VersionedOrder for retained traversal. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_versioned_order_value_cursor_init(
    const BtSubtensorVersionedOrder *order,
    BtValueCursor *out_cursor);

/** Validates a proof value as `VersionedOrder::Authorized` owned by `*expected_signer` and
 *  computes its 32-byte `order_id` under `*genesis_hash` into `output_order_id`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_versioned_order_authorized_order_id(
    const BtMetadataProofValue *value,
    const BtAccountId32 *expected_signer,
    const BtH256 *genesis_hash,
    BtH256 *out_order_id);

/** Validates a proof value as `VersionedOrder::Authorized` owned by `*expected_signer` and
 *  computes its 64-byte SHAKE256 `approval_commitment` under `*genesis_hash` into
 *  `output_commitment`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_versioned_order_authorized_approval_commitment(
    const BtMetadataProofValue *value,
    const BtAccountId32 *expected_signer,
    const BtH256 *genesis_hash,
    uint8_t out_commitment[64]);

/** Returns the workspace alignment of a signing transaction. */
BT_NODISCARD BT_API size_t
bt_subtensor_signing_transaction_workspace_align(void);

/** Binds the available proof transaction `transaction` to `input` in `workspace`. Workspace
 *  and nonempty scratch require alignment
 *  `bt_subtensor_signing_transaction_workspace_align()`; on `BT_STATUS_INSUFFICIENT_WORKSPACE`
 *  or `BT_STATUS_INSUFFICIENT_SCRATCH`, `out_measurement` reports required byte counts. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_signing_transaction_init(
    BtMetadataProofTransaction *transaction,
    const BtSubtensorSigningTransactionInput *input,
    BtScratch proof_scratch,
    BtMutSlice workspace,
    BtSubtensorSigningTransactionMeasurement *out_measurement,
    BtSubtensorSigningTransaction **out_signing_transaction);

/** Writes the mortality of `transaction` to `out_mortality`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_signing_transaction_mortality_view(
    const BtSubtensorSigningTransaction *transaction,
    BtSubtensorSigningTransactionMortalityView *out_mortality);

/** Writes the signer of `transaction` to `out_account`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_signing_transaction_account(
    const BtSubtensorSigningTransaction *transaction,
    BtAccountId32 *out_account);

/** Writes the signing message of `transaction` to `out`, and its length to `out_written`, also
 *  when `out` is too small. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_signing_transaction_signing_message_encode(
    const BtSubtensorSigningTransaction *transaction,
    BtMutSlice out,
    size_t *out_written);

/** Verify a signature for the retained account, encode in place, and consume.
 *  Output may replace consumed mortal-header, preimage-envelope and call bytes.
 *  It must not overlap either retained workspace, the signature or result carrier. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_signing_transaction_signed_extrinsic_ed25519_in_place_encode(
    BtSubtensorSigningTransaction *transaction,
    const BtEd25519Signature *signature,
    BtMutSlice out,
    size_t *out_written);

/** As `bt_subtensor_signing_transaction_signed_extrinsic_ed25519_in_place_encode`, for an
 *  sr25519 signature. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_signing_transaction_signed_extrinsic_sr25519_in_place_encode(
    BtSubtensorSigningTransaction *transaction,
    const BtSr25519Signature *signature,
    BtMutSlice out,
    size_t *out_written);

/** As `bt_subtensor_signing_transaction_signed_extrinsic_ed25519_in_place_encode`, for a
 *  recoverable ECDSA signature. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_signing_transaction_signed_extrinsic_ecdsa_in_place_encode(
    BtSubtensorSigningTransaction *transaction,
    const BtEcdsaSignature *signature,
    BtMutSlice out,
    size_t *out_written);

/** Starts `out_cursor` at the first call preimage relation of `transaction`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_signing_transaction_call_preimage_cursor_init(
    const BtSubtensorSigningTransaction *transaction,
    BtSubtensorCallPreimageCursor *out_cursor);

/** Writes the next relation of `cursor` to `out_relation`, and whether there was one to
 *  `out_has_value`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_call_preimage_cursor_next(
    BtSubtensorCallPreimageCursor *cursor,
    BtSubtensorCallPreimageRelation *out_relation,
    BtBool *out_has_value);

/** Writes the containing call, the call hash and whether a preimage hashes to it of `relation`
 *  to `out_view`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_call_preimage_relation_view(
    const BtSubtensorCallPreimageRelation *relation,
    BtSubtensorCallPreimageView *out_view);

/** Open the authenticated RuntimeCall containing the `call_hash` field. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_call_preimage_relation_containing_call_value_cursor_init(
    const BtSubtensorCallPreimageRelation *relation,
    BtValueCursor *out_cursor);

/** Open a present preimage; absence returns INVALID_ARGUMENT without changing
 *  the output. Presence is reported by the relation view. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_call_preimage_relation_preimage_call_value_cursor_init(
    const BtSubtensorCallPreimageRelation *relation,
    BtValueCursor *out_cursor);

/** Starts `out_cursor` at the first segment of the path of `type_id` in the proof of the
 *  containing call of `relation`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_call_preimage_relation_containing_call_type_path_cursor_type_init(
    const BtSubtensorCallPreimageRelation *relation,
    uint32_t type_id,
    BtTypePathCursor *out_cursor);

/** Starts `out_cursor` at the first segment of the path of `type_id` in the proof of the
 *  preimage of `relation`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_call_preimage_relation_preimage_call_type_path_cursor_type_init(
    const BtSubtensorCallPreimageRelation *relation,
    uint32_t type_id,
    BtTypePathCursor *out_cursor);

/** Computes the 32-byte Hashed v1 key commitment of `*public_key` under `scheme` (`1 =
 *  sr25519`, `3 = Ed25519`). */
BT_NODISCARD BT_API BtStatus
bt_subtensor_hashed_v1_commitment(
    uint8_t scheme,
    const uint8_t public_key[32],
    BtSubtensorHashedCommitment *out_commitment);

/** Computes the 32-byte permanent account id of a Hashed v1 descriptor `(scheme,
 *  *initial_commitment)`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_hashed_v1_account_id(
    uint8_t scheme,
    const BtSubtensorHashedCommitment *initial_commitment,
    BtAccountId32 *out_account_id);

/** Derives the 32-byte Hashed v1 per-generation seed via RFC 5869 `HKDF-SHA-256`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_hashed_v1_derive_seed(
    const BtSubtensorMasterSeed *master,
    uint8_t scheme,
    uint64_t generation,
    BtSubtensorDerivedSeed *out_seed);

/** Signs `transaction` with a pre-derived Hashed v1 `sr25519` `*keypair`, writing the 106-byte
 *  `SignerAddress` to `output_signer_address` and the 64-byte signature to `output_signature`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_hashed_v1_sign_sr25519(
    const BtSr25519Keypair *keypair,
    const BtSubtensorHashedSigningAuthority *authority,
    const BtRuntimeTransaction *transaction,
    const BtSr25519SigningEntropy *entropy,
    BtSubtensorHashedSignerAddress *out_signer_address,
    BtSr25519Signature *out_signature);

/** Signs `transaction` with a pre-derived Hashed v1 `Ed25519` `*seed`, writing the 106-byte
 *  `SignerAddress` to `output_signer_address` and the 64-byte signature to `output_signature`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_hashed_v1_sign_ed25519(
    const BtEd25519Seed *seed,
    const BtSubtensorHashedSigningAuthority *authority,
    const BtRuntimeTransaction *transaction,
    BtSubtensorHashedSignerAddress *out_signer_address,
    BtEd25519Signature *out_signature);

/** Verifies a Hashed v1 `sr25519` `*signer_address` and `*signature` over `*transaction`
 *  against `*authority`, writing the verified successor commitment to
 *  `output_next_commitment`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_hashed_v1_verify_sr25519(
    const BtSubtensorHashedSignerAddress *signer_address,
    const BtSr25519Signature *signature,
    const BtRuntimeTransaction *transaction,
    const BtSubtensorHashedVerifyAuthority *authority,
    BtSubtensorHashedCommitment *out_next_commitment);

/** Verifies a Hashed v1 `Ed25519` `*signer_address` and `*signature` over `*transaction`
 *  against `*authority`, writing the verified successor commitment to
 *  `output_next_commitment`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_hashed_v1_verify_ed25519(
    const BtSubtensorHashedSignerAddress *signer_address,
    const BtEd25519Signature *signature,
    const BtRuntimeTransaction *transaction,
    const BtSubtensorHashedVerifyAuthority *authority,
    BtSubtensorHashedCommitment *out_next_commitment);

/** Encodes a 34-byte Hashed v1 `*descriptor` into its 60-byte ASCII `tao_` receiving address. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_receiving_address_encode_hashed(
    const BtSubtensorHashedDescriptor *descriptor,
    uint8_t out[BT_SUBTENSOR_HASHED_RECEIVING_ADDRESS_BYTES]);

/** Encodes a 66-byte rotating post-quantum `*descriptor` into its 103-byte ASCII `tao_`
 *  receiving address. Rejects fixed profiles (`5`, `7`, `9`). */
BT_NODISCARD BT_API BtStatus
bt_subtensor_receiving_address_encode_pq(
    const BtSubtensorPqDescriptor *descriptor,
    uint8_t out[BT_SUBTENSOR_PQ_RECEIVING_ADDRESS_BYTES]);

/** Decodes a 60-byte `tao_` Hashed v1 receiving address into its validated 34-byte descriptor. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_receiving_address_decode_hashed(
    BtSlice address,
    BtSubtensorHashedDescriptor *out_descriptor);

/** Decodes a 103-byte `tao_` or legacy 104-byte `bth2_` rotating post-quantum receiving
 *  address into its validated 66-byte descriptor. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_receiving_address_decode_pq(
    BtSlice address,
    BtSubtensorPqDescriptor *out_descriptor);

/** Compute the scratch byte count required to sign or verify a `BTHMSG01` message of `message_len` bytes. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_hashed_message_scratch_len(size_t message_len, size_t *out_len);

/** Return the scratch alignment in bytes required by `bt_subtensor_hashed_message_*`. */
BT_NODISCARD BT_API size_t
bt_subtensor_hashed_message_scratch_align(void);

/** Signs `message` into a 138-byte `BTHMSG01` envelope using Hashed v1 `sr25519` generation 0.
 *  Refuses `generation == 0`. Scratch requires
 *  `bt_subtensor_hashed_message_scratch_len(message_bytes.len, &len)` bytes aligned to
 *  `bt_subtensor_hashed_message_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_hashed_message_sign_sr25519(
    const BtSubtensorMasterSeed *master,
    uint64_t generation,
    BtSlice message_bytes,
    const BtSr25519SigningEntropy *entropy,
    BtScratch scratch,
    BtSubtensorHashedMessageEnvelope *out_envelope);

/** Signs `message` into a 138-byte `BTHMSG01` envelope using Hashed v1 `Ed25519` generation 0.
 *  Refuses `generation == 0`. Scratch requires
 *  `bt_subtensor_hashed_message_scratch_len(message_bytes.len, &len)` bytes aligned to
 *  `bt_subtensor_hashed_message_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_hashed_message_sign_ed25519(
    const BtSubtensorMasterSeed *master,
    uint64_t generation,
    BtSlice message_bytes,
    BtScratch scratch,
    BtSubtensorHashedMessageEnvelope *out_envelope);

/** Verifies a 138-byte `BTHMSG01` `sr25519` message `*envelope` against `*expected_account`
 *  and `message_bytes`. Scratch requires
 *  `bt_subtensor_hashed_message_scratch_len(message_bytes.len, &len)` bytes aligned to
 *  `bt_subtensor_hashed_message_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_hashed_message_verify_sr25519(
    const BtSubtensorHashedMessageEnvelope *envelope,
    const BtAccountId32 *expected_account,
    BtSlice message_bytes,
    BtScratch scratch);

/** Verifies a 138-byte `BTHMSG01` `Ed25519` message `*envelope` against `*expected_account`
 *  and `message_bytes`. Scratch requires
 *  `bt_subtensor_hashed_message_scratch_len(message_bytes.len, &len)` bytes aligned to
 *  `bt_subtensor_hashed_message_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_hashed_message_verify_ed25519(
    const BtSubtensorHashedMessageEnvelope *envelope,
    const BtAccountId32 *expected_account,
    BtSlice message_bytes,
    BtScratch scratch);

/** Computes the 64-byte ML-DSA-65 public-key commitment into `output_commitment`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_mldsa65_commitment(
    const BtMlDsa65PublicKey *public_key,
    BtSubtensorPqCommitment *out_commitment);

/** Computes the permanent 32-byte account identifier for an ML-DSA-65 descriptor `(profile,
 *  *initial_commitment)` (`profile` is `4` rotating or `5` fixed). */
BT_NODISCARD BT_API BtStatus
bt_subtensor_mldsa65_account_id(
    uint8_t profile,
    const BtSubtensorPqCommitment *initial_commitment,
    BtAccountId32 *out_account_id);

/** Derives the 32-byte ML-DSA-65 seed for `(profile, role, index)` via `HKDF-SHA-512`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_mldsa65_derive_seed(
    const BtSubtensorMasterSeed *master,
    uint8_t profile,
    uint8_t role,
    uint64_t index,
    BtSubtensorDerivedSeed *out_seed);

/** Derives the stateless fixed ML-DSA-65 (`profile = 5`) account from `*master` by scanning
 *  indices `0..256` for the first off-curve account identifier. Scratch requires
 *  `bt_crypto_mldsa65_keygen_scratch_len()` bytes aligned to
 *  `bt_crypto_mldsa65_keygen_scratch_align()`, and is wiped before returning. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_mldsa65_derive_fixed_account(
    const BtSubtensorMasterSeed *master,
    BtScratch scratch,
    BtMlDsa65PublicKey *out_public_key,
    BtMlDsa65SecretKey *out_secret_key,
    BtSubtensorPqDescriptor *out_descriptor,
    BtAccountId32 *out_account_id,
    uint64_t *out_transaction_index);

/** Signs an ML-DSA-65 authorization proof into `output_signer_address` (`5,367` bytes), using
 *  `scratch` (`bt_crypto_mldsa65_sign_scratch_len()`), which is wiped. Scratch requires
 *  `bt_crypto_mldsa65_sign_scratch_len()` bytes aligned to
 *  `bt_crypto_mldsa65_sign_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_mldsa65_sign(
    const BtMlDsa65SecretKey *secret_key,
    const BtMlDsa65PublicKey *public_key,
    const BtSubtensorPqSignRequest *request,
    const BtMlDsa65Randomness *randomness,
    BtScratch scratch,
    BtSubtensorMlDsa65SignerAddress *out_signer_address);

/** Verifies a 5,367-byte ML-DSA-65 `*signer_address` over `*transaction` using `scratch`
 *  (`bt_crypto_mldsa65_verify_scratch_len()`). Scratch requires
 *  `bt_crypto_mldsa65_verify_scratch_len()` bytes aligned to
 *  `bt_crypto_mldsa65_verify_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_mldsa65_verify(
    const BtSubtensorMlDsa65SignerAddress *signer_address,
    const BtRuntimeTransaction *transaction,
    const BtSubtensorPqAuthority *authority, /* NULL: stateless fixed profile 5. */
    BtScratch scratch);

/** Computes the 64-byte Falcon-512 commitment binding `profile` (`6` rotating or `7` fixed). */
BT_NODISCARD BT_API BtStatus
bt_subtensor_falcon512_commitment(
    uint8_t profile,
    const BtFalcon512PublicKey *public_key,
    BtSubtensorPqCommitment *out_commitment);

/** Computes the permanent 32-byte account identifier for a Falcon-512 descriptor (`profile` is
 *  `6` rotating or `7` fixed). */
BT_NODISCARD BT_API BtStatus
bt_subtensor_falcon512_account_id(
    uint8_t profile,
    const BtSubtensorPqCommitment *initial_commitment,
    BtAccountId32 *out_account_id);

/** Derives the 32-byte Falcon-512 seed for `(profile, role, index)` via `HKDF-SHA-512`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_falcon512_derive_seed(
    const BtSubtensorMasterSeed *master,
    uint8_t profile,
    uint8_t role,
    uint64_t index,
    BtSubtensorDerivedSeed *out_seed);

/** Derives the stateless fixed Falcon-512 (`profile = 7`) account from `*master` by scanning
 *  indices `0..256` for the first off-curve account identifier. Scratch requires
 *  `bt_crypto_falcon512_keygen_scratch_len()` bytes aligned to
 *  `bt_crypto_falcon512_keygen_scratch_align()`, and is wiped before returning. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_falcon512_derive_fixed_account(
    const BtSubtensorMasterSeed *master,
    BtScratch scratch,
    BtFalcon512PublicKey *out_public_key,
    BtFalcon512SecretKey *out_secret_key,
    BtSubtensorPqDescriptor *out_descriptor,
    BtAccountId32 *out_account_id,
    uint64_t *out_transaction_index);

/** Signs a Falcon-512 authorization proof into `output_signer_address` (`1,669` bytes), using
 *  `scratch` (`bt_crypto_falcon512_sign_scratch_len()`), which is wiped. Scratch requires
 *  `bt_crypto_falcon512_sign_scratch_len()` bytes aligned to
 *  `bt_crypto_falcon512_sign_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_falcon512_sign(
    const BtSubtensorDerivedSeed *seed,
    const BtFalcon512SecretKey *secret_key,
    const BtFalcon512PublicKey *public_key,
    const BtSubtensorPqSignRequest *request,
    const BtSubtensorFalconRandomness *randomness,
    BtScratch scratch,
    BtSubtensorFalcon512SignerAddress *out_signer_address);

/** Verifies a 1,669-byte Falcon-512 `*signer_address` over `*transaction` using `scratch`
 *  (`bt_crypto_falcon512_verify_scratch_len()`). Scratch requires
 *  `bt_crypto_falcon512_verify_scratch_len()` bytes aligned to
 *  `bt_crypto_falcon512_verify_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_falcon512_verify(
    const BtSubtensorFalcon512SignerAddress *signer_address,
    const BtRuntimeTransaction *transaction,
    const BtSubtensorPqAuthority *authority, /* NULL: stateless fixed profile 7. */
    BtScratch scratch);

/** Computes the 64-byte Falcon-1024 commitment binding `profile` (`8` rotating or `9` fixed). */
BT_NODISCARD BT_API BtStatus
bt_subtensor_falcon1024_commitment(
    uint8_t profile,
    const BtFalcon1024PublicKey *public_key,
    BtSubtensorPqCommitment *out_commitment);

/** Computes the permanent 32-byte account identifier for a Falcon-1024 descriptor (`profile`
 *  is `8` rotating or `9` fixed). */
BT_NODISCARD BT_API BtStatus
bt_subtensor_falcon1024_account_id(
    uint8_t profile,
    const BtSubtensorPqCommitment *initial_commitment,
    BtAccountId32 *out_account_id);

/** Derives the 32-byte Falcon-1024 seed for `(profile, role, index)` via `HKDF-SHA-512`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_falcon1024_derive_seed(
    const BtSubtensorMasterSeed *master,
    uint8_t profile,
    uint8_t role,
    uint64_t index,
    BtSubtensorDerivedSeed *out_seed);

/** Derives the stateless fixed Falcon-1024 (`profile = 9`) account from `*master` by scanning
 *  indices `0..256` for the first off-curve account identifier. Scratch requires
 *  `bt_crypto_falcon1024_keygen_scratch_len()` bytes aligned to
 *  `bt_crypto_falcon1024_keygen_scratch_align()`, and is wiped before returning. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_falcon1024_derive_fixed_account(
    const BtSubtensorMasterSeed *master,
    BtScratch scratch,
    BtFalcon1024PublicKey *out_public_key,
    BtFalcon1024SecretKey *out_secret_key,
    BtSubtensorPqDescriptor *out_descriptor,
    BtAccountId32 *out_account_id,
    uint64_t *out_transaction_index);

/** Signs a Falcon-1024 authorization proof into `output_signer_address` (`3,179` bytes), using
 *  `scratch` (`bt_crypto_falcon1024_sign_scratch_len()`), which is wiped. Scratch requires
 *  `bt_crypto_falcon1024_sign_scratch_len()` bytes aligned to
 *  `bt_crypto_falcon1024_sign_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_falcon1024_sign(
    const BtSubtensorDerivedSeed *seed,
    const BtFalcon1024SecretKey *secret_key,
    const BtFalcon1024PublicKey *public_key,
    const BtSubtensorPqSignRequest *request,
    const BtSubtensorFalconRandomness *randomness,
    BtScratch scratch,
    BtSubtensorFalcon1024SignerAddress *out_signer_address);

/** Verifies a 3,179-byte Falcon-1024 `*signer_address` over `*transaction` using `scratch`
 *  (`bt_crypto_falcon1024_verify_scratch_len()`). Scratch requires
 *  `bt_crypto_falcon1024_verify_scratch_len()` bytes aligned to
 *  `bt_crypto_falcon1024_verify_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_falcon1024_verify(
    const BtSubtensorFalcon1024SignerAddress *signer_address,
    const BtRuntimeTransaction *transaction,
    const BtSubtensorPqAuthority *authority, /* NULL: stateless fixed profile 9. */
    BtScratch scratch);

/** Encodes the 68-byte `HashedAccounts::EvmAliases` storage key for `*address` into
 *  `output_key`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_evm_alias_storage_key(
    const BtH160 *address,
    uint8_t out_key[BT_SUBTENSOR_EVM_ALIAS_STORAGE_KEY_BYTES]);

/** Verifies a storage proof of `HashedAccounts::EvmAliases(*address)` against `*state_root`
 *  and writes the resolved account binding into `output_binding`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_evm_alias_verify_binding(
    const BtH256 *state_root,
    const BtH160 *address,
    BtSliceSlice proof_nodes,
    BtSubtensorEvmAccountBinding *out_binding);

/** Computes the exact byte length of the `MultiAddress::Raw` signed extrinsic for
 *  `transaction` under authorization `profile` (`1`, `3`, or `4..=9`) into `output_len`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_signing_transaction_profile_extrinsic_len(
    const BtSubtensorSigningTransaction *transaction,
    uint8_t profile,
    size_t *out_len);

/** Signs the authenticated unshortened `(call, extension, implicit)` payload of `transaction`
 *  with ML-DSA-65 (`profile` is `4` rotating or `5` fixed) into `out_signer_address` (`5,367`
 *  bytes), without consuming `transaction`. Rejects handles held by Shield or already consumed.
 *  Scratch requires `bt_crypto_mldsa65_sign_scratch_len()` bytes aligned to
 *  `bt_crypto_mldsa65_sign_scratch_align()`, and is wiped whenever signing executes. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_signing_transaction_mldsa65_sign(
    const BtSubtensorSigningTransaction *transaction,
    uint8_t profile,
    const BtMlDsa65SecretKey *secret_key,
    const BtMlDsa65PublicKey *public_key,
    const BtSubtensorMlDsa65SigningInput *input,
    BtScratch scratch,
    BtSubtensorMlDsa65SignerAddress *out_signer_address);

/** Verifies a Hashed v1 `sr25519` `*signer_address` and `*signature` against `*authority`,
 *  writes the `MultiAddress::Raw` signed extrinsic in place into `out`, and consumes
 *  `transaction`. `out` may overlap consumed `call`, `extension`, `implicit`, `header`, and
 *  preimage inputs, but must not overlap either retained workspace, `signer_address`,
 *  `signature`, `authority`, `proof_nodes`, or `out_written`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_signing_transaction_signed_extrinsic_hashed_sr25519_in_place_encode(
    BtSubtensorSigningTransaction *transaction,
    const BtSubtensorHashedSignerAddress *signer_address,
    const BtSr25519Signature *signature,
    const BtSubtensorSigningHashedAuthority *authority,
    BtMutSlice out,
    size_t *out_written);

/** Verifies a Hashed v1 `Ed25519` `*signer_address` and `*signature` against `*authority`,
 *  writes the `MultiAddress::Raw` signed extrinsic in place into `out`, and consumes
 *  `transaction`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_signing_transaction_signed_extrinsic_hashed_ed25519_in_place_encode(
    BtSubtensorSigningTransaction *transaction,
    const BtSubtensorHashedSignerAddress *signer_address,
    const BtEd25519Signature *signature,
    const BtSubtensorSigningHashedAuthority *authority,
    BtMutSlice out,
    size_t *out_written);

/** Verifies an ML-DSA-65 proof and writes the `MultiAddress::Raw` signed extrinsic in place,
 *  consuming `transaction`. `out` may overlap consumed `call`, `extension`, `implicit`, `header`,
 *  and preimage inputs, but must not overlap either retained workspace, `scratch`,
 *  `signer_address`, `authority`, `proof_nodes`, or `out_written`. Scratch requires
 *  `bt_crypto_mldsa65_verify_scratch_len()` bytes aligned to
 *  `bt_crypto_mldsa65_verify_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_signing_transaction_signed_extrinsic_mldsa65_in_place_encode(
    BtSubtensorSigningTransaction *transaction,
    const BtSubtensorMlDsa65SignerAddress *signer_address,
    const BtSubtensorSigningPqAuthority *authority,
    BtScratch scratch,
    BtMutSlice out,
    size_t *out_written);

/** Verifies a Falcon-512 proof and writes the `MultiAddress::Raw` signed extrinsic in place,
 *  consuming `transaction`. Scratch requires `bt_crypto_falcon512_verify_scratch_len()` bytes
 *  aligned to `bt_crypto_falcon512_verify_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_signing_transaction_signed_extrinsic_falcon512_in_place_encode(
    BtSubtensorSigningTransaction *transaction,
    const BtSubtensorFalcon512SignerAddress *signer_address,
    const BtSubtensorSigningPqAuthority *authority,
    BtScratch scratch,
    BtMutSlice out,
    size_t *out_written);

/** Verifies a Falcon-1024 proof and writes the `MultiAddress::Raw` signed extrinsic in place,
 *  consuming `transaction`. Scratch requires `bt_crypto_falcon1024_verify_scratch_len()` bytes
 *  aligned to `bt_crypto_falcon1024_verify_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_signing_transaction_signed_extrinsic_falcon1024_in_place_encode(
    BtSubtensorSigningTransaction *transaction,
    const BtSubtensorFalcon1024SignerAddress *signer_address,
    const BtSubtensorSigningPqAuthority *authority,
    BtScratch scratch,
    BtMutSlice out,
    size_t *out_written);

/* Subtensor v607 `pallet-pq-keys` and `SubtensorSignature` (variants 3..=8). */

typedef uint8_t BtPqScheme;
#define BT_PQ_SCHEME_ML_DSA_65 0u
#define BT_PQ_SCHEME_SLH_DSA_SHAKE_128S 1u
#define BT_PQ_SCHEME_ML_DSA_44 2u

typedef uint8_t BtKeyAlg;
#define BT_KEY_ALG_P384_ROLLING 0u
#define BT_KEY_ALG_ML_DSA_65 1u
#define BT_KEY_ALG_SLH_DSA_SHAKE_128S 2u
#define BT_KEY_ALG_ML_DSA_44 3u

#define BT_SUBTENSOR_PQ_BIND_PAYLOAD_MAX_BYTES 100u
#define BT_SUBTENSOR_H160_BIND_PQ_PAYLOAD_BYTES 74u
#define BT_SUBTENSOR_H160_BIND_MESSAGE_BYTES 243u
#define BT_SUBTENSOR_H160_COMMITMENT_BIND_MAX_BYTES 264u
#define BT_SUBTENSOR_PQ_TRANSACTION_CONTEXT "bittensor/pq-keys/v1/transaction"
#define BT_SUBTENSOR_PQ_TRANSACTION_CONTEXT_BYTES 32u

typedef struct BtKeyCommitment {
  BtKeyAlg alg;
  BtH256 hash;
} BtKeyCommitment;

typedef struct BtSubtensorMigratedPayload {
  BtSlice call;
  BtSlice extension;
  BtSlice implicit;
  BtAccountId32 account;
} BtSubtensorMigratedPayload;

typedef struct BtSubtensorExtrinsicBody {
  BtSlice extension;
  BtSlice call;
  BtAccountId32 account;
} BtSubtensorExtrinsicBody;

/** Computes `pallet-pq-keys::key_commitment(alg, public_key)` into `*out_commitment`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_pq_keys_commitment(BtKeyAlg alg,
                                BtSlice public_key,
                                BtKeyCommitment *out_commitment);

/** Derives the 32-byte FIPS 204 ML-DSA-65 seed from a 32-byte Substrate `*mini_secret`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_pq_keys_derive_mldsa65_seed(const BtSr25519MiniSecret *mini_secret,
                                         BtMlDsa65Seed *out_seed);

/** Derives the 32-byte FIPS 204 ML-DSA-44 seed from a 32-byte Substrate `*mini_secret`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_pq_keys_derive_mldsa44_seed(const BtSr25519MiniSecret *mini_secret,
                                         BtMlDsa44Seed *out_seed);

/** Derives the 48-byte FIPS 205 SLH-DSA-SHAKE-128s seed from a 32-byte Substrate `*mini_secret`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_pq_keys_derive_slhdsa_seed(const BtSr25519MiniSecret *mini_secret,
                                        BtSlhDsaShake128sSeed *out_seed);

/** Derives the deterministic P-384 rolling private scalar at `index` from `seed`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_pq_keys_derive_p384_scalar(BtSlice seed,
                                        uint32_t index,
                                        BtP384PrivateKey *out_private_key);

/** Writes the native account PQ binding payload `(genesis, account, domain)` into `out`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_pq_keys_bind_payload_encode(BtPqScheme scheme,
                                         const BtH256 *genesis,
                                         const BtAccountId32 *account,
                                         BtMutSlice out,
                                         size_t *out_written);

/** Writes the 74-byte H160 PQ binding payload `SCALE((genesis, address, H160_BIND_DOMAIN))`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_pq_keys_h160_bind_pq_payload_encode(const BtH256 *genesis,
                                                 const BtH160 *address,
                                                 uint8_t out_payload[BT_SUBTENSOR_H160_BIND_PQ_PAYLOAD_BYTES]);

/** Writes the 243-byte EIP-191 `personal_sign` statement for H160 ML-DSA-65 binding. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_pq_keys_h160_bind_message_encode(const BtH256 *genesis,
                                              const BtH160 *address,
                                              BtSlice public_key,
                                              uint8_t out_message[BT_SUBTENSOR_H160_BIND_MESSAGE_BYTES]);

/** Writes the EIP-191 `personal_sign` statement for H160 commitment binding into `out`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_pq_keys_h160_commitment_bind_message_encode(const BtH256 *genesis,
                                                         const BtH160 *address,
                                                         const BtKeyCommitment *commitment,
                                                         BtMutSlice out,
                                                         size_t *out_written);

/** Writes the `v607` migrated transaction payload `(MIGRATED_TX_DOMAIN, account, call, extension, implicit)`.
 *  Sign the resulting bytes under pure-mode context `BT_SUBTENSOR_PQ_TRANSACTION_CONTEXT`
 *  (`BT_SUBTENSOR_PQ_TRANSACTION_CONTEXT_BYTES` bytes) for ML-DSA-65, ML-DSA-44, and SLH-DSA. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_pq_keys_migrated_payload_encode(const BtSubtensorMigratedPayload *payload,
                                             BtMutSlice out,
                                             size_t *out_written);

/** Computes the 48-byte SHA-384 prehash for `SubtensorSignature::P384Rolling`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_pq_keys_p384_rolling_prehash(const BtSubtensorMigratedPayload *payload,
                                          const BtH256 *next_hash,
                                          BtP384Prehash *out_prehash);

/** Computes the 48-byte SHA-384 prehash for `SubtensorSignature::P384RollingTransition`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_pq_keys_p384_transition_prehash(const BtSubtensorMigratedPayload *payload,
                                             BtKeyAlg next_alg,
                                             const BtH256 *next_hash,
                                             BtP384Prehash *out_prehash);

/** Encodes a signed v4 extrinsic carrying `MultiAddress::Id` and `SubtensorSignature::PqMlDsa65` (variant `3`). */
BT_NODISCARD BT_API BtStatus
bt_subtensor_pq_keys_extrinsic_mldsa65_encode(const BtSubtensorExtrinsicBody *body,
                                              const BtMlDsa65Signature *signature,
                                              BtMutSlice out,
                                              size_t *out_written);

/** Encodes a signed v4 extrinsic carrying `MultiAddress::Id` and `SubtensorSignature::P384Rolling` (variant `4`). */
BT_NODISCARD BT_API BtStatus
bt_subtensor_pq_keys_extrinsic_p384_rolling_encode(const BtSubtensorExtrinsicBody *body,
                                                   const BtP384PublicKey *public_key,
                                                   const BtP384Signature *signature,
                                                   const BtH256 *next_hash,
                                                   BtMutSlice out,
                                                   size_t *out_written);

/** Encodes a signed v4 extrinsic carrying `MultiAddress::Id` and `SubtensorSignature::PqMlDsa65Reveal` (variant `5`). */
BT_NODISCARD BT_API BtStatus
bt_subtensor_pq_keys_extrinsic_mldsa65_reveal_encode(const BtSubtensorExtrinsicBody *body,
                                                     const BtMlDsa65PublicKey *public_key,
                                                     const BtMlDsa65Signature *signature,
                                                     BtMutSlice out,
                                                     size_t *out_written);

/** Encodes a signed v4 extrinsic carrying `MultiAddress::Id` and `SubtensorSignature::PqSlhDsaShake128s` (variant `6`). */
BT_NODISCARD BT_API BtStatus
bt_subtensor_pq_keys_extrinsic_slhdsa_encode(const BtSubtensorExtrinsicBody *body,
                                             const BtSlhDsaShake128sSignature *signature,
                                             BtMutSlice out,
                                             size_t *out_written);

/** Encodes a signed v4 extrinsic carrying `MultiAddress::Id` and `SubtensorSignature::P384RollingTransition` (variant `7`). */
BT_NODISCARD BT_API BtStatus
bt_subtensor_pq_keys_extrinsic_p384_transition_encode(const BtSubtensorExtrinsicBody *body,
                                                      const BtP384PublicKey *public_key,
                                                      const BtP384Signature *signature,
                                                      const BtKeyCommitment *next_commitment,
                                                      BtMutSlice out,
                                                      size_t *out_written);

/** Encodes a signed v4 extrinsic carrying `MultiAddress::Id` and `SubtensorSignature::PqMlDsa44` (variant `8`). */
BT_NODISCARD BT_API BtStatus
bt_subtensor_pq_keys_extrinsic_mldsa44_encode(const BtSubtensorExtrinsicBody *body,
                                              const BtMlDsa44Signature *signature,
                                              BtMutSlice out,
                                              size_t *out_written);

#define BT_SUBTENSOR_GRANDPA_CONTEXT "bittensor/consensus/grandpa/v1"

#define BT_SUBTENSOR_GRANDPA_CONTEXT_BYTES 30u

/** Subtensor GRANDPA authority set (`legacy_format = BT_BOOL_FALSE` for canonical `PqAuthorityId`
 *  or `BT_BOOL_TRUE` for pre-PQ v498 raw 32-byte Ed25519 encoding). */
typedef struct BtSubtensorGrandpaAuthoritySet {
  BtSlice authorities_encoded;
  uint64_t set_id;
  BtBool legacy_format;
} BtSubtensorGrandpaAuthoritySet;

/** Verified outcome of a Subtensor post-quantum GRANDPA warp-sync proof. */
typedef struct BtSubtensorGrandpaVerifiedWarpProof {
  BtSubtensorGrandpaAuthoritySet next_set;
  BtSlice last_header_encoded;
  size_t fragment_count;
  BtBool is_finished;
  BtBool pq_activated;
} BtSubtensorGrandpaVerifiedWarpProof;

/** Returns the cryptographic scratch size in bytes for Subtensor PQ GRANDPA verification (`9,216`). */
BT_NODISCARD BT_API size_t
bt_subtensor_grandpa_scratch_len(void);

/** Returns the cryptographic scratch alignment in bytes for Subtensor PQ GRANDPA (`4`). */
BT_NODISCARD BT_API size_t
bt_subtensor_grandpa_scratch_align(void);

/** Writes the ancestry/voter workspace bytes needed for Subtensor GRANDPA verification. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_grandpa_workspace_len(size_t authority_count,
                                   size_t ancestry_count,
                                   size_t *out_len);

/** Returns the required alignment in bytes of the Subtensor GRANDPA workspace (`1`). */
BT_NODISCARD BT_API size_t
bt_subtensor_grandpa_workspace_align(void);

/** Verifies a Subtensor GRANDPA justification (canonical or pre-PQ v498 legacy wire format)
 *  against `*authority_set` using `crypto_scratch` and `workspace`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_grandpa_justification_verify(BtSlice justification,
                                          const BtSubtensorGrandpaAuthoritySet *authority_set,
                                          BtScratch crypto_scratch,
                                          BtScratch workspace,
                                          BtGrandpaVerifiedJustification *out_verified);

/** Verifies a Subtensor checkpoint-based `WarpSyncProof` (canonical or pre-PQ v498 legacy wire
 *  format) starting at `*initial_set` using `crypto_scratch` and `workspace`. Enforces PQ
 *  anti-downgrade laws and refuses unauthenticated `ForcedChange` digests. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_grandpa_warp_proof_verify(BtSlice warp_proof,
                                       const BtSubtensorGrandpaAuthoritySet *initial_set,
                                       BtScratch crypto_scratch,
                                       BtScratch workspace,
                                       BtSubtensorGrandpaVerifiedWarpProof *out_verified);

/** Writes the storage index of mechanism `mecid` of subnet `netuid` to `out_index`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_mechanism_storage_index_encode(
    const BtNetUid *netuid,
    uint8_t mecid,
    BtNetUidStorageIndex *out_index);

/** Writes the subnet and the mechanism that `index` stores to `out_netuid` and `out_mecid`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_mechanism_storage_index_decode(
    const BtNetUidStorageIndex *index,
    BtNetUid *out_netuid,
    uint8_t *out_mecid);

/** Writes the commit-reveal hash of the weight row of `uids` and `values` under `hotkey`,
 *  `index`, `salt` and `version_key` to `out_commit_hash`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_weights_commit_hash(
    const BtAccountId32 *hotkey,
    const BtNetUidStorageIndex *index,
    BtUidSlice uids,
    BtWeightSlice values,
    BtU16Slice salt,
    uint64_t version_key,
    uint8_t out_commit_hash[BT_CRYPTO_HASH256_BYTES]);

/** Returns the scratch size in bytes `bt_subtensor_weights_derive` requires. */
BT_NODISCARD BT_API size_t
bt_subtensor_weights_derive_scratch_len(void);

/** Return the scratch alignment in bytes required by `bt_subtensor_weights_derive`. */
BT_NODISCARD BT_API size_t
bt_subtensor_weights_derive_scratch_align(void);

/** Clip and quantize the complete row, preserving UID order and zero entries.
 *  `constraint` supplies effective limits after signer, root, and subnet rules.
 *  `scratch` requires `bt_subtensor_weights_derive_scratch_len()` bytes aligned to
 *  `bt_subtensor_weights_derive_scratch_align()`; a shorter buffer returns
 *  `BT_STATUS_INSUFFICIENT_SCRATCH`. */
BT_NODISCARD BT_API BtStatus
bt_subtensor_weights_derive(BtUidSlice uids,
                                       BtWeightSlice values,
                                       const BtWeightConstraint *constraint,
                                       BtScratch scratch,
                                       BtUidMutSlice out_uids,
                                       BtWeightMutSlice out_values,
                                       size_t *out_count);

/* ========================================================================= */
/* 8. MEV Shield (ML-KEM-768 & Shielded Transactions)                        */
/* ========================================================================= */
#define BT_SHIELD_ENCAPSULATION_KEY_BYTES 1184u

#define BT_SHIELD_DECAPSULATION_KEY_BYTES 2400u

#define BT_SHIELD_NONCE_BYTES 24u

#define BT_SHIELD_SEED_BYTES 32u

#define BT_SHIELD_MAX_CIPHERTEXT_BYTES 32768u

#define BT_SHIELD_MAX_CALL_BYTES 8192u

typedef uint32_t BtShieldAuthorizationMode;

#define BT_SHIELD_AUTHORIZATION_CLASSICAL_ED25519 0u

#define BT_SHIELD_AUTHORIZATION_CLASSICAL_SR25519 1u

#define BT_SHIELD_AUTHORIZATION_CLASSICAL_ECDSA 2u

#define BT_SHIELD_AUTHORIZATION_HASHED_SR25519 3u

#define BT_SHIELD_AUTHORIZATION_HASHED_ED25519 4u

#define BT_SHIELD_AUTHORIZATION_MLDSA65_ROTATING 5u

#define BT_SHIELD_AUTHORIZATION_MLDSA65_FIXED 6u

#define BT_SHIELD_AUTHORIZATION_FALCON512_ROTATING 7u

#define BT_SHIELD_AUTHORIZATION_FALCON512_FIXED 8u

#define BT_SHIELD_AUTHORIZATION_FALCON1024_ROTATING 9u

#define BT_SHIELD_AUTHORIZATION_FALCON1024_FIXED 10u

typedef struct BtShieldTransactionBoundsInput {
  size_t inner_extension_len;
  size_t inner_call_len;
  size_t outer_extension_len;
  BtShieldAuthorizationMode inner_mode;
  BtShieldAuthorizationMode outer_mode;
} BtShieldTransactionBoundsInput;

typedef struct BtShieldTransactionBounds {
  size_t inner_extrinsic;
  size_t outer_call;
  size_t final_extrinsic;
} BtShieldTransactionBounds;

typedef struct BtShieldTransactionAuthority {
  uint64_t generation;
  uint32_t nonce;
  BtShieldAuthorizationMode mode;
  BtAccountId32 account;
  uint8_t current_commitment[64];
  uint8_t next_commitment[64];
} BtShieldTransactionAuthority;

typedef struct BtShieldEncapsulationKey {
  uint8_t bytes[BT_SHIELD_ENCAPSULATION_KEY_BYTES];
} BtShieldEncapsulationKey;

/** Secret ML-KEM decapsulation key; securely erase it after use. */
typedef struct BtShieldDecapsulationKey {
  uint8_t bytes[BT_SHIELD_DECAPSULATION_KEY_BYTES];
} BtShieldDecapsulationKey;

/** ML-KEM key-generation seeds; `d` and `z` must be independent and unpredictable. */
typedef struct BtShieldKeygenSeed {
  uint8_t d[BT_SHIELD_SEED_BYTES];
  uint8_t z[BT_SHIELD_SEED_BYTES];
} BtShieldKeygenSeed;

/** Shield sealing inputs.
 *
 *  `m` is ML-KEM encapsulation randomness and must be unpredictable. `nonce`
 *  need only be unique for a given encapsulation key. */
typedef struct BtShieldEncryptSeed {
  uint8_t m[BT_SHIELD_SEED_BYTES];
  uint8_t nonce[BT_SHIELD_NONCE_BYTES];
} BtShieldEncryptSeed;

typedef struct BtShieldTransaction BtShieldTransaction;

typedef struct BtShieldEncryptedTransaction BtShieldEncryptedTransaction;

typedef struct BtShieldOuterTransactionInput {
  BtSlice extension;
  BtSlice implicit;
  BtSlice encoded_header;
  BtSliceSlice state_proof_nodes;
  BtAccountId32 account;
} BtShieldOuterTransactionInput;

typedef struct BtShieldTransactionMeasurement {
  /** Exact retained workspace extent; transient scratch is separate. */
  size_t workspace;
  /** Sufficient bound for every supported inner/outer signature scheme,
   *  including SCALE extrinsic framing and excluding transport framing.
   */
  size_t final_extrinsic_max;
} BtShieldTransactionMeasurement;

typedef struct BtShieldProofInput {
  BtSlice call;
  BtSlice extension;
  BtSlice implicit;
  BtSlice outer_extension;
  BtSlice outer_implicit;
  uint8_t decimals;
  BtSlice token_symbol;
} BtShieldProofInput;

/** Returns the Shield scratch size in bytes. */
BT_NODISCARD BT_API size_t bt_shield_scratch_len(void);

/** Returns the Shield scratch alignment in bytes. */
BT_NODISCARD BT_API size_t bt_shield_scratch_align(void);

/** Returns the maximum Shield carrier ciphertext size in bytes (`32,768`). */
BT_NODISCARD BT_API size_t
bt_shield_ciphertext_max_bytes(void);

/** Returns the maximum Shield encrypted call ciphertext size in bytes (`8,192`). */
BT_NODISCARD BT_API size_t bt_shield_call_max_bytes(void);

/** Computes exact Shield transaction wire bounds for selected inner and outer authorization
 *  modes. */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_bounds_for(
    const BtShieldTransactionBoundsInput *input,
    BtShieldTransactionBounds *out_bounds);

/** Validates outer-to-inner authority composition for a Shield transaction, writing whether
 *  both transactions share one permanent account to `output_same_account`. */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_validate_successor_authority(
    const BtShieldTransactionAuthority *outer,
    const BtShieldTransactionAuthority *inner,
    BtBool *out_same_account);

/** Validate an ML-KEM-768 encapsulation key against FIPS 203 modulus bounds. */
BT_NODISCARD BT_API BtStatus
bt_shield_encapsulation_key_validate(const BtShieldEncapsulationKey *encapsulation_key);

/** Validate an ML-KEM-768 decapsulation key against FIPS 203 consistency checks. */
BT_NODISCARD BT_API BtStatus
bt_shield_decapsulation_key_validate(const BtShieldDecapsulationKey *decapsulation_key);

/** Derive ML-KEM-768 encapsulation and decapsulation keys from a FIPS 203
 *  key-generation seed.
 *  Scratch requires `bt_shield_scratch_len()` bytes aligned to `bt_shield_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_shield_keygen(const BtShieldKeygenSeed *seed,
                              BtScratch scratch,
                              BtShieldEncapsulationKey *out_encapsulation_key,
                              BtShieldDecapsulationKey *out_decapsulation_key);

/** Writes to `out_required` the bytes of the ciphertext of a `plaintext_length`-byte message. */
BT_NODISCARD BT_API BtStatus
bt_shield_ciphertext_size(size_t plaintext_length, size_t *out_required);

/** Seals `plaintext` to `*encapsulation_key` under `*seed` into `out`, and writes its length
 *  to `out_written`, or the length it needs when `out` is too short. Scratch requires
 *  `bt_shield_scratch_len()` bytes aligned to `bt_shield_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_shield_encrypt(const BtShieldEncapsulationKey *encapsulation_key,
                               BtSlice plaintext,
                               const BtShieldEncryptSeed *seed,
                               BtScratch scratch,
                               BtMutSlice out,
                               size_t *out_written);

/** Unseals `encoded_ciphertext` with `*decapsulation_key` into `out`, and writes the message's
 *  length to `out_written`, or the length it needs when `out` is too short. Scratch requires
 *  `bt_shield_scratch_len()` bytes aligned to `bt_shield_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_shield_unshield(const BtShieldDecapsulationKey *decapsulation_key,
                                BtSlice encoded_ciphertext,
                                BtScratch scratch,
                                BtMutSlice out,
                                size_t *out_written);

/** Returns the Shield transaction workspace alignment in bytes. */
BT_NODISCARD BT_API size_t
bt_shield_transaction_workspace_align(void);

/** Bind the reviewed inner transaction to an authenticated Shield outer transaction.
 *
 *  Borrows the inner SigningTransaction, outer extension and implicit bytes,
 *  and outer header at their original addresses and contents. Retains
 *  `workspace` at its original address and extent (`bt_shield_transaction_workspace_align()`).
 *  Authenticates the `MevShield.submit_encrypted` call schema and verifies
 *  key and expiry storage proofs before signing or entropy use.
 *  On `BT_STATUS_INSUFFICIENT_WORKSPACE`, only `out_measurement` changes and
 *  `out_transaction` may be null. */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_init(BtSubtensorSigningTransaction *inner_signing_transaction,
                           const BtShieldOuterTransactionInput *outer,
                           BtMutSlice workspace,
                           BtShieldTransactionMeasurement *out_measurement,
                           BtShieldTransaction **out_transaction);

/** As `bt_shield_transaction_init`, sizing workspace buffers for explicit `inner_mode` and
 *  `outer_mode` (`BT_SHIELD_AUTHORIZATION_CLASSICAL_*` or `BT_SHIELD_AUTHORIZATION_MLDSA65_*`)
 *  and binding both modes into the handle. Rejects mismatched modes when inner and outer share an
 *  account, and verifies `MultiAddress::Raw` support before transferring ownership when either leg
 *  is ML-DSA-65. Pure sizing and state verification; links zero post-quantum cryptographic code. */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_init_for(BtSubtensorSigningTransaction *inner_signing_transaction,
                               const BtShieldOuterTransactionInput *outer,
                               uint32_t inner_mode,
                               uint32_t outer_mode,
                               BtMutSlice workspace,
                               BtShieldTransactionMeasurement *out_measurement,
                               BtShieldTransaction **out_transaction);

/** Writes the inner signer to `output_account`. */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_inner_account(
    const BtShieldTransaction *transaction,
    BtAccountId32 *out_account);

/** Writes the outer signer to `output_account`. */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_outer_account(
    const BtShieldTransaction *transaction,
    BtAccountId32 *out_account);

/** Writes the names of the outer call, `MevShield::submit_encrypted`, to `output_call`. */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_outer_call(
    const BtShieldTransaction *transaction,
    BtMetadataCall *out_call);

/** Writes the outer header the transaction borrows to `output_header`. */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_outer_encoded_header(
    const BtShieldTransaction *transaction,
    BtSlice *out_encoded_header);

/** Writes the outer header's BLAKE2b-256 to `output_hash`. */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_outer_block_hash(
    const BtShieldTransaction *transaction,
    BtH256 *out_block_hash);

/** Writes the outer header's parent hash to `output_hash`. */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_outer_parent_hash(
    const BtShieldTransaction *transaction,
    BtH256 *out_parent_hash);

/** Writes the outer header's state root to `output_hash`. */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_outer_state_root(
    const BtShieldTransaction *transaction,
    BtH256 *out_state_root);

/** Writes the outer header's extrinsics root to `output_hash`. */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_outer_extrinsics_root(
    const BtShieldTransaction *transaction,
    BtH256 *out_extrinsics_root);

/** Writes the outer header's block number to `output_value`. */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_outer_number(
    const BtShieldTransaction *transaction,
    uint64_t *out_number);

/** Writes the outer era's period to `output_value`. */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_outer_period(
    const BtShieldTransaction *transaction,
    uint64_t *out_period);

/** Writes the first block the outer transaction is no longer valid in to `output_value`. */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_outer_death_exclusive(
    const BtShieldTransaction *transaction,
    uint64_t *out_death_exclusive);

/** Borrow the authenticated ML-KEM-768 encapsulation key retained by the
 *  Shield transaction. The slice remains valid while the transaction remains
 *  reviewable and its workspace stays unchanged. */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_next_key(
    const BtShieldTransaction *transaction,
    BtSlice *out_key);

/** Writes the block the next key expires at to `output_value`. */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_next_key_expires_at(
    const BtShieldTransaction *transaction,
    uint64_t *out_block);

/** Writes the number of outer extensions to `output_count`. */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_outer_extension_count(
    const BtShieldTransaction *transaction,
    size_t *out_count);

/** Writes the outer extension at `index` to `output_extension`. */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_outer_extension(
    const BtShieldTransaction *transaction,
    size_t index,
    BtMetadataProofTransactionExtension *out_extension);

/** Starts a value cursor over the outer extension value at `extension_index`. */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_outer_extension_value_cursor_init(
    const BtShieldTransaction *transaction,
    size_t extension_index,
    BtValueCursor *out_cursor);

/** Starts a value cursor over the outer implicit value at `extension_index`. */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_outer_implicit_value_cursor_init(
    const BtShieldTransaction *transaction,
    size_t extension_index,
    BtValueCursor *out_cursor);

/** Starts a type path cursor over `type_id` of the outer proof. */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_outer_type_path_cursor_type_init(
    const BtShieldTransaction *transaction,
    uint32_t type_id,
    BtTypePathCursor *out_cursor);

/** Writes the inner transaction's classical signing message to `out`, and its length to
 *  `out_written`, or the length it needs when `out` is too short. Rejects handles whose bound
 *  inner mode is post-quantum (use `bt_shield_transaction_inner_mldsa65_sign` instead). */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_inner_signing_message_encode(
    const BtShieldTransaction *transaction,
    BtMutSlice out,
    size_t *out_written);

/** Successful encryption publishes the encrypted phase in the same workspace.
 *  It disables further encryption; existing review remains available until
 *  outer terminal success.
 *  Scratch requires `bt_shield_scratch_len()` bytes aligned to `bt_shield_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_ed25519_encrypt(
    BtShieldTransaction *transaction,
    const BtEd25519Signature *signature,
    const BtShieldEncryptSeed *seed,
    BtScratch scratch,
    BtShieldEncryptedTransaction **out_encrypted);

/** As `bt_shield_transaction_ed25519_encrypt`, for an sr25519 signature. Scratch requires
 *  `bt_shield_scratch_len()` bytes aligned to `bt_shield_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_sr25519_encrypt(
    BtShieldTransaction *transaction,
    const BtSr25519Signature *signature,
    const BtShieldEncryptSeed *seed,
    BtScratch scratch,
    BtShieldEncryptedTransaction **out_encrypted);

/** As `bt_shield_transaction_ed25519_encrypt`, for an ECDSA signature. Scratch requires
 *  `bt_shield_scratch_len()` bytes aligned to `bt_shield_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_ecdsa_encrypt(
    BtShieldTransaction *transaction,
    const BtEcdsaSignature *signature,
    const BtShieldEncryptSeed *seed,
    BtScratch scratch,
    BtShieldEncryptedTransaction **out_encrypted);

/** Signs the unshortened inner payload of `transaction` with ML-DSA-65 (`profile` is `4`
 *  rotating or `5` fixed) into `out_signer_address` (`5,367` bytes). Requires a handle
 *  initialized via `bt_shield_transaction_init_for` with the matching ML-DSA-65 inner mode.
 *  Scratch requires `bt_crypto_mldsa65_sign_scratch_len()` bytes aligned to
 *  `bt_crypto_mldsa65_sign_scratch_align()`, and is wiped whenever signing executes. */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_inner_mldsa65_sign(
    const BtShieldTransaction *transaction,
    uint8_t profile,
    const BtMlDsa65SecretKey *secret_key,
    const BtMlDsa65PublicKey *public_key,
    const BtSubtensorMlDsa65SigningInput *input,
    BtScratch scratch,
    BtSubtensorMlDsa65SignerAddress *out_signer_address);

/** Verifies an ML-DSA-65 inner `*signer_address` against `*authority`, writes the
 *  `MultiAddress::Raw` inner extrinsic into workspace, seals it to `MevShield::NextKey` under
 *  `*seed`, and publishes `out_encrypted`. Requires a handle initialized via
 *  `bt_shield_transaction_init_for` with the matching ML-DSA-65 inner mode.
 *  Scratch requires `bt_crypto_mldsa65_verify_scratch_len()` bytes aligned to
 *  `bt_crypto_mldsa65_verify_scratch_align()`, reused sequentially for verification and
 *  ML-KEM-768 sealing and wiped whenever cryptographic execution runs. */
BT_NODISCARD BT_API BtStatus
bt_shield_transaction_mldsa65_encrypt(
    BtShieldTransaction *transaction,
    const BtSubtensorMlDsa65SignerAddress *signer_address,
    const BtSubtensorSigningPqAuthority *authority,
    const BtShieldEncryptSeed *seed,
    BtScratch scratch,
    BtShieldEncryptedTransaction **out_encrypted);

/** Starts a value cursor over the outer call of an encrypted transaction. */
BT_NODISCARD BT_API BtStatus
bt_shield_encrypted_transaction_outer_call_value_cursor_init(
    const BtShieldEncryptedTransaction *transaction,
    BtValueCursor *out_cursor);

/** As `bt_shield_transaction_outer_type_path_cursor_type_init`, over an encrypted transaction. */
BT_NODISCARD BT_API BtStatus
bt_shield_encrypted_transaction_outer_call_type_path_cursor_type_init(
    const BtShieldEncryptedTransaction *transaction,
    uint32_t type_id,
    BtTypePathCursor *out_cursor);

/** Writes the outer transaction's classical signing message to `out`, and its length to
 *  `out_written`, or the length it needs when `out` is too short. Rejects handles whose bound
 *  outer mode is post-quantum (use `bt_shield_encrypted_transaction_outer_mldsa65_sign`). */
BT_NODISCARD BT_API BtStatus
bt_shield_encrypted_transaction_outer_signing_message_encode(
    const BtShieldEncryptedTransaction *transaction,
    BtMutSlice out,
    size_t *out_written);

/** Verify the outer signature and encode the final extrinsic, consuming the
 *  retained signing chain on success. Applies to all three signature schemes.
 *
 *  Output may replace consumed outer extension, implicit, header and proof
 *  bytes. It must not overlap retained workspaces, the signature or result
 *  carriers. Capacity and signature checks precede mutation; failure preserves
 *  output and ownership, except OUTPUT_TOO_SMALL reports the required size.
 *  Success invalidates dependent handles and copied cursors as CONSUMED while
 *  their backing lifetime remains valid. */
BT_NODISCARD BT_API BtStatus
bt_shield_encrypted_transaction_ed25519_in_place_encode(
    BtShieldEncryptedTransaction *transaction,
    const BtEd25519Signature *signature,
    BtMutSlice out,
    size_t *out_written);

/** As `bt_shield_encrypted_transaction_ed25519_in_place_encode`, for an sr25519 signature. */
BT_NODISCARD BT_API BtStatus
bt_shield_encrypted_transaction_sr25519_in_place_encode(
    BtShieldEncryptedTransaction *transaction,
    const BtSr25519Signature *signature,
    BtMutSlice out,
    size_t *out_written);

/** As `bt_shield_encrypted_transaction_ed25519_in_place_encode`, for an ECDSA signature. */
BT_NODISCARD BT_API BtStatus
bt_shield_encrypted_transaction_ecdsa_in_place_encode(
    BtShieldEncryptedTransaction *transaction,
    const BtEcdsaSignature *signature,
    BtMutSlice out,
    size_t *out_written);

/** Signs the unshortened outer `MevShield::submit_encrypted` payload of `transaction` with
 *  ML-DSA-65 (`profile` is `4` rotating or `5` fixed) into `out_signer_address` (`5,367` bytes).
 *  Requires a handle initialized via `bt_shield_transaction_init_for` with the matching ML-DSA-65
 *  outer mode. Scratch requires `bt_crypto_mldsa65_sign_scratch_len()` bytes aligned to
 *  `bt_crypto_mldsa65_sign_scratch_align()`, and is wiped whenever signing executes. */
BT_NODISCARD BT_API BtStatus
bt_shield_encrypted_transaction_outer_mldsa65_sign(
    const BtShieldEncryptedTransaction *transaction,
    uint8_t profile,
    const BtMlDsa65SecretKey *secret_key,
    const BtMlDsa65PublicKey *public_key,
    const BtSubtensorMlDsa65SigningInput *input,
    BtScratch scratch,
    BtSubtensorMlDsa65SignerAddress *out_signer_address);

/** Verifies an outer ML-DSA-65 `*signer_address` against `*authority` (using the outer mortal
 *  header's state root when `authority->kind == BT_SUBTENSOR_SIGNING_AUTHORITY_STORAGE_PROOF`),
 *  validates outer-to-inner successor continuity when both transactions share an account, writes
 *  the outer `MultiAddress::Raw` signed extrinsic in place into `out`, and consumes the retained
 *  Shield chain. `out` may overlap consumed outer `extension`, `implicit`, and `encoded_header`
 *  bytes, but must not overlap any retained workspace, `scratch`, `signer_address`, `authority`,
 *  `proof_nodes`, or `out_written`. Scratch requires `bt_crypto_mldsa65_verify_scratch_len()`
 *  bytes aligned to `bt_crypto_mldsa65_verify_scratch_align()`. */
BT_NODISCARD BT_API BtStatus
bt_shield_encrypted_transaction_mldsa65_in_place_encode(
    BtShieldEncryptedTransaction *transaction,
    const BtSubtensorMlDsa65SignerAddress *signer_address,
    const BtSubtensorSigningPqAuthority *authority,
    BtScratch scratch,
    BtMutSlice out,
    size_t *out_written);

/** Produce one RFC-0078 proof covering retained inner signing and Shield's
 *  outer call and extensions from Metadata V15 or V16.
 *  Scratch requires `bt_metadata_proof_encode_scratch_size()` bytes (alignment 1); on `BT_STATUS_INSUFFICIENT_SCRATCH`, `*out_scratch_required` reports the required byte count. */
BT_NODISCARD BT_API BtStatus
bt_shield_proof_encode(
    const BtMetadata *metadata,
    const BtShieldProofInput *input,
    BtScratch scratch,
    size_t *out_scratch_required,
    BtMutSlice out,
    size_t *out_written,
    uint8_t out_metadata_hash[BT_METADATA_HASH_BYTES]);

/* ========================================================================= */
/* 9. EVM Transactions & Associations                                        */
/* ========================================================================= */
#define BT_EVM_PUBLIC_KEY_BYTES 65u

/** Legacy transaction; convert every big-endian quantity for a `_le` member with
 *  `bt_evm_u256_from_big_endian`. */
typedef struct BtEvmLegacyTransaction {
  uint64_t chain_id;
  BtU256 nonce_le;
  BtU256 gas_price_le;
  BtU256 gas_limit_le;
  BtOptionalH160 to; /**< Absent means contract creation. */
  BtU256 value_le;
  BtSlice data;
} BtEvmLegacyTransaction;

/** EIP-2930 transaction; convert every big-endian quantity for a `_le` member with
 *  `bt_evm_u256_from_big_endian`. */
typedef struct BtEvmEip2930Transaction {
  uint64_t chain_id;
  BtU256 nonce_le;
  BtU256 gas_price_le;
  BtU256 gas_limit_le;
  BtOptionalH160 to; /**< Absent means contract creation. */
  BtU256 value_le;
  BtSlice data;
  BtSlice access_list_rlp; /**< `{NULL, 0}` is the empty access list. */
} BtEvmEip2930Transaction;

/** EIP-1559 transaction; convert every big-endian quantity for a `_le` member with
 *  `bt_evm_u256_from_big_endian`. */
typedef struct BtEvmEip1559Transaction {
  uint64_t chain_id;
  BtU256 nonce_le;
  BtU256 max_priority_fee_per_gas_le;
  BtU256 max_fee_per_gas_le;
  BtU256 gas_limit_le;
  BtOptionalH160 to; /**< Absent means contract creation. */
  BtU256 value_le;
  BtSlice data;
  BtSlice access_list_rlp; /**< `{NULL, 0}` is the empty access list. */
} BtEvmEip1559Transaction;

/** EIP-7702 transaction; convert every big-endian quantity for a `_le` member with
 *  `bt_evm_u256_from_big_endian`. */
typedef struct BtEvmEip7702Transaction {
  uint64_t chain_id;
  BtU256 nonce_le;
  BtU256 max_priority_fee_per_gas_le;
  BtU256 max_fee_per_gas_le;
  BtU256 gas_limit_le;
  BtOptionalH160 to; /**< Absent means contract creation. */
  BtU256 value_le;
  BtSlice data;
  BtSlice access_list_rlp; /**< `{NULL, 0}` is the empty access list. */
  /** Canonical RLP list of 1..255 authorizations under the pinned Frontier contract. */
  BtSlice authorization_list_rlp;
} BtEvmEip7702Transaction;

/** Convert an at-most-32-byte big-endian Ethereum quantity to the `_le` transaction carrier. */
BT_NODISCARD BT_API BtStatus
bt_evm_u256_from_big_endian(BtSlice value_be,
                                         BtU256 *out_value_le);

/** Encode canonical access-list RLP from H160s, H256s, and keys-per-address. */
BT_NODISCARD BT_API BtStatus
bt_evm_access_list_encode(BtH160Slice addresses,
                                       BtH256Slice storage_keys,
                                       BtSizeSlice storage_key_counts,
                                       BtMutSlice out,
                                       size_t *out_written);

/** Transaction signing with zero output capacity reports a conservative bound
 *  without reading or validating the private-key bytes. Its pointer must still
 *  be nonnull and satisfy range admission. With nonzero capacity, signing reports
 *  the exact encoded size and writes only if it fits; short output is unchanged.
 *  These sizing rules apply to all four transaction signing functions below. */
BT_NODISCARD BT_API BtStatus
bt_evm_legacy_transaction_sign(const BtEvmLegacyTransaction *transaction,
                                            const BtEcdsaPrivateKey *private_key,
                                            BtMutSlice out,
                                            size_t *out_written);

/** Sign and RLP-encode an EIP-2930 EVM transaction with a secp256k1 private key. */
BT_NODISCARD BT_API BtStatus
bt_evm_eip2930_transaction_sign(const BtEvmEip2930Transaction *transaction,
                                             const BtEcdsaPrivateKey *private_key,
                                             BtMutSlice out,
                                             size_t *out_written);

/** Sign and RLP-encode an EIP-1559 EVM transaction with a secp256k1 private key. */
BT_NODISCARD BT_API BtStatus
bt_evm_eip1559_transaction_sign(const BtEvmEip1559Transaction *transaction,
                                             const BtEcdsaPrivateKey *private_key,
                                             BtMutSlice out,
                                             size_t *out_written);

/** Sign and RLP-encode an EIP-7702 EVM transaction with a secp256k1 private key. */
BT_NODISCARD BT_API BtStatus
bt_evm_eip7702_transaction_sign(const BtEvmEip7702Transaction *transaction,
                                             const BtEcdsaPrivateKey *private_key,
                                             BtMutSlice out,
                                             size_t *out_written);

/** Compute the Keccak-256 signing hash of an legacy EVM transaction. */
BT_NODISCARD BT_API BtStatus
bt_evm_legacy_transaction_signing_hash(
    const BtEvmLegacyTransaction *transaction,
    BtH256 *out_hash);

/** Compute the Keccak-256 signing hash of an EIP-2930 EVM transaction. */
BT_NODISCARD BT_API BtStatus
bt_evm_eip2930_transaction_signing_hash(
    const BtEvmEip2930Transaction *transaction,
    BtH256 *out_hash);

/** Compute the Keccak-256 signing hash of an EIP-1559 EVM transaction. */
BT_NODISCARD BT_API BtStatus
bt_evm_eip1559_transaction_signing_hash(
    const BtEvmEip1559Transaction *transaction,
    BtH256 *out_hash);

/** Compute the Keccak-256 signing hash of an EIP-7702 EVM transaction. */
BT_NODISCARD BT_API BtStatus
bt_evm_eip7702_transaction_signing_hash(
    const BtEvmEip7702Transaction *transaction,
    BtH256 *out_hash);

/** Attach a recoverable signature to an EVM transaction. */
BT_NODISCARD BT_API BtStatus
bt_evm_legacy_transaction_signed_encode(
    const BtEvmLegacyTransaction *transaction,
    const BtEcdsaSignature *signature,
    BtMutSlice out,
    size_t *out_written);

/** RLP-encode an EIP-2930 EVM transaction with an existing ECDSA signature. */
BT_NODISCARD BT_API BtStatus
bt_evm_eip2930_transaction_signed_encode(
    const BtEvmEip2930Transaction *transaction,
    const BtEcdsaSignature *signature,
    BtMutSlice out,
    size_t *out_written);

/** RLP-encode an EIP-1559 EVM transaction with an existing ECDSA signature. */
BT_NODISCARD BT_API BtStatus
bt_evm_eip1559_transaction_signed_encode(
    const BtEvmEip1559Transaction *transaction,
    const BtEcdsaSignature *signature,
    BtMutSlice out,
    size_t *out_written);

/** RLP-encode an EIP-7702 EVM transaction with an existing ECDSA signature. */
BT_NODISCARD BT_API BtStatus
bt_evm_eip7702_transaction_signed_encode(
    const BtEvmEip7702Transaction *transaction,
    const BtEcdsaSignature *signature,
    BtMutSlice out,
    size_t *out_written);

/** Recover from canonical EIP-155 legacy or typed 0x01/0x02/0x04 transactions.
 * Requires low-S signatures, legacy v >= 37, and derived chain IDs fitting uint64_t. */
BT_NODISCARD BT_API BtStatus
bt_evm_transaction_sender_recover(BtSlice signed_transaction,
                                               BtH160 *out_sender);

/** Writes to `out_address` the address of the uncompressed secp256k1 public key. */
BT_NODISCARD BT_API BtStatus
bt_evm_h160_from_public_key(
    const uint8_t
        uncompressed_public_key[BT_EVM_PUBLIC_KEY_BYTES],
    BtH160 *out_address);

/** Writes to `out_address` the address of the private key. */
BT_NODISCARD BT_API BtStatus
bt_evm_h160_from_private_key(const BtEcdsaPrivateKey *private_key,
                                          BtH160 *out_address);

/** Writes to `out_account_id` the Frontier account of the EVM address `*h160`. */
BT_NODISCARD BT_API BtStatus
bt_evm_account_id_from_h160(const BtH160 *h160,
                                         BtAccountId32 *out_account_id);

/** Writes to `out_hash` the EIP-191 hash the association of `*hotkey` at `block_number` signs. */
BT_NODISCARD BT_API BtStatus
bt_evm_association_message_hash(const BtAccountId32 *hotkey,
                                             uint64_t block_number,
                                             BtH256 *out_hash);

/** Writes to `out_signature` the association of `*hotkey` at `block_number` signed with
 *  `*private_key`, with v of 27 to 30. */
BT_NODISCARD BT_API BtStatus
bt_evm_association_sign(const BtAccountId32 *hotkey,
                                     uint64_t block_number,
                                     const BtEcdsaPrivateKey *private_key,
                                     BtEcdsaSignature *out_signature);

/** Writes to `out_evm_key` the address whose association of `*hotkey` at `block_number` is
 *  `*signature`. */
BT_NODISCARD BT_API BtStatus
bt_evm_association_recover(const BtAccountId32 *hotkey,
                                        uint64_t block_number,
                                        const BtEcdsaSignature *signature,
                                        BtH160 *out_evm_key);

/* ========================================================================= */
/* 10. JSON-RPC & btauth/1                                                   */
/* ========================================================================= */
/** Binary fields for one `eth_call` or `eth_estimateGas` request. */
typedef struct BtRpcEvmCall {
  BtOptionalH160 from;
  BtOptionalH160 to;
  BtU256 value_le;
  BtSlice data;
  BtBool value_present;
} BtRpcEvmCall;

typedef uint8_t BtRpcBlockNumberOrHashKind;

#define BT_RPC_BLOCK_NUMBER_OR_HASH_NUMBER 0u

#define BT_RPC_BLOCK_NUMBER_OR_HASH_HASH 1u

#define BT_RPC_BLOCK_NUMBER_OR_HASH_LATEST 2u

#define BT_RPC_BLOCK_NUMBER_OR_HASH_EARLIEST 3u

#define BT_RPC_BLOCK_NUMBER_OR_HASH_PENDING 4u

#define BT_RPC_BLOCK_NUMBER_OR_HASH_SAFE 5u

#define BT_RPC_BLOCK_NUMBER_OR_HASH_FINALIZED 6u

/** One caller-selected Frontier block number, hash, or named state. */
typedef struct BtRpcBlockNumberOrHash {
  BtRpcBlockNumberOrHashKind kind;
  union {
    uint64_t number;
    struct {
      BtH256 hash;
      BtBool require_canonical;
    } hash;
  } value;
} BtRpcBlockNumberOrHash;

/** Borrowed JSON source ranges from one subscription notification.
 *
 *  All fields point into the `notification` input and remain valid while that
 *  input remains unchanged. */
typedef struct BtRpcNotification {
  BtSlice method_json;
  BtSlice subscription;
  BtSlice result_json;
} BtRpcNotification;

/** JSON-RPC error code and message borrowed from the response JSON. */
typedef struct BtRpcError {
  int64_t code;
  BtSlice message;
} BtRpcError;

typedef struct BtRpcOptionalStorageValueExtent {
  size_t byte_count;
  BtBool present;
} BtRpcOptionalStorageValueExtent;

/** Borrowed `system_properties` result.
 *
 *  `token_symbol_escaped` points into the JSON input and remains escaped; it is
 *  not a decoded string value. Keep the JSON unchanged while using the slice.
 *  `ss58_format_present` is false when the node omits `ss58Format`; Metal does
 *  not supply a default. */
typedef struct BtRpcSystemProperties {
  BtSlice token_symbol_escaped;
  uint32_t token_decimals;
  uint16_t ss58_format;
  BtBool ss58_format_present;
} BtRpcSystemProperties;

typedef struct BtRpcBtauthRequest {
  BtSlice method;
  BtSlice target;
  BtSlice body;
  uint64_t nonce_ns;
  BtSlice sender;
  const BtSlice *receiver; /**< NULL: receiver absent. */
} BtRpcBtauthRequest;

typedef uint32_t BtRpcBtauthScheme;

#define BT_RPC_BTAUTH_SCHEME_ED25519 0u

#define BT_RPC_BTAUTH_SCHEME_SR25519 1u

#define BT_RPC_BTAUTH_SCHEME_HASHED_SR25519 2u

#define BT_RPC_BTAUTH_SCHEME_HASHED_ED25519 3u

typedef uint32_t BtRpcBtauthReceiverPolicy;

#define BT_RPC_BTAUTH_RECEIVER_REQUIRED 0u

#define BT_RPC_BTAUTH_RECEIVER_OPTIONAL 1u

/** Input components for encoding a `BTHMSG01` btauth/1 envelope. */
typedef struct BtRpcBtauthHashedEnvelopeInput {
  uint64_t generation;
  BtSubtensorHashedCommitment initial_commitment;
  uint8_t public_key[32];
  uint8_t signature[64];
  BtRpcBtauthScheme scheme;
} BtRpcBtauthHashedEnvelopeInput;

/** Decoded btauth/1 HTTP headers; `sender` and `receiver` borrow the input header buffer. */
typedef struct BtRpcBtauthDecodedHeaders {
  uint64_t nonce_ns;
  BtSlice sender;
  BtSlice receiver;
  BtSlice signature;
  BtRpcBtauthScheme scheme;
  BtBool has_receiver;
} BtRpcBtauthDecodedHeaders;

typedef struct BtRpcBtauthVerifyRequest {
  BtSlice method;
  BtSlice target;
  BtSlice body;
  BtSlice server_hotkey;
  BtRpcBtauthScheme expected_scheme;
  BtRpcBtauthReceiverPolicy receiver_policy;
} BtRpcBtauthVerifyRequest;

/** Decoded Substrate header and its packed digest requirement. */
typedef struct BtRpcHeader {
  BtH256 parent_hash;
  uint64_t number;
  BtH256 state_root;
  BtH256 extrinsics_root;
  BtByteSequenceExtent digest;
} BtRpcHeader;

/** Decoded Substrate block and its packed extrinsic requirement. */
typedef struct BtRpcBlock {
  BtRpcHeader header;
  BtByteSequenceExtent extrinsics;
} BtRpcBlock;

typedef struct BtRpcOptionalHeader {
  BtRpcHeader value;
  BtBool present;
} BtRpcOptionalHeader;

typedef struct BtRpcOptionalBlock {
  BtRpcBlock value;
  BtBool present;
} BtRpcOptionalBlock;

typedef uint8_t BtRpcDispatchClass;

#define BT_RPC_DISPATCH_CLASS_NORMAL 0u

#define BT_RPC_DISPATCH_CLASS_OPERATIONAL 1u

#define BT_RPC_DISPATCH_CLASS_MANDATORY 2u

typedef struct BtRpcRuntimeDispatch {
  uint64_t ref_time;
  uint64_t proof_size;
  BtRpcDispatchClass class_;
  BtU128 partial_fee;
} BtRpcRuntimeDispatch;

/** Borrowed runtime-version result.
 *
 *  The escaped name slices and `apis_json` point into the JSON input. Keep that
 *  input unchanged while using them; escaped names are source representations,
 *  not decoded string values. */
typedef struct BtRpcRuntimeVersion {
  BtSlice spec_name_escaped;
  BtSlice impl_name_escaped;
  BtSlice apis_json;
  size_t api_count;
  uint32_t authoring_version;
  uint32_t spec_version;
  uint32_t impl_version;
  uint32_t transaction_version;
  uint8_t system_version;
} BtRpcRuntimeVersion;

/** One decoded storage change and its packed-byte requirements. */
typedef struct BtRpcStorageChange {
  size_t block_index;
  size_t key_size;
  size_t value_size;
  BtBool value_present;
} BtRpcStorageChange;

typedef struct BtRpcStorageChangeMutSlice {
  BtRpcStorageChange *ptr;
  size_t len;
} BtRpcStorageChangeMutSlice;

/** Aggregate requirements for a decoded storage-change response. */
typedef struct BtRpcStorageChangeExtent {
  size_t block_count;
  size_t change_count;
  size_t byte_count;
} BtRpcStorageChangeExtent;

/** Decoded read-proof header and packed proof-node requirement. */
typedef struct BtRpcReadProof {
  BtH256 at;
  BtByteSequenceExtent proof;
} BtRpcReadProof;

typedef uint8_t BtRpcResponseKind;

#define BT_RPC_RESPONSE_RESULT 0u

#define BT_RPC_RESPONSE_ERROR 1u

/** Borrowed result or error JSON from one validated JSON-RPC response. */
typedef struct BtRpcResponse {
  BtSlice json;
  BtRpcResponseKind kind;
  int64_t error_code;
} BtRpcResponse;

/** Encode the canonical eight-line btauth/1 signing payload. */
BT_NODISCARD BT_API BtStatus
bt_rpc_btauth_payload_ed25519_encode(const BtRpcBtauthRequest *request,
                                                  BtMutSlice out,
                                                  size_t *out_written);

/** Writes the btauth/1 payload an sr25519 signer signs to the start of `out` and its length to
 *  `out_written`; on a short `out` only `out_written` changes, to the length. */
BT_NODISCARD BT_API BtStatus
bt_rpc_btauth_payload_sr25519_encode(const BtRpcBtauthRequest *request,
                                                  BtMutSlice out,
                                                  size_t *out_written);

/** Encode the HTTP header set for one signed btauth/1 request. */
BT_NODISCARD BT_API BtStatus
bt_rpc_btauth_headers_ed25519_encode(uint64_t nonce_ns,
                                                  BtSlice sender,
                                                  const BtSlice *receiver, /* NULL: receiver absent. */
                                                  const BtEd25519Signature *signature,
                                                  BtMutSlice out,
                                                  size_t *out_written);

/** Writes the btauth/1 headers of an sr25519 `signature` to the start of `output` and their
 *  length to `output_written`; on a short `output` only `output_written` changes, to the
 *  length. */
BT_NODISCARD BT_API BtStatus
bt_rpc_btauth_headers_sr25519_encode(uint64_t nonce_ns,
                                                  BtSlice sender,
                                                  const BtSlice *receiver, /* NULL: receiver absent. */
                                                  const BtSr25519Signature *signature,
                                                  BtMutSlice out,
                                                  size_t *out_written);

/** Writes the btauth/1 payload for a Hashed v1 `sr25519` (`"hashed"`) signer to `output` and
 *  its length to `output_written`; on a short `output`, only `output_written` changes. */
BT_NODISCARD BT_API BtStatus
bt_rpc_btauth_payload_hashed_encode(const BtRpcBtauthRequest *request,
                                                 BtMutSlice out,
                                                 size_t *out_written);

/** Writes the btauth/1 payload for a Hashed v1 `ed25519` (`"hashed-ed25519"`) signer to
 *  `output` and its length to `output_written`; on a short `output`, only `output_written`
 *  changes. */
BT_NODISCARD BT_API BtStatus
bt_rpc_btauth_payload_hashed_ed25519_encode(
    const BtRpcBtauthRequest *request,
    BtMutSlice out,
    size_t *out_written);

/** Writes the btauth/1 headers carrying a 138-byte `"hashed"` `BTHMSG01` `*envelope` to
 *  `output` and their length to `output_written`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_btauth_headers_hashed_encode(
    uint64_t nonce_ns,
    BtSlice sender,
    const BtSlice *receiver, /* NULL: receiver absent. */
    const BtSubtensorHashedMessageEnvelope *envelope,
    BtMutSlice out,
    size_t *out_written);

/** Writes the btauth/1 headers carrying a 138-byte `"hashed-ed25519"` `BTHMSG01` `*envelope`
 *  to `output` and their length to `output_written`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_btauth_headers_hashed_ed25519_encode(
    uint64_t nonce_ns,
    BtSlice sender,
    const BtSlice *receiver, /* NULL: receiver absent. */
    const BtSubtensorHashedMessageEnvelope *envelope,
    BtMutSlice out,
    size_t *out_written);

/** Encodes a 138-byte `BTHMSG01` hashed v1 signature envelope into `output_envelope` and
 *  writes the bound permanent 32-byte account identifier to `output_account_id`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_btauth_hashed_envelope_encode(
    const BtRpcBtauthHashedEnvelopeInput *input,
    BtSubtensorHashedMessageEnvelope *out_envelope,
    BtAccountId32 *out_account_id);

/** Decodes a `btauth/1` HTTP header block into `output_headers`, writing decoded signature
 *  bytes (`64` for classical, `138` for hashed) into `signature_output`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_btauth_headers_decode(BtSlice headers,
                                          BtMutSlice signature_out,
                                          BtRpcBtauthDecodedHeaders *out_headers);

/** Verify a decoded btauth/1 request against its signature and receiver policy.
 *  Rebuilds the canonical btauth/1 signing payload in `scratch` (alignment 1) and wipes it
 *  before returning: classical schemes require the canonical payload byte length, and hashed
 *  schemes require `bt_subtensor_hashed_message_scratch_len(payload_len)` bytes. Call with a
 *  zero-length scratch buffer to probe the exact requirement in `*out_scratch_required` (which is
 *  written only on `BT_STATUS_OK` or `BT_STATUS_INSUFFICIENT_SCRATCH`). */
BT_NODISCARD BT_API BtStatus
bt_rpc_btauth_request_verify(const BtRpcBtauthVerifyRequest *request,
                             const BtRpcBtauthDecodedHeaders *headers,
                             BtScratch scratch,
                             size_t *out_scratch_required);

/** `eth_getTransactionCount` of `address` at `block`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_eth_get_transaction_count_request_encode(
    const BtH160 *address,
    const BtRpcBlockNumberOrHash *block,
    uint64_t id,
    BtMutSlice out,
    size_t *out_written);

/** Decodes the `eth_getTransactionCount` result `json` into `out_quantity_le`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_eth_get_transaction_count_result_decode(BtSlice json,
                                                            BtU256 *out_quantity_le);

/** `eth_gasPrice`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_eth_gas_price_request_encode(uint64_t id,
                                                 BtMutSlice out,
                                                 size_t *out_written);

/** Decodes the `eth_gasPrice` result `json` into `out_quantity_le`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_eth_gas_price_result_decode(BtSlice json,
                                                BtU256 *out_quantity_le);

/** `eth_estimateGas` of `call` at `block`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_eth_estimate_gas_request_encode(const BtRpcEvmCall *call,
                                                    const BtRpcBlockNumberOrHash *block,
                                                    uint64_t id,
                                                    BtMutSlice out,
                                                    size_t *out_written);

/** Decodes the `eth_estimateGas` result `json` into `out_quantity_le`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_eth_estimate_gas_result_decode(BtSlice json,
                                                   BtU256 *out_quantity_le);

/** `eth_call` of `call` at `block`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_eth_call_request_encode(const BtRpcEvmCall *call,
                                            const BtRpcBlockNumberOrHash *block,
                                            uint64_t id,
                                            BtMutSlice out,
                                            size_t *out_written);

/** Decodes the hex `eth_call` result `json` to the start of `out` and writes its length to
 *  `out_written`; on a short `out` only `out_written` changes, to the length. */
BT_NODISCARD BT_API BtStatus
bt_rpc_eth_call_result_decode(BtSlice json,
                                           BtMutSlice out,
                                           size_t *out_written);

/** `eth_sendRawTransaction` of `signed_transaction`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_eth_send_raw_transaction_request_encode(BtSlice signed_transaction,
                                                            uint64_t id,
                                                            BtMutSlice out,
                                                            size_t *out_written);

/** Decodes the transaction hash `eth_sendRawTransaction` returns into `out_hash`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_eth_send_raw_transaction_result_decode(BtSlice json,
                                                           BtH256 *out_hash);

/** `author_submitAndWatchExtrinsic` of `signed_extrinsic`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_author_submit_and_watch_extrinsic_request_encode(
    BtSlice signed_extrinsic,
    uint64_t id,
    BtMutSlice out,
    size_t *out_written);

/** `author_unwatchExtrinsic` of the subscription id `subscription`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_author_unwatch_extrinsic_request_encode(BtSlice subscription,
                                                            uint64_t id,
                                                            BtMutSlice out,
                                                            size_t *out_written);

/** `chain_subscribeFinalizedHeads`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_chain_subscribe_finalized_heads_request_encode(uint64_t id,
                                                                   BtMutSlice out,
                                                                   size_t *out_written);

/** `chain_unsubscribeFinalizedHeads` of the subscription id `subscription`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_chain_unsubscribe_finalized_heads_request_encode(
    BtSlice subscription,
    uint64_t id,
    BtMutSlice out,
    size_t *out_written);

/** `system_properties`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_system_properties_request_encode(uint64_t id,
                                                     BtMutSlice out,
                                                     size_t *out_written);

/** Decodes the `system_properties` result `json` into `out_properties`, which lends the token
 *  symbol. */
BT_NODISCARD BT_API BtStatus
bt_rpc_system_properties_result_decode(
    BtSlice json,
    BtRpcSystemProperties *out_properties);

/** Writes the lowercase hex digits of `value`, without a prefix, to the start of `out` and
 *  their count to `out_written`; on a short `out` only `out_written` changes, to the count. */
BT_NODISCARD BT_API BtStatus
bt_rpc_hex_encode(BtSlice value,
                               BtMutSlice out,
                               size_t *out_written);

/** Decode all hexadecimal text with an optional `0x` prefix.
 *
 *  RPC_RESULT_MALFORMED reports malformed text and preserves outputs. */
BT_NODISCARD BT_API BtStatus
bt_rpc_hex_decode(BtSlice text,
                               BtMutSlice out,
                               size_t *out_written);

/** Build one deterministic `state_call` JSON-RPC request. */
BT_NODISCARD BT_API BtStatus
bt_rpc_state_call_request_encode(const BtMetadataRuntimeApiMethod *method,
                                              BtSlice encoded_params,
                                              const BtH256 *at, /* NULL: no explicit block hash. */
                                              uint64_t id,
                                              BtMutSlice out,
                                              size_t *out_written);

/** `state_getStorage` of `key` at the block `at`, or at the best block when `at` is null. */
BT_NODISCARD BT_API BtStatus
bt_rpc_state_get_storage_request_encode(BtSlice key,
                                                     const BtH256 *at, /* NULL: no explicit block hash. */
                                                     uint64_t id,
                                                     BtMutSlice out,
                                                     size_t *out_written);

/** `state_getRuntimeVersion` at the block `at`, or at the best block when `at` is null. */
BT_NODISCARD BT_API BtStatus
bt_rpc_state_get_runtime_version_request_encode(const BtH256 *at, /* NULL: no explicit block hash. */
                                                             uint64_t id,
                                                             BtMutSlice out,
                                                             size_t *out_written);

/** `author_submitExtrinsic` of `signed_extrinsic`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_author_submit_extrinsic_request_encode(BtSlice signed_extrinsic,
                                                           uint64_t id,
                                                           BtMutSlice out,
                                                           size_t *out_written);

/** `system_accountNextIndex` of the SS58 `address`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_system_account_next_index_request_encode(BtSlice address,
                                                             uint64_t id,
                                                             BtMutSlice out,
                                                             size_t *out_written);

/** @param block_number Optional block number; NULL means the latest block. */
BT_NODISCARD BT_API BtStatus
bt_rpc_chain_get_block_hash_request_encode(const uint64_t *block_number,
                                                        uint64_t id,
                                                        BtMutSlice out,
                                                        size_t *out_written);

/** `chain_getFinalizedHead`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_chain_get_finalized_head_request_encode(uint64_t id,
                                                            BtMutSlice out,
                                                            size_t *out_written);

/** `chain_getHeader` of the block `at`, or of the best block when `at` is null. */
BT_NODISCARD BT_API BtStatus
bt_rpc_chain_get_header_request_encode(const BtH256 *at, /* NULL: no explicit block hash. */
                                                    uint64_t id,
                                                    BtMutSlice out,
                                                    size_t *out_written);

/** `chain_getBlock` of the block `at`, or of the best block when `at` is null. */
BT_NODISCARD BT_API BtStatus
bt_rpc_chain_get_block_request_encode(const BtH256 *at, /* NULL: no explicit block hash. */
                                                   uint64_t id,
                                                   BtMutSlice out,
                                                   size_t *out_written);

/** @param start_key NULL means no start key. */
BT_NODISCARD BT_API BtStatus
bt_rpc_state_get_keys_paged_request_encode(BtSlice prefix,
                                                        uint32_t count,
                                                        const BtSlice *start_key,
                                                        const BtH256 *at, /* NULL: no explicit block hash. */
                                                        uint64_t id,
                                                        BtMutSlice out,
                                                        size_t *out_written);

/** `state_queryStorageAt` of `keys` at the block `at`, or at the best block when `at` is null. */
BT_NODISCARD BT_API BtStatus
bt_rpc_state_query_storage_at_request_encode(BtSliceSlice keys,
                                                          const BtH256 *at, /* NULL: no explicit block hash. */
                                                          uint64_t id,
                                                          BtMutSlice out,
                                                          size_t *out_written);

/** `state_getReadProof` of `keys` at the block `at`, or at the best block when `at` is null. */
BT_NODISCARD BT_API BtStatus
bt_rpc_state_get_read_proof_request_encode(BtSliceSlice keys,
                                                        const BtH256 *at, /* NULL: no explicit block hash. */
                                                        uint64_t id,
                                                        BtMutSlice out,
                                                        size_t *out_written);

/** `state_call` of `Metadata_metadata_at_version` for `version` at the block `at`, or at the
 *  best block when `at` is null. */
BT_NODISCARD BT_API BtStatus
bt_rpc_metadata_at_version_request_encode(uint32_t version,
                                                       const BtH256 *at, /* NULL: no explicit block hash. */
                                                       uint64_t id,
                                                       BtMutSlice out,
                                                       size_t *out_written);

/** `payment_queryInfo` of `extrinsic` at the block `at`, or at the best block when `at` is
 *  null. */
BT_NODISCARD BT_API BtStatus
bt_rpc_payment_query_info_request_encode(BtSlice extrinsic,
                                                      const BtH256 *at, /* NULL: no explicit block hash. */
                                                      uint64_t id,
                                                      BtMutSlice out,
                                                      size_t *out_written);

/** Validate one JSON-RPC envelope and borrow its result or error JSON.
 *
 *  `out_response->json` points into `response` and lives while `response` remains
 *  unchanged. */
BT_NODISCARD BT_API BtStatus
bt_rpc_response_decode(BtSlice response,
                                    uint64_t expected_id,
                                    BtRpcResponse *out_response);

/** Validate and borrow the three JSON values in a JSON-RPC notification.
 *
 *  Every returned slice points into `notification` and lives while that input
 *  remains unchanged. */
BT_NODISCARD BT_API BtStatus
bt_rpc_notification_decode(BtSlice notification,
                                        BtRpcNotification *out_notification);

/** Decode one JSON-RPC error object and borrow its still-escaped message.
 *
 *  `message` points into `json` and lives while `json` remains unchanged. It is
 *  escaped source representation, not a decoded string value. */
BT_NODISCARD BT_API BtStatus
bt_rpc_error_result_decode(BtSlice json,
                                        BtRpcError *out_error);

/** Decode `state_call` result JSON returned by the response parser. */
BT_NODISCARD BT_API BtStatus
bt_rpc_state_call_result_decode(BtSlice json,
                                             BtMutSlice out,
                                             size_t *out_written);

/** Decodes the `state_getStorage` result `json` to the start of `out` and writes its extent to
 *  `out_result`; on a short `out` only `out_result` changes. */
BT_NODISCARD BT_API BtStatus
bt_rpc_state_get_storage_result_decode(BtSlice json,
                                                    BtMutSlice out,
                                                    BtRpcOptionalStorageValueExtent
                                                        *out_result);

/** Decodes the extrinsic hash `author_submitExtrinsic` returns into `out_hash`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_author_submit_extrinsic_result_decode(BtSlice json,
                                                          BtH256 *out_hash);

/** Decode a subscription id borrowed from the result JSON. */
BT_NODISCARD BT_API BtStatus
bt_rpc_author_submit_and_watch_extrinsic_result_decode(
    BtSlice json,
    BtSlice *out_subscription);

/** Decodes whether `author_unwatchExtrinsic` removed the subscription into `out_removed`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_author_unwatch_extrinsic_result_decode(BtSlice json,
                                                           BtBool *out_removed);

/** Decode a subscription id borrowed from the result JSON. */
BT_NODISCARD BT_API BtStatus
bt_rpc_chain_subscribe_finalized_heads_result_decode(
    BtSlice json,
    BtSlice *out_subscription);

/** Decodes whether `chain_unsubscribeFinalizedHeads` removed the subscription into
 *  `out_removed`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_chain_unsubscribe_finalized_heads_result_decode(
    BtSlice json,
    BtBool *out_removed);

/** Decodes the account nonce `system_accountNextIndex` returns into `out_index`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_system_account_next_index_result_decode(BtSlice json,
                                                            uint64_t *out_index);

/** Decodes the block hash `chain_getBlockHash` returns, or its absence, into `out_result`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_chain_get_block_hash_result_decode(BtSlice json,
                                                       BtOptionalH256 *out_result);

/** Decodes the block hash `chain_getFinalizedHead` returns into `out_hash`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_chain_get_finalized_head_result_decode(BtSlice json,
                                                           BtH256 *out_hash);

/** On `OUTPUT_TOO_SMALL`, only `out_result->value.digest` changes to report
 *  the exact required count and byte extent. */
BT_NODISCARD BT_API BtStatus
bt_rpc_chain_get_header_result_decode(BtSlice json,
                                                   BtMutSlice out_digest_bytes,
                                                   BtSizeMutSlice out_digest_lengths,
                                                   BtRpcOptionalHeader *out_result);

/** On `OUTPUT_TOO_SMALL`, only the digest and extrinsic extents in `out_result`
 *  change to report their exact required counts and byte extents. */
BT_NODISCARD BT_API BtStatus
bt_rpc_chain_get_block_result_decode(BtSlice json,
                                                  BtMutSlice out_digest_bytes,
                                                  BtSizeMutSlice out_digest_lengths,
                                                  BtMutSlice out_extrinsic_bytes,
                                                  BtSizeMutSlice out_extrinsic_lengths,
                                                  BtRpcOptionalBlock *out_result);

/** Decodes the `payment_queryInfo` result `json` into `out_info`. */
BT_NODISCARD BT_API BtStatus
bt_rpc_payment_query_info_result_decode(BtSlice json,
                                                     BtRpcRuntimeDispatch *out_info);

/** On `OUTPUT_TOO_SMALL`, `out_extent` reports the exact required count and
 *  byte extent. */
BT_NODISCARD BT_API BtStatus
bt_rpc_state_get_keys_paged_result_decode(
    BtSlice json,
    BtMutSlice out,
    BtSizeMutSlice out_lengths,
    BtByteSequenceExtent *out_extent);

/** Decode runtime-version name and API source ranges borrowed from `json`.
 *
 *  The borrowed source ranges live while `json` remains unchanged. */
BT_NODISCARD BT_API BtStatus
bt_rpc_state_get_runtime_version_result_decode(
    BtSlice json,
    BtRpcRuntimeVersion *out_version);

/** On `OUTPUT_TOO_SMALL`, `out_extent` reports the exact required block,
 *  change, and byte counts. */
BT_NODISCARD BT_API BtStatus
bt_rpc_state_query_storage_at_result_decode(
    BtSlice json,
    BtH256MutSlice out_blocks,
    BtRpcStorageChangeMutSlice out_changes,
    BtMutSlice out,
    BtRpcStorageChangeExtent *out_extent);

/** On `OUTPUT_TOO_SMALL`, only `out_proof->proof` changes to report the exact
 *  required count and byte extent. */
BT_NODISCARD BT_API BtStatus
bt_rpc_state_get_read_proof_result_decode(BtSlice json,
                                                       BtMutSlice out,
                                                       BtSizeMutSlice out_lengths,
                                                       BtRpcReadProof *out_proof);

/** Decodes the hex metadata of a `Metadata_metadata_at_version` result `json` to the start of
 *  `out` and writes its length to `out_written`; on a short `out` only `out_written` changes,
 *  to the length. */
BT_NODISCARD BT_API BtStatus
bt_rpc_metadata_at_version_result_decode(BtSlice json,
                                                      BtMutSlice out,
                                                      size_t *out_written);
#ifdef __cplusplus
}

namespace bt {
namespace detail {

template <size_t N>
inline BtSlice literal(const char (&text)[N]) noexcept {
  return BtSlice{reinterpret_cast<const uint8_t *>(text), N - 1u};
}

template <size_t N>
constexpr inline bool bytes_equal(const uint8_t (&a)[N], const uint8_t (&b)[N]) noexcept {
  for (size_t i = 0; i < N; ++i) {
    if (a[i] != b[i]) {
      return false;
    }
  }
  return true;
}

}  // namespace detail

template <typename T>
BtSlice slice(const T *, size_t) noexcept = delete;
template <>
constexpr inline BtSlice slice<uint8_t>(const uint8_t *ptr, size_t len) noexcept {
  return BtSlice{ptr, len};
}
template <>
inline BtSlice slice<char>(const char *ptr, size_t len) noexcept {
  return BtSlice{reinterpret_cast<const uint8_t *>(ptr), len};
}
#if defined(__cpp_lib_byte)
template <>
inline BtSlice slice<std::byte>(const std::byte *ptr, size_t len) noexcept {
  return BtSlice{reinterpret_cast<const uint8_t *>(ptr), len};
}
#endif
constexpr inline BtSlice slice(decltype(nullptr), size_t len) noexcept {
  return BtSlice{nullptr, len};
}

template <typename T>
BtMutSlice mut_slice(T *, size_t) noexcept = delete;
template <>
constexpr inline BtMutSlice mut_slice<uint8_t>(uint8_t *ptr, size_t len) noexcept {
  return BtMutSlice{ptr, len};
}
#if defined(__cpp_lib_byte)
template <>
inline BtMutSlice mut_slice<std::byte>(std::byte *ptr, size_t len) noexcept {
  return BtMutSlice{reinterpret_cast<uint8_t *>(ptr), len};
}
#endif
constexpr inline BtMutSlice mut_slice(decltype(nullptr), size_t len) noexcept {
  return BtMutSlice{nullptr, len};
}

template <typename T>
BtScratch scratch(T *, size_t) noexcept = delete;
template <>
constexpr inline BtScratch scratch<uint8_t>(uint8_t *ptr, size_t len) noexcept {
  return BtScratch{ptr, len};
}
#if defined(__cpp_lib_byte)
template <>
inline BtScratch scratch<std::byte>(std::byte *ptr, size_t len) noexcept {
  return BtScratch{reinterpret_cast<uint8_t *>(ptr), len};
}
#endif
constexpr inline BtScratch scratch(decltype(nullptr), size_t len) noexcept {
  return BtScratch{nullptr, len};
}

template <size_t N>
constexpr inline BtSlice array(const uint8_t (&buf)[N]) noexcept {
  return BtSlice{buf, N};
}
template <size_t N>
constexpr inline BtMutSlice mut_array(uint8_t (&buf)[N]) noexcept {
  return BtMutSlice{buf, N};
}
template <size_t N>
constexpr inline BtScratch scratch_array(uint8_t (&buf)[N]) noexcept {
  return BtScratch{buf, N};
}

#if __cplusplus >= 201703L && defined(__has_include)
#if __has_include(<string_view>)
inline BtSlice slice(std::string_view view) noexcept {
  return BtSlice{reinterpret_cast<const uint8_t *>(view.data()), view.size()};
}
#endif
#if __has_include(<array>)
template <size_t N>
constexpr inline BtSlice slice(const std::array<uint8_t, N> &buf) noexcept {
  return BtSlice{buf.data(), N};
}
template <size_t N>
constexpr inline BtMutSlice mut_slice(std::array<uint8_t, N> &buf) noexcept {
  return BtMutSlice{buf.data(), N};
}
template <size_t N>
constexpr inline BtScratch scratch(std::array<uint8_t, N> &buf) noexcept {
  return BtScratch{buf.data(), N};
}
#endif
#endif

}  // namespace bt

#define BT_SLICE(p, n) (::bt::slice((p), (n)))
#define BT_MUT_SLICE(p, n) (::bt::mut_slice((p), (n)))
#define BT_SCRATCH(p, n) (::bt::scratch((p), (n)))
#define BT_LIT(s) (::bt::detail::literal("" s))
#define BT_ARRAY(a) (::bt::array((a)))
#define BT_MUT_ARRAY(a) (::bt::mut_array((a)))
#define BT_SCRATCH_ARRAY(a) (::bt::scratch_array((a)))

constexpr inline bool operator==(const BtAccountId32 &a, const BtAccountId32 &b) noexcept {
  return ::bt::detail::bytes_equal(a.bytes, b.bytes);
}
constexpr inline bool operator!=(const BtAccountId32 &a, const BtAccountId32 &b) noexcept {
  return !(a == b);
}
constexpr inline bool operator==(const BtH160 &a, const BtH160 &b) noexcept {
  return ::bt::detail::bytes_equal(a.bytes, b.bytes);
}
constexpr inline bool operator!=(const BtH160 &a, const BtH160 &b) noexcept {
  return !(a == b);
}
constexpr inline bool operator==(const BtH256 &a, const BtH256 &b) noexcept {
  return ::bt::detail::bytes_equal(a.bytes, b.bytes);
}
constexpr inline bool operator!=(const BtH256 &a, const BtH256 &b) noexcept {
  return !(a == b);
}
constexpr inline bool operator==(const BtU128 &a, const BtU128 &b) noexcept {
  return ::bt::detail::bytes_equal(a.bytes, b.bytes);
}
constexpr inline bool operator!=(const BtU128 &a, const BtU128 &b) noexcept {
  return !(a == b);
}
constexpr inline bool operator==(const BtI128 &a, const BtI128 &b) noexcept {
  return ::bt::detail::bytes_equal(a.bytes, b.bytes);
}
constexpr inline bool operator!=(const BtI128 &a, const BtI128 &b) noexcept {
  return !(a == b);
}
constexpr inline bool operator==(const BtU256 &a, const BtU256 &b) noexcept {
  return ::bt::detail::bytes_equal(a.bytes, b.bytes);
}
constexpr inline bool operator!=(const BtU256 &a, const BtU256 &b) noexcept {
  return !(a == b);
}
constexpr inline bool operator==(const BtI256 &a, const BtI256 &b) noexcept {
  return ::bt::detail::bytes_equal(a.bytes, b.bytes);
}
constexpr inline bool operator!=(const BtI256 &a, const BtI256 &b) noexcept {
  return !(a == b);
}
constexpr inline bool operator==(const BtNetUid &a, const BtNetUid &b) noexcept {
  return a.value == b.value;
}
constexpr inline bool operator!=(const BtNetUid &a, const BtNetUid &b) noexcept {
  return a.value != b.value;
}
constexpr inline bool operator==(const BtNetUidStorageIndex &a,
                                 const BtNetUidStorageIndex &b) noexcept {
  return a.value == b.value;
}
constexpr inline bool operator!=(const BtNetUidStorageIndex &a,
                                 const BtNetUidStorageIndex &b) noexcept {
  return a.value != b.value;
}
constexpr inline bool operator==(const BtUid &a, const BtUid &b) noexcept {
  return a.value == b.value;
}
constexpr inline bool operator!=(const BtUid &a, const BtUid &b) noexcept {
  return a.value != b.value;
}
constexpr inline bool operator==(const BtWeight &a, const BtWeight &b) noexcept {
  return a.value == b.value;
}
constexpr inline bool operator!=(const BtWeight &a, const BtWeight &b) noexcept {
  return a.value != b.value;
}
#endif

#endif
