# Rust interface

Bittensor Metal's ten protocol crates are `#![no_std]` and
`#![forbid(unsafe_code)]`, with `zeroize` as their sole external dependency.
Nothing allocates on the heap and nothing touches global state.

## Conventions

- **Caller-owned storage:** outputs, scratches, and workspaces are passed as
  `&mut` references or slices. Public scratch and secret types provide
  `const EMPTY` or `const ZERO` initializers so they can live on the stack or
  in static storage.
- **Zeroization:** every secret type and secret-holding scratch type implements
  `Zeroize`, `Drop`, and `ZeroizeOnDrop`, and redacts `fmt::Debug`.
  Public-input verification scratches implement `Zeroize`.
- **Errors:** every error enum implements `Display` and `core::error::Error`
  with `source()` and `From` conversions. Operations fail atomically without
  writing partial outputs on invalid input.
- **Flat modules:** `bittensor-runtime` exports its modules directly at the
  crate root (`cursor`, `encoding`, `era`, `extensions`, `extrinsic`,
  `extrinsics_root`, `grandpa`, `header`, `message`, `sign`, `signed`).
- **Link isolation:** cryptographic schemes and authorization profiles live in
  separate modules with no shared dispatch table, so dead-code stripping drops
  unused algorithms completely.

## Examples

### Keys, sr25519 signing, and SS58

```rust
use bittensor_crypto::sr25519::{self, Keypair, SignInput, Signature};
use bittensor_crypto::ss58;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut keypair = Keypair::ZERO;
    keypair.expand(&[0x42; 32]); // zeroized automatically on drop

    let input = SignInput { context: b"substrate", message: b"hello bittensor" };
    let mut sig = [0_u8; sr25519::SIGNATURE_BYTES];
    keypair.sign(&input, &[0x24; 32], &mut sig)?;

    let pubkey = keypair.public_key();
    assert!(sr25519::verify(&Signature { bytes: sig }, &pubkey, &input)?);

    let mut address = [0_u8; ss58::MAX_ADDRESS_BYTES];
    let address_len = ss58::encode(&pubkey.bytes, 42, &mut address)?;
    assert!(address_len > 0);
    Ok(())
}
```

### Statically typed Subtensor extrinsic signing

Generate the standalone `bittensor-node-subtensor` crate once from a pinned
Metadata V16 file (see [Runtime generation](RUNTIME.md)) and sign directly into
a stack buffer with zero `Metadata` workspace:

```rust
use bittensor_crypto::sr25519::Keypair;
use bittensor_node_subtensor::calls::subtensor_module::AddStake;
use bittensor_node_subtensor::calls::RuntimeCall;
use bittensor_node_subtensor::error::SignError;
use bittensor_node_subtensor::extensions::TransactionExtensions;
use bittensor_node_subtensor::extrinsic;
use bittensor_node_subtensor::types::{AccountId32, Era, H256, Mode, NetUid, TaoBalance};

pub fn sign_add_stake(
    hotkey_bytes: [u8; 32],
    genesis_hash: [u8; 32],
    nonce: u32,
    keypair: &Keypair,
    entropy: &[u8; 32],
    wire: &mut [u8],
) -> Result<usize, SignError> {
    let call = AddStake {
        hotkey: AccountId32(hotkey_bytes),
        netuid: NetUid::new(1),
        amount_staked: TaoBalance(1_000_000_000),
    };

    let extensions = TransactionExtensions {
        check_genesis: H256(genesis_hash),
        check_mortality: Era::Immortal,
        check_mortality_implicit: H256(genesis_hash),
        check_nonce: nonce,
        charge_transaction_payment: TaoBalance(0),
        check_metadata_hash_mode: Mode::Disabled,
        check_metadata_hash: None,
    };

    extrinsic::sign_sr25519(&extensions, &RuntimeCall::from(call), keypair, entropy, wire)
}
```

### Post-quantum and P-384 migrated transactions (`pallet-pq-keys`)

Stream a `v607` migrated payload directly through SHA-384 / SHAKE256 without
materializing a contiguous payload buffer, then frame the signed v4 extrinsic:

```rust
use bittensor_crypto::p384;
use bittensor_runtime::message::Payload;
use bittensor_subtensor::pq_keys::{self, KeyAlg};
use bittensor_subtensor::pq_keys::signature::{self, SubtensorSignature};

pub fn sign_p384_rolling(
    seed: &[u8; 32],
    next_pk: &[u8; p384::PUBLIC_KEY_BYTES],
    account: &[u8; 32],
    payload: &Payload<'_>,
    out: &mut [u8],
) -> Result<usize, Box<dyn core::error::Error>> {
    let mut sk = p384::PrivateKey::ZERO;
    assert!(pq_keys::derive_p384_scalar(seed, 0, &mut sk));
    let pk = p384::public_key_derive(&sk)?;
    let next_hash = pq_keys::key_commitment(KeyAlg::P384Rolling, next_pk).hash;

    let mut sig = [0_u8; p384::SIGNATURE_BYTES];
    pq_keys::sign::p384_rolling_migrated(&sk, account, payload, &next_hash, &mut sig)?;

    let variant = SubtensorSignature::P384Rolling {
        public_key: &pk,
        signature: &sig,
        next: &next_hash,
    };
    Ok(signature::encode_signed_extrinsic(
        account,
        &variant,
        payload.extension,
        payload.call,
        out,
    )?)
}
```

