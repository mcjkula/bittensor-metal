#include "bittensor.h"

BtStatus transpose_access_list_values(
    BtH160Slice addresses,
    BtH256Slice storage_keys,
    BtSizeSlice storage_key_counts,
    BtMutSlice output,
    size_t *written) {
  return bt_evm_access_list_encode(
      storage_keys, addresses, storage_key_counts, output, written);
}
