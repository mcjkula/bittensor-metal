#include "bittensor.h"

BtStatus h160_u256_mismatch(const BtU256 *word,
                            BtAccountId32 *out_account_id) {
  return bt_evm_account_id_from_h160(word, out_account_id);
}
