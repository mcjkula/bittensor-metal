#include "bittensor.h"

void metadata_encoder_fixed_arity(BtValueEncoderCursor *cursor,
                                  size_t *out_written) {
  (void)bt_metadata_value_encoder_cursor_composite_push(
      cursor, 1u, out_written);
}
