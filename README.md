<p align="center">
  <img src="docs/media/bittensor-metal.png" width="400" alt="Bittensor" />
</p>

<h1 align="center">Bittensor Metal</h1>

<p align="center">
  Zero-allocation C/C++ and Rust library for Bittensor.
</p>

---

Bittensor Metal ships as a C11/C++17 library and as `no_std` Rust crates.
Written in Rust, it covers the Subtensor wire format, Metadata V15/V16,
RFC-0078 proofs, and classical/post-quantum cryptography with **one** external
dependency (`zeroize`), **zero** heap allocations, **zero** `unsafe` in protocol
crates, and **zero** surviving panic paths at link time.

It compiles for Linux, macOS, Windows, big-endian `s390x`, RISC-V, and
Cortex-M33 microcontrollers (e.g. Raspberry Pi Pico 2 / RP2350), where a full
classical signing closure links in **154 KB** (`78 KB` for key derivation alone,
`228 KB` for the complete classical union, with `0 B` of ML-DSA-65 or Falcon
code retained when unused).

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

See [`docs/examples/`](docs/examples) for complete compiled examples, including
dynamic Metadata V16 call encoding and value-cursor traversal.

## Architecture

Ten `no_std`, `#![forbid(unsafe_code)]` crates form the protocol core. Every
output buffer, scratch buffer, workspace, and cursor is caller-owned. Every
error enum implements `Display` and `core::error::Error` with `source()` and
`From`; every secret type and secret-holding scratch type implements `Zeroize`,
`Drop`, and `ZeroizeOnDrop` (public-input verification scratches implement
`Zeroize`).

| Crate | Scope |
|---|---|
| [`bittensor-scale`](core/scale) | SCALE compact integers, primitives, byte strings, and text |
| [`bittensor-crypto`](core/crypto) | Substrate hashes, SHA-384/HMAC-SHA-384, HKDF, BIP-39, SURI, ed25519, sr25519, secp256k1/ECDSA, NIST P-384/ECDSA, ML-DSA-44/65, SLH-DSA-SHAKE-128s, Falcon-512/1024, and derived accounts |
| [`bittensor-timelock`](core/timelock) | drand IBE (BLS12-381) and Subtensor timelocked weights |
| [`bittensor-shield`](core/shield) | MEV Shield ML-KEM-768 and XChaCha20-Poly1305 encryption and transaction binding |
| [`bittensor-metadata`](core/metadata) | Metadata V15/V16 decoding, cursors, typed encoding, RFC-0078 proofs, and storage proofs |
| [`bittensor-runtime`](core/runtime) | Substrate extrinsic encoding/decoding, signing payloads, and eras (`era`, `cursor`, `encoding`, `extensions`, `extrinsic`, `message`, `sign`, `signed`) |
| [`bittensor-subtensor`](core/subtensor) | Weights, signing transactions, authorization profiles, `pallet-pq-keys` & `SubtensorSignature`, receiving addresses, call preimages, versioned orders, and EVM aliases |
| [`bittensor-evm`](core/evm) | H160 conversion, account association, and Legacy / EIP-2930 / 1559 / 7702 transactions |
| [`bittensor-rpc`](core/rpc) | JSON-RPC framing and `btauth/1` request signing |
| [`bittensor-weights`](core/weight_types) | Shared `Uid` and `Weight` carriers |

- **Timing primitives**: [`core/timing`](core/timing) (`bittensor-timing`)
- **C ABI**: [`include/bittensor.h`](include/bittensor.h) + [`core/c`](core/c) (`bittensor-c`) + [`core/link_root`](core/link_root) (`bittensor-link-root`)
- **Runtime compiler**: [`tools/runtime/compiler`](tools/runtime/compiler) (`bittensor-runtime-compiler`) and [`tools/runtime/compile`](tools/runtime/compile) (`bittensor-runtime-compile`) turn any validated Metadata V16 file into a typed C header (`bittensor_<stem>.h`) and standalone `no_std` Rust packages (`interface/`, `c/`, `link_root/`)

## Build

Requires Rust 1.100.0 (`rust-toolchain.toml`).

```sh
# Build and install static/shared libraries, header, and CMake/pkg-config files
tools/verify.sh release-artifacts --prefix dist

# Host libraries only (skips Cortex-M33 archives)
tools/verify.sh release-artifacts --host-only --prefix dist

# Install the generated Subtensor C libraries, headers, and CMake/pkg-config files
tools/verify.sh runtime-artifacts --host-only --prefix dist

# Compile and run the C11 and C++17 examples
tools/verify.sh docs-examples

# Generate typed Rust and C interfaces from a Metadata V16 file
cargo run --locked --release -p bittensor-runtime-compile -- \
  --metal-path ../../../core metadata/subtensor.scale dist/runtime/subtensor
```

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

- [Getting started](docs/GETTING_STARTED.md) — Rust crates, installation, CMake, pkg-config, cross-compilation
- [C interface](docs/C_API.md) — ABI conventions, buffer ownership, error codes
- [Runtime generation](docs/RUNTIME.md) — Metadata V16 compiler and generated interfaces
- [Performance](docs/PERFORMANCE.md) — host benchmarks and Cortex-M33 footprints
- [Safety](docs/SAFETY.md) — memory model, constant-time discipline, trust boundaries
- [Security](docs/SECURITY.md) — vulnerability reporting
- [Contributing](docs/CONTRIBUTING.md) — workspace layout and local verification

## License

MIT. See [LICENSE](LICENSE).
