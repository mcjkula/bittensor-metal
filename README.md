<p align="center">
  <img src="docs/media/bittensor-metal.png" width="400" alt="Bittensor" />
</p>

<h1 align="center">Bittensor Metal</h1>

<p align="center">
  Zero-allocation C/C++ and Rust library for Bittensor. Part of the <a href="https://github.com/shukuzo">Shukuzo</a> stack.
</p>

---

Bittensor Metal ships as a C11/C++17 library and as `no_std` Rust crates.
Written in Rust, it implements the Subtensor wire format, Metadata V15/V16,
RFC-0078 proofs, and classical and post-quantum cryptography with **one**
external dependency (`zeroize`), **zero** heap allocations, **zero** `unsafe`
in protocol crates, and **zero** surviving panic paths at link time.

It targets Linux, macOS, Windows, big-endian `s390x`, RISC-V, WebAssembly
(`wasm32`), and Cortex-M33 microcontrollers (including Raspberry Pi Pico 2 /
RP2350), where a full
classical signing closure links in **155 KB** (**78 KB** for key derivation
alone, **229 KB** for the complete classical union, with **0 B** of
post-quantum or P-384 code retained when unused).

## At a glance

Sign and verify with `sr25519` using only stack memory against the base
library (`bittensor.h` / `bittensor-crypto`):

**C11**

```c
#include "bittensor.h"
#include <stdio.h>

int main(void) {
  const BtSr25519MiniSecret seed = {{0x42}};
  const BtSr25519SigningEntropy entropy = {{0x24}};
  BtSr25519Keypair keypair;
  BtSr25519PublicKey pubkey;
  BtSr25519Signature sig;
  const BtSr25519SignInput input = {
      BT_LIT(BT_CRYPTO_SR25519_SUBSTRATE_CONTEXT),
      BT_LIT("hello bittensor"),
  };

  BtStatus status = bt_crypto_sr25519_keypair_from_mini_secret(&seed, &keypair);
  if (status == BT_STATUS_OK) status = bt_crypto_sr25519_public_key(&keypair, &pubkey);
  if (status == BT_STATUS_OK) status = bt_crypto_sr25519_sign(&keypair, &input, &entropy, &sig);
  if (status == BT_STATUS_OK) status = bt_crypto_sr25519_verify(&sig, &pubkey, &input);
  BtStatus wipe = bt_crypto_zeroize(BT_MUT_SLICE((uint8_t *)&keypair, sizeof keypair));
  if (status != BT_STATUS_OK || wipe != BT_STATUS_OK) return 1;

  puts("verified");
  return 0;
}
```

**Rust**

```rust
use bittensor_crypto::sr25519::{self, Keypair, SignInput, Signature};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut keypair = Keypair::ZERO;
    keypair.expand(&[0x42; 32]); // wiped automatically on drop

    let input = SignInput { context: b"substrate", message: b"hello bittensor" };
    let mut sig = [0_u8; sr25519::SIGNATURE_BYTES];
    keypair.sign(&input, &[0x24; 32], &mut sig)?;

    assert!(sr25519::verify(&Signature { bytes: sig }, &keypair.public_key(), &input)?);
    Ok(())
}
```

## Quick start

**Rust (`Cargo.toml`):**

```toml
[dependencies]
bittensor-crypto = "0.2.2"
bittensor-subtensor = "0.2.2"
```

**C/C++:** download a prebuilt release archive (no Rust required) or build from
source with Rust 1.100.0 (`rust-toolchain.toml`):

```sh
tools/verify.sh release-artifacts --host-only --prefix dist
PKG_CONFIG_PATH="$PWD/dist/lib/pkgconfig" \
  cc -std=c11 main.c -o example $(pkg-config --cflags --libs bittensor-metal)
```

See [Getting started](docs/GETTING_STARTED.md) for CMake, static linking, and
Cortex-M33 cross-compilation.

## Generated Subtensor interface

Generate typed C (`bittensor_subtensor.h`) and standalone `no_std` Rust
(`bittensor-node-subtensor`) bindings directly from a Metadata V16 file—static
dispatch, resolved layouts, and zero runtime metadata resolver:

```sh
cargo run --locked --release -p bittensor-runtime-compile -- \
  --metal-path ../../../core metadata/subtensor.scale dist/runtime/subtensor
```

Then encode calls such as `SubtensorModule::add_stake` directly into a stack
buffer:

**C11** (link against `tools/verify.sh runtime-artifacts --host-only --prefix dist`)

