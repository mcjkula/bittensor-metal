#include "bittensor_metal.h"

void metadata_encoder_fixed_arity(BittensorMetalValueEncoderCursor *cursor,
                                  size_t *out_written) {
  (void)bittensor_metal_metadata_value_encoder_cursor_composite_push(
      cursor, 1u, out_written);
}
