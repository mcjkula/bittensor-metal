<p align="center">
  <img src="docs/media/bittensor-metal.png" width="400" alt="Bittensor" />
</p>

<h1 align="center">Bittensor Metal</h1>

<p align="center">
  Zero-allocation C/C++ and Rust library for Bittensor.
</p>

---

Bittensor Metal ships as a C11/C++17 library and as `no_std` Rust crates.
Written in Rust, it implements the Subtensor wire format, Metadata V15/V16,
RFC-0078 proofs, and classical and post-quantum cryptography with **one**
external dependency (`zeroize`), **zero** heap allocations, **zero** `unsafe`
in protocol crates, and **zero** surviving panic paths at link time.

It targets Linux, macOS, Windows, big-endian `s390x`, RISC-V, and Cortex-M33
microcontrollers (including Raspberry Pi Pico 2 / RP2350), where a full
classical signing closure links in **155 KB** (**78 KB** for key derivation
alone, **229 KB** for the complete classical union, with **0 B** of
post-quantum or P-384 code retained when unused).

## At a glance

Encode `SubtensorModule::add_stake` directly into a stack buffer with static
dispatch and no runtime metadata resolver:

**C11**

```c
#include "bittensor_subtensor.h"
#include <string.h>

BtSubtensorAddStakeArgs args;
memset(&args, 0, sizeof args);
memcpy(args.hotkey.bytes, hotkey_bytes, sizeof args.hotkey.bytes);
args.netuid.value = 1u;
args.amount_staked.value = UINT64_C(1000000000);

uint8_t wire[BT_SUBTENSOR_ADD_STAKE_BYTES];
BtStatus status = bt_subtensor_call_add_stake_encode(&args, wire);
```

**Rust**

```rust
use bittensor_node_subtensor::calls::subtensor_module::AddStake;
use bittensor_node_subtensor::types::{AccountId32, NetUid, TaoBalance};

let call = AddStake {
    hotkey: AccountId32(hotkey_bytes),
    netuid: NetUid::new(1),
    amount_staked: TaoBalance(1_000_000_000),
};

let mut wire = [0_u8; AddStake::ENCODED_BYTES];
let written = call.encode_into(&mut wire)?;
```

See [`docs/examples/`](docs/examples) for compiled C11/C++17 examples and
[Rust interface](docs/RUST_API.md) for end-to-end Rust usage.

## Architecture

Ten `#![no_std]`, `#![forbid(unsafe_code)]` crates form the protocol core.
Every output buffer, scratch buffer, workspace, and cursor is caller-owned.

| Crate | Scope |
|---|---|
| [`bittensor-scale`](core/scale) | SCALE compact integers, primitives, byte strings, and text |
| [`bittensor-crypto`](core/crypto) | Substrate hashes, SHA-384/HMAC-SHA-384, HKDF, BIP-39, SURI, ed25519, sr25519, secp256k1, NIST P-384, ML-DSA-44/65, SLH-DSA-SHAKE-128s, Falcon-512/1024, and derived accounts |
| [`bittensor-timelock`](core/timelock) | drand IBE (BLS12-381) and Subtensor timelocked weights |
| [`bittensor-shield`](core/shield) | MEV Shield ML-KEM-768 and XChaCha20-Poly1305 encryption and transaction binding |
| [`bittensor-metadata`](core/metadata) | Metadata V15/V16 decoding, cursors, typed encoding, RFC-0078 proofs, and storage proofs |
| [`bittensor-runtime`](core/runtime) | Substrate extrinsic encoding/decoding, signing payloads, and eras |
| [`bittensor-subtensor`](core/subtensor) | Weights, signing transactions, `pallet-pq-keys`, `SubtensorSignature`, authorization profiles, receiving addresses, call preimages, versioned orders, and EVM aliases |
| [`bittensor-evm`](core/evm) | H160 conversion, account association, and Legacy / EIP-2930 / 1559 / 7702 transactions |
| [`bittensor-rpc`](core/rpc) | JSON-RPC framing and `btauth/1` request signing |
| [`bittensor-weights`](core/weight_types) | Shared `Uid` and `Weight` carriers |

Supporting packages:

- **Timing primitives:** [`core/timing`](core/timing) (`bittensor-timing`)
- **C ABI:** [`include/bittensor.h`](include/bittensor.h), [`core/c`](core/c) (`bittensor-c`), and [`core/link_root`](core/link_root) (`bittensor-link-root`)
- **Runtime compiler:** [`tools/runtime/compiler`](tools/runtime/compiler) and [`tools/runtime/compile`](tools/runtime/compile) generate a typed C header (`bittensor_<stem>.h`) and standalone `no_std` Rust crates from any validated Metadata V16 file

## Quick start

**Rust (`Cargo.toml`):**

```toml
[dependencies]
bittensor-crypto = { git = "https://github.com/mcjkula/bittensor-metal", tag = "v0.2.0" }
bittensor-subtensor = { git = "https://github.com/mcjkula/bittensor-metal", tag = "v0.2.0" }
```

**C/C++ from source** (requires Rust 1.100.0 from `rust-toolchain.toml`):

```sh
# Install base header, static/shared libraries, and CMake/pkg-config files
tools/verify.sh release-artifacts --host-only --prefix dist

# Generate typed Subtensor Rust and C packages from pinned Metadata V16
cargo run --locked --release -p bittensor-runtime-compile -- \
  --metal-path ../../../core metadata/subtensor.scale dist/runtime/subtensor
```

See [Getting started](docs/GETTING_STARTED.md) for prebuilt archives, CMake,
pkg-config, and Cortex-M33 cross-compilation.

## Targets

| Target | Output |
|---|---|
| Linux x86-64 | Static and shared libraries |
| macOS arm64 | Static and shared libraries |
| Windows x86-64 | Static library (`bittensor_metal_static.lib`) |
| Cortex-M33 | Freestanding static libraries (soft-float and hard-float) |
| Linux s390x | Big-endian static library |
| RISC-V 32/64 | Freestanding static libraries (`riscv32imac`, `riscv64gc`) |

## Documentation

- [Getting started](docs/GETTING_STARTED.md) — installation, CMake, pkg-config, and cross-compilation
- [Rust interface](docs/RUST_API.md) — `no_std` crate conventions, examples, and module map
- [C interface](docs/C_API.md) — ABI contract, buffers, error codes, cursors, and crypto families
- [Runtime generation](docs/RUNTIME.md) — Metadata V16 compiler and generated Subtensor interfaces
- [Performance](docs/PERFORMANCE.md) — Cortex-M33 footprints, QEMU budgets, and host benchmarks
- [Safety](docs/SAFETY.md) — memory guarantees, constant-time discipline, and trust boundaries
- [Security](docs/SECURITY.md) — vulnerability reporting
- [Contributing](docs/CONTRIBUTING.md) — workspace layout and verification suites

## License

MIT. See [LICENSE](LICENSE).
