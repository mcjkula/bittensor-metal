#include "bittensor_metal.h"
#include "c_fixtures.h"

#include "hardware/clocks.h"
#include "hardware/flash.h"
#include "hardware/structs/xip.h"
#ifdef PICO_F0
#include "hardware/sync.h"
#endif
#include "hardware/xip_cache.h"
#include "pico/platform.h"
#include "pico/stdio.h"
#include "pico/stdio_usb.h"
#include "pico/stdlib.h"

#include <inttypes.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#define SAMPLE_COUNT 31u
#define SCALE_OPERATIONS 1000u
#define HASH_OPERATIONS 100u
#define STACK_PATTERN 0xa5u
#define STACK_GUARD_BYTES 32u

#ifdef PICO_F0
#define REPORT_SCHEMA 4u
#else
#define REPORT_SCHEMA 3u
#endif

__attribute__((section(".bittensor_metal_identity"), used))
static const char firmware_identity[] = PICO_BUILD_ID ":" PICO_SOURCE_SHA256;

extern uint8_t __StackBottom;
extern uint8_t __StackTop;

static volatile uint32_t benchmark_sink;

static const uint8_t scale_expected[4] = {0x12, 0x34, 0x56, 0x78};
static const uint8_t hash_expected[BITTENSOR_METAL_CRYPTO_HASH256_BYTES] = {
    0x89, 0xeb, 0x0d, 0x6a, 0x8a, 0x69, 0x1d, 0xae,
    0x2c, 0xd1, 0x5e, 0xd0, 0x36, 0x99, 0x31, 0xce,
    0x0a, 0x94, 0x9e, 0xca, 0xfa, 0x5c, 0x3f, 0x93,
    0xf8, 0x12, 0x18, 0x33, 0x64, 0x6e, 0x15, 0xc3,
};

static volatile uint32_t *const demcr = (volatile uint32_t *)0xe000edfc;
static volatile uint32_t *const dwt_ctrl = (volatile uint32_t *)0xe0001000;
static volatile uint32_t *const dwt_cyccnt = (volatile uint32_t *)0xe0001004;

static void cycle_counter_init(void) {
  *demcr |= 1u << 24;
  *dwt_cyccnt = 0;
  *dwt_ctrl |= 1u;
}

static uint32_t cycles(void) { return *dwt_cyccnt; }

static uint32_t __attribute__((noipa)) checksum(const uint8_t *bytes,
                                                size_t length) {
  uint32_t value = 2166136261u;
  for (size_t index = 0; index < length; ++index) {
    value ^= bytes[index];
    value *= 16777619u;
  }
  return value;
}

static uintptr_t stack_prepare(void) {
  uintptr_t stack_pointer;
  __asm__ volatile("mov %0, sp" : "=r"(stack_pointer));
  const uintptr_t bottom = (uintptr_t)&__StackBottom;
  const uintptr_t top = (uintptr_t)&__StackTop;
  if (stack_pointer <= bottom + STACK_GUARD_BYTES || stack_pointer > top)
    return 0;
  uintptr_t cursor = bottom;
  const uintptr_t end = stack_pointer - STACK_GUARD_BYTES;
  while (cursor < end) {
    *(volatile uint8_t *)cursor = STACK_PATTERN;
    ++cursor;
  }
  return end;
}

static uint32_t stack_used(uintptr_t end) {
  uintptr_t cursor = (uintptr_t)&__StackBottom;
  const uintptr_t top = (uintptr_t)&__StackTop;
  while (cursor < end && *(volatile uint8_t *)cursor == STACK_PATTERN)
    ++cursor;
  return (uint32_t)(top - cursor);
}

static BittensorMetalShieldEncapsulationKey shield_encapsulation_key;
static BittensorMetalShieldDecapsulationKey shield_decapsulation_key;
static BITTENSOR_METAL_ALIGN(2)
    uint8_t shield_scratch[3200];
static uint8_t shield_ciphertext_output[sizeof(shield_exact_max_ciphertext)];
static uint8_t shield_plaintext_output[sizeof(shield_exact_max_ciphertext) -
                                      (sizeof(shield_ciphertext) - sizeof(shield_plaintext))];

static bool all_equal(const uint8_t *bytes, size_t length, uint8_t value) {
  for (size_t index = 0; index < length; ++index)
    if (bytes[index] != value) return false;
  return true;
}

static bool measure_shield(uint32_t stack_bytes[3], uintptr_t caller[3],
                           uintptr_t painted[3]) {
  BittensorMetalShieldKeygenSeed key_seed;
  BittensorMetalShieldEncryptSeed encrypt_seed;
  memcpy(key_seed.d, mlkem_d, sizeof(key_seed.d));
  memcpy(key_seed.z, mlkem_z, sizeof(key_seed.z));
  memcpy(encrypt_seed.m, shield_exact_max_m, sizeof(encrypt_seed.m));
  memcpy(encrypt_seed.nonce, shield_exact_max_nonce, sizeof(encrypt_seed.nonce));
  __asm__ volatile("mov %0, sp" : "=r"(caller[0]) : : "memory");
  painted[0] = stack_prepare();
  if (painted[0] == 0) return false;
  BittensorMetalStatus status = bittensor_metal_shield_keygen(
      &key_seed, (BittensorMetalScratch){shield_scratch, sizeof(shield_scratch)},
      &shield_encapsulation_key, &shield_decapsulation_key);
  stack_bytes[0] = stack_used(painted[0]);
  if (status != BITTENSOR_METAL_STATUS_OK ||
      memcmp(shield_encapsulation_key.bytes, mlkem_ek, sizeof(mlkem_ek)) != 0 ||
      memcmp(shield_decapsulation_key.bytes, mlkem_dk, sizeof(mlkem_dk)) != 0)
    return false;

  memset(shield_plaintext_output, 0x42, sizeof(shield_plaintext_output));
  memset(shield_ciphertext_output, 0xcc, sizeof(shield_ciphertext_output));
  size_t written = SIZE_MAX;
  if (bittensor_metal_shield_encrypt(
          &shield_encapsulation_key, BITTENSOR_METAL_SLICE(shield_plaintext_output, sizeof(shield_plaintext_output)),
          &encrypt_seed, (BittensorMetalScratch){shield_scratch, sizeof(shield_scratch)},
          (BittensorMetalMutSlice){shield_ciphertext_output, sizeof(shield_ciphertext_output) - 1u}, &written) !=
          BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL ||
      written != sizeof(shield_ciphertext_output) ||
      !all_equal(shield_ciphertext_output, sizeof(shield_ciphertext_output), 0xcc))
    return false;
  __asm__ volatile("mov %0, sp" : "=r"(caller[1]) : : "memory");
  painted[1] = stack_prepare();
  if (painted[1] == 0) return false;
  status = bittensor_metal_shield_encrypt(
      &shield_encapsulation_key, BITTENSOR_METAL_SLICE(shield_plaintext_output, sizeof(shield_plaintext_output)),
      &encrypt_seed, (BittensorMetalScratch){shield_scratch, sizeof(shield_scratch)},
      BITTENSOR_METAL_BUF(shield_ciphertext_output), &written);
  stack_bytes[1] = stack_used(painted[1]);
  if (status != BITTENSOR_METAL_STATUS_OK || written != sizeof(shield_ciphertext_output) ||
      memcmp(shield_ciphertext_output, shield_exact_max_ciphertext, sizeof(shield_ciphertext_output)) != 0)
    return false;

  memset(shield_plaintext_output, 0xcc, sizeof(shield_plaintext_output));
  written = SIZE_MAX;
  if (bittensor_metal_shield_unshield(
          &shield_decapsulation_key, BITTENSOR_METAL_SLICE(shield_exact_max_ciphertext, sizeof(shield_exact_max_ciphertext)),
          (BittensorMetalScratch){shield_scratch, sizeof(shield_scratch)},
          (BittensorMetalMutSlice){shield_plaintext_output, sizeof(shield_plaintext_output) - 1u}, &written) !=
          BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL ||
      written != sizeof(shield_plaintext_output) ||
      !all_equal(shield_plaintext_output, sizeof(shield_plaintext_output), 0xcc))
    return false;
  __asm__ volatile("mov %0, sp" : "=r"(caller[2]) : : "memory");
  painted[2] = stack_prepare();
  if (painted[2] == 0) return false;
  status = bittensor_metal_shield_unshield(
      &shield_decapsulation_key, BITTENSOR_METAL_SLICE(shield_exact_max_ciphertext, sizeof(shield_exact_max_ciphertext)),
      (BittensorMetalScratch){shield_scratch, sizeof(shield_scratch)},
      BITTENSOR_METAL_BUF(shield_plaintext_output), &written);
  stack_bytes[2] = stack_used(painted[2]);
  if (status != BITTENSOR_METAL_STATUS_OK || written != sizeof(shield_plaintext_output) ||
      !all_equal(shield_plaintext_output, sizeof(shield_plaintext_output), 0x42))
    return false;
  for (size_t index = 0; index < 3; ++index)
    if (stack_bytes[index] >= (uintptr_t)&__StackTop - (uintptr_t)&__StackBottom)
      return false;
  return true;
}

