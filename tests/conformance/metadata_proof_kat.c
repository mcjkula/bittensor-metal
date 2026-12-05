#include "c_api_kat.h"
#include "c_fixtures.h"
#include <stdlib.h>

static int proof_occurrences_kat(void);

int metadata_proof_kat(const BittensorMetalMetadata *metadata) {
  BITTENSOR_METAL_ALIGN(8) uint8_t transaction_workspace[65536], value_workspace[65536];
  uint8_t proof[16384], envelope[16384], digest[32];
  size_t scratch_size = 0u, scratch_required = 0u, written = 0u, required = 0u;
  uint32_t version = 0u, root_id = 0u;
  uint16_t prefix = 0u;
  uint8_t decimals = 0u;
  BittensorMetalH256 hash;
  BittensorMetalMetadataProofTransaction *transaction = NULL;
  BittensorMetalMetadataProofValueCursor *value = NULL;
  BittensorMetalMetadataProofTransactionExtrinsicMetadata extrinsic;
  BittensorMetalMetadataProofTransactionExtensionCursor extensions;
  BittensorMetalMetadataProofTransactionExtension extension;
  BITTENSOR_METAL_ALIGN(8) BittensorMetalValueCursor cursor;
  BittensorMetalTypePathCursor path;
  BittensorMetalCursorNode node;
  BittensorMetalSlice bytes;
  BittensorMetalBool has_value = 0u;
  const BittensorMetalMetadataCall call = {BITTENSOR_METAL_LIT("System"), BITTENSOR_METAL_LIT("remark")};
  const BittensorMetalMetadataProofInput proof_input = {
      INPUT(metadata_call), INPUT(metadata_extension), INPUT(metadata_implicit),
      9u, BITTENSOR_METAL_LIT("TAO")};

  OK(bittensor_metal_metadata_proof_encode_scratch_size(metadata, &scratch_size));
  CHECK(scratch_size == 75430u);
  uint8_t *scratch = malloc(scratch_size);
  CHECK(scratch != NULL);
  scratch_required = 0xa5u;
  CHECK(bittensor_metal_metadata_proof_encode(metadata, &proof_input,
      (BittensorMetalScratch){NULL, 0u}, &scratch_required,
      (BittensorMetalMutSlice){NULL, 0u}, &written, digest) == BITTENSOR_METAL_STATUS_INSUFFICIENT_SCRATCH);
  CHECK(scratch_required == scratch_size && written == METADATA_PROOF_BYTES);
  CHECK(bittensor_metal_metadata_proof_encode(metadata, &proof_input,
      (BittensorMetalScratch){scratch, scratch_size}, &scratch_required,
      (BittensorMetalMutSlice){NULL, 0u}, &written, digest) == BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL);
  CHECK(written == METADATA_PROOF_BYTES);
  const uint8_t invalid_symbol[] = {0xffu};
  const BittensorMetalMetadataProofInput invalid_proof_input = {
      INPUT(metadata_call), INPUT(metadata_extension), INPUT(metadata_implicit),
      9u, INPUT(invalid_symbol)};
  for (unsigned full = 0u; full < 2u; ++full) {
    memset(scratch, 0xa5, scratch_size);
    memset(proof, 0xa5, sizeof(proof));
    memset(digest, 0xa5, sizeof(digest));
    scratch_required = 0xa5u;
    written = 0xa5u;
    CHECK(bittensor_metal_metadata_proof_encode(metadata, &invalid_proof_input,
        (BittensorMetalScratch){full ? scratch : NULL, full ? scratch_size : 0u}, &scratch_required,
        (BittensorMetalMutSlice){full ? proof : NULL, full ? sizeof(proof) : 0u}, &written, digest) == BITTENSOR_METAL_STATUS_INVALID_ARGUMENT);
    CHECK(scratch_required == 0xa5u && written == 0xa5u);
    for (size_t i = 0u; i < scratch_size; ++i) CHECK(scratch[i] == 0xa5u);
    for (size_t i = 0u; i < sizeof(proof); ++i) CHECK(proof[i] == 0xa5u);
    for (size_t i = 0u; i < sizeof(digest); ++i) CHECK(digest[i] == 0xa5u);
  }
  CHECK(bittensor_metal_metadata_proof_encode(metadata, &proof_input,
      (BittensorMetalScratch){scratch, scratch_size}, &scratch_required,
      (BittensorMetalMutSlice){scratch, scratch_size}, &written, digest) == BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES);
  CHECK(scratch_required == 0xa5u && written == 0xa5u);
  for (size_t i = 0u; i < scratch_size; ++i) CHECK(scratch[i] == 0xa5u);
  for (size_t i = 0u; i < sizeof(digest); ++i) CHECK(digest[i] == 0xa5u);
  OK(bittensor_metal_metadata_hash(metadata, 9u, BITTENSOR_METAL_LIT("TAO"),
      (BittensorMetalScratch){scratch, scratch_size}, digest));
  CHECK(memcmp(digest, metadata_digest, 32u) == 0);
  OK(bittensor_metal_metadata_proof_encode(metadata, &proof_input,
      (BittensorMetalScratch){scratch, scratch_size}, &scratch_required,
      BITTENSOR_METAL_BUF(proof), &written, digest));
  CHECK(scratch_required == scratch_size && written == METADATA_PROOF_BYTES && memcmp(digest, metadata_digest, 32u) == 0);
  OK(bittensor_metal_crypto_sha2_256_hash(BITTENSOR_METAL_SLICE(proof, written), hash.bytes));
  CHECK(memcmp(hash.bytes, metadata_proof_sha256, 32u) == 0);
  CHECK(bittensor_metal_metadata_proof_transaction_workspace_align() == sizeof(size_t));
  OK(bittensor_metal_metadata_proof_transaction_init(BITTENSOR_METAL_SLICE(proof, written), INPUT(metadata_call),
      INPUT(metadata_extension), INPUT(metadata_implicit), BITTENSOR_METAL_BUF(transaction_workspace), &required, &transaction));
  CHECK(required <= sizeof(transaction_workspace));
  OK(bittensor_metal_metadata_proof_transaction_digest(transaction, &hash));
  CHECK(memcmp(hash.bytes, metadata_digest, 32u) == 0);
  OK(bittensor_metal_metadata_proof_transaction_spec_name(transaction, &bytes));
  CHECK(bytes.len == 14u && memcmp(bytes.ptr, "node-subtensor", 14u) == 0);
  OK(bittensor_metal_metadata_proof_transaction_spec_version(transaction, &version));
  CHECK(version == 499u);
  OK(bittensor_metal_metadata_proof_transaction_base58_prefix(transaction, &prefix));
  CHECK(prefix == 42u);
  OK(bittensor_metal_metadata_proof_transaction_decimals(transaction, &decimals));
  CHECK(decimals == 9u);
  OK(bittensor_metal_metadata_proof_transaction_token_symbol(transaction, &bytes));
  CHECK(bytes.len == 3u && memcmp(bytes.ptr, "TAO", 3u) == 0);
  OK(bittensor_metal_metadata_proof_transaction_call(transaction, &bytes));
  CHECK(bytes.len == sizeof(metadata_call) && memcmp(bytes.ptr, metadata_call, bytes.len) == 0);
  OK(bittensor_metal_metadata_proof_transaction_extension(transaction, &bytes));
  CHECK(bytes.len == sizeof(metadata_extension) && memcmp(bytes.ptr, metadata_extension, bytes.len) == 0);
  OK(bittensor_metal_metadata_proof_transaction_implicit(transaction, &bytes));
  CHECK(bytes.len == sizeof(metadata_implicit) && memcmp(bytes.ptr, metadata_implicit, bytes.len) == 0);
  OK(bittensor_metal_metadata_proof_transaction_extrinsic_metadata(transaction, &extrinsic));
  CHECK(extrinsic.version == 4u && extrinsic.extension_count == 13u);
  OK(bittensor_metal_metadata_proof_transaction_value_cursor_call_init(transaction, &cursor));
  OK(bittensor_metal_metadata_value_cursor_next(&cursor, &node, &has_value));
  CHECK(has_value == 1u && node.type_id == extrinsic.call_type_id && node.variant_name.len == 6u && memcmp(node.variant_name.ptr, "System", 6u) == 0);
  OK(bittensor_metal_metadata_proof_transaction_type_path_cursor_type_init(transaction, extrinsic.call_type_id, &path));
  OK(bittensor_metal_metadata_type_path_cursor_next(&path, &bytes, &has_value));
  CHECK(has_value == 1u && bytes.len == 22u && memcmp(bytes.ptr, "node_subtensor_runtime", 22u) == 0);
  OK(bittensor_metal_metadata_proof_transaction_extension_cursor_init(transaction, &extensions));
  size_t extension_bytes = 0u, implicit_bytes = 0u, count = 0u;
  for (;;) {
    OK(bittensor_metal_metadata_proof_transaction_extension_cursor_next(&extensions, &extension, &has_value));
    if (!has_value) break;
    CHECK(extension.identifier.len != 0u);
    OK(bittensor_metal_metadata_proof_transaction_value_cursor_extension_init(transaction, count, &cursor));
    OK(bittensor_metal_metadata_value_cursor_next(&cursor, &node, &has_value));
    CHECK(has_value == 1u && node.type_id == extension.extension_type_id);
    OK(bittensor_metal_metadata_proof_transaction_value_cursor_implicit_init(transaction, count, &cursor));
    OK(bittensor_metal_metadata_value_cursor_next(&cursor, &node, &has_value));
    CHECK(has_value == 1u && node.type_id == extension.implicit_type_id);
    CHECK(memcmp(extension.extension.ptr, metadata_extension + extension_bytes, extension.extension.len) == 0);
    CHECK(memcmp(extension.implicit.ptr, metadata_implicit + implicit_bytes, extension.implicit.len) == 0);
    extension_bytes += extension.extension.len;
    implicit_bytes += extension.implicit.len;
    ++count;
  }
  CHECK(count == extrinsic.extension_count && extension_bytes == sizeof(metadata_extension) && implicit_bytes == sizeof(metadata_implicit));
  OK(bittensor_metal_metadata_proof_transaction_init(INPUT(proof_transaction_proof), INPUT(proof_transaction_call),
      INPUT(proof_transaction_extension), INPUT(proof_transaction_implicit), BITTENSOR_METAL_BUF(transaction_workspace), &required, &transaction));
  OK(bittensor_metal_metadata_proof_transaction_digest(transaction, &hash));
  CHECK(memcmp(hash.bytes, proof_transaction_digest, 32u) == 0);

  OK(bittensor_metal_metadata_call_type_id(metadata, &call, &root_id));
  {
    const BittensorMetalMetadataProofTypeInput value_input = {
        root_id, INPUT(metadata_call), 9u, BITTENSOR_METAL_LIT("TAO")};
    OK(bittensor_metal_metadata_proof_value_encode(metadata, &value_input,
        (BittensorMetalScratch){scratch, scratch_size}, &scratch_required, BITTENSOR_METAL_BUF(envelope), &written, digest));
  }
  CHECK(memcmp(digest, metadata_digest, 32u) == 0);
  CHECK(bittensor_metal_metadata_proof_value_workspace_align() == sizeof(size_t));
  uint8_t value_encoded[sizeof(metadata_call) + 32u];
  memset(value_encoded, 0xa5, sizeof(value_encoded));
  memcpy(value_encoded, metadata_call, sizeof(metadata_call));
  OK(bittensor_metal_metadata_proof_value_init(BITTENSOR_METAL_SLICE(envelope, written),
      BITTENSOR_METAL_SLICE(value_encoded, sizeof(metadata_call)),
      BITTENSOR_METAL_BUF(value_workspace), &required, &value));
  CHECK(required <= sizeof(value_workspace));
  uint8_t *const retained_backings[] = {envelope, value_encoded, value_workspace};
  for (size_t i = 0u; i < sizeof(retained_backings) / sizeof(retained_backings[0]); ++i) {
    uint8_t before[32];
    memcpy(before, retained_backings[i], sizeof(before));
    CHECK(bittensor_metal_metadata_proof_value_digest(value,
        (BittensorMetalH256 *)(void *)retained_backings[i]) == BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES);
    CHECK(memcmp(before, retained_backings[i], sizeof(before)) == 0);
  }
  memset(&hash, 0xa5, sizeof(hash));
  const BittensorMetalH256 unchanged_hash = hash;
  CHECK(bittensor_metal_metadata_proof_transaction_digest((const BittensorMetalMetadataProofTransaction *)value, &hash) == BITTENSOR_METAL_STATUS_INVALID_ARGUMENT);
  CHECK(memcmp(hash.bytes, unchanged_hash.bytes, sizeof(hash.bytes)) == 0);
  CHECK(bittensor_metal_metadata_proof_value_digest((const BittensorMetalMetadataProofValueCursor *)transaction, &hash) == BITTENSOR_METAL_STATUS_INVALID_ARGUMENT);
  CHECK(memcmp(hash.bytes, unchanged_hash.bytes, sizeof(hash.bytes)) == 0);
  OK(bittensor_metal_metadata_proof_value_digest(value, &hash));
  CHECK(memcmp(hash.bytes, metadata_digest, 32u) == 0);
  OK(bittensor_metal_metadata_proof_value_spec_name(value, &bytes));
  CHECK(bytes.len == 14u && memcmp(bytes.ptr, "node-subtensor", 14u) == 0);
  OK(bittensor_metal_metadata_proof_value_spec_version(value, &version));
  CHECK(version == 499u);
  OK(bittensor_metal_metadata_proof_value_base58_prefix(value, &prefix));
  CHECK(prefix == 42u);
  OK(bittensor_metal_metadata_proof_value_decimals(value, &decimals));
  CHECK(decimals == 9u);
  OK(bittensor_metal_metadata_proof_value_token_symbol(value, &bytes));
  CHECK(bytes.len == 3u && memcmp(bytes.ptr, "TAO", 3u) == 0);
  OK(bittensor_metal_metadata_proof_value_encoded(value, &bytes));
  CHECK(bytes.len == sizeof(metadata_call) && memcmp(bytes.ptr, metadata_call, bytes.len) == 0);
  OK(bittensor_metal_metadata_proof_value_root_per_id(value, &root_id));
  CHECK(root_id == 47u);
  OK(bittensor_metal_metadata_proof_value_cursor_init(value, &cursor));
  const BittensorMetalValueCursor unchanged_cursor = cursor;
  has_value = 0xa5u;
  CHECK(bittensor_metal_metadata_value_cursor_next(&cursor,
      (BittensorMetalCursorNode *)(void *)&cursor, &has_value) == BITTENSOR_METAL_STATUS_OVERLAPPING_RANGES);
  CHECK(has_value == 0xa5u && memcmp(&cursor, &unchanged_cursor, sizeof(cursor)) == 0);
  OK(bittensor_metal_metadata_value_cursor_next(&cursor, &node, &has_value));
  CHECK(has_value == 1u && node.type_id == root_id && node.variant_name.len == 6u && memcmp(node.variant_name.ptr, "System", 6u) == 0);
  OK(bittensor_metal_metadata_proof_value_root_path_cursor_init(value, &path));
  OK(bittensor_metal_metadata_type_path_cursor_next(&path, &bytes, &has_value));
  CHECK(has_value == 1u && bytes.len == 22u && memcmp(bytes.ptr, "node_subtensor_runtime", 22u) == 0);
  OK(bittensor_metal_metadata_proof_value_type_path_cursor_type_init(value, root_id, &path));
  OK(bittensor_metal_metadata_type_path_cursor_next(&path, &bytes, &has_value));
  CHECK(has_value == 1u && bytes.len == 22u && memcmp(bytes.ptr, "node_subtensor_runtime", 22u) == 0);
  free(scratch);
  return proof_occurrences_kat();
}

