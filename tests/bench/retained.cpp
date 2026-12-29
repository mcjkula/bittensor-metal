#include "bittensor.h"
extern "C" {
#include "c_fixtures.h"
}
#include "process_usage.h"
#include <libproc.h>
#include <pthread.h>
#include <algorithm>
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <vector>

#define CALL(expression) do { auto status = (expression); if (status != BT_STATUS_OK) { std::fprintf(stderr, "%d: status %u\n", __LINE__, status); std::exit(1); } } while (false)
#define REQUIRE(expression) do { if (!(expression)) { std::fprintf(stderr, "%d: %s\n", __LINE__, #expression); std::exit(1); } } while (false)
#define BYTES(array) BtSlice{array, sizeof(array)}
using Buffer = std::vector<uint8_t>;
static BtSlice input(const Buffer &b) { return {b.data(), b.size()}; }
static BtMutSlice output(Buffer &b) { return {b.data(), b.size()}; }
static uint64_t observed = 0;
static bool transcript = false;
static void observe(BtSlice b) { if (transcript) { std::printf("%zu:", b.len); for (size_t i = 0; i < b.len; ++i) std::printf("%02x", b.ptr[i]); std::putchar('\n'); } for (size_t i = 0; i < b.len; ++i) observed = (observed ^ b.ptr[i]) * UINT64_C(1099511628211); }
static void number(uint64_t n) { for (unsigned i = 0; i < 8; ++i) { const uint8_t byte = static_cast<uint8_t>(n >> (i * 8)); observe({&byte, 1}); } }

static void path(BtTypePathCursor &cursor) {
  for (;;) { BtSlice segment; BtBool has; CALL(bt_type_path_cursor_next(&cursor, &segment, &has)); if (!has) break; observe(segment); }
}

template<class TypePath>
static void value(BtValueCursor &cursor, TypePath type_path) {
  for (;;) {
    BtCursorNode node; BtBool has;
    CALL(bt_value_cursor_next(&cursor, &node, &has)); if (!has) break;
    number(node.type_id); number(node.depth); number(node.value.kind); number(node.value.child_count);
    observe(node.encoded); observe(node.field_name); observe(node.type_name); observe(node.variant_name);
    type_path(node.type_id);
  }
}

static void proof_review(BtMetadataProofTransaction *proof) {
  BtH256 digest; BtSlice bytes; uint32_t version; uint16_t prefix; uint8_t decimals;
  CALL(bt_metadata_proof_transaction_digest(proof, &digest)); observe(BYTES(digest.bytes));
  CALL(bt_metadata_proof_transaction_spec_name(proof, &bytes)); observe(bytes);
  CALL(bt_metadata_proof_transaction_spec_version(proof, &version)); number(version);
  CALL(bt_metadata_proof_transaction_base58_prefix(proof, &prefix)); number(prefix);
  CALL(bt_metadata_proof_transaction_decimals(proof, &decimals)); number(decimals);
  CALL(bt_metadata_proof_transaction_token_symbol(proof, &bytes)); observe(bytes);
  CALL(bt_metadata_proof_transaction_call(proof, &bytes)); observe(bytes);
  BtMetadataProofTransactionExtrinsicMetadata info;
  CALL(bt_metadata_proof_transaction_extrinsic_metadata(proof, &info));
  number(info.version); number(info.address_type_id); number(info.call_type_id); number(info.signature_type_id); number(info.extension_count);
  auto type_path = [proof](uint32_t type) { BtTypePathCursor cursor; CALL(bt_metadata_proof_transaction_type_path_cursor_type_init(proof, type, &cursor)); path(cursor); };
  BtValueCursor cursor;
  CALL(bt_metadata_proof_transaction_value_cursor_call_init(proof, &cursor));
  value(cursor, type_path);
  BtMetadataProofTransactionExtensionCursor extensions;
  CALL(bt_metadata_proof_transaction_extension_cursor_init(proof, &extensions));
  for (size_t i = 0;; ++i) {
    BtMetadataProofTransactionExtension extension; BtBool has;
    CALL(bt_metadata_proof_transaction_extension_cursor_next(&extensions, &extension, &has)); if (!has) break;
    observe(extension.identifier); observe(extension.extension); observe(extension.implicit);
    CALL(bt_metadata_proof_transaction_value_cursor_extension_init(proof, i, &cursor)); value(cursor, type_path);
    CALL(bt_metadata_proof_transaction_value_cursor_implicit_init(proof, i, &cursor)); value(cursor, type_path);
  }
}

