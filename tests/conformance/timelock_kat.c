#include "c_api_kat.h"
#include "c_fixtures.h"

int timelock_kat(void) {
  enum {
    TIMELOCK_SCRATCH_LEN = 5552u,
    TIMELOCK_DECRYPT_SCRATCH_LEN = 5264u,
    TIMELOCK_PULSE_SCRATCH_LEN = 5264u
  };
  BITTENSOR_METAL_ALIGN(8)
  uint8_t scratch[TIMELOCK_SCRATCH_LEN];
  BITTENSOR_METAL_ALIGN(8)
  uint8_t decrypt_scratch[TIMELOCK_DECRYPT_SCRATCH_LEN];
  BITTENSOR_METAL_ALIGN(8)
  uint8_t pulse_scratch[TIMELOCK_PULSE_SCRATCH_LEN];
  uint8_t ciphertext[1024], plaintext[128];
  size_t written = 0u, required = 0u;
  BittensorMetalDrandPublicKey public_key;
  BittensorMetalDrandSignature signature;
  BittensorMetalDrandRandomness randomness;
  BittensorMetalTimelockEncryptionEntropy entropy = {{1u}, {2u}, {3u}};
  uint64_t round = 0u, seconds = 0u;
  memcpy(public_key.bytes, drand_public_key, sizeof(public_key.bytes));
  memcpy(signature.bytes, drand_signature, sizeof(signature.bytes));
  memcpy(randomness.bytes, drand_randomness, sizeof(randomness.bytes));
  CHECK(bittensor_metal_timelock_scratch_len() == sizeof(scratch));
  CHECK(bittensor_metal_timelock_scratch_align() == _Alignof(uint64_t));
  CHECK(bittensor_metal_timelock_decrypt_scratch_len() == sizeof(decrypt_scratch));
  CHECK(bittensor_metal_timelock_decrypt_scratch_align() == _Alignof(uint64_t));
  CHECK(bittensor_metal_timelock_pulse_scratch_len() == sizeof(pulse_scratch));
  CHECK(bittensor_metal_timelock_pulse_scratch_align() == _Alignof(uint64_t));
  OK(bittensor_metal_timelock_round_derive(BITTENSOR_METAL_TIMELOCK_QUICKNET_GENESIS_TIME + 2997u, &round));
  CHECK(round == 1000u);
  OK(bittensor_metal_timelock_round_time_derive(round, &seconds));
  CHECK(seconds == BITTENSOR_METAL_TIMELOCK_QUICKNET_GENESIS_TIME + 2997u);
  memset(pulse_scratch, 0xa5, sizeof(pulse_scratch));
  OK(bittensor_metal_timelock_pulse_verify(&public_key, &signature, round, &randomness, (BittensorMetalScratch){pulse_scratch, sizeof(pulse_scratch)}));
  for (size_t i = 0u; i < sizeof(pulse_scratch); ++i) CHECK(pulse_scratch[i] == 0u);
  {
    BittensorMetalAccountId32 hotkey;
    const BittensorMetalAccountId32 *decoded_hotkey = NULL;
    const BittensorMetalUid uids[] = {{1u}, {257u}, {65535u}};
    const BittensorMetalWeight values[] = {{0u}, {32768u}, {65535u}};
    BittensorMetalUid decoded_uids[3];
    BittensorMetalWeight decoded_values[3];
    size_t uid_count = 0u, value_count = 0u;
    uint64_t version = 0u;
    memcpy(hotkey.bytes, weights_hotkey, 32u);
    OK(bittensor_metal_timelock_weights_payload_encode(&hotkey, (BittensorMetalUidSlice){uids, 3u},
        (BittensorMetalWeightSlice){values, 3u}, UINT64_C(0x0102030405060708), BITTENSOR_METAL_BUF(plaintext), &written));
    CHECK(written == sizeof(weights_payload) && memcmp(plaintext, weights_payload, written) == 0);
    OK(bittensor_metal_timelock_weights_payload_decode(INPUT(weights_payload), &decoded_hotkey,
        (BittensorMetalUidMutSlice){decoded_uids, 3u}, (BittensorMetalWeightMutSlice){decoded_values, 3u},
        &uid_count, &value_count, &version));
    CHECK(uid_count == 3u && value_count == 3u && version == UINT64_C(0x0102030405060708));
    CHECK(decoded_hotkey != NULL);
    CHECK(memcmp(decoded_hotkey->bytes, hotkey.bytes, 32u) == 0);
    CHECK(memcmp(decoded_uids, uids, sizeof(uids)) == 0 && memcmp(decoded_values, values, sizeof(values)) == 0);
    version = UINT64_MAX - UINT64_C(1);
    memset(decoded_values, 0xa5, sizeof(decoded_values));
    const uint8_t *value_bytes = (const uint8_t *)decoded_values;
    const uint8_t legacy[] = {
      0x0cu, 0x01u, 0x00u, 0x01u, 0x01u, 0xffu, 0xffu, 0x0cu,
      0x00u, 0x00u, 0x00u, 0x80u, 0xffu, 0xffu, 0x08u, 0x07u,
      0x06u, 0x05u, 0x04u, 0x03u, 0x02u, 0x01u
    };
    decoded_hotkey = &hotkey;
    memset(decoded_uids, 0xa5, sizeof(decoded_uids));
    uid_count = SIZE_MAX;
    value_count = SIZE_MAX;
    CHECK(bittensor_metal_timelock_weights_payload_decode(INPUT(legacy), &decoded_hotkey,
        (BittensorMetalUidMutSlice){decoded_uids, 1u},
        (BittensorMetalWeightMutSlice){decoded_values, 1u}, &uid_count, &value_count,
        &version) == BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL);
    CHECK(uid_count == 3u && value_count == 3u && decoded_hotkey == &hotkey);
    CHECK(version == UINT64_MAX - UINT64_C(1));
    const uint8_t *uid_bytes = (const uint8_t *)decoded_uids;
    for (size_t i = 0u; i < sizeof(decoded_uids); ++i) CHECK(uid_bytes[i] == 0xa5u);
    for (size_t i = 0u; i < sizeof(decoded_values); ++i) CHECK(value_bytes[i] == 0xa5u);
    OK(bittensor_metal_timelock_weights_payload_decode(INPUT(legacy), &decoded_hotkey,
        (BittensorMetalUidMutSlice){decoded_uids, 3u},
        (BittensorMetalWeightMutSlice){decoded_values, 3u}, &uid_count, &value_count,
        &version));
    CHECK(decoded_hotkey == NULL);
    CHECK(uid_count == 3u && value_count == 3u && version == UINT64_C(0x0102030405060708));
    CHECK(memcmp(decoded_uids, uids, sizeof(uids)) == 0 && memcmp(decoded_values, values, sizeof(values)) == 0);
  }
  OK(bittensor_metal_timelock_ciphertext_size(sizeof(weights_payload), &required));
  CHECK(required > sizeof(weights_payload) && required <= sizeof(ciphertext));
  memset(scratch, 0xa5, sizeof(scratch));
  OK(bittensor_metal_timelock_encrypt(&public_key, INPUT(weights_payload), round, &entropy,
      (BittensorMetalScratch){scratch, sizeof(scratch)}, BITTENSOR_METAL_BUF(ciphertext), &written));
  CHECK(written == required);
  for (size_t i = 0u; i < sizeof(scratch); ++i) CHECK(scratch[i] == 0u);
  memset(decrypt_scratch, 0xa5, sizeof(decrypt_scratch));
  {
    const BittensorMetalDrandPulse pulse = {public_key, signature, round, randomness};
    OK(bittensor_metal_timelock_decrypt(&pulse,
        BITTENSOR_METAL_SLICE(ciphertext, written), (BittensorMetalScratch){decrypt_scratch, sizeof(decrypt_scratch)}, BITTENSOR_METAL_BUF(plaintext), &written));
  }
  CHECK(written == sizeof(weights_payload) && memcmp(plaintext, weights_payload, written) == 0);
  for (size_t i = 0u; i < sizeof(decrypt_scratch); ++i) CHECK(decrypt_scratch[i] == 0u);
  memcpy(public_key.bytes, fullident_nonzero_public_key, sizeof(public_key.bytes));
  memcpy(entropy.scalar_le, fullident_nonzero_t_ark_le, sizeof(entropy.scalar_le));
  memcpy(entropy.aes_key, fullident_nonzero_aes_key, sizeof(entropy.aes_key));
  memcpy(entropy.nonce, fullident_nonzero_nonce, sizeof(entropy.nonce));
  memset(scratch, 0xa5, sizeof(scratch));
  OK(bittensor_metal_timelock_encrypt(&public_key, INPUT(fullident_nonzero_plaintext), UINT64_C(1000), &entropy,
      (BittensorMetalScratch){scratch, sizeof(scratch)}, BITTENSOR_METAL_BUF(ciphertext), &written));
  CHECK(written == sizeof(fullident_nonzero_ciphertext_ark) && memcmp(ciphertext, fullident_nonzero_ciphertext_ark, written) == 0);
  for (size_t i = 0u; i < sizeof(scratch); ++i) CHECK(scratch[i] == 0u);
  {
    const BittensorMetalDrandPublicKey infinity = {{0xc0u}};
    memset(scratch, 0xa5, sizeof(scratch));
    memset(ciphertext, 0xa5, sizeof(ciphertext));
    written = SIZE_MAX;
    CHECK(bittensor_metal_timelock_encrypt(&infinity, INPUT(fullident_nonzero_plaintext), UINT64_C(1000), &entropy,
        (BittensorMetalScratch){scratch, sizeof(scratch)}, BITTENSOR_METAL_BUF(ciphertext), &written) == BITTENSOR_METAL_STATUS_TIMELOCK_MALFORMED);
    CHECK(written == SIZE_MAX);
    for (size_t i = 0u; i < sizeof(ciphertext); ++i) CHECK(ciphertext[i] == 0xa5u);
    for (size_t i = 0u; i < sizeof(scratch); ++i) CHECK(scratch[i] == 0u);
    memset(pulse_scratch, 0xa5, sizeof(pulse_scratch));
    CHECK(bittensor_metal_timelock_pulse_verify(&infinity, &signature, UINT64_C(1000), &randomness,
        (BittensorMetalScratch){pulse_scratch, sizeof(pulse_scratch)}) == BITTENSOR_METAL_STATUS_TIMELOCK_MALFORMED);
    for (size_t i = 0u; i < sizeof(pulse_scratch); ++i) CHECK(pulse_scratch[i] == 0u);
  }
  memset(entropy.scalar_le, 0u, sizeof(entropy.scalar_le));
  memset(scratch, 0xa5, sizeof(scratch));
  CHECK(bittensor_metal_timelock_encrypt(&public_key, INPUT(fullident_nonzero_plaintext), UINT64_C(1000), &entropy,
      (BittensorMetalScratch){scratch, sizeof(scratch)}, BITTENSOR_METAL_BUF(ciphertext), &written) == BITTENSOR_METAL_STATUS_TIMELOCK_INVALID_SCALAR);
  CHECK(written == SIZE_MAX);
  for (size_t i = 0u; i < sizeof(ciphertext); ++i) CHECK(ciphertext[i] == 0xa5u);
  for (size_t i = 0u; i < sizeof(scratch); ++i) CHECK(scratch[i] == 0u);
  memcpy(entropy.scalar_le, fullident_nonzero_t_ark_le, sizeof(entropy.scalar_le));
  memset(entropy.aes_key, 0u, sizeof(entropy.aes_key));
  memset(scratch, 0xa5, sizeof(scratch));
  CHECK(bittensor_metal_timelock_encrypt(&public_key, INPUT(fullident_nonzero_plaintext), UINT64_C(1000), &entropy,
      (BittensorMetalScratch){scratch, sizeof(scratch)}, BITTENSOR_METAL_BUF(ciphertext), &written) == BITTENSOR_METAL_STATUS_INVALID_ARGUMENT);
  CHECK(written == SIZE_MAX);
  for (size_t i = 0u; i < sizeof(ciphertext); ++i) CHECK(ciphertext[i] == 0xa5u);
  for (size_t i = 0u; i < sizeof(scratch); ++i) CHECK(scratch[i] == 0u);
  return 0;
}
