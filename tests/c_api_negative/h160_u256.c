#include "bittensor_metal.h"

BittensorMetalStatus h160_u256_mismatch(const BittensorMetalU256 *word,
                                        BittensorMetalAccountId32 *out_account_id) {
  return bittensor_metal_evm_account_id_from_h160(word, out_account_id);
}
