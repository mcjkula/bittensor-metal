#include "bittensor.h"

BtMutSlice buffer_pointer_is_not_an_array(uint8_t *pointer) {
  return BT_MUT_ARRAY(pointer);
}
