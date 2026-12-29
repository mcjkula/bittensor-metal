#include "bittensor.h"
BtSlice slice_requires_byte_elements(void) {
  const uint16_t values[2] = {1u, 2u};
  return BT_SLICE(values, 2u);
}
