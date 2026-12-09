#include "bittensor_metal_node_subtensor.h"

#include <string.h>

BittensorMetalStatus subtensor_set_weights_encode(BittensorMetalMutSlice out,
                                                  size_t *out_written) {
  const uint16_t destinations[] = {1u, 2u};
  const uint16_t weights[] = {100u, 200u};

  BittensorMetalNodeSubtensorSubtensorModuleSetWeightsArguments arguments;
  memset(&arguments, 0, sizeof arguments);
  arguments.netuid.value = 1u;
  arguments.dests.values = destinations;
  arguments.dests.length = sizeof(destinations) / sizeof(destinations[0]);
  arguments.weights.values = weights;
  arguments.weights.length = sizeof(weights) / sizeof(weights[0]);
  arguments.version_key = 0u;

  return bittensor_metal_node_subtensor_call_subtensor_module_set_weights_encode(
      &arguments, out, out_written);
}