struct Fixture {
  Buffer call, proof, transaction, signing, scratch;
  BtSubtensorSigningTransactionMeasurement measurement{};
  BtSubtensorCallPreimageInputSlice preimages{};
};

struct Inputs {
  Buffer metadata_workspace, generator_scratch, envelope, order_bytes[2], order_proof[2], order_workspace[2];
  const BtMetadata *metadata = nullptr;
  BtSr25519Keypair keypair;
  BtAccountId32 account;
  BtSr25519SigningEntropy entropy{};
  BtSubtensorCallPreimageInput preimage;
  Fixture ordinary, with_preimage, shield;
  Buffer shield_workspace, shield_scratch;
  BtShieldTransactionMeasurement shield_measurement{};
  BtShieldOuterTransactionInput outer{};
  BtShieldEncryptSeed encrypt_seed{};
  const BtSliceSlice nodes{header_state_nodes, sizeof(header_state_nodes) / sizeof(header_state_nodes[0])};

  Inputs() {
    size_t required = 0;
    REQUIRE(bt_metadata_init(BYTES(metadata_spec452_bytes), {nullptr, 0}, &required, nullptr) == BT_STATUS_INSUFFICIENT_WORKSPACE);
    metadata_workspace.resize(required); CALL(bt_metadata_init(BYTES(metadata_spec452_bytes), output(metadata_workspace), &required, &metadata));
    CALL(bt_metadata_proof_encode_scratch_size(metadata, &required)); generator_scratch.resize(required);
    BtSr25519MiniSecret mini; std::memset(mini.bytes, 1, sizeof(mini.bytes));
    CALL(bt_crypto_sr25519_keypair_from_mini_secret(&mini, &keypair));
    BtSr25519PublicKey pub; CALL(bt_crypto_sr25519_public_key(&keypair, &pub)); std::memcpy(account.bytes, pub.bytes, 32); entropy.bytes[0] = 7;
    envelope.resize(32768); uint8_t digest[32]; size_t written; uint32_t call_type;
    const BtMetadataCall call{BT_LIT("System"), BT_LIT("remark")};
    CALL(bt_metadata_call_type_id(metadata, &call, &call_type));
    const BtMetadataProofTypeInput preimage_proof_input{call_type, BYTES(preimage_call), 9, BT_LIT("TAO")};
    CALL(bt_metadata_proof_value_encode(metadata, &preimage_proof_input, {generator_scratch.data(), generator_scratch.size()}, &required, output(envelope), &written, digest)); envelope.resize(written);
    preimage = {input(envelope), BYTES(preimage_call)};
    prepare(ordinary, BYTES(preimage_call), false, false);
    prepare(with_preimage, BYTES(preimage_root), true, false);
    prepare(shield, BYTES(preimage_call), false, true);
    outer = {BYTES(shield_outer_extension), BYTES(shield_outer_implicit), BYTES(header_encoded_header), {shield_state_nodes, sizeof(shield_state_nodes) / sizeof(shield_state_nodes[0])}, account};
    auto signing = initialize(shield);
    REQUIRE(bt_shield_transaction_init(signing, &outer, {nullptr, 0}, &shield_measurement, nullptr) == BT_STATUS_INSUFFICIENT_WORKSPACE);
    shield_workspace.resize(shield_measurement.workspace);
    shield_scratch.resize(bt_shield_scratch_len());
    std::memset(encrypt_seed.m, 0x65, sizeof(encrypt_seed.m)); std::memset(encrypt_seed.nonce, 0x87, sizeof(encrypt_seed.nonce));
    for (size_t i = 0; i < 2; ++i) {
      const auto &row = order_fixtures[i == 0 ? 0 : 2]; order_bytes[i].assign(row.encoded.ptr, row.encoded.ptr + row.encoded.len);
      auto found = std::search(order_bytes[i].begin(), order_bytes[i].end(), row.signer.ptr, row.signer.ptr + row.signer.len); REQUIRE(found != order_bytes[i].end());
      REQUIRE(std::search(found + 1, order_bytes[i].end(), row.signer.ptr, row.signer.ptr + row.signer.len) == order_bytes[i].end()); std::copy(account.bytes, account.bytes + 32, found);
      const BtMetadataProofTypeInput order_proof_input{379, input(order_bytes[i]), 9, BT_LIT("TAO")};
      order_proof[i].resize(32768); CALL(bt_metadata_proof_value_encode(metadata, &order_proof_input, {generator_scratch.data(), generator_scratch.size()}, &required, output(order_proof[i]), &written, digest)); order_proof[i].resize(written);
      REQUIRE(bt_metadata_proof_value_init(input(order_proof[i]), input(order_bytes[i]), {nullptr, 0}, &required, nullptr) == BT_STATUS_INSUFFICIENT_WORKSPACE); order_workspace[i].resize(required);
    }
  }