static BITTENSOR_METAL_ALIGN(8)
    uint8_t metadata_workspace[113112];
static BITTENSOR_METAL_ALIGN(8) uint8_t proof_scratch[68264];
#define SHIELD_PROOF_BYTES 4413u

static bool measure_shield_proof(uint32_t *stack_bytes, uintptr_t *caller,
                                 uintptr_t *painted, const BittensorMetalMetadata **out_metadata) {
  const BittensorMetalMetadata *metadata = NULL;
  size_t workspace_required = 0, scratch_required = 0, written = SIZE_MAX;
  uint8_t digest[32];
  __asm__ volatile("mov %0, sp" : "=r"(*caller) : : "memory");
  *painted = stack_prepare();
  if (*painted == 0) return false;
  if (bittensor_metal_metadata_init(BITTENSOR_METAL_SLICE(metadata_bytes, sizeof(metadata_bytes)),
          BITTENSOR_METAL_BUF(metadata_workspace), &workspace_required, &metadata) != BITTENSOR_METAL_STATUS_OK ||
      workspace_required > sizeof(metadata_workspace) ||
      bittensor_metal_metadata_proof_encode_scratch_size(metadata, &scratch_required) != BITTENSOR_METAL_STATUS_OK ||
      scratch_required > sizeof(proof_scratch))
    return false;
  memset(shield_ciphertext_output, 0xcc, sizeof(shield_ciphertext_output));
  const BittensorMetalShieldProofInput shield_proof_input = {
      BITTENSOR_METAL_SLICE(metadata_call, sizeof(metadata_call)),
      BITTENSOR_METAL_SLICE(header_extension, sizeof(header_extension)),
      BITTENSOR_METAL_SLICE(header_implicit, sizeof(header_implicit)),
      BITTENSOR_METAL_SLICE(shield_outer_extension, sizeof(shield_outer_extension)),
      BITTENSOR_METAL_SLICE(shield_outer_implicit, sizeof(shield_outer_implicit)),
      9u, BITTENSOR_METAL_LIT("TAO")};
  if (bittensor_metal_shield_proof_encode(metadata, &shield_proof_input,
          (BittensorMetalScratch){proof_scratch, sizeof(proof_scratch)}, &scratch_required,
          (BittensorMetalMutSlice){shield_ciphertext_output, SHIELD_PROOF_BYTES - 1u},
          &written, digest) != BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL ||
      written != SHIELD_PROOF_BYTES ||
      !all_equal(shield_ciphertext_output, sizeof(shield_ciphertext_output), 0xcc))
    return false;
  const BittensorMetalStatus status = bittensor_metal_shield_proof_encode(metadata, &shield_proof_input,
      (BittensorMetalScratch){proof_scratch, sizeof(proof_scratch)}, &scratch_required,
      (BittensorMetalMutSlice){shield_ciphertext_output, SHIELD_PROOF_BYTES}, &written, digest);
  if (status != BITTENSOR_METAL_STATUS_OK || written != SHIELD_PROOF_BYTES ||
      memcmp(digest, metadata_digest, sizeof(digest)) != 0 ||
      !all_equal(shield_ciphertext_output + SHIELD_PROOF_BYTES,
                 sizeof(shield_ciphertext_output) - SHIELD_PROOF_BYTES, 0xcc))
    return false;
  BittensorMetalMetadataProofTransaction *transaction = NULL;
  BittensorMetalH256 verified_digest;
  if (bittensor_metal_metadata_proof_transaction_init(
             (BittensorMetalSlice){shield_ciphertext_output, written},
             BITTENSOR_METAL_SLICE(metadata_call, sizeof(metadata_call)),
             BITTENSOR_METAL_SLICE(header_extension, sizeof(header_extension)),
             BITTENSOR_METAL_SLICE(header_implicit, sizeof(header_implicit)),
             BITTENSOR_METAL_BUF(proof_scratch), &workspace_required, &transaction) != BITTENSOR_METAL_STATUS_OK ||
      bittensor_metal_metadata_proof_transaction_digest(transaction, &verified_digest) != BITTENSOR_METAL_STATUS_OK ||
      memcmp(verified_digest.bytes, metadata_digest, sizeof(verified_digest.bytes)) != 0)
    return false;
  *stack_bytes = stack_used(*painted);
  if (*stack_bytes >= (uintptr_t)&__StackTop - (uintptr_t)&__StackBottom)
    return false;
  *out_metadata = metadata;
  return true;
}

