#include "bittensor_metal.h"

BittensorMetalStatus uid_weight_mismatch(BittensorMetalWeightSlice values,
                                         BittensorMetalWeightMutSlice out_values,
                                         BittensorMetalScratch scratch,
                                         size_t *out_count) {
  return bittensor_metal_subtensor_weights_derive(values,
                                                 values,
                                                 &(BittensorMetalWeightConstraint){
                                                     .max_weight_limit = 65535u,
                                                     .min_allowed_weights = 0u,
                                                 },
                                                 scratch,
                                                 out_values,
                                                 out_values,
                                                 out_count);
}