  void prepare(Fixture &f, BtSlice call, bool preimages, bool combined) {
    f.call.assign(call.ptr, call.ptr + call.len); f.proof.resize(32768); size_t required, written; uint8_t digest[32];
    if (combined) {
      const BtShieldProofInput shield_input{input(f.call), BYTES(header_extension), BYTES(header_implicit), BYTES(shield_outer_extension), BYTES(shield_outer_implicit), 9, BT_LIT("TAO")};
      CALL(bt_shield_proof_encode(metadata, &shield_input, {generator_scratch.data(), generator_scratch.size()}, &required, output(f.proof), &written, digest));
    } else {
      const BtMetadataProofInput proof_input{input(f.call), BYTES(header_extension), BYTES(header_implicit), 9, BT_LIT("TAO")};
      CALL(bt_metadata_proof_encode(metadata, &proof_input, {generator_scratch.data(), generator_scratch.size()}, &required, output(f.proof), &written, digest));
    }
    f.proof.resize(written); BtMetadataProofTransaction *proof;
    REQUIRE(bt_metadata_proof_transaction_init(input(f.proof), input(f.call), BYTES(header_extension), BYTES(header_implicit), {nullptr, 0}, &required, nullptr) == BT_STATUS_INSUFFICIENT_WORKSPACE);
    f.transaction.resize(required); CALL(bt_metadata_proof_transaction_init(input(f.proof), input(f.call), BYTES(header_extension), BYTES(header_implicit), output(f.transaction), &required, &proof));
    if (preimages) f.preimages = {&preimage, 1};
    const BtSubtensorSigningTransactionInput signing_input{account, BYTES(header_encoded_header), nodes, f.preimages};
    REQUIRE(bt_subtensor_signing_transaction_init(proof, &signing_input, {nullptr, 0}, {nullptr, 0}, &f.measurement, nullptr) == BT_STATUS_INSUFFICIENT_WORKSPACE);
    f.signing.resize(f.measurement.workspace); f.scratch.resize(f.measurement.scratch);
  }