static bool __attribute__((noinline)) measure_retained_shield(const BittensorMetalMetadata *metadata,
                                     uint8_t scheme, bool maximum, uint32_t *stack_bytes,
                                     uintptr_t *caller, uintptr_t *painted,
                                     size_t *out_written) {
  BittensorMetalEd25519Seed ed_seed;
  BittensorMetalSr25519MiniSecret mini_secret;
  BittensorMetalSr25519Keypair keypair;
  BittensorMetalSr25519SigningEntropy entropy;
  BittensorMetalEcdsaPrivateKey private_key;
  BittensorMetalEd25519Signature ed_signature;
  BittensorMetalSr25519Signature sr_signature;
  BittensorMetalEcdsaSignature ecdsa_signature_value;
  BittensorMetalAccountId32 account, returned;
  BittensorMetalH256 hash;
  BittensorMetalShieldEncryptSeed encrypt_seed;
  uint8_t message[256], inner_message[256];
  size_t message_len = 0, inner_len = 0, required = 0, expected_len = 0, written = 0;
  uint8_t *output = proof_scratch + 20000u;
  uint8_t *expected = proof_scratch + 28400u;
  memcpy(encrypt_seed.m, shield_m, sizeof(encrypt_seed.m));
  memcpy(encrypt_seed.nonce, shield_nonce, sizeof(encrypt_seed.nonce));
  __asm__ volatile("mov %0, sp" : "=r"(*caller) : : "memory");
  *painted = stack_prepare();
  if (*painted == 0) return false;
  switch (scheme) {
    case 0u:
      memcpy(ed_seed.bytes, ed25519_seed, sizeof(ed_seed.bytes));
      memcpy(account.bytes, ed25519_public, sizeof(account.bytes));
      break;
    case 1u:
      memcpy(mini_secret.bytes, sr25519_seed, sizeof(mini_secret.bytes));
      memcpy(entropy.bytes, sr25519_entropy, sizeof(entropy.bytes));
      memcpy(account.bytes, sr25519_public, sizeof(account.bytes));
      if (bittensor_metal_crypto_sr25519_keypair_from_mini_secret(&mini_secret, &keypair) != BITTENSOR_METAL_STATUS_OK)
        return false;
      break;
    case 2u:
      memcpy(private_key.bytes, ecdsa_private_key, sizeof(private_key.bytes));
      if (bittensor_metal_crypto_blake2_256_hash(
              BITTENSOR_METAL_SLICE(ecdsa_compressed_public_key, sizeof(ecdsa_compressed_public_key)), account.bytes) != BITTENSOR_METAL_STATUS_OK)
        return false;
      break;
    default: return false;
  }
  BittensorMetalSlice extension_input = BITTENSOR_METAL_SLICE(header_extension, sizeof(header_extension));
  BittensorMetalSlice outer_extension_input = BITTENSOR_METAL_SLICE(shield_outer_extension, sizeof(shield_outer_extension));
  if (maximum) {
    uint8_t nonce_bytes[5], outer_nonce_bytes[5], tip_bytes[9], implicit_bytes[105];
    size_t nonce_len = 0u, outer_nonce_len = 0u, tip_len = 0u;
    if (bittensor_metal_scale_compact_u64_encode(UINT32_MAX, BITTENSOR_METAL_BUF(nonce_bytes), &nonce_len) != BITTENSOR_METAL_STATUS_OK) return false;
    if (bittensor_metal_scale_compact_u64_encode(UINT32_MAX - 1u, BITTENSOR_METAL_BUF(outer_nonce_bytes), &outer_nonce_len) != BITTENSOR_METAL_STATUS_OK) return false;
    if (bittensor_metal_scale_compact_u64_encode(UINT64_MAX, BITTENSOR_METAL_BUF(tip_bytes), &tip_len) != BITTENSOR_METAL_STATUS_OK) return false;
    if (!(nonce_len == 5u && outer_nonce_len == 5u && tip_len == 9u)) return false;
    for (size_t side = 0u; side < 2u; ++side) {
      BittensorMetalMetadataProofTransaction *source = NULL;
      BittensorMetalMetadataProofTransactionExtensionCursor cursor;
      BittensorMetalMetadataProofTransactionExtension item;
      BittensorMetalRuntimeTransactionExtension values[13];
      BittensorMetalBool has_value = 0u;
      size_t extension_len = 0u, implicit_len = 0u;
      const BittensorMetalSlice source_extension = side == 0u ?
          BITTENSOR_METAL_SLICE(header_extension, sizeof(header_extension)) :
          BITTENSOR_METAL_SLICE(shield_outer_extension, sizeof(shield_outer_extension));
      const BittensorMetalSlice source_implicit = side == 0u ?
          BITTENSOR_METAL_SLICE(header_implicit, sizeof(header_implicit)) :
          BITTENSOR_METAL_SLICE(shield_outer_implicit, sizeof(shield_outer_implicit));
      if (bittensor_metal_metadata_proof_transaction_init(((BittensorMetalSlice){shield_ciphertext_output, SHIELD_PROOF_BYTES}), BITTENSOR_METAL_SLICE(metadata_call, sizeof(metadata_call)), source_extension, source_implicit, ((BittensorMetalMutSlice){proof_scratch, 1280u}), &required, &source) != BITTENSOR_METAL_STATUS_OK) return false;
      if (bittensor_metal_metadata_proof_transaction_extension_cursor_init(source, &cursor) != BITTENSOR_METAL_STATUS_OK) return false;
      for (size_t index = 0u; index < 13u; ++index) {
        if (bittensor_metal_metadata_proof_transaction_extension_cursor_next(&cursor, &item, &has_value) != BITTENSOR_METAL_STATUS_OK) return false;
        if (!(has_value == 1u)) return false;
        values[index] = (BittensorMetalRuntimeTransactionExtension){item.identifier, item.extension, item.implicit};
        if (item.identifier.len == sizeof("CheckNonce") - 1u && memcmp(item.identifier.ptr, "CheckNonce", item.identifier.len) == 0)
          values[index].extension = side == 0u ? (BittensorMetalSlice){nonce_bytes, nonce_len} :
              (BittensorMetalSlice){outer_nonce_bytes, outer_nonce_len};
        if (item.identifier.len == sizeof("ChargeTransactionPayment") - 1u && memcmp(item.identifier.ptr, "ChargeTransactionPayment", item.identifier.len) == 0)
          values[index].extension = (BittensorMetalSlice){tip_bytes, tip_len};
      }
      if (bittensor_metal_metadata_proof_transaction_extension_cursor_next(&cursor, &item, &has_value) != BITTENSOR_METAL_STATUS_OK) return false;
      if (!(has_value == 0u)) return false;
      if (bittensor_metal_runtime_transaction_extensions_encode(metadata, (BittensorMetalRuntimeTransactionExtensionSlice){values, 13u}, (BittensorMetalMutSlice){side == 0u ? proof_scratch + 40000u : proof_scratch + 40017u, 17u}, &extension_len, BITTENSOR_METAL_BUF(implicit_bytes), &implicit_len) != BITTENSOR_METAL_STATUS_OK) return false;
      if (!(extension_len == 17u && implicit_len == source_implicit.len && memcmp(implicit_bytes, source_implicit.ptr, implicit_len) == 0)) return false;
    }
    extension_input = (BittensorMetalSlice){proof_scratch + 40000u, 17u};
    outer_extension_input = (BittensorMetalSlice){proof_scratch + 40017u, 17u};
  }
  BittensorMetalShieldOuterTransactionInput outer = {
      outer_extension_input,
      BITTENSOR_METAL_SLICE(shield_outer_implicit, sizeof(shield_outer_implicit)),
      BITTENSOR_METAL_SLICE(header_encoded_header, sizeof(header_encoded_header)),
      {shield_state_nodes, sizeof(shield_state_nodes) / sizeof(shield_state_nodes[0])}, account};
  BittensorMetalSubtensorSigningTransaction *signing = NULL;
  const size_t phases = maximum ? 3u : 2u;
  for (size_t phase = 0; phase < phases; ++phase) {
    BittensorMetalSlice encoded_call = BITTENSOR_METAL_SLICE(metadata_call, sizeof(metadata_call));
    if (maximum) {
      const size_t payload = phase == 0u ? 6924u : 6923u;
      memset(proof_scratch, 0x42, payload);
      size_t field_len = 0, call_len = 0;
      uint32_t error_field = UINT32_MAX;
      BittensorMetalValueEncoderCursor encoder;
      const BittensorMetalMetadataCall call = {BITTENSOR_METAL_LIT("System"), BITTENSOR_METAL_LIT("remark")};
      if (bittensor_metal_scale_bytes_encode((BittensorMetalSlice){proof_scratch, payload},
              (BittensorMetalMutSlice){proof_scratch + 10000u, 10000u}, &field_len) != BITTENSOR_METAL_STATUS_OK ||
          bittensor_metal_metadata_value_encoder_cursor_call_init(metadata, &call,
              BITTENSOR_METAL_BUF(shield_plaintext_output), &encoder) != BITTENSOR_METAL_STATUS_OK ||
          bittensor_metal_metadata_value_encoder_cursor_encoded_push(&encoder,
              (BittensorMetalSlice){proof_scratch + 10000u, field_len}, &call_len) != BITTENSOR_METAL_STATUS_OK ||
          bittensor_metal_metadata_value_encode(&encoder, &call_len, &error_field) != BITTENSOR_METAL_STATUS_OK ||
          call_len != payload + 4u)
        return false;
      encoded_call = (BittensorMetalSlice){shield_plaintext_output, call_len};
    }
    BittensorMetalMetadataProofTransaction *proof_transaction = NULL;
    if (bittensor_metal_metadata_proof_transaction_init(
            (BittensorMetalSlice){shield_ciphertext_output, SHIELD_PROOF_BYTES},
            encoded_call,
            extension_input,
            BITTENSOR_METAL_SLICE(header_implicit, sizeof(header_implicit)),
            (BittensorMetalMutSlice){proof_scratch, 1280u}, &required, &proof_transaction) != BITTENSOR_METAL_STATUS_OK || required > 1280u)
      return false;
    BittensorMetalSubtensorSigningTransactionMeasurement measurement;
    const BittensorMetalSubtensorSigningTransactionInput signing_input = {
        account,
        BITTENSOR_METAL_SLICE(header_encoded_header, sizeof(header_encoded_header)),
        (BittensorMetalSliceSlice){header_state_nodes, sizeof(header_state_nodes) / sizeof(header_state_nodes[0])},
        (BittensorMetalSubtensorCallPreimageInputSlice){NULL, 0u}};
    if (bittensor_metal_subtensor_signing_transaction_init(proof_transaction, &signing_input,
            (BittensorMetalScratch){NULL, 0u}, (BittensorMetalMutSlice){NULL, 0u}, &measurement, NULL) != BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE ||
        measurement.workspace > 256u || measurement.scratch > 192u)
      return false;
    signing = NULL;
    if (bittensor_metal_subtensor_signing_transaction_init(proof_transaction, &signing_input,
            (BittensorMetalScratch){proof_scratch + 1536u, 192u},
            (BittensorMetalMutSlice){proof_scratch + 1280u, 256u}, &measurement, &signing) != BITTENSOR_METAL_STATUS_OK ||
        bittensor_metal_subtensor_signing_transaction_signing_message_encode(signing,
            (BittensorMetalMutSlice){message, sizeof(message)}, &message_len) != BITTENSOR_METAL_STATUS_OK)
      return false;
    if (maximum && phase == 0u) {
      BittensorMetalShieldTransactionMeasurement rejected;
      memset(&rejected, 0xa5, sizeof(rejected));
      const BittensorMetalShieldTransactionMeasurement before = rejected;
      BittensorMetalShieldTransaction *unpublished = NULL;
      if (bittensor_metal_shield_transaction_init(signing, &outer,
              (BittensorMetalScratch){NULL, 0u}, (BittensorMetalMutSlice){NULL, 0u},
              &rejected, &unpublished) != BITTENSOR_METAL_STATUS_INVALID_ARGUMENT ||
          memcmp(&rejected, &before, sizeof(rejected)) != 0 || unpublished != NULL ||
          bittensor_metal_subtensor_signing_transaction_account(signing, &returned) != BITTENSOR_METAL_STATUS_OK ||
          memcmp(returned.bytes, account.bytes, sizeof(account.bytes)) != 0)
        return false;
    }
    if (phase == phases - 1u) break;
    memcpy(inner_message, message, message_len);
    inner_len = message_len;
  switch (scheme) {
    case 0u:
      if (bittensor_metal_crypto_ed25519_sign(&ed_seed, (BittensorMetalSlice){message, message_len}, &ed_signature) != BITTENSOR_METAL_STATUS_OK) return false;
      break;
    case 1u: {
      const BittensorMetalSr25519SignInput input = {BITTENSOR_METAL_LIT("substrate"), {message, message_len}};
      if (bittensor_metal_crypto_sr25519_sign(&keypair, &input, &entropy, &sr_signature) != BITTENSOR_METAL_STATUS_OK) return false;
      break;
    }
    case 2u:
      if (bittensor_metal_crypto_blake2_256_hash((BittensorMetalSlice){message, message_len}, hash.bytes) != BITTENSOR_METAL_STATUS_OK ||
          bittensor_metal_crypto_ecdsa_sign(&private_key, &hash, &ecdsa_signature_value) != BITTENSOR_METAL_STATUS_OK) return false;
      break;
    default: return false;
  }
    const BittensorMetalRuntimeTransaction inner_tx = {
        encoded_call, extension_input,
        BITTENSOR_METAL_SLICE(header_implicit, sizeof(header_implicit))};
    switch (scheme) {
    case 0u:
      if (bittensor_metal_runtime_signed_extrinsic_ed25519_encode(metadata,
              &inner_tx, &account, &ed_signature,
              (BittensorMetalMutSlice){expected, 8400u}, &expected_len) != BITTENSOR_METAL_STATUS_OK) return false;
      break;
    case 1u:
      if (bittensor_metal_runtime_signed_extrinsic_sr25519_encode(metadata,
              &inner_tx, &account, &sr_signature,
              (BittensorMetalMutSlice){expected, 8400u}, &expected_len) != BITTENSOR_METAL_STATUS_OK) return false;
      break;
    case 2u:
      if (bittensor_metal_runtime_signed_extrinsic_ecdsa_encode(metadata,
              &inner_tx, &account, &ecdsa_signature_value,
              (BittensorMetalMutSlice){expected, 8400u}, &expected_len) != BITTENSOR_METAL_STATUS_OK) return false;
      break;
    default: return false;
    }
    if (expected_len == 0 || expected_len > 8400u) return false;
    memset(output, 0xcc, 8400u);
    for (size_t attempt = 0; attempt < 2u; ++attempt) {
      const size_t capacity = expected_len - (attempt == 0u ? 1u : 0u);
      BittensorMetalStatus status;
      switch (scheme) {
    case 0u:
      status = bittensor_metal_subtensor_signing_transaction_signed_extrinsic_ed25519_in_place_encode(
              signing, &ed_signature, (BittensorMetalMutSlice){output, capacity}, &written);
      break;
    case 1u:
      status = bittensor_metal_subtensor_signing_transaction_signed_extrinsic_sr25519_in_place_encode(
              signing, &sr_signature, (BittensorMetalMutSlice){output, capacity}, &written);
      break;
    case 2u:
      status = bittensor_metal_subtensor_signing_transaction_signed_extrinsic_ecdsa_in_place_encode(
              signing, &ecdsa_signature_value, (BittensorMetalMutSlice){output, capacity}, &written);
      break;
    default: return false;
      }
      if (written != expected_len) return false;
      if (attempt == 0u) {
        if (status != BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL || !all_equal(output, 8400u, 0xcc)) return false;
      } else if (status != BITTENSOR_METAL_STATUS_OK || memcmp(output, expected, written) != 0 ||
                 !all_equal(output + written, 8400u - written, 0xcc)) return false;
    }
    if (bittensor_metal_subtensor_signing_transaction_account(signing, &returned) != BITTENSOR_METAL_STATUS_CONSUMED)
      return false;
  }
  BittensorMetalShieldTransactionMeasurement measurement;
  BittensorMetalShieldTransaction *transaction = NULL;
  if (bittensor_metal_shield_transaction_init(signing, &outer, (BittensorMetalScratch){NULL, 0u},
          (BittensorMetalMutSlice){NULL, 0u}, &measurement, NULL) != BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE ||
      measurement.workspace > 18272u || measurement.final_extrinsic_max > 8400u ||
      bittensor_metal_shield_transaction_init(signing, &outer,
          (BittensorMetalScratch){shield_scratch, sizeof(shield_scratch)},
          (BittensorMetalMutSlice){proof_scratch + 1728u, 18272u}, &measurement, &transaction) != BITTENSOR_METAL_STATUS_OK ||
      bittensor_metal_shield_transaction_inner_signing_message_encode(transaction,
          (BittensorMetalMutSlice){message, sizeof(message)}, &message_len) != BITTENSOR_METAL_STATUS_OK ||
      message_len != inner_len || memcmp(message, inner_message, inner_len) != 0)
    return false;
  switch (scheme) {
    case 0u:
      if (bittensor_metal_crypto_ed25519_sign(&ed_seed, (BittensorMetalSlice){message, message_len}, &ed_signature) != BITTENSOR_METAL_STATUS_OK) return false;
      break;
    case 1u: {
      const BittensorMetalSr25519SignInput input = {BITTENSOR_METAL_LIT("substrate"), {message, message_len}};
      if (bittensor_metal_crypto_sr25519_sign(&keypair, &input, &entropy, &sr_signature) != BITTENSOR_METAL_STATUS_OK) return false;
      break;
    }
    case 2u:
      if (bittensor_metal_crypto_blake2_256_hash((BittensorMetalSlice){message, message_len}, hash.bytes) != BITTENSOR_METAL_STATUS_OK ||
          bittensor_metal_crypto_ecdsa_sign(&private_key, &hash, &ecdsa_signature_value) != BITTENSOR_METAL_STATUS_OK) return false;
      break;
    default: return false;
  }
  BittensorMetalShieldEncryptedTransaction *encrypted = NULL;
  switch (scheme) {
    case 0u:
      if (bittensor_metal_shield_transaction_ed25519_encrypt(transaction, &ed_signature, &encrypt_seed,
              (BittensorMetalScratch){shield_scratch, sizeof(shield_scratch)}, &encrypted) != BITTENSOR_METAL_STATUS_OK) return false;
      break;
    case 1u:
      if (bittensor_metal_shield_transaction_sr25519_encrypt(transaction, &sr_signature, &encrypt_seed,
              (BittensorMetalScratch){shield_scratch, sizeof(shield_scratch)}, &encrypted) != BITTENSOR_METAL_STATUS_OK) return false;
      break;
    case 2u:
      if (bittensor_metal_shield_transaction_ecdsa_encrypt(transaction, &ecdsa_signature_value, &encrypt_seed,
              (BittensorMetalScratch){shield_scratch, sizeof(shield_scratch)}, &encrypted) != BITTENSOR_METAL_STATUS_OK) return false;
      break;
    default: return false;
  }
  if (bittensor_metal_shield_encrypted_transaction_outer_signing_message_encode(encrypted,
          (BittensorMetalMutSlice){inner_message, sizeof(inner_message)}, &inner_len) != BITTENSOR_METAL_STATUS_OK || inner_len != 32u)
    return false;
  memcpy(message, inner_message, inner_len);
  message_len = inner_len;
  switch (scheme) {
    case 0u:
      if (bittensor_metal_crypto_ed25519_sign(&ed_seed, (BittensorMetalSlice){message, message_len}, &ed_signature) != BITTENSOR_METAL_STATUS_OK) return false;
      break;
    case 1u: {
      const BittensorMetalSr25519SignInput input = {BITTENSOR_METAL_LIT("substrate"), {message, message_len}};
      if (bittensor_metal_crypto_sr25519_sign(&keypair, &input, &entropy, &sr_signature) != BITTENSOR_METAL_STATUS_OK) return false;
      break;
    }
    case 2u:
      if (bittensor_metal_crypto_blake2_256_hash((BittensorMetalSlice){message, message_len}, hash.bytes) != BITTENSOR_METAL_STATUS_OK ||
          bittensor_metal_crypto_ecdsa_sign(&private_key, &hash, &ecdsa_signature_value) != BITTENSOR_METAL_STATUS_OK) return false;
      break;
    default: return false;
  }
  BittensorMetalStatus status;
  switch (scheme) {
    case 0u:
      status = bittensor_metal_shield_encrypted_transaction_ed25519_in_place_encode(encrypted, &ed_signature,
          (BittensorMetalMutSlice){NULL, 0u}, &written);
      break;
    case 1u:
      status = bittensor_metal_shield_encrypted_transaction_sr25519_in_place_encode(encrypted, &sr_signature,
          (BittensorMetalMutSlice){NULL, 0u}, &written);
      break;
    case 2u:
      status = bittensor_metal_shield_encrypted_transaction_ecdsa_in_place_encode(encrypted, &ecdsa_signature_value,
          (BittensorMetalMutSlice){NULL, 0u}, &written);
      break;
    default: return false;
  }
  if (status != BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL || written == 0 || written > 8400u) return false;
  expected_len = written;
  memset(output, 0xcc, 8400u);
  for (size_t attempt = 0; attempt < 2u; ++attempt) {
    const size_t capacity = expected_len - (attempt == 0u ? 1u : 0u);
    switch (scheme) {
    case 0u:
      status = bittensor_metal_shield_encrypted_transaction_ed25519_in_place_encode(encrypted, &ed_signature,
          (BittensorMetalMutSlice){output, capacity}, &written);
      break;
    case 1u:
      status = bittensor_metal_shield_encrypted_transaction_sr25519_in_place_encode(encrypted, &sr_signature,
          (BittensorMetalMutSlice){output, capacity}, &written);
      break;
    case 2u:
      status = bittensor_metal_shield_encrypted_transaction_ecdsa_in_place_encode(encrypted, &ecdsa_signature_value,
          (BittensorMetalMutSlice){output, capacity}, &written);
      break;
    default: return false;
    }
    if (written != expected_len) return false;
    if (attempt == 0u) {
      if (status != BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL || !all_equal(output, 8400u, 0xcc)) return false;
    } else if (status != BITTENSOR_METAL_STATUS_OK || !all_equal(output + written, 8400u - written, 0xcc)) return false;
  }
  *stack_bytes = stack_used(*painted);
  if (*stack_bytes >= (uintptr_t)&__StackTop - (uintptr_t)&__StackBottom ||
      bittensor_metal_shield_transaction_inner_account(transaction, &returned) != BITTENSOR_METAL_STATUS_CONSUMED)
    return false;
  BittensorMetalExtrinsicCursor cursor;
  BittensorMetalExtrinsicPart part;
  BittensorMetalBool has_value = 0u;
  BittensorMetalSlice outer_call = {NULL, 0u};
  if (bittensor_metal_runtime_extrinsic_cursor_init(metadata,
          (BittensorMetalSlice){output, written}, &cursor) != BITTENSOR_METAL_STATUS_OK) return false;
  size_t parts = 0;
  for (;;) {
    if (bittensor_metal_runtime_extrinsic_cursor_next(&cursor, &part, &has_value) != BITTENSOR_METAL_STATUS_OK) return false;
    if (!has_value) break;
    ++parts;
    if (part.kind == BITTENSOR_METAL_EXTRINSIC_PART_CALL) outer_call = part.encoded;
  }
  if (parts != 16u || outer_call.len <= 1100u || outer_call.ptr[0] != shield_outer_call[0] || outer_call.ptr[1] != shield_outer_call[1] ||
      bittensor_metal_runtime_transaction_signing_message_encode(metadata, outer_call,
          outer_extension_input,
          BITTENSOR_METAL_SLICE(shield_outer_implicit, sizeof(shield_outer_implicit)),
          (BittensorMetalMutSlice){message, sizeof(message)}, &message_len) != BITTENSOR_METAL_STATUS_OK ||
      message_len != inner_len || memcmp(message, inner_message, inner_len) != 0)
    return false;
  const BittensorMetalRuntimeTransaction outer_tx = {
      outer_call, outer_extension_input,
      BITTENSOR_METAL_SLICE(shield_outer_implicit, sizeof(shield_outer_implicit))};
  switch (scheme) {
    case 0u:
      if (bittensor_metal_runtime_signed_extrinsic_ed25519_encode(metadata, &outer_tx,
          &account, &ed_signature,
          (BittensorMetalMutSlice){expected, 8400u}, &expected_len) != BITTENSOR_METAL_STATUS_OK) return false;
      break;
    case 1u:
      if (bittensor_metal_runtime_signed_extrinsic_sr25519_encode(metadata, &outer_tx,
          &account, &sr_signature,
          (BittensorMetalMutSlice){expected, 8400u}, &expected_len) != BITTENSOR_METAL_STATUS_OK) return false;
      break;
    case 2u:
      if (bittensor_metal_runtime_signed_extrinsic_ecdsa_encode(metadata, &outer_tx,
          &account, &ecdsa_signature_value,
          (BittensorMetalMutSlice){expected, 8400u}, &expected_len) != BITTENSOR_METAL_STATUS_OK) return false;
      break;
    default: return false;
  }
  if (expected_len != written || memcmp(output, expected, written) != 0) return false;
  if (maximum && written != (scheme == 2u ? 8315u : 8313u)) return false;
  *out_written = written;
  return true;
}

