#include "bittensor_metal_node_subtensor.h"

void runtime_dynamic_mismatch(BittensorMetalNodeSubtensorSubtensorModuleSetWeightsArguments *arguments,
                              BittensorMetalNodeSubtensorSubtensorModuleSetWeightsDestsInput dests) {
  arguments->weights = dests;
}
