#include "bittensor_subtensor.h"

#include <string.h>

int generated_sr25519_sign(const BtSr25519Keypair *keypair,
                           const BtSr25519SigningEntropy *entropy,
                           BtSlice expected) {
  BtSubtensorTransactionExtensions extensions = {0};
  BtSubtensorRuntimeCall call = {0};
  extensions.check_mortality.value.present = BT_BOOL_TRUE;
  extensions.check_mortality.value.value.period = 128u;
  extensions.check_mortality.value.value.phase = 2u;
  extensions.check_nonce = 30765u;
  extensions.check_metadata_hash.mode = BT_SUBTENSOR_MODE_DISABLED;
  extensions.check_metadata_hash.implicit.present = BT_BOOL_FALSE;
  call.kind = BT_SUBTENSOR_RUNTIME_CALL_SUBTENSOR_MODULE;
  call.value.subtensor_module.kind = BT_SUBTENSOR_SUBTENSOR_CALL_ADD_STAKE;
  for (size_t i = 0; i < 32u; ++i)
    call.value.subtensor_module.value.add_stake.hotkey.bytes[i] = (uint8_t)i;
  call.value.subtensor_module.value.add_stake.netuid.value = 1u;
  call.value.subtensor_module.value.add_stake.amount_staked.value = UINT64_C(1000000000);
  uint8_t output[192];
  memset(output, 0xa5, sizeof output);
  size_t written = 0u;
  if (bt_subtensor_extrinsic_sr25519_sign(
          &extensions, &call, keypair, entropy, BT_MUT_ARRAY(output), &written) !=
      BT_STATUS_OK) return __LINE__;
  if (written != expected.len || memcmp(output, expected.ptr, written) != 0) return __LINE__;
  memset(output, 0xa5, sizeof output);
  written = 71u;
  if (bt_subtensor_extrinsic_sr25519_sign(
          &extensions, &call, keypair, entropy, ((BtMutSlice){output, expected.len - 1u}), &written) !=
      BT_STATUS_OUTPUT_TOO_SMALL || written != expected.len) return __LINE__;
  for (size_t i = 0; i < sizeof output; ++i) if (output[i] != 0xa5u) return __LINE__;
  call.kind = 255u;
  written = 73u;
  if (bt_subtensor_extrinsic_sr25519_sign(
          &extensions, &call, keypair, entropy, BT_MUT_ARRAY(output), &written) !=
      BT_STATUS_RUNTIME_ENCODE_MISMATCH || written != 73u) return __LINE__;
  for (size_t i = 0; i < sizeof output; ++i) if (output[i] != 0xa5u) return __LINE__;
  return 0;
}

extern BtStatus bt_test_storage_storage_key_encode(
    BtMutSlice out, size_t *out_written);

int generated_unit_storage_caller(void) {
  const uint8_t expected[48] = {0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 202, 230, 105, 65, 217, 239, 189, 64, 78, 77, 136, 117, 142, 166, 118, 112};
  uint8_t output[64];
  size_t written = 0;
  for (size_t capacity = 0; capacity <= sizeof expected; ++capacity) {
    memset(output, 0xa5, sizeof output);
    written = 0xa5;
    const BtStatus status = bt_test_storage_storage_key_encode(
        (BtMutSlice){output, capacity}, &written);
    if (written != sizeof expected) return __LINE__;
    if (capacity < sizeof expected) {
      if (status != BT_STATUS_OUTPUT_TOO_SMALL) return __LINE__;
      for (size_t i = 0; i < sizeof output; ++i) if (output[i] != 0xa5) return __LINE__;
    } else {
      if (status != BT_STATUS_OK || memcmp(output, expected, sizeof expected) != 0) return __LINE__;
      for (size_t i = sizeof expected; i < sizeof output; ++i) if (output[i] != 0xa5) return __LINE__;
    }
  }
  memset(output, 0xa5, sizeof output);
  written = 0xa5;
  if (bt_test_storage_storage_key_encode((BtMutSlice){NULL, 1}, &written) != BT_STATUS_INVALID_ARGUMENT || written != 0xa5) return __LINE__;
  if (bt_test_storage_storage_key_encode((BtMutSlice){output, sizeof output}, NULL) != BT_STATUS_INVALID_ARGUMENT) return __LINE__;
  for (size_t i = 0; i < sizeof output; ++i) if (output[i] != 0xa5) return __LINE__;
  return 0;
}

