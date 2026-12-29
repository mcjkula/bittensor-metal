#include "bittensor.h"

BtStatus metadata_add_stake_encode(
    const BtMetadata *metadata,
    BtMutSlice out,
    size_t *out_written) {
  const BtMetadataCall call = {
      BT_LIT("SubtensorModule"),
      BT_LIT("add_stake"),
  };
  BtValueEncoderCursor cursor;
  BtStatus status = bt_metadata_value_encoder_cursor_call_init(
      metadata, &call, out, &cursor);
  if (status != BT_STATUS_OK) {
    return status;
  }

  uint8_t hotkey[32];
  for (size_t i = 0u; i < sizeof(hotkey); ++i) {
    hotkey[i] = (uint8_t)i;
  }
  status = bt_metadata_value_encoder_cursor_encoded_push(
      &cursor, BT_ARRAY(hotkey), out_written);
  if (status != BT_STATUS_OK) {
    return status;
  }

  BtPrimitive primitive = {0};
  primitive.u16 = 1u;
  status = bt_metadata_value_encoder_cursor_composite_push(
      &cursor, out_written);
  if (status != BT_STATUS_OK) {
    return status;
  }
  status = bt_metadata_value_encoder_cursor_primitive_push(
      &cursor, BT_PRIMITIVE_KIND_U16, &primitive, out_written);
  if (status != BT_STATUS_OK) {
    return status;
  }
  status = bt_metadata_value_encoder_cursor_composite_push(
      &cursor, out_written);
  if (status != BT_STATUS_OK) {
    return status;
  }
  primitive.u64 = UINT64_C(1000000000);
  status = bt_metadata_value_encoder_cursor_primitive_push(
      &cursor, BT_PRIMITIVE_KIND_U64, &primitive, out_written);
  if (status != BT_STATUS_OK) {
    return status;
  }
  return bt_metadata_value_encode(&cursor, out_written, NULL);
}