  BtSubtensorSigningTransaction *initialize(Fixture &f) {
    BtMetadataProofTransaction *proof; size_t required;
    CALL(bt_metadata_proof_transaction_init(input(f.proof), input(f.call), BYTES(header_extension), BYTES(header_implicit), output(f.transaction), &required, &proof));
    proof_review(proof);
    BtSubtensorSigningTransaction *signing;
    const BtSubtensorSigningTransactionInput signing_input{account, BYTES(header_encoded_header), nodes, f.preimages};
    CALL(bt_subtensor_signing_transaction_init(proof, &signing_input, {f.scratch.data(), f.scratch.size()}, output(f.signing), &f.measurement, &signing));
    BtAccountId32 signer; CALL(bt_subtensor_signing_transaction_account(signing, &signer)); observe(BYTES(signer.bytes));
    BtSubtensorSigningTransactionMortalityView mortality; CALL(bt_subtensor_signing_transaction_mortality_view(signing, &mortality));
    number(mortality.kind); observe(mortality.mortal.encoded_header); observe(mortality.mortal.encoded_digest); observe(BYTES(mortality.mortal.block_hash.bytes)); observe(BYTES(mortality.mortal.parent_hash.bytes)); observe(BYTES(mortality.mortal.state_root.bytes)); observe(BYTES(mortality.mortal.extrinsics_root.bytes)); number(mortality.mortal.number); number(mortality.mortal.period); number(mortality.mortal.death_exclusive);
    BtSubtensorCallPreimageCursor relations; CALL(bt_subtensor_signing_transaction_call_preimage_cursor_init(signing, &relations));
    for (;;) {
      BtSubtensorCallPreimageRelation relation; BtBool has; CALL(bt_subtensor_call_preimage_cursor_next(&relations, &relation, &has)); if (!has) break;
      BtSubtensorCallPreimageView view; CALL(bt_subtensor_call_preimage_relation_view(&relation, &view)); observe(view.containing_call); observe(BYTES(view.call_hash.bytes)); number(view.has_preimage);
      auto containing_path = [&relation](uint32_t type) { BtTypePathCursor cursor; CALL(bt_subtensor_call_preimage_relation_containing_call_type_path_cursor_type_init(&relation, type, &cursor)); path(cursor); };
      BtValueCursor cursor; CALL(bt_subtensor_call_preimage_relation_containing_call_value_cursor_init(&relation, &cursor)); value(cursor, containing_path);
      if (view.has_preimage) {
        auto preimage_path = [&relation](uint32_t type) { BtTypePathCursor cursor; CALL(bt_subtensor_call_preimage_relation_preimage_call_type_path_cursor_type_init(&relation, type, &cursor)); path(cursor); };
        CALL(bt_subtensor_call_preimage_relation_preimage_call_value_cursor_init(&relation, &cursor)); value(cursor, preimage_path);
      }
    }
    return signing;
  }

  BtSr25519Signature sign(BtSlice message) {
    BtSr25519SignInput input{BT_LIT("substrate"), message}; BtSr25519Signature signature;
    CALL(bt_crypto_sr25519_sign(&keypair, &input, &entropy, &signature)); observe(BYTES(signature.bytes)); return signature;
  }

  void transaction(Fixture &f) {
    auto signing = initialize(f); uint8_t message[256], encoded[16384]; size_t written;
    CALL(bt_subtensor_signing_transaction_signing_message_encode(signing, {message, sizeof(message)}, &written)); observe({message, written}); auto signature = sign({message, written});
    CALL(bt_subtensor_signing_transaction_signed_extrinsic_sr25519_in_place_encode(signing, &signature, {encoded, sizeof(encoded)}, &written)); observe({encoded, written});
  }

