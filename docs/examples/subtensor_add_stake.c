#include "bittensor_metal_node_subtensor.h"

#include <string.h>

int main(void) {
  BittensorMetalNodeSubtensorSubtensorModuleAddStakeArguments arguments;
  memset(&arguments, 0, sizeof arguments);
  arguments.netuid.value = 1u;
  arguments.amount_staked.value = UINT64_C(1000000000);

  uint8_t call[BITTENSOR_METAL_NODE_SUBTENSOR_SUBTENSOR_MODULE_ADD_STAKE_ENCODED_BYTES];
  return bittensor_metal_node_subtensor_call_subtensor_module_add_stake_encode(&arguments, call) ==
                 BITTENSOR_METAL_STATUS_OK
             ? 0
             : 1;
}
