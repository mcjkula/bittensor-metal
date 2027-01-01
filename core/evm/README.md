# bittensor-evm

Zero-allocation Ethereum/Frontier primitives for Bittensor EVM in [Bittensor Metal](https://github.com/shukuzo/bittensor-metal): H160 conversion, account association, RLP, and Legacy / EIP-2930 / EIP-1559 / EIP-7702 transactions.

Independent MIT-licensed implementation from Bittensor Metal / Shukuzo.

- `#![no_std]`, `#![forbid(unsafe_code)]`, zero heap allocations (`zeroize` is the only external dependency)
- Supports Linux, macOS, Windows, `s390x`, RISC-V, Cortex-M33, and `wasm32-unknown-unknown` (`wasm32` builds are for public-input host operations, not constant-time secret-key custody; see [Safety](https://github.com/shukuzo/bittensor-metal/blob/main/docs/SAFETY.md#webassembly-wasm32))

## Install

```toml
[dependencies]
bittensor-evm = "0.2.2"
```

## Usage

```rust
use bittensor_evm::h160;

let evm_address = [0x11_u8; h160::ADDRESS_BYTES];
let frontier_account = h160::to_account_id(&evm_address);
assert_eq!(frontier_account.len(), h160::ACCOUNT_ID_BYTES);
```

## Modules

- `h160` — secp256k1 public/private key to H160 address derivation and Frontier `evm:` account ID mapping
- `association` — Subtensor EVM account association message construction and signing
- `transaction` — Legacy, EIP-2930, EIP-1559, and EIP-7702 encoding, hashing, and signing
- `access_list`, `rlp` — EIP-2930 access lists and canonical RLP encoding/decoding

## Links

- [API documentation](https://docs.rs/bittensor-evm)
- [Rust guide](https://github.com/shukuzo/bittensor-metal/blob/main/docs/RUST_API.md)
- [Safety](https://github.com/shukuzo/bittensor-metal/blob/main/docs/SAFETY.md)
- [License (MIT)](https://github.com/shukuzo/bittensor-metal/blob/main/LICENSE)
