#include "bittensor_metal.h"

BittensorMetalStatus
account_id_digest_mismatch(const uint8_t digest[BITTENSOR_METAL_CRYPTO_HASH256_BYTES],
                           BittensorMetalAccountId32 *out_account_id) {
  return bittensor_metal_crypto_derivative_account_id_derive(digest, 0u, out_account_id);
}
