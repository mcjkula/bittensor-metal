#include "c_api_kat.h"
#include "c_fixtures.h"

int shield_kat(void) {
  _Alignas(2) uint8_t scratch[3200];
  BtShieldKeygenSeed key_seed;
  BtShieldEncryptSeed encrypt_seed;
  BtShieldEncapsulationKey encapsulation_key;
  BtShieldDecapsulationKey decapsulation_key;
  uint8_t ciphertext[sizeof(shield_ciphertext)], plaintext[sizeof(shield_plaintext)];
  size_t written = 0u, required = 0u;
  CHECK(bt_shield_scratch_len() == sizeof(scratch));
  CHECK(bt_shield_scratch_align() == 2u);
  CHECK(bt_shield_ciphertext_max_bytes() == BT_SHIELD_MAX_CIPHERTEXT_BYTES);
  CHECK(bt_shield_call_max_bytes() == BT_SHIELD_MAX_CALL_BYTES);
  memcpy(key_seed.d, mlkem_d, sizeof(key_seed.d));
  memcpy(key_seed.z, mlkem_z, sizeof(key_seed.z));
  memcpy(encrypt_seed.m, shield_m, sizeof(encrypt_seed.m));
  memcpy(encrypt_seed.nonce, shield_nonce, sizeof(encrypt_seed.nonce));
  OK(bt_shield_keygen(&key_seed, BT_SCRATCH_ARRAY(scratch), &encapsulation_key, &decapsulation_key));
  OK(bt_shield_encapsulation_key_validate(&encapsulation_key));
  OK(bt_shield_decapsulation_key_validate(&decapsulation_key));
  CHECK(bt_shield_encapsulation_key_validate(NULL) == BT_STATUS_INVALID_ARGUMENT);
  CHECK(bt_shield_decapsulation_key_validate(NULL) == BT_STATUS_INVALID_ARGUMENT);
  OK(bt_shield_ciphertext_size(sizeof(shield_plaintext), &required));
  CHECK(required == sizeof(shield_ciphertext));
  {
    _Alignas(2) uint8_t unaligned[3202];
    memset(unaligned, 0xa5, sizeof(unaligned));
    memset(ciphertext, 0xa5, sizeof(ciphertext));
    written = SIZE_MAX;
    CHECK(bt_shield_encrypt(&encapsulation_key, INPUT(shield_plaintext), &encrypt_seed,
        (BtScratch){unaligned + 1u, sizeof(scratch)},
        BT_MUT_ARRAY(ciphertext), &written) == BT_STATUS_MISALIGNED_BUFFER);
    CHECK(written == SIZE_MAX);
    for (size_t i = 0u; i < sizeof(ciphertext); ++i) CHECK(ciphertext[i] == 0xa5u);
    for (size_t i = 0u; i < sizeof(unaligned); ++i) CHECK(unaligned[i] == 0xa5u);
  }
  {
    _Alignas(2) uint8_t aliased[3200];
    BtShieldEncapsulationKey encapsulation_out;
    BtShieldDecapsulationKey decapsulation_out;
    const BtScratch aliased_scratch = {aliased, sizeof(aliased)};
    memset(aliased, 0xa5, sizeof(aliased));
    memset(&encapsulation_out, 0xa5, sizeof(encapsulation_out));
    memset(&decapsulation_out, 0xa5, sizeof(decapsulation_out));
    memset(ciphertext, 0xa5, sizeof(ciphertext));
    written = SIZE_MAX;
    CHECK(bt_shield_keygen((const BtShieldKeygenSeed *)(const void *)aliased, aliased_scratch,
        &encapsulation_out, &decapsulation_out) == BT_STATUS_OVERLAPPING_RANGES);
    CHECK(bt_shield_encrypt(&encapsulation_key, BT_SLICE(ciphertext, sizeof(shield_plaintext)), &encrypt_seed,
        BT_SCRATCH_ARRAY(scratch), BT_MUT_ARRAY(ciphertext), &written) == BT_STATUS_OVERLAPPING_RANGES);
    CHECK(bt_shield_unshield(&decapsulation_key, INPUT(ciphertext), BT_SCRATCH_ARRAY(scratch),
        BT_MUT_ARRAY(ciphertext), &written) == BT_STATUS_OVERLAPPING_RANGES);
    CHECK(written == SIZE_MAX);
    for (size_t i = 0u; i < sizeof(aliased); ++i) CHECK(aliased[i] == 0xa5u);
    for (size_t i = 0u; i < sizeof(ciphertext); ++i) CHECK(ciphertext[i] == 0xa5u);
    for (size_t i = 0u; i < sizeof(encapsulation_out); ++i) CHECK(((const uint8_t *)(const void *)&encapsulation_out)[i] == 0xa5u);
    for (size_t i = 0u; i < sizeof(decapsulation_out); ++i) CHECK(((const uint8_t *)(const void *)&decapsulation_out)[i] == 0xa5u);
  }
  memset(scratch, 0xa5, sizeof(scratch));
  OK(bt_shield_encrypt(&encapsulation_key, INPUT(shield_plaintext), &encrypt_seed,
      BT_SCRATCH_ARRAY(scratch), BT_MUT_ARRAY(ciphertext), &written));
  CHECK(written == sizeof(shield_ciphertext) && memcmp(ciphertext, shield_ciphertext, written) == 0);
  for (size_t i = 0u; i < sizeof(scratch); ++i) CHECK(scratch[i] == 0u);
  OK(bt_shield_unshield(&decapsulation_key, INPUT(ciphertext),
      BT_SCRATCH_ARRAY(scratch), BT_MUT_ARRAY(plaintext), &written));
  CHECK(written == sizeof(shield_plaintext) && memcmp(plaintext, shield_plaintext, written) == 0);
  for (size_t i = 0u; i < sizeof(scratch); ++i) CHECK(scratch[i] == 0u);
  {
    static uint8_t oversized[BT_SHIELD_MAX_CIPHERTEXT_BYTES + 1u];
    const size_t overhead = sizeof(shield_ciphertext) - sizeof(shield_plaintext);
    const size_t max_v499_plaintext = BT_SHIELD_MAX_CIPHERTEXT_BYTES - overhead;
    memset(oversized, 0xa5, sizeof(oversized));
    OK(bt_shield_ciphertext_size(max_v499_plaintext, &required));
    CHECK(required == BT_SHIELD_MAX_CIPHERTEXT_BYTES);
    required = SIZE_MAX;
    CHECK(bt_shield_ciphertext_size(max_v499_plaintext + 1u, &required) == BT_STATUS_INVALID_ARGUMENT);
    CHECK(required == SIZE_MAX);
    CHECK(bt_shield_ciphertext_size(sizeof(oversized), &required) == BT_STATUS_INVALID_ARGUMENT);
    CHECK(required == SIZE_MAX);
    memset(ciphertext, 0xa5, sizeof(ciphertext));
    written = SIZE_MAX;
    CHECK(bt_shield_encrypt(&encapsulation_key, INPUT(oversized), &encrypt_seed,
        BT_SCRATCH_ARRAY(scratch), BT_MUT_ARRAY(ciphertext), &written) == BT_STATUS_INVALID_ARGUMENT);
    CHECK(written == SIZE_MAX);
    for (size_t i = 0u; i < sizeof(ciphertext); ++i) CHECK(ciphertext[i] == 0xa5u);
    memcpy(oversized, shield_ciphertext, sizeof(shield_ciphertext));
    memset(plaintext, 0xa5, sizeof(plaintext));
    written = SIZE_MAX;
    CHECK(bt_shield_unshield(&decapsulation_key, INPUT(oversized),
        BT_SCRATCH_ARRAY(scratch), BT_MUT_ARRAY(plaintext), &written) == BT_STATUS_INVALID_ARGUMENT);
    CHECK(written == SIZE_MAX);
    for (size_t i = 0u; i < sizeof(plaintext); ++i) CHECK(plaintext[i] == 0xa5u);
    uint8_t maximum_ciphertext[sizeof(shield_exact_max_ciphertext)];
    const size_t maximum_plaintext_length = sizeof(maximum_ciphertext) - overhead;
    CHECK(maximum_plaintext_length < sizeof(oversized));
    memcpy(encrypt_seed.m, shield_exact_max_m, sizeof(encrypt_seed.m));
    memcpy(encrypt_seed.nonce, shield_exact_max_nonce, sizeof(encrypt_seed.nonce));
    memset(oversized, 0x42, sizeof(oversized));
    OK(bt_shield_ciphertext_size(maximum_plaintext_length, &required));
    CHECK(required == sizeof(maximum_ciphertext));
    memset(maximum_ciphertext, 0xa5, sizeof(maximum_ciphertext));
    written = SIZE_MAX;
    CHECK(bt_shield_encrypt(&encapsulation_key, BT_SLICE(oversized, maximum_plaintext_length), &encrypt_seed,
        BT_SCRATCH_ARRAY(scratch),
        (BtMutSlice){maximum_ciphertext, sizeof(maximum_ciphertext) - 1u}, &written) == BT_STATUS_OUTPUT_TOO_SMALL);
    CHECK(written == sizeof(maximum_ciphertext));
    for (size_t i = 0u; i < sizeof(maximum_ciphertext); ++i) CHECK(maximum_ciphertext[i] == 0xa5u);
    for (size_t i = 0u; i < sizeof(scratch); ++i) CHECK(scratch[i] == 0u);
    OK(bt_shield_encrypt(&encapsulation_key, BT_SLICE(oversized, maximum_plaintext_length), &encrypt_seed,
        BT_SCRATCH_ARRAY(scratch), BT_MUT_ARRAY(maximum_ciphertext), &written));
    CHECK(written == sizeof(maximum_ciphertext));
    CHECK(memcmp(maximum_ciphertext, shield_exact_max_ciphertext, sizeof(maximum_ciphertext)) == 0);
    for (size_t i = 0u; i < sizeof(scratch); ++i) CHECK(scratch[i] == 0u);
    memset(oversized, 0xa5, sizeof(oversized));
    written = SIZE_MAX;
    CHECK(bt_shield_unshield(&decapsulation_key, INPUT(shield_exact_max_ciphertext),
        BT_SCRATCH_ARRAY(scratch), (BtMutSlice){oversized, maximum_plaintext_length - 1u},
        &written) == BT_STATUS_OUTPUT_TOO_SMALL);
    CHECK(written == maximum_plaintext_length);
    for (size_t i = 0u; i < sizeof(oversized); ++i) CHECK(oversized[i] == 0xa5u);
    for (size_t i = 0u; i < sizeof(scratch); ++i) CHECK(scratch[i] == 0u);
    OK(bt_shield_unshield(&decapsulation_key, INPUT(shield_exact_max_ciphertext),
        BT_SCRATCH_ARRAY(scratch), (BtMutSlice){oversized, maximum_plaintext_length}, &written));
    CHECK(written == maximum_plaintext_length);
    for (size_t i = 0u; i < maximum_plaintext_length; ++i) CHECK(oversized[i] == 0x42u);
    for (size_t i = maximum_plaintext_length; i < sizeof(oversized); ++i) CHECK(oversized[i] == 0xa5u);
    for (size_t i = 0u; i < sizeof(scratch); ++i) CHECK(scratch[i] == 0u);
  }
  {
    const BtShieldTransactionBoundsInput bounds_in = {
        48u, 256u, 48u,
        BT_SHIELD_AUTHORIZATION_MLDSA65_ROTATING,
        BT_SHIELD_AUTHORIZATION_MLDSA65_ROTATING};
    BtShieldTransactionBounds bounds = {0u, 0u, 0u};
    OK(bt_shield_transaction_bounds_for(&bounds_in, &bounds));
    CHECK(bounds.inner_extrinsic > 5367u && bounds.outer_call > bounds.inner_extrinsic &&
          bounds.final_extrinsic > bounds.outer_call);
    const BtShieldTransactionBoundsInput too_large_call = {
        48u, BT_SHIELD_MAX_CIPHERTEXT_BYTES, 48u,
        BT_SHIELD_AUTHORIZATION_CLASSICAL_SR25519,
        BT_SHIELD_AUTHORIZATION_CLASSICAL_SR25519};
    CHECK(bt_shield_transaction_bounds_for(&too_large_call, &bounds) ==
          BT_STATUS_INVALID_ARGUMENT);
    BtShieldTransactionAuthority outer_auth;
    BtShieldTransactionAuthority inner_auth;
    BtBool same_account = BT_BOOL_FALSE;
    memset(&outer_auth, 0, sizeof(outer_auth));
    memset(&inner_auth, 0, sizeof(inner_auth));
    outer_auth.generation = 4u;
    outer_auth.nonce = 10u;
    outer_auth.mode = BT_SHIELD_AUTHORIZATION_MLDSA65_ROTATING;
    memset(outer_auth.account.bytes, 0x11, 32u);
    memset(outer_auth.current_commitment, 0x22, 64u);
    memset(outer_auth.next_commitment, 0x33, 64u);
    inner_auth = outer_auth;
    inner_auth.generation = 5u;
    inner_auth.nonce = 11u;
    memset(inner_auth.current_commitment, 0x33, 64u);
    memset(inner_auth.next_commitment, 0x44, 64u);
    OK(bt_shield_transaction_validate_successor_authority(&outer_auth, &inner_auth, &same_account));
    CHECK(same_account == BT_BOOL_TRUE);
    inner_auth.generation = 4u;
    CHECK(bt_shield_transaction_validate_successor_authority(&outer_auth, &inner_auth, &same_account) ==
          BT_STATUS_SHIELD_VALIDITY_MISMATCH);
  }
  return 0;
}
