#include "bittensor_subtensor.h"

void runtime_dynamic_mismatch(BtSubtensorSetWeightsArgs *args,
                              BtSubtensorNetUidSlice netuids) {
  args->dests = netuids;
}
