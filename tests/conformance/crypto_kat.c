#include "c_api_kat.h"
#include "c_fixtures.h"

int crypto_kat(void) {
  uint8_t digest[32], buffer[256];
  BittensorMetalBool equal = BITTENSOR_METAL_FALSE;
  BittensorMetalSlice text;
  size_t written = 0u;
  OK(bittensor_metal_status_name(BITTENSOR_METAL_STATUS_SCALE_MALFORMED, &text));
  CHECK(text.len == sizeof("BITTENSOR_METAL_STATUS_SCALE_MALFORMED") - 1u);
  CHECK(memcmp(text.ptr, "BITTENSOR_METAL_STATUS_SCALE_MALFORMED", text.len) == 0);
  const BittensorMetalSlice before_unknown = text;
  CHECK(bittensor_metal_status_name(UINT32_MAX, &text) == BITTENSOR_METAL_STATUS_INVALID_ARGUMENT);
  CHECK(text.ptr == before_unknown.ptr && text.len == before_unknown.len);
  OK(bittensor_metal_version(&text));
  CHECK(text.len == sizeof(BITTENSOR_METAL_VERSION_STRING) - 1u);
  CHECK(memcmp(text.ptr, BITTENSOR_METAL_VERSION_STRING, text.len) == 0);

  OK(bittensor_metal_crypto_blake2_256_hash(INPUT(blake2b_input), digest));
  CHECK(memcmp(digest, blake2b_256, 32u) == 0);
  OK(bittensor_metal_crypto_blake2_128_hash(INPUT(blake2b_input), digest));
  CHECK(memcmp(digest, blake2b_128, 16u) == 0);
  OK(bittensor_metal_crypto_keccak_256_hash(INPUT(keccak_256_input), digest));
  CHECK(memcmp(digest, keccak_256_digest, 32u) == 0);
  OK(bittensor_metal_crypto_sha2_256_hash(INPUT(sha256_input), digest));
  CHECK(memcmp(digest, sha256_digest, 32u) == 0);
  OK(bittensor_metal_crypto_sha3_256_hash(INPUT(sha3_256_input), digest));
  CHECK(memcmp(digest, sha3_256_digest, 32u) == 0);
  OK(bittensor_metal_crypto_twox_128_hash(INPUT(twox_input), digest));
  CHECK(memcmp(digest, twox_digest, 16u) == 0);
  OK(bittensor_metal_crypto_twox_64_hash(INPUT(twox_input), digest));
  CHECK(memcmp(digest, twox_digest, 8u) == 0);
  OK(bittensor_metal_crypto_twox_256_hash(INPUT(twox_256_input), digest));
  CHECK(memcmp(digest, twox_256_digest, sizeof(twox_256_digest)) == 0);

  {
    BittensorMetalSr25519MiniSecret secret;
    BittensorMetalBip39EnglishWordRange range;
    OK(bittensor_metal_crypto_mnemonic_from_entropy(INPUT(mnemonic_entropy), BITTENSOR_METAL_BUF(buffer), &written));
    CHECK(written == sizeof(mnemonic_text) && memcmp(buffer, mnemonic_text, written) == 0);
    OK(bittensor_metal_crypto_entropy_from_mnemonic(INPUT(mnemonic_text), BITTENSOR_METAL_BUF(buffer), &written));
    CHECK(written == sizeof(mnemonic_entropy) && memcmp(buffer, mnemonic_entropy, written) == 0);
    OK(bittensor_metal_crypto_mini_secret_from_mnemonic(INPUT(mnemonic_text), BITTENSOR_METAL_LIT(""), &secret));
    CHECK(memcmp(secret.bytes, mnemonic_seed, 32u) == 0);
    OK(bittensor_metal_crypto_bip39_english_word(0u, &text));
    CHECK(text.len == 7u && memcmp(text.ptr, "abandon", 7u) == 0);
    OK(bittensor_metal_crypto_bip39_english_prefix_range(BITTENSOR_METAL_LIT("aban"), &range));
    CHECK(range.first == 0u && range.end == 1u);
    OK(bittensor_metal_crypto_zeroize(BITTENSOR_METAL_BUF(secret.bytes)));
  }
  {
    BittensorMetalEd25519Seed seed, parent, child;
    BittensorMetalEd25519PublicKey public_key;
    BittensorMetalEd25519Signature signature;
    BittensorMetalChainCode cc;
    memcpy(seed.bytes, ed25519_seed, sizeof(seed.bytes));
    OK(bittensor_metal_crypto_ed25519_public_key_derive(&seed, &public_key));
    CHECK(memcmp(public_key.bytes, ed25519_public, 32u) == 0);
    OK(bittensor_metal_crypto_ed25519_sign(&seed, INPUT(ed25519_message), &signature));
    CHECK(memcmp(signature.bytes, ed25519_signature, 64u) == 0);
    OK(bittensor_metal_crypto_ed25519_verify(&signature, &public_key, INPUT(ed25519_message)));
    signature.bytes[32] ^= 1u;
    CHECK(bittensor_metal_crypto_ed25519_verify(&signature, &public_key, INPUT(ed25519_message)) ==
          BITTENSOR_METAL_STATUS_CRYPTO_VERIFICATION_FAILED);
    OK(bittensor_metal_crypto_ed25519_seed_from_uri(BITTENSOR_METAL_LIT("//Alice"), &parent));
    OK(bittensor_metal_crypto_ed25519_path_derive(&parent, BITTENSOR_METAL_LIT("//0"), &child));
    OK(bittensor_metal_crypto_ed25519_public_key_derive(&child, &public_key));
    CHECK(memcmp(public_key.bytes, ed25519_derived_public, 32u) == 0);
    OK(bittensor_metal_crypto_junction_chain_code_derive(BITTENSOR_METAL_LIT("0"), &cc));
    for (size_t i = 0u; i < sizeof(cc.bytes); ++i) CHECK(cc.bytes[i] == 0u);
    OK(bittensor_metal_crypto_ed25519_hard_derive(&parent, &cc, &seed));
    CHECK(memcmp(seed.bytes, child.bytes, 32u) == 0);
  }
  {
    BittensorMetalSr25519MiniSecret mini_secret;
    BittensorMetalSr25519Keypair parent, child, from_path;
    BittensorMetalSr25519PublicKey public_key, path_public;
    BittensorMetalSr25519Signature signature;
    BittensorMetalSr25519SigningEntropy entropy;
    const BittensorMetalSr25519SignInput input = {INPUT(sr25519_ctx), INPUT(sr25519_msg)};
    BittensorMetalChainCode cc;
    memcpy(mini_secret.bytes, sr25519_seed, 32u);
    memcpy(entropy.bytes, sr25519_entropy, 32u);
    OK(bittensor_metal_crypto_sr25519_keypair_from_mini_secret(&mini_secret, &parent));
    OK(bittensor_metal_crypto_sr25519_public_key(&parent, &public_key));
    CHECK(memcmp(public_key.bytes, sr25519_public, 32u) == 0);
    OK(bittensor_metal_crypto_sr25519_sign(&parent, &input, &entropy, &signature));
    CHECK(memcmp(signature.bytes, sr25519_signature, 64u) == 0);
    OK(bittensor_metal_crypto_sr25519_verify(&signature, &public_key, &input));
    signature.bytes[32] ^= 1u;
    CHECK(bittensor_metal_crypto_sr25519_verify(&signature, &public_key, &input) ==
          BITTENSOR_METAL_STATUS_CRYPTO_VERIFICATION_FAILED);
    memcpy(mini_secret.bytes, sr25519_hard_seed, 32u);
    OK(bittensor_metal_crypto_sr25519_keypair_from_mini_secret(&mini_secret, &parent));
    memcpy(cc.bytes, sr25519_hard_cc, 32u);
    OK(bittensor_metal_crypto_sr25519_hard_derive(&parent, &cc, &child));
    OK(bittensor_metal_crypto_sr25519_public_key(&child, &public_key));
    CHECK(memcmp(public_key.bytes, sr25519_hard_public, 32u) == 0);
    memcpy(cc.bytes, sr25519_soft_cc, 32u);
    OK(bittensor_metal_crypto_sr25519_soft_derive(&parent, &cc, &child));
    OK(bittensor_metal_crypto_sr25519_public_key(&child, &public_key));
    CHECK(memcmp(public_key.bytes, sr25519_soft_public, 32u) == 0);
    {
      struct KeypairStorage {
        uint8_t before;
        BittensorMetalSr25519Keypair value;
        uint8_t after;
      };
      BITTENSOR_METAL_ALIGN(8) struct KeypairStorage unaligned;
      memset(&unaligned, 0xa5, sizeof(unaligned));
      unaligned.after = 0x5au;
      CHECK(((uintptr_t)&unaligned.value & 7u) == 1u);
      OK(bittensor_metal_crypto_sr25519_soft_derive(&parent, &cc, &unaligned.value));
      CHECK(memcmp(unaligned.value.bytes, child.bytes, sizeof(child.bytes)) == 0);
      CHECK(unaligned.before == 0xa5u && unaligned.after == 0x5au);
    }
    OK(bittensor_metal_crypto_sr25519_keypair_from_uri(BITTENSOR_METAL_LIT("//Alice"), &parent));
    OK(bittensor_metal_crypto_sr25519_path_derive(&parent, BITTENSOR_METAL_LIT("/0"), &from_path));
    OK(bittensor_metal_crypto_junction_chain_code_derive(BITTENSOR_METAL_LIT("0"), &cc));
    OK(bittensor_metal_crypto_sr25519_soft_derive(&parent, &cc, &child));
    OK(bittensor_metal_crypto_sr25519_public_key(&child, &public_key));
    OK(bittensor_metal_crypto_sr25519_public_key(&from_path, &path_public));
    CHECK(memcmp(public_key.bytes, path_public.bytes, 32u) == 0);
    {
      BittensorMetalSr25519Keypair bob, rejected, preserved;
      OK(bittensor_metal_crypto_sr25519_keypair_from_uri(BITTENSOR_METAL_LIT("//Bob"), &bob));
      for (unsigned kind = 0u; kind < 3u; ++kind) {
        rejected = parent;
        if (kind == 0u) memcpy(rejected.bytes + 64u, bob.bytes + 64u, 32u);
        else if (kind == 1u) memset(rejected.bytes, 0xff, 32u);
        else memset(rejected.bytes, 0, 32u);
        preserved = rejected;
        memset(public_key.bytes, 0xa5, sizeof(public_key.bytes));
        memset(signature.bytes, 0xa5, sizeof(signature.bytes));
        CHECK(bittensor_metal_crypto_sr25519_public_key(&rejected, &public_key) == BITTENSOR_METAL_STATUS_CRYPTO_MALFORMED);
        CHECK(bittensor_metal_crypto_sr25519_sign(&rejected, &input, &entropy, &signature) == BITTENSOR_METAL_STATUS_CRYPTO_MALFORMED);
        for (size_t i = 0u; i < sizeof(public_key.bytes); ++i) CHECK(public_key.bytes[i] == 0xa5u);
        for (size_t i = 0u; i < sizeof(signature.bytes); ++i) CHECK(signature.bytes[i] == 0xa5u);
        CHECK(memcmp(rejected.bytes, preserved.bytes, sizeof(rejected.bytes)) == 0);
      }
      memset(rejected.bytes, 0, sizeof(rejected.bytes));
      OK(bittensor_metal_crypto_sr25519_public_key(&rejected, &public_key));
      for (size_t i = 0u; i < sizeof(public_key.bytes); ++i) CHECK(public_key.bytes[i] == 0u);
      OK(bittensor_metal_crypto_sr25519_sign(&rejected, &input, &entropy, &signature));
      OK(bittensor_metal_crypto_sr25519_verify(&signature, &public_key, &input));
      OK(bittensor_metal_crypto_zeroize(BITTENSOR_METAL_BUF(bob.bytes)));
      OK(bittensor_metal_crypto_zeroize(BITTENSOR_METAL_BUF(rejected.bytes)));
      OK(bittensor_metal_crypto_zeroize(BITTENSOR_METAL_BUF(preserved.bytes)));
    }
  }
  {
    BittensorMetalEcdsaPrivateKey private_key;
    BittensorMetalH256 message_hash;
    BittensorMetalEcdsaSignature signature;
    memcpy(private_key.bytes, ecdsa_private_key, 32u);
    memcpy(message_hash.bytes, ecdsa_message_hash, 32u);
    OK(bittensor_metal_crypto_ecdsa_sign(&private_key, &message_hash, &signature));
    CHECK(memcmp(signature.bytes, ecdsa_signature, sizeof(signature.bytes)) == 0);
  }
  {
    BittensorMetalAccountId32 signatories[3], account, decoded;
    const BittensorMetalPureAccountLocation location = {123u, 4u};
    const uint8_t proxy_type[] = {2u};
    uint16_t prefix = 0u;
    for (size_t i = 0u; i < 3u; ++i) memset(signatories[i].bytes, (int)((i + 1u) * 0x11u), 32u);
    OK(bittensor_metal_crypto_multi_account_id_derive((BittensorMetalAccountId32Slice){signatories, 3u}, 2u, &account));
    CHECK(memcmp(account.bytes,
      "\x24\x06\xec\xe0\x76\x36\xb1\x32\xf3\x09\x1e\x77\x2b\x04\x08\xc7"
      "\xaa\x0d\x15\x43\xf5\xdf\x80\x88\x1a\x69\xfd\x51\x8a\x4b\x00\x34", 32u) == 0);
    memset(decoded.bytes, 0xaa, 32u);
    OK(bittensor_metal_crypto_derivative_account_id_derive(&decoded, 42u, &account));
    CHECK(memcmp(account.bytes,
      "\x76\x04\x2e\xdc\xb6\x32\xf2\x92\xaa\xc8\x0a\xe8\x3e\xe7\xe6\x7b"
      "\x98\xf1\x7f\x1a\xb0\xa9\x9d\x1b\x63\xef\x45\xe4\xd4\x7b\xe2\xac", 32u) == 0);
    OK(bittensor_metal_crypto_pure_account_id_derive(&signatories[0], &location, INPUT(proxy_type), 7u, &account));
    CHECK(memcmp(account.bytes,
      "\x5e\xfb\x3c\x12\x77\x69\x00\x92\xdc\xb4\x55\x26\x4e\x60\x38\x68"
      "\x96\x28\x56\xda\x40\x31\x13\x9c\x4c\x86\x87\x3b\xc1\x43\xfb\x2a", 32u) == 0);
    OK(bittensor_metal_crypto_ss58_encode(&account, 42u, BITTENSOR_METAL_BUF(buffer), &written));
    CHECK(written >= 47u && written <= BITTENSOR_METAL_CRYPTO_SS58_MAX_BYTES);
    OK(bittensor_metal_crypto_ss58_decode(BITTENSOR_METAL_SLICE(buffer, written), &decoded, &prefix));
    CHECK(prefix == 42u && memcmp(account.bytes, decoded.bytes, 32u) == 0);
  }
  {
    uint8_t frame[18];
    memset(frame, 0xa5, sizeof(frame));
    OK(bittensor_metal_crypto_zeroize((BittensorMetalMutSlice){frame + 1u, 16u}));
    CHECK(frame[0] == 0xa5u && frame[17] == 0xa5u);
    for (size_t i = 1u; i < 17u; ++i) CHECK(frame[i] == 0u);
    OK(bittensor_metal_crypto_zeroize((BittensorMetalMutSlice){NULL, 0u}));
    CHECK(bittensor_metal_crypto_zeroize((BittensorMetalMutSlice){NULL, 1u}) == BITTENSOR_METAL_STATUS_INVALID_ARGUMENT);
    const uint8_t expected[] = {1u, 2u, 3u, 4u};
    uint8_t compared[sizeof(expected)];
    memcpy(compared, expected, sizeof(compared));
    OK(bittensor_metal_crypto_timing_safe_equal(INPUT(compared), INPUT(expected), &equal));
    CHECK(equal == BITTENSOR_METAL_TRUE);
    compared[0] = 0u;
    OK(bittensor_metal_crypto_timing_safe_equal(INPUT(compared), INPUT(expected), &equal));
    CHECK(equal == BITTENSOR_METAL_FALSE);
    compared[0] = expected[0];
    compared[3] = 0u;
    OK(bittensor_metal_crypto_timing_safe_equal(INPUT(compared), INPUT(expected), &equal));
    CHECK(equal == BITTENSOR_METAL_FALSE);
    OK(bittensor_metal_crypto_timing_safe_equal(BITTENSOR_METAL_SLICE(expected, 3u), INPUT(expected), &equal));
    CHECK(equal == BITTENSOR_METAL_FALSE);
    CHECK(bittensor_metal_crypto_timing_safe_equal(INPUT(expected), INPUT(expected), NULL) == BITTENSOR_METAL_STATUS_INVALID_ARGUMENT);
    CHECK(bittensor_metal_version(NULL) == BITTENSOR_METAL_STATUS_INVALID_ARGUMENT);
  }
  {
    /* Release 499 crypto: HKDF, BIP-39 standard seed, small-order/curve25519, safe & ECDSA accounts. */
    uint8_t okm256[42], okm512[64];
    BittensorMetalBip39Seed std_seed;
    BittensorMetalEd25519PublicKey small_pk;
    BittensorMetalBool is_small = BITTENSOR_METAL_FALSE;
    BittensorMetalAccountId32 acct;
    BittensorMetalBool rejects_legacy = BITTENSOR_METAL_FALSE;
    BittensorMetalEcdsaPublicKey comp_pk;
    BittensorMetalAccountId32 safe_acct;
    BittensorMetalAccountId32 sigs[2];
    BittensorMetalPureAccountLocation loc = {10u, 2u};
    const uint8_t ptype[] = {0u};
    OK(bittensor_metal_crypto_hkdf_sha256_derive(BITTENSOR_METAL_LIT("salt"), BITTENSOR_METAL_LIT("ikm"), BITTENSOR_METAL_LIT("info"), BITTENSOR_METAL_BUF(okm256)));
    OK(bittensor_metal_crypto_hkdf_sha512_derive(BITTENSOR_METAL_LIT("salt"), BITTENSOR_METAL_LIT("ikm"), BITTENSOR_METAL_LIT("info"), BITTENSOR_METAL_BUF(okm512)));
    OK(bittensor_metal_crypto_bip39_standard_seed(BITTENSOR_METAL_LIT("abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about"), BITTENSOR_METAL_LIT("TREZOR"), &std_seed));
    CHECK(std_seed.bytes[0] == 0xc5u && std_seed.bytes[1] == 0x52u && std_seed.bytes[62] == 0x3bu && std_seed.bytes[63] == 0x04u);
    memset(small_pk.bytes, 0, sizeof(small_pk.bytes));
    small_pk.bytes[0] = 1u;
    OK(bittensor_metal_crypto_ed25519_is_small_order_encoding(&small_pk, &is_small));
    CHECK(is_small == BITTENSOR_METAL_TRUE);
    memset(acct.bytes, 0, sizeof(acct.bytes));
    OK(bittensor_metal_crypto_curve25519_rejects_legacy_public_keys(&acct, &rejects_legacy));
    CHECK(rejects_legacy == BITTENSOR_METAL_FALSE);
    memset(comp_pk.bytes, 0, sizeof(comp_pk.bytes));
    comp_pk.bytes[0] = 0x02u;
    comp_pk.bytes[32] = 0x01u;
    OK(bittensor_metal_crypto_ecdsa_account_id(&comp_pk, &safe_acct));
    memset(sigs[0].bytes, 0x11, 32u);
    memset(sigs[1].bytes, 0x22, 32u);
    OK(bittensor_metal_crypto_safe_multi_account_id((BittensorMetalAccountId32Slice){sigs, 2u}, 2u, &safe_acct));
    OK(bittensor_metal_crypto_safe_derivative_account_id(&sigs[0], 1u, &safe_acct));
    OK(bittensor_metal_crypto_safe_pure_account_id(&sigs[0], &loc, INPUT(ptype), 0u, &safe_acct));
  }
  {
    /* Release 499 post-quantum: ML-DSA-65, Falcon-512, Falcon-1024, Subtensor authorization & EvmAliases. */
    static BITTENSOR_METAL_ALIGN(8) uint8_t pq_scratch[81920];
    static BittensorMetalMlDsa65PublicKey mldsa_pk;
    static BittensorMetalMlDsa65SecretKey mldsa_sk;
    static BittensorMetalMlDsa65Signature mldsa_sig;
    static BittensorMetalSubtensorMlDsa65SignerAddress mldsa_addr;
    static BittensorMetalFalcon512PublicKey f512_pk;
    static BittensorMetalFalcon512SecretKey f512_sk;
    static BittensorMetalFalcon512Signature f512_sig;
    static BittensorMetalFalcon1024PublicKey f1024_pk;
    static BittensorMetalFalcon1024SecretKey f1024_sk;
    static BittensorMetalFalcon1024Signature f1024_sig;
    BittensorMetalMlDsa65Seed m_seed;
    BittensorMetalMlDsa65Randomness m_rnd;
    BittensorMetalMlDsa65Tr m_tr;
    BittensorMetalMlDsa65Mu m_mu;
    BittensorMetalFalconSeed f_seed;
    BittensorMetalSubtensorPqCommitment pq_commit, pq_next;
    BittensorMetalAccountId32 pq_acct;
    BittensorMetalSubtensorPqDescriptor pq_desc, pq_desc_decoded;
    uint8_t pq_recv[BITTENSOR_METAL_SUBTENSOR_PQ_RECEIVING_ADDRESS_BYTES];
    BittensorMetalSubtensorHashedDescriptor hashed_desc, hashed_desc_decoded;
    uint8_t hashed_recv[BITTENSOR_METAL_SUBTENSOR_HASHED_RECEIVING_ADDRESS_BYTES];
    BittensorMetalH160 evm_addr;
    uint8_t evm_key[BITTENSOR_METAL_SUBTENSOR_EVM_ALIAS_STORAGE_KEY_BYTES];
    CHECK(bittensor_metal_crypto_mldsa65_keygen_scratch_len() <= sizeof(pq_scratch));
    CHECK(bittensor_metal_crypto_mldsa65_sign_scratch_len() <= sizeof(pq_scratch));
    CHECK(bittensor_metal_crypto_mldsa65_verify_scratch_len() <= sizeof(pq_scratch));
    CHECK(bittensor_metal_crypto_falcon512_keygen_scratch_len() <= sizeof(pq_scratch));
    CHECK(bittensor_metal_crypto_falcon512_sign_scratch_len() <= sizeof(pq_scratch));
    CHECK(bittensor_metal_crypto_falcon512_verify_scratch_len() <= sizeof(pq_scratch));
    CHECK(bittensor_metal_crypto_falcon1024_keygen_scratch_len() <= sizeof(pq_scratch));
    CHECK(bittensor_metal_crypto_falcon1024_sign_scratch_len() <= sizeof(pq_scratch));
    CHECK(bittensor_metal_crypto_falcon1024_verify_scratch_len() <= sizeof(pq_scratch));
    memset(m_seed.bytes, 0x13, sizeof(m_seed.bytes));
    memset(m_rnd.bytes, 0x24, sizeof(m_rnd.bytes));
    OK(bittensor_metal_crypto_mldsa65_keygen(&m_seed, (BittensorMetalScratch){pq_scratch, bittensor_metal_crypto_mldsa65_keygen_scratch_len()}, &mldsa_pk, &mldsa_sk));
    OK(bittensor_metal_crypto_mldsa65_compute_tr(&mldsa_pk, &m_tr));
    OK(bittensor_metal_crypto_mldsa65_compute_mu(&m_tr, BITTENSOR_METAL_LIT("ctx"), BITTENSOR_METAL_LIT("msg"), &m_mu));
    OK(bittensor_metal_crypto_mldsa65_sign(&mldsa_sk, BITTENSOR_METAL_LIT("ctx"), BITTENSOR_METAL_LIT("msg"), &m_rnd, (BittensorMetalScratch){pq_scratch, bittensor_metal_crypto_mldsa65_sign_scratch_len()}, &mldsa_sig));
    OK(bittensor_metal_crypto_mldsa65_verify(&mldsa_pk, BITTENSOR_METAL_LIT("ctx"), BITTENSOR_METAL_LIT("msg"), &mldsa_sig, (BittensorMetalScratch){pq_scratch, bittensor_metal_crypto_mldsa65_verify_scratch_len()}));
    OK(bittensor_metal_crypto_mldsa65_verify_mu(&mldsa_pk, &m_mu, &mldsa_sig, (BittensorMetalScratch){pq_scratch, bittensor_metal_crypto_mldsa65_verify_scratch_len()}));
    OK(bittensor_metal_subtensor_mldsa65_commitment(&mldsa_pk, &pq_commit));
    OK(bittensor_metal_subtensor_mldsa65_account_id(BITTENSOR_METAL_SUBTENSOR_PROFILE_MLDSA65_ROTATING, &pq_commit, &pq_acct));
    memset(pq_next.bytes, 0x77, sizeof(pq_next.bytes));
    const BittensorMetalRuntimeTransaction pq_tx = {BITTENSOR_METAL_LIT("call"), BITTENSOR_METAL_LIT("ext"), BITTENSOR_METAL_LIT("imp")};
    BittensorMetalSubtensorPqSignRequest pq_req;
    memset(&pq_req, 0, sizeof(pq_req));
    pq_req.generation = 0u;
    pq_req.transaction = pq_tx;
    pq_req.account = pq_acct;
    pq_req.next_commitment = pq_next;
    pq_req.profile = BITTENSOR_METAL_SUBTENSOR_PROFILE_MLDSA65_ROTATING;
    OK(bittensor_metal_subtensor_mldsa65_sign(&mldsa_sk, &mldsa_pk, &pq_req, &m_rnd, (BittensorMetalScratch){pq_scratch, bittensor_metal_crypto_mldsa65_sign_scratch_len()}, &mldsa_addr));
    pq_desc.bytes[0] = 2u;
    pq_desc.bytes[1] = BITTENSOR_METAL_SUBTENSOR_PROFILE_MLDSA65_ROTATING;
    memcpy(pq_desc.bytes + 2u, pq_commit.bytes, 64u);
    BittensorMetalSubtensorPqAuthority pq_auth;
    memset(&pq_auth, 0, sizeof(pq_auth));
    pq_auth.generation = 0u;
    pq_auth.descriptor = pq_desc;
    pq_auth.expected_commitment = pq_commit;
    OK(bittensor_metal_subtensor_mldsa65_verify(&mldsa_addr, &pq_tx, &pq_auth, (BittensorMetalScratch){pq_scratch, bittensor_metal_crypto_mldsa65_verify_scratch_len()}));
    OK(bittensor_metal_subtensor_receiving_address_encode_pq(&pq_desc, pq_recv));
    OK(bittensor_metal_subtensor_receiving_address_decode_pq(INPUT(pq_recv), &pq_desc_decoded));
    CHECK(memcmp(pq_desc.bytes, pq_desc_decoded.bytes, sizeof(pq_desc.bytes)) == 0);
    hashed_desc.bytes[0] = 1u;
    hashed_desc.bytes[1] = BITTENSOR_METAL_SUBTENSOR_PROFILE_HASHED_SR25519;
    memset(hashed_desc.bytes + 2u, 0x42, 32u);
    OK(bittensor_metal_subtensor_receiving_address_encode_hashed(&hashed_desc, hashed_recv));
    OK(bittensor_metal_subtensor_receiving_address_decode_hashed(INPUT(hashed_recv), &hashed_desc_decoded));
    CHECK(memcmp(hashed_desc.bytes, hashed_desc_decoded.bytes, sizeof(hashed_desc.bytes)) == 0);
    memset(f_seed.bytes, 0x31, sizeof(f_seed.bytes));
    OK(bittensor_metal_crypto_falcon512_keygen(&f_seed, (BittensorMetalScratch){pq_scratch, bittensor_metal_crypto_falcon512_keygen_scratch_len()}, &f512_pk, &f512_sk));
    OK(bittensor_metal_crypto_falcon512_sign(&f512_sk, BITTENSOR_METAL_LIT("f512"), BITTENSOR_METAL_LIT("ent"), (BittensorMetalScratch){pq_scratch, bittensor_metal_crypto_falcon512_sign_scratch_len()}, &f512_sig));
    OK(bittensor_metal_crypto_falcon512_verify(&f512_pk, BITTENSOR_METAL_LIT("f512"), &f512_sig, (BittensorMetalScratch){pq_scratch, bittensor_metal_crypto_falcon512_verify_scratch_len()}));
    OK(bittensor_metal_crypto_falcon1024_keygen(&f_seed, (BittensorMetalScratch){pq_scratch, bittensor_metal_crypto_falcon1024_keygen_scratch_len()}, &f1024_pk, &f1024_sk));
    OK(bittensor_metal_crypto_falcon1024_sign(&f1024_sk, BITTENSOR_METAL_LIT("f1024"), BITTENSOR_METAL_LIT("ent"), (BittensorMetalScratch){pq_scratch, bittensor_metal_crypto_falcon1024_sign_scratch_len()}, &f1024_sig));
    OK(bittensor_metal_crypto_falcon1024_verify(&f1024_pk, BITTENSOR_METAL_LIT("f1024"), &f1024_sig, (BittensorMetalScratch){pq_scratch, bittensor_metal_crypto_falcon1024_verify_scratch_len()}));
    memset(evm_addr.bytes, 0x11, sizeof(evm_addr.bytes));
    OK(bittensor_metal_subtensor_evm_alias_storage_key(&evm_addr, evm_key));
  }
  return 0;
}
