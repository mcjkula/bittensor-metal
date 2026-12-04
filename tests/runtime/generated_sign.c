#include "bittensor_metal_node_subtensor.h"

#include <string.h>

int generated_sr25519_sign(const BittensorMetalSr25519Keypair *keypair,
                           const BittensorMetalSr25519SigningEntropy *entropy,
                           BittensorMetalSlice expected) {
  BittensorMetalNodeSubtensorTransactionExtensions extensions = {0};
  BittensorMetalNodeSubtensorNodeSubtensorRuntimeRuntimeCall call = {0};
  extensions.check_mortality.value.value.kind =
      BITTENSOR_METAL_NODE_SUBTENSOR_SP_RUNTIME_GENERIC_ERA_ERA_MORTAL38;
  extensions.check_nonce.value.value = 30765u;
  extensions.check_metadata_hash.value.mode.kind =
      BITTENSOR_METAL_NODE_SUBTENSOR_FRAME_METADATA_HASH_EXTENSION_MODE_DISABLED;
  extensions.check_metadata_hash.implicit.kind =
      BITTENSOR_METAL_NODE_SUBTENSOR_EXTRINSIC_CHECK_METADATA_HASH_IMPLICIT_INPUT_NONE;
  call.kind = BITTENSOR_METAL_NODE_SUBTENSOR_NODE_SUBTENSOR_RUNTIME_RUNTIME_CALL_SUBTENSOR_MODULE;
  call.value.subtensor_module.value.kind =
      BITTENSOR_METAL_NODE_SUBTENSOR_PALLET_SUBTENSOR_PALLET_CALL_ADD_STAKE;
  for (size_t i = 0; i < 32u; ++i)
    call.value.subtensor_module.value.value.add_stake.hotkey.value[i] = (uint8_t)i;
  call.value.subtensor_module.value.value.add_stake.netuid.value = 1u;
  call.value.subtensor_module.value.value.add_stake.amount_staked.value = UINT64_C(1000000000);
  uint8_t output[192];
  memset(output, 0xa5, sizeof output);
  size_t written = 0u;
  if (bittensor_metal_node_subtensor_extrinsic_sr25519_sign(
          &extensions, &call, keypair, entropy, BITTENSOR_METAL_BUF(output), &written) !=
      BITTENSOR_METAL_STATUS_OK) return __LINE__;
  if (written != expected.len || memcmp(output, expected.ptr, written) != 0) return __LINE__;
  memset(output, 0xa5, sizeof output);
  written = 71u;
  if (bittensor_metal_node_subtensor_extrinsic_sr25519_sign(
          &extensions, &call, keypair, entropy, ((BittensorMetalMutSlice){output, expected.len - 1u}), &written) !=
      BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL || written != expected.len) return __LINE__;
  for (size_t i = 0; i < sizeof output; ++i) if (output[i] != 0xa5u) return __LINE__;
  call.kind = 255u;
  written = 73u;
  if (bittensor_metal_node_subtensor_extrinsic_sr25519_sign(
          &extensions, &call, keypair, entropy, BITTENSOR_METAL_BUF(output), &written) !=
      BITTENSOR_METAL_STATUS_RUNTIME_ENCODE_MISMATCH || written != 73u) return __LINE__;
  for (size_t i = 0; i < sizeof output; ++i) if (output[i] != 0xa5u) return __LINE__;
  return 0;
}


extern BittensorMetalStatus bittensor_metal_test_blake2_128_unit_only_storage_storage_key_encode(
    BittensorMetalMutSlice out, size_t *out_written);