static int proof_occurrences_kat(void) {
  size_t required = 0u;
  const BittensorMetalMetadata *legacy = NULL;
  CHECK(bittensor_metal_metadata_init(INPUT(occurrence_metadata_v15),
      (BittensorMetalMutSlice){NULL, 0u}, &required, &legacy) == BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE);
  uint8_t *metadata_workspace = malloc(required);
  CHECK(metadata_workspace != NULL);
  OK(bittensor_metal_metadata_init(INPUT(occurrence_metadata_v15),
      (BittensorMetalMutSlice){metadata_workspace, required}, &required, &legacy));
  const BittensorMetalMetadata *spec452 = NULL;
  CHECK(bittensor_metal_metadata_init(INPUT(bit_metadata_v16),
      (BittensorMetalMutSlice){NULL, 0u}, &required, &spec452) == BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE);
  uint8_t *spec452_workspace = malloc(required);
  CHECK(spec452_workspace != NULL);
  OK(bittensor_metal_metadata_init(INPUT(bit_metadata_v16),
      (BittensorMetalMutSlice){spec452_workspace, required}, &required, &spec452));
  for (unsigned cohort = 0u; cohort < 2u; ++cohort) {
    const BittensorMetalMetadata *context = cohort == 0u ? legacy : spec452;
    const BittensorMetalSlice extension = cohort == 0u ? INPUT(occurrence_extension_0) : INPUT(occurrence_extension_1);
    const BittensorMetalSlice implicit = cohort == 0u ? INPUT(occurrence_implicit_0) : INPUT(occurrence_implicit_1);
    const uint8_t *expected_digest = cohort == 0u ? occurrence_digest_0 : occurrence_digest_1;
    size_t scratch_size = 0u, scratch_required = 0u;
    OK(bittensor_metal_metadata_proof_encode_scratch_size(context, &scratch_size));
    uint8_t *scratch = malloc(scratch_size);
    CHECK(scratch != NULL);
    for (size_t index = 0u; index < sizeof(proof_occurrence_fixtures) / sizeof(proof_occurrence_fixtures[0]); ++index) {
      const ProofOccurrenceFixture *fixture = &proof_occurrence_fixtures[index];
      if (fixture->version != (cohort == 0u ? 15u : 16u)) continue;
      uint8_t encoded[512], proof[8192], digest[32], proof_hash[32];
      size_t encoded_len = 0u, proof_len = 0u, consumed = 0u;
      BittensorMetalValueCursor cursor;
      BittensorMetalCursorNode node;
      BittensorMetalBool has_value;
      OK(bittensor_metal_metadata_value_cursor_call_init(context, fixture->call, &cursor));
      OK(bittensor_metal_metadata_value_cursor_next(&cursor, &node, &has_value));
      CHECK(has_value == 1u);
      const uint32_t root_type = node.type_id;
      consumed += node.encoded.len;
      for (;;) {
        OK(bittensor_metal_metadata_value_cursor_next(&cursor, &node, &has_value));
        if (!has_value) break;
        consumed += node.encoded.len;
      }
      CHECK(consumed == fixture->call.len);
      BittensorMetalValueEncoderCursor encoder;
      OK(bittensor_metal_metadata_value_encoder_cursor_type_init(context, root_type, BITTENSOR_METAL_BUF(encoded), &encoder));
      OK(bittensor_metal_metadata_value_encoder_cursor_encoded_push(&encoder, fixture->call, &encoded_len));
      OK(bittensor_metal_metadata_value_encode(&encoder, &encoded_len, NULL));
      CHECK(encoded_len == fixture->call.len && memcmp(encoded, fixture->call.ptr, encoded_len) == 0);
      const BittensorMetalMetadataProofInput occ_input = {
          BITTENSOR_METAL_SLICE(encoded, encoded_len), extension, implicit, 9u, BITTENSOR_METAL_LIT("TAO")};
      OK(bittensor_metal_metadata_proof_encode(context, &occ_input,
          (BittensorMetalScratch){scratch, scratch_size}, &scratch_required,
          BITTENSOR_METAL_BUF(proof), &proof_len, digest));
      CHECK(proof_len == fixture->proof_bytes && memcmp(digest, expected_digest, 32u) == 0);
      OK(bittensor_metal_crypto_sha2_256_hash(BITTENSOR_METAL_SLICE(proof, proof_len), proof_hash));
      CHECK(memcmp(proof_hash, fixture->proof_sha256, 32u) == 0);
      BittensorMetalMetadataProofTransaction *transaction = NULL;
      CHECK(bittensor_metal_metadata_proof_transaction_init(BITTENSOR_METAL_SLICE(proof, proof_len), fixture->call, extension, implicit,
          (BittensorMetalMutSlice){NULL, 0u}, &required, &transaction) == BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE);
      uint8_t *workspace = malloc(required);
      CHECK(workspace != NULL);
      const size_t workspace_len = required;
      OK(bittensor_metal_metadata_proof_transaction_init(BITTENSOR_METAL_SLICE(proof, proof_len), fixture->call, extension, implicit,
          (BittensorMetalMutSlice){workspace, workspace_len}, &required, &transaction));
      OK(bittensor_metal_metadata_proof_transaction_value_cursor_call_init(transaction, &cursor));
      consumed = 0u;
      for (;;) {
        OK(bittensor_metal_metadata_value_cursor_next(&cursor, &node, &has_value));
        if (!has_value) break;
        consumed += node.encoded.len;
      }
      CHECK(consumed == fixture->call.len);
      transaction = NULL;
      encoded[encoded_len] = 0u;
      CHECK(bittensor_metal_metadata_proof_transaction_init(BITTENSOR_METAL_SLICE(proof, proof_len),
          BITTENSOR_METAL_SLICE(encoded, encoded_len + 1u), extension, implicit,
          (BittensorMetalMutSlice){workspace, workspace_len}, &required, &transaction) != BITTENSOR_METAL_STATUS_OK);
      CHECK(transaction == NULL);
      proof[proof_len - 1u] ^= 1u;
      CHECK(bittensor_metal_metadata_proof_transaction_init(BITTENSOR_METAL_SLICE(proof, proof_len), fixture->call, extension, implicit,
          (BittensorMetalMutSlice){workspace, workspace_len}, &required, &transaction) == BITTENSOR_METAL_STATUS_METADATA_HASH_MISMATCH);
      CHECK(transaction == NULL);
      proof[proof_len - 1u] ^= 1u;
      if (strcmp(fixture->pallet, "System") == 0 && strcmp(fixture->name, "set_storage") == 0) {
        const uint8_t nonempty[] = {0u, 4u, 4u, 0u, 0u};
        CHECK(bittensor_metal_metadata_proof_transaction_init(BITTENSOR_METAL_SLICE(proof, proof_len), INPUT(nonempty), extension, implicit,
            (BittensorMetalMutSlice){workspace, workspace_len}, &required, &transaction) == BITTENSOR_METAL_STATUS_METADATA_PROOF_INCOMPLETE);
        const BittensorMetalMetadataCall call = {BITTENSOR_METAL_LIT("System"), BITTENSOR_METAL_LIT("set_storage")};
        OK(bittensor_metal_metadata_value_encoder_cursor_call_init(context, &call, BITTENSOR_METAL_BUF(encoded), &encoder));
        OK(bittensor_metal_metadata_value_encoder_cursor_sequence_push(&encoder, 0u, &encoded_len));
        OK(bittensor_metal_metadata_value_encode(&encoder, &encoded_len, NULL));
        CHECK(encoded_len == 3u && memcmp(encoded, fixture->call.ptr, 3u) == 0);
        const size_t truncations[] = {0u, 1u, 5u, proof_len / 2u, proof_len - 1u};
        for (size_t i = 0u; i < sizeof(truncations) / sizeof(truncations[0]); ++i) {
          CHECK(bittensor_metal_metadata_proof_transaction_init(BITTENSOR_METAL_SLICE(proof, truncations[i]), fixture->call, extension, implicit,
              (BittensorMetalMutSlice){workspace, workspace_len}, &required, &transaction) != BITTENSOR_METAL_STATUS_OK);
          CHECK(transaction == NULL);
        }
      }
      free(workspace);
    }
    const uint8_t nearby[][7] = {{0u, 0u, 4u, 0xaau}, {0u, 4u, 4u, 0u, 0u}, {0u, 4u, 4u, 4u, 0xaau, 4u, 0xbbu}};
    const size_t nearby_lengths[] = {4u, 5u, 7u};
    for (size_t i = 0u; i < sizeof(nearby_lengths) / sizeof(nearby_lengths[0]); ++i) {
      uint8_t proof[8192], digest[32];
      size_t proof_len = 0u;
      const BittensorMetalSlice call = BITTENSOR_METAL_SLICE(nearby[i], nearby_lengths[i]);
      const BittensorMetalMetadataProofInput nearby_input = {
          call, extension, implicit, 9u, BITTENSOR_METAL_LIT("TAO")};
      OK(bittensor_metal_metadata_proof_encode(context, &nearby_input,
          (BittensorMetalScratch){scratch, scratch_size}, &scratch_required, BITTENSOR_METAL_BUF(proof), &proof_len, digest));
      CHECK(memcmp(digest, expected_digest, 32u) == 0);
      BittensorMetalMetadataProofTransaction *transaction = NULL;
      CHECK(bittensor_metal_metadata_proof_transaction_init(BITTENSOR_METAL_SLICE(proof, proof_len), call, extension, implicit,
          (BittensorMetalMutSlice){NULL, 0u}, &required, &transaction) == BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE);
      uint8_t *workspace = malloc(required);
      CHECK(workspace != NULL);
      OK(bittensor_metal_metadata_proof_transaction_init(BITTENSOR_METAL_SLICE(proof, proof_len), call, extension, implicit,
          (BittensorMetalMutSlice){workspace, required}, &required, &transaction));
      BittensorMetalValueCursor cursor;
      BittensorMetalCursorNode node;
      BittensorMetalBool has;
      size_t consumed = 0u;
      OK(bittensor_metal_metadata_proof_transaction_value_cursor_call_init(transaction, &cursor));
      for (;;) {
        OK(bittensor_metal_metadata_value_cursor_next(&cursor, &node, &has));
        if (!has) break;
        consumed += node.encoded.len;
      }
      CHECK(consumed == call.len);
      free(workspace);
    }
    free(scratch);
  }
  free(spec452_workspace);
  free(metadata_workspace);
  const uint32_t counts[] = {0u, 1u, 2u, 63u, 64u, 16383u, 16384u, UINT32_MAX};
  BittensorMetalSubtensorSigningTransactionMeasurement first = {0};
  size_t first_proof_workspace = 0u;
  for (size_t i = 0u; i < sizeof(counts) / sizeof(counts[0]); ++i) {
    uint8_t call[7] = {0u, 0u};
    size_t prefix = 0u;
    OK(bittensor_metal_scale_compact_u64_encode(counts[i], (BittensorMetalMutSlice){call + 2u, sizeof(call) - 2u}, &prefix));
    const BittensorMetalSlice encoded = BITTENSOR_METAL_SLICE(call, prefix + 2u);
    BittensorMetalMetadataProofTransaction *transaction = NULL;
    CHECK(bittensor_metal_metadata_proof_transaction_init(INPUT(occurrence_zero_proof), encoded,
        INPUT(occurrence_zero_extension), INPUT(occurrence_zero_implicit),
        (BittensorMetalMutSlice){NULL, 0u}, &required, &transaction) == BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE);
    if (i == 0u) first_proof_workspace = required;
    CHECK(required == first_proof_workspace);
    uint8_t *workspace = malloc(required);
    CHECK(workspace != NULL);
    OK(bittensor_metal_metadata_proof_transaction_init(INPUT(occurrence_zero_proof), encoded,
        INPUT(occurrence_zero_extension), INPUT(occurrence_zero_implicit),
        (BittensorMetalMutSlice){workspace, required}, &required, &transaction));
    BittensorMetalValueCursor cursor;
    BittensorMetalCursorNode node;
    BittensorMetalBool has;
    OK(bittensor_metal_metadata_proof_transaction_value_cursor_call_init(transaction, &cursor));
    for (unsigned level = 0u; level < 3u; ++level) {
      OK(bittensor_metal_metadata_value_cursor_next(&cursor, &node, &has));
      CHECK(has && node.depth == level);
    }
    CHECK(node.value.kind == BITTENSOR_METAL_VALUE_KIND_SEQUENCE && node.value.child_count == counts[i]);
    if (counts[i] <= 2u) {
      BittensorMetalValueCursor elements = cursor;
      for (uint32_t element = 0u; element < counts[i]; ++element) {
        OK(bittensor_metal_metadata_value_cursor_next(&elements, &node, &has));
        CHECK(has && node.depth == 3u && node.encoded.len == 0u && node.value.child_count == 0u);
        BittensorMetalTypePathCursor path;
        BittensorMetalSlice segment;
        OK(bittensor_metal_metadata_proof_transaction_type_path_cursor_type_init(transaction, node.type_id, &path));
        OK(bittensor_metal_metadata_type_path_cursor_next(&path, &segment, &has));
        CHECK(!has);
      }
      OK(bittensor_metal_metadata_value_cursor_next(&elements, &node, &has));
      CHECK(!has);
    }
    OK(bittensor_metal_metadata_value_cursor_skip(&cursor, &has));
    OK(bittensor_metal_metadata_value_cursor_next(&cursor, &node, &has));
    CHECK(!has);
    const BittensorMetalAccountId32 account = {{1u}};
    const BittensorMetalSubtensorSigningTransactionInput signing_input = {
        account,
        INPUT(occurrence_zero_header),
        (BittensorMetalSliceSlice){header_state_nodes, sizeof(header_state_nodes) / sizeof(header_state_nodes[0])},
        (BittensorMetalSubtensorCallPreimageInputSlice){NULL, 0u}};
    BittensorMetalSubtensorSigningTransactionMeasurement measurement;
    BittensorMetalSubtensorSigningTransaction *signing = NULL;
    CHECK(bittensor_metal_subtensor_signing_transaction_init(transaction, &signing_input,
        (BittensorMetalScratch){NULL, 0u},
        (BittensorMetalMutSlice){NULL, 0u}, &measurement, &signing) == BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE);
    if (i == 0u) first = measurement;
    CHECK(measurement.workspace == first.workspace && measurement.scratch == first.scratch);
    uint8_t *signing_workspace = malloc(measurement.workspace), *scratch = malloc(measurement.scratch);
    CHECK(signing_workspace != NULL && scratch != NULL);
    OK(bittensor_metal_subtensor_signing_transaction_init(transaction, &signing_input,
        (BittensorMetalScratch){scratch, measurement.scratch},
        (BittensorMetalMutSlice){signing_workspace, measurement.workspace}, &measurement, &signing));
    uint8_t message[256];
    size_t message_len = 0u;
    OK(bittensor_metal_subtensor_signing_transaction_signing_message_encode(signing, BITTENSOR_METAL_BUF(message), &message_len));
    CHECK(message_len >= encoded.len && memcmp(message, encoded.ptr, encoded.len) == 0);
    free(scratch);
    free(signing_workspace);
    free(workspace);
  }
  return 0;
}
