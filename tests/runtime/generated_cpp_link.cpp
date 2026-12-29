#include "bittensor_subtensor.h"

int main() {
  const BtSubtensorAddStakeArgs arguments = {};
  if (bt_subtensor_call_add_stake_encode(&arguments, nullptr) != BT_STATUS_INVALID_ARGUMENT)
    return 5;
  uint8_t key[32];
  size_t written = 0;
  if (bt_subtensor_storage_system_number_encode({key, sizeof key}, &written) != BT_STATUS_OK ||
      written != sizeof key)
    return 1;

  uint8_t buffer[256];
  for (size_t i = 0; i < sizeof buffer; ++i)
    buffer[i] = static_cast<uint8_t>(i ^ 0xa5);
  uint8_t before[sizeof buffer];
  for (size_t i = 0; i < sizeof buffer; ++i)
    before[i] = buffer[i];
  BtSubtensorRuntimeCall call = {};
  call.kind = BT_SUBTENSOR_RUNTIME_CALL_SYSTEM;
  call.value.system.kind = BT_SUBTENSOR_SYSTEM_CALL_REMARK;
  call.value.system.value.remark.ptr = buffer + 239;
  call.value.system.value.remark.len = 16;
  BtAccountId32 account = {};
  BtSr25519Signature signature = {};
  const BtSubtensorTransactionExtensions extensions = {};
  const BtStatus status = bt_subtensor_extrinsic_sr25519_encode(
      &extensions, &account, &signature, &call, {buffer, sizeof buffer}, &written);
  if (status != BT_STATUS_OK)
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
  BtEd25519Signature ed_sig = {};
  BtEcdsaSignature ec_sig = {};
  uint8_t raw_out[256];
  size_t raw_written = 0;
  if (bt_subtensor_extrinsic_ed25519_raw_address_encode(
          &extensions, {raw_address, sizeof raw_address}, &ed_sig, &call,
          {raw_out, sizeof raw_out}, &raw_written) != BT_STATUS_OK ||
      raw_written == 0)
    return 6;
  if (bt_subtensor_extrinsic_sr25519_raw_address_encode(
          &extensions, {raw_address, sizeof raw_address}, &signature, &call,
          {raw_out, sizeof raw_out}, &raw_written) != BT_STATUS_OK ||
      raw_written == 0)
    return 7;
  if (bt_subtensor_extrinsic_ecdsa_raw_address_encode(
          &extensions, {raw_address, sizeof raw_address}, &ec_sig, &call,
          {raw_out, sizeof raw_out}, &raw_written) != BT_STATUS_OK ||
      raw_written == 0)
    return 8;
  size_t required = 0;
  if (bt_subtensor_extrinsic_sr25519_raw_address_encode(
          &extensions, {raw_address, sizeof raw_address}, &signature, &call,
          {raw_out, raw_written - 2}, &required) != BT_STATUS_OUTPUT_TOO_SMALL ||
      required != raw_written - 1)
    return 9;
  BtSubtensorExtrinsicCursor cursor = {};
  BtExtrinsicPart part = {};
  BtBool has_value = 0;
  if (bt_subtensor_extrinsic_decode({raw_out, raw_written}, &cursor) != BT_STATUS_OK)
    return 10;
  if (bt_subtensor_extrinsic_cursor_next(&cursor, &part, &has_value) != BT_STATUS_OK ||
      has_value != BT_BOOL_TRUE || part.kind != BT_EXTRINSIC_PART_ADDRESS ||
      part.encoded.len != 2 + sizeof raw_address || part.encoded.ptr[0] != 2)
    return 11;
  return 0;
}
