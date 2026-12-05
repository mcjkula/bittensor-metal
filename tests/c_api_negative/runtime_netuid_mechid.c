#include "bittensor_metal_node_subtensor.h"

static void accept_mechid(BittensorMetalNodeSubtensorSubtensorRuntimeCommonMechId value) {
  (void)value;
}

void runtime_netuid_mechid_mismatch(
    BittensorMetalNodeSubtensorSubtensorRuntimeCommonNetUid netuid) {
  accept_mechid(netuid);
}
