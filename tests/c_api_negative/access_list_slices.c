#include "bittensor_metal.h"

BittensorMetalStatus transpose_access_list_values(
    BittensorMetalH160Slice addresses,
    BittensorMetalH256Slice storage_keys,
    BittensorMetalSizeSlice storage_key_counts,
    BittensorMetalMutSlice output,
    size_t *written) {
  return bittensor_metal_evm_access_list_encode(
      storage_keys, addresses, storage_key_counts, output, written);
}