  void shield_operation() {
    auto signing = initialize(shield); BtShieldTransaction *transaction; BtShieldEncryptedTransaction *encrypted;
    const BtScratch scratch{shield_scratch.data(), shield_scratch.size()};
    CALL(bt_shield_transaction_init(signing, &outer, output(shield_workspace), &shield_measurement, &transaction));
    BtAccountId32 signer; BtSlice slice; BtMetadataCall call; uint64_t n; size_t count;
    CALL(bt_shield_transaction_inner_account(transaction, &signer)); observe(BYTES(signer.bytes)); CALL(bt_shield_transaction_outer_account(transaction, &signer)); observe(BYTES(signer.bytes));
    CALL(bt_shield_transaction_outer_call(transaction, &call)); observe(call.pallet_name); observe(call.call_name);
    CALL(bt_shield_transaction_outer_encoded_header(transaction, &slice)); observe(slice);
    CALL(bt_shield_transaction_next_key(transaction, &slice)); observe(slice); CALL(bt_shield_transaction_next_key_expires_at(transaction, &n)); number(n);
    for (auto fn : {bt_shield_transaction_outer_block_hash, bt_shield_transaction_outer_parent_hash, bt_shield_transaction_outer_state_root, bt_shield_transaction_outer_extrinsics_root}) { BtH256 hash; CALL(fn(transaction, &hash)); observe(BYTES(hash.bytes)); }
    for (auto fn : {bt_shield_transaction_outer_number, bt_shield_transaction_outer_period, bt_shield_transaction_outer_death_exclusive}) { CALL(fn(transaction, &n)); number(n); }
    auto type_path = [transaction](uint32_t type) { BtTypePathCursor cursor; CALL(bt_shield_transaction_outer_type_path_cursor_type_init(transaction, type, &cursor)); path(cursor); };
    CALL(bt_shield_transaction_outer_extension_count(transaction, &count)); number(count);
    for (size_t i = 0; i < count; ++i) {
      BtMetadataProofTransactionExtension extension; CALL(bt_shield_transaction_outer_extension(transaction, i, &extension)); observe(extension.identifier); observe(extension.extension); observe(extension.implicit);
      BtValueCursor cursor; CALL(bt_shield_transaction_outer_extension_value_cursor_init(transaction, i, &cursor)); value(cursor, type_path);
      CALL(bt_shield_transaction_outer_implicit_value_cursor_init(transaction, i, &cursor)); value(cursor, type_path);
    }
    uint8_t message[256], encoded[16384]; size_t written;
    CALL(bt_shield_transaction_inner_signing_message_encode(transaction, {message, sizeof(message)}, &written)); observe({message, written}); auto signature = sign({message, written});
    CALL(bt_shield_transaction_sr25519_encrypt(transaction, &signature, &encrypt_seed, scratch, &encrypted));
    for (uint8_t byte : shield_scratch) REQUIRE(byte == 0);
    auto call_path = [encrypted](uint32_t type) { BtTypePathCursor cursor; CALL(bt_shield_encrypted_transaction_outer_call_type_path_cursor_type_init(encrypted, type, &cursor)); path(cursor); };
    BtValueCursor cursor; CALL(bt_shield_encrypted_transaction_outer_call_value_cursor_init(encrypted, &cursor)); value(cursor, call_path);
    CALL(bt_shield_encrypted_transaction_outer_signing_message_encode(encrypted, {message, sizeof(message)}, &written)); observe({message, written}); signature = sign({message, written});
    CALL(bt_shield_encrypted_transaction_sr25519_in_place_encode(encrypted, &signature, {encoded, sizeof(encoded)}, &written)); observe({encoded, written});
  }