int generated_unit_storage_caller(void) {
  const uint8_t expected[48] = {0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 202, 230, 105, 65, 217, 239, 189, 64, 78, 77, 136, 117, 142, 166, 118, 112};
  uint8_t output[64];
  size_t written = 0;
  for (size_t capacity = 0; capacity <= sizeof expected; ++capacity) {
    memset(output, 0xa5, sizeof output);
    written = 0xa5;
    const BittensorMetalStatus status = bittensor_metal_test_blake2_128_unit_only_storage_storage_key_encode(
        (BittensorMetalMutSlice){output, capacity}, &written);
    if (written != sizeof expected) return __LINE__;
    if (capacity < sizeof expected) {
      if (status != BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL) return __LINE__;
      for (size_t i = 0; i < sizeof output; ++i) if (output[i] != 0xa5) return __LINE__;
    } else {
      if (status != BITTENSOR_METAL_STATUS_OK || memcmp(output, expected, sizeof expected) != 0) return __LINE__;
      for (size_t i = sizeof expected; i < sizeof output; ++i) if (output[i] != 0xa5) return __LINE__;
    }
  }
  memset(output, 0xa5, sizeof output);
  written = 0xa5;
  if (bittensor_metal_test_blake2_128_unit_only_storage_storage_key_encode((BittensorMetalMutSlice){NULL, 1}, &written) != BITTENSOR_METAL_STATUS_INVALID_ARGUMENT || written != 0xa5) return __LINE__;
  if (bittensor_metal_test_blake2_128_unit_only_storage_storage_key_encode((BittensorMetalMutSlice){output, sizeof output}, NULL) != BITTENSOR_METAL_STATUS_INVALID_ARGUMENT) return __LINE__;
  for (size_t i = 0; i < sizeof output; ++i) if (output[i] != 0xa5) return __LINE__;
  return 0;
}

int generated_compact_unit_index_caller(void) {
  const uint8_t expected[] = {5u, 0u, 1u, 0u};
  BittensorMetalNodeSubtensorBalancesTransferAllowDeathArguments arguments = {0};
  arguments.dest.kind = BITTENSOR_METAL_NODE_SUBTENSOR_SP_RUNTIME_MULTIADDRESS_MULTI_ADDRESS_INDEX;
  uint8_t output[8];
  size_t written;
  for (size_t capacity = 0; capacity <= sizeof expected; ++capacity) {
    memset(output, 0xa5, sizeof output);
    written = 0xa5;
    BittensorMetalStatus status = bittensor_metal_node_subtensor_call_balances_transfer_allow_death_encode(
        &arguments, (BittensorMetalMutSlice){output, capacity}, &written);
    if (written != sizeof expected) return __LINE__;
    if (capacity < sizeof expected) {
      if (status != BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL) return __LINE__;
      for (size_t i = 0; i < sizeof output; ++i) if (output[i] != 0xa5) return __LINE__;
    } else {
      if (status != BITTENSOR_METAL_STATUS_OK || memcmp(output, expected, sizeof expected) != 0) return __LINE__;
      for (size_t i = sizeof expected; i < sizeof output; ++i) if (output[i] != 0xa5) return __LINE__;
    }
  }
  const uint8_t encoded[] = {20u, 4u, 5u, 0u, 1u, 0u};
  BittensorMetalNodeSubtensorExtrinsicCursor cursor;
  BittensorMetalExtrinsicPart part;
  BittensorMetalBool present = 0;
  if (bittensor_metal_node_subtensor_extrinsic_decode((BittensorMetalSlice){encoded, sizeof encoded}, &cursor) != BITTENSOR_METAL_STATUS_OK) return __LINE__;
  if (bittensor_metal_node_subtensor_extrinsic_cursor_next(&cursor, &part, &present) != BITTENSOR_METAL_STATUS_OK || present != BITTENSOR_METAL_TRUE || part.kind != BITTENSOR_METAL_EXTRINSIC_PART_CALL || part.encoded.len != sizeof expected || memcmp(part.encoded.ptr, expected, sizeof expected) != 0) return __LINE__;
  if (bittensor_metal_node_subtensor_extrinsic_cursor_next(&cursor, &part, &present) != BITTENSOR_METAL_STATUS_OK || present != BITTENSOR_METAL_FALSE) return __LINE__;
  const uint8_t trailing[] = {24u, 4u, 5u, 0u, 1u, 0u, 0u};
  if (bittensor_metal_node_subtensor_extrinsic_decode((BittensorMetalSlice){trailing, sizeof trailing}, &cursor) != BITTENSOR_METAL_STATUS_OK) return __LINE__;
  if (bittensor_metal_node_subtensor_extrinsic_cursor_next(&cursor, &part, &present) != BITTENSOR_METAL_STATUS_RUNTIME_DECODE_MALFORMED) return __LINE__;
  return 0;
}

