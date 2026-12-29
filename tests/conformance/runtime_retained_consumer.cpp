#include "c_api_kat.h"
extern "C" {
#include "c_fixtures.h"
}
#include <vector>
#include <algorithm>
#include "bit_sequence_kat.h"

static int bit_cursor_check(BtValueCursor *cursor,
    const BitSequenceFixture *row, BtSlice encoded,
    BtCursorNode *snapshot = nullptr) {
  BtValueCursor copied = *cursor;
  BtCursorNode node;
  BtBool present = 0;
  size_t found = 0;
  do {
    OK(bt_value_cursor_next(cursor, &node, &present));
    if (present != 0 && node.value.kind == BT_VALUE_KIND_BIT_SEQUENCE) {
      if (snapshot != nullptr) *snapshot = node;
      const int result = bit_sequence_node_check(row, &node, encoded);
      if (result != 0) return result;
      ++found;
    }
  } while (present != 0);
  CHECK(found == 1);
  found = 0;
  BtCursorNode nodes[4];
  BtBool done = 0;
  do {
    size_t written = 0;
    OK(bt_value_cursor_next_many(&copied,
        BtCursorNodeMutSlice{nodes, 4}, &written, &done));
    for (size_t i = 0; i < written; ++i) if (nodes[i].value.kind == BT_VALUE_KIND_BIT_SEQUENCE) {
      const int result = bit_sequence_node_check(row, &nodes[i], encoded);
      if (result != 0) return result;
      ++found;
    }
  } while (done == 0);
  CHECK(found == 1);
  return 0;
}