  void keys() {
    uint8_t entropy_bytes[32] = {}, phrase[BT_CRYPTO_MNEMONIC_MAX_BYTES], decoded[32], address[BT_CRYPTO_SS58_MAX_BYTES];
    size_t written, decoded_size;
    CALL(bt_crypto_mnemonic_from_entropy(BYTES(entropy_bytes), {phrase, sizeof(phrase)}, &written)); observe({phrase, written});
    CALL(bt_crypto_entropy_from_mnemonic({phrase, written}, {decoded, sizeof(decoded)}, &decoded_size)); REQUIRE(decoded_size == sizeof(entropy_bytes) && std::memcmp(decoded, entropy_bytes, decoded_size) == 0); observe({decoded, decoded_size});
    BtSr25519MiniSecret mini; BtSr25519Keypair derived; BtSr25519PublicKey pub;
    CALL(bt_crypto_mini_secret_from_mnemonic({phrase, written}, {nullptr, 0}, &mini)); observe(BYTES(mini.bytes));
    CALL(bt_crypto_sr25519_keypair_from_mini_secret(&mini, &derived));
    CALL(bt_crypto_sr25519_public_key(&derived, &pub)); observe(BYTES(pub.bytes));
    BtSr25519SignInput signing{BT_LIT("substrate"), BT_LIT("retained benchmark")}; BtSr25519Signature signature;
    CALL(bt_crypto_sr25519_sign(&derived, &signing, &this->entropy, &signature)); observe(BYTES(signature.bytes));
    CALL(bt_crypto_sr25519_verify(&signature, &pub, &signing));
    BtAccountId32 account_id; std::memcpy(account_id.bytes, pub.bytes, 32);
    CALL(bt_crypto_ss58_encode(&account_id, 42, {address, sizeof(address)}, &written)); observe({address, written});
  }

  void order() {
    for (size_t i = 0; i < 2; ++i) {
      BtMetadataProofValue *proof; size_t required; BtH256 digest; BtSlice slice; uint32_t n; uint16_t prefix; uint8_t decimals;
      CALL(bt_metadata_proof_value_init(input(order_proof[i]), input(order_bytes[i]), output(order_workspace[i]), &required, &proof));
      CALL(bt_metadata_proof_value_digest(proof, &digest)); observe(BYTES(digest.bytes)); CALL(bt_metadata_proof_value_spec_name(proof, &slice)); observe(slice);
      CALL(bt_metadata_proof_value_spec_version(proof, &n)); number(n); CALL(bt_metadata_proof_value_base58_prefix(proof, &prefix)); number(prefix); CALL(bt_metadata_proof_value_decimals(proof, &decimals)); number(decimals); CALL(bt_metadata_proof_value_token_symbol(proof, &slice)); observe(slice); CALL(bt_metadata_proof_value_root_per_id(proof, &n)); number(n); CALL(bt_metadata_proof_value_encoded(proof, &slice)); observe(slice);
      auto type_path = [proof](uint32_t type) { BtTypePathCursor cursor; CALL(bt_metadata_proof_value_type_path_cursor_type_init(proof, type, &cursor)); path(cursor); };
      BtTypePathCursor root; CALL(bt_metadata_proof_value_root_path_cursor_init(proof, &root)); path(root);
      BtValueCursor original; CALL(bt_metadata_proof_value_cursor_init(proof, &original)); value(original, type_path);
      alignas(BT_SUBTENSOR_VERSIONED_ORDER_ALIGNMENT) uint8_t workspace[BT_SUBTENSOR_VERSIONED_ORDER_BYTES]; BtSubtensorVersionedOrder *order;
      CALL(bt_subtensor_versioned_order_init(proof, &account, BT_SUBTENSOR_VERSIONED_ORDER_SIGNING_FORM_RAW, {workspace, sizeof(workspace)}, &order));
      BtSubtensorVersionedOrderSigningForm form; CALL(bt_subtensor_versioned_order_signing_form(order, &form)); number(form);
      BtValueCursor cursor; CALL(bt_subtensor_versioned_order_value_cursor_init(order, &cursor)); value(cursor, type_path);
      uint8_t message[1024], bytes[1024], multisignature[65]; size_t written, size;
      CALL(bt_subtensor_versioned_order_signing_payload_encode(order, {bytes, sizeof(bytes)}, &written)); REQUIRE(written == order_bytes[i].size() && std::memcmp(bytes, order_bytes[i].data(), written) == 0); observe({bytes, written});
      CALL(bt_subtensor_versioned_order_signing_message_encode(order, {message, sizeof(message)}, &size)); REQUIRE(size == written && std::memcmp(message, bytes, size) == 0); observe({message, size}); auto signature = sign({message, size});
      CALL(bt_subtensor_versioned_order_multisignature_sr25519_encode(order, &signature, multisignature)); REQUIRE(multisignature[0] == 1 && std::memcmp(multisignature + 1, signature.bytes, 64) == 0); observe(BYTES(multisignature));
    }
  }
};