static void print_shield_resource(const char *name, size_t input_bytes,
                                  size_t output_bytes, size_t scratch_bytes, uint32_t stack_bytes,
                                  uintptr_t caller, uintptr_t painted) {
  printf("{\"case\":\"%s\",\"input_bytes\":%zu,\"output_bytes\":%zu,"
         "\"scratch_bytes\":%zu,\"stack_bytes\":%" PRIu32
         ",\"stack_baseline_bytes\":%" PRIu32
         ",\"stack_guard_bytes\":%u,\"stack_paint_boundary_bytes\":%" PRIu32 "}",
         name, input_bytes, output_bytes, scratch_bytes, stack_bytes,
         (uint32_t)((uintptr_t)&__StackTop - caller), STACK_GUARD_BYTES,
         (uint32_t)((uintptr_t)&__StackTop - painted));
}

static bool verify_scale(void) {
  uint8_t output[sizeof(scale_expected)];
  return bittensor_metal_scale_u32_encode(
             0x78563412u,
             output) ==
             BITTENSOR_METAL_STATUS_OK &&
         memcmp(output, scale_expected, sizeof(output)) == 0;
}

static bool verify_hash(void) {
  const uint8_t input[32] = {0};
  uint8_t output[BITTENSOR_METAL_CRYPTO_HASH256_BYTES];
  return bittensor_metal_crypto_blake2_256_hash(
             (BittensorMetalSlice){input, sizeof(input)}, output) ==
             BITTENSOR_METAL_STATUS_OK &&
         memcmp(output, hash_expected, sizeof(output)) == 0;
}