int generated_compact_header_caller(void) {
  BittensorMetalNodeSubtensorCoreInitializeBlockInput input = {0};
  input.header.number = 16384;
  uint8_t output[105];
  size_t written = 777;
  for (size_t i = 0; i < sizeof output; ++i) output[i] = 0xa5;
  if (bittensor_metal_node_subtensor_runtime_api_core_initialize_block_encode(&input, (BittensorMetalMutSlice){output, sizeof output}, &written) != BITTENSOR_METAL_STATUS_OK || written != 101) return 1;
  for (size_t i = 0; i < 101; ++i) {
    uint8_t expected = i == 32 ? 2 : (i == 34 ? 1 : 0);
    if (output[i] != expected) return 2;
  }
  for (size_t i = 101; i < sizeof output; ++i) if (output[i] != 0xa5) return 3;
  for (size_t i = 0; i < sizeof output; ++i) output[i] = 0xa5;
  written = 777;
  if (bittensor_metal_node_subtensor_runtime_api_core_initialize_block_encode(&input, (BittensorMetalMutSlice){output, 100}, &written) != BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL || written != 101) return 4;
  for (size_t i = 0; i < sizeof output; ++i) if (output[i] != 0xa5) return 5;
  return 0;
}

int generated_crowdloan_create_caller(void) {
  const uint8_t remark[3] = {0xaa,0xbb,0xcc};
  BittensorMetalNodeSubtensorNodeSubtensorRuntimeRuntimeCall root;
  BittensorMetalNodeSubtensorCrowdloanCreateCallInput call;
  BittensorMetalNodeSubtensorCrowdloanCreateArguments input;
  memset(&root,0,sizeof(root)); memset(&call,0,sizeof(call)); memset(&input,0,sizeof(input));
  root.kind = 0;
  root.value.system.value.kind = 0;
  root.value.system.value.value.remark.remark.values = remark;
  root.value.system.value.value.remark.remark.length = 3;
  call.value.some.value = &root;
  input.deposit.value.value = 1;
  input.min_contribution.value.value = 2;
  input.cap.value.value = 3;
  input.end = 4;
  input.call = &call;
  const uint8_t absent[8] = {27,0,4,8,12,16,0,0};
  const uint8_t present[14] = {27,0,4,8,12,16,1,0,0,12,0xaa,0xbb,0xcc,0};
  for (unsigned i=0;i<2;i++) {
    call.kind = (uint8_t)i;
    const uint8_t *expected = i==0 ? absent : present;
    const size_t length = i==0 ? sizeof(absent) : sizeof(present);
    uint8_t out[24]; memset(out,0xa5,sizeof(out));
    size_t written = 99;
    BittensorMetalMutSlice output = {out,sizeof(out)};
    if (bittensor_metal_node_subtensor_call_crowdloan_create_encode(&input,output,&written) != BITTENSOR_METAL_STATUS_OK) return 1;
    if (written!=length || memcmp(out,expected,length)!=0) return 2;
    for (size_t j=written;j<sizeof(out);j++) if(out[j]!=0xa5) return 3;
    memset(out,0xa5,sizeof(out)); output.len=length-1;
    if (bittensor_metal_node_subtensor_call_crowdloan_create_encode(&input,output,&written) != BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL) return 4;
    if(written!=length) return 5;
    for(size_t j=0;j<sizeof(out);j++) if(out[j]!=0xa5) return 6;
  }
  return 0;
}
