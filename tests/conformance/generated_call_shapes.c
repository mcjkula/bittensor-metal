#include "bittensor_metal_node_subtensor.h"

#ifdef __cplusplus
static_assert(sizeof(BITTENSOR_METAL_NODE_SUBTENSOR_METADATA_HASH) == 33, "metadata digest extent");
#else
_Static_assert(sizeof(BITTENSOR_METAL_NODE_SUBTENSOR_METADATA_HASH) == 33, "metadata digest extent");
#endif

BittensorMetalStatus generated_exact_call_shape(
    const BittensorMetalNodeSubtensorSubtensorModuleAddStakeArguments *arguments,
    uint8_t out[BITTENSOR_METAL_NODE_SUBTENSOR_SUBTENSOR_MODULE_ADD_STAKE_ENCODED_BYTES]) {
  return bittensor_metal_node_subtensor_call_subtensor_module_add_stake_encode(arguments, out);
}

BittensorMetalStatus generated_exact_call_null_output(
    const BittensorMetalNodeSubtensorSubtensorModuleAddStakeArguments *arguments) {
  return bittensor_metal_node_subtensor_call_subtensor_module_add_stake_encode(arguments, NULL);
}

BittensorMetalStatus generated_bounded_call_shape(
    const BittensorMetalNodeSubtensorTimestampSetArguments *arguments,
    BittensorMetalMutSlice out,
    size_t *out_written) {
  return bittensor_metal_node_subtensor_call_timestamp_set_encode(arguments, out, out_written);
}

BittensorMetalStatus generated_unbounded_call_shape(
    const BittensorMetalNodeSubtensorSubtensorModuleSetWeightsArguments *arguments,
    BittensorMetalMutSlice out,
    size_t *out_written) {
  return bittensor_metal_node_subtensor_call_subtensor_module_set_weights_encode(
      arguments, out, out_written);
}

BittensorMetalStatus generated_storage_shape(
    const BittensorMetalNodeSubtensorSystemAccountKey *key,
    BittensorMetalMutSlice out, size_t *written) {
  return bittensor_metal_node_subtensor_storage_system_account_encode(key, out, written);
}

BittensorMetalStatus generated_constant_shape(
    BittensorMetalNodeSubtensorFrameSystemLimitsBlockWeights *out) {
  return bittensor_metal_node_subtensor_constant_system_block_weights_decode(out);
}

BittensorMetalStatus generated_event_shape(
    BittensorMetalSlice encoded, BittensorMetalNodeSubtensorFrameSystemPalletEvent *out) {
  return bittensor_metal_node_subtensor_event_system_decode(encoded, out);
}

BittensorMetalStatus generated_error_shape(
    BittensorMetalSlice encoded, BittensorMetalNodeSubtensorFrameSystemPalletError *out) {
  return bittensor_metal_node_subtensor_error_system_decode(encoded, out);
}

BittensorMetalStatus generated_runtime_api_shape(
    BittensorMetalMutSlice out, size_t *written) {
  return bittensor_metal_node_subtensor_runtime_api_core_version_encode(out, written);
}

BittensorMetalStatus generated_view_function_shape(
    const BittensorMetalNodeSubtensorProxyCheckPermissionsInput *input,
    BittensorMetalMutSlice out, size_t *written) {
  return bittensor_metal_node_subtensor_view_function_proxy_check_permissions_encode(input, out, written);
}

BittensorMetalStatus generated_extension_shape(
    BittensorMetalMutSlice value_out, size_t *value_written,
    BittensorMetalMutSlice implicit_out, size_t *implicit_written) {
  return bittensor_metal_node_subtensor_extension_check_spec_version_encode(
      value_out, value_written, implicit_out, implicit_written);
}

BittensorMetalStatus generated_extrinsic_shape(
    BittensorMetalSlice encoded, BittensorMetalNodeSubtensorExtrinsicCursor *out) {
  return bittensor_metal_node_subtensor_extrinsic_decode(encoded, out);
}

