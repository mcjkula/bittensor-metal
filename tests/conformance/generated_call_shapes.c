#include "bittensor_subtensor.h"

#ifdef __cplusplus
static_assert(sizeof(BT_SUBTENSOR_METADATA_HASH) == 33, "metadata digest extent");
#else
_Static_assert(sizeof(BT_SUBTENSOR_METADATA_HASH) == 33, "metadata digest extent");
#endif

BtStatus generated_exact_call_shape(
    const BtSubtensorAddStakeArgs *args,
    uint8_t out[BT_SUBTENSOR_ADD_STAKE_BYTES]) {
  return bt_subtensor_call_add_stake_encode(args, out);
}

BtStatus generated_exact_call_null_output(const BtSubtensorAddStakeArgs *args) {
  return bt_subtensor_call_add_stake_encode(args, NULL);
}

BtStatus generated_bounded_call_shape(
    const BtSubtensorTimestampSetArgs *args,
    BtMutSlice out,
    size_t *out_written) {
  return bt_subtensor_call_timestamp_set_encode(args, out, out_written);
}

BtStatus generated_unbounded_call_shape(
    const BtSubtensorSetWeightsArgs *args,
    BtMutSlice out,
    size_t *out_written) {
  return bt_subtensor_call_set_weights_encode(args, out, out_written);
}

BtStatus generated_storage_shape(
    const BtAccountId32 *key,
    BtMutSlice out,
    size_t *written) {
  return bt_subtensor_storage_system_account_encode(key, out, written);
}

BtStatus generated_constant_shape(BtSubtensorBlockWeights *out) {
  return bt_subtensor_constant_system_block_weights_decode(out);
}

BtStatus generated_event_shape(BtSlice encoded, BtSubtensorSystemEvent *out) {
  return bt_subtensor_event_system_decode(encoded, out);
}

BtStatus generated_error_shape(BtSlice encoded, BtSubtensorSystemError *out) {
  return bt_subtensor_error_system_decode(encoded, out);
}

BtStatus generated_runtime_api_shape(BtMutSlice out, size_t *written) {
  return bt_subtensor_api_core_version_encode(out, written);
}

BtStatus generated_view_function_shape(
    const BtSubtensorProxyCheckPermissionsInput *input,
    BtMutSlice out,
    size_t *written) {
  return bt_subtensor_view_proxy_check_permissions_encode(input, out, written);
}

BtStatus generated_extension_shape(
    BtMutSlice value_out,
    size_t *value_written,
    BtMutSlice implicit_out,
    size_t *implicit_written) {
  return bt_subtensor_extension_check_spec_version_encode(
      value_out, value_written, implicit_out, implicit_written);
}

void generated_extensions_shape(
    BtSubtensorTransactionExtensions *extensions,
    BtRuntimeOptionalEra era) {
  extensions->check_mortality.value = era;
}

BtStatus generated_extrinsic_shape(BtSlice encoded, BtSubtensorExtrinsicCursor *out) {
  return bt_subtensor_extrinsic_decode(encoded, out);
}

BtStatus generated_extrinsic_next_shape(
    BtSubtensorExtrinsicCursor *cursor,
    BtExtrinsicPart *part,
    BtBool *has_value) {
  return bt_subtensor_extrinsic_cursor_next(cursor, part, has_value);
}

BtStatus generated_reused_input_call_shape(
    const BtSubtensorSetWeightsArgs *source,
    BtMutSlice out,
    size_t *written) {
  BtSubtensorSetMechanismWeightsArgs target;
  target.netuid = source->netuid;
  target.mecid.value = 0u;
  target.dests = source->dests;
  target.weights = source->weights;
  target.version_key = source->version_key;
  return bt_subtensor_call_set_mechanism_weights_encode(&target, out, written);
}

void generated_reused_variant_inputs(
    BtSubtensorDigestItem *digest,
    BtSubtensorSubtensorCall *call,
    const BtSubtensorAddStakeArgs *args) {
  digest->value.other = digest->value.pre_runtime.field_1;
  call->value.add_stake = *args;
  call->value.set_mechanism_weights.dests = call->value.set_weights.dests;
  call->value.set_mechanism_weights.weights = call->value.set_weights.weights;
}

BtStatus generated_raw_address_ed25519_shape(
    const BtSubtensorTransactionExtensions *extensions,
    BtSlice raw_address,
    const BtEd25519Signature *signature,
    const BtSubtensorRuntimeCall *call,
    BtMutSlice out,
    size_t *written) {
  return bt_subtensor_extrinsic_ed25519_raw_address_encode(
      extensions, raw_address, signature, call, out, written);
}

BtStatus generated_raw_address_sr25519_shape(
    const BtSubtensorTransactionExtensions *extensions,
    BtSlice raw_address,
    const BtSr25519Signature *signature,
    const BtSubtensorRuntimeCall *call,
    BtMutSlice out,
    size_t *written) {
  return bt_subtensor_extrinsic_sr25519_raw_address_encode(
      extensions, raw_address, signature, call, out, written);
}

BtStatus generated_raw_address_ecdsa_shape(
    const BtSubtensorTransactionExtensions *extensions,
    BtSlice raw_address,
    const BtEcdsaSignature *signature,
    const BtSubtensorRuntimeCall *call,
    BtMutSlice out,
    size_t *written) {
  return bt_subtensor_extrinsic_ecdsa_raw_address_encode(
      extensions, raw_address, signature, call, out, written);
}

BtStatus generated_active_view_shape(BtSlice encoded, BtSubtensorBoolCursor *cursor) {
  return bt_subtensor_storage_active_decode(encoded, cursor);
}

BtStatus generated_validator_permit_view_shape(BtSlice encoded, BtSubtensorBoolCursor *cursor) {
  return bt_subtensor_storage_validator_permit_decode(encoded, cursor);
}

BtStatus generated_direct_nested_call_shape(
    const BtSubtensorSubtensorCall *source,
    BtMutSlice out,
    size_t *written) {
  const BtSubtensorSetWeightsArgs target = source->value.set_weights;
  return bt_subtensor_call_set_weights_encode(&target, out, written);
}

void generated_named_input_identity(
    const BtSubtensorPulse *source,
    BtSubtensorBeaconConfiguration *target) {
  target->hash = source->randomness;
  target->group_hash = target->hash;
  target->scheme_id = target->group_hash;
  target->metadata.beacon_id = target->scheme_id;
}
