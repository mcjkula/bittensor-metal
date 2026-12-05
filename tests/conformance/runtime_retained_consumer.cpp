#include "c_api_kat.h"
extern "C" {
#include "c_fixtures.h"
}
#include <vector>
#include <algorithm>
#include "bit_sequence_kat.h"

template <auto next, auto next_many, typename Cursor>
static int bit_cursor_check(Cursor *cursor,
    const BitSequenceFixture *row, BittensorMetalSlice encoded,
    BittensorMetalCursorNode *snapshot = nullptr) {
  Cursor copied = *cursor;
  BittensorMetalCursorNode node;
  BittensorMetalBool present = 0;
  size_t found = 0;
  do {
    OK(next(cursor, &node, &present));
    if (present != 0 && node.value.kind == BITTENSOR_METAL_VALUE_KIND_BIT_SEQUENCE) {
      if (snapshot != nullptr) *snapshot = node;
      const int result = bit_sequence_node_check(row, &node, encoded);
      if (result != 0) return result;
      ++found;
    }
  } while (present != 0);
  CHECK(found == 1);
  found = 0;
  BittensorMetalCursorNode nodes[4];
  BittensorMetalBool done = 0;
  do {
    size_t written = 0;
    OK(next_many(&copied,
        BittensorMetalCursorNodeMutSlice{nodes, 4}, &written, &done));
    for (size_t i = 0; i < written; ++i) if (nodes[i].value.kind == BITTENSOR_METAL_VALUE_KIND_BIT_SEQUENCE) {
      const int result = bit_sequence_node_check(row, &nodes[i], encoded);
      if (result != 0) return result;
      ++found;
    }
  } while (done == 0);
  CHECK(found == 1);
  return 0;
}