BittensorMetalStatus generated_reused_input_call_shape(
    const BittensorMetalNodeSubtensorSubtensorModuleSetWeightsArguments *source,
    BittensorMetalMutSlice out, size_t *written) {
  BittensorMetalNodeSubtensorSubtensorModuleSetMechanismWeightsArguments target;
  target.dests = source->dests;
  target.weights = source->weights;
  return bittensor_metal_node_subtensor_call_subtensor_module_set_mechanism_weights_encode(
      &target, out, written);
}

void generated_reused_variant_inputs(
    BittensorMetalNodeSubtensorSpRuntimeGenericDigestDigestItem *digest,
    BittensorMetalNodeSubtensorPalletSubtensorPalletCall *call) {
    digest->value.other.value = digest->value.pre_runtime.field_1;
    call->value.set_mechanism_weights.dests = call->value.set_weights.dests;
    call->value.set_mechanism_weights.weights = call->value.set_weights.weights;
}

BittensorMetalStatus generated_raw_address_ed25519_shape(
    const BittensorMetalNodeSubtensorTransactionExtensions *extensions,
    BittensorMetalSlice raw_address,
    const BittensorMetalEd25519Signature *signature,
    const BittensorMetalNodeSubtensorNodeSubtensorRuntimeRuntimeCall *call,
    BittensorMetalMutSlice out, size_t *written) {
  return bittensor_metal_node_subtensor_extrinsic_ed25519_raw_address_encode(
      extensions, raw_address, signature, call, out, written);
}

BittensorMetalStatus generated_raw_address_sr25519_shape(
    const BittensorMetalNodeSubtensorTransactionExtensions *extensions,
    BittensorMetalSlice raw_address,
    const BittensorMetalSr25519Signature *signature,
    const BittensorMetalNodeSubtensorNodeSubtensorRuntimeRuntimeCall *call,
    BittensorMetalMutSlice out, size_t *written) {
  return bittensor_metal_node_subtensor_extrinsic_sr25519_raw_address_encode(
      extensions, raw_address, signature, call, out, written);
}

BittensorMetalStatus generated_raw_address_ecdsa_shape(
    const BittensorMetalNodeSubtensorTransactionExtensions *extensions,
    BittensorMetalSlice raw_address,
    const BittensorMetalEcdsaSignature *signature,
    const BittensorMetalNodeSubtensorNodeSubtensorRuntimeRuntimeCall *call,
    BittensorMetalMutSlice out, size_t *written) {
  return bittensor_metal_node_subtensor_extrinsic_ecdsa_raw_address_encode(
      extensions, raw_address, signature, call, out, written);
}

BittensorMetalStatus generated_active_view_shape(
    BittensorMetalSlice encoded,
    BittensorMetalNodeSubtensorSubtensorModuleActiveCursor *cursor) {
  return bittensor_metal_node_subtensor_storage_subtensor_module_active_decode(encoded, cursor);
}

BittensorMetalStatus generated_validator_permit_view_shape(
    BittensorMetalSlice encoded,
    BittensorMetalNodeSubtensorSubtensorModuleActiveCursor *cursor) {
  return bittensor_metal_node_subtensor_storage_subtensor_module_validator_permit_decode(encoded, cursor);
}

BittensorMetalStatus generated_direct_nested_call_shape(
    const BittensorMetalNodeSubtensorPalletSubtensorPalletCall *source,
    BittensorMetalMutSlice out, size_t *written) {
  BittensorMetalNodeSubtensorSubtensorModuleSetWeightsArguments target;
  target.netuid = source->value.set_weights.netuid;
  target.dests = source->value.set_weights.dests;
  target.weights = source->value.set_weights.weights;
  target.version_key = source->value.set_weights.version_key;
  return bittensor_metal_node_subtensor_call_subtensor_module_set_weights_encode(
      &target, out, written);
}

void generated_named_input_identity(
    const BittensorMetalNodeSubtensorPalletDrandTypesPulse *source,
    BittensorMetalNodeSubtensorPalletDrandTypesBeaconConfiguration *target) {
  target->hash = source->randomness;
  target->group_hash = target->hash;
  target->scheme_id = target->group_hash;
  target->metadata.beacon_id = target->scheme_id;
}
