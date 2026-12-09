#include "bittensor_metal.h"

BittensorMetalStatus metadata_add_stake_encode(
    const BittensorMetalMetadata *metadata,
    BittensorMetalMutSlice out,
    size_t *out_written) {
  const BittensorMetalMetadataCall call = {
      BITTENSOR_METAL_LIT("SubtensorModule"),
      BITTENSOR_METAL_LIT("add_stake"),
  };
  BittensorMetalValueEncoderCursor cursor;
  BittensorMetalStatus status = bittensor_metal_metadata_value_encoder_cursor_call_init(
      metadata, &call, out, &cursor);
  if (status != BITTENSOR_METAL_STATUS_OK) {
    return status;
  }

  uint8_t hotkey[32];
  for (size_t i = 0u; i < sizeof(hotkey); ++i) {
    hotkey[i] = (uint8_t)i;
  }
  status = bittensor_metal_metadata_value_encoder_cursor_encoded_push(
      &cursor, BITTENSOR_METAL_SLICE(hotkey, sizeof(hotkey)), out_written);
  if (status != BITTENSOR_METAL_STATUS_OK) {
    return status;
  }

  BittensorMetalPrimitive primitive = {0};
  primitive.u16 = 1u;
  status = bittensor_metal_metadata_value_encoder_cursor_composite_push(
      &cursor, out_written);
  if (status != BITTENSOR_METAL_STATUS_OK) {
    return status;
  }
  status = bittensor_metal_metadata_value_encoder_cursor_primitive_push(
      &cursor, BITTENSOR_METAL_PRIMITIVE_KIND_U16, &primitive, out_written);
  if (status != BITTENSOR_METAL_STATUS_OK) {
    return status;
  }
  status = bittensor_metal_metadata_value_encoder_cursor_composite_push(
      &cursor, out_written);
  if (status != BITTENSOR_METAL_STATUS_OK) {
    return status;
  }
  primitive.u64 = UINT64_C(1000000000);
  status = bittensor_metal_metadata_value_encoder_cursor_primitive_push(
      &cursor, BITTENSOR_METAL_PRIMITIVE_KIND_U64, &primitive, out_written);
  if (status != BITTENSOR_METAL_STATUS_OK) {
    return status;
  }
  return bittensor_metal_metadata_value_encode(&cursor, out_written, NULL);
}
