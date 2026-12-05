#include "bittensor_metal.h"
BittensorMetalSlice slice_requires_byte_elements(void) {
  const uint16_t values[2] = {1u, 2u};
  return BITTENSOR_METAL_SLICE(values, 2u);
}
