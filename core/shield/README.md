# bittensor-shield

MEV Shield ML-KEM-768 and XChaCha20-Poly1305 encryption, proof closure, and outer transaction binding for [Bittensor Metal](https://github.com/shukuzo/bittensor-metal).

Independent MIT-licensed implementation from Bittensor Metal / Shukuzo.

- `#![no_std]`, `#![forbid(unsafe_code)]`, zero heap allocations (`zeroize` is the only external dependency)
- Enforces `pallet_shield` ciphertext bounds (`8,192` B call / `32,768` B carrier), key expiry, `MAX_SHIELD_ERA_PERIOD = 8`, and successor authority transitions
- Supports Linux, macOS, Windows, `s390x`, RISC-V, Cortex-M33, and `wasm32-unknown-unknown` (`wasm32` builds are for public-input host work such as proof generation and transaction assembly, not constant-time secret-key custody; see [Safety](https://github.com/shukuzo/bittensor-metal/blob/main/docs/SAFETY.md#webassembly-wasm32))

## Install

```toml
[dependencies]
bittensor-shield = "0.2.2"
```

## Usage

```rust
use bittensor_shield::ciphertext::{self, Scratch};
use bittensor_shield::kem;

let mut kem_scratch = kem::Scratch::EMPTY;
let mut ek = [0_u8; kem::ENCAPSULATION_KEY_BYTES];
let mut dk = [0_u8; kem::DECAPSULATION_KEY_BYTES];
kem::keygen(&[0x11; 32], &[0x22; 32], &mut kem_scratch, &mut ek, &mut dk);

let plaintext = b"shielded inner extrinsic";
let mut scratch = Scratch::EMPTY;
let mut sealed = [0_u8; ciphertext::OVERHEAD_BYTES + 24];
let sealed_len = ciphertext::encrypt(&ek, plaintext, &[0x33; 32], &[0x44; 24], &mut scratch, &mut sealed)?;

let mut opened = [0_u8; 24];
let opened_len = ciphertext::unshield(&dk, &sealed[..sealed_len], &mut scratch, &mut opened)?;
assert_eq!(&opened[..opened_len], plaintext);
```

## Modules

- `kem` — FIPS 203 ML-KEM-768 key generation, encapsulation, and decapsulation
- `aead` — XChaCha20-Poly1305 authenticated encryption
- `ciphertext` — `pallet_shield` ciphertext framing (`TwoX128` key hash + ML-KEM-768 + XChaCha20-Poly1305)
- `proof` — combined MEV Shield and RFC-0078 proof generation and verification
- `transaction` — inner/outer Shield transaction binding, authority validation, and outer extrinsic assembly

## Links

- [API documentation](https://docs.rs/bittensor-shield)
- [Rust guide](https://github.com/shukuzo/bittensor-metal/blob/main/docs/RUST_API.md)
- [Safety](https://github.com/shukuzo/bittensor-metal/blob/main/docs/SAFETY.md)
- [License (MIT)](https://github.com/shukuzo/bittensor-metal/blob/main/LICENSE)
