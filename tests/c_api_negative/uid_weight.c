#include "bittensor.h"

BtStatus uid_weight_mismatch(BtWeightSlice values,
                             BtWeightMutSlice out_values,
                             BtScratch scratch,
                             size_t *out_count) {
  return bt_subtensor_weights_derive(values,
                                     values,
                                     &(BtWeightConstraint){
                                         .max_weight_limit = 65535u,
                                         .min_allowed_weights = 0u,
                                     },
                                     scratch,
                                     out_values,
                                     out_values,
                                     out_count);
}
