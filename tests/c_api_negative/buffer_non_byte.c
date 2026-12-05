#include "bittensor_metal.h"

BittensorMetalMutSlice buffer_requires_byte_elements(void) {
  uint16_t values[2] = {0u, 0u};
  return BITTENSOR_METAL_BUF(values);
}