static int bit_sequence_retained() {
  BittensorMetalEd25519Seed seed;
  memset(seed.bytes, 0x21, sizeof(seed.bytes));
  BittensorMetalEd25519PublicKey public_key;
  BittensorMetalAccountId32 account;
  OK(bittensor_metal_crypto_ed25519_public_key_derive(&seed, &public_key));
  memcpy(account.bytes, public_key.bytes, sizeof(account.bytes));
  size_t preimages_checked = 0, shield_checked = 0;
  for (const BitMetadataFixture &fixture : bit_metadata_fixtures) {
    std::vector<uint8_t> metadata_source(fixture.metadata_len);
    bit_metadata_copy(&fixture, metadata_source.data());
    const BittensorMetalSlice encoded_metadata{metadata_source.data(), metadata_source.size()};
    const BitSequenceFixture &row = bit_sequence_fixtures[fixture.vector_index];
    std::vector<uint8_t> preimage{fixture.call_prefix[0], fixture.call_prefix[1]};
    preimage.insert(preimage.end(), row.encoded.ptr, row.encoded.ptr + row.encoded.len);
    const BittensorMetalSlice encoded_preimage{preimage.data(), preimage.size()};
    const BittensorMetalSlice bit_value{preimage.data() + 2, row.encoded.len};
    uint8_t new_hash[32];
    OK(bittensor_metal_crypto_blake2_256_hash(encoded_preimage, new_hash));
    CHECK(memcmp(new_hash, preimage_hash, sizeof(new_hash)) != 0);
    const BittensorMetalMetadata *metadata = nullptr;
    size_t required = 0;
    CHECK(bittensor_metal_metadata_init(encoded_metadata, BittensorMetalMutSlice{nullptr, 0},
        &required, &metadata) == BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE);
    std::vector<uint8_t> metadata_workspace(required);
    OK(bittensor_metal_metadata_init(encoded_metadata,
        BittensorMetalMutSlice{metadata_workspace.data(), metadata_workspace.size()}, &required, &metadata));
    size_t scratch_size = 0;
    OK(bittensor_metal_metadata_proof_encode_scratch_size(metadata, &scratch_size));
    std::vector<uint8_t> proof_scratch_bytes(scratch_size);
    const BittensorMetalScratch proof_scratch{proof_scratch_bytes.data(), proof_scratch_bytes.size()};
    std::vector<uint8_t> outer_extension(shield_outer_extension, shield_outer_extension + sizeof(shield_outer_extension));
    std::vector<uint8_t> outer_implicit(shield_outer_implicit, shield_outer_implicit + sizeof(shield_outer_implicit));
    memcpy(outer_implicit.data() + outer_implicit.size() - sizeof(fixture.digest), fixture.digest, sizeof(fixture.digest));
    outer_extension.insert(outer_extension.end(), row.encoded.ptr, row.encoded.ptr + row.encoded.len);
    outer_implicit.insert(outer_implicit.end(), row.encoded.ptr, row.encoded.ptr + row.encoded.len);
    for (const PreimageRootFixture &root : preimage_root_fixtures) {
      std::vector<uint8_t> call(root.call.ptr, root.call.ptr + root.call.len);
      auto match = std::search(call.begin(), call.end(), preimage_hash, preimage_hash + sizeof(preimage_hash));
      CHECK(match != call.end());
      std::copy(new_hash, new_hash + sizeof(new_hash), match);
      CHECK(std::search(call.begin(), call.end(), preimage_hash, preimage_hash + sizeof(preimage_hash)) == call.end());
      const BittensorMetalSlice encoded_call{call.data(), call.size()};
      uint8_t proof[32768], digest[32];
      size_t proof_len = 0;
      const BittensorMetalShieldProofInput shield_proof_input{
          encoded_call, fixture.extension, fixture.implicit,
          BittensorMetalSlice{outer_extension.data(), outer_extension.size()},
          BittensorMetalSlice{outer_implicit.data(), outer_implicit.size()},
          9, BITTENSOR_METAL_LIT("TAO")};
      OK(bittensor_metal_shield_proof_encode(metadata, &shield_proof_input,
          proof_scratch, &required, BITTENSOR_METAL_BUF(proof), &proof_len, digest));
      CHECK(memcmp(digest, fixture.digest, sizeof(digest)) == 0);
      BittensorMetalMetadataProofTransaction *transaction = nullptr;
      CHECK(bittensor_metal_metadata_proof_transaction_init(BITTENSOR_METAL_SLICE(proof, proof_len),
          encoded_call, fixture.extension, fixture.implicit, BittensorMetalMutSlice{nullptr, 0},
          &required, &transaction) == BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE);
      std::vector<uint8_t> transaction_workspace(required);
      OK(bittensor_metal_metadata_proof_transaction_init(BITTENSOR_METAL_SLICE(proof, proof_len),
          encoded_call, fixture.extension, fixture.implicit,
          BittensorMetalMutSlice{transaction_workspace.data(), transaction_workspace.size()}, &required, &transaction));
      const BittensorMetalSubtensorCallPreimageInput input{fixture.value_proof, encoded_preimage};
      const BittensorMetalSubtensorCallPreimageInputSlice inputs{&input, 1};
      const BittensorMetalSliceSlice header_nodes{header_state_nodes, sizeof(header_state_nodes) / sizeof(header_state_nodes[0])};
      const BittensorMetalSubtensorSigningTransactionInput signing_input{
          account, INPUT(header_encoded_header), header_nodes, inputs};
      BittensorMetalSubtensorSigningTransaction *signing = nullptr;
      BittensorMetalSubtensorSigningTransactionMeasurement measured;
      CHECK(bittensor_metal_subtensor_signing_transaction_init(transaction, &signing_input,
          BittensorMetalScratch{nullptr, 0}, BittensorMetalMutSlice{nullptr, 0},
          &measured, nullptr) == BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE);
      std::vector<uint8_t> signing_workspace(measured.workspace), signing_scratch(measured.scratch);
      const BittensorMetalScratch transient{signing_scratch.data(), signing_scratch.size()};
      OK(bittensor_metal_subtensor_signing_transaction_init(transaction, &signing_input,
          transient, BittensorMetalMutSlice{signing_workspace.data(), signing_workspace.size()},
          &measured, &signing));
      BittensorMetalSubtensorCallPreimageCursor relations;
      BittensorMetalSubtensorCallPreimageRelation relation;
      BittensorMetalSubtensorCallPreimageView view;
      BittensorMetalBool present = 0;
      OK(bittensor_metal_subtensor_signing_transaction_call_preimage_cursor_init(signing, &relations));
      BittensorMetalSubtensorCallPreimageCursor relations_copy = relations;
      OK(bittensor_metal_subtensor_call_preimage_cursor_next(&relations, &relation, &present));
      CHECK(present == BITTENSOR_METAL_TRUE);
      OK(bittensor_metal_subtensor_call_preimage_relation_view(&relation, &view));
      CHECK(view.has_preimage == BITTENSOR_METAL_TRUE);
      CHECK(view.containing_call.len == encoded_call.len && memcmp(view.containing_call.ptr, encoded_call.ptr, encoded_call.len) == 0);
      CHECK(memcmp(view.call_hash.bytes, new_hash, sizeof(new_hash)) == 0);
      const BittensorMetalSubtensorCallPreimageRelation saved_relation = relation;
      BittensorMetalSubtensorCallPreimageValueCursor review;
      OK(bittensor_metal_subtensor_call_preimage_relation_preimage_call_value_cursor_init(&relation, &review));
      BittensorMetalSubtensorCallPreimageValueCursor review_copy = review;
      BittensorMetalCursorNode copied_node;
      const int result = bit_cursor_check<
          bittensor_metal_subtensor_call_preimage_value_cursor_next,
          bittensor_metal_subtensor_call_preimage_value_cursor_next_many>(&review, &row, bit_value, &copied_node);
      if (result != 0) return result;
      BittensorMetalSubtensorCallPreimageValueCursor containing;
      OK(bittensor_metal_subtensor_call_preimage_relation_containing_call_value_cursor_init(&saved_relation, &containing));
      BittensorMetalCursorNode containing_node;
      do {
        OK(bittensor_metal_subtensor_call_preimage_value_cursor_next(&containing, &containing_node, &present));
        if (present != BITTENSOR_METAL_FALSE) CHECK(containing_node.value.kind != BITTENSOR_METAL_VALUE_KIND_BIT_SEQUENCE);
      } while (present != BITTENSOR_METAL_FALSE);
      OK(bittensor_metal_subtensor_call_preimage_cursor_next(&relations, &relation, &present));
      CHECK(present == BITTENSOR_METAL_FALSE);
      ++preimages_checked;
      uint8_t message[256], encoded[4096];
      size_t message_len = 0, written = 0;
      BittensorMetalEd25519Signature signature;
      if (root.kind == 0) {
        const BittensorMetalShieldOuterTransactionInput outer{
            BittensorMetalSlice{outer_extension.data(), outer_extension.size()},
            BittensorMetalSlice{outer_implicit.data(), outer_implicit.size()}, INPUT(header_encoded_header),
            BittensorMetalSliceSlice{shield_state_nodes, sizeof(shield_state_nodes) / sizeof(shield_state_nodes[0])}, account};
        BITTENSOR_METAL_ALIGN(2) uint8_t shield_scratch[3200];
        const BittensorMetalScratch shield_transient{shield_scratch, sizeof(shield_scratch)};
        BittensorMetalShieldTransactionMeasurement shield_measured;
        BittensorMetalShieldTransaction *shield = nullptr;
        CHECK(bittensor_metal_shield_transaction_init(signing, &outer, shield_transient,
            BittensorMetalMutSlice{nullptr, 0}, &shield_measured, nullptr) == BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE);
        std::vector<uint8_t> shield_workspace(shield_measured.workspace);
        OK(bittensor_metal_shield_transaction_init(signing, &outer, shield_transient,
            BittensorMetalMutSlice{shield_workspace.data(), shield_workspace.size()}, &shield_measured, &shield));
        BittensorMetalShieldTransactionValueCursor outer_cursor;
        OK(bittensor_metal_shield_transaction_outer_extension_value_cursor_init(shield, fixture.extension_index, &outer_cursor));
        BittensorMetalShieldTransactionValueCursor outer_copy = outer_cursor;
        int checked = bit_cursor_check<
            bittensor_metal_shield_transaction_value_cursor_next,
            bittensor_metal_shield_transaction_value_cursor_next_many>(&outer_cursor, &row,
            BittensorMetalSlice{outer_extension.data() + outer_extension.size() - row.encoded.len, row.encoded.len});
        if (checked != 0) return checked;
        OK(bittensor_metal_shield_transaction_outer_implicit_value_cursor_init(shield, fixture.extension_index, &outer_cursor));
        checked = bit_cursor_check<
            bittensor_metal_shield_transaction_value_cursor_next,
            bittensor_metal_shield_transaction_value_cursor_next_many>(&outer_cursor, &row,
            BittensorMetalSlice{outer_implicit.data() + outer_implicit.size() - row.encoded.len, row.encoded.len});
        if (checked != 0) return checked;
        OK(bittensor_metal_shield_transaction_inner_signing_message_encode(shield, BITTENSOR_METAL_BUF(message), &message_len));
        OK(bittensor_metal_crypto_ed25519_sign(&seed, BITTENSOR_METAL_SLICE(message, message_len), &signature));
        BittensorMetalShieldEncryptSeed encryption_seed;
        memset(encryption_seed.m, 0x65, sizeof(encryption_seed.m));
        memset(encryption_seed.nonce, 0x87, sizeof(encryption_seed.nonce));
        BittensorMetalShieldEncryptedTransaction *encrypted = nullptr;
        OK(bittensor_metal_shield_transaction_ed25519_encrypt(shield, &signature, &encryption_seed, shield_transient, &encrypted));
        for (uint8_t byte : shield_scratch) CHECK(byte == 0);
        BittensorMetalShieldTransactionValueCursor ciphertext_cursor;
        OK(bittensor_metal_shield_encrypted_transaction_outer_call_value_cursor_init(encrypted, &ciphertext_cursor));
        BittensorMetalCursorNode ciphertext_node;
        do {
          OK(bittensor_metal_shield_transaction_value_cursor_next(&ciphertext_cursor, &ciphertext_node, &present));
          if (present != BITTENSOR_METAL_FALSE) CHECK(ciphertext_node.value.kind != BITTENSOR_METAL_VALUE_KIND_BIT_SEQUENCE);
        } while (present != BITTENSOR_METAL_FALSE);
        OK(bittensor_metal_shield_encrypted_transaction_outer_signing_message_encode(encrypted, BITTENSOR_METAL_BUF(message), &message_len));
        OK(bittensor_metal_crypto_ed25519_sign(&seed, BITTENSOR_METAL_SLICE(message, message_len), &signature));
        OK(bittensor_metal_shield_encrypted_transaction_ed25519_in_place_encode(encrypted, &signature, BITTENSOR_METAL_BUF(encoded), &written));
        CHECK(written != 0 && written <= shield_measured.final_extrinsic_max);
        memset(encoded, 0xa5, sizeof(encoded));
        written = 0xa5;
        CHECK(bittensor_metal_shield_encrypted_transaction_ed25519_in_place_encode(encrypted, &signature, BITTENSOR_METAL_BUF(encoded), &written) == BITTENSOR_METAL_STATUS_CONSUMED);
        CHECK(written == 0xa5);
        for (uint8_t byte : encoded) CHECK(byte == 0xa5);

        BittensorMetalCursorNode node;
        CHECK(bittensor_metal_shield_transaction_value_cursor_next(&outer_copy, &node, &present) == BITTENSOR_METAL_STATUS_CONSUMED);
        CHECK(bittensor_metal_shield_transaction_outer_extension_value_cursor_init(shield, fixture.extension_index, &outer_cursor) == BITTENSOR_METAL_STATUS_CONSUMED);
        ++shield_checked;
      } else {
        OK(bittensor_metal_subtensor_signing_transaction_signing_message_encode(signing, BITTENSOR_METAL_BUF(message), &message_len));
        OK(bittensor_metal_crypto_ed25519_sign(&seed, BITTENSOR_METAL_SLICE(message, message_len), &signature));
        OK(bittensor_metal_subtensor_signing_transaction_signed_extrinsic_ed25519_in_place_encode(signing, &signature, BITTENSOR_METAL_BUF(encoded), &written));
        CHECK(written == measured.signed_extrinsic_ed25519);
        memset(encoded, 0xa5, sizeof(encoded));
        written = 0xa5;
        CHECK(bittensor_metal_subtensor_signing_transaction_signed_extrinsic_ed25519_in_place_encode(signing, &signature, BITTENSOR_METAL_BUF(encoded), &written) == BITTENSOR_METAL_STATUS_CONSUMED);
        CHECK(written == 0xa5);
        for (uint8_t byte : encoded) CHECK(byte == 0xa5);

      }
      BittensorMetalCursorNode node;
      CHECK(bittensor_metal_subtensor_call_preimage_value_cursor_next(&review_copy, &node, &present) == BITTENSOR_METAL_STATUS_CONSUMED);
      CHECK(bittensor_metal_subtensor_call_preimage_cursor_next(&relations_copy, &relation, &present) == BITTENSOR_METAL_STATUS_CONSUMED);
      const BittensorMetalAccountId32 unchanged_account = account;
      CHECK(bittensor_metal_subtensor_signing_transaction_account(signing, &account) == BITTENSOR_METAL_STATUS_CONSUMED);
      CHECK(memcmp(account.bytes, unchanged_account.bytes, sizeof(account.bytes)) == 0);
      CHECK(bittensor_metal_subtensor_call_preimage_relation_preimage_call_value_cursor_init(&saved_relation, &review) == BITTENSOR_METAL_STATUS_CONSUMED);
      CHECK(bittensor_metal_subtensor_call_preimage_relation_view(&saved_relation, &view) == BITTENSOR_METAL_STATUS_CONSUMED);
      const int description = bit_sequence_node_check(&row, &copied_node, bit_value);
      if (description != 0) return description;

    }
  }
  CHECK(preimages_checked == 96 && shield_checked == 16);
  return 0;
}

