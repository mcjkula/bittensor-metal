#ifndef BITTENSOR_METAL_H
#define BITTENSOR_METAL_H

/**
 * @file bittensor_metal.h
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
 * CONSUMED while their owner storage remains intact.
 *
 * Metal does not call an allocator or share mutable global state. Independent
 * calls are reentrant when their writable ranges do not overlap and no call
 * changes a range another call borrows. Variable-output functions accept
 * `{NULL, 0}` as a sizing probe (encoder cursors are documented separately): a nonempty result returns
 * `BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL` and reports the required size.
 * Text returned through a slice is counted and never NUL-terminated.
 */

#include <stddef.h>
#include <stdint.h>

#if defined(BITTENSOR_METAL_STATIC)
#define BITTENSOR_METAL_API
#elif defined(_WIN32) && defined(BITTENSOR_METAL_BUILDING_DLL)
#define BITTENSOR_METAL_API __declspec(dllexport)
#elif defined(_WIN32)
#define BITTENSOR_METAL_API __declspec(dllimport)
#elif defined(__GNUC__) || defined(__clang__)
#define BITTENSOR_METAL_API __attribute__((visibility("default")))
#else
#define BITTENSOR_METAL_API
#endif

#if defined(__cplusplus) && __cplusplus >= 201703L
#define BITTENSOR_METAL_NODISCARD [[nodiscard]]
#elif defined(_MSC_VER)
#include <sal.h>
#define BITTENSOR_METAL_NODISCARD _Check_return_
#elif defined(__GNUC__) || defined(__clang__)
#define BITTENSOR_METAL_NODISCARD __attribute__((warn_unused_result))
#else
#define BITTENSOR_METAL_NODISCARD
#endif

#if defined(__cplusplus)
#define BITTENSOR_METAL_ALIGN(N) alignas(N)
#elif defined(__STDC_VERSION__) && __STDC_VERSION__ >= 201112L
#define BITTENSOR_METAL_ALIGN(N) _Alignas(N)
#elif defined(_MSC_VER)
#define BITTENSOR_METAL_ALIGN(N) __declspec(align(N))
#elif defined(__GNUC__) || defined(__clang__)
#define BITTENSOR_METAL_ALIGN(N) __attribute__((aligned(N)))
#else
#error "Bittensor Metal requires compiler alignment support"
#endif

typedef uint32_t BittensorMetalStatus;
typedef uint8_t BittensorMetalBool;

#define BITTENSOR_METAL_FALSE 0u
#define BITTENSOR_METAL_TRUE 1u

#define BITTENSOR_METAL_STATUS_OK 0u
#define BITTENSOR_METAL_STATUS_INVALID_ARGUMENT 1u
#define BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES 2u
#define BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL 3u
#define BITTENSOR_METAL_STATUS_INSUFFICIENT_SCRATCH 4u
#define BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE 5u
#define BITTENSOR_METAL_STATUS_METADATA_HASH_MISMATCH 6u
#define BITTENSOR_METAL_STATUS_SCALE_END_OF_INPUT 7u
#define BITTENSOR_METAL_STATUS_SCALE_MALFORMED 8u
#define BITTENSOR_METAL_STATUS_CRYPTO_MALFORMED 9u
#define BITTENSOR_METAL_STATUS_CRYPTO_SOFT_KEY_IN_PATH 10u
#define BITTENSOR_METAL_STATUS_TIMELOCK_INVALID_ROUND 11u
#define BITTENSOR_METAL_STATUS_TIMELOCK_MALFORMED 12u
#define BITTENSOR_METAL_STATUS_TIMELOCK_VERIFICATION_FAILED 13u
#define BITTENSOR_METAL_STATUS_TIMELOCK_AUTHENTICATION_FAILED 14u
#define BITTENSOR_METAL_STATUS_TIMELOCK_FULL_IDENT_MISMATCH 15u
#define BITTENSOR_METAL_STATUS_TIMELOCK_ARITHMETIC_FAILED 16u
#define BITTENSOR_METAL_STATUS_SHIELD_INVALID_KEY 17u
#define BITTENSOR_METAL_STATUS_SHIELD_CIPHERTEXT_MALFORMED 18u
#define BITTENSOR_METAL_STATUS_SHIELD_AUTHENTICATION_FAILED 19u
#define BITTENSOR_METAL_STATUS_SHIELD_KEY_HASH_MISMATCH 20u
#define BITTENSOR_METAL_STATUS_METADATA_MALFORMED 21u
#define BITTENSOR_METAL_STATUS_RUNTIME_UNKNOWN_CALL 22u
#define BITTENSOR_METAL_STATUS_RUNTIME_UNKNOWN_STORAGE_ENTRY 23u
#define BITTENSOR_METAL_STATUS_RUNTIME_UNKNOWN_API_METHOD 24u
#define BITTENSOR_METAL_STATUS_RUNTIME_UNKNOWN_CONSTANT 25u
#define BITTENSOR_METAL_STATUS_RUNTIME_UNKNOWN_TYPE 26u
#define BITTENSOR_METAL_STATUS_RUNTIME_ENCODE_MISMATCH 27u
#define BITTENSOR_METAL_STATUS_RUNTIME_DECODE_MALFORMED 28u
#define BITTENSOR_METAL_STATUS_EVM_INVALID_INPUT 29u
#define BITTENSOR_METAL_STATUS_EVM_INVALID_SIGNATURE 30u
#define BITTENSOR_METAL_STATUS_EVM_TRANSACTION_MALFORMED 31u
#define BITTENSOR_METAL_STATUS_RPC_JSON_MALFORMED 32u
#define BITTENSOR_METAL_STATUS_RPC_NESTING_TOO_DEEP 33u
#define BITTENSOR_METAL_STATUS_RPC_ID_MISMATCH 34u
#define BITTENSOR_METAL_STATUS_RPC_INVALID_ENVELOPE 35u
#define BITTENSOR_METAL_STATUS_RPC_RESULT_MALFORMED 36u
#define BITTENSOR_METAL_STATUS_RUNTIME_UNKNOWN_VIEW_FUNCTION 37u
#define BITTENSOR_METAL_STATUS_CRYPTO_VERIFICATION_FAILED 38u
#define BITTENSOR_METAL_STATUS_RUNTIME_UNSUPPORTED_EXTRINSIC_VERSION 39u
#define BITTENSOR_METAL_STATUS_METADATA_UNSUPPORTED_VERSION 40u
#define BITTENSOR_METAL_STATUS_METADATA_UNKNOWN_OBJECT 41u
#define BITTENSOR_METAL_STATUS_EVM_UNSUPPORTED_TRANSACTION_TYPE 42u
#define BITTENSOR_METAL_STATUS_MISALIGNED_BUFFER 43u
#define BITTENSOR_METAL_STATUS_SUBTENSOR_WEIGHT_VEC_NOT_EQUAL_SIZE 44u
#define BITTENSOR_METAL_STATUS_SUBTENSOR_DUPLICATE_UIDS 45u
#define BITTENSOR_METAL_STATUS_SUBTENSOR_MAX_WEIGHT_EXCEEDED 46u
#define BITTENSOR_METAL_STATUS_SUBTENSOR_WEIGHT_VEC_LENGTH_IS_LOW 47u
#define BITTENSOR_METAL_STATUS_SUBTENSOR_INVALID_MECHANISM 48u
#define BITTENSOR_METAL_STATUS_CRYPTO_SIGNATORIES_OUT_OF_ORDER 49u
#define BITTENSOR_METAL_STATUS_CRYPTO_DUPLICATE_SIGNATORY 50u
#define BITTENSOR_METAL_STATUS_RUNTIME_INVALID_ERA_PERIOD 51u
#define BITTENSOR_METAL_STATUS_SUBTENSOR_INVALID_NETUID 52u
#define BITTENSOR_METAL_STATUS_TIMELOCK_INVALID_SCALAR 53u
#define BITTENSOR_METAL_STATUS_RUNTIME_UNKNOWN_TRANSACTION_EXTENSION 54u
#define BITTENSOR_METAL_STATUS_RUNTIME_OPAQUE_STORAGE_KEY 55u
#define BITTENSOR_METAL_STATUS_METADATA_TYPE_NOT_VARIANT 56u
#define BITTENSOR_METAL_STATUS_METADATA_UNKNOWN_VARIANT 57u
#define BITTENSOR_METAL_STATUS_METADATA_PROOF_ENCODING_MISMATCH 58u
#define BITTENSOR_METAL_STATUS_METADATA_STORAGE_ABSENT 59u
#define BITTENSOR_METAL_STATUS_METADATA_NESTING_TOO_DEEP 60u
#define BITTENSOR_METAL_STATUS_RUNTIME_NESTING_TOO_DEEP 61u
#define BITTENSOR_METAL_STATUS_METADATA_TOO_LARGE 62u
#define BITTENSOR_METAL_STATUS_METADATA_TYPE_HEADER_TOO_LARGE 63u
#define BITTENSOR_METAL_STATUS_METADATA_PROOF_INCOMPLETE 64u
#define BITTENSOR_METAL_STATUS_RUNTIME_METADATA_MISMATCH 65u
#define BITTENSOR_METAL_STATUS_SUBTENSOR_BLOCK_HASH_MISMATCH 66u
#define BITTENSOR_METAL_STATUS_SUBTENSOR_ERA_BIRTH_MISMATCH 67u
#define BITTENSOR_METAL_STATUS_CONSUMED 68u
#define BITTENSOR_METAL_STATUS_SUBTENSOR_CALL_PREIMAGE_METADATA_MISMATCH 69u
#define BITTENSOR_METAL_STATUS_SUBTENSOR_CALL_PREIMAGE_ROOT_MISMATCH 70u
#define BITTENSOR_METAL_STATUS_SUBTENSOR_CALL_PREIMAGE_UNRELATED 71u
#define BITTENSOR_METAL_STATUS_SUBTENSOR_CALL_PREIMAGE_DUPLICATE 72u
#define BITTENSOR_METAL_STATUS_SUBTENSOR_CALL_PREIMAGE_HASH_COLLISION 73u
#define BITTENSOR_METAL_STATUS_SUBTENSOR_VERSIONED_ORDER_INVALID 74u
#define BITTENSOR_METAL_STATUS_SUBTENSOR_VERSIONED_ORDER_SIGNER_MISMATCH 75u
#define BITTENSOR_METAL_STATUS_SUBTENSOR_UNSUPPORTED_VERSIONED_ORDER_VARIANT 76u
#define BITTENSOR_METAL_STATUS_SUBTENSOR_GENESIS_HASH_MISMATCH 77u
#define BITTENSOR_METAL_STATUS_SHIELD_KEY_EXPIRED 78u
#define BITTENSOR_METAL_STATUS_SHIELD_NONCE_MISMATCH 79u
#define BITTENSOR_METAL_STATUS_SHIELD_VALIDITY_MISMATCH 80u

#define BITTENSOR_METAL_VERSION_MAJOR 0u
#define BITTENSOR_METAL_VERSION_MINOR 1u
#define BITTENSOR_METAL_VERSION_PATCH 0u
#define BITTENSOR_METAL_VERSION_STRING "0.1.0"

/** Read-only bytes borrowed for the duration documented by the function. */
typedef struct BittensorMetalSlice {
  const uint8_t *ptr;
  size_t len;
} BittensorMetalSlice;

typedef struct BittensorMetalMutSlice {
  uint8_t *ptr;
  size_t len;
} BittensorMetalMutSlice;

typedef struct BittensorMetalScratch {
  uint8_t *ptr;
  size_t len;
} BittensorMetalScratch;

typedef struct BittensorMetalSliceSlice {
  const BittensorMetalSlice *ptr;
  size_t len;
} BittensorMetalSliceSlice;

typedef struct BittensorMetalSizeSlice {
  const size_t *ptr;
  size_t len;
} BittensorMetalSizeSlice;

typedef struct BittensorMetalSizeMutSlice {
  size_t *ptr;
  size_t len;
} BittensorMetalSizeMutSlice;

/** Element count and packed-byte requirement for a byte sequence. */
typedef struct BittensorMetalByteSequenceExtent {
  size_t count;
  size_t byte_count;
} BittensorMetalByteSequenceExtent;

typedef struct BittensorMetalU16Slice {
  const uint16_t *ptr;
  size_t len;
} BittensorMetalU16Slice;

#if defined(__cplusplus)
namespace bittensor_metal {
namespace detail {
template <typename T> BittensorMetalSlice slice(const T *ptr, size_t len) = delete;
template <> inline BittensorMetalSlice slice<uint8_t>(const uint8_t *ptr, size_t len) {
  return {ptr, len};
}
template <> inline BittensorMetalSlice slice<char>(const char *ptr, size_t len) {
  return {reinterpret_cast<const uint8_t *>(ptr), len};
}

inline BittensorMetalSlice slice(decltype(nullptr), size_t len) { return {nullptr, len}; }

template <size_t N> inline BittensorMetalSlice literal(const char (&value)[N]) {
  return {reinterpret_cast<const uint8_t *>(value), N - 1u};
}

template <size_t N> inline BittensorMetalMutSlice buffer(uint8_t (&value)[N]) { return {value, N}; }
} // namespace detail
} // namespace bittensor_metal

#define BITTENSOR_METAL_SLICE(p, n) ::bittensor_metal::detail::slice((p), (n))
#define BITTENSOR_METAL_LIT(s) ::bittensor_metal::detail::literal((s))
#define BITTENSOR_METAL_BUF(a) ::bittensor_metal::detail::buffer((a))
#else
#define BITTENSOR_METAL_SLICE(p, n)                                                                 \
  ((BittensorMetalSlice){_Generic((p), char *: (const uint8_t *)(p),                                 \
                                  const char *: (const uint8_t *)(p), default: (p)), (n)})
#define BITTENSOR_METAL_LIT(s)                                                                     \
  ((void)sizeof(                                                                                   \
       char[_Generic(&(s), char (*)[sizeof(s)]: 1, const char (*)[sizeof(s)]: 1, default: -1)]),   \
   (BittensorMetalSlice){(const uint8_t *)(s), sizeof(s) - 1u})
#define BITTENSOR_METAL_BUF(a)                                                                     \
  ((void)sizeof(char[_Generic(&(a), uint8_t (*)[sizeof(a)]: 1, default: -1)]),                     \
   (BittensorMetalMutSlice){(a), sizeof(a)})
#endif

