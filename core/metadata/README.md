# bittensor-metadata

Zero-allocation Substrate Metadata V15/V16 decoding, zero-copy value cursors, typed encoding, storage proofs, and RFC-0078 metadata proofs for [Bittensor Metal](https://github.com/shukuzo/bittensor-metal).

Independent MIT-licensed implementation from Bittensor Metal / Shukuzo.

- `#![no_std]`, `#![forbid(unsafe_code)]`, zero heap allocations
- Bounded nesting depth (64) and caller-owned workspace memory
- Supports Linux, macOS, Windows, `s390x`, RISC-V, Cortex-M33, and `wasm32-unknown-unknown`

## Install

```toml
[dependencies]
bittensor-metadata = "0.2.2"
```

## Usage

```rust
use bittensor_metadata::decode::census;
use bittensor_metadata::decode::open::Metadata;

pub fn open_metadata<'a>(
    raw: &'a [u8],
    workspace: &'a mut [u8],
) -> Result<Metadata<'a>, Box<dyn core::error::Error>> {
    let _required = census::workspace_len(raw)?;
    let metadata = Metadata::init(raw, workspace)?;
    Ok(metadata)
}
```

## Modules

- `decode` — V15/V16 census sizing, workspace initialization, pallets, extensions, and runtime APIs
- `query`, `registry`, `schema` — scale-info type resolution and lookups
- `cursor`, `value` — zero-copy, copyable, depth-bounded SCALE value traversal
- `encoder` — typed Metadata V16 value encoding
- `storage`, `trie` — storage key construction and Merkle-Patricia main-trie, default child-trie, and multi-key storage proof verification
- `proof` — RFC-0078 metadata proof generation, verification, and proof-backed value traversal

## Links

- [API documentation](https://docs.rs/bittensor-metadata)
- [Rust guide](https://github.com/shukuzo/bittensor-metal/blob/main/docs/RUST_API.md)
- [Safety](https://github.com/shukuzo/bittensor-metal/blob/main/docs/SAFETY.md)
- [License (MIT)](https://github.com/shukuzo/bittensor-metal/blob/main/LICENSE)
