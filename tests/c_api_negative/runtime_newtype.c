#include "bittensor_metal_node_subtensor.h"

BittensorMetalStatus runtime_newtype_mismatch(
    BittensorMetalSlice encoded,
    BittensorMetalNodeSubtensorSubtensorRuntimeCommonCurrencyAlphaBalance *out_value) {
  return bittensor_metal_node_subtensor_storage_balances_total_issuance_decode(encoded, out_value);
}