static int run() {
  const int bit_sequence_result = bit_sequence_kat();
  if (bit_sequence_result != 0) return bit_sequence_result;
  const int retained_bit_result = bit_sequence_retained();
  if (retained_bit_result != 0) return retained_bit_result;
  BITTENSOR_METAL_ALIGN(8) uint8_t metadata_workspace[131072];
  BITTENSOR_METAL_ALIGN(8) uint8_t proof_workspace[65536];
  BITTENSOR_METAL_ALIGN(8) uint8_t value_workspace[65536];
  BITTENSOR_METAL_ALIGN(BITTENSOR_METAL_SUBTENSOR_VERSIONED_ORDER_ALIGNMENT) uint8_t order_workspace[BITTENSOR_METAL_SUBTENSOR_VERSIONED_ORDER_BYTES];
  BITTENSOR_METAL_ALIGN(2) uint8_t shield_scratch[3200];
  uint8_t proof[16384], preimage_envelope[16384], order_envelope[16384], digest[32], message[256], output[4096];
  size_t required = 0, scratch_size = 0, proof_len = 0, preimage_len = 0, order_len = 0, message_len = 0, written = 0;
  const BittensorMetalMetadata *metadata = nullptr;
  OK(bittensor_metal_metadata_init(INPUT(bit_metadata_v16), BITTENSOR_METAL_BUF(metadata_workspace), &required, &metadata));
  OK(bittensor_metal_metadata_proof_encode_scratch_size(metadata, &scratch_size));
  std::vector<uint8_t> scratch(scratch_size);
  const BittensorMetalScratch proof_scratch{scratch.data(), scratch.size()};
  const BittensorMetalShieldProofInput shield_proof_input{
      INPUT(preimage_root), INPUT(header_extension), INPUT(header_implicit),
      INPUT(shield_outer_extension), INPUT(shield_outer_implicit), 9, BITTENSOR_METAL_LIT("TAO")};
  OK(bittensor_metal_shield_proof_encode(metadata, &shield_proof_input,
      proof_scratch, &required, BITTENSOR_METAL_BUF(proof), &proof_len, digest));
  CHECK(memcmp(digest, header_implicit + sizeof(header_implicit) - sizeof(digest), sizeof(digest)) == 0);
  const BittensorMetalMetadataCall call{BITTENSOR_METAL_LIT("System"), BITTENSOR_METAL_LIT("remark")};
  uint32_t call_type = 0;
  OK(bittensor_metal_metadata_call_type_id(metadata, &call, &call_type));
  const BittensorMetalMetadataProofTypeInput preimage_proof_input{
      call_type, INPUT(preimage_call), 9, BITTENSOR_METAL_LIT("TAO")};
  OK(bittensor_metal_metadata_proof_value_encode(metadata, &preimage_proof_input,
      proof_scratch, &required, BITTENSOR_METAL_BUF(preimage_envelope), &preimage_len, digest));
  const BittensorMetalSubtensorCallPreimageInput preimage{BITTENSOR_METAL_SLICE(preimage_envelope, preimage_len), INPUT(preimage_call)};
  const BittensorMetalSubtensorCallPreimageInputSlice preimages{&preimage, 1};
  const BittensorMetalSliceSlice header_nodes{header_state_nodes, sizeof(header_state_nodes) / sizeof(header_state_nodes[0])};
  BittensorMetalEd25519Seed seed;
  memset(seed.bytes, 0x21, sizeof(seed.bytes));
  BittensorMetalEd25519PublicKey public_key;
  BittensorMetalAccountId32 account;
  OK(bittensor_metal_crypto_ed25519_public_key_derive(&seed, &public_key));
  memcpy(account.bytes, public_key.bytes, sizeof(account.bytes));
  BittensorMetalMetadataProofTransaction *transaction = nullptr;
  BittensorMetalSubtensorSigningTransaction *signing = nullptr;
  BittensorMetalSubtensorSigningTransactionMeasurement signing_measurement;
  OK(bittensor_metal_metadata_proof_transaction_init(BITTENSOR_METAL_SLICE(proof, proof_len), INPUT(preimage_root),
      INPUT(header_extension), INPUT(header_implicit), BITTENSOR_METAL_BUF(proof_workspace), &required, &transaction));
  const BittensorMetalSubtensorSigningTransactionInput signing_input{
      account, INPUT(header_encoded_header), header_nodes, preimages};
  CHECK(bittensor_metal_subtensor_signing_transaction_init(transaction, &signing_input,
      BittensorMetalScratch{nullptr, 0}, BittensorMetalMutSlice{nullptr, 0}, &signing_measurement, nullptr) == BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE);
  std::vector<uint8_t> signing_workspace(signing_measurement.workspace), signing_scratch(signing_measurement.scratch);
  const BittensorMetalMutSlice signing_storage{signing_workspace.data(), signing_workspace.size()};
  const BittensorMetalScratch signing_transient{signing_scratch.data(), signing_scratch.size()};
  OK(bittensor_metal_subtensor_signing_transaction_init(transaction, &signing_input,
      signing_transient, signing_storage, &signing_measurement, &signing));
  OK(bittensor_metal_subtensor_signing_transaction_signing_message_encode(signing, BITTENSOR_METAL_BUF(message), &message_len));
  BittensorMetalEd25519Signature signature;
  OK(bittensor_metal_crypto_ed25519_sign(&seed, BITTENSOR_METAL_SLICE(message, message_len), &signature));
  OK(bittensor_metal_subtensor_signing_transaction_signed_extrinsic_ed25519_in_place_encode(signing, &signature, BITTENSOR_METAL_BUF(output), &written));
  CHECK(written == signing_measurement.signed_extrinsic_ed25519);
  CHECK(bittensor_metal_subtensor_signing_transaction_account(signing, &account) == BITTENSOR_METAL_STATUS_CONSUMED);

  OK(bittensor_metal_metadata_proof_transaction_init(BITTENSOR_METAL_SLICE(proof, proof_len), INPUT(preimage_root),
      INPUT(header_extension), INPUT(header_implicit), BITTENSOR_METAL_BUF(proof_workspace), &required, &transaction));
  OK(bittensor_metal_subtensor_signing_transaction_init(transaction, &signing_input,
      signing_transient, signing_storage, &signing_measurement, &signing));
  BittensorMetalSubtensorCallPreimageCursor relations;
  BittensorMetalSubtensorCallPreimageRelation relation;
  BittensorMetalSubtensorCallPreimageView view;
  BittensorMetalBool has_value = 0;
  OK(bittensor_metal_subtensor_signing_transaction_call_preimage_cursor_init(signing, &relations));
  OK(bittensor_metal_subtensor_call_preimage_cursor_next(&relations, &relation, &has_value));
  CHECK(has_value == BITTENSOR_METAL_TRUE);
  OK(bittensor_metal_subtensor_call_preimage_relation_view(&relation, &view));
  CHECK(view.has_preimage == BITTENSOR_METAL_TRUE);
  BittensorMetalSubtensorCallPreimageValueCursor review;
  OK(bittensor_metal_subtensor_call_preimage_relation_preimage_call_value_cursor_init(&relation, &review));
  BittensorMetalCursorNode node;
  do {
    OK(bittensor_metal_subtensor_call_preimage_value_cursor_next(&review, &node, &has_value));
  } while (has_value != BITTENSOR_METAL_FALSE);
  OK(bittensor_metal_subtensor_call_preimage_cursor_next(&relations, &relation, &has_value));
  CHECK(has_value == BITTENSOR_METAL_FALSE);

  const OrderFixture &row = order_fixtures[0];
  const BittensorMetalMetadataProofTypeInput order_proof_input{
      379, row.encoded, 9, BITTENSOR_METAL_LIT("TAO")};
  OK(bittensor_metal_metadata_proof_value_encode(metadata, &order_proof_input,
      proof_scratch, &required, BITTENSOR_METAL_BUF(order_envelope), &order_len, digest));
  BittensorMetalMetadataProofValueCursor *order_value = nullptr;
  BittensorMetalSubtensorVersionedOrder *order = nullptr;
  OK(bittensor_metal_metadata_proof_value_init(BITTENSOR_METAL_SLICE(order_envelope, order_len), row.encoded,
      BITTENSOR_METAL_BUF(value_workspace), &required, &order_value));
  BittensorMetalAccountId32 order_signer;
  BittensorMetalEd25519Signature order_signature;
  memcpy(order_signer.bytes, row.signer.ptr, sizeof(order_signer.bytes));
  memcpy(order_signature.bytes, row.readable_ed25519_signature.ptr, sizeof(order_signature.bytes));
  OK(bittensor_metal_subtensor_versioned_order_init(order_value, &order_signer, BITTENSOR_METAL_SUBTENSOR_VERSIONED_ORDER_SIGNING_FORM_READABLE,
      BITTENSOR_METAL_BUF(order_workspace), &order));
  uint8_t multisignature[BITTENSOR_METAL_SUBTENSOR_VERSIONED_ORDER_MULTISIGNATURE_ENCODED_BYTES];
  OK(bittensor_metal_subtensor_versioned_order_multisignature_ed25519_encode(order, &order_signature, multisignature));
  CHECK(multisignature[0] == 0 && memcmp(multisignature + 1, order_signature.bytes, sizeof(order_signature.bytes)) == 0);
  BittensorMetalSubtensorVersionedOrderSigningForm form = 0;
  CHECK(bittensor_metal_subtensor_versioned_order_signing_form(order, &form) == BITTENSOR_METAL_STATUS_CONSUMED);

  const BittensorMetalShieldOuterTransactionInput outer{INPUT(shield_outer_extension), INPUT(shield_outer_implicit), INPUT(header_encoded_header),
      {shield_state_nodes, sizeof(shield_state_nodes) / sizeof(shield_state_nodes[0])}, account};
  BittensorMetalShieldTransaction *shield = nullptr;
  BittensorMetalShieldEncryptedTransaction *encrypted = nullptr;
  BittensorMetalShieldTransactionMeasurement shield_measurement;
  const BittensorMetalScratch shield_transient{shield_scratch, sizeof(shield_scratch)};
  CHECK(bittensor_metal_shield_transaction_init(signing, &outer, shield_transient, BittensorMetalMutSlice{nullptr, 0},
      &shield_measurement, nullptr) == BITTENSOR_METAL_STATUS_INSUFFICIENT_WORKSPACE);
  std::vector<uint8_t> shield_workspace(shield_measurement.workspace);
  CHECK(shield_measurement.final_extrinsic_max <= sizeof(output));
  OK(bittensor_metal_shield_transaction_init(signing, &outer, shield_transient,
      BittensorMetalMutSlice{shield_workspace.data(), shield_workspace.size()}, &shield_measurement, &shield));
  OK(bittensor_metal_shield_transaction_inner_signing_message_encode(shield, BITTENSOR_METAL_BUF(message), &message_len));
  OK(bittensor_metal_crypto_ed25519_sign(&seed, BITTENSOR_METAL_SLICE(message, message_len), &signature));
  BittensorMetalShieldEncryptSeed encrypt_seed;
  memset(encrypt_seed.m, 0x65, sizeof(encrypt_seed.m));
  memset(encrypt_seed.nonce, 0x87, sizeof(encrypt_seed.nonce));
  OK(bittensor_metal_shield_transaction_ed25519_encrypt(shield, &signature, &encrypt_seed, shield_transient, &encrypted));
  for (uint8_t byte : shield_scratch) CHECK(byte == 0);
  OK(bittensor_metal_shield_encrypted_transaction_outer_signing_message_encode(encrypted, BITTENSOR_METAL_BUF(message), &message_len));
  OK(bittensor_metal_crypto_ed25519_sign(&seed, BITTENSOR_METAL_SLICE(message, message_len), &signature));
  OK(bittensor_metal_shield_encrypted_transaction_ed25519_in_place_encode(encrypted, &signature, BITTENSOR_METAL_BUF(output), &written));
  CHECK(written > 0 && written <= shield_measurement.final_extrinsic_max);
  CHECK(bittensor_metal_shield_transaction_inner_account(shield, &account) == BITTENSOR_METAL_STATUS_CONSUMED);
  CHECK(bittensor_metal_subtensor_call_preimage_value_cursor_next(&review, &node, &has_value) == BITTENSOR_METAL_STATUS_CONSUMED);
  return 0;
}

int main() {
  return run() == 0 ? 0 : 1;
}