static void print_samples(const uint32_t values[SAMPLE_COUNT]) {
  putchar('[');
  for (size_t index = 0; index < SAMPLE_COUNT; ++index) {
    if (index != 0) putchar(',');
    printf("%" PRIu32, values[index]);
  }
  putchar(']');
}

static uint32_t __attribute__((noipa)) scale_control(uint32_t value,
                                                     uint8_t output[4]) {
  memcpy(output, &value, sizeof(value));
  return BITTENSOR_METAL_STATUS_OK;
}

static uint32_t __attribute__((noipa)) hash_control(BittensorMetalSlice input,
                                                    uint8_t output[32]) {
  for (size_t index = 0; index < input.len; ++index)
    output[index] = input.ptr[index];
  return BITTENSOR_METAL_STATUS_OK;
}

static bool measure_scale(uint32_t samples[SAMPLE_COUNT],
                          uint32_t controls[SAMPLE_COUNT]) {
  uint8_t output[4];
  for (size_t sample = 0; sample < SAMPLE_COUNT; ++sample) {
    const uint32_t value = 0x78563412u;
    uint32_t observation = 0;
    uint32_t start = cycles();
    for (uint32_t index = 0; index < SCALE_OPERATIONS; ++index) {
      if (scale_control(value, output) != BITTENSOR_METAL_STATUS_OK)
        return false;
      observation += checksum(output, sizeof(output));
    }
    controls[sample] = cycles() - start;
    if (memcmp(output, scale_expected, sizeof(output)) != 0) return false;
    benchmark_sink ^= observation;

    observation = 0;
    start = cycles();
    for (uint32_t index = 0; index < SCALE_OPERATIONS; ++index) {
      if (bittensor_metal_scale_u32_encode(
              value, output) !=
          BITTENSOR_METAL_STATUS_OK)
        return false;
      observation += checksum(output, sizeof(output));
    }
    samples[sample] = cycles() - start;
    if (memcmp(output, scale_expected, sizeof(output)) != 0) return false;
    benchmark_sink ^= observation;
  }
  return true;
}

