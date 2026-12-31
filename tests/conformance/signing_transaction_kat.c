#include "c_api_kat.h"
#include "c_fixtures.h"
#include <stdlib.h>

int signing_transaction_kat(const BtMetadata *metadata) {
  uint8_t proof[16384], envelope[16384], digest[32], message[256], expected[4096], output[4096];
  BT_ALIGN(8) uint8_t proof_workspace[65536];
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
  const BtMetadataCall call = {BT_LIT("System"), BT_LIT("remark")};
  const BtSliceSlice header_nodes = {header_state_nodes, sizeof(header_state_nodes) / sizeof(header_state_nodes[0])};
  BtMetadataProofTransaction *transaction = NULL;
  BtSubtensorSigningTransaction *signing = NULL;
  BtSubtensorSigningTransactionMeasurement measurement;
  BtAccountId32 account, returned;
  BtSubtensorSigningTransactionMortalityView mortality;
  BtSubtensorCallPreimageCursor preimages;
  BtSubtensorCallPreimageRelation relation;
  BtSubtensorCallPreimageView view;
  BtValueCursor cursor;
  BtCursorNode node;
  BtTypePathCursor path;
  BtSlice segment;
  BtBool has_value = 0u;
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
  BtH256 hash;
  memcpy(seed.bytes, ed25519_seed, 32u);
  memcpy(mini_secret.bytes, sr25519_seed, 32u);
  memcpy(entropy.bytes, sr25519_entropy, 32u);
  memcpy(private_key.bytes, ecdsa_private_key, 32u);
  OK(bt_crypto_ed25519_public_key_derive(&seed, &ed_public));
  OK(bt_crypto_sr25519_keypair_from_mini_secret(&mini_secret, &keypair));
  OK(bt_crypto_sr25519_public_key(&keypair, &sr_public));
  size_t spec452_required = 0u;
  const BtMetadata *spec452 = NULL;
  CHECK(bt_metadata_init(INPUT(bit_metadata_v16),
      (BtMutSlice){NULL, 0u}, &spec452_required, &spec452) ==
      BT_STATUS_INSUFFICIENT_WORKSPACE);
  uint8_t *spec452_workspace = malloc(spec452_required);
  CHECK(spec452_workspace != NULL);
  OK(bt_metadata_init(INPUT(bit_metadata_v16),
      (BtMutSlice){spec452_workspace, spec452_required}, &spec452_required, &spec452));
  metadata = spec452;
  OK(bt_metadata_proof_encode_scratch_size(metadata, &scratch_size));
  uint8_t *scratch = malloc(scratch_size);
  CHECK(scratch != NULL);
  const BtMetadataProofInput proof_input = {
      BT_SLICE(retained_preimage_root, sizeof(preimage_root)),
      BT_SLICE(retained_header_extension, sizeof(header_extension)),
      BT_SLICE(retained_header_implicit, sizeof(header_implicit)),
      9u, BT_LIT("TAO")};
  OK(bt_metadata_proof_encode(metadata, &proof_input,
      (BtScratch){scratch, scratch_size}, &required, BT_MUT_ARRAY(proof), &proof_len, digest));
  OK(bt_metadata_call_type_id(metadata, &call, &call_type));
  const BtMetadataProofTypeInput preimage_proof_input = {
      call_type, BT_SLICE(retained_preimage_call, sizeof(preimage_call)),
      9u, BT_LIT("TAO")};
  OK(bt_metadata_proof_value_encode(metadata, &preimage_proof_input,
      (BtScratch){scratch, scratch_size}, &required, BT_MUT_ARRAY(envelope), &envelope_len, digest));
  const BtSubtensorCallPreimageInput preimage = {BT_SLICE(envelope, envelope_len), BT_SLICE(retained_preimage_call, sizeof(preimage_call))};
  const BtSubtensorCallPreimageInputSlice inputs = {&preimage, 1u};
  CHECK(bt_subtensor_signing_transaction_workspace_align() == _Alignof(uint64_t));
  {
    memset(&account, 0, sizeof(account));
    const BtSubtensorCallPreimageInput duplicates[2] = {preimage, preimage};
    const BtSubtensorCallPreimageInputSlice duplicate_inputs = {duplicates, 2u};
    const BtSubtensorSigningTransactionInput duplicate_signing_input = {
        account, BT_SLICE(retained_header_encoded_header, sizeof(header_encoded_header)),
        header_nodes, duplicate_inputs};
    const BtSubtensorSigningTransactionInput valid_signing_input = {
        account, BT_SLICE(retained_header_encoded_header, sizeof(header_encoded_header)),
        header_nodes, inputs};
    BT_ALIGN(8) uint8_t old_handle_storage[8];
    memset(old_handle_storage, 0x7d, sizeof(old_handle_storage));
    BtSubtensorSigningTransaction *const old_handle = (BtSubtensorSigningTransaction *)(void *)old_handle_storage;
    OK(bt_metadata_proof_transaction_init(BT_SLICE(proof, proof_len), BT_SLICE(retained_preimage_root, sizeof(preimage_root)),
        BT_SLICE(retained_header_extension, sizeof(header_extension)), BT_SLICE(retained_header_implicit, sizeof(header_implicit)), BT_MUT_ARRAY(proof_workspace), &required, &transaction));
    const size_t transaction_size = required;
    uint8_t *transaction_before = malloc(transaction_size);
    CHECK(transaction_before != NULL);
    memcpy(transaction_before, proof_workspace, transaction_size);
    CHECK(bt_subtensor_signing_transaction_init(transaction, &duplicate_signing_input,
        (BtScratch){NULL, 0u}, (BtMutSlice){NULL, 0u}, &measurement, NULL) == BT_STATUS_INSUFFICIENT_WORKSPACE);
    const BtSubtensorSigningTransactionMeasurement measured = measurement;
    uint8_t *workspace = malloc(measured.workspace);
    uint8_t *signing_scratch = malloc(measured.scratch);
    CHECK(workspace != NULL && signing_scratch != NULL);
    const BtSubtensorSigningTransactionMeasurement unchanged = {0xa5u, 0x5au, 0x3cu, 0xc3u, 0x7du};
    measurement = unchanged;
    signing = old_handle;
    CHECK(bt_subtensor_signing_transaction_init(transaction, &duplicate_signing_input,
        (BtScratch){signing_scratch, measured.scratch}, (BtMutSlice){workspace, measured.workspace}, &measurement, &signing) == BT_STATUS_SUBTENSOR_CALL_PREIMAGE_DUPLICATE);
    CHECK(signing == old_handle && memcmp(&measurement, &unchanged, sizeof(measurement)) == 0);
    CHECK(memcmp(transaction_before, proof_workspace, transaction_size) == 0);
    for (size_t i = 0u; i < sizeof(old_handle_storage); ++i) CHECK(old_handle_storage[i] == 0x7du);
    OK(bt_subtensor_signing_transaction_init(transaction, &valid_signing_input,
        (BtScratch){signing_scratch, measured.scratch}, (BtMutSlice){workspace, measured.workspace}, &measurement, &signing));
    OK(bt_subtensor_signing_transaction_signing_message_encode(signing, BT_MUT_ARRAY(message), &message_len));
    CHECK(message_len != 0u);
    free(transaction_before);
    free(signing_scratch);
    free(workspace);
  }
  for (uint8_t scheme = 0u; scheme < 3u; ++scheme) {
    if (scheme == 0u) memcpy(account.bytes, ed_public.bytes, 32u);
    else if (scheme == 1u) memcpy(account.bytes, sr_public.bytes, 32u);
    else OK(bt_crypto_blake2_256_hash(INPUT(ecdsa_compressed_public_key), account.bytes));
    OK(bt_metadata_proof_transaction_init(BT_SLICE(proof, proof_len), BT_SLICE(retained_preimage_root, sizeof(preimage_root)),
        BT_SLICE(retained_header_extension, sizeof(header_extension)), BT_SLICE(retained_header_implicit, sizeof(header_implicit)), BT_MUT_ARRAY(proof_workspace), &required, &transaction));
    const BtSubtensorSigningTransactionInput signing_input = {
        account, BT_SLICE(retained_header_encoded_header, sizeof(header_encoded_header)),
        header_nodes, inputs};
    CHECK(bt_subtensor_signing_transaction_init(transaction, &signing_input,
        (BtScratch){NULL, 0u}, (BtMutSlice){NULL, 0u}, &measurement, NULL) == BT_STATUS_INSUFFICIENT_WORKSPACE);
    uint8_t *workspace = malloc(measurement.workspace);
    uint8_t *signing_scratch = malloc(measurement.scratch);
    CHECK(workspace != NULL && signing_scratch != NULL);
    OK(bt_subtensor_signing_transaction_init(transaction, &signing_input,
        (BtScratch){signing_scratch, measurement.scratch}, (BtMutSlice){workspace, measurement.workspace}, &measurement, &signing));
    uint8_t *const backings[] = {proof_workspace, proof, retained_preimage_root,
        retained_header_extension, retained_header_implicit, workspace,
        retained_header_encoded_header, envelope, retained_preimage_call};
    for (size_t i = 0u; i < sizeof(backings) / sizeof(backings[0]); ++i) {
      uint8_t before[32];
      memcpy(before, backings[i], sizeof(before));
      const BtStatus status = bt_subtensor_signing_transaction_account(
          signing, (BtAccountId32 *)(void *)backings[i]);
      if (status != BT_STATUS_OVERLAPPING_RANGES)
        fprintf(stderr, "signing retained backing %zu: expected overlap 2, got %u\n", i, (unsigned)status);
      CHECK(status == BT_STATUS_OVERLAPPING_RANGES);
      CHECK(memcmp(before, backings[i], sizeof(before)) == 0);
    }
    OK(bt_subtensor_signing_transaction_account(signing, &returned));
    CHECK(memcmp(returned.bytes, account.bytes, 32u) == 0);
    OK(bt_subtensor_signing_transaction_mortality_view(signing, &mortality));
    CHECK(mortality.kind == BT_SUBTENSOR_SIGNING_TRANSACTION_MORTALITY_MORTAL);
    CHECK(mortality.mortal.number == HEADER_BLOCK_NUMBER && mortality.mortal.period == 128u && mortality.mortal.death_exclusive == HEADER_BLOCK_NUMBER + 128u);
    CHECK(mortality.mortal.encoded_header.len == sizeof(header_encoded_header) && memcmp(mortality.mortal.encoded_header.ptr, header_encoded_header, sizeof(header_encoded_header)) == 0);
    CHECK(mortality.mortal.encoded_digest.len == sizeof(header_encoded_digest) && memcmp(mortality.mortal.encoded_digest.ptr, header_encoded_digest, sizeof(header_encoded_digest)) == 0);
    CHECK(memcmp(mortality.mortal.block_hash.bytes, header_block_hash, 32u) == 0);
    CHECK(memcmp(mortality.mortal.parent_hash.bytes, header_parent_hash, 32u) == 0);
    CHECK(memcmp(mortality.mortal.state_root.bytes, header_state_root, 32u) == 0);
    CHECK(memcmp(mortality.mortal.extrinsics_root.bytes, header_extrinsics_root, 32u) == 0);
    {
      BtSubtensorCallPreimageCursor copied_preimages;
      BtSubtensorCallPreimageRelation copied_relation;
      memset(&preimages, 0xa5, sizeof(preimages));
      memset(&copied_preimages, 0x5a, sizeof(copied_preimages));
      OK(bt_subtensor_signing_transaction_call_preimage_cursor_init(signing, &preimages));
      OK(bt_subtensor_signing_transaction_call_preimage_cursor_init(signing, &copied_preimages));
      CHECK(memcmp(&preimages, &copied_preimages, sizeof(preimages)) == 0);
#if UINTPTR_MAX == UINT32_MAX
        for (size_t j = 12u; j < sizeof(preimages); ++j) CHECK(preimages.storage[j] == 0u);
#endif
      copied_preimages = preimages;
      memset(&relation, 0xa5, sizeof(relation));
      memset(&copied_relation, 0x5a, sizeof(copied_relation));
      OK(bt_subtensor_call_preimage_cursor_next(&preimages, &relation, &has_value));
      CHECK(has_value == 1u);
      OK(bt_subtensor_call_preimage_cursor_next(&copied_preimages, &copied_relation, &has_value));
      CHECK(has_value == 1u && memcmp(&preimages, &copied_preimages, sizeof(preimages)) == 0);
      CHECK(memcmp(&relation, &copied_relation, sizeof(relation)) == 0);
#if UINTPTR_MAX == UINT32_MAX
        for (size_t j = 12u; j < sizeof(relation); ++j) CHECK(relation.storage[j] == 0u);
#endif
      relation = copied_relation;
    }
    OK(bt_subtensor_call_preimage_relation_view(&relation, &view));
    CHECK(view.has_preimage == 1u && memcmp(view.call_hash.bytes, preimage_hash, 32u) == 0);
    CHECK(view.containing_call.len == sizeof(preimage_root) && memcmp(view.containing_call.ptr, preimage_root, sizeof(preimage_root)) == 0);
    OK(bt_subtensor_call_preimage_relation_containing_call_value_cursor_init(&relation, &cursor));
    OK(bt_value_cursor_next(&cursor, &node, &has_value));
    CHECK(has_value == 1u && node.encoded.ptr[0] == preimage_root[0]);
    OK(bt_subtensor_call_preimage_relation_containing_call_type_path_cursor_type_init(&relation, node.type_id, &path));
    if (scheme == 0u) {
      BtTypePathCursor forged = {0};
      BtSlice unchanged_segment = BT_LIT("unchanged");
      const BtSlice before_segment = unchanged_segment;
      BtBool present = 0xa5u;
      memcpy(forged.storage + sizeof(uintptr_t), path.storage + sizeof(uintptr_t), sizeof(uint32_t));
      const BtTypePathCursor before = forged;
      CHECK(bt_type_path_cursor_next(&forged, &unchanged_segment, &present) == BT_STATUS_INVALID_ARGUMENT);
      CHECK(present == 0xa5u && unchanged_segment.len == before_segment.len && unchanged_segment.ptr == before_segment.ptr);
      CHECK(memcmp(&forged, &before, sizeof(forged)) == 0);
    }
    OK(bt_type_path_cursor_next(&path, &segment, &has_value));
    CHECK(has_value == 1u && segment.len == 22u && memcmp(segment.ptr, "node_subtensor_runtime", 22u) == 0);
    OK(bt_subtensor_call_preimage_relation_preimage_call_value_cursor_init(&relation, &cursor));
    OK(bt_value_cursor_next(&cursor, &node, &has_value));
    CHECK(has_value == 1u && node.encoded.ptr[0] == preimage_call[0]);
    OK(bt_subtensor_call_preimage_relation_preimage_call_type_path_cursor_type_init(&relation, node.type_id, &path));
    OK(bt_type_path_cursor_next(&path, &segment, &has_value));
    CHECK(has_value == 1u && segment.len == 22u && memcmp(segment.ptr, "node_subtensor_runtime", 22u) == 0);
    OK(bt_subtensor_call_preimage_cursor_next(&preimages, &relation, &has_value));
    CHECK(has_value == 0u);
    BtValueCursor copied = cursor;
    {
      BtValueCursor batch = cursor, skipped_cursor = cursor, single = cursor;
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
    OK(bt_subtensor_signing_transaction_signing_message_encode(signing, BT_MUT_ARRAY(message), &message_len));
    OK(bt_runtime_transaction_signing_message_encode(metadata, BT_SLICE(retained_preimage_root, sizeof(preimage_root)), BT_SLICE(retained_header_extension, sizeof(header_extension)), BT_SLICE(retained_header_implicit, sizeof(header_implicit)), BT_MUT_ARRAY(expected), &expected_len));
    CHECK(message_len == expected_len && memcmp(message, expected, message_len) == 0);
    const BtRuntimeTransaction runtime_tx = {
        BT_SLICE(retained_preimage_root, sizeof(preimage_root)),
        BT_SLICE(retained_header_extension, sizeof(header_extension)),
        BT_SLICE(retained_header_implicit, sizeof(header_implicit))};
    const BtSr25519SignInput input = {BT_LIT("substrate"), BT_SLICE(message, message_len)};
    switch (scheme) {
      case 0u:
        OK(bt_crypto_ed25519_sign(&seed, BT_SLICE(message, message_len), &ed_signature));
        uint8_t *workspace_before = malloc(measurement.workspace);
        CHECK(workspace_before != NULL);
        memcpy(workspace_before, workspace, measurement.workspace);
        for (size_t offset = 0u; offset < measurement.workspace; ++offset) {
          written = SIZE_MAX;
          const BtStatus alias_status = bt_subtensor_signing_transaction_signed_extrinsic_ed25519_in_place_encode(
              signing, &ed_signature, (BtMutSlice){workspace + offset, 1u}, &written);
          if (alias_status != BT_STATUS_OVERLAPPING_RANGES) {
            fprintf(stderr, "retained workspace byte %zu: expected overlap 2, got %u\n", offset, (unsigned)alias_status);
            free(workspace_before);
            return __LINE__;
          }
          CHECK(written == SIZE_MAX);
        }
        CHECK(memcmp(workspace, workspace_before, measurement.workspace) == 0);
        free(workspace_before);

        OK(bt_runtime_signed_extrinsic_ed25519_encode(metadata, &runtime_tx, &account, &ed_signature, BT_MUT_ARRAY(expected), &expected_len));
        OK(bt_subtensor_signing_transaction_signed_extrinsic_ed25519_in_place_encode(signing, &ed_signature, BT_MUT_ARRAY(output), &written));
        CHECK(written == measurement.signed_extrinsic_ed25519);
        break;
      case 1u:
        OK(bt_crypto_sr25519_sign(&keypair, &input, &entropy, &sr_signature));
        OK(bt_runtime_signed_extrinsic_sr25519_encode(metadata, &runtime_tx, &account, &sr_signature, BT_MUT_ARRAY(expected), &expected_len));
        OK(bt_subtensor_signing_transaction_signed_extrinsic_sr25519_in_place_encode(signing, &sr_signature, BT_MUT_ARRAY(output), &written));
        CHECK(written == measurement.signed_extrinsic_sr25519);
        break;
      case 2u:
        OK(bt_crypto_blake2_256_hash(BT_SLICE(message, message_len), hash.bytes));
        OK(bt_crypto_ecdsa_sign(&private_key, &hash, &signature_ecdsa));
        OK(bt_runtime_signed_extrinsic_ecdsa_encode(metadata, &runtime_tx, &account, &signature_ecdsa, BT_MUT_ARRAY(expected), &expected_len));
        OK(bt_subtensor_signing_transaction_signed_extrinsic_ecdsa_in_place_encode(signing, &signature_ecdsa, BT_MUT_ARRAY(output), &written));
        CHECK(written == measurement.signed_extrinsic_ecdsa);
        break;
    }
    CHECK(written == expected_len && memcmp(output, expected, written) == 0);
    CHECK(bt_subtensor_signing_transaction_account(signing, &returned) == BT_STATUS_CONSUMED);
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
    free(signing_scratch);
    free(workspace);
  }
  {
    BtSubtensorMasterSeed master;
    memset(master.bytes, 0x37, sizeof(master.bytes));
    size_t kg_len = bt_crypto_mldsa65_keygen_scratch_len();
    size_t sign_len = bt_crypto_mldsa65_sign_scratch_len();
    size_t ver_len = bt_crypto_mldsa65_verify_scratch_len();
    uint8_t *kg_scratch = malloc(kg_len);
    uint8_t *sign_scratch = malloc(sign_len);
    uint8_t *ver_scratch = malloc(ver_len);
    BtMlDsa65PublicKey *mldsa_pk = malloc(sizeof(*mldsa_pk));
    BtMlDsa65SecretKey *mldsa_sk = malloc(sizeof(*mldsa_sk));
    BtSubtensorMlDsa65SignerAddress *mldsa_addr = malloc(sizeof(*mldsa_addr));
    CHECK(kg_scratch != NULL && sign_scratch != NULL && ver_scratch != NULL &&
          mldsa_pk != NULL && mldsa_sk != NULL && mldsa_addr != NULL);
    BtSubtensorPqDescriptor pq_desc;
    BtAccountId32 fixed_acct;
    uint64_t fixed_idx = UINT64_MAX;
    OK(bt_subtensor_mldsa65_derive_fixed_account(&master, (BtScratch){kg_scratch, kg_len},
        mldsa_pk, mldsa_sk, &pq_desc, &fixed_acct, &fixed_idx));
    CHECK(fixed_idx < 256u);
    OK(bt_metadata_proof_transaction_init(BT_SLICE(proof, proof_len),
        BT_SLICE(retained_preimage_root, sizeof(preimage_root)),
        BT_SLICE(retained_header_extension, sizeof(header_extension)),
        BT_SLICE(retained_header_implicit, sizeof(header_implicit)),
        BT_MUT_ARRAY(proof_workspace), &required, &transaction));
    const BtSubtensorSigningTransactionInput mldsa_tx_in = {
        fixed_acct, BT_SLICE(retained_header_encoded_header, sizeof(header_encoded_header)),
        header_nodes, inputs};
    CHECK(bt_subtensor_signing_transaction_init(transaction, &mldsa_tx_in,
        (BtScratch){NULL, 0u}, (BtMutSlice){NULL, 0u}, &measurement, NULL) == BT_STATUS_INSUFFICIENT_WORKSPACE);
    uint8_t *ws = malloc(measurement.workspace);
    uint8_t *sc = malloc(measurement.scratch);
    CHECK(ws != NULL && sc != NULL);
    OK(bt_subtensor_signing_transaction_init(transaction, &mldsa_tx_in,
        (BtScratch){sc, measurement.scratch}, (BtMutSlice){ws, measurement.workspace}, &measurement, &signing));
    BtSubtensorMlDsa65SigningInput mldsa_sign_in;
    memset(&mldsa_sign_in, 0, sizeof(mldsa_sign_in));
    memcpy(mldsa_sign_in.next_commitment.bytes, pq_desc.bytes + 2u, 64u);
    memset(mldsa_sign_in.randomness.bytes, 0x19, sizeof(mldsa_sign_in.randomness.bytes));
    OK(bt_subtensor_signing_transaction_mldsa65_sign(signing, 5u, mldsa_sk, mldsa_pk,
        &mldsa_sign_in, (BtScratch){sign_scratch, sign_len}, mldsa_addr));
    BtSubtensorSigningPqAuthority stateless_auth;
    memset(&stateless_auth, 0, sizeof(stateless_auth));
    stateless_auth.kind = BT_SUBTENSOR_SIGNING_AUTHORITY_STATELESS_FIXED;
    size_t mldsa_ext_len = 0u;
    OK(bt_subtensor_signing_transaction_profile_extrinsic_len(signing, 5u, &mldsa_ext_len));
    uint8_t *mldsa_out = malloc(mldsa_ext_len);
    CHECK(mldsa_out != NULL);
    OK(bt_subtensor_signing_transaction_signed_extrinsic_mldsa65_in_place_encode(signing, mldsa_addr,
        &stateless_auth, (BtScratch){ver_scratch, ver_len}, (BtMutSlice){mldsa_out, mldsa_ext_len}, &written));
    CHECK(written == mldsa_ext_len);
    CHECK(bt_subtensor_signing_transaction_account(signing, &returned) == BT_STATUS_CONSUMED);
    free(mldsa_out);
    free(sc);
    free(ws);
    free(mldsa_addr);
    free(mldsa_sk);
    free(mldsa_pk);
    free(ver_scratch);
    free(sign_scratch);
    free(kg_scratch);
  }
  free(scratch);
  const int shield_result = shield_transaction_kat(metadata);
  free(spec452_workspace);
  return shield_result;
}
