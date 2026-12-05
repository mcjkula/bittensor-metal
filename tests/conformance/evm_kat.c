#include "c_api_kat.h"
#include "c_fixtures.h"

int evm_kat(void) {
  uint8_t encoded[1024];
  size_t written = 0u;
  BittensorMetalH256 hash;
  BittensorMetalEcdsaPrivateKey private_key;
  BittensorMetalEcdsaSignature signature;
  BittensorMetalH160 address;
  BittensorMetalAccountId32 account;

#define TRANSACTION(kind) do { \
    memcpy(private_key.bytes, evm_##kind##_private_key, 32u); \
    memcpy(signature.bytes, evm_##kind##_signature, 65u); \
    OK(bittensor_metal_evm_##kind##_transaction_signing_hash(&evm_##kind, &hash)); \
    CHECK(memcmp(hash.bytes, evm_##kind##_signing_hash, 32u) == 0); \
    OK(bittensor_metal_evm_##kind##_transaction_sign(&evm_##kind, &private_key, BITTENSOR_METAL_BUF(encoded), &written)); \
    CHECK(written == sizeof(evm_##kind##_signed) && memcmp(encoded, evm_##kind##_signed, written) == 0); \
    OK(bittensor_metal_evm_transaction_sender_recover(BITTENSOR_METAL_SLICE(encoded, written), &address)); \
    CHECK(memcmp(address.bytes, evm_##kind##_sender, 20u) == 0); \
    OK(bittensor_metal_evm_##kind##_transaction_signed_encode(&evm_##kind, &signature, BITTENSOR_METAL_BUF(encoded), &written)); \
    CHECK(written == sizeof(evm_##kind##_signed) && memcmp(encoded, evm_##kind##_signed, written) == 0); \
  } while (0)
  TRANSACTION(legacy);
  TRANSACTION(eip2930);
  TRANSACTION(eip1559);
  TRANSACTION(eip7702);
#undef TRANSACTION
  {
    const uint8_t truncated[] = {0xc1u};
    const uint8_t not_a_list[] = {0x80u};
#if SIZE_MAX == UINT32_MAX
    const uint8_t long_length[] = {0xfcu};
#else
    const uint8_t long_length[] = {0xffu, 0xffu, 0xffu, 0xffu, 0xffu, 0xffu, 0xffu, 0xffu, 0xffu};
#endif
    const BittensorMetalSlice invalid_access_lists[] = {
      INPUT(truncated), INPUT(not_a_list), INPUT(long_length)
    };
    for (size_t row = 0u; row < sizeof(invalid_access_lists) / sizeof(invalid_access_lists[0]); ++row) {
      BittensorMetalEvmEip7702Transaction invalid = evm_eip7702;
      invalid.access_list_rlp = invalid_access_lists[row];
      memset(hash.bytes, 0xa5, sizeof(hash.bytes));
      CHECK(bittensor_metal_evm_eip7702_transaction_signing_hash(&invalid, &hash) == BITTENSOR_METAL_STATUS_EVM_TRANSACTION_MALFORMED);
      for (size_t i = 0u; i < sizeof(hash.bytes); ++i) CHECK(hash.bytes[i] == 0xa5u);
      memset(encoded, 0xa5, sizeof(encoded)); written = SIZE_MAX;
      CHECK(bittensor_metal_evm_eip7702_transaction_sign(&invalid, &private_key, BITTENSOR_METAL_BUF(encoded), &written) == BITTENSOR_METAL_STATUS_EVM_TRANSACTION_MALFORMED);
      CHECK(written == SIZE_MAX);
      for (size_t i = 0u; i < sizeof(encoded); ++i) CHECK(encoded[i] == 0xa5u);
      CHECK(bittensor_metal_evm_eip7702_transaction_sign(&invalid, &private_key, (BittensorMetalMutSlice){NULL, 0u}, &written) == BITTENSOR_METAL_STATUS_EVM_TRANSACTION_MALFORMED);
      CHECK(written == SIZE_MAX);
      CHECK(bittensor_metal_evm_eip7702_transaction_signed_encode(&invalid, &signature, BITTENSOR_METAL_BUF(encoded), &written) == BITTENSOR_METAL_STATUS_EVM_TRANSACTION_MALFORMED);
      CHECK(written == SIZE_MAX);
      for (size_t i = 0u; i < sizeof(encoded); ++i) CHECK(encoded[i] == 0xa5u);
      CHECK(bittensor_metal_evm_eip7702_transaction_signed_encode(&invalid, &signature, (BittensorMetalMutSlice){NULL, 0u}, &written) == BITTENSOR_METAL_STATUS_EVM_TRANSACTION_MALFORMED);
      CHECK(written == SIZE_MAX);
    }
  }
  {
    const uint8_t big_endian[] = {0x12u, 0x34u};
    BittensorMetalU256 integer;
    OK(bittensor_metal_evm_u256_from_big_endian(INPUT(big_endian), &integer));
    CHECK(integer.bytes[0] == 0x34u && integer.bytes[1] == 0x12u);
    for (size_t i = 2u; i < 32u; ++i) CHECK(integer.bytes[i] == 0u);
    const size_t count[] = {1u};
    memset(address.bytes, 0x44, 20u);
    memset(hash.bytes, 0x55, 32u);
    OK(bittensor_metal_evm_access_list_encode((BittensorMetalH160Slice){&address, 1u},
        (BittensorMetalH256Slice){&hash, 1u}, (BittensorMetalSizeSlice){count, 1u}, BITTENSOR_METAL_BUF(encoded), &written));
    CHECK(written == sizeof(evm_eip7702_access_list_rlp));
    CHECK(memcmp(encoded, evm_eip7702_access_list_rlp, written) == 0);
  }
  memcpy(private_key.bytes, ecdsa_private_key, 32u);
  OK(bittensor_metal_evm_h160_from_private_key(&private_key, &address));
  CHECK(memcmp(address.bytes, ecdsa_h160, 20u) == 0);
  OK(bittensor_metal_evm_h160_from_public_key(ecdsa_uncompressed_public_key, &address));
  CHECK(memcmp(address.bytes, ecdsa_h160, 20u) == 0);
  memcpy(address.bytes, evm_address, 20u);
  OK(bittensor_metal_evm_account_id_from_h160(&address, &account));
  CHECK(memcmp(account.bytes, evm_account, 32u) == 0);
  memcpy(account.bytes, association_hotkey, 32u);
  memcpy(private_key.bytes, association_private_key, 32u);
  OK(bittensor_metal_evm_association_message_hash(&account, ASSOCIATION_BLOCK_NUMBER, &hash));
  CHECK(memcmp(hash.bytes, association_message_hash, 32u) == 0);
  OK(bittensor_metal_evm_association_sign(&account, ASSOCIATION_BLOCK_NUMBER, &private_key, &signature));
  CHECK(memcmp(signature.bytes, association_signature_v27, 65u) == 0);
  OK(bittensor_metal_evm_association_recover(&account, ASSOCIATION_BLOCK_NUMBER, &signature, &address));
  CHECK(memcmp(address.bytes, association_evm_address, 20u) == 0);

  {
    BittensorMetalEcdsaPrivateKey key;
    memset(&key, 0x46, sizeof(key));
    const uint8_t authorization[] = {0xdbu, 0xdau, 1u, 0x94u,
      0x11u, 0x11u, 0x11u, 0x11u, 0x11u, 0x11u, 0x11u, 0x11u, 0x11u, 0x11u,
      0x11u, 0x11u, 0x11u, 0x11u, 0x11u, 0x11u, 0x11u, 0x11u, 0x11u, 0x11u,
      0x80u, 0x80u, 1u, 1u};
    BittensorMetalEvmLegacyTransaction legacy = {0};
    BittensorMetalEvmEip2930Transaction eip2930 = {0};
    BittensorMetalEvmEip1559Transaction eip1559 = {0};
    BittensorMetalEvmEip7702Transaction eip7702 = {0};
    legacy.gas_price_le.bytes[0] = eip2930.gas_price_le.bytes[0] = 1u;
    eip1559.max_priority_fee_per_gas_le.bytes[0] = eip7702.max_priority_fee_per_gas_le.bytes[0] = 1u;
    eip1559.max_fee_per_gas_le.bytes[0] = eip7702.max_fee_per_gas_le.bytes[0] = 2u;
    eip7702.authorization_list_rlp = INPUT(authorization);
#define SIZING(kind, chain, nonce, exact_size, upper_bound) do { \
      kind.chain_id = (chain); kind.to.present = 1u; kind.nonce_le.bytes[0] = (uint8_t)((nonce) & 0xffu); kind.nonce_le.bytes[1] = (uint8_t)((nonce) >> 8); \
      kind.gas_limit_le.bytes[0] = 0x08u; kind.gas_limit_le.bytes[1] = 0x52u; \
      size_t required = SIZE_MAX; \
      CHECK(bittensor_metal_evm_##kind##_transaction_sign(&kind, &key, \
          (BittensorMetalMutSlice){NULL, 0u}, &required) == BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL); \
      CHECK(required == (upper_bound)); \
      OK(bittensor_metal_evm_##kind##_transaction_sign(&kind, &key, BITTENSOR_METAL_BUF(encoded), &written)); \
      CHECK(written == (exact_size)); \
      uint8_t expected[sizeof(encoded)]; memcpy(expected, encoded, written); \
      memset(encoded, 0xa5, sizeof(encoded)); \
      OK(bittensor_metal_evm_##kind##_transaction_sign(&kind, &key, \
          (BittensorMetalMutSlice){encoded, (exact_size)}, &required)); \
      CHECK(required == written && memcmp(encoded, expected, written) == 0); \
      for (size_t i = written; i < sizeof(encoded); ++i) CHECK(encoded[i] == 0xa5u); \
      memset(encoded, 0xa5, sizeof(encoded)); required = SIZE_MAX; \
      CHECK(bittensor_metal_evm_##kind##_transaction_sign(&kind, &key, \
          (BittensorMetalMutSlice){encoded, (exact_size) - 1u}, &required) == BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL); \
      CHECK(required == written); \
      for (size_t i = 0u; i < sizeof(encoded); ++i) CHECK(encoded[i] == 0xa5u); \
      BittensorMetalEcdsaPrivateKey invalid = {{0}}; required = SIZE_MAX; \
      CHECK(bittensor_metal_evm_##kind##_transaction_sign(&kind, &invalid, \
          (BittensorMetalMutSlice){NULL, 0u}, &required) == BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL); \
      CHECK(required == (upper_bound)); \
    } while (0)
    SIZING(legacy, 1u, 99u, 96u, 97u);
    SIZING(legacy, 46u, 0u, 97u, 98u);
    SIZING(eip2930, 1u, 89u, 99u, 100u);
    SIZING(eip1559, 1u, 24u, 100u, 101u);
    SIZING(eip7702, 1u, 833u, 130u, 131u);
    SIZING(eip7702, 1u, 15u, 128u, 129u);
#undef SIZING
  }
  return 0;
}