int generated_compact_unit_index_caller(void) {
  const uint8_t expected[] = {5u, 0u, 1u, 0u};
  BtSubtensorBalancesTransferAllowDeathArgs arguments = {0};
  arguments.dest.kind = BT_SUBTENSOR_MULTI_ADDRESS_INDEX;
  uint8_t output[8];
  size_t written;
  for (size_t capacity = 0; capacity <= sizeof expected; ++capacity) {
    memset(output, 0xa5, sizeof output);
    written = 0xa5;
    BtStatus status = bt_subtensor_call_balances_transfer_allow_death_encode(
        &arguments, (BtMutSlice){output, capacity}, &written);
    if (written != sizeof expected) return __LINE__;
    if (capacity < sizeof expected) {
      if (status != BT_STATUS_OUTPUT_TOO_SMALL) return __LINE__;
      for (size_t i = 0; i < sizeof output; ++i) if (output[i] != 0xa5) return __LINE__;
    } else {
      if (status != BT_STATUS_OK || memcmp(output, expected, sizeof expected) != 0) return __LINE__;
      for (size_t i = sizeof expected; i < sizeof output; ++i) if (output[i] != 0xa5) return __LINE__;
    }
  }
  const uint8_t encoded[] = {20u, 4u, 5u, 0u, 1u, 0u};
  BtSubtensorExtrinsicCursor cursor;
  BtExtrinsicPart part;
  BtBool present = 0;
  if (bt_subtensor_extrinsic_decode((BtSlice){encoded, sizeof encoded}, &cursor) != BT_STATUS_OK) return __LINE__;
  if (bt_subtensor_extrinsic_cursor_next(&cursor, &part, &present) != BT_STATUS_OK || present != BT_BOOL_TRUE || part.kind != BT_EXTRINSIC_PART_CALL || part.encoded.len != sizeof expected || memcmp(part.encoded.ptr, expected, sizeof expected) != 0) return __LINE__;
  if (bt_subtensor_extrinsic_cursor_next(&cursor, &part, &present) != BT_STATUS_OK || present != BT_BOOL_FALSE) return __LINE__;
  const uint8_t trailing[] = {24u, 4u, 5u, 0u, 1u, 0u, 0u};
  if (bt_subtensor_extrinsic_decode((BtSlice){trailing, sizeof trailing}, &cursor) != BT_STATUS_OK) return __LINE__;
  if (bt_subtensor_extrinsic_cursor_next(&cursor, &part, &present) != BT_STATUS_RUNTIME_DECODE_MALFORMED) return __LINE__;

  {
    BtSubtensorRuntimeCall chain[32];
    memset(chain, 0, sizeof chain);
    chain[31].kind = BT_SUBTENSOR_RUNTIME_CALL_SUDO;
    chain[31].value.sudo.kind = BT_SUBTENSOR_SUDO_CALL_REMOVE_KEY;
    for (size_t i = 31u; i > 0u; --i) {
      chain[i - 1u].kind = BT_SUBTENSOR_RUNTIME_CALL_SUDO;
      chain[i - 1u].value.sudo.kind = BT_SUBTENSOR_SUDO_CALL_SUDO;
      chain[i - 1u].value.sudo.value.sudo = &chain[i];
    }
    uint8_t call_out[128];
    size_t call_written = 0u;
    BtSubtensorSudoSudoArgs depth_63_args = {&chain[1]};
    if (bt_subtensor_call_sudo_sudo_encode(
            &depth_63_args, BT_MUT_ARRAY(call_out), &call_written) != BT_STATUS_OK)
      return __LINE__;
    BtSubtensorSudoSudoArgs depth_65_args = {&chain[0]};
    if (bt_subtensor_call_sudo_sudo_encode(
            &depth_65_args, BT_MUT_ARRAY(call_out), &call_written) !=
        BT_STATUS_RUNTIME_NESTING_TOO_DEEP)
      return __LINE__;
  }

  {
    BtSubtensorRuntimeCall chain[31];
    memset(chain, 0, sizeof chain);
    chain[30].kind = BT_SUBTENSOR_RUNTIME_CALL_BALANCES;
    chain[30].value.balances.kind = BT_SUBTENSOR_BALANCES_CALL_TRANSFER_ALL;
    chain[30].value.balances.value.transfer_all.dest.kind = BT_SUBTENSOR_MULTI_ADDRESS_INDEX;
    chain[30].value.balances.value.transfer_all.keep_alive = BT_BOOL_FALSE;
    for (size_t i = 30u; i > 0u; --i) {
      chain[i - 1u].kind = BT_SUBTENSOR_RUNTIME_CALL_SUDO;
      chain[i - 1u].value.sudo.kind = BT_SUBTENSOR_SUDO_CALL_SUDO;
      chain[i - 1u].value.sudo.value.sudo = &chain[i];
    }
    uint8_t call_out[128];
    size_t call_written = 0u;
    BtSubtensorSudoSudoArgs depth_64_args = {&chain[1]};
    if (bt_subtensor_call_sudo_sudo_encode(
            &depth_64_args, BT_MUT_ARRAY(call_out), &call_written) != BT_STATUS_OK)
      return __LINE__;
    BtSubtensorSudoSudoArgs depth_66_args = {&chain[0]};
    if (bt_subtensor_call_sudo_sudo_encode(
            &depth_66_args, BT_MUT_ARRAY(call_out), &call_written) !=
        BT_STATUS_RUNTIME_NESTING_TOO_DEEP)
      return __LINE__;
  }

  {
    size_t vla_len = 8u;
    uint8_t vla[vla_len];
    memset(vla, 0, vla_len);
    BtSlice vla_ro = BT_ARRAY(vla);
    BtMutSlice vla_rw = BT_MUT_ARRAY(vla);
    BtScratch vla_sc = BT_SCRATCH_ARRAY(vla);
    if (vla_ro.len != 8u || vla_rw.len != 8u || vla_sc.len != 8u) return __LINE__;
  }

  return 0;
}