For ML-DSA-65, ML-DSA-44, and SLH-DSA-SHAKE-128s, use the matching streaming
helpers in `bittensor_subtensor::pq_keys::sign` (`mldsa65_migrated`,
`mldsa44_migrated`, `slhdsa_migrated`) and `SubtensorSignature::{PqMlDsa65,
PqMlDsa65Reveal, PqMlDsa44, PqSlhDsaShake128s}`. Each validates account binding
and rolling commitments via `SubtensorSignature::bind` before writing.

### Offline / hardware-signer proof verification

When metadata is untrusted or too large for device RAM:

1. Host side: decode Metadata V16 (`bittensor_metadata::decode`), build a
   compact RFC-0078 proof (`bittensor_metadata::proof`) or Shield proof
   (`bittensor_shield::proof`).
2. Signer side: verify the proof and bind `CheckMetadataHash`
   (`bittensor_metadata::proof`), traverse call arguments with a zero-copy
   `ValueCursor`, wrap in `bittensor_subtensor::signing_transaction` (and
   optionally `bittensor_shield::transaction`), sign, and encode in place.

### Light-client verification

All light-client verification runs `#![no_std]` and zero-allocation using
caller-owned scratch and workspace buffers:

- **Headers and `extrinsics_root` (`bittensor-runtime::{header, extrinsics_root}`):**
  decode canonical Substrate block headers, iterate digest items zero-copy,
  hash headers with BLAKE2b-256, and compute or verify ordered Patricia trie
  `extrinsics_root` values (`StateVersion::{V0, V1}`).
- **GRANDPA finality and warp sync (`bittensor-runtime::grandpa`, `bittensor-subtensor::grandpa`):**
  verify classical Ed25519 justifications and checkpoint `WarpSyncProof`s in
  `bittensor-runtime::grandpa`, or Subtensor `subtensor_pq_consensus`
  justifications and warp proofs (`Ed25519`, `ML-DSA-44/65/87`,
  `SLH-DSA-SHAKE-128s`, plus pre-PQ `v498` legacy format and PQ anti-downgrade
  enforcement) in `bittensor-subtensor::grandpa`.
- **Child-trie and multi-key storage proofs (`bittensor-metadata::trie`):**
  resolve default child-trie roots (`verify::child_root`), verify single child
  keys (`verify::child_proof_nodes`), and verify multiple main-trie or
  child-trie keys against one indexed `ProofIndex` (`verify::proof_nodes_many`,
  `verify::child_proof_nodes_many`).

## Crate map

| Crate | Key modules |
|---|---|
| `bittensor-scale` | `compact`, `primitive`, `sequence`, `output` |
| `bittensor-crypto` | `hash` (`blake2b`, `keccak`, `sha2`, `hmac`, `hkdf`, `twox`), `bip39`, `suri`, `ss58`, `account_ids`, `ed25519`, `sr25519`, `secp256k1`, `p384`, `mldsa` (ML-DSA-65, `ml44`, `ml87`), `slhdsa`, `falcon` |
| `bittensor-timelock` | `quicknet`, `ibe`, `weights_tlock`, `bls12_381`, `aes_gcm` |
| `bittensor-shield` | `kem` (ML-KEM-768), `aead` (XChaCha20-Poly1305), `ciphertext`, `proof`, `transaction` |
| `bittensor-metadata` | `decode`, `query`, `cursor`, `value`, `encoder`, `storage`, `trie`, `proof`, `registry`, `schema` |
| `bittensor-runtime` | `era`, `cursor`, `encoding`, `extensions`, `extrinsic`, `header`, `extrinsics_root`, `grandpa`, `message`, `sign`, `signed` |
| `bittensor-subtensor` | `pq_keys` (`sign`, `signature`), `grandpa`, `authorization`, `signing_transaction`, `call_preimage`, `versioned_order`, `weights`, `evm_aliases`, `storage_value` |
| `bittensor-evm` | `h160`, `association`, `transaction`, `access_list`, `rlp` |
| `bittensor-rpc` | `request`, `response`, `btauth`, `json` |
| `bittensor-weights` | `Uid`, `Weight` |
