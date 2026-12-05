#include "bittensor_metal.h"

BittensorMetalMutSlice buffer_pointer_is_not_an_array(uint8_t *pointer) {
  return BITTENSOR_METAL_BUF(pointer);
}