static int bit_sequence_retained() {
  BtEd25519Seed seed;
  memset(seed.bytes, 0x21, sizeof(seed.bytes));
  BtEd25519PublicKey public_key;
  BtAccountId32 account;
  OK(bt_crypto_ed25519_public_key_derive(&seed, &public_key));
  memcpy(account.bytes, public_key.bytes, sizeof(account.bytes));
  size_t preimages_checked = 0, shield_checked = 0;
  for (const BitMetadataFixture &fixture : bit_metadata_fixtures) {
    std::vector<uint8_t> metadata_source(fixture.metadata_len);
    bit_metadata_copy(&fixture, metadata_source.data());
    const BtSlice encoded_metadata{metadata_source.data(), metadata_source.size()};
    const BitSequenceFixture &row = bit_sequence_fixtures[fixture.vector_index];
    std::vector<uint8_t> preimage{fixture.call_prefix[0], fixture.call_prefix[1]};
    preimage.insert(preimage.end(), row.encoded.ptr, row.encoded.ptr + row.encoded.len);
    const BtSlice encoded_preimage{preimage.data(), preimage.size()};
    const BtSlice bit_value{preimage.data() + 2, row.encoded.len};
    uint8_t new_hash[32];
    OK(bt_crypto_blake2_256_hash(encoded_preimage, new_hash));
    CHECK(memcmp(new_hash, preimage_hash, sizeof(new_hash)) != 0);
    const BtMetadata *metadata = nullptr;
    size_t required = 0;
    CHECK(bt_metadata_init(encoded_metadata, BtMutSlice{nullptr, 0},
        &required, &metadata) == BT_STATUS_INSUFFICIENT_WORKSPACE);
    std::vector<uint8_t> metadata_workspace(required);
    OK(bt_metadata_init(encoded_metadata,
        BtMutSlice{metadata_workspace.data(), metadata_workspace.size()}, &required, &metadata));
    size_t scratch_size = 0;
    OK(bt_metadata_proof_encode_scratch_size(metadata, &scratch_size));
    std::vector<uint8_t> proof_scratch_bytes(scratch_size);
    const BtScratch proof_scratch{proof_scratch_bytes.data(), proof_scratch_bytes.size()};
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
      const BtSlice encoded_call{call.data(), call.size()};
      uint8_t proof[32768], digest[32];
      size_t proof_len = 0;
      const BtShieldProofInput shield_proof_input{
          encoded_call, fixture.extension, fixture.implicit,
          BtSlice{outer_extension.data(), outer_extension.size()},
          BtSlice{outer_implicit.data(), outer_implicit.size()},
          9, BT_LIT("TAO")};
      OK(bt_shield_proof_encode(metadata, &shield_proof_input,
          proof_scratch, &required, BT_MUT_ARRAY(proof), &proof_len, digest));
      CHECK(memcmp(digest, fixture.digest, sizeof(digest)) == 0);
      BtMetadataProofTransaction *transaction = nullptr;
      CHECK(bt_metadata_proof_transaction_init(BT_SLICE(proof, proof_len),
          encoded_call, fixture.extension, fixture.implicit, BtMutSlice{nullptr, 0},
          &required, &transaction) == BT_STATUS_INSUFFICIENT_WORKSPACE);
      std::vector<uint8_t> transaction_workspace(required);
      OK(bt_metadata_proof_transaction_init(BT_SLICE(proof, proof_len),
          encoded_call, fixture.extension, fixture.implicit,
          BtMutSlice{transaction_workspace.data(), transaction_workspace.size()}, &required, &transaction));
      const BtSubtensorCallPreimageInput input{fixture.value_proof, encoded_preimage};
      const BtSubtensorCallPreimageInputSlice inputs{&input, 1};
      const BtSliceSlice header_nodes{header_state_nodes, sizeof(header_state_nodes) / sizeof(header_state_nodes[0])};
      const BtSubtensorSigningTransactionInput signing_input{
          account, INPUT(header_encoded_header), header_nodes, inputs};
      BtSubtensorSigningTransaction *signing = nullptr;
      BtSubtensorSigningTransactionMeasurement measured;
      CHECK(bt_subtensor_signing_transaction_init(transaction, &signing_input,
          BtScratch{nullptr, 0}, BtMutSlice{nullptr, 0},
          &measured, nullptr) == BT_STATUS_INSUFFICIENT_WORKSPACE);
      std::vector<uint8_t> signing_workspace(measured.workspace), signing_scratch(measured.scratch);
      const BtScratch transient{signing_scratch.data(), signing_scratch.size()};
      OK(bt_subtensor_signing_transaction_init(transaction, &signing_input,
          transient, BtMutSlice{signing_workspace.data(), signing_workspace.size()},
          &measured, &signing));
      BtSubtensorCallPreimageCursor relations;
      BtSubtensorCallPreimageRelation relation;
      BtSubtensorCallPreimageView view;
      BtBool present = 0;
      OK(bt_subtensor_signing_transaction_call_preimage_cursor_init(signing, &relations));
      BtSubtensorCallPreimageCursor relations_copy = relations;
      OK(bt_subtensor_call_preimage_cursor_next(&relations, &relation, &present));
      CHECK(present == BT_BOOL_TRUE);
      OK(bt_subtensor_call_preimage_relation_view(&relation, &view));
      CHECK(view.has_preimage == BT_BOOL_TRUE);
      CHECK(view.containing_call.len == encoded_call.len && memcmp(view.containing_call.ptr, encoded_call.ptr, encoded_call.len) == 0);
      CHECK(memcmp(view.call_hash.bytes, new_hash, sizeof(new_hash)) == 0);
      const BtSubtensorCallPreimageRelation saved_relation = relation;
      BtValueCursor review;
      OK(bt_subtensor_call_preimage_relation_preimage_call_value_cursor_init(&relation, &review));
      BtValueCursor review_copy = review;
      BtCursorNode copied_node;
      const int result = bit_cursor_check(&review, &row, bit_value, &copied_node);
      if (result != 0) return result;
      BtValueCursor containing;
      OK(bt_subtensor_call_preimage_relation_containing_call_value_cursor_init(&saved_relation, &containing));
      BtCursorNode containing_node;
      do {
        OK(bt_value_cursor_next(&containing, &containing_node, &present));
        if (present != BT_BOOL_FALSE) CHECK(containing_node.value.kind != BT_VALUE_KIND_BIT_SEQUENCE);
      } while (present != BT_BOOL_FALSE);
      OK(bt_subtensor_call_preimage_cursor_next(&relations, &relation, &present));
      CHECK(present == BT_BOOL_FALSE);
      ++preimages_checked;
      uint8_t message[256], encoded[4096];
      size_t message_len = 0, written = 0;
      BtEd25519Signature signature;
      if (root.kind == 0) {
        const BtShieldOuterTransactionInput outer{
            BtSlice{outer_extension.data(), outer_extension.size()},
            BtSlice{outer_implicit.data(), outer_implicit.size()}, INPUT(header_encoded_header),
            BtSliceSlice{shield_state_nodes, sizeof(shield_state_nodes) / sizeof(shield_state_nodes[0])}, account};
        std::vector<uint8_t> shield_scratch(bt_shield_scratch_len());
        const BtScratch shield_transient{shield_scratch.data(), shield_scratch.size()};
        BtShieldTransactionMeasurement shield_measured;
        BtShieldTransaction *shield = nullptr;
        CHECK(bt_shield_transaction_init(signing, &outer,
            BtMutSlice{nullptr, 0}, &shield_measured, nullptr) == BT_STATUS_INSUFFICIENT_WORKSPACE);
        std::vector<uint8_t> shield_workspace(shield_measured.workspace);
        OK(bt_shield_transaction_init(signing, &outer,
            BtMutSlice{shield_workspace.data(), shield_workspace.size()}, &shield_measured, &shield));
        BtValueCursor outer_cursor;
        OK(bt_shield_transaction_outer_extension_value_cursor_init(shield, fixture.extension_index, &outer_cursor));
        BtValueCursor outer_copy = outer_cursor;
        int checked = bit_cursor_check(&outer_cursor, &row,
            BtSlice{outer_extension.data() + outer_extension.size() - row.encoded.len, row.encoded.len});
        if (checked != 0) return checked;
        OK(bt_shield_transaction_outer_implicit_value_cursor_init(shield, fixture.extension_index, &outer_cursor));
        checked = bit_cursor_check(&outer_cursor, &row,
            BtSlice{outer_implicit.data() + outer_implicit.size() - row.encoded.len, row.encoded.len});
        if (checked != 0) return checked;
        OK(bt_shield_transaction_inner_signing_message_encode(shield, BT_MUT_ARRAY(message), &message_len));
        OK(bt_crypto_ed25519_sign(&seed, BT_SLICE(message, message_len), &signature));
        BtShieldEncryptSeed encryption_seed;
        memset(encryption_seed.m, 0x65, sizeof(encryption_seed.m));
        memset(encryption_seed.nonce, 0x87, sizeof(encryption_seed.nonce));
        BtShieldEncryptedTransaction *encrypted = nullptr;
        OK(bt_shield_transaction_ed25519_encrypt(shield, &signature, &encryption_seed, shield_transient, &encrypted));
        for (uint8_t byte : shield_scratch) CHECK(byte == 0);
        BtValueCursor ciphertext_cursor;
        OK(bt_shield_encrypted_transaction_outer_call_value_cursor_init(encrypted, &ciphertext_cursor));
        BtCursorNode ciphertext_node;
        do {
          OK(bt_value_cursor_next(&ciphertext_cursor, &ciphertext_node, &present));
          if (present != BT_BOOL_FALSE) CHECK(ciphertext_node.value.kind != BT_VALUE_KIND_BIT_SEQUENCE);
        } while (present != BT_BOOL_FALSE);
        OK(bt_shield_encrypted_transaction_outer_signing_message_encode(encrypted, BT_MUT_ARRAY(message), &message_len));
        OK(bt_crypto_ed25519_sign(&seed, BT_SLICE(message, message_len), &signature));
        OK(bt_shield_encrypted_transaction_ed25519_in_place_encode(encrypted, &signature, BT_MUT_ARRAY(encoded), &written));
        CHECK(written != 0 && written <= shield_measured.final_extrinsic_max);
        memset(encoded, 0xa5, sizeof(encoded));
        written = 0xa5;
        CHECK(bt_shield_encrypted_transaction_ed25519_in_place_encode(encrypted, &signature, BT_MUT_ARRAY(encoded), &written) == BT_STATUS_CONSUMED);
        CHECK(written == 0xa5);
        for (uint8_t byte : encoded) CHECK(byte == 0xa5);

        BtCursorNode node;
        CHECK(bt_value_cursor_next(&outer_copy, &node, &present) == BT_STATUS_CONSUMED);
        CHECK(bt_shield_transaction_outer_extension_value_cursor_init(shield, fixture.extension_index, &outer_cursor) == BT_STATUS_CONSUMED);
        ++shield_checked;
      } else {
        OK(bt_subtensor_signing_transaction_signing_message_encode(signing, BT_MUT_ARRAY(message), &message_len));
        OK(bt_crypto_ed25519_sign(&seed, BT_SLICE(message, message_len), &signature));
        OK(bt_subtensor_signing_transaction_signed_extrinsic_ed25519_in_place_encode(signing, &signature, BT_MUT_ARRAY(encoded), &written));
        CHECK(written == measured.signed_extrinsic_ed25519);
        memset(encoded, 0xa5, sizeof(encoded));
        written = 0xa5;
        CHECK(bt_subtensor_signing_transaction_signed_extrinsic_ed25519_in_place_encode(signing, &signature, BT_MUT_ARRAY(encoded), &written) == BT_STATUS_CONSUMED);
        CHECK(written == 0xa5);
        for (uint8_t byte : encoded) CHECK(byte == 0xa5);

      }
      BtCursorNode node;
      CHECK(bt_value_cursor_next(&review_copy, &node, &present) == BT_STATUS_CONSUMED);
      CHECK(bt_subtensor_call_preimage_cursor_next(&relations_copy, &relation, &present) == BT_STATUS_CONSUMED);
      const BtAccountId32 unchanged_account = account;
      CHECK(bt_subtensor_signing_transaction_account(signing, &account) == BT_STATUS_CONSUMED);
      CHECK(memcmp(account.bytes, unchanged_account.bytes, sizeof(account.bytes)) == 0);
      CHECK(bt_subtensor_call_preimage_relation_preimage_call_value_cursor_init(&saved_relation, &review) == BT_STATUS_CONSUMED);
      CHECK(bt_subtensor_call_preimage_relation_view(&saved_relation, &view) == BT_STATUS_CONSUMED);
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
  BT_ALIGN(8) uint8_t metadata_workspace[131072];
  BT_ALIGN(8) uint8_t proof_workspace[65536];
  BT_ALIGN(8) uint8_t value_workspace[65536];
  BT_ALIGN(BT_SUBTENSOR_VERSIONED_ORDER_ALIGNMENT) uint8_t order_workspace[BT_SUBTENSOR_VERSIONED_ORDER_BYTES];
  std::vector<uint8_t> shield_scratch(bt_shield_scratch_len());
  uint8_t proof[16384], preimage_envelope[16384], order_envelope[16384], digest[32], message[256], output[4096];
  size_t required = 0, scratch_size = 0, proof_len = 0, preimage_len = 0, order_len = 0, message_len = 0, written = 0;
  const BtMetadata *metadata = nullptr;
  OK(bt_metadata_init(INPUT(bit_metadata_v16), BT_MUT_ARRAY(metadata_workspace), &required, &metadata));
  OK(bt_metadata_proof_encode_scratch_size(metadata, &scratch_size));
  std::vector<uint8_t> scratch(scratch_size);
  const BtScratch proof_scratch{scratch.data(), scratch.size()};
  const BtShieldProofInput shield_proof_input{
      INPUT(preimage_root), INPUT(header_extension), INPUT(header_implicit),
      INPUT(shield_outer_extension), INPUT(shield_outer_implicit), 9, BT_LIT("TAO")};
  OK(bt_shield_proof_encode(metadata, &shield_proof_input,
      proof_scratch, &required, BT_MUT_ARRAY(proof), &proof_len, digest));
  CHECK(memcmp(digest, header_implicit + sizeof(header_implicit) - sizeof(digest), sizeof(digest)) == 0);
  const BtMetadataCall call{BT_LIT("System"), BT_LIT("remark")};
  uint32_t call_type = 0;
  OK(bt_metadata_call_type_id(metadata, &call, &call_type));
  const BtMetadataProofTypeInput preimage_proof_input{
      call_type, INPUT(preimage_call), 9, BT_LIT("TAO")};
  OK(bt_metadata_proof_value_encode(metadata, &preimage_proof_input,
      proof_scratch, &required, BT_MUT_ARRAY(preimage_envelope), &preimage_len, digest));
  const BtSubtensorCallPreimageInput preimage{BT_SLICE(preimage_envelope, preimage_len), INPUT(preimage_call)};
  const BtSubtensorCallPreimageInputSlice preimages{&preimage, 1};
  const BtSliceSlice header_nodes{header_state_nodes, sizeof(header_state_nodes) / sizeof(header_state_nodes[0])};
  BtEd25519Seed seed;
  memset(seed.bytes, 0x21, sizeof(seed.bytes));
  BtEd25519PublicKey public_key;
  BtAccountId32 account;
  OK(bt_crypto_ed25519_public_key_derive(&seed, &public_key));
  memcpy(account.bytes, public_key.bytes, sizeof(account.bytes));
  BtMetadataProofTransaction *transaction = nullptr;
  BtSubtensorSigningTransaction *signing = nullptr;
  BtSubtensorSigningTransactionMeasurement signing_measurement;
  OK(bt_metadata_proof_transaction_init(BT_SLICE(proof, proof_len), INPUT(preimage_root),
      INPUT(header_extension), INPUT(header_implicit), BT_MUT_ARRAY(proof_workspace), &required, &transaction));
  const BtSubtensorSigningTransactionInput signing_input{
      account, INPUT(header_encoded_header), header_nodes, preimages};
  CHECK(bt_subtensor_signing_transaction_init(transaction, &signing_input,
      BtScratch{nullptr, 0}, BtMutSlice{nullptr, 0}, &signing_measurement, nullptr) == BT_STATUS_INSUFFICIENT_WORKSPACE);
  std::vector<uint8_t> signing_workspace(signing_measurement.workspace), signing_scratch(signing_measurement.scratch);
  const BtMutSlice signing_storage{signing_workspace.data(), signing_workspace.size()};
  const BtScratch signing_transient{signing_scratch.data(), signing_scratch.size()};
  OK(bt_subtensor_signing_transaction_init(transaction, &signing_input,
      signing_transient, signing_storage, &signing_measurement, &signing));
  OK(bt_subtensor_signing_transaction_signing_message_encode(signing, BT_MUT_ARRAY(message), &message_len));
  BtEd25519Signature signature;
  OK(bt_crypto_ed25519_sign(&seed, BT_SLICE(message, message_len), &signature));
  OK(bt_subtensor_signing_transaction_signed_extrinsic_ed25519_in_place_encode(signing, &signature, BT_MUT_ARRAY(output), &written));
  CHECK(written == signing_measurement.signed_extrinsic_ed25519);
  CHECK(bt_subtensor_signing_transaction_account(signing, &account) == BT_STATUS_CONSUMED);

  OK(bt_metadata_proof_transaction_init(BT_SLICE(proof, proof_len), INPUT(preimage_root),
      INPUT(header_extension), INPUT(header_implicit), BT_MUT_ARRAY(proof_workspace), &required, &transaction));
  OK(bt_subtensor_signing_transaction_init(transaction, &signing_input,
      signing_transient, signing_storage, &signing_measurement, &signing));
  BtSubtensorCallPreimageCursor relations;
  BtSubtensorCallPreimageRelation relation;
  BtSubtensorCallPreimageView view;
  BtBool has_value = 0;
  OK(bt_subtensor_signing_transaction_call_preimage_cursor_init(signing, &relations));
  OK(bt_subtensor_call_preimage_cursor_next(&relations, &relation, &has_value));
  CHECK(has_value == BT_BOOL_TRUE);
  OK(bt_subtensor_call_preimage_relation_view(&relation, &view));
  CHECK(view.has_preimage == BT_BOOL_TRUE);
  BtValueCursor review;
  OK(bt_subtensor_call_preimage_relation_preimage_call_value_cursor_init(&relation, &review));
  BtCursorNode node;
  do {
    OK(bt_value_cursor_next(&review, &node, &has_value));
  } while (has_value != BT_BOOL_FALSE);
  OK(bt_subtensor_call_preimage_cursor_next(&relations, &relation, &has_value));
  CHECK(has_value == BT_BOOL_FALSE);

  const OrderFixture &row = order_fixtures[0];
  const BtMetadataProofTypeInput order_proof_input{
      379, row.encoded, 9, BT_LIT("TAO")};
  OK(bt_metadata_proof_value_encode(metadata, &order_proof_input,
      proof_scratch, &required, BT_MUT_ARRAY(order_envelope), &order_len, digest));
  BtMetadataProofValue *order_value = nullptr;
  BtSubtensorVersionedOrder *order = nullptr;
  OK(bt_metadata_proof_value_init(BT_SLICE(order_envelope, order_len), row.encoded,
      BT_MUT_ARRAY(value_workspace), &required, &order_value));
  BtAccountId32 order_signer;
  BtEd25519Signature order_signature;
  memcpy(order_signer.bytes, row.signer.ptr, sizeof(order_signer.bytes));
  memcpy(order_signature.bytes, row.readable_ed25519_signature.ptr, sizeof(order_signature.bytes));
  OK(bt_subtensor_versioned_order_init(order_value, &order_signer, BT_SUBTENSOR_VERSIONED_ORDER_SIGNING_FORM_READABLE,
      BT_MUT_ARRAY(order_workspace), &order));
  uint8_t multisignature[BT_SUBTENSOR_VERSIONED_ORDER_MULTISIGNATURE_ENCODED_BYTES];
  OK(bt_subtensor_versioned_order_multisignature_ed25519_encode(order, &order_signature, multisignature));
  CHECK(multisignature[0] == 0 && memcmp(multisignature + 1, order_signature.bytes, sizeof(order_signature.bytes)) == 0);
  BtSubtensorVersionedOrderSigningForm form = 0;
  CHECK(bt_subtensor_versioned_order_signing_form(order, &form) == BT_STATUS_CONSUMED);

  const BtShieldOuterTransactionInput outer{INPUT(shield_outer_extension), INPUT(shield_outer_implicit), INPUT(header_encoded_header),
      {shield_state_nodes, sizeof(shield_state_nodes) / sizeof(shield_state_nodes[0])}, account};
  BtShieldTransaction *shield = nullptr;
  BtShieldEncryptedTransaction *encrypted = nullptr;
  BtShieldTransactionMeasurement shield_measurement;
  const BtScratch shield_transient{shield_scratch.data(), shield_scratch.size()};
  CHECK(bt_shield_transaction_init(signing, &outer, BtMutSlice{nullptr, 0},
      &shield_measurement, nullptr) == BT_STATUS_INSUFFICIENT_WORKSPACE);
  std::vector<uint8_t> shield_workspace(shield_measurement.workspace);
  CHECK(shield_measurement.final_extrinsic_max <= sizeof(output));
  OK(bt_shield_transaction_init(signing, &outer,
      BtMutSlice{shield_workspace.data(), shield_workspace.size()}, &shield_measurement, &shield));
  OK(bt_shield_transaction_inner_signing_message_encode(shield, BT_MUT_ARRAY(message), &message_len));
  OK(bt_crypto_ed25519_sign(&seed, BT_SLICE(message, message_len), &signature));
  BtShieldEncryptSeed encrypt_seed;
  memset(encrypt_seed.m, 0x65, sizeof(encrypt_seed.m));
  memset(encrypt_seed.nonce, 0x87, sizeof(encrypt_seed.nonce));
  OK(bt_shield_transaction_ed25519_encrypt(shield, &signature, &encrypt_seed, shield_transient, &encrypted));
  for (uint8_t byte : shield_scratch) CHECK(byte == 0);
  OK(bt_shield_encrypted_transaction_outer_signing_message_encode(encrypted, BT_MUT_ARRAY(message), &message_len));
  OK(bt_crypto_ed25519_sign(&seed, BT_SLICE(message, message_len), &signature));
  OK(bt_shield_encrypted_transaction_ed25519_in_place_encode(encrypted, &signature, BT_MUT_ARRAY(output), &written));
  CHECK(written > 0 && written <= shield_measurement.final_extrinsic_max);
  CHECK(bt_shield_transaction_inner_account(shield, &account) == BT_STATUS_CONSUMED);
  CHECK(bt_value_cursor_next(&review, &node, &has_value) == BT_STATUS_CONSUMED);
  return 0;
}

int main() {
  return run() == 0 ? 0 : 1;
}