```c
#include "bittensor_subtensor.h"
#include <string.h>

int main(void) {
  const uint8_t hotkey_bytes[32] = {0x11};
  BtSubtensorAddStakeArgs args;
  memset(&args, 0, sizeof args);
  memcpy(args.hotkey.bytes, hotkey_bytes, sizeof args.hotkey.bytes);
  args.netuid.value = 1u;
  args.amount_staked.value = UINT64_C(1000000000);

  uint8_t wire[BT_SUBTENSOR_ADD_STAKE_BYTES];
  return bt_subtensor_call_add_stake_encode(&args, wire) == BT_STATUS_OK ? 0 : 1;
}
```

**Rust** (`bittensor-node-subtensor = { path = "./dist/runtime/subtensor/interface" }`)

```rust
use bittensor_node_subtensor::calls::subtensor_module::AddStake;
use bittensor_node_subtensor::types::{AccountId32, NetUid, TaoBalance};

fn main() -> Result<(), bittensor_node_subtensor::error::EncodeError> {
    let call = AddStake {
        hotkey: AccountId32([0x11; 32]),
        netuid: NetUid::new(1),
        amount_staked: TaoBalance(1_000_000_000),
    };

    let mut wire = [0_u8; AddStake::ENCODED_BYTES];
    let written = call.encode_into(&mut wire)?;
    assert_eq!(written, AddStake::ENCODED_BYTES);
    Ok(())
}
```

See [Runtime generation](docs/RUNTIME.md) and [`docs/examples/`](docs/examples)
for complete C11/C++17 and Rust examples.

## Architecture

Ten `#![no_std]`, `#![forbid(unsafe_code)]` crates form the protocol core.
Every output buffer, scratch buffer, workspace, and cursor is caller-owned.

| Crate | Scope |
|---|---|
| [`bittensor-scale`](core/scale) | SCALE compact integers, primitives, byte strings, and text |
| [`bittensor-crypto`](core/crypto) | Substrate hashes, SHA-384/HMAC-SHA-384, HKDF, BIP-39, SURI, ed25519, sr25519, secp256k1, NIST P-384, ML-DSA-44/65/87, SLH-DSA-SHAKE-128s, Falcon-512/1024, and derived accounts |
| [`bittensor-timelock`](core/timelock) | drand IBE (BLS12-381) and Subtensor timelocked weights |
| [`bittensor-shield`](core/shield) | MEV Shield ML-KEM-768 and XChaCha20-Poly1305 encryption and transaction binding |
| [`bittensor-metadata`](core/metadata) | Metadata V15/V16 decoding, cursors, typed encoding, RFC-0078 proofs, and main/child/multi-key storage proofs |
| [`bittensor-runtime`](core/runtime) | Substrate extrinsic encoding/decoding, signing payloads, eras, block headers, `extrinsics_root`, and classical GRANDPA verification |
| [`bittensor-subtensor`](core/subtensor) | Weights, signing transactions, `pallet-pq-keys`, `SubtensorSignature`, post-quantum GRANDPA verification, authorization profiles, receiving addresses, call preimages, versioned orders, and EVM aliases |
| [`bittensor-evm`](core/evm) | H160 conversion, account association, and Legacy / EIP-2930 / 1559 / 7702 transactions |
| [`bittensor-rpc`](core/rpc) | JSON-RPC framing and `btauth/1` payloads, headers, and verification |
| [`bittensor-weights`](core/weight_types) | Shared `Uid` and `Weight` carriers |

Supporting packages:

- **Timing primitives:** [`core/timing`](core/timing) (`bittensor-timing`)
- **C ABI:** [`include/bittensor.h`](include/bittensor.h), [`core/c`](core/c) (`bittensor-c`), and [`core/link_root`](core/link_root) (`bittensor-link-root`)
- **Runtime compiler:** [`tools/runtime/compiler`](tools/runtime/compiler) and [`tools/runtime/compile`](tools/runtime/compile) generate a typed C header (`bittensor_<stem>.h`) and standalone `no_std` Rust crates from any validated Metadata V16 file

## Targets

| Target | Output |
|---|---|
| Linux x86-64 | Static and shared libraries |
| Linux arm64 | Static and shared libraries |
| macOS arm64 | Static and shared libraries |
| Windows x86-64 | Static library (`bittensor_metal_static.lib`) |
| Cortex-M33 | Freestanding static libraries (soft-float and hard-float) |
| Linux s390x | Big-endian static library |
| RISC-V 32/64 | Freestanding static libraries (`riscv32imac`, `riscv64gc`) |
| WebAssembly (`wasm32-unknown-unknown`) | `no_std` Rust crates |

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