#ifdef __cplusplus
extern "C" {
#endif

/** Return the symbolic C identifier for `status`.
 *  An unrecognised value returns `INVALID_ARGUMENT` without changing
 *  `out_name`. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_status_name(BittensorMetalStatus status, BittensorMetalSlice *out_name);

/** Return the package version string.
 *
 *  `out_version` borrows static storage for the process lifetime. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_version(BittensorMetalSlice *out_version);

/** Overwrite `bytes` without allowing the compiler to remove the write.
 *  @returns `INVALID_ARGUMENT` when a non-empty slice has no address. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_zeroize(BittensorMetalMutSlice bytes);

/** Compare `left` and `right` without secret-dependent timing.
 *
 *  The lengths are not secret and unequal lengths return false.
 */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_timing_safe_equal(BittensorMetalSlice left,
                                         BittensorMetalSlice right,
                                         BittensorMetalBool *out_equal);

#define BITTENSOR_METAL_SCALE_U128_BYTES 16u
#define BITTENSOR_METAL_SCALE_U256_BYTES 32u
#define BITTENSOR_METAL_SCALE_COMPACT_MAX_BYTES 17u

/* Wide integers are little-endian. Signed values use two's complement. */

typedef struct BittensorMetalU128 {
  uint8_t bytes[BITTENSOR_METAL_SCALE_U128_BYTES];
} BittensorMetalU128;

typedef struct BittensorMetalU256 {
  uint8_t bytes[BITTENSOR_METAL_SCALE_U256_BYTES];
} BittensorMetalU256;

typedef struct BittensorMetalI128 {
  uint8_t bytes[BITTENSOR_METAL_SCALE_U128_BYTES];
} BittensorMetalI128;

typedef struct BittensorMetalI256 {
  uint8_t bytes[BITTENSOR_METAL_SCALE_U256_BYTES];
} BittensorMetalI256;

typedef struct BittensorMetalH160 {
  uint8_t bytes[20];
} BittensorMetalH160;

typedef struct BittensorMetalH256 {
  uint8_t bytes[32];
} BittensorMetalH256;

typedef struct BittensorMetalH160Slice {
  const BittensorMetalH160 *ptr;
  size_t len;
} BittensorMetalH160Slice;

typedef struct BittensorMetalH256Slice {
  const BittensorMetalH256 *ptr;
  size_t len;
} BittensorMetalH256Slice;

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_compact_u64_encode(uint64_t value,
                                         BittensorMetalMutSlice out,
                                         size_t *out_written);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_compact_u128_encode(const BittensorMetalU128 *value,
                                          BittensorMetalMutSlice out,
                                          size_t *out_written);

/** Compact encoding is determined by the value, while decoding must reject a
 *  value outside the destination integer's declared range. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_compact_u8_decode(BittensorMetalSlice encoded,
                                        uint8_t *out_value,
                                        size_t *out_consumed);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_compact_u16_decode(BittensorMetalSlice encoded,
                                         uint16_t *out_value,
                                         size_t *out_consumed);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_compact_u32_decode(BittensorMetalSlice encoded,
                                         uint32_t *out_value,
                                         size_t *out_consumed);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_compact_u64_decode(BittensorMetalSlice encoded,
                                         uint64_t *out_value,
                                         size_t *out_consumed);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_compact_u128_decode(BittensorMetalSlice encoded,
                                          BittensorMetalU128 *out_value,
                                          size_t *out_consumed);

/** Encode SCALE bool, also the 0/1 tags for Option::None/Some.
 *  Option<bool> is the exception: SCALE folds it into one 0/1/2 byte.
 */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_bool_encode(
    BittensorMetalBool value,
    uint8_t out[sizeof(BittensorMetalBool)]);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_bool_decode(
    const uint8_t encoded[sizeof(BittensorMetalBool)],
    BittensorMetalBool *out_value);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_string_encode(BittensorMetalSlice value,
                                    BittensorMetalMutSlice out,
                                    size_t *out_written);

/** Decode a SCALE string without copying its payload.
 *
 *  `out_value` points into `encoded` and remains valid while `encoded` remains
 *  unchanged. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_string_decode(BittensorMetalSlice encoded,
                                    BittensorMetalSlice *out_value,
                                    size_t *out_consumed);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_bytes_encode(BittensorMetalSlice value,
                                   BittensorMetalMutSlice out,
                                   size_t *out_written);

/** Decode SCALE bytes without copying the payload.
 *
 *  `out_value` points into `encoded` and remains valid while `encoded` remains
 *  unchanged. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_bytes_decode(BittensorMetalSlice encoded,
                                   BittensorMetalSlice *out_value,
                                   size_t *out_consumed);

typedef struct BittensorMetalBoolSlice {
  const BittensorMetalBool *ptr;
  size_t len;
} BittensorMetalBoolSlice;

typedef struct BittensorMetalBoolMutSlice {
  BittensorMetalBool *ptr;
  size_t len;
} BittensorMetalBoolMutSlice;

typedef struct BittensorMetalU16MutSlice {
  uint16_t *ptr;
  size_t len;
} BittensorMetalU16MutSlice;

typedef struct BittensorMetalU32Slice {
  const uint32_t *ptr;
  size_t len;
} BittensorMetalU32Slice;

typedef struct BittensorMetalU32MutSlice {
  uint32_t *ptr;
  size_t len;
} BittensorMetalU32MutSlice;

typedef struct BittensorMetalU64Slice {
  const uint64_t *ptr;
  size_t len;
} BittensorMetalU64Slice;

typedef struct BittensorMetalU64MutSlice {
  uint64_t *ptr;
  size_t len;
} BittensorMetalU64MutSlice;

typedef struct BittensorMetalU128Slice {
  const BittensorMetalU128 *ptr;
  size_t len;
} BittensorMetalU128Slice;

typedef struct BittensorMetalU128MutSlice {
  BittensorMetalU128 *ptr;
  size_t len;
} BittensorMetalU128MutSlice;

typedef struct BittensorMetalU256Slice {
  const BittensorMetalU256 *ptr;
  size_t len;
} BittensorMetalU256Slice;

typedef struct BittensorMetalU256MutSlice {
  BittensorMetalU256 *ptr;
  size_t len;
} BittensorMetalU256MutSlice;

typedef struct BittensorMetalI8Slice {
  const int8_t *ptr;
  size_t len;
} BittensorMetalI8Slice;

typedef struct BittensorMetalI8MutSlice {
  int8_t *ptr;
  size_t len;
} BittensorMetalI8MutSlice;

typedef struct BittensorMetalI16Slice {
  const int16_t *ptr;
  size_t len;
} BittensorMetalI16Slice;

typedef struct BittensorMetalI16MutSlice {
  int16_t *ptr;
  size_t len;
} BittensorMetalI16MutSlice;

typedef struct BittensorMetalI32Slice {
  const int32_t *ptr;
  size_t len;
} BittensorMetalI32Slice;

typedef struct BittensorMetalI32MutSlice {
  int32_t *ptr;
  size_t len;
} BittensorMetalI32MutSlice;

typedef struct BittensorMetalI64Slice {
  const int64_t *ptr;
  size_t len;
} BittensorMetalI64Slice;

typedef struct BittensorMetalI64MutSlice {
  int64_t *ptr;
  size_t len;
} BittensorMetalI64MutSlice;

typedef struct BittensorMetalI128Slice {
  const BittensorMetalI128 *ptr;
  size_t len;
} BittensorMetalI128Slice;

typedef struct BittensorMetalI128MutSlice {
  BittensorMetalI128 *ptr;
  size_t len;
} BittensorMetalI128MutSlice;

typedef struct BittensorMetalI256Slice {
  const BittensorMetalI256 *ptr;
  size_t len;
} BittensorMetalI256Slice;

typedef struct BittensorMetalI256MutSlice {
  BittensorMetalI256 *ptr;
  size_t len;
} BittensorMetalI256MutSlice;

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_bool_sequence_encode(BittensorMetalBoolSlice values,
                                           BittensorMetalMutSlice out,
                                           size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_bool_sequence_decode(BittensorMetalSlice encoded,
                                           BittensorMetalBoolMutSlice out_values,
                                           size_t *out_length,
                                           size_t *out_consumed);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_u16_sequence_encode(BittensorMetalU16Slice values,
                                          BittensorMetalMutSlice out,
                                          size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_u16_sequence_decode(BittensorMetalSlice encoded,
                                          BittensorMetalU16MutSlice out_values,
                                          size_t *out_length,
                                          size_t *out_consumed);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_u32_sequence_encode(BittensorMetalU32Slice values,
                                          BittensorMetalMutSlice out,
                                          size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_u32_sequence_decode(BittensorMetalSlice encoded,
                                          BittensorMetalU32MutSlice out_values,
                                          size_t *out_length,
                                          size_t *out_consumed);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_u64_sequence_encode(BittensorMetalU64Slice values,
                                          BittensorMetalMutSlice out,
                                          size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_u64_sequence_decode(BittensorMetalSlice encoded,
                                          BittensorMetalU64MutSlice out_values,
                                          size_t *out_length,
                                          size_t *out_consumed);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_u128_sequence_encode(BittensorMetalU128Slice values,
                                           BittensorMetalMutSlice out,
                                           size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_u128_sequence_decode(BittensorMetalSlice encoded,
                                           BittensorMetalU128MutSlice out_values,
                                           size_t *out_length,
                                           size_t *out_consumed);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_u256_sequence_encode(BittensorMetalU256Slice values,
                                           BittensorMetalMutSlice out,
                                           size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_u256_sequence_decode(BittensorMetalSlice encoded,
                                           BittensorMetalU256MutSlice out_values,
                                           size_t *out_length,
                                           size_t *out_consumed);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_i8_sequence_encode(BittensorMetalI8Slice values,
                                         BittensorMetalMutSlice out,
                                         size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_i8_sequence_decode(BittensorMetalSlice encoded,
                                         BittensorMetalI8MutSlice out_values,
                                         size_t *out_length,
                                         size_t *out_consumed);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_i16_sequence_encode(BittensorMetalI16Slice values,
                                          BittensorMetalMutSlice out,
                                          size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_i16_sequence_decode(BittensorMetalSlice encoded,
                                          BittensorMetalI16MutSlice out_values,
                                          size_t *out_length,
                                          size_t *out_consumed);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_i32_sequence_encode(BittensorMetalI32Slice values,
                                          BittensorMetalMutSlice out,
                                          size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_i32_sequence_decode(BittensorMetalSlice encoded,
                                          BittensorMetalI32MutSlice out_values,
                                          size_t *out_length,
                                          size_t *out_consumed);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_i64_sequence_encode(BittensorMetalI64Slice values,
                                          BittensorMetalMutSlice out,
                                          size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_i64_sequence_decode(BittensorMetalSlice encoded,
                                          BittensorMetalI64MutSlice out_values,
                                          size_t *out_length,
                                          size_t *out_consumed);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_i128_sequence_encode(BittensorMetalI128Slice values,
                                           BittensorMetalMutSlice out,
                                           size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_i128_sequence_decode(BittensorMetalSlice encoded,
                                           BittensorMetalI128MutSlice out_values,
                                           size_t *out_length,
                                           size_t *out_consumed);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_i256_sequence_encode(BittensorMetalI256Slice values,
                                           BittensorMetalMutSlice out,
                                           size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_i256_sequence_decode(BittensorMetalSlice encoded,
                                           BittensorMetalI256MutSlice out_values,
                                           size_t *out_length,
                                           size_t *out_consumed);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_char_sequence_encode(BittensorMetalU32Slice values,
                                           BittensorMetalMutSlice out,
                                           size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_char_sequence_decode(BittensorMetalSlice encoded,
                                           BittensorMetalU32MutSlice out_values,
                                           size_t *out_length,
                                           size_t *out_consumed);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_u8_encode(
    uint8_t value,
    uint8_t out[sizeof(uint8_t)]);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_u8_decode(
    const uint8_t encoded[sizeof(uint8_t)],
    uint8_t *out_value);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_i8_encode(
    int8_t value,
    uint8_t out[sizeof(int8_t)]);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_i8_decode(
    const uint8_t encoded[sizeof(int8_t)],
    int8_t *out_value);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_u16_encode(
    uint16_t value,
    uint8_t out[sizeof(uint16_t)]);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_u16_decode(
    const uint8_t encoded[sizeof(uint16_t)],
    uint16_t *out_value);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_i16_encode(
    int16_t value,
    uint8_t out[sizeof(int16_t)]);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_i16_decode(
    const uint8_t encoded[sizeof(int16_t)],
    int16_t *out_value);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_u32_encode(
    uint32_t value,
    uint8_t out[sizeof(uint32_t)]);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_u32_decode(
    const uint8_t encoded[sizeof(uint32_t)],
    uint32_t *out_value);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_i32_encode(
    int32_t value,
    uint8_t out[sizeof(int32_t)]);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_i32_decode(
    const uint8_t encoded[sizeof(int32_t)],
    int32_t *out_value);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_u64_encode(
    uint64_t value,
    uint8_t out[sizeof(uint64_t)]);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_u64_decode(
    const uint8_t encoded[sizeof(uint64_t)],
    uint64_t *out_value);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_i64_encode(
    int64_t value,
    uint8_t out[sizeof(int64_t)]);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_i64_decode(
    const uint8_t encoded[sizeof(int64_t)],
    int64_t *out_value);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_sequence_header_encode(size_t length,
                                             BittensorMetalMutSlice out,
                                             size_t *out_written);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_array_encode(BittensorMetalSlice value,
                                   BittensorMetalMutSlice out);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_array_decode(BittensorMetalSlice encoded,
                                   BittensorMetalMutSlice out_value);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_u128_from_u64(uint64_t value, BittensorMetalU128 *out_value);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_u256_from_u64(uint64_t value, BittensorMetalU256 *out_value);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_u64_from_u128(const BittensorMetalU128 *value, uint64_t *out_value);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_scale_u64_from_u256(const BittensorMetalU256 *value, uint64_t *out_value);

#define BITTENSOR_METAL_CRYPTO_ACCOUNT_ID_BYTES 32u
#define BITTENSOR_METAL_CRYPTO_HASH256_BYTES 32u
#define BITTENSOR_METAL_CRYPTO_HASH128_BYTES 16u
#define BITTENSOR_METAL_CRYPTO_HASH64_BYTES 8u
#define BITTENSOR_METAL_CRYPTO_PUBLIC_KEY_BYTES 32u
#define BITTENSOR_METAL_CRYPTO_CHAIN_CODE_BYTES 32u
#define BITTENSOR_METAL_CRYPTO_SIGNATURE_BYTES 64u
#define BITTENSOR_METAL_CRYPTO_ECDSA_SIGNATURE_BYTES 65u
#define BITTENSOR_METAL_CRYPTO_ECDSA_PRIVATE_KEY_BYTES 32u
#define BITTENSOR_METAL_CRYPTO_ED25519_SEED_BYTES 32u
#define BITTENSOR_METAL_CRYPTO_MINI_SECRET_BYTES 32u
#define BITTENSOR_METAL_CRYPTO_SR25519_KEYPAIR_BYTES 96u
#define BITTENSOR_METAL_CRYPTO_SR25519_SIGNING_ENTROPY_BYTES 32u
#define BITTENSOR_METAL_CRYPTO_SS58_MAX_BYTES 50u
#define BITTENSOR_METAL_CRYPTO_MNEMONIC_MAX_BYTES 215u
#define BITTENSOR_METAL_CRYPTO_MNEMONIC_ENTROPY_MAX_BYTES 32u
#define BITTENSOR_METAL_CRYPTO_BIP39_ENGLISH_WORD_COUNT 2048u
#define BITTENSOR_METAL_CRYPTO_SR25519_SUBSTRATE_CONTEXT "substrate"

typedef struct BittensorMetalBip39EnglishWordRange {
  uint16_t first;
  uint16_t end;
} BittensorMetalBip39EnglishWordRange;

typedef struct BittensorMetalAccountId32 {
  uint8_t bytes[BITTENSOR_METAL_CRYPTO_ACCOUNT_ID_BYTES];
} BittensorMetalAccountId32;

typedef struct BittensorMetalAccountId32Slice {
  const BittensorMetalAccountId32 *ptr;
  size_t len;
} BittensorMetalAccountId32Slice;

typedef struct BittensorMetalEd25519PublicKey {
  uint8_t bytes[BITTENSOR_METAL_CRYPTO_PUBLIC_KEY_BYTES];
} BittensorMetalEd25519PublicKey;

typedef struct BittensorMetalSr25519PublicKey {
  uint8_t bytes[BITTENSOR_METAL_CRYPTO_PUBLIC_KEY_BYTES];
} BittensorMetalSr25519PublicKey;

typedef struct BittensorMetalEd25519Signature {
  uint8_t bytes[BITTENSOR_METAL_CRYPTO_SIGNATURE_BYTES];
} BittensorMetalEd25519Signature;

typedef struct BittensorMetalSr25519Signature {
  uint8_t bytes[BITTENSOR_METAL_CRYPTO_SIGNATURE_BYTES];
} BittensorMetalSr25519Signature;

/** Recoverable secp256k1 signature: 32-byte big-endian r, 32-byte big-endian s,
 *  then one operation-specific recovery byte.
 *  `bittensor_metal_crypto_ecdsa_sign` emits 0..3; EVM transaction signed encoding
 *  accepts only 0/1. EVM association signing emits 27..30, and association recovery
 *  accepts 0..3 or 27..30. */
typedef struct BittensorMetalEcdsaSignature {
  uint8_t bytes[BITTENSOR_METAL_CRYPTO_ECDSA_SIGNATURE_BYTES];
} BittensorMetalEcdsaSignature;

/** Secret secp256k1 private key; bytes must be unpredictable, nonzero, and securely erased. */
typedef struct BittensorMetalEcdsaPrivateKey {
  uint8_t bytes[BITTENSOR_METAL_CRYPTO_ECDSA_PRIVATE_KEY_BYTES];
} BittensorMetalEcdsaPrivateKey;

typedef struct BittensorMetalEcdsaPublicKey {
  uint8_t bytes[33];
} BittensorMetalEcdsaPublicKey;

/** Standard 64-byte BIP-39 PBKDF2-HMAC-SHA512 seed; securely erase it after use. */
typedef struct BittensorMetalBip39Seed {
  uint8_t bytes[64];
} BittensorMetalBip39Seed;

#define BITTENSOR_METAL_CRYPTO_MLDSA65_SEED_BYTES 32u
#define BITTENSOR_METAL_CRYPTO_MLDSA65_RANDOMNESS_BYTES 32u
#define BITTENSOR_METAL_CRYPTO_MLDSA65_PUBLIC_KEY_BYTES 1952u
#define BITTENSOR_METAL_CRYPTO_MLDSA65_SECRET_KEY_BYTES 4032u
#define BITTENSOR_METAL_CRYPTO_MLDSA65_SIGNATURE_BYTES 3309u
#define BITTENSOR_METAL_CRYPTO_MLDSA65_TR_BYTES 64u
#define BITTENSOR_METAL_CRYPTO_MLDSA65_MU_BYTES 64u

/** Secret 32-byte FIPS 204 ML-DSA-65 seed; securely erase it after use. */
typedef struct BittensorMetalMlDsa65Seed {
  uint8_t bytes[BITTENSOR_METAL_CRYPTO_MLDSA65_SEED_BYTES];
} BittensorMetalMlDsa65Seed;

/** Secret 32-byte ML-DSA-65 signing randomness; securely erase it after use. */
typedef struct BittensorMetalMlDsa65Randomness {
  uint8_t bytes[BITTENSOR_METAL_CRYPTO_MLDSA65_RANDOMNESS_BYTES];
} BittensorMetalMlDsa65Randomness;

typedef struct BittensorMetalMlDsa65PublicKey {
  uint8_t bytes[BITTENSOR_METAL_CRYPTO_MLDSA65_PUBLIC_KEY_BYTES];
} BittensorMetalMlDsa65PublicKey;

/** Secret 4,032-byte ML-DSA-65 secret key; securely erase it after use. */
typedef struct BittensorMetalMlDsa65SecretKey {
  uint8_t bytes[BITTENSOR_METAL_CRYPTO_MLDSA65_SECRET_KEY_BYTES];
} BittensorMetalMlDsa65SecretKey;

typedef struct BittensorMetalMlDsa65Signature {
  uint8_t bytes[BITTENSOR_METAL_CRYPTO_MLDSA65_SIGNATURE_BYTES];
} BittensorMetalMlDsa65Signature;

typedef struct BittensorMetalMlDsa65Tr {
  uint8_t bytes[BITTENSOR_METAL_CRYPTO_MLDSA65_TR_BYTES];
} BittensorMetalMlDsa65Tr;

typedef struct BittensorMetalMlDsa65Mu {
  uint8_t bytes[BITTENSOR_METAL_CRYPTO_MLDSA65_MU_BYTES];
} BittensorMetalMlDsa65Mu;

#define BITTENSOR_METAL_CRYPTO_FALCON_SEED_BYTES 32u
#define BITTENSOR_METAL_CRYPTO_FALCON512_PUBLIC_KEY_BYTES 897u
#define BITTENSOR_METAL_CRYPTO_FALCON512_SECRET_KEY_BYTES 1281u
#define BITTENSOR_METAL_CRYPTO_FALCON512_SIGNATURE_BYTES 666u
#define BITTENSOR_METAL_CRYPTO_FALCON1024_PUBLIC_KEY_BYTES 1793u
#define BITTENSOR_METAL_CRYPTO_FALCON1024_SECRET_KEY_BYTES 2305u
#define BITTENSOR_METAL_CRYPTO_FALCON1024_SIGNATURE_BYTES 1280u

/** Secret 32-byte Falcon key-generation seed; securely erase it after use. */
typedef struct BittensorMetalFalconSeed {
  uint8_t bytes[BITTENSOR_METAL_CRYPTO_FALCON_SEED_BYTES];
} BittensorMetalFalconSeed;

typedef struct BittensorMetalFalcon512PublicKey {
  uint8_t bytes[BITTENSOR_METAL_CRYPTO_FALCON512_PUBLIC_KEY_BYTES];
} BittensorMetalFalcon512PublicKey;

/** Secret 1,281-byte Falcon-512 secret key; securely erase it after use. */
typedef struct BittensorMetalFalcon512SecretKey {
  uint8_t bytes[BITTENSOR_METAL_CRYPTO_FALCON512_SECRET_KEY_BYTES];
} BittensorMetalFalcon512SecretKey;

typedef struct BittensorMetalFalcon512Signature {
  uint8_t bytes[BITTENSOR_METAL_CRYPTO_FALCON512_SIGNATURE_BYTES];
} BittensorMetalFalcon512Signature;

typedef struct BittensorMetalFalcon1024PublicKey {
  uint8_t bytes[BITTENSOR_METAL_CRYPTO_FALCON1024_PUBLIC_KEY_BYTES];
} BittensorMetalFalcon1024PublicKey;

/** Secret 2,305-byte Falcon-1024 secret key; securely erase it after use. */
typedef struct BittensorMetalFalcon1024SecretKey {
  uint8_t bytes[BITTENSOR_METAL_CRYPTO_FALCON1024_SECRET_KEY_BYTES];
} BittensorMetalFalcon1024SecretKey;

typedef struct BittensorMetalFalcon1024Signature {
  uint8_t bytes[BITTENSOR_METAL_CRYPTO_FALCON1024_SIGNATURE_BYTES];
} BittensorMetalFalcon1024Signature;

typedef struct BittensorMetalChainCode {
  uint8_t bytes[BITTENSOR_METAL_CRYPTO_CHAIN_CODE_BYTES];
} BittensorMetalChainCode;

/** Secret ed25519 seed; bytes must be unpredictable and must be securely erased after use. */
typedef struct BittensorMetalEd25519Seed {
  uint8_t bytes[BITTENSOR_METAL_CRYPTO_ED25519_SEED_BYTES];
} BittensorMetalEd25519Seed;

/** Secret sr25519 mini-secret; bytes must be unpredictable and securely erased after use. */
typedef struct BittensorMetalSr25519MiniSecret {
  uint8_t bytes[BITTENSOR_METAL_CRYPTO_MINI_SECRET_BYTES];
} BittensorMetalSr25519MiniSecret;

/** Secret sr25519 keypair produced from a mini-secret; securely erase it after use. */
typedef struct BittensorMetalSr25519Keypair {
  uint8_t bytes[BITTENSOR_METAL_CRYPTO_SR25519_KEYPAIR_BYTES];
} BittensorMetalSr25519Keypair;

/** Per-signature sr25519 entropy; bytes must be fresh and unpredictable. */
typedef struct BittensorMetalSr25519SigningEntropy {
  uint8_t bytes[BITTENSOR_METAL_CRYPTO_SR25519_SIGNING_ENTROPY_BYTES];
} BittensorMetalSr25519SigningEntropy;

typedef struct BittensorMetalSr25519SignInput {
  BittensorMetalSlice context;
  BittensorMetalSlice message;
} BittensorMetalSr25519SignInput;

typedef struct BittensorMetalPureAccountLocation {
  uint32_t block_number;
  uint32_t extrinsic_index;
} BittensorMetalPureAccountLocation;

/** Derive FRAME's multisig account from strictly increasing unique signatories.
 *  The count must fit SCALE Compact<u32>. The u16 threshold is encoded verbatim;
 *  derivation does not validate chain dispatch or spending conditions. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_multi_account_id_derive(BittensorMetalAccountId32Slice signatories,
                                        uint16_t threshold,
                                        BittensorMetalAccountId32 *out_account_id);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_derivative_account_id_derive(const BittensorMetalAccountId32 *who,
                                             uint16_t index,
                                             BittensorMetalAccountId32 *out_account_id);
/** Derive pallet-proxy's pure AccountId32 for a runtime with u32 block numbers.
 *  `proxy_type` must contain the complete canonical SCALE encoding of that
 *  runtime's ProxyType, including its variant index and any fields. Obtain it
 *  through the owning metadata-backed or generated interface. This raw tuple
 *  derivation does not validate the encoded proxy type or runtime block width.
 */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_pure_account_id_derive(const BittensorMetalAccountId32 *who,
                                       const BittensorMetalPureAccountLocation *location,
                                       BittensorMetalSlice proxy_type,
                                       uint16_t index,
                                       BittensorMetalAccountId32 *out_account_id);
/** Encode an AccountId as counted, non-NUL-terminated SS58 text.
 *
 *  `prefix` must be at most 16383 and must not be 46 or 47. Obtain the active
 *  chain prefix with `bittensor_metal_metadata_ss58_prefix`. The output is at
 *  most `BITTENSOR_METAL_CRYPTO_SS58_MAX_BYTES`.
 */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_ss58_encode(const BittensorMetalAccountId32 *account_id,
                                   uint16_t prefix,
                                   BittensorMetalMutSlice out,
                                   size_t *out_written);
/** @param out_prefix Optionally receives the decoded network prefix; may be NULL. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_ss58_decode(BittensorMetalSlice address,
                                   BittensorMetalAccountId32 *out_account_id,
                                   uint16_t *out_prefix);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_blake2_256_hash(
    BittensorMetalSlice input,
    uint8_t out[BITTENSOR_METAL_CRYPTO_HASH256_BYTES]);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_blake2_128_hash(
    BittensorMetalSlice input,
    uint8_t out[BITTENSOR_METAL_CRYPTO_HASH128_BYTES]);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_keccak_256_hash(
    BittensorMetalSlice input,
    uint8_t out[BITTENSOR_METAL_CRYPTO_HASH256_BYTES]);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_sha2_256_hash(
    BittensorMetalSlice input,
    uint8_t out[BITTENSOR_METAL_CRYPTO_HASH256_BYTES]);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_sha3_256_hash(
    BittensorMetalSlice input,
    uint8_t out[BITTENSOR_METAL_CRYPTO_HASH256_BYTES]);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_twox_128_hash(
    BittensorMetalSlice input,
    uint8_t out[BITTENSOR_METAL_CRYPTO_HASH128_BYTES]);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_twox_64_hash(
    BittensorMetalSlice input,
    uint8_t out[BITTENSOR_METAL_CRYPTO_HASH64_BYTES]);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_twox_256_hash(
    BittensorMetalSlice input,
    uint8_t out[BITTENSOR_METAL_CRYPTO_HASH256_BYTES]);

/** Derive a Substrate mini-secret with verbatim password bytes.
 *  The mnemonic grammar matches entropy_from_mnemonic; no Unicode normalization. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_mini_secret_from_mnemonic(BittensorMetalSlice mnemonic,
                                                 BittensorMetalSlice password,
                                                 BittensorMetalSr25519MiniSecret *out_mini_secret);
/** Convert entropy to counted, non-NUL-terminated English BIP-39 mnemonic text.
 *
 *  Entropy is at most `BITTENSOR_METAL_CRYPTO_MNEMONIC_ENTROPY_MAX_BYTES`; the
 *  mnemonic is at most `BITTENSOR_METAL_CRYPTO_MNEMONIC_MAX_BYTES`. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_mnemonic_from_entropy(BittensorMetalSlice entropy,
                                             BittensorMetalMutSlice out,
                                             size_t *out_written);
/** Convert counted English BIP-39 mnemonic text to entropy.
 *
 *  Lowercase English words are separated by ASCII spaces; leading, trailing
 *  and repeated spaces are accepted within the byte bound. Other whitespace
 *  and Unicode normalization are not supported.
 *  `mnemonic` is at most `BITTENSOR_METAL_CRYPTO_MNEMONIC_MAX_BYTES`; decoded
 *  entropy is at most `BITTENSOR_METAL_CRYPTO_MNEMONIC_ENTROPY_MAX_BYTES`. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_entropy_from_mnemonic(BittensorMetalSlice mnemonic,
                                             BittensorMetalMutSlice out,
                                             size_t *out_written);
/** Borrow one counted English BIP-39 word for the linked artifact's lifetime. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_bip39_english_word(uint16_t index,
                                          BittensorMetalSlice *out_word);
/** Return the half-open sorted range matching a lowercase ASCII prefix. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_bip39_english_prefix_range(
    BittensorMetalSlice prefix,
    BittensorMetalBip39EnglishWordRange *out_range);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_ed25519_public_key_derive(const BittensorMetalEd25519Seed *seed,
                                          BittensorMetalEd25519PublicKey *out_public_key);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_ed25519_hard_derive(const BittensorMetalEd25519Seed *seed,
                                           const BittensorMetalChainCode *chain_code,
                                           BittensorMetalEd25519Seed *out_seed);
/** Derive an ed25519 seed from the SURI grammar in `docs/C_API.md`.
 *
 *  `uri` must be nonempty and every path junction must be nonempty. ed25519
 *  rejects soft `/junction` components. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_ed25519_seed_from_uri(BittensorMetalSlice uri,
                                             BittensorMetalEd25519Seed *out_seed);
/** Derive an ed25519 seed along the path grammar in `docs/C_API.md`.
 *
 *  The path may be empty; each present junction must be nonempty and hard. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_ed25519_path_derive(const BittensorMetalEd25519Seed *seed,
                                           BittensorMetalSlice path,
                                           BittensorMetalEd25519Seed *out_seed);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_ed25519_sign(const BittensorMetalEd25519Seed *seed,
                                    BittensorMetalSlice message,
                                    BittensorMetalEd25519Signature *out_signature);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_ed25519_verify(const BittensorMetalEd25519Signature *signature,
                                      const BittensorMetalEd25519PublicKey *public_key,
                                      BittensorMetalSlice message);

/** Sign a 32-byte message hash with deterministic RFC 6979 nonces and low-S output.
 *
 *  The private key is a big-endian scalar in [1, secp256k1 order); otherwise
 *  returns CRYPTO_MALFORMED. Inputs remain borrowed for this call, must be
 *  disjoint from the signature output, and remain the caller's erasure duty.
 *  Failure leaves the signature unchanged. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_ecdsa_sign(const BittensorMetalEcdsaPrivateKey *private_key,
                                  const BittensorMetalH256 *message_hash,
                                  BittensorMetalEcdsaSignature *out_signature);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_sr25519_keypair_from_mini_secret(
    const BittensorMetalSr25519MiniSecret *mini_secret,
    BittensorMetalSr25519Keypair *out_keypair);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_sr25519_public_key(const BittensorMetalSr25519Keypair *keypair,
                                          BittensorMetalSr25519PublicKey *out_public_key);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_junction_chain_code_derive(BittensorMetalSlice junction,
                                           BittensorMetalChainCode *out_chain_code);
/** Derive an sr25519 keypair from the SURI grammar in `docs/C_API.md`.
 *
 *  `uri` must be nonempty and every path junction must be nonempty. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_sr25519_keypair_from_uri(BittensorMetalSlice uri,
                                                BittensorMetalSr25519Keypair *out_keypair);
/** Derive an sr25519 keypair along the path grammar in `docs/C_API.md`.
 *
 *  The path may be empty; each present hard or soft junction must be nonempty. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_sr25519_path_derive(const BittensorMetalSr25519Keypair *keypair,
                                           BittensorMetalSlice path,
                                           BittensorMetalSr25519Keypair *out_keypair);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_sr25519_hard_derive(const BittensorMetalSr25519Keypair *keypair,
                                           const BittensorMetalChainCode *chain_code,
                                           BittensorMetalSr25519Keypair *out_keypair);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_sr25519_soft_derive(const BittensorMetalSr25519Keypair *keypair,
                                           const BittensorMetalChainCode *chain_code,
                                           BittensorMetalSr25519Keypair *out_keypair);
/** `context` is part of the signing transcript. Use
 *  `BITTENSOR_METAL_LIT(BITTENSOR_METAL_CRYPTO_SR25519_SUBSTRATE_CONTEXT)` for Substrate; a
 *  signature made with another context can verify locally under that same
 *  context yet be rejected on-chain.
 */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_sr25519_sign(const BittensorMetalSr25519Keypair *keypair,
                                    const BittensorMetalSr25519SignInput *signing,
                                    const BittensorMetalSr25519SigningEntropy *entropy,
                                    BittensorMetalSr25519Signature *out_signature);
/** Use `BITTENSOR_METAL_LIT(BITTENSOR_METAL_CRYPTO_SR25519_SUBSTRATE_CONTEXT)` when verifying a
 *  Substrate signature; `context` is part of the signed transcript. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_sr25519_verify(const BittensorMetalSr25519Signature *signature,
                                      const BittensorMetalSr25519PublicKey *public_key,
                                      const BittensorMetalSr25519SignInput *signing);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_hkdf_sha256_derive(BittensorMetalSlice salt,
                                          BittensorMetalSlice ikm,
                                          BittensorMetalSlice info,
                                          BittensorMetalMutSlice out);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_hkdf_sha512_derive(BittensorMetalSlice salt,
                                          BittensorMetalSlice ikm,
                                          BittensorMetalSlice info,
                                          BittensorMetalMutSlice out);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_bip39_standard_seed(BittensorMetalSlice mnemonic,
                                           BittensorMetalSlice passphrase,
                                           BittensorMetalBip39Seed *out_seed);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_ed25519_is_small_order_encoding(
    const BittensorMetalEd25519PublicKey *public_key,
    BittensorMetalBool *out_is_small_order);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_curve25519_rejects_legacy_public_keys(
    const BittensorMetalAccountId32 *account_id,
    BittensorMetalBool *out_rejected);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_ecdsa_account_id(const BittensorMetalEcdsaPublicKey *compressed_public_key,
                                        BittensorMetalAccountId32 *out_account_id);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_safe_multi_account_id(BittensorMetalAccountId32Slice signatories,
                                             uint16_t threshold,
                                             BittensorMetalAccountId32 *out_account_id);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_safe_derivative_account_id(const BittensorMetalAccountId32 *who,
                                                  uint16_t index,
                                                  BittensorMetalAccountId32 *out_account_id);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_safe_pure_account_id(const BittensorMetalAccountId32 *who,
                                            const BittensorMetalPureAccountLocation *location,
                                            BittensorMetalSlice proxy_type,
                                            uint16_t index,
                                            BittensorMetalAccountId32 *out_account_id);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_crypto_mldsa65_keygen_scratch_len(void);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_crypto_mldsa65_keygen_scratch_align(void);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_crypto_mldsa65_sign_scratch_len(void);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_crypto_mldsa65_sign_scratch_align(void);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_crypto_mldsa65_verify_scratch_len(void);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_crypto_mldsa65_verify_scratch_align(void);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_mldsa65_keygen(const BittensorMetalMlDsa65Seed *seed,
                                      BittensorMetalScratch scratch,
                                      BittensorMetalMlDsa65PublicKey *out_public_key,
                                      BittensorMetalMlDsa65SecretKey *out_secret_key);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_mldsa65_compute_tr(const BittensorMetalMlDsa65PublicKey *public_key,
                                          BittensorMetalMlDsa65Tr *out_tr);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_mldsa65_compute_mu(const BittensorMetalMlDsa65Tr *tr,
                                          BittensorMetalSlice context,
                                          BittensorMetalSlice message,
                                          BittensorMetalMlDsa65Mu *out_mu);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_mldsa65_sign(const BittensorMetalMlDsa65SecretKey *secret_key,
                                    BittensorMetalSlice context,
                                    BittensorMetalSlice message,
                                    const BittensorMetalMlDsa65Randomness *randomness,
                                    BittensorMetalScratch scratch,
                                    BittensorMetalMlDsa65Signature *out_signature);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_mldsa65_sign_mu(const BittensorMetalMlDsa65SecretKey *secret_key,
                                       const BittensorMetalMlDsa65Mu *mu,
                                       const BittensorMetalMlDsa65Randomness *randomness,
                                       BittensorMetalScratch scratch,
                                       BittensorMetalMlDsa65Signature *out_signature);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_mldsa65_verify(const BittensorMetalMlDsa65PublicKey *public_key,
                                      BittensorMetalSlice context,
                                      BittensorMetalSlice message,
                                      const BittensorMetalMlDsa65Signature *signature,
                                      BittensorMetalScratch scratch);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_mldsa65_verify_mu(const BittensorMetalMlDsa65PublicKey *public_key,
                                         const BittensorMetalMlDsa65Mu *mu,
                                         const BittensorMetalMlDsa65Signature *signature,
                                         BittensorMetalScratch scratch);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_crypto_falcon512_keygen_scratch_len(void);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_crypto_falcon512_keygen_scratch_align(void);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_crypto_falcon512_sign_scratch_len(void);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_crypto_falcon512_sign_scratch_align(void);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_crypto_falcon512_verify_scratch_len(void);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_crypto_falcon512_verify_scratch_align(void);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_falcon512_keygen(const BittensorMetalFalconSeed *seed,
                                        BittensorMetalScratch scratch,
                                        BittensorMetalFalcon512PublicKey *out_public_key,
                                        BittensorMetalFalcon512SecretKey *out_secret_key);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_falcon512_public_key(const BittensorMetalFalcon512SecretKey *secret_key,
                                            BittensorMetalScratch scratch,
                                            BittensorMetalFalcon512PublicKey *out_public_key);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_falcon512_sign(const BittensorMetalFalcon512SecretKey *secret_key,
                                      BittensorMetalSlice message,
                                      BittensorMetalSlice entropy,
                                      BittensorMetalScratch scratch,
                                      BittensorMetalFalcon512Signature *out_signature);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_falcon512_verify(const BittensorMetalFalcon512PublicKey *public_key,
                                        BittensorMetalSlice message,
                                        const BittensorMetalFalcon512Signature *signature,
                                        BittensorMetalScratch scratch);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_crypto_falcon1024_keygen_scratch_len(void);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_crypto_falcon1024_keygen_scratch_align(void);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_crypto_falcon1024_sign_scratch_len(void);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_crypto_falcon1024_sign_scratch_align(void);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_crypto_falcon1024_verify_scratch_len(void);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_crypto_falcon1024_verify_scratch_align(void);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_falcon1024_keygen(const BittensorMetalFalconSeed *seed,
                                         BittensorMetalScratch scratch,
                                         BittensorMetalFalcon1024PublicKey *out_public_key,
                                         BittensorMetalFalcon1024SecretKey *out_secret_key);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_falcon1024_public_key(const BittensorMetalFalcon1024SecretKey *secret_key,
                                             BittensorMetalScratch scratch,
                                             BittensorMetalFalcon1024PublicKey *out_public_key);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_falcon1024_sign(const BittensorMetalFalcon1024SecretKey *secret_key,
                                       BittensorMetalSlice message,
                                       BittensorMetalSlice entropy,
                                       BittensorMetalScratch scratch,
                                       BittensorMetalFalcon1024Signature *out_signature);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_crypto_falcon1024_verify(const BittensorMetalFalcon1024PublicKey *public_key,
                                         BittensorMetalSlice message,
                                         const BittensorMetalFalcon1024Signature *signature,
                                         BittensorMetalScratch scratch);

#define BITTENSOR_METAL_TIMELOCK_PUBLIC_KEY_BYTES 96u
#define BITTENSOR_METAL_TIMELOCK_SIGNATURE_BYTES 48u
#define BITTENSOR_METAL_TIMELOCK_RANDOMNESS_BYTES 32u
#define BITTENSOR_METAL_TIMELOCK_SCALAR_BYTES 32u
#define BITTENSOR_METAL_TIMELOCK_AES_KEY_BYTES 32u
#define BITTENSOR_METAL_TIMELOCK_NONCE_BYTES 12u
#define BITTENSOR_METAL_TIMELOCK_QUICKNET_GENESIS_TIME UINT64_C(1692803367)
#define BITTENSOR_METAL_TIMELOCK_QUICKNET_PERIOD UINT64_C(3)
#define BITTENSOR_METAL_TIMELOCK_QUICKNET_PUBLIC_KEY_HEX                                           \
  "83cf0f2896adee7eb8b5f01fcad3912212c437e0073e911fb90022d3e760183c8c4b450b6a0a6c3ac6"             \
  "a5776a2d1064510d1fec758c921cc22b0e17e63aaf4bcb5ed66304de9cf809bd274ca73bab4af5a6e9"             \
  "c76a4bc09e76eae8991ef5ece45a"

typedef struct BittensorMetalDrandPublicKey {
  uint8_t bytes[BITTENSOR_METAL_TIMELOCK_PUBLIC_KEY_BYTES];
} BittensorMetalDrandPublicKey;

typedef struct BittensorMetalDrandSignature {
  uint8_t bytes[BITTENSOR_METAL_TIMELOCK_SIGNATURE_BYTES];
} BittensorMetalDrandSignature;

typedef struct BittensorMetalDrandRandomness {
  uint8_t bytes[BITTENSOR_METAL_TIMELOCK_RANDOMNESS_BYTES];
} BittensorMetalDrandRandomness;

typedef struct BittensorMetalDrandPulse {
  BittensorMetalDrandPublicKey public_key;
  BittensorMetalDrandSignature signature;
  uint64_t round;
  BittensorMetalDrandRandomness randomness;
} BittensorMetalDrandPulse;

typedef struct BittensorMetalNetUid {
  uint16_t value;
} BittensorMetalNetUid;

typedef struct BittensorMetalUid {
  uint16_t value;
} BittensorMetalUid;

typedef struct BittensorMetalWeight {
  uint16_t value;
} BittensorMetalWeight;

typedef struct BittensorMetalUidSlice {
  const BittensorMetalUid *ptr;
  size_t len;
} BittensorMetalUidSlice;

typedef struct BittensorMetalUidMutSlice {
  BittensorMetalUid *ptr;
  size_t len;
} BittensorMetalUidMutSlice;

typedef struct BittensorMetalWeightSlice {
  const BittensorMetalWeight *ptr;
  size_t len;
} BittensorMetalWeightSlice;

typedef struct BittensorMetalWeightMutSlice {
  BittensorMetalWeight *ptr;
  size_t len;
} BittensorMetalWeightMutSlice;

/** Timelock sealing secrets.
 *
 *  `scalar_le` and `aes_key` must be unpredictable. The little-endian scalar
 *  is reduced modulo the BLS12-381 subgroup order; a zero result returns
 *  `BITTENSOR_METAL_STATUS_TIMELOCK_INVALID_SCALAR`. All-zero `aes_key`
 *  returns `BITTENSOR_METAL_STATUS_INVALID_ARGUMENT`.
 *  `nonce` need only be unique for a given `aes_key`. Securely erase all members
 *  after use. */
typedef struct BittensorMetalTimelockEncryptionEntropy {
  uint8_t scalar_le[BITTENSOR_METAL_TIMELOCK_SCALAR_BYTES];
  uint8_t aes_key[BITTENSOR_METAL_TIMELOCK_AES_KEY_BYTES];
  uint8_t nonce[BITTENSOR_METAL_TIMELOCK_NONCE_BYTES];
} BittensorMetalTimelockEncryptionEntropy;

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t bittensor_metal_timelock_scratch_len(void);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_timelock_scratch_align(void);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_timelock_decrypt_scratch_len(void);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_timelock_decrypt_scratch_align(void);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_timelock_pulse_scratch_len(void);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_timelock_pulse_scratch_align(void);

/** Return the first Quicknet round published at or after a unix timestamp. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_timelock_round_derive(uint64_t unix_seconds, uint64_t *out_round);

/** Return the unix timestamp at which a Quicknet round is published. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_timelock_round_time_derive(uint64_t round, uint64_t *out_unix_seconds);

/** @param scratch `bittensor_metal_timelock_pulse_scratch_len()` bytes aligned to
 * `bittensor_metal_timelock_pulse_scratch_align()`.
 */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_timelock_pulse_verify(const BittensorMetalDrandPublicKey *public_key,
                                      const BittensorMetalDrandSignature *signature,
                                      uint64_t round,
                                      const BittensorMetalDrandRandomness *randomness,
                                      BittensorMetalScratch scratch);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_timelock_weights_payload_encode(const BittensorMetalAccountId32 *hotkey,
                                                BittensorMetalUidSlice uids,
                                                BittensorMetalWeightSlice values,
                                                uint64_t version_key,
                                                BittensorMetalMutSlice out,
                                                size_t *out_written);
/** On success, `*out_hotkey` borrows unchanged `payload`, or is NULL for legacy format.
 *  OUTPUT_TOO_SMALL reports required UID/value counts through `out_uid_count`
 *  and `out_value_count`; other outputs remain unchanged. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_timelock_weights_payload_decode(
    BittensorMetalSlice payload,
    const BittensorMetalAccountId32 **out_hotkey,
    BittensorMetalUidMutSlice out_uids,
    BittensorMetalWeightMutSlice out_values,
    size_t *out_uid_count,
    size_t *out_value_count,
    uint64_t *out_version_key);

/** @param scratch `bittensor_metal_timelock_scratch_len()` bytes aligned to
 * `bittensor_metal_timelock_scratch_align()`.
 */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_timelock_encrypt(const BittensorMetalDrandPublicKey *public_key,
                                 BittensorMetalSlice plaintext,
                                 uint64_t round,
                                 const BittensorMetalTimelockEncryptionEntropy *entropy,
                                 BittensorMetalScratch scratch,
                                 BittensorMetalMutSlice out,
                                 size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_timelock_ciphertext_size(size_t plaintext_length, size_t *out_required);
/** Decrypts AES_GCM_ ciphertext; ignores bytes following its envelope or AES body.
 * out_written reports plaintext bytes, not consumed ciphertext bytes.
 * @param scratch `bittensor_metal_timelock_decrypt_scratch_len()` bytes aligned
 * to `bittensor_metal_timelock_decrypt_scratch_align()`.
 */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_timelock_decrypt(const BittensorMetalDrandPulse *pulse,
                                 BittensorMetalSlice encoded_ciphertext,
                                 BittensorMetalScratch scratch,
                                 BittensorMetalMutSlice out,
                                 size_t *out_written);

#define BITTENSOR_METAL_SHIELD_ENCAPSULATION_KEY_BYTES 1184u
#define BITTENSOR_METAL_SHIELD_DECAPSULATION_KEY_BYTES 2400u
#define BITTENSOR_METAL_SHIELD_NONCE_BYTES 24u
#define BITTENSOR_METAL_SHIELD_SEED_BYTES 32u
#define BITTENSOR_METAL_SHIELD_MAX_CIPHERTEXT_BYTES 32768u
#define BITTENSOR_METAL_SHIELD_MAX_CALL_BYTES 8192u

typedef uint32_t BittensorMetalShieldAuthorizationMode;
#define BITTENSOR_METAL_SHIELD_AUTHORIZATION_CLASSICAL_ED25519 0u
#define BITTENSOR_METAL_SHIELD_AUTHORIZATION_CLASSICAL_SR25519 1u
#define BITTENSOR_METAL_SHIELD_AUTHORIZATION_CLASSICAL_ECDSA 2u
#define BITTENSOR_METAL_SHIELD_AUTHORIZATION_HASHED_SR25519 3u
#define BITTENSOR_METAL_SHIELD_AUTHORIZATION_HASHED_ED25519 4u
#define BITTENSOR_METAL_SHIELD_AUTHORIZATION_MLDSA65_ROTATING 5u
#define BITTENSOR_METAL_SHIELD_AUTHORIZATION_MLDSA65_FIXED 6u
#define BITTENSOR_METAL_SHIELD_AUTHORIZATION_FALCON512_ROTATING 7u
#define BITTENSOR_METAL_SHIELD_AUTHORIZATION_FALCON512_FIXED 8u
#define BITTENSOR_METAL_SHIELD_AUTHORIZATION_FALCON1024_ROTATING 9u
#define BITTENSOR_METAL_SHIELD_AUTHORIZATION_FALCON1024_FIXED 10u

typedef struct BittensorMetalShieldTransactionBoundsInput {
  size_t inner_extension_len;
  size_t inner_call_len;
  size_t outer_extension_len;
  BittensorMetalShieldAuthorizationMode inner_mode;
  BittensorMetalShieldAuthorizationMode outer_mode;
} BittensorMetalShieldTransactionBoundsInput;

typedef struct BittensorMetalShieldTransactionBounds {
  size_t inner_extrinsic;
  size_t outer_call;
  size_t final_extrinsic;
} BittensorMetalShieldTransactionBounds;

typedef struct BittensorMetalShieldTransactionAuthority {
  uint64_t generation;
  uint32_t nonce;
  BittensorMetalShieldAuthorizationMode mode;
  BittensorMetalAccountId32 account;
  uint8_t current_commitment[64];
  uint8_t next_commitment[64];
} BittensorMetalShieldTransactionAuthority;

typedef struct BittensorMetalShieldEncapsulationKey {
  uint8_t bytes[BITTENSOR_METAL_SHIELD_ENCAPSULATION_KEY_BYTES];
} BittensorMetalShieldEncapsulationKey;

/** Secret ML-KEM decapsulation key; securely erase it after use. */
typedef struct BittensorMetalShieldDecapsulationKey {
  uint8_t bytes[BITTENSOR_METAL_SHIELD_DECAPSULATION_KEY_BYTES];
} BittensorMetalShieldDecapsulationKey;

/** ML-KEM key-generation seeds; `d` and `z` must be independent and unpredictable. */
typedef struct BittensorMetalShieldKeygenSeed {
  uint8_t d[BITTENSOR_METAL_SHIELD_SEED_BYTES];
  uint8_t z[BITTENSOR_METAL_SHIELD_SEED_BYTES];
} BittensorMetalShieldKeygenSeed;

/** Shield sealing inputs.
 *
 *  `m` is ML-KEM encapsulation randomness and must be unpredictable. `nonce`
 *  need only be unique for a given encapsulation key. */
typedef struct BittensorMetalShieldEncryptSeed {
  uint8_t m[BITTENSOR_METAL_SHIELD_SEED_BYTES];
  uint8_t nonce[BITTENSOR_METAL_SHIELD_NONCE_BYTES];
} BittensorMetalShieldEncryptSeed;

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t bittensor_metal_shield_scratch_len(void);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t bittensor_metal_shield_scratch_align(void);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_shield_ciphertext_max_bytes(void);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t bittensor_metal_shield_call_max_bytes(void);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_bounds_for(
    const BittensorMetalShieldTransactionBoundsInput *input,
    BittensorMetalShieldTransactionBounds *out_bounds);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_validate_successor_authority(
    const BittensorMetalShieldTransactionAuthority *outer,
    const BittensorMetalShieldTransactionAuthority *inner,
    BittensorMetalBool *out_same_account);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_encapsulation_key_validate(
    const BittensorMetalShieldEncapsulationKey *encapsulation_key,
    BittensorMetalScratch scratch);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_decapsulation_key_validate(
    const BittensorMetalShieldDecapsulationKey *decapsulation_key,
    BittensorMetalScratch scratch);
/** Derive ML-KEM-768 encapsulation and decapsulation keys from a FIPS 203
 *  key-generation seed. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_keygen(const BittensorMetalShieldKeygenSeed *seed,
                              BittensorMetalScratch scratch,
                              BittensorMetalShieldEncapsulationKey *out_encapsulation_key,
                              BittensorMetalShieldDecapsulationKey *out_decapsulation_key);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_ciphertext_size(size_t plaintext_length, size_t *out_required);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_encrypt(const BittensorMetalShieldEncapsulationKey *encapsulation_key,
                               BittensorMetalSlice plaintext,
                               const BittensorMetalShieldEncryptSeed *seed,
                               BittensorMetalScratch scratch,
                               BittensorMetalMutSlice out,
                               size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_unshield(const BittensorMetalShieldDecapsulationKey *decapsulation_key,
                                BittensorMetalSlice encoded_ciphertext,
                                BittensorMetalScratch scratch,
                                BittensorMetalMutSlice out,
                                size_t *out_written);

#define BITTENSOR_METAL_METADATA_HASH_BYTES 32u
#define BITTENSOR_METAL_SUBTENSOR_CALL_PREIMAGE_RELATION_BYTES 16u
#define BITTENSOR_METAL_SUBTENSOR_CALL_PREIMAGE_RELATION_ALIGNMENT 8u
#if defined(__cplusplus)
#define BITTENSOR_METAL_SUBTENSOR_VERSIONED_ORDER_ALIGNMENT alignof(uint64_t)
#elif defined(__STDC_VERSION__) && __STDC_VERSION__ >= 201112L
#define BITTENSOR_METAL_SUBTENSOR_VERSIONED_ORDER_ALIGNMENT _Alignof(uint64_t)
#elif defined(_MSC_VER)
#define BITTENSOR_METAL_SUBTENSOR_VERSIONED_ORDER_ALIGNMENT __alignof(uint64_t)
#elif defined(__GNUC__) || defined(__clang__)
#define BITTENSOR_METAL_SUBTENSOR_VERSIONED_ORDER_ALIGNMENT __alignof__(uint64_t)
#else
#error "Bittensor Metal requires compiler alignment support"
#endif
#define BITTENSOR_METAL_SUBTENSOR_VERSIONED_ORDER_BYTES \
  (sizeof(void *) == 8u ? 144u : \
   (BITTENSOR_METAL_SUBTENSOR_VERSIONED_ORDER_ALIGNMENT == 8u ? 96u : 92u))

#define BITTENSOR_METAL_VALUE_KIND_COMPOSITE 0u
#define BITTENSOR_METAL_VALUE_KIND_VARIANT 1u
#define BITTENSOR_METAL_VALUE_KIND_SEQUENCE 2u
#define BITTENSOR_METAL_VALUE_KIND_ARRAY 3u
#define BITTENSOR_METAL_VALUE_KIND_TUPLE 4u
#define BITTENSOR_METAL_VALUE_KIND_PRIMITIVE 5u
#define BITTENSOR_METAL_VALUE_KIND_COMPACT 6u
#define BITTENSOR_METAL_VALUE_KIND_BIT_SEQUENCE 7u

#define BITTENSOR_METAL_PRIMITIVE_KIND_BOOL 0u
#define BITTENSOR_METAL_PRIMITIVE_KIND_STRING 1u
#define BITTENSOR_METAL_PRIMITIVE_KIND_U8 2u
#define BITTENSOR_METAL_PRIMITIVE_KIND_U16 3u
#define BITTENSOR_METAL_PRIMITIVE_KIND_U32 4u
#define BITTENSOR_METAL_PRIMITIVE_KIND_U64 5u
#define BITTENSOR_METAL_PRIMITIVE_KIND_U128 6u
#define BITTENSOR_METAL_PRIMITIVE_KIND_U256 7u
#define BITTENSOR_METAL_PRIMITIVE_KIND_I8 8u
#define BITTENSOR_METAL_PRIMITIVE_KIND_I16 9u
#define BITTENSOR_METAL_PRIMITIVE_KIND_I32 10u
#define BITTENSOR_METAL_PRIMITIVE_KIND_I64 11u
#define BITTENSOR_METAL_PRIMITIVE_KIND_I128 12u
#define BITTENSOR_METAL_PRIMITIVE_KIND_I256 13u
#define BITTENSOR_METAL_PRIMITIVE_KIND_CHAR 14u

typedef uint8_t BittensorMetalValueKind;
typedef uint8_t BittensorMetalPrimitiveKind;
typedef uint8_t BittensorMetalCompactKind;

#define BITTENSOR_METAL_COMPACT_KIND_UNIT 0u
#define BITTENSOR_METAL_COMPACT_KIND_U8 1u
#define BITTENSOR_METAL_COMPACT_KIND_U16 2u
#define BITTENSOR_METAL_COMPACT_KIND_U32 3u
#define BITTENSOR_METAL_COMPACT_KIND_U64 4u
#define BITTENSOR_METAL_COMPACT_KIND_U128 5u

typedef uint8_t BittensorMetalBitStore;
typedef uint8_t BittensorMetalBitOrder;

#define BITTENSOR_METAL_BIT_STORE_U8 8u
#define BITTENSOR_METAL_BIT_STORE_U16 16u
#define BITTENSOR_METAL_BIT_STORE_U32 32u
#define BITTENSOR_METAL_BIT_STORE_U64 64u
#define BITTENSOR_METAL_BIT_ORDER_LSB0 0u
#define BITTENSOR_METAL_BIT_ORDER_MSB0 1u

/** Validated storage width in bits and logical order within each storage word. */
typedef struct BittensorMetalBitSequenceFormat {
  BittensorMetalBitStore store;
  BittensorMetalBitOrder order;
} BittensorMetalBitSequenceFormat;

/** Complete borrowed storage for exactly `bit_len` logical bits.
 *  `BittensorMetalValueNode.bit_sequence_format` supplies width W and order when
 *  the value kind is BIT_SEQUENCE. Each W-bit storage word is little-endian.
 *  Logical index i selects word i/W and position p=i%W. Its numeric bit j is
 *  p for LSB0, or W-1-p for MSB0. Read byte (i/W)*(W/8)+j/8, bit j%8.
 *  Storage contains ceil(bit_len/W) complete words; unused final-word bits are
 *  validated zero padding. Empty values retain their format and borrow zero
 *  bytes. TypeIds describe the metadata definitions; format is already resolved.
 */
typedef struct BittensorMetalBitSequence {
  uint32_t bit_store_type;
  uint32_t bit_order_type;
  uint32_t bit_len;
  BittensorMetalSlice bytes;
} BittensorMetalBitSequence;

typedef struct BittensorMetalBitSequenceInput {
  uint32_t bit_len;
  BittensorMetalSlice bytes;
} BittensorMetalBitSequenceInput;

/** Decoded primitive payload selected by `BittensorMetalPrimitiveKind`. */
typedef union BittensorMetalPrimitive {
  BittensorMetalBool boolean;
  BittensorMetalSlice string;
  uint8_t u8;
  uint16_t u16;
  uint32_t u32;
  uint64_t u64;
  uint8_t u128[BITTENSOR_METAL_SCALE_U128_BYTES];
  uint8_t u256[BITTENSOR_METAL_SCALE_U256_BYTES];
  int8_t i8;
  int16_t i16;
  int32_t i32;
  int64_t i64;
  uint8_t i128[BITTENSOR_METAL_SCALE_U128_BYTES];
  uint8_t i256[BITTENSOR_METAL_SCALE_U256_BYTES];
  uint32_t character;
  BittensorMetalBitSequence bit_sequence;
} BittensorMetalPrimitive;

/** Read-only metadata handle backed by caller-owned encoded bytes and workspace.
 *  The handle is address-bound after initialization and must not be copied or moved.
 */
typedef struct BittensorMetalMetadata BittensorMetalMetadata;
typedef struct BittensorMetalMetadataProofTransaction BittensorMetalMetadataProofTransaction;
typedef struct BittensorMetalMetadataProofValueCursor BittensorMetalMetadataProofValueCursor;
typedef struct BittensorMetalSubtensorSigningTransaction BittensorMetalSubtensorSigningTransaction;
typedef struct BittensorMetalShieldTransaction BittensorMetalShieldTransaction;
typedef struct BittensorMetalShieldEncryptedTransaction BittensorMetalShieldEncryptedTransaction;

typedef struct BittensorMetalShieldOuterTransactionInput {
  BittensorMetalSlice extension;
  BittensorMetalSlice implicit;
  BittensorMetalSlice encoded_header;
  BittensorMetalSliceSlice state_proof_nodes;
  BittensorMetalAccountId32 account;
} BittensorMetalShieldOuterTransactionInput;

typedef struct BittensorMetalShieldTransactionMeasurement {
  /** Exact retained workspace extent; transient scratch is separate. */
  size_t workspace;
  /** Sufficient bound for every supported inner/outer signature scheme,
   *  including SCALE extrinsic framing and excluding transport framing.
   */
  size_t final_extrinsic_max;
} BittensorMetalShieldTransactionMeasurement;

typedef struct BittensorMetalSubtensorVersionedOrder BittensorMetalSubtensorVersionedOrder;


typedef struct BittensorMetalMetadataProofTransactionExtensionCursor {
  BITTENSOR_METAL_ALIGN(8) uint8_t storage[16];
} BittensorMetalMetadataProofTransactionExtensionCursor;

typedef struct BittensorMetalMetadataProofTransactionExtrinsicMetadata {
  uint32_t address_type_id;
  uint32_t call_type_id;
  uint32_t signature_type_id;
  size_t extension_count;
  uint8_t version;
} BittensorMetalMetadataProofTransactionExtrinsicMetadata;

typedef struct BittensorMetalMetadataProofTransactionExtension {
  BittensorMetalSlice identifier;
  BittensorMetalSlice extension;
  BittensorMetalSlice implicit;
  uint32_t extension_type_id;
  uint32_t implicit_type_id;
} BittensorMetalMetadataProofTransactionExtension;

typedef struct BittensorMetalMetadataCall {
  BittensorMetalSlice pallet_name;
  BittensorMetalSlice call_name;
} BittensorMetalMetadataCall;

typedef struct BittensorMetalMetadataStorageEntry {
  BittensorMetalSlice pallet_name;
  BittensorMetalSlice entry_name;
} BittensorMetalMetadataStorageEntry;

typedef struct BittensorMetalMetadataConstant {
  BittensorMetalSlice pallet_name;
  BittensorMetalSlice constant_name;
} BittensorMetalMetadataConstant;

typedef struct BittensorMetalMetadataRuntimeApiMethod {
  BittensorMetalSlice api_name;
  BittensorMetalSlice method_name;
} BittensorMetalMetadataRuntimeApiMethod;

typedef struct BittensorMetalMetadataViewFunction {
  BittensorMetalSlice pallet_name;
  BittensorMetalSlice function_name;
} BittensorMetalMetadataViewFunction;

/** Caller-owned copyable state for walking one encoded SCALE value. */
typedef struct BittensorMetalValueCursor {
  BITTENSOR_METAL_ALIGN(8) uint8_t storage[608];
} BittensorMetalValueCursor;

typedef struct BittensorMetalSubtensorCallPreimageValueCursor {
  BITTENSOR_METAL_ALIGN(8) uint8_t storage[600];
} BittensorMetalSubtensorCallPreimageValueCursor;

typedef struct BittensorMetalSubtensorVersionedOrderValueCursor {
  BITTENSOR_METAL_ALIGN(8) uint8_t storage[592];
} BittensorMetalSubtensorVersionedOrderValueCursor;

typedef struct BittensorMetalShieldTransactionValueCursor {
  BITTENSOR_METAL_ALIGN(8) uint8_t storage[600];
} BittensorMetalShieldTransactionValueCursor;

typedef struct BittensorMetalSubtensorCallPreimageTypePathCursor {
  BITTENSOR_METAL_ALIGN(8) uint8_t storage[24];
} BittensorMetalSubtensorCallPreimageTypePathCursor;

typedef struct BittensorMetalShieldTransactionTypePathCursor {
  BITTENSOR_METAL_ALIGN(8) uint8_t storage[24];
} BittensorMetalShieldTransactionTypePathCursor;

/** Caller-owned copyable state for constructing one encoded SCALE value. */
typedef struct BittensorMetalValueEncoderCursor {
  BITTENSOR_METAL_ALIGN(8) uint8_t storage[872];
} BittensorMetalValueEncoderCursor;

/** Caller-owned copyable state for walking one scale-info type path. */
typedef struct BittensorMetalTypePathCursor {
  BITTENSOR_METAL_ALIGN(8) uint8_t storage[24];
} BittensorMetalTypePathCursor;

/** Decoded SCALE value metadata and primitive payload. */
typedef struct BittensorMetalValueNode {
  uint32_t child_count;
  BittensorMetalValueKind kind;
  union {
    BittensorMetalPrimitiveKind primitive;
    BittensorMetalCompactKind compact_kind;
    uint8_t variant_index;
    /** Selected exactly when kind is BITTENSOR_METAL_VALUE_KIND_BIT_SEQUENCE. */
    BittensorMetalBitSequenceFormat bit_sequence_format;
  };
  union {
    BittensorMetalPrimitive primitive_value;
    uint8_t compact_le[BITTENSOR_METAL_SCALE_U128_BYTES];
  };
} BittensorMetalValueNode;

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
typedef struct BittensorMetalCursorNode {
  BittensorMetalValueNode value;
  BittensorMetalSlice encoded;
  BittensorMetalSlice field_name;
  BittensorMetalSlice type_name;
  BittensorMetalSlice variant_name;
  uint32_t type_id;
  uint8_t depth;
} BittensorMetalCursorNode;

typedef struct BittensorMetalCursorNodeMutSlice {
  BittensorMetalCursorNode *ptr;
  size_t len;
} BittensorMetalCursorNodeMutSlice;

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_metadata_workspace_align(void);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_metadata_proof_transaction_workspace_align(void);

/** Verify and bind an RFC-0078 proof and its exact transaction parts.
 *
 *  The returned transaction and values derived from it remain valid only while
 *  the handle, workspace, proof, call, extension, and implicit backings retain
 *  their addresses and contents. On insufficient workspace, only
 *  `out_required` changes and `out_transaction` may be null; the transaction
 *  output is required when construction can succeed.
 */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_transaction_init(
    BittensorMetalSlice proof,
    BittensorMetalSlice call,
    BittensorMetalSlice extension,
    BittensorMetalSlice implicit,
    BittensorMetalMutSlice workspace,
    size_t *out_required,
    BittensorMetalMetadataProofTransaction **out_transaction);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_transaction_digest(
    const BittensorMetalMetadataProofTransaction *transaction,
    BittensorMetalH256 *out_digest);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_transaction_spec_name(
    const BittensorMetalMetadataProofTransaction *transaction,
    BittensorMetalSlice *out_spec_name);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_transaction_spec_version(
    const BittensorMetalMetadataProofTransaction *transaction,
    uint32_t *out_spec_version);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_transaction_base58_prefix(
    const BittensorMetalMetadataProofTransaction *transaction,
    uint16_t *out_base58_prefix);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_transaction_decimals(
    const BittensorMetalMetadataProofTransaction *transaction,
    uint8_t *out_decimals);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_transaction_token_symbol(
    const BittensorMetalMetadataProofTransaction *transaction,
    BittensorMetalSlice *out_token_symbol);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_transaction_extrinsic_metadata(
    const BittensorMetalMetadataProofTransaction *transaction,
    BittensorMetalMetadataProofTransactionExtrinsicMetadata *out_extrinsic_metadata);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_transaction_call(
    const BittensorMetalMetadataProofTransaction *transaction,
    BittensorMetalSlice *out_call);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_transaction_extension(
    const BittensorMetalMetadataProofTransaction *transaction,
    BittensorMetalSlice *out_extension);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_transaction_implicit(
    const BittensorMetalMetadataProofTransaction *transaction,
    BittensorMetalSlice *out_implicit);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_transaction_extension_cursor_init(
    const BittensorMetalMetadataProofTransaction *transaction,
    BittensorMetalMetadataProofTransactionExtensionCursor *out_cursor);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_transaction_extension_cursor_next(
    BittensorMetalMetadataProofTransactionExtensionCursor *cursor,
    BittensorMetalMetadataProofTransactionExtension *out_extension,
    BittensorMetalBool *out_has_value);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_transaction_value_cursor_call_init(
    const BittensorMetalMetadataProofTransaction *transaction,
    BittensorMetalValueCursor *out_cursor);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_transaction_value_cursor_extension_init(
    const BittensorMetalMetadataProofTransaction *transaction,
    size_t extension_index,
    BittensorMetalValueCursor *out_cursor);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_transaction_value_cursor_implicit_init(
    const BittensorMetalMetadataProofTransaction *transaction,
    size_t extension_index,
    BittensorMetalValueCursor *out_cursor);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_transaction_type_path_cursor_type_init(
    const BittensorMetalMetadataProofTransaction *transaction,
    uint32_t type_id,
    BittensorMetalTypePathCursor *out_cursor);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_metadata_proof_value_workspace_align(void);

/** Verify and bind one typed RFC-0078 proof envelope and exact SCALE value.
 *
 *  The returned value remains valid only while its handle, workspace, envelope,
 *  and encoded-value backings retain their addresses and contents. The root is
 *  an authenticated RFC-0078 PerId, not a Metadata TypeId.
 *  On insufficient workspace, only `out_required` changes and `out_value` may
 *  be null; the value output is required when construction can succeed.
 */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_value_init(
    BittensorMetalSlice envelope,
    BittensorMetalSlice encoded_value,
    BittensorMetalMutSlice workspace,
    size_t *out_required,
    BittensorMetalMetadataProofValueCursor **out_value);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_value_digest(
    const BittensorMetalMetadataProofValueCursor *value,
    BittensorMetalH256 *out_digest);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_value_spec_name(
    const BittensorMetalMetadataProofValueCursor *value,
    BittensorMetalSlice *out_spec_name);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_value_spec_version(
    const BittensorMetalMetadataProofValueCursor *value,
    uint32_t *out_spec_version);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_value_base58_prefix(
    const BittensorMetalMetadataProofValueCursor *value,
    uint16_t *out_base58_prefix);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_value_decimals(
    const BittensorMetalMetadataProofValueCursor *value,
    uint8_t *out_decimals);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_value_token_symbol(
    const BittensorMetalMetadataProofValueCursor *value,
    BittensorMetalSlice *out_token_symbol);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_value_root_per_id(
    const BittensorMetalMetadataProofValueCursor *value,
    uint32_t *out_root_per_id);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_value_encoded(
    const BittensorMetalMetadataProofValueCursor *value,
    BittensorMetalSlice *out_encoded);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_value_cursor_init(
    const BittensorMetalMetadataProofValueCursor *value,
    BittensorMetalValueCursor *out_cursor);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_value_root_path_cursor_init(
    const BittensorMetalMetadataProofValueCursor *value,
    BittensorMetalTypePathCursor *out_cursor);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_value_type_path_cursor_type_init(
    const BittensorMetalMetadataProofValueCursor *value,
    uint32_t type_id,
    BittensorMetalTypePathCursor *out_cursor);
/** Size and initialize metadata that borrows `metadata_bytes` and `workspace`.
 *
 *  The handle and every cursor or slice derived from it remain valid only while
 *  both backing ranges remain unchanged. On insufficient workspace, among published
 *  outputs only `out_required` changes and `out_metadata` may be null; the Metadata output
 *  is required when construction can succeed.
 */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_init(BittensorMetalSlice metadata_bytes,
                              BittensorMetalMutSlice workspace,
                              size_t *out_required,
                              const BittensorMetalMetadata **out_metadata);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_ss58_prefix(const BittensorMetalMetadata *metadata, uint16_t *out_prefix);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_spec_version(const BittensorMetalMetadata *metadata,
                                      uint32_t *out_version);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_transaction_version(const BittensorMetalMetadata *metadata,
                                             uint32_t *out_version);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_call_type_id(const BittensorMetalMetadata *metadata,
                                      const BittensorMetalMetadataCall *call,
                                      uint32_t *out_type_id);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_storage_entry_type_id(const BittensorMetalMetadata *metadata,
                                               const BittensorMetalMetadataStorageEntry *entry,
                                               uint32_t *out_type_id);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_constant_type_id(const BittensorMetalMetadata *metadata,
                                          const BittensorMetalMetadataConstant *constant,
                                          uint32_t *out_type_id);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_runtime_api_method_type_id(
    const BittensorMetalMetadata *metadata,
    const BittensorMetalMetadataRuntimeApiMethod *method,
    uint32_t *out_type_id);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_pallet_error_type_id(const BittensorMetalMetadata *metadata,
                                              BittensorMetalSlice pallet_name,
                                              uint32_t *out_type_id);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_pallet_event_type_id(const BittensorMetalMetadata *metadata,
                                              BittensorMetalSlice pallet_name,
                                              uint32_t *out_type_id);
/** Return a variant name borrowed from the metadata's encoded backing bytes.
 *
 *  The slice lives as long as the metadata backing remains unchanged. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_variant_name(const BittensorMetalMetadata *metadata,
                                      uint32_t type_id,
                                      uint8_t variant_index,
                                      BittensorMetalSlice *out_name);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_variant_index(const BittensorMetalMetadata *metadata,
                                       uint32_t type_id,
                                       BittensorMetalSlice variant_name,
                                       uint8_t *out_variant_index);
/** Return a pallet name with the same backing lifetime and text contract as
 *  `bittensor_metal_metadata_variant_name`. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_pallet_name(const BittensorMetalMetadata *metadata,
                                     uint8_t pallet_index,
                                     BittensorMetalSlice *out_name);

/** Initialize a type-path cursor that borrows the metadata backing. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_type_path_cursor_type_init(const BittensorMetalMetadata *metadata,
                                                    uint32_t type_id,
                                                    BittensorMetalTypePathCursor *out_cursor);

/** Advance a type-path cursor and borrow its next authenticated segment.
 *
 *  `out_segment` retains the backing lifetime selected when the cursor was
 *  initialized from Metadata or a proof transaction.
 */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_type_path_cursor_next(BittensorMetalTypePathCursor *cursor,
                                               BittensorMetalSlice *out_segment,
                                               BittensorMetalBool *out_has_value);

/** Open a value cursor that borrows `encoded` and the metadata backing. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_value_cursor_type_init(const BittensorMetalMetadata *metadata,
                                                uint32_t type_id,
                                                BittensorMetalSlice encoded,
                                                BittensorMetalValueCursor *out_cursor);

/** Advance a Metadata- or proof-backed value cursor, returning node slices
 *  with `BittensorMetalCursorNode` lifetimes.
 *
 *  @param out_has_value Receives whether a node was produced. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_value_cursor_next(BittensorMetalValueCursor *cursor,
                                           BittensorMetalCursorNode *out_node,
                                           BittensorMetalBool *out_has_value);

/** Advance a value cursor by up to `scratch_nodes.len` nodes.
 *
 *  On success, the first `*out_written` scratch nodes contain decoded nodes
 *  with `BittensorMetalCursorNode` lifetimes. `*out_done` reports whether the
 *  encoded value is complete, including when the final node exactly fills the
 *  scratch sequence. The scratch sequence may be overwritten on any return;
 *  cursor state, `out_written`, and `out_done` change only on success.
 *
 *  @param scratch_nodes Nonempty reusable node scratch. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_value_cursor_next_many(
    BittensorMetalValueCursor *cursor,
    BittensorMetalCursorNodeMutSlice scratch_nodes,
    size_t *out_written,
    BittensorMetalBool *out_done);

/** @param out_skipped Receives whether unvisited children were discarded. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_value_cursor_skip(BittensorMetalValueCursor *cursor,
                                           BittensorMetalBool *out_skipped);

/** Initialize a value encoder that borrows the metadata backing. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_value_encoder_cursor_type_init(
    const BittensorMetalMetadata *metadata,
    uint32_t type_id,
    BittensorMetalMutSlice out,
    BittensorMetalValueEncoderCursor *out_cursor);
/** Finish the target selected at initialization after every field is complete.
 *  A null, zero-length retained output measures successfully and returns OK.
 *  Nonempty short output returns OUTPUT_TOO_SMALL; out_written receives its
 *  required length. out_error_field may be NULL; incomplete encoding returns
 *  RUNTIME_ENCODE_MISMATCH and writes its zero-based field ordinal, not a byte
 *  offset. Other returns preserve it.
 */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_value_encode(BittensorMetalValueEncoderCursor *cursor,
                                      size_t *out_written,
                                      uint32_t *out_error_field);
/** Fixed structural arity comes from retained Metadata; only a sequence takes its length. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_value_encoder_cursor_composite_push(
    BittensorMetalValueEncoderCursor *cursor,
    size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_value_encoder_cursor_variant_push(BittensorMetalValueEncoderCursor *cursor,
                                                           uint8_t variant_index,
                                                           size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_value_encoder_cursor_sequence_push(
    BittensorMetalValueEncoderCursor *cursor,
    size_t length,
    size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_value_encoder_cursor_array_push(BittensorMetalValueEncoderCursor *cursor,
                                                         size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_value_encoder_cursor_tuple_push(BittensorMetalValueEncoderCursor *cursor,
                                                         size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_value_encoder_cursor_primitive_push(
    BittensorMetalValueEncoderCursor *cursor,
    BittensorMetalPrimitiveKind primitive,
    const BittensorMetalPrimitive *value,
    size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_value_encoder_cursor_compact_push(
    BittensorMetalValueEncoderCursor *cursor,
    BittensorMetalCompactKind compact_kind,
    const uint8_t little_endian[BITTENSOR_METAL_SCALE_U128_BYTES],
    size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_value_encoder_cursor_bit_sequence_push(
    BittensorMetalValueEncoderCursor *cursor,
    const BittensorMetalBitSequenceInput *bit_sequence,
    size_t *out_written);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_value_encoder_cursor_encoded_push(BittensorMetalValueEncoderCursor *cursor,
                                                           BittensorMetalSlice encoded,
                                                           size_t *out_written);

/** Push one metadata-directed `[N]u8` value without one call per byte. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_value_encoder_cursor_bytes_push(BittensorMetalValueEncoderCursor *cursor,
                                                         BittensorMetalSlice raw,
                                                         size_t *out_written);

/** Return the scratch size shared by metadata hashing and proof encoding. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_encode_scratch_size(const BittensorMetalMetadata *metadata,
                                                   size_t *out_required);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus bittensor_metal_metadata_hash(
    const BittensorMetalMetadata *metadata,
    uint8_t decimals,
    BittensorMetalSlice token_symbol,
    BittensorMetalScratch scratch,
    uint8_t out_metadata_hash[BITTENSOR_METAL_METADATA_HASH_BYTES]);

/** Verify storage proof and borrow the matched value from a proof node.
 *
 *  `out_value` remains valid while every slice in `proof_nodes` remains
 *  unchanged. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_storage_proof_verify(const BittensorMetalH256 *state_root,
                                              BittensorMetalSlice key,
                                              BittensorMetalSliceSlice proof_nodes,
                                              BittensorMetalSlice *out_value);

#define BITTENSOR_METAL_EXTRINSIC_PART_ADDRESS 0u
#define BITTENSOR_METAL_EXTRINSIC_PART_SIGNATURE 1u
#define BITTENSOR_METAL_EXTRINSIC_PART_EXTENSION 2u
#define BITTENSOR_METAL_EXTRINSIC_PART_CALL 3u

typedef uint8_t BittensorMetalExtrinsicPartKind;

typedef struct BittensorMetalNetUidStorageIndex {
  uint16_t value;
} BittensorMetalNetUidStorageIndex;

#define BITTENSOR_METAL_RUNTIME_SIGNING_MESSAGE_MAX_BYTES 256u

/** Mortal transaction era; an absent RuntimeOptionalEra represents immortality. */
typedef struct BittensorMetalRuntimeEra {
  uint64_t period;
  uint64_t phase;
} BittensorMetalRuntimeEra;

typedef struct BittensorMetalRuntimeOptionalEra {
  BittensorMetalRuntimeEra value;
  BittensorMetalBool present;
} BittensorMetalRuntimeOptionalEra;

/** One bare-extrinsic component with two independent borrow lifetimes.
 *
 *  `encoded` borrows the extrinsic supplied to the cursor constructor.
 *  `extension_identifier` borrows the metadata handle's encoded bytes. Each
 *  remains valid only while its own backing range remains unchanged. */
typedef struct BittensorMetalExtrinsicPart {
  BittensorMetalSlice encoded;
  BittensorMetalSlice extension_identifier;
  uint32_t type_id;
  BittensorMetalExtrinsicPartKind kind;
} BittensorMetalExtrinsicPart;

/** Caller-owned copyable state for walking one bare or signed extrinsic. */
typedef struct BittensorMetalExtrinsicCursor {
  BITTENSOR_METAL_ALIGN(8) uint8_t storage[48];
} BittensorMetalExtrinsicCursor;

typedef struct BittensorMetalRuntimeTransactionExtension {
  BittensorMetalSlice identifier;
  BittensorMetalSlice extension;
  BittensorMetalSlice implicit;
} BittensorMetalRuntimeTransactionExtension;

typedef struct BittensorMetalRuntimeTransactionExtensionSlice {
  const BittensorMetalRuntimeTransactionExtension *ptr;
  size_t len;
} BittensorMetalRuntimeTransactionExtensionSlice;

/** Both spans are nonempty and remain immutable for the retained lifetime. */
typedef struct BittensorMetalSubtensorCallPreimageInput {
  BittensorMetalSlice envelope;
  BittensorMetalSlice call;
} BittensorMetalSubtensorCallPreimageInput;

/** Unordered distinct proof-bound RuntimeCalls. Missing preimages are valid;
 *  one input may satisfy multiple authenticated relationships with its hash. */
typedef struct BittensorMetalSubtensorCallPreimageInputSlice {
  const BittensorMetalSubtensorCallPreimageInput *ptr;
  size_t len;
} BittensorMetalSubtensorCallPreimageInputSlice;

typedef struct BittensorMetalSubtensorCallPreimageCursor {
  BITTENSOR_METAL_ALIGN(8) uint8_t storage[16];
} BittensorMetalSubtensorCallPreimageCursor;

/** Copyable relation retained by its originating SigningTransaction. */
typedef struct BittensorMetalSubtensorCallPreimageRelation {
  BITTENSOR_METAL_ALIGN(BITTENSOR_METAL_SUBTENSOR_CALL_PREIMAGE_RELATION_ALIGNMENT)
  uint8_t storage[BITTENSOR_METAL_SUBTENSOR_CALL_PREIMAGE_RELATION_BYTES];
} BittensorMetalSubtensorCallPreimageRelation;

typedef struct BittensorMetalSubtensorCallPreimageView {
  BittensorMetalSlice containing_call;
  BittensorMetalH256 call_hash;
  BittensorMetalBool has_preimage;
} BittensorMetalSubtensorCallPreimageView;

typedef uint8_t BittensorMetalSubtensorVersionedOrderSigningForm;
#define BITTENSOR_METAL_SUBTENSOR_VERSIONED_ORDER_SIGNING_FORM_RAW 0u
#define BITTENSOR_METAL_SUBTENSOR_VERSIONED_ORDER_SIGNING_FORM_WRAPPED 1u
#define BITTENSOR_METAL_SUBTENSOR_VERSIONED_ORDER_SIGNING_FORM_READABLE 2u

/** Bind a proof value to a Subtensor VersionedOrder, signer, and signing form.
 *  The resulting order is address-bound and borrows the proof value for its
 *  lifetime; keep both at their original addresses and contents. Downstream
 *  payload, message, and terminal operations use the retained form. Success
 *  transfers signing ownership; review remains available until terminal success.
 *  Workspace must have the published size and alignment.
 *  Root netuid zero returns SUBTENSOR_INVALID_NETUID without transferring ownership.
 */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_versioned_order_init(
    BittensorMetalMetadataProofValueCursor *value,
    const BittensorMetalAccountId32 *expected_signer,
    BittensorMetalSubtensorVersionedOrderSigningForm form,
    BittensorMetalMutSlice workspace,
    BittensorMetalSubtensorVersionedOrder **out_order);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_versioned_order_signing_payload_encode(
    const BittensorMetalSubtensorVersionedOrder *order,
    BittensorMetalMutSlice out,
    size_t *out_written);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_versioned_order_signing_message_encode(
    const BittensorMetalSubtensorVersionedOrder *order,
    BittensorMetalMutSlice out,
    size_t *out_written);

#define BITTENSOR_METAL_SUBTENSOR_VERSIONED_ORDER_MULTISIGNATURE_ENCODED_BYTES 65u

/** Verify the retained signing message and encode its MultiSignature.
 *  Output may replace consumed envelope/order bytes, but cannot overlap either
 *  retained workspace or the signature. Failure changes neither output nor
 *  ownership.
 *  Success consumes the order and proof value, including copied review cursors.
 */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_versioned_order_multisignature_ed25519_encode(
    BittensorMetalSubtensorVersionedOrder *order,
    const BittensorMetalEd25519Signature *signature,
    uint8_t out[BITTENSOR_METAL_SUBTENSOR_VERSIONED_ORDER_MULTISIGNATURE_ENCODED_BYTES]);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_versioned_order_multisignature_sr25519_encode(
    BittensorMetalSubtensorVersionedOrder *order,
    const BittensorMetalSr25519Signature *signature,
    uint8_t out[BITTENSOR_METAL_SUBTENSOR_VERSIONED_ORDER_MULTISIGNATURE_ENCODED_BYTES]);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_versioned_order_signing_form(
    const BittensorMetalSubtensorVersionedOrder *order,
    BittensorMetalSubtensorVersionedOrderSigningForm *out_form);

/** Open the original authenticated VersionedOrder for retained traversal. */

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_versioned_order_value_cursor_init(
    const BittensorMetalSubtensorVersionedOrder *order,
    BittensorMetalSubtensorVersionedOrderValueCursor *out_cursor);

/** Traverse a copyable cursor while its retained owner remains valid.
 * Value cursor operations follow the metadata next, next_many, and skip
 * publication contracts. Consumed owners return STATUS_CONSUMED. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_versioned_order_value_cursor_next(
    BittensorMetalSubtensorVersionedOrderValueCursor *cursor,
    BittensorMetalCursorNode *out_node,
    BittensorMetalBool *out_has_value);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_versioned_order_value_cursor_next_many(
    BittensorMetalSubtensorVersionedOrderValueCursor *cursor,
    BittensorMetalCursorNodeMutSlice scratch_nodes,
    size_t *out_written,
    BittensorMetalBool *out_done);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_versioned_order_value_cursor_skip(
    BittensorMetalSubtensorVersionedOrderValueCursor *cursor,
    BittensorMetalBool *out_skipped);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_versioned_order_authorized_order_id(
    const BittensorMetalMetadataProofValueCursor *value,
    const BittensorMetalAccountId32 *expected_signer,
    const BittensorMetalH256 *genesis_hash,
    BittensorMetalH256 *out_order_id);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_versioned_order_authorized_approval_commitment(
    const BittensorMetalMetadataProofValueCursor *value,
    const BittensorMetalAccountId32 *expected_signer,
    const BittensorMetalH256 *genesis_hash,
    uint8_t out_commitment[64]);

typedef struct BittensorMetalRuntimeEraInput {
  uint64_t period;
  uint64_t current;
} BittensorMetalRuntimeEraInput;

typedef struct BittensorMetalRuntimeEraBirth {
  uint64_t birth;
  uint64_t period;
} BittensorMetalRuntimeEraBirth;

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_subtensor_signing_transaction_workspace_align(void);

typedef struct BittensorMetalSubtensorSigningTransactionMeasurement {
  size_t workspace;
  size_t scratch;
  size_t signed_extrinsic_ed25519;
  size_t signed_extrinsic_sr25519;
  size_t signed_extrinsic_ecdsa;
} BittensorMetalSubtensorSigningTransactionMeasurement;

typedef uint8_t BittensorMetalSubtensorSigningTransactionMortalityKind;
#define BITTENSOR_METAL_SUBTENSOR_SIGNING_TRANSACTION_MORTALITY_IMMORTAL 0u
#define BITTENSOR_METAL_SUBTENSOR_SIGNING_TRANSACTION_MORTALITY_MORTAL 1u

typedef struct BittensorMetalSubtensorSigningTransactionMortalityView {
  BittensorMetalSubtensorSigningTransactionMortalityKind kind;
  struct {
    BittensorMetalSlice encoded_header;
    BittensorMetalSlice encoded_digest;
    BittensorMetalH256 block_hash;
    BittensorMetalH256 parent_hash;
    BittensorMetalH256 state_root;
    BittensorMetalH256 extrinsics_root;
    uint64_t number;
    uint64_t period;
    uint64_t death_exclusive;
  } mortal;
} BittensorMetalSubtensorSigningTransactionMortalityView;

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
typedef struct BittensorMetalSubtensorSigningTransactionInput {
  BittensorMetalAccountId32 account;
  BittensorMetalSlice encoded_header;
  BittensorMetalSliceSlice last_runtime_upgrade_proof_nodes;
  BittensorMetalSubtensorCallPreimageInputSlice preimage_calls;
} BittensorMetalSubtensorSigningTransactionInput;

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_signing_transaction_init(
    BittensorMetalMetadataProofTransaction *transaction,
    const BittensorMetalSubtensorSigningTransactionInput *input,
    BittensorMetalScratch proof_scratch,
    BittensorMetalMutSlice workspace,
    BittensorMetalSubtensorSigningTransactionMeasurement *out_measurement,
    BittensorMetalSubtensorSigningTransaction **out_signing_transaction);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_signing_transaction_mortality_view(
    const BittensorMetalSubtensorSigningTransaction *transaction,
    BittensorMetalSubtensorSigningTransactionMortalityView *out_mortality);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_signing_transaction_account(
    const BittensorMetalSubtensorSigningTransaction *transaction,
    BittensorMetalAccountId32 *out_account);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_signing_transaction_signing_message_encode(
    const BittensorMetalSubtensorSigningTransaction *transaction,
    BittensorMetalMutSlice out,
    size_t *out_written);

/** Verify a signature for the retained account, encode in place, and consume.
 *  Output may replace consumed mortal-header, preimage-envelope and call bytes.
 *  It must not overlap either retained workspace, the signature or result carrier. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_signing_transaction_signed_extrinsic_ed25519_in_place_encode(
    BittensorMetalSubtensorSigningTransaction *transaction,
    const BittensorMetalEd25519Signature *signature,
    BittensorMetalMutSlice out,
    size_t *out_written);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_signing_transaction_signed_extrinsic_sr25519_in_place_encode(
    BittensorMetalSubtensorSigningTransaction *transaction,
    const BittensorMetalSr25519Signature *signature,
    BittensorMetalMutSlice out,
    size_t *out_written);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_signing_transaction_signed_extrinsic_ecdsa_in_place_encode(
    BittensorMetalSubtensorSigningTransaction *transaction,
    const BittensorMetalEcdsaSignature *signature,
    BittensorMetalMutSlice out,
    size_t *out_written);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_signing_transaction_call_preimage_cursor_init(
    const BittensorMetalSubtensorSigningTransaction *transaction,
    BittensorMetalSubtensorCallPreimageCursor *out_cursor);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_call_preimage_cursor_next(
    BittensorMetalSubtensorCallPreimageCursor *cursor,
    BittensorMetalSubtensorCallPreimageRelation *out_relation,
    BittensorMetalBool *out_has_value);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_call_preimage_relation_view(
    const BittensorMetalSubtensorCallPreimageRelation *relation,
    BittensorMetalSubtensorCallPreimageView *out_view);

/** Open the authenticated RuntimeCall containing the `call_hash` field. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_call_preimage_relation_containing_call_value_cursor_init(
    const BittensorMetalSubtensorCallPreimageRelation *relation,
    BittensorMetalSubtensorCallPreimageValueCursor *out_cursor);

/** Open a present preimage; absence returns INVALID_ARGUMENT without changing
 *  the output. Presence is reported by the relation view. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_call_preimage_relation_preimage_call_value_cursor_init(
    const BittensorMetalSubtensorCallPreimageRelation *relation,
    BittensorMetalSubtensorCallPreimageValueCursor *out_cursor);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_call_preimage_relation_containing_call_type_path_cursor_type_init(
    const BittensorMetalSubtensorCallPreimageRelation *relation,
    uint32_t type_id,
    BittensorMetalSubtensorCallPreimageTypePathCursor *out_cursor);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_call_preimage_relation_preimage_call_type_path_cursor_type_init(
    const BittensorMetalSubtensorCallPreimageRelation *relation,
    uint32_t type_id,
    BittensorMetalSubtensorCallPreimageTypePathCursor *out_cursor);

/** Traverse a copyable cursor while its retained owner remains valid.
 * Value cursor operations follow the metadata next, next_many, and skip
 * publication contracts. Consumed owners return STATUS_CONSUMED. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_call_preimage_value_cursor_next(
    BittensorMetalSubtensorCallPreimageValueCursor *cursor,
    BittensorMetalCursorNode *out_node,
    BittensorMetalBool *out_has_value);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_call_preimage_value_cursor_next_many(
    BittensorMetalSubtensorCallPreimageValueCursor *cursor,
    BittensorMetalCursorNodeMutSlice scratch_nodes,
    size_t *out_written,
    BittensorMetalBool *out_done);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_call_preimage_value_cursor_skip(
    BittensorMetalSubtensorCallPreimageValueCursor *cursor,
    BittensorMetalBool *out_skipped);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_call_preimage_type_path_cursor_next(
    BittensorMetalSubtensorCallPreimageTypePathCursor *cursor,
    BittensorMetalSlice *out_segment,
    BittensorMetalBool *out_has_value);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_shield_transaction_workspace_align(void);

/** Bind the reviewed inner transaction to an authenticated Shield outer transaction.
 *
 *  Borrows the inner SigningTransaction, outer extension and implicit bytes,
 *  and outer header at their original addresses and contents. Retains
 *  `workspace` at its original address and extent. State-proof nodes and
 *  scratch are transient caller-owned storage; each
 *  operation clears every scratch byte to which it writes secret-derived
 *  state. Scratch may be null with zero length only when insufficient
 *  workspace is being measured. It authenticates the `MevShield.submit_encrypted`
 *  call schema and verifies the source-defined key and expiry storage before
 *  signing or entropy use. It does not perform state discovery or broadcast.
 *  On insufficient workspace, only `out_measurement` changes and
 *  `out_transaction` may be null; the transaction output is required when
 *  construction can succeed.
 *  Admission uses the largest supported signature representation and the
 *  upstream fixed 8,192-byte ciphertext limit. It may refuse an input that
 *  fits with a shorter signature. Insufficient-workspace measurement reports
 *  extents without establishing successful authentication or transferring
 *  inner ownership; exact construction performs the remaining validation.
 */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_init(
    BittensorMetalSubtensorSigningTransaction *inner_signing_transaction,
    const BittensorMetalShieldOuterTransactionInput *outer,
    BittensorMetalScratch scratch,
    BittensorMetalMutSlice workspace,
    BittensorMetalShieldTransactionMeasurement *out_measurement,
    BittensorMetalShieldTransaction **out_transaction);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_inner_account(
    const BittensorMetalShieldTransaction *transaction,
    BittensorMetalAccountId32 *out_account);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_outer_account(
    const BittensorMetalShieldTransaction *transaction,
    BittensorMetalAccountId32 *out_account);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_outer_call(
    const BittensorMetalShieldTransaction *transaction,
    BittensorMetalMetadataCall *out_call);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_outer_encoded_header(
    const BittensorMetalShieldTransaction *transaction,
    BittensorMetalSlice *out_encoded_header);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_outer_block_hash(
    const BittensorMetalShieldTransaction *transaction,
    BittensorMetalH256 *out_block_hash);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_outer_parent_hash(
    const BittensorMetalShieldTransaction *transaction,
    BittensorMetalH256 *out_parent_hash);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_outer_state_root(
    const BittensorMetalShieldTransaction *transaction,
    BittensorMetalH256 *out_state_root);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_outer_extrinsics_root(
    const BittensorMetalShieldTransaction *transaction,
    BittensorMetalH256 *out_extrinsics_root);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_outer_number(
    const BittensorMetalShieldTransaction *transaction,
    uint64_t *out_number);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_outer_period(
    const BittensorMetalShieldTransaction *transaction,
    uint64_t *out_period);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_outer_death_exclusive(
    const BittensorMetalShieldTransaction *transaction,
    uint64_t *out_death_exclusive);
/** Borrow the authenticated ML-KEM-768 encapsulation key retained by the
 *  Shield transaction. The slice remains valid while the transaction remains
 *  reviewable and its workspace stays unchanged. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_next_key(
    const BittensorMetalShieldTransaction *transaction,
    BittensorMetalSlice *out_key);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_next_key_expires_at(
    const BittensorMetalShieldTransaction *transaction,
    uint64_t *out_block);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_outer_extension_count(
    const BittensorMetalShieldTransaction *transaction,
    size_t *out_count);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_outer_extension(
    const BittensorMetalShieldTransaction *transaction,
    size_t index,
    BittensorMetalMetadataProofTransactionExtension *out_extension);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_outer_extension_value_cursor_init(
    const BittensorMetalShieldTransaction *transaction,
    size_t extension_index,
    BittensorMetalShieldTransactionValueCursor *out_cursor);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_outer_implicit_value_cursor_init(
    const BittensorMetalShieldTransaction *transaction,
    size_t extension_index,
    BittensorMetalShieldTransactionValueCursor *out_cursor);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_outer_type_path_cursor_type_init(
    const BittensorMetalShieldTransaction *transaction,
    uint32_t type_id,
    BittensorMetalShieldTransactionTypePathCursor *out_cursor);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_inner_signing_message_encode(
    const BittensorMetalShieldTransaction *transaction,
    BittensorMetalMutSlice out,
    size_t *out_written);

/** Successful encryption publishes the encrypted phase in the same workspace.
 *  It disables further encryption; existing review remains available until
 *  outer terminal success. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_ed25519_encrypt(
    BittensorMetalShieldTransaction *transaction,
    const BittensorMetalEd25519Signature *signature,
    const BittensorMetalShieldEncryptSeed *seed,
    BittensorMetalScratch scratch,
    BittensorMetalShieldEncryptedTransaction **out_encrypted);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_sr25519_encrypt(
    BittensorMetalShieldTransaction *transaction,
    const BittensorMetalSr25519Signature *signature,
    const BittensorMetalShieldEncryptSeed *seed,
    BittensorMetalScratch scratch,
    BittensorMetalShieldEncryptedTransaction **out_encrypted);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_ecdsa_encrypt(
    BittensorMetalShieldTransaction *transaction,
    const BittensorMetalEcdsaSignature *signature,
    const BittensorMetalShieldEncryptSeed *seed,
    BittensorMetalScratch scratch,
    BittensorMetalShieldEncryptedTransaction **out_encrypted);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_encrypted_transaction_outer_call_value_cursor_init(
    const BittensorMetalShieldEncryptedTransaction *transaction,
    BittensorMetalShieldTransactionValueCursor *out_cursor);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_encrypted_transaction_outer_call_type_path_cursor_type_init(
    const BittensorMetalShieldEncryptedTransaction *transaction,
    uint32_t type_id,
    BittensorMetalShieldTransactionTypePathCursor *out_cursor);

/** Traverse a copyable cursor while its retained owner remains valid.
 * Value cursor operations follow the metadata next, next_many, and skip
 * publication contracts. Consumed owners return STATUS_CONSUMED. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_value_cursor_next(
    BittensorMetalShieldTransactionValueCursor *cursor,
    BittensorMetalCursorNode *out_node,
    BittensorMetalBool *out_has_value);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_value_cursor_next_many(
    BittensorMetalShieldTransactionValueCursor *cursor,
    BittensorMetalCursorNodeMutSlice scratch_nodes,
    size_t *out_written,
    BittensorMetalBool *out_done);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_value_cursor_skip(
    BittensorMetalShieldTransactionValueCursor *cursor,
    BittensorMetalBool *out_skipped);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_transaction_type_path_cursor_next(
    BittensorMetalShieldTransactionTypePathCursor *cursor,
    BittensorMetalSlice *out_segment,
    BittensorMetalBool *out_has_value);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_encrypted_transaction_outer_signing_message_encode(
    const BittensorMetalShieldEncryptedTransaction *transaction,
    BittensorMetalMutSlice out,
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
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_encrypted_transaction_ed25519_in_place_encode(
    BittensorMetalShieldEncryptedTransaction *transaction,
    const BittensorMetalEd25519Signature *signature,
    BittensorMetalMutSlice out,
    size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_encrypted_transaction_sr25519_in_place_encode(
    BittensorMetalShieldEncryptedTransaction *transaction,
    const BittensorMetalSr25519Signature *signature,
    BittensorMetalMutSlice out,
    size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_encrypted_transaction_ecdsa_in_place_encode(
    BittensorMetalShieldEncryptedTransaction *transaction,
    const BittensorMetalEcdsaSignature *signature,
    BittensorMetalMutSlice out,
    size_t *out_written);

/** Return a mortal era's birth block and effective period.
 *
 *  @param out_birth Receives the block whose hash anchors the era and the
 *  effective quantised period.
 */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_runtime_extrinsic_era_derive(const BittensorMetalRuntimeEraInput *input,
                                             BittensorMetalRuntimeEraBirth *out_birth);
/** Encode the canonical two-byte mortal era; period zero rounds to four. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_runtime_extrinsic_era_mortal_encode(const BittensorMetalRuntimeEraInput *input,
                                                    uint8_t out[2]);
/** Decode an era; absent means the immortal era.
 *
 *  @param out_era Receives the optional mortal era.
 */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_runtime_extrinsic_era_decode(BittensorMetalSlice encoded,
                                             BittensorMetalRuntimeOptionalEra *out_era,
                                             size_t *out_consumed);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_value_encoder_cursor_call_init(
    const BittensorMetalMetadata *metadata,
    const BittensorMetalMetadataCall *call,
    BittensorMetalMutSlice out,
    BittensorMetalValueEncoderCursor *out_cursor);


BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_value_encoder_cursor_storage_key_init(
    const BittensorMetalMetadata *metadata,
    const BittensorMetalMetadataStorageEntry *entry,
    BittensorMetalMutSlice out,
    BittensorMetalValueEncoderCursor *out_cursor);


/** Decode recoverable SCALE key components from one metadata-selected storage key.
 *  OUTPUT_TOO_SMALL sets `out_parts` to required component/byte counts without
 *  changing `out` or `out_lengths`. On success, `out_lengths` contains each
 *  component's encoded byte length. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_storage_key_decode(const BittensorMetalMetadata *metadata,
                                            const BittensorMetalMetadataStorageEntry *entry,
                                            BittensorMetalSlice key,
                                            BittensorMetalMutSlice out,
                                            BittensorMetalSizeMutSlice out_lengths,
                                            BittensorMetalByteSequenceExtent *out_parts);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_value_encoder_cursor_runtime_api_input_init(
    const BittensorMetalMetadata *metadata,
    const BittensorMetalMetadataRuntimeApiMethod *method,
    BittensorMetalMutSlice out,
    BittensorMetalValueEncoderCursor *out_cursor);


BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_value_encoder_cursor_view_function_input_init(
    const BittensorMetalMetadata *metadata,
    const BittensorMetalMetadataViewFunction *function,
    BittensorMetalMutSlice out,
    BittensorMetalValueEncoderCursor *out_cursor);


/** Open a call-value cursor that borrows `encoded` and the metadata backing. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_value_cursor_call_init(const BittensorMetalMetadata *metadata,
                                                BittensorMetalSlice encoded,
                                                BittensorMetalValueCursor *out_cursor);

/** Open a pallet-event cursor that borrows `encoded` and the metadata backing. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_value_cursor_event_init(const BittensorMetalMetadata *metadata,
                                                 BittensorMetalSlice pallet_name,
                                                 BittensorMetalSlice encoded,
                                                 BittensorMetalValueCursor *out_cursor);

/** Open a pallet-error cursor that borrows `encoded` and the metadata backing. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_value_cursor_pallet_error_init(const BittensorMetalMetadata *metadata,
                                                        BittensorMetalSlice pallet_name,
                                                        BittensorMetalSlice encoded,
                                                        BittensorMetalValueCursor *out_cursor);

/** Open an API-result cursor that borrows `encoded` and the metadata backing. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_value_cursor_runtime_api_result_init(
    const BittensorMetalMetadata *metadata,
    const BittensorMetalMetadataRuntimeApiMethod *method,
    BittensorMetalSlice encoded,
    BittensorMetalValueCursor *out_cursor);

/** Open a view-result cursor that borrows `encoded` and the metadata backing. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_value_cursor_view_function_result_init(
    const BittensorMetalMetadata *metadata,
    const BittensorMetalMetadataViewFunction *function,
    BittensorMetalSlice encoded,
    BittensorMetalValueCursor *out_cursor);

/** Open a constant-value cursor over bytes borrowed from metadata.
 *
 *  `out_encoded` and every node's encoded range point into the metadata backing
 *  and live while that backing remains unchanged. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_value_cursor_constant_init(const BittensorMetalMetadata *metadata,
                                                    const BittensorMetalMetadataConstant *constant,
                                                    BittensorMetalValueCursor *out_cursor,
                                                    BittensorMetalSlice *out_encoded);

/** Open a storage-value cursor that borrows `encoded` and the metadata backing. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_value_cursor_storage_init(const BittensorMetalMetadata *metadata,
                                                   const BittensorMetalMetadataStorageEntry *entry,
                                                   BittensorMetalSlice encoded,
                                                   BittensorMetalValueCursor *out_cursor);

/** Open a cursor over a bare or signed extrinsic.
 *
 *  The cursor and each part's `encoded` slice borrow `encoded`; extension
 *  identifiers borrow metadata. Keep both backings unchanged until exhaustion. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_runtime_extrinsic_cursor_init(const BittensorMetalMetadata *metadata,
                                              BittensorMetalSlice encoded,
                                              BittensorMetalExtrinsicCursor *out_cursor);

/** Advance a Metadata-, proof-, or exact-runtime extrinsic cursor, returning
 *  `BittensorMetalExtrinsicPart` borrows from its retained backing. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_runtime_extrinsic_cursor_next(BittensorMetalExtrinsicCursor *cursor,
                                              BittensorMetalExtrinsicPart *out_part,
                                              BittensorMetalBool *out_has_value);

typedef struct BittensorMetalMetadataProofInput {
  BittensorMetalSlice call;
  BittensorMetalSlice extension;
  BittensorMetalSlice implicit;
  uint8_t decimals;
  BittensorMetalSlice token_symbol;
} BittensorMetalMetadataProofInput;

/** On OK or INSUFFICIENT_SCRATCH, `out_scratch_required` receives the same
 *  requirement as `bittensor_metal_metadata_proof_encode_scratch_size`.
 *  `out_written` receives the required proof length on those statuses and
 *  OUTPUT_TOO_SMALL. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_encode(
    const BittensorMetalMetadata *metadata,
    const BittensorMetalMetadataProofInput *input,
    BittensorMetalScratch scratch,
    size_t *out_scratch_required,
    BittensorMetalMutSlice out,
    size_t *out_written,
    uint8_t out_metadata_hash[BITTENSOR_METAL_METADATA_HASH_BYTES]);

typedef struct BittensorMetalShieldProofInput {
  BittensorMetalSlice call;
  BittensorMetalSlice extension;
  BittensorMetalSlice implicit;
  BittensorMetalSlice outer_extension;
  BittensorMetalSlice outer_implicit;
  uint8_t decimals;
  BittensorMetalSlice token_symbol;
} BittensorMetalShieldProofInput;

/** Produce one RFC-0078 proof covering retained inner signing and Shield's
 *  outer call and extensions from Metadata V15 or V16.
 */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_shield_proof_encode(
    const BittensorMetalMetadata *metadata,
    const BittensorMetalShieldProofInput *input,
    BittensorMetalScratch scratch,
    size_t *out_scratch_required,
    BittensorMetalMutSlice out,
    size_t *out_written,
    uint8_t out_metadata_hash[BITTENSOR_METAL_METADATA_HASH_BYTES]);

typedef struct BittensorMetalMetadataProofTypeInput {
  uint32_t root_type_id;
  BittensorMetalSlice encoded_value;
  uint8_t decimals;
  BittensorMetalSlice token_symbol;
} BittensorMetalMetadataProofTypeInput;

/** Write a proof-bound value envelope for one Metadata-owned root type. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_metadata_proof_value_encode(
    const BittensorMetalMetadata *metadata,
    const BittensorMetalMetadataProofTypeInput *input,
    BittensorMetalScratch scratch,
    size_t *out_scratch_required,
    BittensorMetalMutSlice out,
    size_t *out_written,
    uint8_t out_metadata_hash[BITTENSOR_METAL_METADATA_HASH_BYTES]);

/** Encode the unreduced runtime signing payload. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_runtime_signing_payload_encode(const BittensorMetalMetadata *metadata,
                                               BittensorMetalSlice call,
                                               BittensorMetalSlice extension,
                                               BittensorMetalSlice implicit,
                                               BittensorMetalMutSlice out,
                                               size_t *out_written);

/** Encode the Substrate signing message from an unreduced payload. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_runtime_signing_message_encode(BittensorMetalSlice payload,
                                               BittensorMetalMutSlice out,
                                               size_t *out_written);

/** Validate and encode the reduced signing message for one Metadata transaction. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_runtime_transaction_signing_message_encode(
    const BittensorMetalMetadata *metadata,
    BittensorMetalSlice call,
    BittensorMetalSlice extension,
    BittensorMetalSlice implicit,
    BittensorMetalMutSlice out,
    size_t *out_written);

/** Validate and encode one bare extrinsic, preferring declared v4 over v5. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_runtime_bare_extrinsic_encode(const BittensorMetalMetadata *metadata,
                                              BittensorMetalSlice call,
                                              BittensorMetalMutSlice out,
                                              size_t *out_written);

/** Emit identified values in the authenticated signed-v4 extension order. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_runtime_transaction_extensions_encode(
    const BittensorMetalMetadata *metadata,
    BittensorMetalRuntimeTransactionExtensionSlice values,
    BittensorMetalMutSlice out_extension,
    size_t *out_extension_written,
    BittensorMetalMutSlice out_implicit,
    size_t *out_implicit_written);

/** Open a cursor only when the encoded extrinsic matches the bound transaction.
 *  Signed decoding requires authenticated address and signature types; a proof
 *  omitting a required type or variant returns RUNTIME_UNKNOWN_TYPE.
 */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_runtime_proof_extrinsic_cursor_init(
    const BittensorMetalMetadataProofTransaction *transaction,
    BittensorMetalSlice encoded,
    BittensorMetalExtrinsicCursor *out_cursor);

typedef struct BittensorMetalRuntimeTransaction {
  BittensorMetalSlice call;
  BittensorMetalSlice extension;
  BittensorMetalSlice implicit;
} BittensorMetalRuntimeTransaction;

/** Encode an ed25519-signed v4 extrinsic using its declared extension set. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_runtime_signed_extrinsic_ed25519_encode(
    const BittensorMetalMetadata *metadata,
    const BittensorMetalRuntimeTransaction *transaction,
    const BittensorMetalAccountId32 *account_id,
    const BittensorMetalEd25519Signature *signature,
    BittensorMetalMutSlice out,
    size_t *out_written);

/** Encode an sr25519-signed v4 extrinsic using its declared extension set. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_runtime_signed_extrinsic_sr25519_encode(
    const BittensorMetalMetadata *metadata,
    const BittensorMetalRuntimeTransaction *transaction,
    const BittensorMetalAccountId32 *account_id,
    const BittensorMetalSr25519Signature *signature,
    BittensorMetalMutSlice out,
    size_t *out_written);

/** Encode an ecdsa-signed v4 extrinsic using its declared extension set. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_runtime_signed_extrinsic_ecdsa_encode(
    const BittensorMetalMetadata *metadata,
    const BittensorMetalRuntimeTransaction *transaction,
    const BittensorMetalAccountId32 *account_id,
    const BittensorMetalEcdsaSignature *signature,
    BittensorMetalMutSlice out,
    size_t *out_written);

/** Sign and encode a runtime extrinsic with a local ed25519 seed. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_runtime_extrinsic_ed25519_sign(const BittensorMetalMetadata *metadata,
                                               BittensorMetalSlice call,
                                               BittensorMetalSlice extension,
                                               BittensorMetalSlice implicit,
                                               const BittensorMetalEd25519Seed *seed,
                                               BittensorMetalMutSlice out,
                                               size_t *out_written);

/** Sign and encode a runtime extrinsic with a local sr25519 keypair. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_runtime_extrinsic_sr25519_sign(const BittensorMetalMetadata *metadata,
                                               const BittensorMetalRuntimeTransaction *transaction,
                                               const BittensorMetalSr25519Keypair *keypair,
                                               const BittensorMetalSr25519SigningEntropy *entropy,
                                               BittensorMetalMutSlice out,
                                               size_t *out_written);

/** Sign and encode a runtime extrinsic with a local secp256k1 key. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_runtime_extrinsic_ecdsa_sign(const BittensorMetalMetadata *metadata,
                                             BittensorMetalSlice call,
                                             BittensorMetalSlice extension,
                                             BittensorMetalSlice implicit,
                                             const BittensorMetalEcdsaPrivateKey *private_key,
                                             BittensorMetalMutSlice out,
                                             size_t *out_written);

typedef uint8_t BittensorMetalRuntimeSignatureScheme;
#define BITTENSOR_METAL_RUNTIME_SIGNATURE_SCHEME_ED25519 0u
#define BITTENSOR_METAL_RUNTIME_SIGNATURE_SCHEME_SR25519 1u
#define BITTENSOR_METAL_RUNTIME_SIGNATURE_SCHEME_ECDSA 2u

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_runtime_raw_address_tag(const BittensorMetalMetadata *metadata,
                                        BittensorMetalBool *out_has_tag,
                                        uint8_t *out_tag);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_runtime_signed_extrinsic_raw_encode(
    const BittensorMetalMetadata *metadata,
    const BittensorMetalRuntimeTransaction *transaction,
    BittensorMetalSlice raw_address,
    BittensorMetalRuntimeSignatureScheme signature_scheme,
    BittensorMetalSlice signature,
    BittensorMetalMutSlice out,
    size_t *out_written);

#define BITTENSOR_METAL_SUBTENSOR_MASTER_SEED_BYTES 32u
#define BITTENSOR_METAL_SUBTENSOR_DERIVED_SEED_BYTES 32u
#define BITTENSOR_METAL_SUBTENSOR_FALCON_RANDOMNESS_BYTES 32u
#define BITTENSOR_METAL_SUBTENSOR_HASHED_COMMITMENT_BYTES 32u
#define BITTENSOR_METAL_SUBTENSOR_HASHED_DESCRIPTOR_BYTES 34u
#define BITTENSOR_METAL_SUBTENSOR_HASHED_SIGNER_ADDRESS_BYTES 106u
#define BITTENSOR_METAL_SUBTENSOR_HASHED_MESSAGE_ENVELOPE_BYTES 138u
#define BITTENSOR_METAL_SUBTENSOR_HASHED_RECEIVING_ADDRESS_BYTES 60u
#define BITTENSOR_METAL_SUBTENSOR_PQ_COMMITMENT_BYTES 64u
#define BITTENSOR_METAL_SUBTENSOR_PQ_DESCRIPTOR_BYTES 66u
#define BITTENSOR_METAL_SUBTENSOR_PQ_RECEIVING_ADDRESS_BYTES 103u
#define BITTENSOR_METAL_SUBTENSOR_MLDSA65_SIGNER_ADDRESS_BYTES 5367u
#define BITTENSOR_METAL_SUBTENSOR_FALCON512_SIGNER_ADDRESS_BYTES 1669u
#define BITTENSOR_METAL_SUBTENSOR_FALCON1024_SIGNER_ADDRESS_BYTES 3179u
#define BITTENSOR_METAL_SUBTENSOR_EVM_ALIAS_STORAGE_KEY_BYTES 68u

#define BITTENSOR_METAL_SUBTENSOR_PROFILE_HASHED_SR25519 1u
#define BITTENSOR_METAL_SUBTENSOR_PROFILE_HASHED_ED25519 3u
#define BITTENSOR_METAL_SUBTENSOR_PROFILE_MLDSA65_ROTATING 4u
#define BITTENSOR_METAL_SUBTENSOR_PROFILE_MLDSA65_FIXED 5u
#define BITTENSOR_METAL_SUBTENSOR_PROFILE_FALCON512_ROTATING 6u
#define BITTENSOR_METAL_SUBTENSOR_PROFILE_FALCON512_FIXED 7u
#define BITTENSOR_METAL_SUBTENSOR_PROFILE_FALCON1024_ROTATING 8u
#define BITTENSOR_METAL_SUBTENSOR_PROFILE_FALCON1024_FIXED 9u

typedef uint8_t BittensorMetalSubtensorEvmBindingKind;
#define BITTENSOR_METAL_SUBTENSOR_EVM_BINDING_LEGACY 0u
#define BITTENSOR_METAL_SUBTENSOR_EVM_BINDING_BOUND 1u

typedef uint8_t BittensorMetalSubtensorSigningAuthorityKind;
#define BITTENSOR_METAL_SUBTENSOR_SIGNING_AUTHORITY_TRUSTED 0u
#define BITTENSOR_METAL_SUBTENSOR_SIGNING_AUTHORITY_STORAGE_PROOF 1u
#define BITTENSOR_METAL_SUBTENSOR_SIGNING_AUTHORITY_STATELESS_FIXED 2u

/** Secret 32-byte Subtensor master recovery seed; securely erase it after use. */
typedef struct BittensorMetalSubtensorMasterSeed {
  uint8_t bytes[BITTENSOR_METAL_SUBTENSOR_MASTER_SEED_BYTES];
} BittensorMetalSubtensorMasterSeed;

/** Secret 32-byte per-generation derived seed; securely erase it after use. */
typedef struct BittensorMetalSubtensorDerivedSeed {
  uint8_t bytes[BITTENSOR_METAL_SUBTENSOR_DERIVED_SEED_BYTES];
} BittensorMetalSubtensorDerivedSeed;

/** Secret 32-byte Falcon hedging randomness; securely erase it after use. */
typedef struct BittensorMetalSubtensorFalconRandomness {
  uint8_t bytes[BITTENSOR_METAL_SUBTENSOR_FALCON_RANDOMNESS_BYTES];
} BittensorMetalSubtensorFalconRandomness;

typedef struct BittensorMetalSubtensorHashedCommitment {
  uint8_t bytes[BITTENSOR_METAL_SUBTENSOR_HASHED_COMMITMENT_BYTES];
} BittensorMetalSubtensorHashedCommitment;

typedef struct BittensorMetalSubtensorHashedDescriptor {
  uint8_t bytes[BITTENSOR_METAL_SUBTENSOR_HASHED_DESCRIPTOR_BYTES];
} BittensorMetalSubtensorHashedDescriptor;

typedef struct BittensorMetalSubtensorHashedSignerAddress {
  uint8_t bytes[BITTENSOR_METAL_SUBTENSOR_HASHED_SIGNER_ADDRESS_BYTES];
} BittensorMetalSubtensorHashedSignerAddress;

typedef struct BittensorMetalSubtensorHashedMessageEnvelope {
  uint8_t bytes[BITTENSOR_METAL_SUBTENSOR_HASHED_MESSAGE_ENVELOPE_BYTES];
} BittensorMetalSubtensorHashedMessageEnvelope;

typedef struct BittensorMetalSubtensorPqCommitment {
  uint8_t bytes[BITTENSOR_METAL_SUBTENSOR_PQ_COMMITMENT_BYTES];
} BittensorMetalSubtensorPqCommitment;

typedef struct BittensorMetalSubtensorPqDescriptor {
  uint8_t bytes[BITTENSOR_METAL_SUBTENSOR_PQ_DESCRIPTOR_BYTES];
} BittensorMetalSubtensorPqDescriptor;

typedef struct BittensorMetalSubtensorMlDsa65SignerAddress {
  uint8_t bytes[BITTENSOR_METAL_SUBTENSOR_MLDSA65_SIGNER_ADDRESS_BYTES];
} BittensorMetalSubtensorMlDsa65SignerAddress;

typedef struct BittensorMetalSubtensorFalcon512SignerAddress {
  uint8_t bytes[BITTENSOR_METAL_SUBTENSOR_FALCON512_SIGNER_ADDRESS_BYTES];
} BittensorMetalSubtensorFalcon512SignerAddress;

typedef struct BittensorMetalSubtensorFalcon1024SignerAddress {
  uint8_t bytes[BITTENSOR_METAL_SUBTENSOR_FALCON1024_SIGNER_ADDRESS_BYTES];
} BittensorMetalSubtensorFalcon1024SignerAddress;

typedef struct BittensorMetalSubtensorHashedSigningAuthority {
  uint64_t generation;
  BittensorMetalAccountId32 account;
  BittensorMetalSubtensorHashedCommitment next_commitment;
} BittensorMetalSubtensorHashedSigningAuthority;

typedef struct BittensorMetalSubtensorHashedAuthority {
  uint64_t generation;
  BittensorMetalSubtensorHashedDescriptor descriptor;
  BittensorMetalSubtensorHashedCommitment expected_commitment;
  uint8_t reserved[6];
} BittensorMetalSubtensorHashedAuthority;

typedef struct BittensorMetalSubtensorPqAuthority {
  uint64_t generation;
  BittensorMetalSubtensorPqDescriptor descriptor;
  BittensorMetalSubtensorPqCommitment expected_commitment;
  uint8_t reserved[6];
} BittensorMetalSubtensorPqAuthority;

typedef struct BittensorMetalSubtensorPqSignRequest {
  uint64_t generation;
  BittensorMetalRuntimeTransaction transaction;
  BittensorMetalAccountId32 account;
  BittensorMetalSubtensorPqCommitment next_commitment;
  uint8_t profile;
  uint8_t reserved[7];
} BittensorMetalSubtensorPqSignRequest;

typedef struct BittensorMetalSubtensorEvmAccountBinding {
  BittensorMetalAccountId32 account_id;
  BittensorMetalSubtensorEvmBindingKind kind;
} BittensorMetalSubtensorEvmAccountBinding;

typedef struct BittensorMetalSubtensorSigningHashedAuthority {
  BittensorMetalSubtensorSigningAuthorityKind kind;
  uint8_t reserved[7];
  BittensorMetalSubtensorHashedAuthority trusted;
  BittensorMetalSliceSlice proof_nodes;
} BittensorMetalSubtensorSigningHashedAuthority;

typedef struct BittensorMetalSubtensorSigningPqAuthority {
  BittensorMetalSubtensorSigningAuthorityKind kind;
  uint8_t reserved[7];
  BittensorMetalSubtensorPqAuthority trusted;
  BittensorMetalSliceSlice proof_nodes;
} BittensorMetalSubtensorSigningPqAuthority;

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_hashed_v1_commitment(
    uint8_t scheme,
    const uint8_t public_key[32],
    BittensorMetalSubtensorHashedCommitment *out_commitment);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_hashed_v1_account_id(
    uint8_t scheme,
    const BittensorMetalSubtensorHashedCommitment *initial_commitment,
    BittensorMetalAccountId32 *out_account_id);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_hashed_v1_derive_seed(
    const BittensorMetalSubtensorMasterSeed *master,
    uint8_t scheme,
    uint64_t generation,
    BittensorMetalSubtensorDerivedSeed *out_seed);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_hashed_v1_sign_sr25519(
    const BittensorMetalSr25519Keypair *keypair,
    const BittensorMetalSubtensorHashedSigningAuthority *authority,
    const BittensorMetalRuntimeTransaction *transaction,
    const BittensorMetalSr25519SigningEntropy *entropy,
    BittensorMetalSubtensorHashedSignerAddress *out_signer_address,
    BittensorMetalSr25519Signature *out_signature);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_hashed_v1_sign_ed25519(
    const BittensorMetalEd25519Seed *seed,
    const BittensorMetalSubtensorHashedSigningAuthority *authority,
    const BittensorMetalRuntimeTransaction *transaction,
    BittensorMetalSubtensorHashedSignerAddress *out_signer_address,
    BittensorMetalEd25519Signature *out_signature);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_hashed_v1_verify_sr25519(
    const BittensorMetalSubtensorHashedSignerAddress *signer_address,
    const BittensorMetalSr25519Signature *signature,
    const BittensorMetalRuntimeTransaction *transaction,
    const BittensorMetalSubtensorHashedAuthority *authority,
    BittensorMetalSubtensorHashedCommitment *out_next_commitment);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_hashed_v1_verify_ed25519(
    const BittensorMetalSubtensorHashedSignerAddress *signer_address,
    const BittensorMetalEd25519Signature *signature,
    const BittensorMetalRuntimeTransaction *transaction,
    const BittensorMetalSubtensorHashedAuthority *authority,
    BittensorMetalSubtensorHashedCommitment *out_next_commitment);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_receiving_address_encode_hashed(
    const BittensorMetalSubtensorHashedDescriptor *descriptor,
    uint8_t out[BITTENSOR_METAL_SUBTENSOR_HASHED_RECEIVING_ADDRESS_BYTES]);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_receiving_address_encode_pq(
    const BittensorMetalSubtensorPqDescriptor *descriptor,
    uint8_t out[BITTENSOR_METAL_SUBTENSOR_PQ_RECEIVING_ADDRESS_BYTES]);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_receiving_address_decode_hashed(
    BittensorMetalSlice address,
    BittensorMetalSubtensorHashedDescriptor *out_descriptor);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_receiving_address_decode_pq(
    BittensorMetalSlice address,
    BittensorMetalSubtensorPqDescriptor *out_descriptor);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_hashed_message_sign_sr25519(
    const BittensorMetalSubtensorMasterSeed *master,
    uint64_t generation,
    BittensorMetalSlice message_bytes,
    const BittensorMetalSr25519SigningEntropy *entropy,
    BittensorMetalScratch scratch,
    BittensorMetalSubtensorHashedMessageEnvelope *out_envelope);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_hashed_message_sign_ed25519(
    const BittensorMetalSubtensorMasterSeed *master,
    uint64_t generation,
    BittensorMetalSlice message_bytes,
    BittensorMetalScratch scratch,
    BittensorMetalSubtensorHashedMessageEnvelope *out_envelope);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_hashed_message_verify_sr25519(
    const BittensorMetalSubtensorHashedMessageEnvelope *envelope,
    const BittensorMetalAccountId32 *expected_account,
    BittensorMetalSlice message_bytes,
    BittensorMetalScratch scratch);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_hashed_message_verify_ed25519(
    const BittensorMetalSubtensorHashedMessageEnvelope *envelope,
    const BittensorMetalAccountId32 *expected_account,
    BittensorMetalSlice message_bytes,
    BittensorMetalScratch scratch);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_mldsa65_commitment(
    const BittensorMetalMlDsa65PublicKey *public_key,
    BittensorMetalSubtensorPqCommitment *out_commitment);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_mldsa65_account_id(
    uint8_t profile,
    const BittensorMetalSubtensorPqCommitment *initial_commitment,
    BittensorMetalAccountId32 *out_account_id);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_mldsa65_derive_seed(
    const BittensorMetalSubtensorMasterSeed *master,
    uint8_t profile,
    uint8_t role,
    uint64_t index,
    BittensorMetalSubtensorDerivedSeed *out_seed);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_mldsa65_sign(
    const BittensorMetalMlDsa65SecretKey *secret_key,
    const BittensorMetalMlDsa65PublicKey *public_key,
    const BittensorMetalSubtensorPqSignRequest *request,
    const BittensorMetalMlDsa65Randomness *randomness,
    BittensorMetalScratch scratch,
    BittensorMetalSubtensorMlDsa65SignerAddress *out_signer_address);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_mldsa65_verify(
    const BittensorMetalSubtensorMlDsa65SignerAddress *signer_address,
    const BittensorMetalRuntimeTransaction *transaction,
    const BittensorMetalSubtensorPqAuthority *authority, /* NULL: stateless fixed profile 5. */
    BittensorMetalScratch scratch);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_falcon512_commitment(
    uint8_t profile,
    const BittensorMetalFalcon512PublicKey *public_key,
    BittensorMetalSubtensorPqCommitment *out_commitment);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_falcon512_account_id(
    uint8_t profile,
    const BittensorMetalSubtensorPqCommitment *initial_commitment,
    BittensorMetalAccountId32 *out_account_id);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_falcon512_derive_seed(
    const BittensorMetalSubtensorMasterSeed *master,
    uint8_t profile,
    uint8_t role,
    uint64_t index,
    BittensorMetalSubtensorDerivedSeed *out_seed);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_falcon512_sign(
    const BittensorMetalSubtensorDerivedSeed *seed,
    const BittensorMetalFalcon512SecretKey *secret_key,
    const BittensorMetalFalcon512PublicKey *public_key,
    const BittensorMetalSubtensorPqSignRequest *request,
    const BittensorMetalSubtensorFalconRandomness *randomness,
    BittensorMetalScratch scratch,
    BittensorMetalSubtensorFalcon512SignerAddress *out_signer_address);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_falcon512_verify(
    const BittensorMetalSubtensorFalcon512SignerAddress *signer_address,
    const BittensorMetalRuntimeTransaction *transaction,
    const BittensorMetalSubtensorPqAuthority *authority, /* NULL: stateless fixed profile 7. */
    BittensorMetalScratch scratch);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_falcon1024_commitment(
    uint8_t profile,
    const BittensorMetalFalcon1024PublicKey *public_key,
    BittensorMetalSubtensorPqCommitment *out_commitment);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_falcon1024_account_id(
    uint8_t profile,
    const BittensorMetalSubtensorPqCommitment *initial_commitment,
    BittensorMetalAccountId32 *out_account_id);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_falcon1024_derive_seed(
    const BittensorMetalSubtensorMasterSeed *master,
    uint8_t profile,
    uint8_t role,
    uint64_t index,
    BittensorMetalSubtensorDerivedSeed *out_seed);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_falcon1024_sign(
    const BittensorMetalSubtensorDerivedSeed *seed,
    const BittensorMetalFalcon1024SecretKey *secret_key,
    const BittensorMetalFalcon1024PublicKey *public_key,
    const BittensorMetalSubtensorPqSignRequest *request,
    const BittensorMetalSubtensorFalconRandomness *randomness,
    BittensorMetalScratch scratch,
    BittensorMetalSubtensorFalcon1024SignerAddress *out_signer_address);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_falcon1024_verify(
    const BittensorMetalSubtensorFalcon1024SignerAddress *signer_address,
    const BittensorMetalRuntimeTransaction *transaction,
    const BittensorMetalSubtensorPqAuthority *authority, /* NULL: stateless fixed profile 9. */
    BittensorMetalScratch scratch);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_evm_alias_storage_key(
    const BittensorMetalH160 *address,
    uint8_t out_key[BITTENSOR_METAL_SUBTENSOR_EVM_ALIAS_STORAGE_KEY_BYTES]);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_evm_alias_verify_binding(
    const BittensorMetalH256 *state_root,
    const BittensorMetalH160 *address,
    BittensorMetalSliceSlice proof_nodes,
    BittensorMetalSubtensorEvmAccountBinding *out_binding);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_signing_transaction_profile_extrinsic_len(
    const BittensorMetalSubtensorSigningTransaction *transaction,
    uint8_t profile,
    size_t *out_len);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_signing_transaction_signed_extrinsic_hashed_sr25519_encode(
    BittensorMetalSubtensorSigningTransaction *transaction,
    const BittensorMetalSubtensorHashedSignerAddress *signer_address,
    const BittensorMetalSr25519Signature *signature,
    const BittensorMetalSubtensorSigningHashedAuthority *authority,
    BittensorMetalMutSlice out,
    size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_signing_transaction_signed_extrinsic_hashed_ed25519_encode(
    BittensorMetalSubtensorSigningTransaction *transaction,
    const BittensorMetalSubtensorHashedSignerAddress *signer_address,
    const BittensorMetalEd25519Signature *signature,
    const BittensorMetalSubtensorSigningHashedAuthority *authority,
    BittensorMetalMutSlice out,
    size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_signing_transaction_signed_extrinsic_mldsa65_encode(
    BittensorMetalSubtensorSigningTransaction *transaction,
    const BittensorMetalSubtensorMlDsa65SignerAddress *signer_address,
    const BittensorMetalSubtensorSigningPqAuthority *authority,
    BittensorMetalScratch scratch,
    BittensorMetalMutSlice out,
    size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_signing_transaction_signed_extrinsic_falcon512_encode(
    BittensorMetalSubtensorSigningTransaction *transaction,
    const BittensorMetalSubtensorFalcon512SignerAddress *signer_address,
    const BittensorMetalSubtensorSigningPqAuthority *authority,
    BittensorMetalScratch scratch,
    BittensorMetalMutSlice out,
    size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_signing_transaction_signed_extrinsic_falcon1024_encode(
    BittensorMetalSubtensorSigningTransaction *transaction,
    const BittensorMetalSubtensorFalcon1024SignerAddress *signer_address,
    const BittensorMetalSubtensorSigningPqAuthority *authority,
    BittensorMetalScratch scratch,
    BittensorMetalMutSlice out,
    size_t *out_written);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_mechanism_storage_index_encode(
    const BittensorMetalNetUid *netuid,
    uint8_t mecid,
    BittensorMetalNetUidStorageIndex *out_index);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_mechanism_storage_index_decode(
    const BittensorMetalNetUidStorageIndex *index,
    BittensorMetalNetUid *out_netuid,
    uint8_t *out_mecid);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_weights_commit_hash(
    const BittensorMetalAccountId32 *hotkey,
    const BittensorMetalNetUidStorageIndex *index,
    BittensorMetalUidSlice uids,
    BittensorMetalWeightSlice values,
    BittensorMetalU16Slice salt,
    uint64_t version_key,
    uint8_t out_commit_hash[BITTENSOR_METAL_CRYPTO_HASH256_BYTES]);

typedef struct BittensorMetalWeightConstraint {
  uint16_t max_weight_limit;
  uint16_t min_allowed_weights;
} BittensorMetalWeightConstraint;

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API size_t
bittensor_metal_subtensor_weights_derive_scratch_len(void);

/** Clip and quantize the complete row, preserving UID order and zero entries.
 * constraint supplies effective limits after signer, root, and subnet rules.
 * scratch requires `bittensor_metal_subtensor_weights_derive_scratch_len()` bytes;
 * a shorter buffer returns BITTENSOR_METAL_STATUS_INSUFFICIENT_SCRATCH. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_subtensor_weights_derive(BittensorMetalUidSlice uids,
                                       BittensorMetalWeightSlice values,
                                       const BittensorMetalWeightConstraint *constraint,
                                       BittensorMetalScratch scratch,
                                       BittensorMetalUidMutSlice out_uids,
                                       BittensorMetalWeightMutSlice out_values,
                                       size_t *out_count);

#define BITTENSOR_METAL_EVM_PUBLIC_KEY_BYTES 65u
typedef struct BittensorMetalOptionalH160 {
  BittensorMetalH160 value;
  BittensorMetalBool present;
} BittensorMetalOptionalH160;

/** Legacy transaction; convert every big-endian quantity for a `_le` member with
 *  `bittensor_metal_evm_u256_from_big_endian`. */
typedef struct BittensorMetalEvmLegacyTransaction {
  uint64_t chain_id;
  BittensorMetalU256 nonce_le;
  BittensorMetalU256 gas_price_le;
  BittensorMetalU256 gas_limit_le;
  BittensorMetalOptionalH160 to; /**< Absent means contract creation. */
  BittensorMetalU256 value_le;
  BittensorMetalSlice data;
} BittensorMetalEvmLegacyTransaction;

/** EIP-2930 transaction; convert every big-endian quantity for a `_le` member with
 *  `bittensor_metal_evm_u256_from_big_endian`. */
typedef struct BittensorMetalEvmEip2930Transaction {
  uint64_t chain_id;
  BittensorMetalU256 nonce_le;
  BittensorMetalU256 gas_price_le;
  BittensorMetalU256 gas_limit_le;
  BittensorMetalOptionalH160 to; /**< Absent means contract creation. */
  BittensorMetalU256 value_le;
  BittensorMetalSlice data;
  BittensorMetalSlice access_list_rlp; /**< `{NULL, 0}` is the empty access list. */
} BittensorMetalEvmEip2930Transaction;

/** EIP-1559 transaction; convert every big-endian quantity for a `_le` member with
 *  `bittensor_metal_evm_u256_from_big_endian`. */
typedef struct BittensorMetalEvmEip1559Transaction {
  uint64_t chain_id;
  BittensorMetalU256 nonce_le;
  BittensorMetalU256 max_priority_fee_per_gas_le;
  BittensorMetalU256 max_fee_per_gas_le;
  BittensorMetalU256 gas_limit_le;
  BittensorMetalOptionalH160 to; /**< Absent means contract creation. */
  BittensorMetalU256 value_le;
  BittensorMetalSlice data;
  BittensorMetalSlice access_list_rlp; /**< `{NULL, 0}` is the empty access list. */
} BittensorMetalEvmEip1559Transaction;

/** EIP-7702 transaction; convert every big-endian quantity for a `_le` member with
 *  `bittensor_metal_evm_u256_from_big_endian`. */
typedef struct BittensorMetalEvmEip7702Transaction {
  uint64_t chain_id;
  BittensorMetalU256 nonce_le;
  BittensorMetalU256 max_priority_fee_per_gas_le;
  BittensorMetalU256 max_fee_per_gas_le;
  BittensorMetalU256 gas_limit_le;
  BittensorMetalOptionalH160 to; /**< Absent means contract creation. */
  BittensorMetalU256 value_le;
  BittensorMetalSlice data;
  BittensorMetalSlice access_list_rlp; /**< `{NULL, 0}` is the empty access list. */
  /** Canonical RLP list of 1..255 authorizations under the pinned Frontier contract. */
  BittensorMetalSlice authorization_list_rlp;
} BittensorMetalEvmEip7702Transaction;

/** Convert an at-most-32-byte big-endian Ethereum quantity to the `_le` transaction carrier. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_evm_u256_from_big_endian(BittensorMetalSlice value_be,
                                         BittensorMetalU256 *out_value_le);

/** Encode canonical access-list RLP from H160s, H256s, and keys-per-address. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_evm_access_list_encode(BittensorMetalH160Slice addresses,
                                       BittensorMetalH256Slice storage_keys,
                                       BittensorMetalSizeSlice storage_key_counts,
                                       BittensorMetalMutSlice out,
                                       size_t *out_written);

/** Transaction signing with zero output capacity reports a conservative bound
 *  without reading or validating the private-key bytes. Its pointer must still
 *  be nonnull and satisfy range admission. With nonzero capacity, signing reports
 *  the exact encoded size and writes only if it fits; short output is unchanged.
 *  These sizing rules apply to all four transaction signing functions below. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_evm_legacy_transaction_sign(const BittensorMetalEvmLegacyTransaction *transaction,
                                            const BittensorMetalEcdsaPrivateKey *private_key,
                                            BittensorMetalMutSlice out,
                                            size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_evm_eip2930_transaction_sign(const BittensorMetalEvmEip2930Transaction *transaction,
                                             const BittensorMetalEcdsaPrivateKey *private_key,
                                             BittensorMetalMutSlice out,
                                             size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_evm_eip1559_transaction_sign(const BittensorMetalEvmEip1559Transaction *transaction,
                                             const BittensorMetalEcdsaPrivateKey *private_key,
                                             BittensorMetalMutSlice out,
                                             size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_evm_eip7702_transaction_sign(const BittensorMetalEvmEip7702Transaction *transaction,
                                             const BittensorMetalEcdsaPrivateKey *private_key,
                                             BittensorMetalMutSlice out,
                                             size_t *out_written);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_evm_legacy_transaction_signing_hash(
    const BittensorMetalEvmLegacyTransaction *transaction,
    BittensorMetalH256 *out_hash);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_evm_eip2930_transaction_signing_hash(
    const BittensorMetalEvmEip2930Transaction *transaction,
    BittensorMetalH256 *out_hash);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_evm_eip1559_transaction_signing_hash(
    const BittensorMetalEvmEip1559Transaction *transaction,
    BittensorMetalH256 *out_hash);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_evm_eip7702_transaction_signing_hash(
    const BittensorMetalEvmEip7702Transaction *transaction,
    BittensorMetalH256 *out_hash);

/** Attach a recoverable signature to an EVM transaction. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_evm_legacy_transaction_signed_encode(
    const BittensorMetalEvmLegacyTransaction *transaction,
    const BittensorMetalEcdsaSignature *signature,
    BittensorMetalMutSlice out,
    size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_evm_eip2930_transaction_signed_encode(
    const BittensorMetalEvmEip2930Transaction *transaction,
    const BittensorMetalEcdsaSignature *signature,
    BittensorMetalMutSlice out,
    size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_evm_eip1559_transaction_signed_encode(
    const BittensorMetalEvmEip1559Transaction *transaction,
    const BittensorMetalEcdsaSignature *signature,
    BittensorMetalMutSlice out,
    size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_evm_eip7702_transaction_signed_encode(
    const BittensorMetalEvmEip7702Transaction *transaction,
    const BittensorMetalEcdsaSignature *signature,
    BittensorMetalMutSlice out,
    size_t *out_written);

/** Recover from canonical EIP-155 legacy or typed 0x01/0x02/0x04 transactions.
 * Requires low-S signatures, legacy v >= 37, and derived chain IDs fitting uint64_t. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_evm_transaction_sender_recover(BittensorMetalSlice signed_transaction,
                                               BittensorMetalH160 *out_sender);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_evm_h160_from_public_key(
    const uint8_t
        uncompressed_public_key[BITTENSOR_METAL_EVM_PUBLIC_KEY_BYTES],
    BittensorMetalH160 *out_address);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_evm_h160_from_private_key(const BittensorMetalEcdsaPrivateKey *private_key,
                                          BittensorMetalH160 *out_address);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_evm_account_id_from_h160(const BittensorMetalH160 *h160,
                                         BittensorMetalAccountId32 *out_account_id);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_evm_association_message_hash(const BittensorMetalAccountId32 *hotkey,
                                             uint64_t block_number,
                                             BittensorMetalH256 *out_hash);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_evm_association_sign(const BittensorMetalAccountId32 *hotkey,
                                     uint64_t block_number,
                                     const BittensorMetalEcdsaPrivateKey *private_key,
                                     BittensorMetalEcdsaSignature *out_signature);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_evm_association_recover(const BittensorMetalAccountId32 *hotkey,
                                        uint64_t block_number,
                                        const BittensorMetalEcdsaSignature *signature,
                                        BittensorMetalH160 *out_evm_key);

/** Binary fields for one `eth_call` or `eth_estimateGas` request. */
typedef struct BittensorMetalRpcEvmCall {
  BittensorMetalOptionalH160 from;
  BittensorMetalOptionalH160 to;
  BittensorMetalU256 value_le;
  BittensorMetalSlice data;
  BittensorMetalBool value_present;
} BittensorMetalRpcEvmCall;

typedef uint8_t BittensorMetalRpcBlockNumberOrHashKind;
#define BITTENSOR_METAL_RPC_BLOCK_NUMBER_OR_HASH_NUMBER 0u
#define BITTENSOR_METAL_RPC_BLOCK_NUMBER_OR_HASH_HASH 1u
#define BITTENSOR_METAL_RPC_BLOCK_NUMBER_OR_HASH_LATEST 2u
#define BITTENSOR_METAL_RPC_BLOCK_NUMBER_OR_HASH_EARLIEST 3u
#define BITTENSOR_METAL_RPC_BLOCK_NUMBER_OR_HASH_PENDING 4u
#define BITTENSOR_METAL_RPC_BLOCK_NUMBER_OR_HASH_SAFE 5u
#define BITTENSOR_METAL_RPC_BLOCK_NUMBER_OR_HASH_FINALIZED 6u

/** One caller-selected Frontier block number, hash, or named state. */
typedef struct BittensorMetalRpcBlockNumberOrHash {
  BittensorMetalRpcBlockNumberOrHashKind kind;
  union {
    uint64_t number;
    struct {
      BittensorMetalH256 hash;
      BittensorMetalBool require_canonical;
    } hash;
  } value;
} BittensorMetalRpcBlockNumberOrHash;

/** Borrowed JSON source ranges from one subscription notification.
 *
 *  All fields point into the `notification` input and remain valid while that
 *  input remains unchanged. */
typedef struct BittensorMetalRpcNotification {
  BittensorMetalSlice method_json;
  BittensorMetalSlice subscription;
  BittensorMetalSlice result_json;
} BittensorMetalRpcNotification;

/** JSON-RPC error code and message borrowed from the response JSON. */
typedef struct BittensorMetalRpcError {
  int64_t code;
  BittensorMetalSlice message;
} BittensorMetalRpcError;

typedef struct BittensorMetalRpcOptionalStorageValueExtent {
  size_t byte_count;
  BittensorMetalBool present;
} BittensorMetalRpcOptionalStorageValueExtent;

typedef struct BittensorMetalOptionalH256 {
  BittensorMetalH256 value;
  BittensorMetalBool present;
} BittensorMetalOptionalH256;

/** Borrowed `system_properties` result.
 *
 *  `token_symbol_escaped` points into the JSON input and remains escaped; it is
 *  not a decoded string value. Keep the JSON unchanged while using the slice.
 *  `ss58_format_present` is false when the node omits `ss58Format`; Metal does
 *  not supply a default. */
typedef struct BittensorMetalRpcSystemProperties {
  BittensorMetalSlice token_symbol_escaped;
  uint32_t token_decimals;
  uint16_t ss58_format;
  BittensorMetalBool ss58_format_present;
} BittensorMetalRpcSystemProperties;

typedef struct BittensorMetalRpcBtauthRequest {
  BittensorMetalSlice method;
  BittensorMetalSlice target;
  BittensorMetalSlice body;
  uint64_t nonce_ns;
  BittensorMetalSlice sender;
  const BittensorMetalSlice *receiver; /**< NULL: receiver absent. */
} BittensorMetalRpcBtauthRequest;

/** Encode the canonical eight-line btauth/1 signing payload. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_btauth_payload_ed25519_encode(const BittensorMetalRpcBtauthRequest *request,
                                                  BittensorMetalMutSlice out,
                                                  size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_btauth_payload_sr25519_encode(const BittensorMetalRpcBtauthRequest *request,
                                                  BittensorMetalMutSlice out,
                                                  size_t *out_written);

/** Encode the HTTP header set for one signed btauth/1 request. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_btauth_headers_ed25519_encode(uint64_t nonce_ns,
                                                  BittensorMetalSlice sender,
                                                  const BittensorMetalSlice *receiver, /* NULL: receiver absent. */
                                                  const BittensorMetalEd25519Signature *signature,
                                                  BittensorMetalMutSlice out,
                                                  size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_btauth_headers_sr25519_encode(uint64_t nonce_ns,
                                                  BittensorMetalSlice sender,
                                                  const BittensorMetalSlice *receiver, /* NULL: receiver absent. */
                                                  const BittensorMetalSr25519Signature *signature,
                                                  BittensorMetalMutSlice out,
                                                  size_t *out_written);

#define BITTENSOR_METAL_RPC_BTAUTH_HASHED_SIGNATURE_BYTES 138u

typedef uint32_t BittensorMetalRpcBtauthScheme;
#define BITTENSOR_METAL_RPC_BTAUTH_SCHEME_SR25519 0u
#define BITTENSOR_METAL_RPC_BTAUTH_SCHEME_ED25519 1u
#define BITTENSOR_METAL_RPC_BTAUTH_SCHEME_HASHED 2u
#define BITTENSOR_METAL_RPC_BTAUTH_SCHEME_HASHED_ED25519 3u

typedef uint32_t BittensorMetalRpcBtauthReceiverPolicy;
#define BITTENSOR_METAL_RPC_BTAUTH_RECEIVER_REQUIRED 0u
#define BITTENSOR_METAL_RPC_BTAUTH_RECEIVER_OPTIONAL 1u

typedef struct BittensorMetalRpcBtauthHashedSignature {
  uint8_t bytes[BITTENSOR_METAL_RPC_BTAUTH_HASHED_SIGNATURE_BYTES];
} BittensorMetalRpcBtauthHashedSignature;

typedef struct BittensorMetalRpcBtauthHashedEnvelopeInput {
  uint64_t generation;
  BittensorMetalSubtensorHashedCommitment initial_commitment;
  uint8_t public_key[32];
  uint8_t signature[64];
  BittensorMetalRpcBtauthScheme scheme;
  uint32_t reserved;
} BittensorMetalRpcBtauthHashedEnvelopeInput;

typedef struct BittensorMetalRpcBtauthDecodedHeaders {
  uint64_t nonce_ns;
  BittensorMetalSlice sender;
  BittensorMetalSlice receiver;
  BittensorMetalSlice signature;
  BittensorMetalRpcBtauthScheme scheme;
  BittensorMetalBool has_receiver;
  uint8_t reserved[3];
} BittensorMetalRpcBtauthDecodedHeaders;

typedef struct BittensorMetalRpcBtauthVerifyRequest {
  BittensorMetalSlice method;
  BittensorMetalSlice target;
  BittensorMetalSlice body;
  BittensorMetalSlice server_hotkey;
  BittensorMetalRpcBtauthScheme expected_scheme;
  BittensorMetalRpcBtauthReceiverPolicy receiver_policy;
} BittensorMetalRpcBtauthVerifyRequest;

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_btauth_payload_hashed_encode(const BittensorMetalRpcBtauthRequest *request,
                                                 BittensorMetalMutSlice out,
                                                 size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_btauth_payload_hashed_ed25519_encode(
    const BittensorMetalRpcBtauthRequest *request,
    BittensorMetalMutSlice out,
    size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_btauth_headers_hashed_encode(
    uint64_t nonce_ns,
    BittensorMetalSlice sender,
    const BittensorMetalSlice *receiver, /* NULL: receiver absent. */
    const BittensorMetalRpcBtauthHashedSignature *envelope,
    BittensorMetalMutSlice out,
    size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_btauth_headers_hashed_ed25519_encode(
    uint64_t nonce_ns,
    BittensorMetalSlice sender,
    const BittensorMetalSlice *receiver, /* NULL: receiver absent. */
    const BittensorMetalRpcBtauthHashedSignature *envelope,
    BittensorMetalMutSlice out,
    size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_btauth_hashed_envelope_encode(
    const BittensorMetalRpcBtauthHashedEnvelopeInput *input,
    BittensorMetalRpcBtauthHashedSignature *out_envelope,
    BittensorMetalAccountId32 *out_account_id);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_btauth_headers_decode(BittensorMetalSlice headers,
                                          BittensorMetalMutSlice signature_out,
                                          BittensorMetalRpcBtauthDecodedHeaders *out_headers);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_btauth_request_verify(
    const BittensorMetalRpcBtauthVerifyRequest *request,
    const BittensorMetalRpcBtauthDecodedHeaders *headers,
    BittensorMetalScratch scratch,
    size_t *out_scratch_required);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_eth_get_transaction_count_request_encode(
    const BittensorMetalH160 *address,
    const BittensorMetalRpcBlockNumberOrHash *block,
    uint64_t id,
    BittensorMetalMutSlice out,
    size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_eth_get_transaction_count_result_decode(BittensorMetalSlice json,
                                                            BittensorMetalU256 *out_quantity_le);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_eth_gas_price_request_encode(uint64_t id,
                                                 BittensorMetalMutSlice out,
                                                 size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_eth_gas_price_result_decode(BittensorMetalSlice json,
                                                BittensorMetalU256 *out_quantity_le);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_eth_estimate_gas_request_encode(const BittensorMetalRpcEvmCall *call,
                                                    const BittensorMetalRpcBlockNumberOrHash *block,
                                                    uint64_t id,
                                                    BittensorMetalMutSlice out,
                                                    size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_eth_estimate_gas_result_decode(BittensorMetalSlice json,
                                                   BittensorMetalU256 *out_quantity_le);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_eth_call_request_encode(const BittensorMetalRpcEvmCall *call,
                                            const BittensorMetalRpcBlockNumberOrHash *block,
                                            uint64_t id,
                                            BittensorMetalMutSlice out,
                                            size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_eth_call_result_decode(BittensorMetalSlice json,
                                           BittensorMetalMutSlice out,
                                           size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_eth_send_raw_transaction_request_encode(BittensorMetalSlice signed_transaction,
                                                            uint64_t id,
                                                            BittensorMetalMutSlice out,
                                                            size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_eth_send_raw_transaction_result_decode(BittensorMetalSlice json,
                                                           BittensorMetalH256 *out_hash);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_author_submit_and_watch_extrinsic_request_encode(
    BittensorMetalSlice signed_extrinsic,
    uint64_t id,
    BittensorMetalMutSlice out,
    size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_author_unwatch_extrinsic_request_encode(BittensorMetalSlice subscription,
                                                            uint64_t id,
                                                            BittensorMetalMutSlice out,
                                                            size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_chain_subscribe_finalized_heads_request_encode(uint64_t id,
                                                                   BittensorMetalMutSlice out,
                                                                   size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_chain_unsubscribe_finalized_heads_request_encode(
    BittensorMetalSlice subscription,
    uint64_t id,
    BittensorMetalMutSlice out,
    size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_system_properties_request_encode(uint64_t id,
                                                     BittensorMetalMutSlice out,
                                                     size_t *out_written);
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_system_properties_result_decode(
    BittensorMetalSlice json,
    BittensorMetalRpcSystemProperties *out_properties);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_hex_encode(BittensorMetalSlice value,
                               BittensorMetalMutSlice out,
                               size_t *out_written);
/** Decode all hexadecimal text with an optional `0x` prefix.
 *
 *  RPC_RESULT_MALFORMED reports malformed text and preserves outputs. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_hex_decode(BittensorMetalSlice text,
                               BittensorMetalMutSlice out,
                               size_t *out_written);

/** Decoded Substrate header and its packed digest requirement. */
typedef struct BittensorMetalRpcHeader {
  BittensorMetalH256 parent_hash;
  uint64_t number;
  BittensorMetalH256 state_root;
  BittensorMetalH256 extrinsics_root;
  BittensorMetalByteSequenceExtent digest;
} BittensorMetalRpcHeader;

/** Decoded Substrate block and its packed extrinsic requirement. */
typedef struct BittensorMetalRpcBlock {
  BittensorMetalRpcHeader header;
  BittensorMetalByteSequenceExtent extrinsics;
} BittensorMetalRpcBlock;

typedef struct BittensorMetalRpcOptionalHeader {
  BittensorMetalRpcHeader value;
  BittensorMetalBool present;
} BittensorMetalRpcOptionalHeader;

typedef struct BittensorMetalRpcOptionalBlock {
  BittensorMetalRpcBlock value;
  BittensorMetalBool present;
} BittensorMetalRpcOptionalBlock;

typedef uint8_t BittensorMetalRpcDispatchClass;
#define BITTENSOR_METAL_RPC_DISPATCH_CLASS_NORMAL 0u
#define BITTENSOR_METAL_RPC_DISPATCH_CLASS_OPERATIONAL 1u
#define BITTENSOR_METAL_RPC_DISPATCH_CLASS_MANDATORY 2u

typedef struct BittensorMetalRpcRuntimeDispatch {
  uint64_t ref_time;
  uint64_t proof_size;
  BittensorMetalRpcDispatchClass class_;
  BittensorMetalU128 partial_fee;
} BittensorMetalRpcRuntimeDispatch;

/** Borrowed runtime-version result.
 *
 *  The escaped name slices and `apis_json` point into the JSON input. Keep that
 *  input unchanged while using them; escaped names are source representations,
 *  not decoded string values. */
typedef struct BittensorMetalRpcRuntimeVersion {
  BittensorMetalSlice spec_name_escaped;
  BittensorMetalSlice impl_name_escaped;
  BittensorMetalSlice apis_json;
  size_t api_count;
  uint32_t authoring_version;
  uint32_t spec_version;
  uint32_t impl_version;
  uint32_t transaction_version;
  uint8_t system_version;
} BittensorMetalRpcRuntimeVersion;

typedef struct BittensorMetalH256MutSlice {
  BittensorMetalH256 *ptr;
  size_t len;
} BittensorMetalH256MutSlice;

/** One decoded storage change and its packed-byte requirements. */
typedef struct BittensorMetalRpcStorageChange {
  size_t block_index;
  size_t key_size;
  size_t value_size;
  BittensorMetalBool value_present;
} BittensorMetalRpcStorageChange;

typedef struct BittensorMetalRpcStorageChangeMutSlice {
  BittensorMetalRpcStorageChange *ptr;
  size_t len;
} BittensorMetalRpcStorageChangeMutSlice;

/** Aggregate requirements for a decoded storage-change response. */
typedef struct BittensorMetalRpcStorageChangeExtent {
  size_t block_count;
  size_t change_count;
  size_t byte_count;
} BittensorMetalRpcStorageChangeExtent;

/** Decoded read-proof header and packed proof-node requirement. */
typedef struct BittensorMetalRpcReadProof {
  BittensorMetalH256 at;
  BittensorMetalByteSequenceExtent proof;
} BittensorMetalRpcReadProof;

typedef uint8_t BittensorMetalRpcResponseKind;
#define BITTENSOR_METAL_RPC_RESPONSE_RESULT 0u
#define BITTENSOR_METAL_RPC_RESPONSE_ERROR 1u

/** Borrowed result or error JSON from one validated JSON-RPC response. */
typedef struct BittensorMetalRpcResponse {
  BittensorMetalSlice json;
  BittensorMetalRpcResponseKind kind;
  int64_t error_code;
} BittensorMetalRpcResponse;

/** Build one deterministic `state_call` JSON-RPC request. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_state_call_request_encode(const BittensorMetalMetadataRuntimeApiMethod *method,
                                              BittensorMetalSlice encoded_params,
                                              const BittensorMetalH256 *at, /* NULL: no explicit block hash. */
                                              uint64_t id,
                                              BittensorMetalMutSlice out,
                                              size_t *out_written);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_state_get_storage_request_encode(BittensorMetalSlice key,
                                                     const BittensorMetalH256 *at, /* NULL: no explicit block hash. */
                                                     uint64_t id,
                                                     BittensorMetalMutSlice out,
                                                     size_t *out_written);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_state_get_runtime_version_request_encode(const BittensorMetalH256 *at, /* NULL: no explicit block hash. */
                                                             uint64_t id,
                                                             BittensorMetalMutSlice out,
                                                             size_t *out_written);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_author_submit_extrinsic_request_encode(BittensorMetalSlice signed_extrinsic,
                                                           uint64_t id,
                                                           BittensorMetalMutSlice out,
                                                           size_t *out_written);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_system_account_next_index_request_encode(BittensorMetalSlice address,
                                                             uint64_t id,
                                                             BittensorMetalMutSlice out,
                                                             size_t *out_written);

/** @param block_number Optional block number; NULL means the latest block. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_chain_get_block_hash_request_encode(const uint64_t *block_number,
                                                        uint64_t id,
                                                        BittensorMetalMutSlice out,
                                                        size_t *out_written);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_chain_get_finalized_head_request_encode(uint64_t id,
                                                            BittensorMetalMutSlice out,
                                                            size_t *out_written);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_chain_get_header_request_encode(const BittensorMetalH256 *at, /* NULL: no explicit block hash. */
                                                    uint64_t id,
                                                    BittensorMetalMutSlice out,
                                                    size_t *out_written);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_chain_get_block_request_encode(const BittensorMetalH256 *at, /* NULL: no explicit block hash. */
                                                   uint64_t id,
                                                   BittensorMetalMutSlice out,
                                                   size_t *out_written);

/** @param start_key NULL means no start key. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_state_get_keys_paged_request_encode(BittensorMetalSlice prefix,
                                                        uint32_t count,
                                                        const BittensorMetalSlice *start_key,
                                                        const BittensorMetalH256 *at, /* NULL: no explicit block hash. */
                                                        uint64_t id,
                                                        BittensorMetalMutSlice out,
                                                        size_t *out_written);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_state_query_storage_at_request_encode(BittensorMetalSliceSlice keys,
                                                          const BittensorMetalH256 *at, /* NULL: no explicit block hash. */
                                                          uint64_t id,
                                                          BittensorMetalMutSlice out,
                                                          size_t *out_written);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_state_get_read_proof_request_encode(BittensorMetalSliceSlice keys,
                                                        const BittensorMetalH256 *at, /* NULL: no explicit block hash. */
                                                        uint64_t id,
                                                        BittensorMetalMutSlice out,
                                                        size_t *out_written);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_metadata_at_version_request_encode(uint32_t version,
                                                       const BittensorMetalH256 *at, /* NULL: no explicit block hash. */
                                                       uint64_t id,
                                                       BittensorMetalMutSlice out,
                                                       size_t *out_written);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_payment_query_info_request_encode(BittensorMetalSlice extrinsic,
                                                      const BittensorMetalH256 *at, /* NULL: no explicit block hash. */
                                                      uint64_t id,
                                                      BittensorMetalMutSlice out,
                                                      size_t *out_written);

/** Validate one JSON-RPC envelope and borrow its result or error JSON.
 *
 *  `out_response->json` points into `response` and lives while `response` remains
 *  unchanged. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_response_decode(BittensorMetalSlice response,
                                    uint64_t expected_id,
                                    BittensorMetalRpcResponse *out_response);

/** Validate and borrow the three JSON values in a JSON-RPC notification.
 *
 *  Every returned slice points into `notification` and lives while that input
 *  remains unchanged. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_notification_decode(BittensorMetalSlice notification,
                                        BittensorMetalRpcNotification *out_notification);

/** Decode one JSON-RPC error object and borrow its still-escaped message.
 *
 *  `message` points into `json` and lives while `json` remains unchanged. It is
 *  escaped source representation, not a decoded string value. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_error_result_decode(BittensorMetalSlice json,
                                        BittensorMetalRpcError *out_error);

/** Decode `state_call` result JSON returned by the response parser. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_state_call_result_decode(BittensorMetalSlice json,
                                             BittensorMetalMutSlice out,
                                             size_t *out_written);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_state_get_storage_result_decode(BittensorMetalSlice json,
                                                    BittensorMetalMutSlice out,
                                                    BittensorMetalRpcOptionalStorageValueExtent
                                                        *out_result);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_author_submit_extrinsic_result_decode(BittensorMetalSlice json,
                                                          BittensorMetalH256 *out_hash);

/** Decode a subscription id borrowed from the result JSON. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_author_submit_and_watch_extrinsic_result_decode(
    BittensorMetalSlice json,
    BittensorMetalSlice *out_subscription);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_author_unwatch_extrinsic_result_decode(BittensorMetalSlice json,
                                                           BittensorMetalBool *out_removed);

/** Decode a subscription id borrowed from the result JSON. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_chain_subscribe_finalized_heads_result_decode(
    BittensorMetalSlice json,
    BittensorMetalSlice *out_subscription);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_chain_unsubscribe_finalized_heads_result_decode(
    BittensorMetalSlice json,
    BittensorMetalBool *out_removed);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_system_account_next_index_result_decode(BittensorMetalSlice json,
                                                            uint64_t *out_index);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_chain_get_block_hash_result_decode(BittensorMetalSlice json,
                                                       BittensorMetalOptionalH256 *out_result);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_chain_get_finalized_head_result_decode(BittensorMetalSlice json,
                                                           BittensorMetalH256 *out_hash);

/** On `OUTPUT_TOO_SMALL`, only `out_result->value.digest` changes to report
 *  the exact required count and byte extent. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_chain_get_header_result_decode(BittensorMetalSlice json,
                                                   BittensorMetalMutSlice out_digest_bytes,
                                                   BittensorMetalSizeMutSlice out_digest_lengths,
                                                   BittensorMetalRpcOptionalHeader *out_result);

/** On `OUTPUT_TOO_SMALL`, only the digest and extrinsic extents in `out_result`
 *  change to report their exact required counts and byte extents. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_chain_get_block_result_decode(BittensorMetalSlice json,
                                                  BittensorMetalMutSlice out_digest_bytes,
                                                  BittensorMetalSizeMutSlice out_digest_lengths,
                                                  BittensorMetalMutSlice out_extrinsic_bytes,
                                                  BittensorMetalSizeMutSlice out_extrinsic_lengths,
                                                  BittensorMetalRpcOptionalBlock *out_result);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_payment_query_info_result_decode(BittensorMetalSlice json,
                                                     BittensorMetalRpcRuntimeDispatch *out_info);

/** On `OUTPUT_TOO_SMALL`, `out_extent` reports the exact required count and
 *  byte extent. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_state_get_keys_paged_result_decode(
    BittensorMetalSlice json,
    BittensorMetalMutSlice out,
    BittensorMetalSizeMutSlice out_lengths,
    BittensorMetalByteSequenceExtent *out_extent);

/** Decode runtime-version name and API source ranges borrowed from `json`.
 *
 *  The borrowed source ranges live while `json` remains unchanged. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_state_get_runtime_version_result_decode(
    BittensorMetalSlice json,
    BittensorMetalRpcRuntimeVersion *out_version);

/** On `OUTPUT_TOO_SMALL`, `out_extent` reports the exact required block,
 *  change, and byte counts. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_state_query_storage_at_result_decode(
    BittensorMetalSlice json,
    BittensorMetalH256MutSlice out_blocks,
    BittensorMetalRpcStorageChangeMutSlice out_changes,
    BittensorMetalMutSlice out,
    BittensorMetalRpcStorageChangeExtent *out_extent);

/** On `OUTPUT_TOO_SMALL`, only `out_proof->proof` changes to report the exact
 *  required count and byte extent. */
BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_state_get_read_proof_result_decode(BittensorMetalSlice json,
                                                       BittensorMetalMutSlice out,
                                                       BittensorMetalSizeMutSlice out_lengths,
                                                       BittensorMetalRpcReadProof *out_proof);

BITTENSOR_METAL_NODISCARD BITTENSOR_METAL_API BittensorMetalStatus
bittensor_metal_rpc_metadata_at_version_result_decode(BittensorMetalSlice json,
                                                      BittensorMetalMutSlice out,
                                                      size_t *out_written);

#ifdef __cplusplus
}
#endif

#endif
