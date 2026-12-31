#include "c_api_kat.h"
#include "c_fixtures.h"
#include <stdlib.h>

int runtime_kat(const BtMetadata *metadata) {
  uint8_t payload[512], message[256], output[512], composed[512], proof[16384], digest[32];
  BT_ALIGN(8) uint8_t workspace[65536];
  size_t written = 0u, message_len = 0u, payload_len = 0u, composed_len = 0u, required = 0u, scratch_size = 0u;
  BtMetadataProofTransaction *transaction = NULL;
  BtExtrinsicCursor cursor;
  BtExtrinsicPart part;
  BtBool has_value = 0u;
  BtAccountId32 account;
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
  BtH256 message_hash;

  const BtRuntimeEraInput era_input = {64u, 100u};
  BtRuntimeEraBirth birth;
  BtRuntimeOptionalEra era;
  uint8_t encoded_era[2] = {0xa5u, 0xa5u};
  OK(bt_runtime_extrinsic_era_mortal_encode(&era_input, encoded_era));
  CHECK(encoded_era[0] == 0x45u && encoded_era[1] == 0x02u);
  CHECK(bt_runtime_extrinsic_era_mortal_encode(NULL, encoded_era) == BT_STATUS_INVALID_ARGUMENT);
  CHECK(bt_runtime_extrinsic_era_mortal_encode(&era_input, NULL) == BT_STATUS_INVALID_ARGUMENT);
  {
    BtRuntimeEraInput overlapping = {64u, 100u};
    const BtRuntimeEraInput before = overlapping;
    CHECK(bt_runtime_extrinsic_era_mortal_encode(&overlapping, (uint8_t *)&overlapping) == BT_STATUS_OVERLAPPING_RANGES);
    CHECK(memcmp(&before, &overlapping, sizeof(before)) == 0);
  }
  {
    const BtRuntimeEraInput zero = {0u, 0u};
    OK(bt_runtime_extrinsic_era_mortal_encode(&zero, encoded_era));
    CHECK(encoded_era[0] == 1u && encoded_era[1] == 0u);
  }
  {
    const struct {
      BtRuntimeEraInput input;
      uint8_t encoded[2];
      uint64_t period, phase;
    } cases[] = {
      {{2u, 1u}, {0x11u, 0x00u}, 4u, 1u},
      {{32768u, 20000u}, {0x4eu, 0x9cu}, 32768u, 20000u},
      {{65536u, 65535u}, {0xffu, 0xffu}, 65536u, 65520u},
      {{UINT64_MAX, UINT64_MAX}, {0xffu, 0xffu}, 65536u, 65520u},
    };
    for (size_t i = 0u; i < sizeof(cases) / sizeof(cases[0]); ++i) {
      OK(bt_runtime_extrinsic_era_mortal_encode(&cases[i].input, encoded_era));
      CHECK(memcmp(encoded_era, cases[i].encoded, sizeof(encoded_era)) == 0);
      OK(bt_runtime_extrinsic_era_decode(BT_SLICE(encoded_era, sizeof(encoded_era)), &era, &written));
      CHECK(written == 2u && era.present == 1u && era.value.period == cases[i].period && era.value.phase == cases[i].phase);
    }
  }
  OK(bt_runtime_extrinsic_era_derive(&era_input, &birth));
  CHECK(birth.birth == 100u && birth.period == 64u);
  OK(bt_runtime_extrinsic_era_decode(BT_LIT("\x45\x02"), &era, &written));
  CHECK(written == 2u && era.present == 1u && era.value.period == 64u && era.value.phase == 36u);
  OK(bt_runtime_signing_payload_encode(metadata, INPUT(metadata_call), INPUT(metadata_extension), INPUT(metadata_implicit), BT_MUT_ARRAY(payload), &payload_len));
  CHECK(payload_len == sizeof(metadata_call) + sizeof(metadata_extension) + sizeof(metadata_implicit));
  CHECK(memcmp(payload, metadata_call, sizeof(metadata_call)) == 0);
  CHECK(memcmp(payload + sizeof(metadata_call), metadata_extension, sizeof(metadata_extension)) == 0);
  CHECK(memcmp(payload + sizeof(metadata_call) + sizeof(metadata_extension), metadata_implicit, sizeof(metadata_implicit)) == 0);
  OK(bt_runtime_signing_message_encode(BT_SLICE(payload, payload_len), BT_MUT_ARRAY(message), &message_len));
  CHECK(message_len == payload_len && memcmp(message, payload, message_len) == 0);
  OK(bt_runtime_transaction_signing_message_encode(metadata, INPUT(metadata_call), INPUT(metadata_extension), INPUT(metadata_implicit), BT_MUT_ARRAY(output), &written));
  CHECK(written == message_len && memcmp(output, message, message_len) == 0);
  OK(bt_runtime_bare_extrinsic_encode(metadata, INPUT(metadata_call), BT_MUT_ARRAY(output), &written));
  CHECK(written == 8u && output[0] == 28u && output[1] == 4u && memcmp(output + 2, metadata_call, sizeof(metadata_call)) == 0);
  OK(bt_runtime_extrinsic_cursor_init(metadata, BT_SLICE(output, written), &cursor));
  OK(bt_runtime_extrinsic_cursor_next(&cursor, &part, &has_value));
  CHECK(has_value == 1u && part.kind == BT_EXTRINSIC_PART_CALL && part.encoded.len == sizeof(metadata_call) && memcmp(part.encoded.ptr, metadata_call, sizeof(metadata_call)) == 0);
  OK(bt_runtime_extrinsic_cursor_next(&cursor, &part, &has_value));
  CHECK(has_value == 0u);

  OK(bt_metadata_proof_encode_scratch_size(metadata, &scratch_size));
  uint8_t *scratch = malloc(scratch_size);
  CHECK(scratch != NULL);
  const BtMetadataProofInput proof_input = {
      INPUT(metadata_call), INPUT(metadata_extension), INPUT(metadata_implicit),
      9u, BT_LIT("TAO")};
  OK(bt_metadata_proof_encode(metadata, &proof_input,
      (BtScratch){scratch, scratch_size}, &required, BT_MUT_ARRAY(proof), &written, digest));
  CHECK(memcmp(digest, metadata_digest, 32u) == 0);
  OK(bt_metadata_proof_transaction_init(BT_SLICE(proof, written), INPUT(metadata_call),
      INPUT(metadata_extension), INPUT(metadata_implicit), BT_MUT_ARRAY(workspace), &required, &transaction));
  {
    BtMetadataProofTransactionExtensionCursor extensions;
    BtMetadataProofTransactionExtension item;
    BtRuntimeTransactionExtension *values = malloc(14u * sizeof(*values));
    CHECK(values != NULL);
    uint8_t extension[32], implicit[128];
    size_t extension_written = 0u, implicit_written = 0u;
    OK(bt_metadata_proof_transaction_extension_cursor_init(transaction, &extensions));
    for (size_t i = 0u; i < 14u; ++i) {
      OK(bt_metadata_proof_transaction_extension_cursor_next(&extensions, &item, &has_value));
      CHECK(has_value == 1u);
      values[13u - i] = (BtRuntimeTransactionExtension){item.identifier, item.extension, item.implicit};
    }
    OK(bt_runtime_transaction_extensions_encode(metadata,
        (BtRuntimeTransactionExtensionSlice){values, 14u}, BT_MUT_ARRAY(extension), &extension_written, BT_MUT_ARRAY(implicit), &implicit_written));
    CHECK(extension_written == sizeof(metadata_extension) && memcmp(extension, metadata_extension, extension_written) == 0);
    CHECK(implicit_written == sizeof(metadata_implicit) && memcmp(implicit, metadata_implicit, implicit_written) == 0);
    for (size_t i = 0u; i < 14u; ++i) {
      if (values[i].extension.len == 0u) values[i].extension.ptr = NULL;
      if (values[i].implicit.len == 0u) values[i].implicit.ptr = NULL;
    }
    OK(bt_runtime_transaction_extensions_encode(metadata,
        (BtRuntimeTransactionExtensionSlice){values, 14u}, BT_MUT_ARRAY(extension), &extension_written, BT_MUT_ARRAY(implicit), &implicit_written));
    CHECK(extension_written == sizeof(metadata_extension) && memcmp(extension, metadata_extension, extension_written) == 0);
    CHECK(implicit_written == sizeof(metadata_implicit) && memcmp(implicit, metadata_implicit, implicit_written) == 0);
    uint8_t *nested = malloc(1u);
    CHECK(nested != NULL);
    *nested = 0xa5u;
    for (size_t record = 0u; record < 2u; ++record) {
      for (size_t field = 0u; field < 3u; ++field) {
        BtSlice *span = field == 0u ? &values[record].identifier :
            field == 1u ? &values[record].extension : &values[record].implicit;
        const BtSlice saved = *span;
        for (size_t invalid = 0u; invalid < 6u; ++invalid) {
          memset(extension, 0xa5, sizeof(extension));
          memset(implicit, 0xa5, sizeof(implicit));
          extension_written = 41u;
          implicit_written = 43u;
          span->len = invalid == 5u ? SIZE_MAX : 1u;
          span->ptr = invalid == 0u ? (const uint8_t *)&extension_written :
              invalid == 1u ? (const uint8_t *)&implicit_written :
              invalid == 2u ? extension : invalid == 3u ? implicit : invalid == 4u ? NULL : nested;
          BtRuntimeTransactionExtension before[14];
          memcpy(before, values, sizeof(before));
          const BtStatus status = bt_runtime_transaction_extensions_encode(metadata,
              (BtRuntimeTransactionExtensionSlice){values, 14u}, BT_MUT_ARRAY(extension), &extension_written, BT_MUT_ARRAY(implicit), &implicit_written);
          CHECK(status == (invalid < 4u ? BT_STATUS_OVERLAPPING_RANGES : BT_STATUS_INVALID_ARGUMENT));
          CHECK(extension_written == 41u && implicit_written == 43u && *nested == 0xa5u);
          for (size_t i = 0u; i < sizeof(extension); ++i) CHECK(extension[i] == 0xa5u);
          for (size_t i = 0u; i < sizeof(implicit); ++i) CHECK(implicit[i] == 0xa5u);
          CHECK(memcmp(before, values, sizeof(before)) == 0);
        }
        *span = saved;
      }
    }
    BtRuntimeTransactionExtension before[14];
    memcpy(before, values, sizeof(before));
    CHECK(bt_runtime_transaction_extensions_encode(metadata,
        (BtRuntimeTransactionExtensionSlice){values, SIZE_MAX / sizeof(*values) + 1u}, BT_MUT_ARRAY(extension), &extension_written, BT_MUT_ARRAY(implicit), &implicit_written) == BT_STATUS_INVALID_ARGUMENT);
    CHECK(bt_runtime_transaction_extensions_encode(metadata,
        (BtRuntimeTransactionExtensionSlice){values, 14u}, (BtMutSlice){(uint8_t *)values, sizeof(*values)}, &extension_written, BT_MUT_ARRAY(implicit), &implicit_written) == BT_STATUS_OVERLAPPING_RANGES);
    CHECK(bt_runtime_transaction_extensions_encode(metadata,
        (BtRuntimeTransactionExtensionSlice){values, 14u}, BT_MUT_ARRAY(extension), &values[1].identifier.len, BT_MUT_ARRAY(implicit), &implicit_written) == BT_STATUS_OVERLAPPING_RANGES);
    CHECK(memcmp(before, values, sizeof(before)) == 0);
    CHECK(extension_written == 41u && implicit_written == 43u);
    for (size_t i = 0u; i < sizeof(extension); ++i) CHECK(extension[i] == 0xa5u);
    for (size_t i = 0u; i < sizeof(implicit); ++i) CHECK(implicit[i] == 0xa5u);
    free(nested);
    free(values);
  }
  memcpy(seed.bytes, ed25519_seed, 32u);
  memcpy(mini_secret.bytes, sr25519_seed, 32u);
  memcpy(entropy.bytes, sr25519_entropy, 32u);
  memcpy(private_key.bytes, ecdsa_private_key, 32u);
  OK(bt_crypto_ed25519_public_key_derive(&seed, &ed_public));
  OK(bt_crypto_ed25519_sign(&seed, BT_SLICE(message, message_len), &ed_signature));
  OK(bt_crypto_sr25519_keypair_from_mini_secret(&mini_secret, &keypair));
  OK(bt_crypto_sr25519_public_key(&keypair, &sr_public));
  const BtSr25519SignInput sr_input = {BT_LIT("substrate"), BT_SLICE(message, message_len)};
  OK(bt_crypto_sr25519_sign(&keypair, &sr_input, &entropy, &sr_signature));
  OK(bt_crypto_blake2_256_hash(BT_SLICE(message, message_len), message_hash.bytes));
  OK(bt_crypto_ecdsa_sign(&private_key, &message_hash, &signature_ecdsa));
  const BtRuntimeTransaction runtime_tx = {
      INPUT(metadata_call), INPUT(metadata_extension), INPUT(metadata_implicit)};
  for (uint8_t scheme = 0u; scheme < 3u; ++scheme) {
    const uint8_t *signature = NULL;
    size_t signature_len = 0u;
    switch (scheme) {
      case 0u:
        memcpy(account.bytes, ed_public.bytes, 32u);
        signature = ed_signature.bytes;
        signature_len = sizeof(ed_signature.bytes);
        OK(bt_runtime_signed_extrinsic_ed25519_encode(metadata, &runtime_tx, &account, &ed_signature, BT_MUT_ARRAY(output), &written));
        OK(bt_runtime_extrinsic_ed25519_sign(metadata, INPUT(metadata_call), INPUT(metadata_extension), INPUT(metadata_implicit), &seed, BT_MUT_ARRAY(composed), &composed_len));
        break;
      case 1u:
        memcpy(account.bytes, sr_public.bytes, 32u);
        signature = sr_signature.bytes;
        signature_len = sizeof(sr_signature.bytes);
        OK(bt_runtime_signed_extrinsic_sr25519_encode(metadata, &runtime_tx, &account, &sr_signature, BT_MUT_ARRAY(output), &written));
        OK(bt_runtime_extrinsic_sr25519_sign(metadata, &runtime_tx, &keypair, &entropy, BT_MUT_ARRAY(composed), &composed_len));
        break;
      case 2u:
        OK(bt_crypto_blake2_256_hash(INPUT(ecdsa_compressed_public_key), account.bytes));
        signature = signature_ecdsa.bytes;
        signature_len = sizeof(signature_ecdsa.bytes);
        OK(bt_runtime_signed_extrinsic_ecdsa_encode(metadata, &runtime_tx, &account, &signature_ecdsa, BT_MUT_ARRAY(output), &written));
        OK(bt_runtime_extrinsic_ecdsa_sign(metadata, INPUT(metadata_call), INPUT(metadata_extension), INPUT(metadata_implicit), &private_key, BT_MUT_ARRAY(composed), &composed_len));
        break;
    }
    CHECK(composed_len == written && memcmp(composed, output, written) == 0);
    CHECK(output[2] == 0x84u && output[3] == 0u && memcmp(output + 4, account.bytes, 32u) == 0);
    CHECK(output[36] == scheme && memcmp(output + 37, signature, signature_len) == 0);
    OK(bt_runtime_extrinsic_cursor_init(metadata, BT_SLICE(output, written), &cursor));
    OK(bt_runtime_extrinsic_cursor_next(&cursor, &part, &has_value));
    CHECK(has_value == 1u && part.kind == BT_EXTRINSIC_PART_ADDRESS && part.encoded.len == 33u && memcmp(part.encoded.ptr + 1, account.bytes, 32u) == 0);
    OK(bt_runtime_extrinsic_cursor_next(&cursor, &part, &has_value));
    CHECK(has_value == 1u && part.kind == BT_EXTRINSIC_PART_SIGNATURE && part.encoded.len == signature_len + 1u && memcmp(part.encoded.ptr + 1, signature, signature_len) == 0);
    OK(bt_runtime_proof_extrinsic_cursor_init(transaction, BT_SLICE(output, written), &cursor));
    size_t parts = 0u, bytes = 0u;
    for (;;) {
      OK(bt_runtime_extrinsic_cursor_next(&cursor, &part, &has_value));
      if (!has_value) break;
      ++parts;
      bytes += part.encoded.len;
      if (part.kind == BT_EXTRINSIC_PART_CALL)
        CHECK(part.encoded.len == sizeof(metadata_call) && memcmp(part.encoded.ptr, metadata_call, sizeof(metadata_call)) == 0);
    }
    CHECK(parts == 17u && bytes == written - 3u);
  }
  {
    BtBool has_raw_tag = BT_BOOL_FALSE;
    uint8_t raw_tag = 0xffu;
    uint8_t raw_addr[106];
    uint8_t raw_out[512];
    size_t raw_written = 0u;
    OK(bt_runtime_raw_address_tag(metadata, &has_raw_tag, &raw_tag));
    CHECK(has_raw_tag == BT_BOOL_TRUE && raw_tag == 2u);
    memset(raw_addr, 0x3cu, sizeof(raw_addr));
    OK(bt_runtime_signed_extrinsic_raw_encode(
        metadata, &runtime_tx, INPUT(raw_addr),
        BT_RUNTIME_SIGNATURE_SCHEME_SR25519,
        BT_SLICE(sr_signature.bytes, sizeof(sr_signature.bytes)),
        BT_MUT_ARRAY(raw_out), &raw_written));
    CHECK(raw_written > sizeof(raw_addr) + sizeof(sr_signature.bytes));
  }
  free(scratch);
  {
    uint8_t *changed = malloc(sizeof(metadata_bytes));
    BT_ALIGN(8) uint8_t changed_workspace[148850u];
    const BtMetadata *source = NULL;
    CHECK(changed != NULL);
    CHECK(metadata_bytes[METADATA_EXTRINSIC_VERSIONS_OFFSET] == 4u && metadata_bytes[METADATA_EXTRINSIC_VERSIONS_OFFSET + 1u] == 5u);
    CHECK(metadata_bytes[METADATA_EXTENSION_VERSION_OFFSET] == 0u);
    CHECK(memcmp(metadata_bytes + METADATA_ECDSA_NAME_OFFSET, "Ecdsa", 5u) == 0);
    CHECK(metadata_bytes[METADATA_U8_PRIMITIVE_OFFSET] == 3u);
    for (uint8_t changed_case = 0u; changed_case < 5u; ++changed_case) {
      memcpy(changed, metadata_bytes, sizeof(metadata_bytes));
      switch (changed_case) {
        case 0u: changed[METADATA_EXTRINSIC_VERSIONS_OFFSET] = 5u; changed[METADATA_EXTRINSIC_VERSIONS_OFFSET + 1u] = 4u; break;
        case 1u: changed[METADATA_EXTRINSIC_VERSIONS_OFFSET] = 5u; changed[METADATA_EXTRINSIC_VERSIONS_OFFSET + 1u] = 3u; break;
        case 2u: changed[METADATA_EXTENSION_VERSION_OFFSET] = 1u; break;
        case 3u: memcpy(changed + METADATA_ECDSA_NAME_OFFSET, "Other", 5u); break;
        case 4u: changed[METADATA_U8_PRIMITIVE_OFFSET] = 9u; break;
      }
      OK(bt_metadata_init(BT_SLICE(changed, sizeof(metadata_bytes)), BT_MUT_ARRAY(changed_workspace), &required, &source));
      if (changed_case == 1u || changed_case == 2u) {
        required = 0xa5u;
        CHECK(bt_metadata_proof_encode_scratch_size(source, &required) == BT_STATUS_RUNTIME_UNSUPPORTED_EXTRINSIC_VERSION);
        CHECK(required == 0xa5u);
        memset(digest, 0xa5, sizeof(digest));
        CHECK(bt_metadata_hash(source, 9u, BT_LIT("TAO"), (BtScratch){NULL, 0u}, digest) == BT_STATUS_RUNTIME_UNSUPPORTED_EXTRINSIC_VERSION);
        for (size_t i = 0u; i < sizeof(digest); ++i) CHECK(digest[i] == 0xa5u);
      }
      OK(bt_runtime_bare_extrinsic_encode(source, INPUT(metadata_call), BT_MUT_ARRAY(output), &written));
      CHECK(output[1] == (changed_case == 1u ? 5u : 4u));
      OK(bt_runtime_extrinsic_cursor_init(source, BT_SLICE(output, written), &cursor));
      OK(bt_runtime_extrinsic_cursor_next(&cursor, &part, &has_value));
      CHECK(has_value == 1u && part.kind == BT_EXTRINSIC_PART_CALL && part.encoded.len == sizeof(metadata_call));
      CHECK(memcmp(part.encoded.ptr, metadata_call, sizeof(metadata_call)) == 0);
      OK(bt_runtime_extrinsic_cursor_next(&cursor, &part, &has_value));
      CHECK(has_value == 0u);
      const uint8_t unsupported[] = {0x44u, 0x85u, 0xc4u, 0xc5u};
      for (size_t i = 0u; i < sizeof(unsupported); ++i) {
        output[1] = unsupported[i];
        const BtExtrinsicCursor before = cursor;
        CHECK(bt_runtime_extrinsic_cursor_init(source, BT_SLICE(output, written), &cursor) == BT_STATUS_RUNTIME_UNSUPPORTED_EXTRINSIC_VERSION);
        CHECK(memcmp(&before, &cursor, sizeof(cursor)) == 0);
      }
      {
        uint8_t general_v5[256];
        const size_t body_len = 2u + sizeof(metadata_extension) + sizeof(metadata_call);
        size_t prefix_len = 0u;
        OK(bt_scale_compact_u64_encode((uint64_t)body_len, BT_MUT_ARRAY(general_v5), &prefix_len));
        general_v5[prefix_len] = 0x45u;
        general_v5[prefix_len + 1u] = 1u;
        memcpy(general_v5 + prefix_len + 2u, metadata_extension, sizeof(metadata_extension));
        memcpy(general_v5 + prefix_len + 2u + sizeof(metadata_extension), metadata_call, sizeof(metadata_call));
        const BtExtrinsicCursor before = cursor;
        CHECK(bt_runtime_extrinsic_cursor_init(source, BT_SLICE(general_v5, prefix_len + body_len), &cursor) == BT_STATUS_RUNTIME_UNSUPPORTED_EXTRINSIC_VERSION);
        CHECK(memcmp(&before, &cursor, sizeof(cursor)) == 0);
        general_v5[prefix_len + 1u] = 0u;
        const BtStatus gv5_status = bt_runtime_extrinsic_cursor_init(source, BT_SLICE(general_v5, prefix_len + body_len), &cursor);
        if (changed_case == 2u) {
          CHECK(gv5_status == BT_STATUS_RUNTIME_UNSUPPORTED_EXTRINSIC_VERSION);
        } else {
          CHECK(gv5_status == BT_STATUS_OK);
          size_t gv5_parts = 0u;
          for (;;) {
            OK(bt_runtime_extrinsic_cursor_next(&cursor, &part, &has_value));
            if (!has_value) break;
            ++gv5_parts;
          }
          CHECK(gv5_parts == 15u);
        }
      }
      memset(output, 0xa5, sizeof(output));
      written = 0xa5u;
      const BtStatus encode_status = bt_runtime_signed_extrinsic_ed25519_encode(source, &runtime_tx, &account, &ed_signature, BT_MUT_ARRAY(output), &written);
      if (changed_case == 0u || changed_case == 3u) {
        CHECK(encode_status == BT_STATUS_OK && output[2] == 0x84u);
        OK(bt_runtime_extrinsic_cursor_init(source, BT_SLICE(output, written), &cursor));
        size_t parts = 0u;
        for (;;) {
          OK(bt_runtime_extrinsic_cursor_next(&cursor, &part, &has_value));
          if (!has_value) break;
          ++parts;
        }
        CHECK(parts == 17u);
      } else {
        CHECK(encode_status == (changed_case == 4u ? BT_STATUS_RUNTIME_METADATA_MISMATCH : BT_STATUS_RUNTIME_UNSUPPORTED_EXTRINSIC_VERSION));
        CHECK(written == 0xa5u);
        for (size_t i = 0u; i < sizeof(output); ++i) CHECK(output[i] == 0xa5u);
      }
      if (changed_case == 3u) {
        memset(output, 0xa5, sizeof(output));
        written = 0xa5u;
        CHECK(bt_runtime_signed_extrinsic_ecdsa_encode(source, &runtime_tx, &account, &signature_ecdsa, BT_MUT_ARRAY(output), &written) == BT_STATUS_RUNTIME_METADATA_MISMATCH);
        CHECK(written == 0xa5u);
        for (size_t i = 0u; i < sizeof(output); ++i) CHECK(output[i] == 0xa5u);
      }
    }
    free(changed);
  }
  {
    BtNetUid netuid = {42u}, returned;
    BtNetUidStorageIndex index;
    uint8_t mecid = 0u;
    OK(bt_subtensor_mechanism_storage_index_encode(&netuid, 1u, &index));
    CHECK(index.value == 4138u);
    OK(bt_subtensor_mechanism_storage_index_decode(&index, &returned, &mecid));
    CHECK(returned.value == 42u && mecid == 1u);
    index.value = 0xa5a5u;
    CHECK(bt_subtensor_mechanism_storage_index_encode(&netuid, 16u, &index) == BT_STATUS_SUBTENSOR_INVALID_MECHANISM);
    CHECK(index.value == 0xa5a5u);
    const BtNetUid invalid_netuid = {4096u};
    CHECK(bt_subtensor_mechanism_storage_index_encode(&invalid_netuid, 0u, &index) == BT_STATUS_SUBTENSOR_INVALID_NETUID);
    CHECK(index.value == 0xa5a5u);
    OK(bt_subtensor_mechanism_storage_index_encode(&netuid, 1u, &index));
    for (uint8_t i = 0u; i < 32u; ++i) account.bytes[i] = i;
    const BtUid uids[] = {{1u}, {257u}, {65535u}};
    const BtWeight values[] = {{0u}, {32768u}, {65535u}};
    const uint16_t salt[] = {2u, 258u, 65534u};
    const uint8_t expected[32] = {
      0x36,0xd6,0xe7,0x1c,0x2e,0x6d,0xf8,0xd0,0xb6,0x63,0xae,0x70,0x3e,0x1b,0xf9,0x4f,
      0x0e,0x56,0x80,0x8f,0xa1,0x57,0x2b,0x59,0x39,0x77,0xaf,0x04,0x7d,0x5d,0x6f,0xbe};
    OK(bt_subtensor_weights_commit_hash(&account, &index,
        (BtUidSlice){uids, 3u}, (BtWeightSlice){values, 3u},
        (BtU16Slice){salt, 3u}, UINT64_C(0x0102030405060708), digest));
    CHECK(memcmp(digest, expected, 32u) == 0);
    const uint8_t expected_netuid[32] = {
      0xf3,0xa6,0x4e,0x89,0xda,0x03,0xa9,0xa5,0x1a,0xcf,0xa0,0xd6,0xae,0xcc,0xec,0x32,
      0x0a,0x93,0xe3,0x2d,0x6d,0x3f,0x1b,0xe2,0x51,0x7b,0x92,0x18,0x2a,0xa3,0x0a,0x34};
    index.value = 42u;
    OK(bt_subtensor_weights_commit_hash(&account, &index,
        (BtUidSlice){uids, 3u}, (BtWeightSlice){values, 3u},
        (BtU16Slice){salt, 3u}, UINT64_C(0x0102030405060708), digest));
    CHECK(memcmp(digest, expected_netuid, 32u) == 0);
    memset(digest, 0xa5, sizeof(digest));
    CHECK(bt_subtensor_weights_commit_hash(&account, &index,
        (BtUidSlice){uids, 3u}, (BtWeightSlice){values, 2u},
        (BtU16Slice){salt, 3u}, UINT64_C(0x0102030405060708), digest) ==
        BT_STATUS_SUBTENSOR_WEIGHT_VEC_NOT_EQUAL_SIZE);
    for (size_t i = 0u; i < sizeof(digest); ++i) CHECK(digest[i] == 0xa5u);
    const BtUid input_uids[] = {{10u}, {11u}, {12u}};
    const BtWeight input_values[] = {{100u}, {20u}, {10u}};
    uint8_t derive_scratch[8192];
    CHECK(bt_subtensor_weights_derive_scratch_len() == sizeof(derive_scratch));
    CHECK(bt_subtensor_weights_derive_scratch_align() == 1u);
    const BtWeightConstraint constraint = {32768u, 3u};
    BtUid output_uids[3];
    BtWeight output_values[3];
    OK(bt_subtensor_weights_derive((BtUidSlice){input_uids, 3u},
        (BtWeightSlice){input_values, 3u}, &constraint,
        BT_SCRATCH_ARRAY(derive_scratch),
        (BtUidMutSlice){output_uids, 3u}, (BtWeightMutSlice){output_values, 3u}, &written));
    CHECK(written == 3u && memcmp(output_uids, input_uids, sizeof(input_uids)) == 0);
    CHECK(output_values[0].value == 65535u && output_values[1].value == 43690u && output_values[2].value == 21845u);
    memset(output_uids, 0xa5, sizeof(output_uids));
    memset(output_values, 0xa5, sizeof(output_values));
    written = 0xa5u;
    const BtWeightConstraint impossible = {20000u, 3u};
    CHECK(bt_subtensor_weights_derive((BtUidSlice){input_uids, 3u},
        (BtWeightSlice){input_values, 3u}, &impossible,
        BT_SCRATCH_ARRAY(derive_scratch),
        (BtUidMutSlice){output_uids, 3u}, (BtWeightMutSlice){output_values, 3u}, &written) == BT_STATUS_SUBTENSOR_MAX_WEIGHT_EXCEEDED);
    CHECK(written == 0xa5u);
    for (size_t i = 0u; i < 3u; ++i) CHECK(output_uids[i].value == 0xa5a5u && output_values[i].value == 0xa5a5u);
  }
  {
    const BtUid uids[] = {{1u}, {2u}, {65535u}};
    const BtWeight zeros[] = {{0u}, {0u}, {0u}};
    const BtWeight mixed[] = {{9u}, {0u}, {0u}};
    const BtWeightConstraint zero_constraint = {0u, 0u};
    const BtWeightConstraint full_row_constraint = {65535u, 2u};
    uint8_t raw[8194];
    memset(raw, 0xa5, sizeof(raw));
    BtScratch row_scratch = {raw + 1u, 8192u};
    BtUid output_uids[3];
    BtWeight output_values[3];
    memset(output_uids, 0xa5, sizeof(output_uids));
    memset(output_values, 0xa5, sizeof(output_values));
    written = 0xa5u;
    OK(bt_subtensor_weights_derive((BtUidSlice){NULL, 0u},
        (BtWeightSlice){NULL, 0u}, &zero_constraint, row_scratch,
        (BtUidMutSlice){NULL, 0u}, (BtWeightMutSlice){NULL, 0u}, &written));
    CHECK(written == 0u);
    OK(bt_subtensor_weights_derive((BtUidSlice){uids, 3u},
        (BtWeightSlice){zeros, 3u}, &zero_constraint, row_scratch,
        (BtUidMutSlice){output_uids, 3u}, (BtWeightMutSlice){output_values, 3u}, &written));
    CHECK(written == 3u && memcmp(output_uids, uids, sizeof(uids)) == 0);
    for (size_t i = 0u; i < 3u; ++i) CHECK(output_values[i].value == 0u);
    OK(bt_subtensor_weights_derive((BtUidSlice){uids, 3u},
        (BtWeightSlice){mixed, 3u}, &full_row_constraint, row_scratch,
        (BtUidMutSlice){output_uids, 3u}, (BtWeightMutSlice){output_values, 3u}, &written));
    CHECK(written == 3u && memcmp(output_uids, uids, sizeof(uids)) == 0);
    CHECK(output_values[0].value == 65535u && output_values[1].value == 0u && output_values[2].value == 0u);
    CHECK(raw[0] == 0xa5u && raw[sizeof(raw) - 1u] == 0xa5u);
    memset(output_uids, 0xa5, sizeof(output_uids));
    memset(output_values, 0xa5, sizeof(output_values));
    written = 0xa5u;
    CHECK(bt_subtensor_weights_derive((BtUidSlice){uids, 3u},
        (BtWeightSlice){mixed, 3u}, &full_row_constraint, row_scratch,
        (BtUidMutSlice){output_uids, 2u}, (BtWeightMutSlice){output_values, 3u}, &written) == BT_STATUS_OUTPUT_TOO_SMALL);
    CHECK(written == 3u);
    for (size_t i = 0u; i < 3u; ++i) CHECK(output_uids[i].value == 0xa5a5u && output_values[i].value == 0xa5a5u);
    written = 0xa5u;
    CHECK(bt_subtensor_weights_derive((BtUidSlice){uids, 3u},
        (BtWeightSlice){mixed, 3u}, &full_row_constraint,
        (BtScratch){raw + 1u, 8191u},
        (BtUidMutSlice){output_uids, 3u}, (BtWeightMutSlice){output_values, 3u}, &written) == BT_STATUS_INSUFFICIENT_SCRATCH);
    CHECK(written == 0xa5u);
    for (size_t i = 0u; i < 3u; ++i) CHECK(output_uids[i].value == 0xa5a5u && output_values[i].value == 0xa5a5u);
  }
  {
    union {
      BtWeightConstraint constraint;
      BtUid uids[4100];
      BtWeight values[4100];
      size_t written;
      uint8_t bytes[8200];
    } shared;
    uint8_t before[sizeof(shared)];
    const BtUid uids[] = {{1u}, {2u}, {65535u}};
    const BtWeight values[] = {{1u}, {1u}, {1u}};
    const BtWeightConstraint constraint = {65535u, 0u};
    BtUid output_uids[3];
    BtWeight output_values[3];
    for (unsigned alias = 0u; alias < 7u; ++alias) {
      memset(&shared, 0xa5, sizeof(shared));
      const BtWeightConstraint *input_constraint = &constraint;
      BtUidSlice input_uids = {uids, 3u};
      BtWeightSlice input_values = {values, 3u};
      BtUidMutSlice result_uids = {output_uids, 3u};
      BtWeightMutSlice result_values = {output_values, 3u};
      size_t *result_written = &written;
      switch (alias) {
        case 0u: shared.constraint = constraint; input_constraint = &shared.constraint; break;
        case 1u: memcpy(shared.uids, uids, sizeof(uids)); input_uids.ptr = shared.uids; break;
        case 2u: memcpy(shared.values, values, sizeof(values)); input_values.ptr = shared.values; break;
        case 3u: result_uids.ptr = shared.uids; break;
        case 4u: result_values.ptr = shared.values; break;
        case 5u: shared.written = 0xa5u; result_written = &shared.written; break;
        case 6u: result_uids.ptr = &shared.uids[4096]; break;
      }
      memcpy(before, &shared, sizeof(shared));
      memset(output_uids, 0xa5, sizeof(output_uids));
      memset(output_values, 0xa5, sizeof(output_values));
      written = 0xa5u;
      CHECK(bt_subtensor_weights_derive(input_uids, input_values, input_constraint,
          (BtScratch){shared.bytes, sizeof(shared)}, result_uids, result_values, result_written) == BT_STATUS_OVERLAPPING_RANGES);
      CHECK(memcmp(before, &shared, sizeof(shared)) == 0 && written == 0xa5u);
      for (size_t i = 0u; i < 3u; ++i) CHECK(output_uids[i].value == 0xa5a5u && output_values[i].value == 0xa5a5u);
    }
  }
  const int order_result = versioned_order_kat(metadata);
  if (order_result != 0) return order_result;
  return signing_transaction_kat(metadata);
}
