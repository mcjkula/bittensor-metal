#include "bittensor.h"

BtStatus
account_id_digest_mismatch(const uint8_t digest[BT_CRYPTO_HASH256_BYTES],
                           BtAccountId32 *out_account_id) {
  return bt_crypto_derivative_account_id_derive(digest, 0u, out_account_id);
}
