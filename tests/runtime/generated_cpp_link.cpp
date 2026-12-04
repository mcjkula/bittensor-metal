#include "bittensor_metal_node_subtensor.h"

int main() {
  const BittensorMetalNodeSubtensorSubtensorModuleAddStakeArguments arguments = {};
  if (bittensor_metal_node_subtensor_call_subtensor_module_add_stake_encode(
          &arguments, nullptr) != BITTENSOR_METAL_STATUS_INVALID_ARGUMENT)
    return 5;
  uint8_t key[32];
  size_t written = 0;
  if (bittensor_metal_node_subtensor_storage_system_number_encode(
          {key, sizeof key}, &written) != BITTENSOR_METAL_STATUS_OK ||
      written != sizeof key)
    return 1;

  uint8_t buffer[256];
  for (size_t i = 0; i < sizeof buffer; ++i)
    buffer[i] = static_cast<uint8_t>(i ^ 0xa5);
  uint8_t before[sizeof buffer];
  for (size_t i = 0; i < sizeof buffer; ++i)
    before[i] = buffer[i];
  BittensorMetalNodeSubtensorNodeSubtensorRuntimeRuntimeCall call = {};
  call.value.system.value.value.remark.remark.values = buffer + 239;
  call.value.system.value.value.remark.remark.length = 16;
  BittensorMetalAccountId32 account = {};
  BittensorMetalSr25519Signature signature = {};
  const BittensorMetalNodeSubtensorTransactionExtensions extensions = {};
  const BittensorMetalStatus status =
      bittensor_metal_node_subtensor_extrinsic_sr25519_encode(
          &extensions, &account, &signature, &call,
          {buffer, sizeof buffer}, &written);
  if (status != BITTENSOR_METAL_STATUS_OK)
    return static_cast<int>(status) + 10;
  if (written < 16 || written > 239)
    return 2;
  for (size_t i = 0; i < 16; ++i)
    if (buffer[written - 16 + i] != before[239 + i])
      return 3;
  for (size_t i = written; i < sizeof buffer; ++i)
    if (buffer[i] != before[i])
      return 4;

  const uint8_t raw_address[36] = {
      0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b,
      0x1c, 0x1d, 0x1e, 0x1f, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27,
      0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f, 0x30, 0x31, 0x32, 0x33};
  BittensorMetalEd25519Signature ed_sig = {};
  BittensorMetalEcdsaSignature ec_sig = {};
  uint8_t raw_out[256];
  size_t raw_written = 0;
  if (bittensor_metal_node_subtensor_extrinsic_ed25519_raw_address_encode(
          &extensions, {raw_address, sizeof raw_address}, &ed_sig, &call,
          {raw_out, sizeof raw_out}, &raw_written) != BITTENSOR_METAL_STATUS_OK ||
      raw_written == 0)
    return 6;
  if (bittensor_metal_node_subtensor_extrinsic_sr25519_raw_address_encode(
          &extensions, {raw_address, sizeof raw_address}, &signature, &call,
          {raw_out, sizeof raw_out}, &raw_written) != BITTENSOR_METAL_STATUS_OK ||
      raw_written == 0)
    return 7;
  if (bittensor_metal_node_subtensor_extrinsic_ecdsa_raw_address_encode(
          &extensions, {raw_address, sizeof raw_address}, &ec_sig, &call,
          {raw_out, sizeof raw_out}, &raw_written) != BITTENSOR_METAL_STATUS_OK ||
      raw_written == 0)
    return 8;
  size_t required = 0;
  if (bittensor_metal_node_subtensor_extrinsic_sr25519_raw_address_encode(
          &extensions, {raw_address, sizeof raw_address}, &signature, &call,
          {raw_out, raw_written - 2}, &required) != BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL ||
      required != raw_written - 1)
    return 9;
  BittensorMetalNodeSubtensorExtrinsicCursor cursor = {};
  BittensorMetalExtrinsicPart part = {};
  BittensorMetalBool has_value = 0;
  if (bittensor_metal_node_subtensor_extrinsic_decode(
          {raw_out, raw_written}, &cursor) != BITTENSOR_METAL_STATUS_OK)
    return 10;
  if (bittensor_metal_node_subtensor_extrinsic_cursor_next(
          &cursor, &part, &has_value) != BITTENSOR_METAL_STATUS_OK ||
      has_value != BITTENSOR_METAL_TRUE ||
      part.kind != BITTENSOR_METAL_EXTRINSIC_PART_ADDRESS ||
      part.encoded.len != 2 + sizeof raw_address || part.encoded.ptr[0] != 2)
    return 11;
  return 0;
}
