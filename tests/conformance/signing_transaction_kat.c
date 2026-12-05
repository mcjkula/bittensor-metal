#include "c_api_kat.h"
#include "c_fixtures.h"
#include <stdlib.h>

int signing_transaction_kat(const BittensorMetalMetadata *metadata) {
  uint8_t proof[16384], envelope[16384], digest[32], message[256], expected[4096], output[4096];
  BITTENSOR_METAL_ALIGN(8) uint8_t proof_workspace[65536];
  uint8_t retained_preimage_root[sizeof(preimage_root) + 32u];
  memset(retained_preimage_root, 0xa5, sizeof(retained_preimage_root));
  memcpy(retained_preimage_root, preimage_root, sizeof(preimage_root));
  uint8_t retained_header_extension[sizeof(header_extension) + 32u];
  memset(retained_header_extension, 0xa5, sizeof(retained_header_extension));
  memcpy(retained_header_extension, header_extension, sizeof(header_extension));
  uint8_t retained_header_implicit[sizeof(header_implicit) + 32u];
  memset(retained_header_implicit, 0xa5, sizeof(retained_header_implicit));
  memcpy(retained_header_implicit, header_implicit, sizeof(header_implicit));
  uint8_t retained_header_encoded_header[sizeof(header_encoded_header) + 32u];
  memset(retained_header_encoded_header, 0xa5, sizeof(retained_header_encoded_header));
  memcpy(retained_header_encoded_header, header_encoded_header, sizeof(header_encoded_header));
  uint8_t retained_preimage_call[sizeof(preimage_call) + 32u];
  memset(retained_preimage_call, 0xa5, sizeof(retained_preimage_call));
  memcpy(retained_preimage_call, preimage_call, sizeof(preimage_call));
  size_t scratch_size = 0u, required = 0u, proof_len = 0u, envelope_len = 0u, message_len = 0u, written = 0u, expected_len = 0u;
  uint32_t call_type = 0u;
  const BittensorMetalMetadataCall call = {BITTENSOR_METAL_LIT("System"), BITTENSOR_METAL_LIT("remark")};
  const BittensorMetalSliceSlice header_nodes = {header_state_nodes, sizeof(header_state_nodes) / sizeof(header_state_nodes[0])};
  BittensorMetalMetadataProofTransaction *transaction = NULL;
  BittensorMetalSubtensorSigningTransaction *signing = NULL;
  BittensorMetalSubtensorSigningTransactionMeasurement measurement;
  BittensorMetalAccountId32 account, returned;
  BittensorMetalSubtensorSigningTransactionMortalityView mortality;
  BittensorMetalSubtensorCallPreimageCursor preimages;
  BittensorMetalSubtensorCallPreimageRelation relation;
  BittensorMetalSubtensorCallPreimageView view;
  BittensorMetalSubtensorCallPreimageValueCursor cursor;
  BittensorMetalCursorNode node;
  BittensorMetalSubtensorCallPreimageTypePathCursor path;
  BittensorMetalSlice segment;
  BittensorMetalBool has_value = 0u;
  BittensorMetalEd25519Seed seed;
  BittensorMetalEd25519PublicKey ed_public;
  BittensorMetalEd25519Signature ed_signature;
  BittensorMetalSr25519MiniSecret mini_secret;
  BittensorMetalSr25519Keypair keypair;
  BittensorMetalSr25519PublicKey sr_public;
  BittensorMetalSr25519Signature sr_signature;
  BittensorMetalSr25519SigningEntropy entropy;
  BittensorMetalEcdsaPrivateKey private_key;
  BittensorMetalEcdsaSignature signature_ecdsa;
  BittensorMetalH256 hash;
  memcpy(seed.bytes, ed25519_seed, 32u);
  memcpy(mini_secret.bytes, sr25519_seed, 32u);
  memcpy(entropy.bytes, sr25519_entropy, 32u);
  memcpy(private_key.bytes, ecdsa_private_key, 32u);
  OK(bittensor_metal_crypto_ed25519_public_key_derive(&seed, &ed_public));
  OK(bittensor_metal_crypto_sr25519_keypair_from_mini_secret(&mini_secret, &keypair));
  OK(bittensor_metal_crypto_sr25519_public_key(&keypair, &sr_public));
  size_t spec452_required = 0u;
  const BittensorMetalMetadata *spec452 = NULL;
  CHECK(bittensor_metal_metadata_init(INPUT(bit_metadata_v16),
      (BittensorMetalMutSlice){NULL, 0u}, &spec452_required, &spec452) ==
      BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE);
  uint8_t *spec452_workspace = malloc(spec452_required);
  CHECK(spec452_workspace != NULL);
  OK(bittensor_metal_metadata_init(INPUT(bit_metadata_v16),
      (BittensorMetalMutSlice){spec452_workspace, spec452_required}, &spec452_required, &spec452));
  metadata = spec452;
  OK(bittensor_metal_metadata_proof_encode_scratch_size(metadata, &scratch_size));
  uint8_t *scratch = malloc(scratch_size);
  CHECK(scratch != NULL);
  const BittensorMetalMetadataProofInput proof_input = {
      BITTENSOR_METAL_SLICE(retained_preimage_root, sizeof(preimage_root)),
      BITTENSOR_METAL_SLICE(retained_header_extension, sizeof(header_extension)),
      BITTENSOR_METAL_SLICE(retained_header_implicit, sizeof(header_implicit)),
      9u, BITTENSOR_METAL_LIT("TAO")};
  OK(bittensor_metal_metadata_proof_encode(metadata, &proof_input,
      (BittensorMetalScratch){scratch, scratch_size}, &required, BITTENSOR_METAL_BUF(proof), &proof_len, digest));
  OK(bittensor_metal_metadata_call_type_id(metadata, &call, &call_type));
  const BittensorMetalMetadataProofTypeInput preimage_proof_input = {
      call_type, BITTENSOR_METAL_SLICE(retained_preimage_call, sizeof(preimage_call)),
      9u, BITTENSOR_METAL_LIT("TAO")};
  OK(bittensor_metal_metadata_proof_value_encode(metadata, &preimage_proof_input,
      (BittensorMetalScratch){scratch, scratch_size}, &required, BITTENSOR_METAL_BUF(envelope), &envelope_len, digest));
  const BittensorMetalSubtensorCallPreimageInput preimage = {BITTENSOR_METAL_SLICE(envelope, envelope_len), BITTENSOR_METAL_SLICE(retained_preimage_call, sizeof(preimage_call))};
  const BittensorMetalSubtensorCallPreimageInputSlice inputs = {&preimage, 1u};
  CHECK(bittensor_metal_subtensor_signing_transaction_workspace_align() == _Alignof(uint64_t));
  {
    memset(&account, 0, sizeof(account));
    const BittensorMetalSubtensorCallPreimageInput duplicates[2] = {preimage, preimage};
    const BittensorMetalSubtensorCallPreimageInputSlice duplicate_inputs = {duplicates, 2u};
    const BittensorMetalSubtensorSigningTransactionInput duplicate_signing_input = {
        account, BITTENSOR_METAL_SLICE(retained_header_encoded_header, sizeof(header_encoded_header)),
        header_nodes, duplicate_inputs};
    const BittensorMetalSubtensorSigningTransactionInput valid_signing_input = {
        account, BITTENSOR_METAL_SLICE(retained_header_encoded_header, sizeof(header_encoded_header)),
        header_nodes, inputs};
    BITTENSOR_METAL_ALIGN(8) uint8_t old_handle_storage[8];
    memset(old_handle_storage, 0x7d, sizeof(old_handle_storage));
    BittensorMetalSubtensorSigningTransaction *const old_handle = (BittensorMetalSubtensorSigningTransaction *)(void *)old_handle_storage;
    OK(bittensor_metal_metadata_proof_transaction_init(BITTENSOR_METAL_SLICE(proof, proof_len), BITTENSOR_METAL_SLICE(retained_preimage_root, sizeof(preimage_root)),
        BITTENSOR_METAL_SLICE(retained_header_extension, sizeof(header_extension)), BITTENSOR_METAL_SLICE(retained_header_implicit, sizeof(header_implicit)), BITTENSOR_METAL_BUF(proof_workspace), &required, &transaction));
    const size_t transaction_size = required;
    uint8_t *transaction_before = malloc(transaction_size);
    CHECK(transaction_before != NULL);
    memcpy(transaction_before, proof_workspace, transaction_size);
    CHECK(bittensor_metal_subtensor_signing_transaction_init(transaction, &duplicate_signing_input,
        (BittensorMetalScratch){NULL, 0u}, (BittensorMetalMutSlice){NULL, 0u}, &measurement, NULL) == BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE);
    const BittensorMetalSubtensorSigningTransactionMeasurement measured = measurement;
    uint8_t *workspace = malloc(measured.workspace);
    uint8_t *signing_scratch = malloc(measured.scratch);
    CHECK(workspace != NULL && signing_scratch != NULL);
    const BittensorMetalSubtensorSigningTransactionMeasurement unchanged = {0xa5u, 0x5au, 0x3cu, 0xc3u, 0x7du};
    measurement = unchanged;
    signing = old_handle;
    CHECK(bittensor_metal_subtensor_signing_transaction_init(transaction, &duplicate_signing_input,
        (BittensorMetalScratch){signing_scratch, measured.scratch}, (BittensorMetalMutSlice){workspace, measured.workspace}, &measurement, &signing) == BITTENSOR_METAL_STATUS_SUBTENSOR_CALL_PREIMAGE_DUPLICATE);
    CHECK(signing == old_handle && memcmp(&measurement, &unchanged, sizeof(measurement)) == 0);
    CHECK(memcmp(transaction_before, proof_workspace, transaction_size) == 0);
    for (size_t i = 0u; i < sizeof(old_handle_storage); ++i) CHECK(old_handle_storage[i] == 0x7du);
    OK(bittensor_metal_subtensor_signing_transaction_init(transaction, &valid_signing_input,
        (BittensorMetalScratch){signing_scratch, measured.scratch}, (BittensorMetalMutSlice){workspace, measured.workspace}, &measurement, &signing));
    OK(bittensor_metal_subtensor_signing_transaction_signing_message_encode(signing, BITTENSOR_METAL_BUF(message), &message_len));
    CHECK(message_len != 0u);
    free(transaction_before);
    free(signing_scratch);
    free(workspace);
  }
  for (uint8_t scheme = 0u; scheme < 3u; ++scheme) {
    if (scheme == 0u) memcpy(account.bytes, ed_public.bytes, 32u);
    else if (scheme == 1u) memcpy(account.bytes, sr_public.bytes, 32u);
    else OK(bittensor_metal_crypto_blake2_256_hash(INPUT(ecdsa_compressed_public_key), account.bytes));
    OK(bittensor_metal_metadata_proof_transaction_init(BITTENSOR_METAL_SLICE(proof, proof_len), BITTENSOR_METAL_SLICE(retained_preimage_root, sizeof(preimage_root)),
        BITTENSOR_METAL_SLICE(retained_header_extension, sizeof(header_extension)), BITTENSOR_METAL_SLICE(retained_header_implicit, sizeof(header_implicit)), BITTENSOR_METAL_BUF(proof_workspace), &required, &transaction));
    const BittensorMetalSubtensorSigningTransactionInput signing_input = {
        account, BITTENSOR_METAL_SLICE(retained_header_encoded_header, sizeof(header_encoded_header)),
        header_nodes, inputs};
    CHECK(bittensor_metal_subtensor_signing_transaction_init(transaction, &signing_input,
        (BittensorMetalScratch){NULL, 0u}, (BittensorMetalMutSlice){NULL, 0u}, &measurement, NULL) == BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE);
    uint8_t *workspace = malloc(measurement.workspace);
    uint8_t *signing_scratch = malloc(measurement.scratch);
    CHECK(workspace != NULL && signing_scratch != NULL);
    OK(bittensor_metal_subtensor_signing_transaction_init(transaction, &signing_input,
        (BittensorMetalScratch){signing_scratch, measurement.scratch}, (BittensorMetalMutSlice){workspace, measurement.workspace}, &measurement, &signing));
    uint8_t *const backings[] = {proof_workspace, proof, retained_preimage_root,
        retained_header_extension, retained_header_implicit, workspace,
        retained_header_encoded_header, envelope, retained_preimage_call};
    for (size_t i = 0u; i < sizeof(backings) / sizeof(backings[0]); ++i) {
      uint8_t before[32];
      memcpy(before, backings[i], sizeof(before));
      const BittensorMetalStatus status = bittensor_metal_subtensor_signing_transaction_account(
          signing, (BittensorMetalAccountId32 *)(void *)backings[i]);
      if (status != BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES)
        fprintf(stderr, "signing retained backing %zu: expected overlap 2, got %u\n", i, (unsigned)status);
      CHECK(status == BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES);
      CHECK(memcmp(before, backings[i], sizeof(before)) == 0);
    }
    OK(bittensor_metal_subtensor_signing_transaction_account(signing, &returned));
    CHECK(memcmp(returned.bytes, account.bytes, 32u) == 0);
    OK(bittensor_metal_subtensor_signing_transaction_mortality_view(signing, &mortality));
    CHECK(mortality.kind == BITTENSOR_METAL_SUBTENSOR_SIGNING_TRANSACTION_MORTALITY_MORTAL);
    CHECK(mortality.mortal.number == HEADER_BLOCK_NUMBER && mortality.mortal.period == 128u && mortality.mortal.death_exclusive == HEADER_BLOCK_NUMBER + 128u);
    CHECK(mortality.mortal.encoded_header.len == sizeof(header_encoded_header) && memcmp(mortality.mortal.encoded_header.ptr, header_encoded_header, sizeof(header_encoded_header)) == 0);
    CHECK(mortality.mortal.encoded_digest.len == sizeof(header_encoded_digest) && memcmp(mortality.mortal.encoded_digest.ptr, header_encoded_digest, sizeof(header_encoded_digest)) == 0);
    CHECK(memcmp(mortality.mortal.block_hash.bytes, header_block_hash, 32u) == 0);
    CHECK(memcmp(mortality.mortal.parent_hash.bytes, header_parent_hash, 32u) == 0);
    CHECK(memcmp(mortality.mortal.state_root.bytes, header_state_root, 32u) == 0);
    CHECK(memcmp(mortality.mortal.extrinsics_root.bytes, header_extrinsics_root, 32u) == 0);
    {
      BittensorMetalSubtensorCallPreimageCursor copied_preimages;
      BittensorMetalSubtensorCallPreimageRelation copied_relation;
      memset(&preimages, 0xa5, sizeof(preimages));
      memset(&copied_preimages, 0x5a, sizeof(copied_preimages));
      OK(bittensor_metal_subtensor_signing_transaction_call_preimage_cursor_init(signing, &preimages));
      OK(bittensor_metal_subtensor_signing_transaction_call_preimage_cursor_init(signing, &copied_preimages));
      CHECK(memcmp(&preimages, &copied_preimages, sizeof(preimages)) == 0);
#if UINTPTR_MAX == UINT32_MAX
        for (size_t j = 12u; j < sizeof(preimages); ++j) CHECK(preimages.storage[j] == 0u);
#endif
      copied_preimages = preimages;
      memset(&relation, 0xa5, sizeof(relation));
      memset(&copied_relation, 0x5a, sizeof(copied_relation));
      OK(bittensor_metal_subtensor_call_preimage_cursor_next(&preimages, &relation, &has_value));
      CHECK(has_value == 1u);
      OK(bittensor_metal_subtensor_call_preimage_cursor_next(&copied_preimages, &copied_relation, &has_value));
      CHECK(has_value == 1u && memcmp(&preimages, &copied_preimages, sizeof(preimages)) == 0);
      CHECK(memcmp(&relation, &copied_relation, sizeof(relation)) == 0);
#if UINTPTR_MAX == UINT32_MAX
        for (size_t j = 12u; j < sizeof(relation); ++j) CHECK(relation.storage[j] == 0u);
#endif
      relation = copied_relation;
    }
    OK(bittensor_metal_subtensor_call_preimage_relation_view(&relation, &view));
    CHECK(view.has_preimage == 1u && memcmp(view.call_hash.bytes, preimage_hash, 32u) == 0);
    CHECK(view.containing_call.len == sizeof(preimage_root) && memcmp(view.containing_call.ptr, preimage_root, sizeof(preimage_root)) == 0);
    OK(bittensor_metal_subtensor_call_preimage_relation_containing_call_value_cursor_init(&relation, &cursor));
    OK(bittensor_metal_subtensor_call_preimage_value_cursor_next(&cursor, &node, &has_value));
    CHECK(has_value == 1u && node.encoded.ptr[0] == preimage_root[0]);
    OK(bittensor_metal_subtensor_call_preimage_relation_containing_call_type_path_cursor_type_init(&relation, node.type_id, &path));
    if (scheme == 0u) {
      BittensorMetalSubtensorCallPreimageTypePathCursor forged = {0};
      BittensorMetalSlice unchanged_segment = BITTENSOR_METAL_LIT("unchanged");
      const BittensorMetalSlice before_segment = unchanged_segment;
      BittensorMetalBool present = 0xa5u;
      memcpy(forged.storage + sizeof(uintptr_t), path.storage + sizeof(uintptr_t), sizeof(uint32_t));
      const BittensorMetalSubtensorCallPreimageTypePathCursor before = forged;
      CHECK(bittensor_metal_subtensor_call_preimage_type_path_cursor_next(&forged, &unchanged_segment, &present) == BITTENSOR_METAL_STATUS_INVALID_ARGUMENT);
      CHECK(present == 0xa5u && unchanged_segment.len == before_segment.len && unchanged_segment.ptr == before_segment.ptr);
      CHECK(memcmp(&forged, &before, sizeof(forged)) == 0);
    }
    OK(bittensor_metal_subtensor_call_preimage_type_path_cursor_next(&path, &segment, &has_value));
    CHECK(has_value == 1u && segment.len == 22u && memcmp(segment.ptr, "node_subtensor_runtime", 22u) == 0);
    OK(bittensor_metal_subtensor_call_preimage_relation_preimage_call_value_cursor_init(&relation, &cursor));
    OK(bittensor_metal_subtensor_call_preimage_value_cursor_next(&cursor, &node, &has_value));
    CHECK(has_value == 1u && node.encoded.ptr[0] == preimage_call[0]);
    OK(bittensor_metal_subtensor_call_preimage_relation_preimage_call_type_path_cursor_type_init(&relation, node.type_id, &path));
    OK(bittensor_metal_subtensor_call_preimage_type_path_cursor_next(&path, &segment, &has_value));
    CHECK(has_value == 1u && segment.len == 22u && memcmp(segment.ptr, "node_subtensor_runtime", 22u) == 0);
    OK(bittensor_metal_subtensor_call_preimage_cursor_next(&preimages, &relation, &has_value));
    CHECK(has_value == 0u);
    BittensorMetalSubtensorCallPreimageValueCursor copied = cursor;
    {
      BittensorMetalSubtensorCallPreimageValueCursor batch = cursor, skipped_cursor = cursor, single = cursor;
      BittensorMetalCursorNode nodes[1], expected_node;
      BittensorMetalBool done = 0xa5u, skipped = 0xa5u;
      size_t count = 0xa5u;
      memset(nodes, 0xa5, sizeof(nodes));
      CHECK(bittensor_metal_metadata_value_cursor_next((BittensorMetalValueCursor *)(void *)&batch, &expected_node, &has_value) == BITTENSOR_METAL_STATUS_INVALID_ARGUMENT);
      CHECK(bittensor_metal_subtensor_call_preimage_value_cursor_next_many(&batch, (BittensorMetalCursorNodeMutSlice){NULL, 0u}, &count, &done) == BITTENSOR_METAL_STATUS_INVALID_ARGUMENT);
      CHECK(count == 0xa5u && done == 0xa5u && memcmp(&batch, &cursor, sizeof(cursor)) == 0);
      CHECK(bittensor_metal_subtensor_call_preimage_value_cursor_next(&batch, (BittensorMetalCursorNode *)(void *)&batch, &has_value) == BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES);
      CHECK(memcmp(&batch, &cursor, sizeof(cursor)) == 0);
      CHECK(bittensor_metal_subtensor_call_preimage_value_cursor_next(&batch, (BittensorMetalCursorNode *)(void *)workspace, &has_value) == BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES);
      CHECK(memcmp(&batch, &cursor, sizeof(cursor)) == 0);
      OK(bittensor_metal_subtensor_call_preimage_value_cursor_next_many(&batch, (BittensorMetalCursorNodeMutSlice){nodes, 1u}, &count, &done));
      CHECK(count == 1u && done == 0u);
      OK(bittensor_metal_subtensor_call_preimage_value_cursor_next(&single, &expected_node, &has_value));
      CHECK(has_value == 1u && memcmp(nodes, &expected_node, sizeof(expected_node)) == 0);
      OK(bittensor_metal_subtensor_call_preimage_value_cursor_skip(&skipped_cursor, &skipped));
      CHECK(skipped == 1u);
    }
    OK(bittensor_metal_subtensor_signing_transaction_signing_message_encode(signing, BITTENSOR_METAL_BUF(message), &message_len));
    OK(bittensor_metal_runtime_transaction_signing_message_encode(metadata, BITTENSOR_METAL_SLICE(retained_preimage_root, sizeof(preimage_root)), BITTENSOR_METAL_SLICE(retained_header_extension, sizeof(header_extension)), BITTENSOR_METAL_SLICE(retained_header_implicit, sizeof(header_implicit)), BITTENSOR_METAL_BUF(expected), &expected_len));
    CHECK(message_len == expected_len && memcmp(message, expected, message_len) == 0);
    const BittensorMetalRuntimeTransaction runtime_tx = {
        BITTENSOR_METAL_SLICE(retained_preimage_root, sizeof(preimage_root)),
        BITTENSOR_METAL_SLICE(retained_header_extension, sizeof(header_extension)),
        BITTENSOR_METAL_SLICE(retained_header_implicit, sizeof(header_implicit))};
    const BittensorMetalSr25519SignInput input = {BITTENSOR_METAL_LIT("substrate"), BITTENSOR_METAL_SLICE(message, message_len)};
    switch (scheme) {
      case 0u:
        OK(bittensor_metal_crypto_ed25519_sign(&seed, BITTENSOR_METAL_SLICE(message, message_len), &ed_signature));
        uint8_t *workspace_before = malloc(measurement.workspace);
        CHECK(workspace_before != NULL);
        memcpy(workspace_before, workspace, measurement.workspace);
        for (size_t offset = 0u; offset < measurement.workspace; ++offset) {
          written = SIZE_MAX;
          const BittensorMetalStatus alias_status = bittensor_metal_subtensor_signing_transaction_signed_extrinsic_ed25519_in_place_encode(
              signing, &ed_signature, (BittensorMetalMutSlice){workspace + offset, 1u}, &written);
          if (alias_status != BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES) {
            fprintf(stderr, "retained workspace byte %zu: expected overlap 2, got %u\n", offset, (unsigned)alias_status);
            free(workspace_before);
            return __LINE__;
          }
          CHECK(written == SIZE_MAX);
        }
        CHECK(memcmp(workspace, workspace_before, measurement.workspace) == 0);
        free(workspace_before);

        OK(bittensor_metal_runtime_signed_extrinsic_ed25519_encode(metadata, &runtime_tx, &account, &ed_signature, BITTENSOR_METAL_BUF(expected), &expected_len));
        OK(bittensor_metal_subtensor_signing_transaction_signed_extrinsic_ed25519_in_place_encode(signing, &ed_signature, BITTENSOR_METAL_BUF(output), &written));
        CHECK(written == measurement.signed_extrinsic_ed25519);
        break;
      case 1u:
        OK(bittensor_metal_crypto_sr25519_sign(&keypair, &input, &entropy, &sr_signature));
        OK(bittensor_metal_runtime_signed_extrinsic_sr25519_encode(metadata, &runtime_tx, &account, &sr_signature, BITTENSOR_METAL_BUF(expected), &expected_len));
        OK(bittensor_metal_subtensor_signing_transaction_signed_extrinsic_sr25519_in_place_encode(signing, &sr_signature, BITTENSOR_METAL_BUF(output), &written));
        CHECK(written == measurement.signed_extrinsic_sr25519);
        break;
      case 2u:
        OK(bittensor_metal_crypto_blake2_256_hash(BITTENSOR_METAL_SLICE(message, message_len), hash.bytes));
        OK(bittensor_metal_crypto_ecdsa_sign(&private_key, &hash, &signature_ecdsa));
        OK(bittensor_metal_runtime_signed_extrinsic_ecdsa_encode(metadata, &runtime_tx, &account, &signature_ecdsa, BITTENSOR_METAL_BUF(expected), &expected_len));
        OK(bittensor_metal_subtensor_signing_transaction_signed_extrinsic_ecdsa_in_place_encode(signing, &signature_ecdsa, BITTENSOR_METAL_BUF(output), &written));
        CHECK(written == measurement.signed_extrinsic_ecdsa);
        break;
    }
    CHECK(written == expected_len && memcmp(output, expected, written) == 0);
    CHECK(bittensor_metal_subtensor_signing_transaction_account(signing, &returned) == BITTENSOR_METAL_STATUS_CONSUMED);
    CHECK(bittensor_metal_subtensor_call_preimage_value_cursor_next(&copied, &node, &has_value) == BITTENSOR_METAL_STATUS_CONSUMED);
    {
      BittensorMetalCursorNode staged;
      BittensorMetalBool done = 0xa5u, skipped = 0xa5u;
      size_t count = 0xa5u;
      BittensorMetalSubtensorCallPreimageValueCursor unchanged = copied;
      memset(&staged, 0xa5, sizeof(staged));
      CHECK(bittensor_metal_subtensor_call_preimage_value_cursor_next_many(&copied, (BittensorMetalCursorNodeMutSlice){&staged, 1u}, &count, &done) == BITTENSOR_METAL_STATUS_CONSUMED);
      CHECK(bittensor_metal_subtensor_call_preimage_value_cursor_skip(&copied, &skipped) == BITTENSOR_METAL_STATUS_CONSUMED);
      CHECK(count == 0xa5u && done == 0xa5u && skipped == 0xa5u && memcmp(&copied, &unchanged, sizeof(copied)) == 0);
      const uint8_t *staged_bytes = (const uint8_t *)&staged;
      for (size_t j = 0u; j < sizeof(staged); ++j) CHECK(staged_bytes[j] == 0xa5u);
    }
    free(signing_scratch);
    free(workspace);
  }
  free(scratch);
  const int shield_result = shield_transaction_kat(metadata);
  free(spec452_workspace);
  return shield_result;
}
