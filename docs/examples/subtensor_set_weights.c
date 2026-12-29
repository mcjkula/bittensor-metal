#include "bittensor_subtensor.h"

#include <string.h>

BtStatus subtensor_set_weights_encode(BtMutSlice out,
                                      size_t *out_written) {
  const uint16_t destinations[] = {1u, 2u};
  const uint16_t weights[] = {100u, 200u};

  BtSubtensorSetWeightsArgs args;
  memset(&args, 0, sizeof args);
  args.netuid.value = 1u;
  args.dests.ptr = destinations;
  args.dests.len = sizeof(destinations) / sizeof(destinations[0]);
  args.weights.ptr = weights;
  args.weights.len = sizeof(weights) / sizeof(weights[0]);
  args.version_key = 0u;

  return bt_subtensor_call_set_weights_encode(&args, out, out_written);
}