static bool measure_hash(uint32_t samples[SAMPLE_COUNT],
                         uint32_t controls[SAMPLE_COUNT]) {
  const uint8_t input[32] = {0};
  uint8_t output[BITTENSOR_METAL_CRYPTO_HASH256_BYTES];
  for (size_t sample = 0; sample < SAMPLE_COUNT; ++sample) {
    uint32_t observation = 0;
    uint32_t start = cycles();
    for (uint32_t index = 0; index < HASH_OPERATIONS; ++index) {
      if (hash_control((BittensorMetalSlice){input, sizeof(input)}, output) !=
          BITTENSOR_METAL_STATUS_OK)
        return false;
      observation += checksum(output, sizeof(output));
    }
    controls[sample] = cycles() - start;
    if (memcmp(output, input, sizeof(input)) != 0) return false;
    benchmark_sink ^= observation;

    observation = 0;
    start = cycles();
    for (uint32_t index = 0; index < HASH_OPERATIONS; ++index) {
      if (bittensor_metal_crypto_blake2_256_hash(
              (BittensorMetalSlice){input, sizeof(input)}, output) !=
          BITTENSOR_METAL_STATUS_OK)
        return false;
      observation += checksum(output, sizeof(output));
    }
    samples[sample] = cycles() - start;
    if (memcmp(output, hash_expected, sizeof(output)) != 0) return false;
    benchmark_sink ^= observation;
  }
  return true;
}

static void print_measurement(const char *name, uint32_t operations,
                              uint32_t input_bytes, uint32_t output_bytes,
                              uint32_t stack_bytes,
                              uintptr_t stack_pointer, uintptr_t stack_end,
                              const uint32_t samples[SAMPLE_COUNT],
                              const uint32_t controls[SAMPLE_COUNT]) {
  printf("{\"case\":\"%s\",\"operations_per_sample\":%" PRIu32
         ",\"samples_cycles\":",
         name, operations);
  print_samples(samples);
  printf(",\"control_cycles\":");
  print_samples(controls);
  printf(",\"stack_bytes\":%" PRIu32
         ",\"stack_baseline_bytes\":%" PRIu32
         ",\"stack_guard_bytes\":%u"
         ",\"stack_paint_boundary_bytes\":%" PRIu32 ","
         "\"input_bytes\":%" PRIu32 ",\"output_bytes\":%" PRIu32 "}",
         stack_bytes, (uint32_t)((uintptr_t)&__StackTop - stack_pointer),
         STACK_GUARD_BYTES, (uint32_t)((uintptr_t)&__StackTop - stack_end),
         input_bytes, output_bytes);
}

#ifdef PICO_F0

typedef struct {
  uint32_t samples[SAMPLE_COUNT];
  uint32_t controls[SAMPLE_COUNT];
  uint32_t stack_bytes;
  uintptr_t caller;
  uintptr_t painted;
} F0Samples;

// Keep the compiler from moving buffer accesses across the DWT reads.
static inline uint32_t f0_cycles(void) {
  __asm__ volatile("" ::: "memory");
  const uint32_t count = cycles();
  __asm__ volatile("" ::: "memory");
  return count;
}

static inline uint32_t empty_read_cycles(void) {
  uint32_t start, stop;
  __asm__ volatile("ldr %0, [%2]\n\tldr %1, [%2]"
                   : "=&r"(start), "=&r"(stop)
                   : "r"(dwt_cyccnt)
                   : "memory");
  return stop - start;
}

#define MEASURE_F0(result, call, matches_fixture)                              \
  do {                                                                        \
    __asm__ volatile("mov %0, sp" : "=r"((result)->caller) : : "memory");       \
    for (size_t sample = 0; sample < SAMPLE_COUNT; ++sample) {                  \
      const uint32_t interrupts = save_and_disable_interrupts();               \
      const uintptr_t painted = stack_prepare();                              \
      if (painted == 0) {                                                     \
        restore_interrupts(interrupts);                                       \
        return false;                                                         \
      }                                                                       \
      const uint32_t control = empty_read_cycles();                            \
      const uint32_t start = f0_cycles();                                     \
      const BittensorMetalStatus status = (call);                             \
      const uint32_t stop = f0_cycles();                                      \
      const uint32_t used = stack_used(painted);                               \
      restore_interrupts(interrupts);                                         \
      if (status != BITTENSOR_METAL_STATUS_OK || !(matches_fixture) ||         \
          used >= (uintptr_t)&__StackTop - (uintptr_t)&__StackBottom)          \
        return false;                                                         \
      (result)->samples[sample] = stop - start;                                \
      (result)->controls[sample] = control;                                    \
      if (used > (result)->stack_bytes) {                                     \
        (result)->stack_bytes = used;                                        \
        (result)->painted = painted;                                         \
      }                                                                       \
    }                                                                         \
    return true;                                                              \
  } while (0)

