#include "c_api_kat.h"
#include "c_fixtures.h"
#include <stdlib.h>

int shield_transaction_kat(const BtMetadata *metadata) {
  uint8_t proof[16384], digest[32], message[256], inner_message[256], output[33000], max_call[32000];
  uint8_t retained_shield_outer_extension[sizeof(shield_outer_extension) + 32u];
  memset(retained_shield_outer_extension, 0xa5, sizeof(retained_shield_outer_extension));
  memcpy(retained_shield_outer_extension, shield_outer_extension, sizeof(shield_outer_extension));
  uint8_t retained_shield_outer_implicit[sizeof(shield_outer_implicit) + 32u];
  memset(retained_shield_outer_implicit, 0xa5, sizeof(retained_shield_outer_implicit));
  memcpy(retained_shield_outer_implicit, shield_outer_implicit, sizeof(shield_outer_implicit));
  uint8_t retained_header_encoded_header[sizeof(header_encoded_header) + 32u];
  memset(retained_header_encoded_header, 0xa5, sizeof(retained_header_encoded_header));
  memcpy(retained_header_encoded_header, header_encoded_header, sizeof(header_encoded_header));
  _Alignas(size_t) uint8_t proof_workspace[65536];
  _Alignas(2) uint8_t shield_scratch[3200];
  size_t scratch_size = 0u, required = 0u, proof_len = 0u, message_len = 0u, inner_message_len = 0u, written = 0u;
  BtAccountId32 account, returned;
  BtH256 hash;
  BtEd25519Seed seed;
  BtEd25519PublicKey ed_public;
  BtEd25519Signature ed_signature;
  BtSr25519MiniSecret mini_secret;
  BtSr25519Keypair keypair;
  BtSr25519PublicKey sr_public;
  BtSr25519Signature sr_signature;
  BtSr25519SigningEntropy entropy;
  BtEcdsaPrivateKey private_key;
  BtEcdsaSignature signature_ecdsa;
  BtShieldEncryptSeed encrypt_seed;
  memcpy(seed.bytes, ed25519_seed, 32u);
  memcpy(mini_secret.bytes, sr25519_seed, 32u);
  memcpy(entropy.bytes, sr25519_entropy, 32u);
  memcpy(private_key.bytes, ecdsa_private_key, 32u);
  memcpy(encrypt_seed.m, shield_m, sizeof(encrypt_seed.m));
  memcpy(encrypt_seed.nonce, shield_nonce, sizeof(encrypt_seed.nonce));
  OK(bt_crypto_ed25519_public_key_derive(&seed, &ed_public));
  OK(bt_crypto_sr25519_keypair_from_mini_secret(&mini_secret, &keypair));
  OK(bt_crypto_sr25519_public_key(&keypair, &sr_public));
  OK(bt_metadata_proof_encode_scratch_size(metadata, &scratch_size));
  uint8_t *scratch = malloc(scratch_size);
  CHECK(scratch != NULL);
  {
    memset(proof, 0xa5, 64u);
    size_t untouched_required = SIZE_MAX, untouched_len = SIZE_MAX;
    const BtShieldProofInput overlap_proof_input = {
        INPUT(metadata_call), INPUT(header_extension), INPUT(header_implicit),
        BT_SLICE(proof, 16u),
        BT_SLICE(retained_shield_outer_implicit, sizeof(shield_outer_implicit)),
        9u, BT_LIT("TAO")};
    CHECK(bt_shield_proof_encode(metadata, &overlap_proof_input,
        (BtScratch){scratch, scratch_size}, &untouched_required, BT_MUT_ARRAY(proof), &untouched_len, digest) == BT_STATUS_OVERLAPPING_RANGES);
    CHECK(untouched_required == SIZE_MAX && untouched_len == SIZE_MAX);
    for (size_t i = 0u; i < 64u; ++i) CHECK(proof[i] == 0xa5u);
  }
  const BtShieldProofInput shield_proof_input = {
      INPUT(metadata_call), INPUT(header_extension), INPUT(header_implicit),
      BT_SLICE(retained_shield_outer_extension, sizeof(shield_outer_extension)),
      BT_SLICE(retained_shield_outer_implicit, sizeof(shield_outer_implicit)),
      9u, BT_LIT("TAO")};
  OK(bt_shield_proof_encode(metadata, &shield_proof_input,
      (BtScratch){scratch, scratch_size}, &required, BT_MUT_ARRAY(proof), &proof_len, digest));
  CHECK(memcmp(digest, header_implicit + sizeof(header_implicit) - 32u, 32u) == 0);
  CHECK(bt_shield_transaction_workspace_align() == _Alignof(uint64_t));
  uint8_t max_extension[17], max_outer_extension[17u + 32u];
  memset(max_outer_extension, 0xa5, sizeof(max_outer_extension));
  {
    uint8_t nonce_bytes[5], outer_nonce_bytes[5], tip_bytes[9], implicit_bytes[105];
    size_t nonce_len = 0u, outer_nonce_len = 0u, tip_len = 0u;
    OK(bt_scale_compact_u64_encode(UINT32_MAX, BT_MUT_ARRAY(nonce_bytes), &nonce_len));
    OK(bt_scale_compact_u64_encode(UINT32_MAX - 1u, BT_MUT_ARRAY(outer_nonce_bytes), &outer_nonce_len));
    OK(bt_scale_compact_u64_encode(UINT64_MAX, BT_MUT_ARRAY(tip_bytes), &tip_len));
    CHECK(nonce_len == 5u && outer_nonce_len == 5u && tip_len == 9u);
    for (size_t side = 0u; side < 2u; ++side) {
      BtMetadataProofTransaction *source = NULL;
      BtMetadataProofTransactionExtensionCursor cursor;
      BtMetadataProofTransactionExtension item;
      BtRuntimeTransactionExtension values[13];
      BtBool has_value = 0u;
      size_t extension_len = 0u, implicit_len = 0u;
      const BtSlice source_extension = side == 0u ?
          BT_SLICE(header_extension, sizeof(header_extension)) :
          BT_SLICE(shield_outer_extension, sizeof(shield_outer_extension));
      const BtSlice source_implicit = side == 0u ?
          BT_SLICE(header_implicit, sizeof(header_implicit)) :
          BT_SLICE(shield_outer_implicit, sizeof(shield_outer_implicit));
      OK(bt_metadata_proof_transaction_init(((BtSlice){proof, proof_len}), BT_SLICE(metadata_call, sizeof(metadata_call)), source_extension, source_implicit, BT_MUT_ARRAY(proof_workspace), &required, &source));
      OK(bt_metadata_proof_transaction_extension_cursor_init(source, &cursor));
      for (size_t index = 0u; index < 13u; ++index) {
        OK(bt_metadata_proof_transaction_extension_cursor_next(&cursor, &item, &has_value));
        CHECK(has_value == 1u);
        values[index] = (BtRuntimeTransactionExtension){item.identifier, item.extension, item.implicit};
        if (item.identifier.len == sizeof("CheckNonce") - 1u && memcmp(item.identifier.ptr, "CheckNonce", item.identifier.len) == 0)
          values[index].extension = side == 0u ? (BtSlice){nonce_bytes, nonce_len} :
              (BtSlice){outer_nonce_bytes, outer_nonce_len};
        if (item.identifier.len == sizeof("ChargeTransactionPayment") - 1u && memcmp(item.identifier.ptr, "ChargeTransactionPayment", item.identifier.len) == 0)
          values[index].extension = (BtSlice){tip_bytes, tip_len};
      }
      OK(bt_metadata_proof_transaction_extension_cursor_next(&cursor, &item, &has_value));
      CHECK(has_value == 0u);
      OK(bt_runtime_transaction_extensions_encode(metadata, (BtRuntimeTransactionExtensionSlice){values, 13u}, (BtMutSlice){side == 0u ? max_extension : max_outer_extension, 17u}, &extension_len, BT_MUT_ARRAY(implicit_bytes), &implicit_len));
      CHECK(extension_len == 17u && implicit_len == source_implicit.len && memcmp(implicit_bytes, source_implicit.ptr, implicit_len) == 0);
    }
  }
  const BtSliceSlice header_nodes = {header_state_nodes, sizeof(header_state_nodes) / sizeof(header_state_nodes[0])};
  for (size_t call_index = 0u; call_index < 3u; ++call_index) {
    BtSlice encoded_call = INPUT(metadata_call);
    const BtSlice extension_input = call_index == 0u ? INPUT(header_extension) : INPUT(max_extension);
    uint8_t *const outer_extension_backing = call_index == 0u ? retained_shield_outer_extension : max_outer_extension;
    const BtSlice outer_extension_input = {outer_extension_backing, call_index == 0u ? sizeof(shield_outer_extension) : 17u};

    if (call_index != 0u) {
      const size_t payload = 31494u + call_index;
      size_t field_len = 0u, call_len = 0u;
      uint32_t error_field = UINT32_MAX;
      BtValueEncoderCursor encoder;
      const BtMetadataCall call = {BT_LIT("System"), BT_LIT("remark")};
      uint8_t *remark_payload = malloc(payload);
      uint8_t *remark_encoded = malloc(payload + 8u);
      CHECK(remark_payload != NULL && remark_encoded != NULL);
      memset(remark_payload, 0x42, payload);
      OK(bt_scale_bytes_encode((BtSlice){remark_payload, payload},
          (BtMutSlice){remark_encoded, payload + 8u}, &field_len));
      OK(bt_metadata_value_encoder_cursor_call_init(metadata, &call, BT_MUT_ARRAY(max_call), &encoder));
      OK(bt_metadata_value_encoder_cursor_encoded_push(&encoder,
          (BtSlice){remark_encoded, field_len}, &call_len));
      OK(bt_metadata_value_encode(&encoder, &call_len, &error_field));
      free(remark_encoded);
      free(remark_payload);
      CHECK(call_len == payload + 6u);
      encoded_call = (BtSlice){max_call, call_len};
    }
  for (uint8_t scheme = 0u; scheme < 3u; ++scheme) {
    if (scheme == 0u) memcpy(account.bytes, ed_public.bytes, 32u);
    else if (scheme == 1u) memcpy(account.bytes, sr_public.bytes, 32u);
    else OK(bt_crypto_blake2_256_hash(INPUT(ecdsa_compressed_public_key), account.bytes));
    BtMetadataProofTransaction *proof_transaction = NULL;
    BtSubtensorSigningTransaction *signing = NULL;
    BtSubtensorSigningTransactionMeasurement signing_measurement;
    OK(bt_metadata_proof_transaction_init(BT_SLICE(proof, proof_len), encoded_call,
        extension_input, INPUT(header_implicit), BT_MUT_ARRAY(proof_workspace), &required, &proof_transaction));
    const BtSubtensorSigningTransactionInput signing_tx_input = {
        account, INPUT(header_encoded_header), header_nodes,
        (BtSubtensorCallPreimageInputSlice){NULL, 0u}};
    CHECK(bt_subtensor_signing_transaction_init(proof_transaction, &signing_tx_input,
        (BtScratch){NULL, 0u}, (BtMutSlice){NULL, 0u},
        &signing_measurement, NULL) == BT_STATUS_INSUFFICIENT_WORKSPACE);
    uint8_t *signing_workspace = malloc(signing_measurement.workspace);
    uint8_t *signing_scratch = malloc(signing_measurement.scratch);
    CHECK(signing_workspace != NULL && signing_scratch != NULL);
    OK(bt_subtensor_signing_transaction_init(proof_transaction, &signing_tx_input,
        (BtScratch){signing_scratch, signing_measurement.scratch},
        (BtMutSlice){signing_workspace, signing_measurement.workspace}, &signing_measurement, &signing));
    OK(bt_subtensor_signing_transaction_signing_message_encode(signing, BT_MUT_ARRAY(inner_message), &inner_message_len));
    BtShieldOuterTransactionInput outer = {
      outer_extension_input, BT_SLICE(retained_shield_outer_implicit, sizeof(shield_outer_implicit)),
      BT_SLICE(retained_header_encoded_header, sizeof(header_encoded_header)),
      {shield_state_nodes, sizeof(shield_state_nodes) / sizeof(shield_state_nodes[0])}, account};
    BtShieldTransaction *transaction = NULL;
    BtShieldEncryptedTransaction *encrypted = NULL;
    BtShieldTransactionMeasurement measurement;
    memset(&measurement, 0xa5, sizeof(measurement));
    const BtShieldTransactionMeasurement before_measurement = measurement;
    const BtStatus measured = bt_shield_transaction_init(signing, &outer,
        (BtMutSlice){NULL, 0u}, &measurement, &transaction);
    if (call_index == 2u) {
      CHECK(measured == BT_STATUS_INVALID_ARGUMENT);
      CHECK(memcmp(&measurement, &before_measurement, sizeof(measurement)) == 0 && transaction == NULL);
      OK(bt_subtensor_signing_transaction_account(signing, &returned));
      CHECK(memcmp(returned.bytes, account.bytes, sizeof(account.bytes)) == 0);
      const BtSlice ordinary_message = {inner_message, inner_message_len};
      switch (scheme) {
        case 0u:
          OK(bt_crypto_ed25519_sign(&seed, ordinary_message, &ed_signature));
          OK(bt_subtensor_signing_transaction_signed_extrinsic_ed25519_in_place_encode(signing,
              &ed_signature, BT_MUT_ARRAY(output), &written));
          break;
        case 1u: {
          const BtSr25519SignInput ordinary_input = {BT_LIT("substrate"), ordinary_message};
          OK(bt_crypto_sr25519_sign(&keypair, &ordinary_input, &entropy, &sr_signature));
          OK(bt_subtensor_signing_transaction_signed_extrinsic_sr25519_in_place_encode(signing,
              &sr_signature, BT_MUT_ARRAY(output), &written));
          break;
        }
        case 2u:
          OK(bt_crypto_blake2_256_hash(ordinary_message, hash.bytes));
          OK(bt_crypto_ecdsa_sign(&private_key, &hash, &signature_ecdsa));
          OK(bt_subtensor_signing_transaction_signed_extrinsic_ecdsa_in_place_encode(signing,
              &signature_ecdsa, BT_MUT_ARRAY(output), &written));
          break;
      }
      CHECK(written == (scheme == 2u ? 31623u : 31622u));
      CHECK(bt_subtensor_signing_transaction_account(signing, &returned) == BT_STATUS_CONSUMED);
      free(signing_scratch);
      free(signing_workspace);
      continue;
    }
    CHECK(measured == BT_STATUS_INSUFFICIENT_WORKSPACE);
    CHECK(call_index != 0u || measurement.workspace == (sizeof(size_t) == 8u ? 3094u : 2874u));
    uint8_t *workspace = malloc(measurement.workspace);
    CHECK(workspace != NULL && measurement.final_extrinsic_max <= sizeof(output));
    {
      const BtShieldTransactionMeasurement before = measurement;
      CHECK(bt_shield_transaction_init(signing, &outer,
          (BtMutSlice){NULL, 0u}, &measurement, NULL) == BT_STATUS_INSUFFICIENT_WORKSPACE);
      CHECK(memcmp(&measurement, &before, sizeof(before)) == 0);
      CHECK(bt_shield_transaction_init(signing, &outer,
          (BtMutSlice){workspace, measurement.workspace}, &measurement, NULL) == BT_STATUS_INVALID_ARGUMENT);
      for (unsigned alias = 0u; alias < 2u; ++alias) {
        memset(workspace, 0x5a, measurement.workspace);
        CHECK(bt_shield_transaction_init(signing, &outer,
            (BtMutSlice){workspace, measurement.workspace},
            alias == 0u ? (BtShieldTransactionMeasurement *)(void *)workspace : &measurement,
            alias == 1u ? (BtShieldTransaction **)(void *)workspace : &transaction) == BT_STATUS_OVERLAPPING_RANGES);
        for (size_t i = 0u; i < measurement.workspace; ++i) CHECK(workspace[i] == 0x5au);
        CHECK(transaction == NULL && memcmp(&measurement, &before, sizeof(before)) == 0);
        size_t available_written = 0u;
        OK(bt_subtensor_signing_transaction_signing_message_encode(signing, BT_MUT_ARRAY(message), &available_written));
        CHECK(available_written == inner_message_len && memcmp(message, inner_message, inner_message_len) == 0);
      }
      {
        const size_t node_count = sizeof(shield_state_nodes) / sizeof(shield_state_nodes[0]);
        BtSlice nodes[sizeof(shield_state_nodes) / sizeof(shield_state_nodes[0])];
        memcpy(nodes, shield_state_nodes, sizeof(nodes));
        const size_t node_len = nodes[node_count - 1u].len;
        CHECK(node_len >= sizeof(BtShieldTransaction *));
        uint8_t *node = malloc(node_len);
        uint8_t *node_before = malloc(node_len);
        CHECK(node != NULL && node_before != NULL);
        memcpy(node, nodes[node_count - 1u].ptr, node_len);
        memcpy(node_before, node, node_len);
        nodes[node_count - 1u].ptr = node;
        BtShieldOuterTransactionInput node_outer = outer;
        node_outer.state_proof_nodes = (BtSliceSlice){nodes, node_count};
        memset(workspace, 0x5a, measurement.workspace);
        CHECK(bt_shield_transaction_init(signing, &node_outer,
            (BtMutSlice){workspace, measurement.workspace}, &measurement,
            (BtShieldTransaction **)(void *)node) == BT_STATUS_OVERLAPPING_RANGES);
        CHECK(memcmp(node, node_before, node_len) == 0);
        for (size_t i = 0u; i < measurement.workspace; ++i) CHECK(workspace[i] == 0x5au);
        CHECK(transaction == NULL && memcmp(&measurement, &before, sizeof(before)) == 0);
        free(node_before);
        free(node);
      }
    }
    {
      BtShieldOuterTransactionInput aliased_outer = outer;
      BtShieldTransactionMeasurement aliased_measurement;
      BtShieldTransaction *aliased_transaction = NULL;
      memset(&aliased_measurement, 0xa5, sizeof(aliased_measurement));
      memset(workspace, 0x5a, measurement.workspace);
      memcpy(workspace, outer.extension.ptr, outer.extension.len);
      aliased_outer.extension = (BtSlice){workspace, outer.extension.len};
      CHECK(bt_shield_transaction_init(signing, &aliased_outer,
          (BtMutSlice){workspace, measurement.workspace}, &aliased_measurement, &aliased_transaction) == BT_STATUS_OVERLAPPING_RANGES);
      CHECK(aliased_transaction == NULL && memcmp(workspace, outer.extension.ptr, outer.extension.len) == 0);
      for (size_t i = outer.extension.len; i < measurement.workspace; ++i) CHECK(workspace[i] == 0x5au);
    }
    OK(bt_shield_transaction_init(signing, &outer,
        (BtMutSlice){workspace, measurement.workspace}, &measurement, &transaction));
    OK(bt_shield_transaction_inner_account(transaction, &returned));
    CHECK(memcmp(returned.bytes, account.bytes, 32u) == 0);
    {
      uint8_t inner_before[sizeof(returned)];
      memcpy(inner_before, signing_workspace, sizeof(inner_before));
      CHECK(bt_shield_transaction_inner_account(transaction,
          (BtAccountId32 *)(void *)signing_workspace) == BT_STATUS_OVERLAPPING_RANGES);
      CHECK(memcmp(inner_before, signing_workspace, sizeof(inner_before)) == 0);
    }
    uint8_t *const outer_backings[] = {workspace, outer_extension_backing,
        retained_shield_outer_implicit, retained_header_encoded_header};
    for (size_t i = 0u; i < sizeof(outer_backings) / sizeof(outer_backings[0]); ++i) {
      uint8_t before[32];
      memcpy(before, outer_backings[i], sizeof(before));
      const BtStatus status = bt_shield_transaction_outer_account(
          transaction, (BtAccountId32 *)(void *)outer_backings[i]);
      if (status != BT_STATUS_OVERLAPPING_RANGES)
        fprintf(stderr, "Shield outer backing %zu: expected overlap 2, got %u\n", i, (unsigned)status);
      CHECK(status == BT_STATUS_OVERLAPPING_RANGES);
      CHECK(memcmp(before, outer_backings[i], sizeof(before)) == 0);
    }
    OK(bt_shield_transaction_outer_account(transaction, &returned));
    CHECK(memcmp(returned.bytes, account.bytes, 32u) == 0);
    BtMetadataCall call;
    OK(bt_shield_transaction_outer_call(transaction, &call));
    CHECK(call.pallet_name.len == 9u && memcmp(call.pallet_name.ptr, "MevShield", 9u) == 0);
    CHECK(call.call_name.len == 16u && memcmp(call.call_name.ptr, "submit_encrypted", 16u) == 0);
    BtSlice bytes;
    OK(bt_shield_transaction_outer_encoded_header(transaction, &bytes));
    CHECK(bytes.len == sizeof(header_encoded_header) && memcmp(bytes.ptr, header_encoded_header, bytes.len) == 0);
    OK(bt_shield_transaction_outer_block_hash(transaction, &hash));
    CHECK(memcmp(hash.bytes, header_block_hash, 32u) == 0);
    OK(bt_shield_transaction_outer_parent_hash(transaction, &hash));
    CHECK(memcmp(hash.bytes, header_parent_hash, 32u) == 0);
    OK(bt_shield_transaction_outer_state_root(transaction, &hash));
    CHECK(memcmp(hash.bytes, header_state_root, 32u) == 0);
    OK(bt_shield_transaction_outer_extrinsics_root(transaction, &hash));
    CHECK(memcmp(hash.bytes, header_extrinsics_root, 32u) == 0);
    uint64_t number = 0u;
    OK(bt_shield_transaction_outer_number(transaction, &number));
    CHECK(number == HEADER_BLOCK_NUMBER);
    OK(bt_shield_transaction_outer_period(transaction, &number));
    CHECK(number == 8u);
    OK(bt_shield_transaction_outer_death_exclusive(transaction, &number));
    CHECK(number == HEADER_BLOCK_NUMBER + 8u);
    OK(bt_shield_transaction_next_key(transaction, &bytes));
    CHECK(bytes.len == 1184u && memcmp(bytes.ptr, shield_encoded_next_key + 2, bytes.len) == 0);
    OK(bt_shield_transaction_next_key_expires_at(transaction, &number));
    CHECK(number == SHIELD_NEXT_KEY_EXPIRES_AT);
    size_t extension_count = 0u, extension_len = 0u, implicit_len = 0u;
    OK(bt_shield_transaction_outer_extension_count(transaction, &extension_count));
    CHECK(extension_count == 13u);
    BtValueCursor cursor;
    BtCursorNode node;
    BtTypePathCursor path;
    BtBool has_value = 0u;
    for (size_t i = 0u; i < extension_count; ++i) {
      BtMetadataProofTransactionExtension extension;
      OK(bt_shield_transaction_outer_extension(transaction, i, &extension));
      CHECK(extension.identifier.len != 0u);
      CHECK(memcmp(extension.extension.ptr, outer_extension_input.ptr + extension_len, extension.extension.len) == 0);
      CHECK(memcmp(extension.implicit.ptr, shield_outer_implicit + implicit_len, extension.implicit.len) == 0);
      extension_len += extension.extension.len;
      implicit_len += extension.implicit.len;
      OK(bt_shield_transaction_outer_extension_value_cursor_init(transaction, i, &cursor));
      OK(bt_value_cursor_next(&cursor, &node, &has_value));
      CHECK(has_value == 1u && node.type_id == extension.extension_type_id);
      OK(bt_shield_transaction_outer_implicit_value_cursor_init(transaction, i, &cursor));
      OK(bt_value_cursor_next(&cursor, &node, &has_value));
      CHECK(has_value == 1u && node.type_id == extension.implicit_type_id);
      if (i == 4u) {
        OK(bt_shield_transaction_outer_type_path_cursor_type_init(transaction, extension.extension_type_id, &path));
        OK(bt_type_path_cursor_next(&path, &bytes, &has_value));
        CHECK(has_value == 1u && bytes.len == 22u && memcmp(bytes.ptr, "node_subtensor_runtime", 22u) == 0);
      }
    }
    CHECK(extension_len == outer_extension_input.len && implicit_len == sizeof(shield_outer_implicit));
    OK(bt_shield_transaction_inner_signing_message_encode(transaction, BT_MUT_ARRAY(message), &message_len));
    CHECK(message_len == inner_message_len && memcmp(message, inner_message, message_len) == 0);
    {
      uint8_t workspace_before[64];
      size_t untouched = SIZE_MAX;
      memcpy(workspace_before, workspace, sizeof(workspace_before));
      CHECK(bt_shield_transaction_inner_signing_message_encode(transaction,
          (BtMutSlice){workspace, sizeof(workspace_before)}, &untouched) == BT_STATUS_OVERLAPPING_RANGES);
      CHECK(untouched == SIZE_MAX && memcmp(workspace_before, workspace, sizeof(workspace_before)) == 0);
    }
    BtSr25519SignInput signing_input = {BT_LIT("substrate"), BT_SLICE(message, message_len)};
    switch (scheme) {
      case 0u:
        OK(bt_crypto_ed25519_sign(&seed, signing_input.message, &ed_signature));
        OK(bt_shield_transaction_ed25519_encrypt(transaction, &ed_signature, &encrypt_seed,
            BT_SCRATCH_ARRAY(shield_scratch), &encrypted));
        break;
      case 1u:
        OK(bt_crypto_sr25519_sign(&keypair, &signing_input, &entropy, &sr_signature));
        OK(bt_shield_transaction_sr25519_encrypt(transaction, &sr_signature, &encrypt_seed,
            BT_SCRATCH_ARRAY(shield_scratch), &encrypted));
        break;
      case 2u:
        OK(bt_crypto_blake2_256_hash(signing_input.message, hash.bytes));
        OK(bt_crypto_ecdsa_sign(&private_key, &hash, &signature_ecdsa));
        OK(bt_shield_transaction_ecdsa_encrypt(transaction, &signature_ecdsa, &encrypt_seed,
            BT_SCRATCH_ARRAY(shield_scratch), &encrypted));
        break;
    }
    for (size_t i = 0u; i < sizeof(shield_scratch); ++i) CHECK(shield_scratch[i] == 0u);
    OK(bt_shield_encrypted_transaction_outer_call_value_cursor_init(encrypted, &cursor));
    OK(bt_value_cursor_next(&cursor, &node, &has_value));
    CHECK(has_value == 1u && node.variant_name.len == 9u && memcmp(node.variant_name.ptr, "MevShield", 9u) == 0);
    OK(bt_shield_encrypted_transaction_outer_call_type_path_cursor_type_init(encrypted, node.type_id, &path));
    OK(bt_type_path_cursor_next(&path, &bytes, &has_value));
    CHECK(has_value == 1u && bytes.len == 22u && memcmp(bytes.ptr, "node_subtensor_runtime", 22u) == 0);
    BtValueCursor copied = cursor;
    {
      BT_ALIGN(8) BtValueCursor batch = cursor, skipped_cursor = cursor, single = cursor;
      BtCursorNode nodes[1], expected_node;
      BtBool done = 0xa5u, skipped = 0xa5u;
      size_t count = 0xa5u;
      memset(nodes, 0xa5, sizeof(nodes));
      CHECK(bt_value_cursor_next_many(&batch, (BtCursorNodeMutSlice){NULL, 0u}, &count, &done) == BT_STATUS_INVALID_ARGUMENT);
      CHECK(count == 0xa5u && done == 0xa5u && memcmp(&batch, &cursor, sizeof(cursor)) == 0);
      CHECK(bt_value_cursor_next(&batch, (BtCursorNode *)(void *)&batch, &has_value) == BT_STATUS_OVERLAPPING_RANGES);
      CHECK(memcmp(&batch, &cursor, sizeof(cursor)) == 0);
      CHECK(bt_value_cursor_next(&batch, (BtCursorNode *)(void *)workspace, &has_value) == BT_STATUS_OVERLAPPING_RANGES);
      CHECK(memcmp(&batch, &cursor, sizeof(cursor)) == 0);
      OK(bt_value_cursor_next_many(&batch, (BtCursorNodeMutSlice){nodes, 1u}, &count, &done));
      CHECK(count == 1u && done == 0u);
      OK(bt_value_cursor_next(&single, &expected_node, &has_value));
      CHECK(has_value == 1u && memcmp(nodes, &expected_node, sizeof(expected_node)) == 0);
      OK(bt_value_cursor_skip(&skipped_cursor, &skipped));
      CHECK(skipped == 1u);
    }
    OK(bt_shield_encrypted_transaction_outer_signing_message_encode(encrypted, BT_MUT_ARRAY(message), &message_len));
    CHECK(message_len == 32u);
    {
      uint8_t workspace_before[64];
      size_t untouched = SIZE_MAX;
      memcpy(workspace_before, workspace, sizeof(workspace_before));
      CHECK(bt_shield_encrypted_transaction_outer_signing_message_encode(encrypted,
          (BtMutSlice){workspace, sizeof(workspace_before)}, &untouched) == BT_STATUS_OVERLAPPING_RANGES);
      CHECK(bt_shield_encrypted_transaction_ed25519_in_place_encode(encrypted, &ed_signature,
          (BtMutSlice){workspace, sizeof(workspace_before)}, &untouched) == BT_STATUS_OVERLAPPING_RANGES);
      CHECK(untouched == SIZE_MAX && memcmp(workspace_before, workspace, sizeof(workspace_before)) == 0);
    }
    signing_input.message.len = message_len;
    switch (scheme) {
      case 0u:
        OK(bt_crypto_ed25519_sign(&seed, signing_input.message, &ed_signature));
        OK(bt_shield_encrypted_transaction_ed25519_in_place_encode(encrypted, &ed_signature, BT_MUT_ARRAY(output), &written));
        break;
      case 1u:
        OK(bt_crypto_sr25519_sign(&keypair, &signing_input, &entropy, &sr_signature));
        OK(bt_shield_encrypted_transaction_sr25519_in_place_encode(encrypted, &sr_signature, BT_MUT_ARRAY(output), &written));
        break;
      case 2u:
        OK(bt_crypto_blake2_256_hash(signing_input.message, hash.bytes));
        OK(bt_crypto_ecdsa_sign(&private_key, &hash, &signature_ecdsa));
        OK(bt_shield_encrypted_transaction_ecdsa_in_place_encode(encrypted, &signature_ecdsa, BT_MUT_ARRAY(output), &written));
        break;
    }
    CHECK(written > 1200u && written <= measurement.final_extrinsic_max);
    if (call_index == 1u) CHECK(written == (scheme == 2u ? 32895u : 32893u));
    CHECK(bt_shield_transaction_inner_account(transaction, &returned) == BT_STATUS_CONSUMED);
    CHECK(bt_value_cursor_next(&copied, &node, &has_value) == BT_STATUS_CONSUMED);
    {
      BtCursorNode staged;
      BtBool done = 0xa5u, skipped = 0xa5u;
      size_t count = 0xa5u;
      BtValueCursor unchanged = copied;
      memset(&staged, 0xa5, sizeof(staged));
      CHECK(bt_value_cursor_next_many(&copied, (BtCursorNodeMutSlice){&staged, 1u}, &count, &done) == BT_STATUS_CONSUMED);
      CHECK(bt_value_cursor_skip(&copied, &skipped) == BT_STATUS_CONSUMED);
      CHECK(count == 0xa5u && done == 0xa5u && skipped == 0xa5u && memcmp(&copied, &unchanged, sizeof(copied)) == 0);
      const uint8_t *staged_bytes = (const uint8_t *)&staged;
      for (size_t j = 0u; j < sizeof(staged); ++j) CHECK(staged_bytes[j] == 0xa5u);
    }
    BtExtrinsicCursor extrinsic;
    BtExtrinsicPart part;
    OK(bt_runtime_extrinsic_cursor_init(metadata, BT_SLICE(output, written), &extrinsic));
    size_t parts = 0u;
    BtSlice final_call = {NULL, 0u};
    for (;;) {
      OK(bt_runtime_extrinsic_cursor_next(&extrinsic, &part, &has_value));
      if (!has_value) break;
      ++parts;
      if (part.kind == BT_EXTRINSIC_PART_CALL) {
        CHECK(part.encoded.len > 1100u && part.encoded.ptr[0] == shield_outer_call[0] && part.encoded.ptr[1] == shield_outer_call[1]);
        final_call = part.encoded;
      }
    }
    CHECK(parts == 16u);
    size_t expected_written = 0u;
    OK(bt_runtime_transaction_signing_message_encode(metadata, final_call,
        outer_extension_input, BT_SLICE(retained_shield_outer_implicit, sizeof(shield_outer_implicit)), BT_MUT_ARRAY(digest), &expected_written));
    CHECK(expected_written == message_len && memcmp(digest, message, message_len) == 0);
    const BtRuntimeTransaction outer_tx = {
        final_call, outer_extension_input,
        BT_SLICE(retained_shield_outer_implicit, sizeof(shield_outer_implicit))};
    switch (scheme) {
      case 0u:
        OK(bt_runtime_signed_extrinsic_ed25519_encode(metadata, &outer_tx, &account, &ed_signature,
            (BtMutSlice){workspace, measurement.workspace}, &expected_written));
        break;
      case 1u:
        OK(bt_runtime_signed_extrinsic_sr25519_encode(metadata, &outer_tx, &account, &sr_signature,
            (BtMutSlice){workspace, measurement.workspace}, &expected_written));
        break;
      case 2u:
        OK(bt_runtime_signed_extrinsic_ecdsa_encode(metadata, &outer_tx, &account, &signature_ecdsa,
            (BtMutSlice){workspace, measurement.workspace}, &expected_written));
        break;
    }
    CHECK(expected_written == written && memcmp(output, workspace, written) == 0);
    free(workspace);
    free(signing_scratch);
    free(signing_workspace);
  }
  }
  {
    BtSubtensorMasterSeed master;
    memset(master.bytes, 0x31, sizeof(master.bytes));
    size_t kg_len = bt_crypto_mldsa65_keygen_scratch_len();
    size_t sign_len = bt_crypto_mldsa65_sign_scratch_len();
    size_t ver_len = bt_crypto_mldsa65_verify_scratch_len();
    uint8_t *kg_sc = malloc(kg_len);
    uint8_t *sign_sc = malloc(sign_len);
    uint8_t *ver_sc = malloc(ver_len);
    BtMlDsa65PublicKey *mldsa_pk = malloc(sizeof(*mldsa_pk));
    BtMlDsa65SecretKey *mldsa_sk = malloc(sizeof(*mldsa_sk));
    BtSubtensorMlDsa65SignerAddress *inner_addr = malloc(sizeof(*inner_addr));
    BtSubtensorMlDsa65SignerAddress *outer_addr = malloc(sizeof(*outer_addr));
    CHECK(kg_sc != NULL && sign_sc != NULL && ver_sc != NULL &&
          mldsa_pk != NULL && mldsa_sk != NULL && inner_addr != NULL && outer_addr != NULL);
    BtSubtensorPqDescriptor pq_desc;
    BtAccountId32 pq_acct;
    uint64_t pq_idx = UINT64_MAX;
    OK(bt_subtensor_mldsa65_derive_fixed_account(&master, (BtScratch){kg_sc, kg_len},
        mldsa_pk, mldsa_sk, &pq_desc, &pq_acct, &pq_idx));
    BtMetadataProofTransaction *ptx = NULL;
    BtSubtensorSigningTransaction *stx = NULL;
    BtSubtensorSigningTransactionMeasurement smeas;
    OK(bt_metadata_proof_transaction_init(BT_SLICE(proof, proof_len), INPUT(metadata_call),
        INPUT(header_extension), INPUT(header_implicit), BT_MUT_ARRAY(proof_workspace), &required, &ptx));
    const BtSubtensorSigningTransactionInput stx_in = {
        pq_acct, INPUT(header_encoded_header), header_nodes,
        (BtSubtensorCallPreimageInputSlice){NULL, 0u}};
    CHECK(bt_subtensor_signing_transaction_init(ptx, &stx_in,
        (BtScratch){NULL, 0u}, (BtMutSlice){NULL, 0u}, &smeas, NULL) == BT_STATUS_INSUFFICIENT_WORKSPACE);
    uint8_t *sws = malloc(smeas.workspace);
    uint8_t *ssc = malloc(smeas.scratch);
    CHECK(sws != NULL && ssc != NULL);
    OK(bt_subtensor_signing_transaction_init(ptx, &stx_in,
        (BtScratch){ssc, smeas.scratch}, (BtMutSlice){sws, smeas.workspace}, &smeas, &stx));
    BtShieldOuterTransactionInput pq_outer = {
        BT_SLICE(retained_shield_outer_extension, sizeof(shield_outer_extension)),
        BT_SLICE(retained_shield_outer_implicit, sizeof(shield_outer_implicit)),
        BT_SLICE(retained_header_encoded_header, sizeof(header_encoded_header)),
        {shield_state_nodes, sizeof(shield_state_nodes) / sizeof(shield_state_nodes[0])}, pq_acct};
    BtShieldTransaction *pq_tx = NULL;
    BtShieldEncryptedTransaction *pq_enc = NULL;
    BtShieldTransactionMeasurement pq_meas;
    CHECK(bt_shield_transaction_init_for(stx, &pq_outer,
        BT_SHIELD_AUTHORIZATION_MLDSA65_FIXED, BT_SHIELD_AUTHORIZATION_MLDSA65_FIXED,
        (BtMutSlice){NULL, 0u}, &pq_meas, NULL) == BT_STATUS_INSUFFICIENT_WORKSPACE);
    uint8_t *pq_ws = malloc(pq_meas.workspace);
    uint8_t *pq_out = malloc(pq_meas.final_extrinsic_max);
    CHECK(pq_ws != NULL && pq_out != NULL);
    OK(bt_shield_transaction_init_for(stx, &pq_outer,
        BT_SHIELD_AUTHORIZATION_MLDSA65_FIXED, BT_SHIELD_AUTHORIZATION_MLDSA65_FIXED,
        (BtMutSlice){pq_ws, pq_meas.workspace}, &pq_meas, &pq_tx));
    BtSubtensorMlDsa65SigningInput sign_in;
    memset(&sign_in, 0, sizeof(sign_in));
    memcpy(sign_in.next_commitment.bytes, pq_desc.bytes + 2u, 64u);
    memset(sign_in.randomness.bytes, 0x11, sizeof(sign_in.randomness.bytes));
    OK(bt_shield_transaction_inner_mldsa65_sign(pq_tx, 5u, mldsa_sk, mldsa_pk,
        &sign_in, (BtScratch){sign_sc, sign_len}, inner_addr));
    BtSubtensorSigningPqAuthority stateless_auth;
    memset(&stateless_auth, 0, sizeof(stateless_auth));
    stateless_auth.kind = BT_SUBTENSOR_SIGNING_AUTHORITY_STATELESS_FIXED;
    OK(bt_shield_transaction_mldsa65_encrypt(pq_tx, inner_addr, &stateless_auth, &encrypt_seed,
        (BtScratch){ver_sc, ver_len}, &pq_enc));
    OK(bt_shield_encrypted_transaction_outer_mldsa65_sign(pq_enc, 5u, mldsa_sk, mldsa_pk,
        &sign_in, (BtScratch){sign_sc, sign_len}, outer_addr));
    OK(bt_shield_encrypted_transaction_mldsa65_in_place_encode(pq_enc, outer_addr, &stateless_auth,
        (BtScratch){ver_sc, ver_len}, (BtMutSlice){pq_out, pq_meas.final_extrinsic_max}, &written));
    CHECK(written > 11000u && written <= pq_meas.final_extrinsic_max);
    CHECK(bt_shield_transaction_outer_account(pq_tx, &returned) == BT_STATUS_CONSUMED);
    free(pq_out);
    free(pq_ws);
    free(ssc);
    free(sws);
    free(outer_addr);
    free(inner_addr);
    free(mldsa_sk);
    free(mldsa_pk);
    free(ver_sc);
    free(sign_sc);
    free(kg_sc);
  }
  free(scratch);
  return 0;
}