int generated_compact_header_caller(void) {
  BtSubtensorCoreInitializeBlockInput input = {0};
  input.header.number = 16384;
  uint8_t output[105];
  size_t written = 777;
  for (size_t i = 0; i < sizeof output; ++i) output[i] = 0xa5;
  if (bt_subtensor_api_core_initialize_block_encode(&input, (BtMutSlice){output, sizeof output}, &written) != BT_STATUS_OK || written != 101) return 1;
  for (size_t i = 0; i < 101; ++i) {
    uint8_t expected = i == 32 ? 2 : (i == 34 ? 1 : 0);
    if (output[i] != expected) return 2;
  }
  for (size_t i = 101; i < sizeof output; ++i) if (output[i] != 0xa5) return 3;
  for (size_t i = 0; i < sizeof output; ++i) output[i] = 0xa5;
  written = 777;
  if (bt_subtensor_api_core_initialize_block_encode(&input, (BtMutSlice){output, 100}, &written) != BT_STATUS_OUTPUT_TOO_SMALL || written != 101) return 4;
  for (size_t i = 0; i < sizeof output; ++i) if (output[i] != 0xa5) return 5;
  return 0;
}

int generated_crowdloan_create_caller(void) {
  const uint8_t remark[3] = {0xaa, 0xbb, 0xcc};
  BtSubtensorRuntimeCall root;
  BtSubtensorCrowdloanCreateArgs input;
  memset(&root, 0, sizeof(root));
  memset(&input, 0, sizeof(input));
  root.kind = BT_SUBTENSOR_RUNTIME_CALL_SYSTEM;
  root.value.system.kind = BT_SUBTENSOR_SYSTEM_CALL_REMARK;
  root.value.system.value.remark.ptr = remark;
  root.value.system.value.remark.len = 3;
  input.deposit.value = 1;
  input.min_contribution.value = 2;
  input.cap.value = 3;
  input.end = 4;
  input.call.value = &root;
  const uint8_t absent[8] = {27, 0, 4, 8, 12, 16, 0, 0};
  const uint8_t present[14] = {27, 0, 4, 8, 12, 16, 1, 0, 0, 12, 0xaa, 0xbb, 0xcc, 0};
  for (unsigned i = 0; i < 2; i++) {
    input.call.present = (BtBool)i;
    const uint8_t *expected = i == 0 ? absent : present;
    const size_t length = i == 0 ? sizeof(absent) : sizeof(present);
    uint8_t out[24];
    memset(out, 0xa5, sizeof(out));
    size_t written = 99;
    BtMutSlice output = {out, sizeof(out)};
    if (bt_subtensor_call_crowdloan_create_encode(&input, output, &written) != BT_STATUS_OK) return 1;
    if (written != length || memcmp(out, expected, length) != 0) return 2;
    for (size_t j = written; j < sizeof(out); j++) if (out[j] != 0xa5) return 3;
    memset(out, 0xa5, sizeof(out));
    output.len = length - 1;
    if (bt_subtensor_call_crowdloan_create_encode(&input, output, &written) != BT_STATUS_OUTPUT_TOO_SMALL) return 4;
    if (written != length) return 5;
    for (size_t j = 0; j < sizeof(out); j++) if (out[j] != 0xa5) return 6;
  }
  return 0;
}
