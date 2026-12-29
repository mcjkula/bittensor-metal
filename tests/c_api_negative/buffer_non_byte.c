#include "bittensor.h"

BtMutSlice buffer_requires_byte_elements(void) {
  uint16_t values[2] = {0u, 0u};
  return BT_MUT_ARRAY(values);
}
