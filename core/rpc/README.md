# bittensor-rpc

Zero-allocation JSON-RPC 2.0 request/response framing and `btauth/1` signing payloads, HTTP headers, and verification for Subtensor nodes in [Bittensor Metal](https://github.com/shukuzo/bittensor-metal).

Independent MIT-licensed implementation from Bittensor Metal / Shukuzo.

- `#![no_std]`, `#![forbid(unsafe_code)]`, zero heap allocations
- Supports Linux, macOS, Windows, `s390x`, RISC-V, Cortex-M33, and `wasm32-unknown-unknown`

## Install

```toml
[dependencies]
bittensor-rpc = "0.2.2"
```

## Usage

```rust
use bittensor_rpc::request;

let req = request::chain_get_finalized_head(1);
let mut buf = [0_u8; 128];
let len = req.encode_into(&mut buf)?;
assert_eq!(&buf[..len], br#"{"jsonrpc":"2.0","id":1,"method":"chain_getFinalizedHead","params":[]}"#);
```

## Modules

- `request` — two-pass measured JSON-RPC 2.0 request encoding for Substrate and EVM node methods
- `response` — bounded zero-copy JSON-RPC response parsing
- `btauth` — `btauth/1` signing payloads, HTTP header encoding with caller-supplied signatures, and verification
- `json` — bounded-depth (8) streaming JSON reader and hex codecs

## Links

- [API documentation](https://docs.rs/bittensor-rpc)
- [Rust guide](https://github.com/shukuzo/bittensor-metal/blob/main/docs/RUST_API.md)
- [Safety](https://github.com/shukuzo/bittensor-metal/blob/main/docs/SAFETY.md)
- [License (MIT)](https://github.com/shukuzo/bittensor-metal/blob/main/LICENSE)