static bool measure_mini_secret(F0Samples *result) {
  const BittensorMetalSlice mnemonic = BITTENSOR_METAL_SLICE(mnemonic_text, sizeof(mnemonic_text));
  const BittensorMetalSlice password = BITTENSOR_METAL_LIT("");
  BittensorMetalSr25519MiniSecret mini_secret;
  MEASURE_F0(result, bittensor_metal_crypto_mini_secret_from_mnemonic(mnemonic, password, &mini_secret),
             memcmp(mini_secret.bytes, mnemonic_seed, sizeof(mini_secret.bytes)) == 0);
}

static bool measure_sr25519_keypair(F0Samples *result) {
  BittensorMetalSr25519MiniSecret mini_secret;
  memcpy(mini_secret.bytes, sr25519_seed, sizeof(mini_secret.bytes));
  BittensorMetalSr25519Keypair keypair;
  BittensorMetalSr25519PublicKey public_key;
  MEASURE_F0(result, bittensor_metal_crypto_sr25519_keypair_from_mini_secret(&mini_secret, &keypair),
             bittensor_metal_crypto_sr25519_public_key(&keypair, &public_key) == BITTENSOR_METAL_STATUS_OK &&
             memcmp(public_key.bytes, sr25519_public, sizeof(public_key.bytes)) == 0);
}

static const BittensorMetalSr25519SignInput sr25519_input = {
    {sr25519_ctx, sizeof(sr25519_ctx)}, {sr25519_msg, sizeof(sr25519_msg)},
};

static bool measure_sr25519_sign(F0Samples *result) {
  BittensorMetalSr25519MiniSecret mini_secret;
  memcpy(mini_secret.bytes, sr25519_seed, sizeof(mini_secret.bytes));
  BittensorMetalSr25519Keypair keypair;
  if (bittensor_metal_crypto_sr25519_keypair_from_mini_secret(&mini_secret, &keypair) != BITTENSOR_METAL_STATUS_OK)
    return false;
  BittensorMetalSr25519SigningEntropy entropy;
  memcpy(entropy.bytes, sr25519_entropy, sizeof(entropy.bytes));
  BittensorMetalSr25519Signature signature;
  MEASURE_F0(result, bittensor_metal_crypto_sr25519_sign(&keypair, &sr25519_input, &entropy, &signature),
             memcmp(signature.bytes, sr25519_signature, sizeof(signature.bytes)) == 0);
}

static bool measure_sr25519_verify(F0Samples *result) {
  BittensorMetalSr25519Signature signature;
  memcpy(signature.bytes, sr25519_signature, sizeof(signature.bytes));
  BittensorMetalSr25519PublicKey public_key;
  memcpy(public_key.bytes, sr25519_public, sizeof(public_key.bytes));
  MEASURE_F0(result, bittensor_metal_crypto_sr25519_verify(&signature, &public_key, &sr25519_input), true);
}

static bool measure_proof_transaction(F0Samples *result) {
  const BittensorMetalSlice proof = BITTENSOR_METAL_SLICE(proof_transaction_proof, sizeof(proof_transaction_proof));
  const BittensorMetalSlice call = BITTENSOR_METAL_SLICE(proof_transaction_call, sizeof(proof_transaction_call));
  const BittensorMetalSlice extension = BITTENSOR_METAL_SLICE(proof_transaction_extension, sizeof(proof_transaction_extension));
  const BittensorMetalSlice implicit = BITTENSOR_METAL_SLICE(proof_transaction_implicit, sizeof(proof_transaction_implicit));
  const BittensorMetalMutSlice workspace = BITTENSOR_METAL_BUF(proof_scratch);
  BittensorMetalMetadataProofTransaction *transaction = NULL;
  BittensorMetalH256 digest;
  size_t required = 0;
  MEASURE_F0(result, bittensor_metal_metadata_proof_transaction_init(proof, call, extension, implicit, workspace, &required, &transaction),
             required <= workspace.len &&
             bittensor_metal_metadata_proof_transaction_digest(transaction, &digest) == BITTENSOR_METAL_STATUS_OK &&
             memcmp(digest.bytes, proof_transaction_digest, sizeof(digest.bytes)) == 0);
}

static bool measure_shield_encrypt(F0Samples *result) {
  memcpy(shield_encapsulation_key.bytes, mlkem_ek, sizeof(shield_encapsulation_key.bytes));
  BittensorMetalShieldEncryptSeed seed;
  memcpy(seed.m, shield_m, sizeof(seed.m));
  memcpy(seed.nonce, shield_nonce, sizeof(seed.nonce));
  const BittensorMetalSlice plaintext = BITTENSOR_METAL_SLICE(shield_plaintext, sizeof(shield_plaintext));
  const BittensorMetalScratch scratch = {shield_scratch, sizeof(shield_scratch)};
  const BittensorMetalMutSlice ciphertext = {shield_ciphertext_output, sizeof(shield_ciphertext)};
  size_t written = 0;
  MEASURE_F0(result, bittensor_metal_shield_encrypt(&shield_encapsulation_key, plaintext, &seed, scratch, ciphertext, &written),
             written == ciphertext.len && memcmp(ciphertext.ptr, shield_ciphertext, ciphertext.len) == 0);
}

#undef MEASURE_F0

static const struct {
  const char *name;
  uint32_t input_bytes;
  uint32_t output_bytes;
  bool (*measure)(F0Samples *);
} f0_cases[] = {
    {"mini_secret_from_mnemonic", sizeof(mnemonic_text),
     sizeof(BittensorMetalSr25519MiniSecret), measure_mini_secret},
    {"sr25519_keypair_from_mini_secret", sizeof(sr25519_seed),
     sizeof(BittensorMetalSr25519Keypair), measure_sr25519_keypair},
    {"sr25519_sign", sizeof(BittensorMetalSr25519Keypair) + sizeof(sr25519_ctx) +
                         sizeof(sr25519_msg) + sizeof(sr25519_entropy),
     sizeof(sr25519_signature), measure_sr25519_sign},
    {"sr25519_verify", sizeof(sr25519_signature) + sizeof(sr25519_public) +
                           sizeof(sr25519_ctx) + sizeof(sr25519_msg),
     0, measure_sr25519_verify},
    {"metadata_proof_transaction_init", sizeof(proof_transaction_proof) +
         sizeof(proof_transaction_call) + sizeof(proof_transaction_extension) +
         sizeof(proof_transaction_implicit),
     sizeof(proof_transaction_digest), measure_proof_transaction},
    {"shield_encrypt", sizeof(mlkem_ek) + sizeof(shield_plaintext) + sizeof(BittensorMetalShieldEncryptSeed),
     sizeof(shield_ciphertext), measure_shield_encrypt},
};

#define F0_CASE_COUNT (sizeof(f0_cases) / sizeof(f0_cases[0]))
static F0Samples f0_samples[F0_CASE_COUNT];

#endif