static uint64_t instructions() {
  rusage_info_v4 usage{};
  REQUIRE(proc_pid_rusage(getpid(), RUSAGE_INFO_V4, reinterpret_cast<rusage_info_t *>(&usage)) == 0);
  REQUIRE(usage.ri_instructions != 0); return usage.ri_instructions;
}

int main(int argc, char **argv) {
  REQUIRE(argc == 2 || argc == 3); Inputs inputs;
  if (std::strcmp(argv[1], "resources") == 0) {
    std::printf("{\"ordinary\":{\"proof_workspace\":%zu,\"signing_workspace\":%zu,\"scratch\":%zu},\"preimage\":{\"proof_workspace\":%zu,\"signing_workspace\":%zu,\"scratch\":%zu},\"shield\":{\"proof_workspace\":%zu,\"signing_workspace\":%zu,\"shield_workspace\":%zu,\"signing_scratch\":%zu,\"encrypt_scratch\":%zu},\"order_proof_workspace\":[%zu,%zu],\"order_workspace\":%u}\n",
      inputs.ordinary.transaction.size(), inputs.ordinary.signing.size(), inputs.ordinary.scratch.size(),
      inputs.with_preimage.transaction.size(), inputs.with_preimage.signing.size(), inputs.with_preimage.scratch.size(),
      inputs.shield.transaction.size(), inputs.shield.signing.size(), inputs.shield_workspace.size(), inputs.shield.scratch.size(), inputs.shield_scratch.size(),
      inputs.order_workspace[0].size(), inputs.order_workspace[1].size(), BT_SUBTENSOR_VERSIONED_ORDER_BYTES);
    return 0;
  }
  REQUIRE(pthread_set_qos_class_self_np(QOS_CLASS_USER_INTERACTIVE, 0) == 0);
  transcript = argc == 3; if (transcript) REQUIRE(std::strcmp(argv[2], "--transcript") == 0);
  uint64_t times[31], counts[31], checksum = 0;
  for (size_t i = 0; i < (transcript ? 1u : 31u); ++i) {
    observed = UINT64_C(1469598103934665603);
    const auto before = instructions(); const auto start = std::chrono::steady_clock::now();
    for (unsigned repeat = 0; repeat < (transcript ? 1u : 16u); ++repeat) {
    if (std::strcmp(argv[1], "ordinary") == 0) inputs.transaction(inputs.ordinary);
    else if (std::strcmp(argv[1], "preimage") == 0) inputs.transaction(inputs.with_preimage);
    else if (std::strcmp(argv[1], "shield") == 0) inputs.shield_operation();
    else if (std::strcmp(argv[1], "order") == 0) inputs.order();
    else if (std::strcmp(argv[1], "keys") == 0) inputs.keys();
    else REQUIRE(false);
    }
    const auto elapsed = std::chrono::steady_clock::now() - start;
    counts[i] = instructions() - before; times[i] = static_cast<uint64_t>(std::chrono::duration_cast<std::chrono::nanoseconds>(elapsed).count());
    if (i == 0) checksum = observed; else REQUIRE(observed == checksum);
  }
  if (transcript) return 0;
  std::printf("{\"operations_per_sample\":16,\"case\":\"%s\",\"checksum\":%llu,\"samples_ns\":[", argv[1], static_cast<unsigned long long>(checksum));
  for (size_t i = 0; i < 31; ++i) std::printf("%s%llu", i ? "," : "", static_cast<unsigned long long>(times[i]));
  std::printf("],\"samples_instructions\":[");
  for (size_t i = 0; i < 31; ++i) std::printf("%s%llu", i ? "," : "", static_cast<unsigned long long>(counts[i]));
  std::printf("]}\n");
}
