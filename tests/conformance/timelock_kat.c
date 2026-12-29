#include "c_api_kat.h"
#include "c_fixtures.h"

int timelock_kat(void) {
  _Alignas(uint64_t) uint8_t scratch[5552];
  _Alignas(uint64_t) uint8_t decrypt_scratch[5264];
  _Alignas(uint64_t) uint8_t pulse_scratch[5264];
  uint8_t ciphertext[1024], plaintext[128];
  size_t written = 0u, required = 0u;
  BtDrandPublicKey public_key;
  BtDrandSignature signature;
  BtDrandRandomness randomness;
  BtTimelockEncryptionEntropy entropy = {{1u}, {2u}, {3u}};
  uint64_t round = 0u, seconds = 0u;
  memcpy(public_key.bytes, drand_public_key, sizeof(public_key.bytes));
  memcpy(signature.bytes, drand_signature, sizeof(signature.bytes));
  memcpy(randomness.bytes, drand_randomness, sizeof(randomness.bytes));
  CHECK(bt_timelock_scratch_len() == sizeof(scratch));
  CHECK(bt_timelock_scratch_align() == _Alignof(uint64_t));
  CHECK(bt_timelock_decrypt_scratch_len() == sizeof(decrypt_scratch));
  CHECK(bt_timelock_decrypt_scratch_align() == _Alignof(uint64_t));
  CHECK(bt_timelock_pulse_scratch_len() == sizeof(pulse_scratch));
  CHECK(bt_timelock_pulse_scratch_align() == _Alignof(uint64_t));
  OK(bt_timelock_round_derive(BT_TIMELOCK_QUICKNET_GENESIS_TIME + 2997u, &round));
  CHECK(round == 1000u);
  OK(bt_timelock_round_time_derive(round, &seconds));
  CHECK(seconds == BT_TIMELOCK_QUICKNET_GENESIS_TIME + 2997u);
  memset(pulse_scratch, 0xa5, sizeof(pulse_scratch));
  OK(bt_timelock_pulse_verify(&public_key, &signature, round, &randomness, BT_SCRATCH_ARRAY(pulse_scratch)));
  for (size_t i = 0u; i < sizeof(pulse_scratch); ++i) CHECK(pulse_scratch[i] == 0u);
  {
    BtAccountId32 hotkey;
    const BtAccountId32 *decoded_hotkey = NULL;
    const BtUid uids[] = {{1u}, {257u}, {65535u}};
    const BtWeight values[] = {{0u}, {32768u}, {65535u}};
    BtUid decoded_uids[3];
    BtWeight decoded_values[3];
    size_t uid_count = 0u, value_count = 0u;
    uint64_t version = 0u;
    memcpy(hotkey.bytes, weights_hotkey, 32u);
    OK(bt_timelock_weights_payload_encode(&hotkey, (BtUidSlice){uids, 3u},
        (BtWeightSlice){values, 3u}, UINT64_C(0x0102030405060708), BT_MUT_ARRAY(plaintext), &written));
    CHECK(written == sizeof(weights_payload) && memcmp(plaintext, weights_payload, written) == 0);
    OK(bt_timelock_weights_payload_decode(INPUT(weights_payload), &decoded_hotkey,
        (BtUidMutSlice){decoded_uids, 3u}, (BtWeightMutSlice){decoded_values, 3u},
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
    CHECK(bt_timelock_weights_payload_decode(INPUT(legacy), &decoded_hotkey,
        (BtUidMutSlice){decoded_uids, 1u},
        (BtWeightMutSlice){decoded_values, 1u}, &uid_count, &value_count,
        &version) == BT_STATUS_OUTPUT_TOO_SMALL);
    CHECK(uid_count == 3u && value_count == 3u && decoded_hotkey == &hotkey);
    CHECK(version == UINT64_MAX - UINT64_C(1));
    const uint8_t *uid_bytes = (const uint8_t *)decoded_uids;
    for (size_t i = 0u; i < sizeof(decoded_uids); ++i) CHECK(uid_bytes[i] == 0xa5u);
    for (size_t i = 0u; i < sizeof(decoded_values); ++i) CHECK(value_bytes[i] == 0xa5u);
    OK(bt_timelock_weights_payload_decode(INPUT(legacy), &decoded_hotkey,
        (BtUidMutSlice){decoded_uids, 3u},
        (BtWeightMutSlice){decoded_values, 3u}, &uid_count, &value_count,
        &version));
    CHECK(decoded_hotkey == NULL);
    CHECK(uid_count == 3u && value_count == 3u && version == UINT64_C(0x0102030405060708));
    CHECK(memcmp(decoded_uids, uids, sizeof(uids)) == 0 && memcmp(decoded_values, values, sizeof(values)) == 0);
  }
  OK(bt_timelock_ciphertext_size(sizeof(weights_payload), &required));
  CHECK(required > sizeof(weights_payload) && required <= sizeof(ciphertext));
  memset(scratch, 0xa5, sizeof(scratch));
  OK(bt_timelock_encrypt(&public_key, INPUT(weights_payload), round, &entropy,
      BT_SCRATCH_ARRAY(scratch), BT_MUT_ARRAY(ciphertext), &written));
  CHECK(written == required);
  for (size_t i = 0u; i < sizeof(scratch); ++i) CHECK(scratch[i] == 0u);
  memset(decrypt_scratch, 0xa5, sizeof(decrypt_scratch));
  {
    const BtDrandPulse pulse = {public_key, signature, round, randomness};
    OK(bt_timelock_decrypt(&pulse,
        BT_SLICE(ciphertext, written), BT_SCRATCH_ARRAY(decrypt_scratch), BT_MUT_ARRAY(plaintext), &written));
  }
  CHECK(written == sizeof(weights_payload) && memcmp(plaintext, weights_payload, written) == 0);
  for (size_t i = 0u; i < sizeof(decrypt_scratch); ++i) CHECK(decrypt_scratch[i] == 0u);
  memcpy(public_key.bytes, fullident_nonzero_public_key, sizeof(public_key.bytes));
  memcpy(entropy.scalar_le, fullident_nonzero_t_ark_le, sizeof(entropy.scalar_le));
  memcpy(entropy.aes_key, fullident_nonzero_aes_key, sizeof(entropy.aes_key));
  memcpy(entropy.nonce, fullident_nonzero_nonce, sizeof(entropy.nonce));
  memset(scratch, 0xa5, sizeof(scratch));
  OK(bt_timelock_encrypt(&public_key, INPUT(fullident_nonzero_plaintext), UINT64_C(1000), &entropy,
      BT_SCRATCH_ARRAY(scratch), BT_MUT_ARRAY(ciphertext), &written));
  CHECK(written == sizeof(fullident_nonzero_ciphertext_ark) && memcmp(ciphertext, fullident_nonzero_ciphertext_ark, written) == 0);
  for (size_t i = 0u; i < sizeof(scratch); ++i) CHECK(scratch[i] == 0u);
  {
    const BtDrandPublicKey infinity = {{0xc0u}};
    memset(scratch, 0xa5, sizeof(scratch));
    memset(ciphertext, 0xa5, sizeof(ciphertext));
    written = SIZE_MAX;
    CHECK(bt_timelock_encrypt(&infinity, INPUT(fullident_nonzero_plaintext), UINT64_C(1000), &entropy,
        BT_SCRATCH_ARRAY(scratch), BT_MUT_ARRAY(ciphertext), &written) == BT_STATUS_TIMELOCK_MALFORMED);
    CHECK(written == SIZE_MAX);
    for (size_t i = 0u; i < sizeof(ciphertext); ++i) CHECK(ciphertext[i] == 0xa5u);
    for (size_t i = 0u; i < sizeof(scratch); ++i) CHECK(scratch[i] == 0u);
    memset(pulse_scratch, 0xa5, sizeof(pulse_scratch));
    CHECK(bt_timelock_pulse_verify(&infinity, &signature, UINT64_C(1000), &randomness,
        BT_SCRATCH_ARRAY(pulse_scratch)) == BT_STATUS_TIMELOCK_MALFORMED);
    for (size_t i = 0u; i < sizeof(pulse_scratch); ++i) CHECK(pulse_scratch[i] == 0u);
  }
  memset(entropy.scalar_le, 0u, sizeof(entropy.scalar_le));
  memset(scratch, 0xa5, sizeof(scratch));
  CHECK(bt_timelock_encrypt(&public_key, INPUT(fullident_nonzero_plaintext), UINT64_C(1000), &entropy,
      BT_SCRATCH_ARRAY(scratch), BT_MUT_ARRAY(ciphertext), &written) == BT_STATUS_TIMELOCK_INVALID_SCALAR);
  CHECK(written == SIZE_MAX);
  for (size_t i = 0u; i < sizeof(ciphertext); ++i) CHECK(ciphertext[i] == 0xa5u);
  for (size_t i = 0u; i < sizeof(scratch); ++i) CHECK(scratch[i] == 0u);
  memcpy(entropy.scalar_le, fullident_nonzero_t_ark_le, sizeof(entropy.scalar_le));
  memset(entropy.aes_key, 0u, sizeof(entropy.aes_key));
  memset(scratch, 0xa5, sizeof(scratch));
  CHECK(bt_timelock_encrypt(&public_key, INPUT(fullident_nonzero_plaintext), UINT64_C(1000), &entropy,
      BT_SCRATCH_ARRAY(scratch), BT_MUT_ARRAY(ciphertext), &written) == BT_STATUS_INVALID_ARGUMENT);
  CHECK(written == SIZE_MAX);
  for (size_t i = 0u; i < sizeof(ciphertext); ++i) CHECK(ciphertext[i] == 0xa5u);
  for (size_t i = 0u; i < sizeof(scratch); ++i) CHECK(scratch[i] == 0u);
  return 0;
}