int main(void) {
  set_sys_clock_khz(150000, true);
  stdio_init_all();
  while (!stdio_usb_connected()) tight_loop_contents();
  sleep_ms(100);

  cycle_counter_init();
  const uint32_t first = cycles();
  busy_wait_us_32(1);
  if (cycles() == first) {
    puts("{\"error\":\"DWT CYCCNT unavailable\"}");
    return 1;
  }

  if (clock_get_hz(clk_sys) != 150000000u || get_core_num() != 0u ||
      !verify_scale() || !verify_hash()) {
    puts("{\"error\":\"Pico 2 evidence precondition failed\"}");
    return 1;
  }

  uint32_t scale_samples[SAMPLE_COUNT];
  uint32_t scale_controls[SAMPLE_COUNT];
  uint32_t hash_samples[SAMPLE_COUNT];
  uint32_t hash_controls[SAMPLE_COUNT];
  uintptr_t scale_stack_pointer;
  __asm__ volatile("mov %0, sp" : "=r"(scale_stack_pointer) : : "memory");
  const uintptr_t scale_stack_end = stack_prepare();
  if (scale_stack_end == 0 || !measure_scale(scale_samples, scale_controls)) {
    puts("{\"error\":\"Metal operation failed\"}");
    return 1;
  }
  const uint32_t scale_stack_bytes = stack_used(scale_stack_end);
  uintptr_t hash_stack_pointer;
  __asm__ volatile("mov %0, sp" : "=r"(hash_stack_pointer) : : "memory");
  const uintptr_t hash_stack_end = stack_prepare();
  if (hash_stack_end == 0 || !measure_hash(hash_samples, hash_controls)) {
    puts("{\"error\":\"Metal operation failed\"}");
    return 1;
  }
  const uint32_t hash_stack_bytes = stack_used(hash_stack_end);

  uint32_t shield_stack_bytes[3];
  uintptr_t shield_caller[3], shield_painted[3];
  if (!measure_shield(shield_stack_bytes, shield_caller, shield_painted)) {
    puts("{\"error\":\"Shield resource case failed\"}");
    return 1;
  }

  uint32_t proof_stack_bytes;
  uintptr_t proof_caller, proof_painted;
  const BittensorMetalMetadata *metadata = NULL;
  if (!measure_shield_proof(&proof_stack_bytes, &proof_caller, &proof_painted, &metadata)) {
    puts("{\"error\":\"Shield proof resource case failed\"}");
    return 1;
  }

  uint32_t retained_stack_bytes[6];
  uintptr_t retained_caller[6], retained_painted[6];
  size_t retained_output_bytes[6];
  for (uint8_t index = 0; index < 6u; ++index) {
    if (!measure_retained_shield(metadata, (uint8_t)(index % 3u), index >= 3u, &retained_stack_bytes[index],
            &retained_caller[index], &retained_painted[index], &retained_output_bytes[index])) {
      puts("{\"error\":\"Retained signing and Shield case failed\"}");
      return 1;
    }
  }

#ifdef PICO_F0
  for (size_t index = 0; index < F0_CASE_COUNT; ++index) {
    if (!f0_cases[index].measure(&f0_samples[index])) {
      printf("{\"error\":\"F0 case failed\",\"case\":\"%s\"}\n", f0_cases[index].name);
      return 1;
    }
  }
#endif

  const uint8_t flash_command[4] = {0x9f, 0, 0, 0};
  uint8_t flash_reply[4] = {0};
  flash_do_cmd(flash_command, flash_reply, sizeof(flash_reply));

  printf("{\"schema\":%u,\"completed\":true,\"build_id\":\"%.*s\","
         "\"source_sha256\":\"%s\",\"board\":\"Raspberry Pi Pico 2\","
         "\"mcu\":\"RP2350\",\"core\":\"Cortex-M33\","
         "\"chip_revision\":%u,\"active_core\":%u,"
         "\"clock_hz\":%" PRIu32 ",\"timer\":\"DWT CYCCNT\","
         "\"sdk_commit\":\"%s\",\"toolchain\":\"%s\","
         "\"abi\":\"softfp/eabi\","
         "\"flash\":{\"jedec_id\":\"%02x%02x%02x\",\"bytes\":%u},"
         "\"xip_cache\":{\"control\":%" PRIu32
         ",\"bytes\":%u,\"line_bytes\":%u},"
         "\"sample_count\":%u,\"measurements\":[",
         REPORT_SCHEMA, 64, firmware_identity, PICO_SOURCE_SHA256, rp2350_chip_version(),
         get_core_num(), clock_get_hz(clk_sys), PICO_SDK_COMMIT,
         PICO_TOOLCHAIN_ID, flash_reply[1], flash_reply[2], flash_reply[3],
         PICO_FLASH_SIZE_BYTES, xip_ctrl_hw->ctrl, XIP_CACHE_SIZE,
         XIP_CACHE_LINE_SIZE, SAMPLE_COUNT);
  print_measurement("scale_u32_encode", SCALE_OPERATIONS, 4, 4,
                    scale_stack_bytes,
                    scale_stack_pointer, scale_stack_end,
                    scale_samples, scale_controls);
  putchar(',');
  print_measurement("blake2_256_32_bytes", HASH_OPERATIONS, 32, 32,
                    hash_stack_bytes,
                    hash_stack_pointer, hash_stack_end,
                    hash_samples, hash_controls);
#ifdef PICO_F0
  for (size_t index = 0; index < F0_CASE_COUNT; ++index) {
    const F0Samples *result = &f0_samples[index];
    putchar(',');
    print_measurement(f0_cases[index].name, 1u,
                      f0_cases[index].input_bytes, f0_cases[index].output_bytes,
                      result->stack_bytes, result->caller, result->painted,
                      result->samples, result->controls);
  }
#endif
  printf("],\"stack_reserved_bytes\":%" PRIu32 ",\"resources\":[",
         (uint32_t)((uintptr_t)&__StackTop - (uintptr_t)&__StackBottom));
  print_shield_resource("shield_keygen", sizeof(BittensorMetalShieldKeygenSeed),
                        sizeof(shield_encapsulation_key) + sizeof(shield_decapsulation_key),
                        sizeof(shield_scratch), shield_stack_bytes[0], shield_caller[0], shield_painted[0]);
  putchar(',');
  print_shield_resource("shield_encrypt_max", sizeof(shield_encapsulation_key) +
                        sizeof(shield_plaintext_output) + sizeof(BittensorMetalShieldEncryptSeed),
                        sizeof(shield_ciphertext_output), sizeof(shield_scratch), shield_stack_bytes[1],
                        shield_caller[1], shield_painted[1]);
  putchar(',');
  print_shield_resource("shield_unshield_max", sizeof(shield_decapsulation_key) +
                        sizeof(shield_exact_max_ciphertext), sizeof(shield_plaintext_output),
                        sizeof(shield_scratch), shield_stack_bytes[2], shield_caller[2], shield_painted[2]);
  putchar(',');
  print_shield_resource("shield_proof_encode", sizeof(metadata_bytes) + sizeof(metadata_call) +
                        sizeof(header_extension) + sizeof(header_implicit) +
                        sizeof(shield_outer_extension) + sizeof(shield_outer_implicit) + 4u,
                        SHIELD_PROOF_BYTES + BITTENSOR_METAL_METADATA_HASH_BYTES, sizeof(proof_scratch), proof_stack_bytes,
                        proof_caller, proof_painted);
  const char *retained_names[6] = {"signing_shield_ed25519", "signing_shield_sr25519", "signing_shield_ecdsa",
                                   "signing_shield_ed25519_max", "signing_shield_sr25519_max", "signing_shield_ecdsa_max"};
  size_t retained_input_bytes = SHIELD_PROOF_BYTES + sizeof(metadata_call) +
      sizeof(header_extension) + sizeof(header_implicit) + sizeof(shield_outer_extension) +
      sizeof(shield_outer_implicit) + sizeof(header_encoded_header) + sizeof(metadata_digest) +
      sizeof(shield_m) + sizeof(shield_nonce) + 32u + 32u;
  for (size_t index = 0; index < sizeof(header_state_nodes) / sizeof(header_state_nodes[0]); ++index)
    retained_input_bytes += header_state_nodes[index].len;
  for (size_t index = 0; index < sizeof(shield_state_nodes) / sizeof(shield_state_nodes[0]); ++index)
    retained_input_bytes += shield_state_nodes[index].len;
  for (size_t index = 0; index < 6u; ++index) {
    const size_t scheme = index % 3u;
    putchar(',');
    print_shield_resource(retained_names[index], retained_input_bytes + (index >= 3u ? 6939u : 0u) +
                          (scheme == 1u ? sizeof(sr25519_entropy) + sizeof(sr25519_ctx) : scheme == 2u ? 1u : 0u),
                          retained_output_bytes[index], 192u + sizeof(shield_scratch),
                          retained_stack_bytes[index], retained_caller[index], retained_painted[index]);
  }
  puts("]}");
  stdio_flush();
  for (;;) tight_loop_contents();
}
