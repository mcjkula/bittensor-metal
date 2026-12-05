#include "c_api_kat.h"
#include "c_fixtures.h"
#include <stdlib.h>

int shield_transaction_kat(const BittensorMetalMetadata *metadata) {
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
  enum { SHIELD_SCRATCH_LEN = 3200u };
  BITTENSOR_METAL_ALIGN(8) uint8_t proof_workspace[65536];
  BITTENSOR_METAL_ALIGN(2) uint8_t shield_scratch[SHIELD_SCRATCH_LEN];
  size_t scratch_size = 0u, required = 0u, proof_len = 0u, message_len = 0u, inner_message_len = 0u, written = 0u;
  BittensorMetalAccountId32 account, returned;
  BittensorMetalH256 hash;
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
  BittensorMetalShieldEncryptSeed encrypt_seed;
  memcpy(seed.bytes, ed25519_seed, 32u);
  memcpy(mini_secret.bytes, sr25519_seed, 32u);
  memcpy(entropy.bytes, sr25519_entropy, 32u);
  memcpy(private_key.bytes, ecdsa_private_key, 32u);
  memcpy(encrypt_seed.m, shield_m, sizeof(encrypt_seed.m));
  memcpy(encrypt_seed.nonce, shield_nonce, sizeof(encrypt_seed.nonce));
  OK(bittensor_metal_crypto_ed25519_public_key_derive(&seed, &ed_public));
  OK(bittensor_metal_crypto_sr25519_keypair_from_mini_secret(&mini_secret, &keypair));
  OK(bittensor_metal_crypto_sr25519_public_key(&keypair, &sr_public));
  OK(bittensor_metal_metadata_proof_encode_scratch_size(metadata, &scratch_size));
  uint8_t *scratch = malloc(scratch_size);
  CHECK(scratch != NULL);
  {
    memset(proof, 0xa5, 64u);
    size_t untouched_required = SIZE_MAX, untouched_len = SIZE_MAX;
    const BittensorMetalShieldProofInput overlap_proof_input = {
        INPUT(metadata_call), INPUT(header_extension), INPUT(header_implicit),
        BITTENSOR_METAL_SLICE(proof, 16u),
        BITTENSOR_METAL_SLICE(retained_shield_outer_implicit, sizeof(shield_outer_implicit)),
        9u, BITTENSOR_METAL_LIT("TAO")};
    CHECK(bittensor_metal_shield_proof_encode(metadata, &overlap_proof_input,
        (BittensorMetalScratch){scratch, scratch_size}, &untouched_required, BITTENSOR_METAL_BUF(proof), &untouched_len, digest) == BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES);
    CHECK(untouched_required == SIZE_MAX && untouched_len == SIZE_MAX);
    for (size_t i = 0u; i < 64u; ++i) CHECK(proof[i] == 0xa5u);
  }
  const BittensorMetalShieldProofInput shield_proof_input = {
      INPUT(metadata_call), INPUT(header_extension), INPUT(header_implicit),
      BITTENSOR_METAL_SLICE(retained_shield_outer_extension, sizeof(shield_outer_extension)),
      BITTENSOR_METAL_SLICE(retained_shield_outer_implicit, sizeof(shield_outer_implicit)),
      9u, BITTENSOR_METAL_LIT("TAO")};
  OK(bittensor_metal_shield_proof_encode(metadata, &shield_proof_input,
      (BittensorMetalScratch){scratch, scratch_size}, &required, BITTENSOR_METAL_BUF(proof), &proof_len, digest));
  CHECK(memcmp(digest, header_implicit + sizeof(header_implicit) - 32u, 32u) == 0);
  CHECK(bittensor_metal_shield_transaction_workspace_align() == _Alignof(uint64_t));
  uint8_t max_extension[17], max_outer_extension[17u + 32u];
  memset(max_outer_extension, 0xa5, sizeof(max_outer_extension));
  {
    uint8_t nonce_bytes[5], outer_nonce_bytes[5], tip_bytes[9], implicit_bytes[105];
    size_t nonce_len = 0u, outer_nonce_len = 0u, tip_len = 0u;
    OK(bittensor_metal_scale_compact_u64_encode(UINT32_MAX, BITTENSOR_METAL_BUF(nonce_bytes), &nonce_len));
    OK(bittensor_metal_scale_compact_u64_encode(UINT32_MAX - 1u, BITTENSOR_METAL_BUF(outer_nonce_bytes), &outer_nonce_len));
    OK(bittensor_metal_scale_compact_u64_encode(UINT64_MAX, BITTENSOR_METAL_BUF(tip_bytes), &tip_len));
    CHECK(nonce_len == 5u && outer_nonce_len == 5u && tip_len == 9u);
    for (size_t side = 0u; side < 2u; ++side) {
      BittensorMetalMetadataProofTransaction *source = NULL;
      BittensorMetalMetadataProofTransactionExtensionCursor cursor;
      BittensorMetalMetadataProofTransactionExtension item;
      BittensorMetalRuntimeTransactionExtension values[13];
      BittensorMetalBool has_value = 0u;
      size_t extension_len = 0u, implicit_len = 0u;
      const BittensorMetalSlice source_extension = side == 0u ?
          BITTENSOR_METAL_SLICE(header_extension, sizeof(header_extension)) :
          BITTENSOR_METAL_SLICE(shield_outer_extension, sizeof(shield_outer_extension));
      const BittensorMetalSlice source_implicit = side == 0u ?
          BITTENSOR_METAL_SLICE(header_implicit, sizeof(header_implicit)) :
          BITTENSOR_METAL_SLICE(shield_outer_implicit, sizeof(shield_outer_implicit));
      OK(bittensor_metal_metadata_proof_transaction_init(((BittensorMetalSlice){proof, proof_len}), BITTENSOR_METAL_SLICE(metadata_call, sizeof(metadata_call)), source_extension, source_implicit, BITTENSOR_METAL_BUF(proof_workspace), &required, &source));
      OK(bittensor_metal_metadata_proof_transaction_extension_cursor_init(source, &cursor));
      for (size_t index = 0u; index < 13u; ++index) {
        OK(bittensor_metal_metadata_proof_transaction_extension_cursor_next(&cursor, &item, &has_value));
        CHECK(has_value == 1u);
        values[index] = (BittensorMetalRuntimeTransactionExtension){item.identifier, item.extension, item.implicit};
        if (item.identifier.len == sizeof("CheckNonce") - 1u && memcmp(item.identifier.ptr, "CheckNonce", item.identifier.len) == 0)
          values[index].extension = side == 0u ? (BittensorMetalSlice){nonce_bytes, nonce_len} :
              (BittensorMetalSlice){outer_nonce_bytes, outer_nonce_len};
        if (item.identifier.len == sizeof("ChargeTransactionPayment") - 1u && memcmp(item.identifier.ptr, "ChargeTransactionPayment", item.identifier.len) == 0)
          values[index].extension = (BittensorMetalSlice){tip_bytes, tip_len};
      }
      OK(bittensor_metal_metadata_proof_transaction_extension_cursor_next(&cursor, &item, &has_value));
      CHECK(has_value == 0u);
      OK(bittensor_metal_runtime_transaction_extensions_encode(metadata, (BittensorMetalRuntimeTransactionExtensionSlice){values, 13u}, (BittensorMetalMutSlice){side == 0u ? max_extension : max_outer_extension, 17u}, &extension_len, BITTENSOR_METAL_BUF(implicit_bytes), &implicit_len));
      CHECK(extension_len == 17u && implicit_len == source_implicit.len && memcmp(implicit_bytes, source_implicit.ptr, implicit_len) == 0);
    }
  }
  const BittensorMetalSliceSlice header_nodes = {header_state_nodes, sizeof(header_state_nodes) / sizeof(header_state_nodes[0])};
  for (size_t call_index = 0u; call_index < 3u; ++call_index) {
    BittensorMetalSlice encoded_call = INPUT(metadata_call);
    const BittensorMetalSlice extension_input = call_index == 0u ? INPUT(header_extension) : INPUT(max_extension);
    uint8_t *const outer_extension_backing = call_index == 0u ? retained_shield_outer_extension : max_outer_extension;
    const BittensorMetalSlice outer_extension_input = {outer_extension_backing, call_index == 0u ? sizeof(shield_outer_extension) : 17u};

    if (call_index != 0u) {
      const size_t payload = 31494u + call_index;
      size_t field_len = 0u, call_len = 0u;
      uint32_t error_field = UINT32_MAX;
      BittensorMetalValueEncoderCursor encoder;
      const BittensorMetalMetadataCall call = {BITTENSOR_METAL_LIT("System"), BITTENSOR_METAL_LIT("remark")};
      uint8_t *remark_payload = malloc(payload);
      uint8_t *remark_encoded = malloc(payload + 8u);
      CHECK(remark_payload != NULL && remark_encoded != NULL);
      memset(remark_payload, 0x42, payload);
      OK(bittensor_metal_scale_bytes_encode((BittensorMetalSlice){remark_payload, payload},
          (BittensorMetalMutSlice){remark_encoded, payload + 8u}, &field_len));
      OK(bittensor_metal_metadata_value_encoder_cursor_call_init(metadata, &call, BITTENSOR_METAL_BUF(max_call), &encoder));
      OK(bittensor_metal_metadata_value_encoder_cursor_encoded_push(&encoder,
          (BittensorMetalSlice){remark_encoded, field_len}, &call_len));
      OK(bittensor_metal_metadata_value_encode(&encoder, &call_len, &error_field));
      free(remark_encoded);
      free(remark_payload);
      CHECK(call_len == payload + 6u);
      encoded_call = (BittensorMetalSlice){max_call, call_len};
    }
  for (uint8_t scheme = 0u; scheme < 3u; ++scheme) {
    if (scheme == 0u) memcpy(account.bytes, ed_public.bytes, 32u);
    else if (scheme == 1u) memcpy(account.bytes, sr_public.bytes, 32u);
    else OK(bittensor_metal_crypto_blake2_256_hash(INPUT(ecdsa_compressed_public_key), account.bytes));
    BittensorMetalMetadataProofTransaction *proof_transaction = NULL;
    BittensorMetalSubtensorSigningTransaction *signing = NULL;
    BittensorMetalSubtensorSigningTransactionMeasurement signing_measurement;
    OK(bittensor_metal_metadata_proof_transaction_init(BITTENSOR_METAL_SLICE(proof, proof_len), encoded_call,
        extension_input, INPUT(header_implicit), BITTENSOR_METAL_BUF(proof_workspace), &required, &proof_transaction));
    const BittensorMetalSubtensorSigningTransactionInput signing_tx_input = {
        account, INPUT(header_encoded_header), header_nodes,
        (BittensorMetalSubtensorCallPreimageInputSlice){NULL, 0u}};
    CHECK(bittensor_metal_subtensor_signing_transaction_init(proof_transaction, &signing_tx_input,
        (BittensorMetalScratch){NULL, 0u}, (BittensorMetalMutSlice){NULL, 0u},
        &signing_measurement, NULL) == BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE);
    uint8_t *signing_workspace = malloc(signing_measurement.workspace);
    uint8_t *signing_scratch = malloc(signing_measurement.scratch);
    CHECK(signing_workspace != NULL && signing_scratch != NULL);
    OK(bittensor_metal_subtensor_signing_transaction_init(proof_transaction, &signing_tx_input,
        (BittensorMetalScratch){signing_scratch, signing_measurement.scratch},
        (BittensorMetalMutSlice){signing_workspace, signing_measurement.workspace}, &signing_measurement, &signing));
    OK(bittensor_metal_subtensor_signing_transaction_signing_message_encode(signing, BITTENSOR_METAL_BUF(inner_message), &inner_message_len));
    BittensorMetalShieldOuterTransactionInput outer = {
      outer_extension_input, BITTENSOR_METAL_SLICE(retained_shield_outer_implicit, sizeof(shield_outer_implicit)),
      BITTENSOR_METAL_SLICE(retained_header_encoded_header, sizeof(header_encoded_header)),
      {shield_state_nodes, sizeof(shield_state_nodes) / sizeof(shield_state_nodes[0])}, account};
    BittensorMetalShieldTransaction *transaction = NULL;
    BittensorMetalShieldEncryptedTransaction *encrypted = NULL;
    BittensorMetalShieldTransactionMeasurement measurement;
    memset(&measurement, 0xa5, sizeof(measurement));
    const BittensorMetalShieldTransactionMeasurement before_measurement = measurement;
    const BittensorMetalStatus measured = bittensor_metal_shield_transaction_init(signing, &outer,
        (BittensorMetalScratch){NULL, 0u}, (BittensorMetalMutSlice){NULL, 0u}, &measurement, &transaction);
    if (call_index == 2u) {
      CHECK(measured == BITTENSOR_METAL_STATUS_INVALID_ARGUMENT);
      CHECK(memcmp(&measurement, &before_measurement, sizeof(measurement)) == 0 && transaction == NULL);
      OK(bittensor_metal_subtensor_signing_transaction_account(signing, &returned));
      CHECK(memcmp(returned.bytes, account.bytes, sizeof(account.bytes)) == 0);
      const BittensorMetalSlice ordinary_message = {inner_message, inner_message_len};
      switch (scheme) {
        case 0u:
          OK(bittensor_metal_crypto_ed25519_sign(&seed, ordinary_message, &ed_signature));
          OK(bittensor_metal_subtensor_signing_transaction_signed_extrinsic_ed25519_in_place_encode(signing,
              &ed_signature, BITTENSOR_METAL_BUF(output), &written));
          break;
        case 1u: {
          const BittensorMetalSr25519SignInput ordinary_input = {BITTENSOR_METAL_LIT("substrate"), ordinary_message};
          OK(bittensor_metal_crypto_sr25519_sign(&keypair, &ordinary_input, &entropy, &sr_signature));
          OK(bittensor_metal_subtensor_signing_transaction_signed_extrinsic_sr25519_in_place_encode(signing,
              &sr_signature, BITTENSOR_METAL_BUF(output), &written));
          break;
        }
        case 2u:
          OK(bittensor_metal_crypto_blake2_256_hash(ordinary_message, hash.bytes));
          OK(bittensor_metal_crypto_ecdsa_sign(&private_key, &hash, &signature_ecdsa));
          OK(bittensor_metal_subtensor_signing_transaction_signed_extrinsic_ecdsa_in_place_encode(signing,
              &signature_ecdsa, BITTENSOR_METAL_BUF(output), &written));
          break;
      }
      CHECK(written == (scheme == 2u ? 31623u : 31622u));
      CHECK(bittensor_metal_subtensor_signing_transaction_account(signing, &returned) == BITTENSOR_METAL_STATUS_CONSUMED);
      free(signing_scratch);
      free(signing_workspace);
      continue;
    }
    CHECK(measured == BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE);
    CHECK(call_index != 0u || measurement.workspace == (sizeof(size_t) == 8u ? 3094u : 2874u));
    uint8_t *workspace = malloc(measurement.workspace);
    CHECK(workspace != NULL && measurement.final_extrinsic_max <= sizeof(output));
    {
      const BittensorMetalShieldTransactionMeasurement before = measurement;
      CHECK(bittensor_metal_shield_transaction_init(signing, &outer,
          (BittensorMetalScratch){shield_scratch + 1u, 1u}, (BittensorMetalMutSlice){NULL, 0u},
          &measurement, NULL) == BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE);
      CHECK(memcmp(&measurement, &before, sizeof(before)) == 0);
      CHECK(bittensor_metal_shield_transaction_init(signing, &outer, (BittensorMetalScratch){NULL, 0u},
          (BittensorMetalMutSlice){workspace, measurement.workspace}, &measurement, NULL) == BITTENSOR_METAL_STATUS_INVALID_ARGUMENT);
      CHECK(bittensor_metal_shield_transaction_init(signing, &outer, (BittensorMetalScratch){NULL, 0u},
          (BittensorMetalMutSlice){workspace, measurement.workspace}, &measurement, &transaction) == BITTENSOR_METAL_STATUS_INSUFFICIENT_SCRATCH);
      CHECK(transaction == NULL && memcmp(&measurement, &before, sizeof(before)) == 0);
      union {
        uint8_t bytes[SHIELD_SCRATCH_LEN];
        BittensorMetalShieldTransactionMeasurement measurement;
        BittensorMetalShieldTransaction *transaction;
      } overlapping;
      CHECK(bittensor_metal_shield_transaction_init(signing, &outer,
          (BittensorMetalScratch){overlapping.bytes, sizeof(overlapping.bytes)},
          (BittensorMetalMutSlice){NULL, 0u}, &overlapping.measurement, NULL) == BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE);
      CHECK(memcmp(&overlapping.measurement, &before, sizeof(before)) == 0);
      for (unsigned alias = 0u; alias < 2u; ++alias) {
        memset(&overlapping, 0xa5, sizeof(overlapping));
        memset(workspace, 0x5a, measurement.workspace);
        CHECK(bittensor_metal_shield_transaction_init(signing, &outer,
            (BittensorMetalScratch){overlapping.bytes, sizeof(overlapping.bytes)},
            (BittensorMetalMutSlice){workspace, measurement.workspace},
            alias == 0u ? &overlapping.measurement : &measurement,
            alias == 1u ? &overlapping.transaction : &transaction) == BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES);
        const uint8_t *object = (const uint8_t *)(const void *)&overlapping;
        for (size_t i = 0u; i < sizeof(overlapping); ++i) CHECK(object[i] == 0xa5u);
        for (size_t i = 0u; i < measurement.workspace; ++i) CHECK(workspace[i] == 0x5au);
        CHECK(transaction == NULL && memcmp(&measurement, &before, sizeof(before)) == 0);
        size_t available_written = 0u;
        OK(bittensor_metal_subtensor_signing_transaction_signing_message_encode(signing, BITTENSOR_METAL_BUF(message), &available_written));
        CHECK(available_written == inner_message_len && memcmp(message, inner_message, inner_message_len) == 0);
      }
      {
        const size_t node_count = sizeof(shield_state_nodes) / sizeof(shield_state_nodes[0]);
        BittensorMetalSlice nodes[sizeof(shield_state_nodes) / sizeof(shield_state_nodes[0])];
        memcpy(nodes, shield_state_nodes, sizeof(nodes));
        const size_t node_len = nodes[node_count - 1u].len;
        CHECK(node_len >= sizeof(BittensorMetalShieldTransaction *));
        uint8_t *node = malloc(node_len);
        uint8_t *node_before = malloc(node_len);
        CHECK(node != NULL && node_before != NULL);
        memcpy(node, nodes[node_count - 1u].ptr, node_len);
        memcpy(node_before, node, node_len);
        nodes[node_count - 1u].ptr = node;
        BittensorMetalShieldOuterTransactionInput node_outer = outer;
        node_outer.state_proof_nodes = (BittensorMetalSliceSlice){nodes, node_count};
        memset(workspace, 0x5a, measurement.workspace);
        CHECK(bittensor_metal_shield_transaction_init(signing, &node_outer,
            (BittensorMetalScratch){shield_scratch, sizeof(shield_scratch)},
            (BittensorMetalMutSlice){workspace, measurement.workspace}, &measurement,
            (BittensorMetalShieldTransaction **)(void *)node) == BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES);
        CHECK(memcmp(node, node_before, node_len) == 0);
        for (size_t i = 0u; i < measurement.workspace; ++i) CHECK(workspace[i] == 0x5au);
        CHECK(transaction == NULL && memcmp(&measurement, &before, sizeof(before)) == 0);
        free(node_before);
        free(node);
      }
    }
    {
      BittensorMetalShieldOuterTransactionInput aliased_outer = outer;
      BittensorMetalShieldTransactionMeasurement aliased_measurement;
      BittensorMetalShieldTransaction *aliased_transaction = NULL;
      memset(&aliased_measurement, 0xa5, sizeof(aliased_measurement));
      memset(workspace, 0x5a, measurement.workspace);
      memcpy(workspace, outer.extension.ptr, outer.extension.len);
      aliased_outer.extension = (BittensorMetalSlice){workspace, outer.extension.len};
      CHECK(bittensor_metal_shield_transaction_init(signing, &aliased_outer, (BittensorMetalScratch){shield_scratch, sizeof(shield_scratch)},
          (BittensorMetalMutSlice){workspace, measurement.workspace}, &aliased_measurement, &aliased_transaction) == BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES);
      CHECK(aliased_transaction == NULL && memcmp(workspace, outer.extension.ptr, outer.extension.len) == 0);
      for (size_t i = outer.extension.len; i < measurement.workspace; ++i) CHECK(workspace[i] == 0x5au);
    }
    OK(bittensor_metal_shield_transaction_init(signing, &outer, (BittensorMetalScratch){shield_scratch, sizeof(shield_scratch)},
        (BittensorMetalMutSlice){workspace, measurement.workspace}, &measurement, &transaction));
    OK(bittensor_metal_shield_transaction_inner_account(transaction, &returned));
    CHECK(memcmp(returned.bytes, account.bytes, 32u) == 0);
    {
      uint8_t inner_before[sizeof(returned)];
      memcpy(inner_before, signing_workspace, sizeof(inner_before));
      CHECK(bittensor_metal_shield_transaction_inner_account(transaction,
          (BittensorMetalAccountId32 *)(void *)signing_workspace) == BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES);
      CHECK(memcmp(inner_before, signing_workspace, sizeof(inner_before)) == 0);
    }
    uint8_t *const outer_backings[] = {workspace, outer_extension_backing,
        retained_shield_outer_implicit, retained_header_encoded_header};
    for (size_t i = 0u; i < sizeof(outer_backings) / sizeof(outer_backings[0]); ++i) {
      uint8_t before[32];
      memcpy(before, outer_backings[i], sizeof(before));
      const BittensorMetalStatus status = bittensor_metal_shield_transaction_outer_account(
          transaction, (BittensorMetalAccountId32 *)(void *)outer_backings[i]);
      if (status != BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES)
        fprintf(stderr, "Shield outer backing %zu: expected overlap 2, got %u\n", i, (unsigned)status);
      CHECK(status == BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES);
      CHECK(memcmp(before, outer_backings[i], sizeof(before)) == 0);
    }
    OK(bittensor_metal_shield_transaction_outer_account(transaction, &returned));
    CHECK(memcmp(returned.bytes, account.bytes, 32u) == 0);
    BittensorMetalMetadataCall call;
    OK(bittensor_metal_shield_transaction_outer_call(transaction, &call));
    CHECK(call.pallet_name.len == 9u && memcmp(call.pallet_name.ptr, "MevShield", 9u) == 0);
    CHECK(call.call_name.len == 16u && memcmp(call.call_name.ptr, "submit_encrypted", 16u) == 0);
    BittensorMetalSlice bytes;
    OK(bittensor_metal_shield_transaction_outer_encoded_header(transaction, &bytes));
    CHECK(bytes.len == sizeof(header_encoded_header) && memcmp(bytes.ptr, header_encoded_header, bytes.len) == 0);
    OK(bittensor_metal_shield_transaction_outer_block_hash(transaction, &hash));
    CHECK(memcmp(hash.bytes, header_block_hash, 32u) == 0);
    OK(bittensor_metal_shield_transaction_outer_parent_hash(transaction, &hash));
    CHECK(memcmp(hash.bytes, header_parent_hash, 32u) == 0);
    OK(bittensor_metal_shield_transaction_outer_state_root(transaction, &hash));
    CHECK(memcmp(hash.bytes, header_state_root, 32u) == 0);
    OK(bittensor_metal_shield_transaction_outer_extrinsics_root(transaction, &hash));
    CHECK(memcmp(hash.bytes, header_extrinsics_root, 32u) == 0);
    uint64_t number = 0u;
    OK(bittensor_metal_shield_transaction_outer_number(transaction, &number));
    CHECK(number == HEADER_BLOCK_NUMBER);
    OK(bittensor_metal_shield_transaction_outer_period(transaction, &number));
    CHECK(number == 8u);
    OK(bittensor_metal_shield_transaction_outer_death_exclusive(transaction, &number));
    CHECK(number == HEADER_BLOCK_NUMBER + 8u);
    OK(bittensor_metal_shield_transaction_next_key(transaction, &bytes));
    CHECK(bytes.len == 1184u && memcmp(bytes.ptr, shield_encoded_next_key + 2, bytes.len) == 0);
    OK(bittensor_metal_shield_transaction_next_key_expires_at(transaction, &number));
    CHECK(number == SHIELD_NEXT_KEY_EXPIRES_AT);
    size_t extension_count = 0u, extension_len = 0u, implicit_len = 0u;
    OK(bittensor_metal_shield_transaction_outer_extension_count(transaction, &extension_count));
    CHECK(extension_count == 13u);
    BittensorMetalShieldTransactionValueCursor cursor;
    BittensorMetalCursorNode node;
    BittensorMetalShieldTransactionTypePathCursor path;
    BittensorMetalBool has_value = 0u;
    for (size_t i = 0u; i < extension_count; ++i) {
      BittensorMetalMetadataProofTransactionExtension extension;
      OK(bittensor_metal_shield_transaction_outer_extension(transaction, i, &extension));
      CHECK(extension.identifier.len != 0u);
      CHECK(memcmp(extension.extension.ptr, outer_extension_input.ptr + extension_len, extension.extension.len) == 0);
      CHECK(memcmp(extension.implicit.ptr, shield_outer_implicit + implicit_len, extension.implicit.len) == 0);
      extension_len += extension.extension.len;
      implicit_len += extension.implicit.len;
      OK(bittensor_metal_shield_transaction_outer_extension_value_cursor_init(transaction, i, &cursor));
      OK(bittensor_metal_shield_transaction_value_cursor_next(&cursor, &node, &has_value));
      CHECK(has_value == 1u && node.type_id == extension.extension_type_id);
      OK(bittensor_metal_shield_transaction_outer_implicit_value_cursor_init(transaction, i, &cursor));
      OK(bittensor_metal_shield_transaction_value_cursor_next(&cursor, &node, &has_value));
      CHECK(has_value == 1u && node.type_id == extension.implicit_type_id);
      if (i == 4u) {
        OK(bittensor_metal_shield_transaction_outer_type_path_cursor_type_init(transaction, extension.extension_type_id, &path));
        OK(bittensor_metal_shield_transaction_type_path_cursor_next(&path, &bytes, &has_value));
        CHECK(has_value == 1u && bytes.len == 22u && memcmp(bytes.ptr, "node_subtensor_runtime", 22u) == 0);
      }
    }
    CHECK(extension_len == outer_extension_input.len && implicit_len == sizeof(shield_outer_implicit));
    OK(bittensor_metal_shield_transaction_inner_signing_message_encode(transaction, BITTENSOR_METAL_BUF(message), &message_len));
    CHECK(message_len == inner_message_len && memcmp(message, inner_message, message_len) == 0);
    {
      uint8_t workspace_before[64];
      size_t untouched = SIZE_MAX;
      memcpy(workspace_before, workspace, sizeof(workspace_before));
      CHECK(bittensor_metal_shield_transaction_inner_signing_message_encode(transaction,
          (BittensorMetalMutSlice){workspace, sizeof(workspace_before)}, &untouched) == BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES);
      CHECK(untouched == SIZE_MAX && memcmp(workspace_before, workspace, sizeof(workspace_before)) == 0);
    }
    BittensorMetalSr25519SignInput signing_input = {BITTENSOR_METAL_LIT("substrate"), BITTENSOR_METAL_SLICE(message, message_len)};
    switch (scheme) {
      case 0u:
        OK(bittensor_metal_crypto_ed25519_sign(&seed, signing_input.message, &ed_signature));
        OK(bittensor_metal_shield_transaction_ed25519_encrypt(transaction, &ed_signature, &encrypt_seed,
            (BittensorMetalScratch){shield_scratch, sizeof(shield_scratch)}, &encrypted));
        break;
      case 1u:
        OK(bittensor_metal_crypto_sr25519_sign(&keypair, &signing_input, &entropy, &sr_signature));
        OK(bittensor_metal_shield_transaction_sr25519_encrypt(transaction, &sr_signature, &encrypt_seed,
            (BittensorMetalScratch){shield_scratch, sizeof(shield_scratch)}, &encrypted));
        break;
      case 2u:
        OK(bittensor_metal_crypto_blake2_256_hash(signing_input.message, hash.bytes));
        OK(bittensor_metal_crypto_ecdsa_sign(&private_key, &hash, &signature_ecdsa));
        OK(bittensor_metal_shield_transaction_ecdsa_encrypt(transaction, &signature_ecdsa, &encrypt_seed,
            (BittensorMetalScratch){shield_scratch, sizeof(shield_scratch)}, &encrypted));
        break;
    }
    for (size_t i = 0u; i < sizeof(shield_scratch); ++i) CHECK(shield_scratch[i] == 0u);
    OK(bittensor_metal_shield_encrypted_transaction_outer_call_value_cursor_init(encrypted, &cursor));
    OK(bittensor_metal_shield_transaction_value_cursor_next(&cursor, &node, &has_value));
    CHECK(has_value == 1u && node.variant_name.len == 9u && memcmp(node.variant_name.ptr, "MevShield", 9u) == 0);
    OK(bittensor_metal_shield_encrypted_transaction_outer_call_type_path_cursor_type_init(encrypted, node.type_id, &path));
    OK(bittensor_metal_shield_transaction_type_path_cursor_next(&path, &bytes, &has_value));
    CHECK(has_value == 1u && bytes.len == 22u && memcmp(bytes.ptr, "node_subtensor_runtime", 22u) == 0);
    BittensorMetalShieldTransactionValueCursor copied = cursor;
    {
      BITTENSOR_METAL_ALIGN(8) BittensorMetalShieldTransactionValueCursor batch = cursor, skipped_cursor = cursor, single = cursor;
      BittensorMetalCursorNode nodes[1], expected_node;
      BittensorMetalBool done = 0xa5u, skipped = 0xa5u;
      size_t count = 0xa5u;
      memset(nodes, 0xa5, sizeof(nodes));
      CHECK(bittensor_metal_metadata_value_cursor_next((BittensorMetalValueCursor *)(void *)&batch, &expected_node, &has_value) == BITTENSOR_METAL_STATUS_INVALID_ARGUMENT);
      CHECK(bittensor_metal_shield_transaction_value_cursor_next_many(&batch, (BittensorMetalCursorNodeMutSlice){NULL, 0u}, &count, &done) == BITTENSOR_METAL_STATUS_INVALID_ARGUMENT);
      CHECK(count == 0xa5u && done == 0xa5u && memcmp(&batch, &cursor, sizeof(cursor)) == 0);
      CHECK(bittensor_metal_shield_transaction_value_cursor_next(&batch, (BittensorMetalCursorNode *)(void *)&batch, &has_value) == BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES);
      CHECK(memcmp(&batch, &cursor, sizeof(cursor)) == 0);
      CHECK(bittensor_metal_shield_transaction_value_cursor_next(&batch, (BittensorMetalCursorNode *)(void *)workspace, &has_value) == BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES);
      CHECK(memcmp(&batch, &cursor, sizeof(cursor)) == 0);
      OK(bittensor_metal_shield_transaction_value_cursor_next_many(&batch, (BittensorMetalCursorNodeMutSlice){nodes, 1u}, &count, &done));
      CHECK(count == 1u && done == 0u);
      OK(bittensor_metal_shield_transaction_value_cursor_next(&single, &expected_node, &has_value));
      CHECK(has_value == 1u && memcmp(nodes, &expected_node, sizeof(expected_node)) == 0);
      OK(bittensor_metal_shield_transaction_value_cursor_skip(&skipped_cursor, &skipped));
      CHECK(skipped == 1u);
    }
    OK(bittensor_metal_shield_encrypted_transaction_outer_signing_message_encode(encrypted, BITTENSOR_METAL_BUF(message), &message_len));
    CHECK(message_len == 32u);
    {
      uint8_t workspace_before[64];
      size_t untouched = SIZE_MAX;
      memcpy(workspace_before, workspace, sizeof(workspace_before));
      CHECK(bittensor_metal_shield_encrypted_transaction_outer_signing_message_encode(encrypted,
          (BittensorMetalMutSlice){workspace, sizeof(workspace_before)}, &untouched) == BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES);
      CHECK(bittensor_metal_shield_encrypted_transaction_ed25519_in_place_encode(encrypted, &ed_signature,
          (BittensorMetalMutSlice){workspace, sizeof(workspace_before)}, &untouched) == BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES);
      CHECK(untouched == SIZE_MAX && memcmp(workspace_before, workspace, sizeof(workspace_before)) == 0);
    }
    signing_input.message.len = message_len;
    switch (scheme) {
      case 0u:
        OK(bittensor_metal_crypto_ed25519_sign(&seed, signing_input.message, &ed_signature));
        OK(bittensor_metal_shield_encrypted_transaction_ed25519_in_place_encode(encrypted, &ed_signature, BITTENSOR_METAL_BUF(output), &written));
        break;
      case 1u:
        OK(bittensor_metal_crypto_sr25519_sign(&keypair, &signing_input, &entropy, &sr_signature));
        OK(bittensor_metal_shield_encrypted_transaction_sr25519_in_place_encode(encrypted, &sr_signature, BITTENSOR_METAL_BUF(output), &written));
        break;
      case 2u:
        OK(bittensor_metal_crypto_blake2_256_hash(signing_input.message, hash.bytes));
        OK(bittensor_metal_crypto_ecdsa_sign(&private_key, &hash, &signature_ecdsa));
        OK(bittensor_metal_shield_encrypted_transaction_ecdsa_in_place_encode(encrypted, &signature_ecdsa, BITTENSOR_METAL_BUF(output), &written));
        break;
    }
    CHECK(written > 1200u && written <= measurement.final_extrinsic_max);
    if (call_index == 1u) CHECK(written == (scheme == 2u ? 32895u : 32893u));
    CHECK(bittensor_metal_shield_transaction_inner_account(transaction, &returned) == BITTENSOR_METAL_STATUS_CONSUMED);
    CHECK(bittensor_metal_shield_transaction_value_cursor_next(&copied, &node, &has_value) == BITTENSOR_METAL_STATUS_CONSUMED);
    {
      BittensorMetalCursorNode staged;
      BittensorMetalBool done = 0xa5u, skipped = 0xa5u;
      size_t count = 0xa5u;
      BittensorMetalShieldTransactionValueCursor unchanged = copied;
      memset(&staged, 0xa5, sizeof(staged));
      CHECK(bittensor_metal_shield_transaction_value_cursor_next_many(&copied, (BittensorMetalCursorNodeMutSlice){&staged, 1u}, &count, &done) == BITTENSOR_METAL_STATUS_CONSUMED);
      CHECK(bittensor_metal_shield_transaction_value_cursor_skip(&copied, &skipped) == BITTENSOR_METAL_STATUS_CONSUMED);
      CHECK(count == 0xa5u && done == 0xa5u && skipped == 0xa5u && memcmp(&copied, &unchanged, sizeof(copied)) == 0);
      const uint8_t *staged_bytes = (const uint8_t *)&staged;
      for (size_t j = 0u; j < sizeof(staged); ++j) CHECK(staged_bytes[j] == 0xa5u);
    }
    BittensorMetalExtrinsicCursor extrinsic;
    BittensorMetalExtrinsicPart part;
    OK(bittensor_metal_runtime_extrinsic_cursor_init(metadata, BITTENSOR_METAL_SLICE(output, written), &extrinsic));
    size_t parts = 0u;
    BittensorMetalSlice final_call = {NULL, 0u};
    for (;;) {
      OK(bittensor_metal_runtime_extrinsic_cursor_next(&extrinsic, &part, &has_value));
      if (!has_value) break;
      ++parts;
      if (part.kind == BITTENSOR_METAL_EXTRINSIC_PART_CALL) {
        CHECK(part.encoded.len > 1100u && part.encoded.ptr[0] == shield_outer_call[0] && part.encoded.ptr[1] == shield_outer_call[1]);
        final_call = part.encoded;
      }
    }
    CHECK(parts == 16u);
    size_t expected_written = 0u;
    OK(bittensor_metal_runtime_transaction_signing_message_encode(metadata, final_call,
        outer_extension_input, BITTENSOR_METAL_SLICE(retained_shield_outer_implicit, sizeof(shield_outer_implicit)), BITTENSOR_METAL_BUF(digest), &expected_written));
    CHECK(expected_written == message_len && memcmp(digest, message, message_len) == 0);
    const BittensorMetalRuntimeTransaction outer_tx = {
        final_call, outer_extension_input,
        BITTENSOR_METAL_SLICE(retained_shield_outer_implicit, sizeof(shield_outer_implicit))};
    switch (scheme) {
      case 0u:
        OK(bittensor_metal_runtime_signed_extrinsic_ed25519_encode(metadata, &outer_tx, &account, &ed_signature,
            (BittensorMetalMutSlice){workspace, measurement.workspace}, &expected_written));
        break;
      case 1u:
        OK(bittensor_metal_runtime_signed_extrinsic_sr25519_encode(metadata, &outer_tx, &account, &sr_signature,
            (BittensorMetalMutSlice){workspace, measurement.workspace}, &expected_written));
        break;
      case 2u:
        OK(bittensor_metal_runtime_signed_extrinsic_ecdsa_encode(metadata, &outer_tx, &account, &signature_ecdsa,
            (BittensorMetalMutSlice){workspace, measurement.workspace}, &expected_written));
        break;
    }
    CHECK(expected_written == written && memcmp(output, workspace, written) == 0);
    free(workspace);
    free(signing_scratch);
    free(signing_workspace);
  }
  }
  free(scratch);
  return 0;
}
