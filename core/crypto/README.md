# bittensor-crypto

Classical and post-quantum cryptography, Substrate hashes, BIP-39, SURI derivation, and SS58 addresses for [Bittensor Metal](https://github.com/shukuzo/bittensor-metal).

Independent MIT-licensed implementation from Bittensor Metal / Shukuzo.

- `#![no_std]`, `#![forbid(unsafe_code)]`, zero heap allocations (`zeroize` is the only external dependency)
- Constant-time secret operations on native and embedded targets (except variable-time BIP-39 mnemonic conversion), with automatic zeroization on drop and bounded dead-stack wiping
- Supports Linux, macOS, Windows, `s390x`, RISC-V, Cortex-M33, and `wasm32-unknown-unknown` (`wasm32` builds target public-input host work such as verification and address encoding, not constant-time secret-key custody; see [Safety](https://github.com/shukuzo/bittensor-metal/blob/main/docs/SAFETY.md#webassembly-wasm32))

## Install

```toml
[dependencies]
bittensor-crypto = "0.2.2"
```

## Usage

```rust
use bittensor_crypto::sr25519::{self, Keypair, SignInput, Signature};
use bittensor_crypto::ss58;

let mut keypair = Keypair::ZERO;
keypair.expand(&[0x42; 32]); // wiped automatically on drop

let input = SignInput { context: b"substrate", message: b"hello bittensor" };
let mut sig = [0_u8; sr25519::SIGNATURE_BYTES];
keypair.sign(&input, &[0x24; 32], &mut sig)?;

let pubkey = keypair.public_key();
assert!(sr25519::verify(&Signature { bytes: sig }, &pubkey, &input)?);

let mut address = [0_u8; ss58::MAX_ADDRESS_BYTES];
let len = ss58::encode(&pubkey.bytes, 42, &mut address)?;
assert!(len > 0);
```

## Modules

- `hash` — BLAKE2b, Keccak-256, SHA-256/384/512, SHA3/SHAKE, HMAC-SHA-384/512, HKDF, TwoX
- `ed25519`, `sr25519`, `secp256k1`, `p384` — classical signature schemes and curve arithmetic
- `mldsa` — FIPS 204 ML-DSA-65, ML-DSA-44 (`mldsa::ml44`), and ML-DSA-87 verification (`mldsa::ml87`)
- `slhdsa` — FIPS 205 SLH-DSA-SHAKE-128s
- `falcon` — pure-integer constant-time Falcon-512 and Falcon-1024
- `bip39`, `suri`, `ss58`, `account_ids` — mnemonics, Substrate URI derivation, SS58, and derived accounts

## Links

- [API documentation](https://docs.rs/bittensor-crypto)
- [Rust guide](https://github.com/shukuzo/bittensor-metal/blob/main/docs/RUST_API.md)
- [Safety and timing model](https://github.com/shukuzo/bittensor-metal/blob/main/docs/SAFETY.md)
- [License (MIT)](https://github.com/shukuzo/bittensor-metal/blob/main/LICENSE)
