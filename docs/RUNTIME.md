# Runtime generation

`bittensor-runtime-compile` turns a validated Metadata V16 file (up to 16 MiB)
into a typed C11/C++17 header and standalone `no_std` Rust packages. Generated
code uses static dispatch and resolved layouts over the core crates—there is no
runtime metadata resolver or fallback registry.

## Generate

```sh
cargo run --locked --release -p bittensor-runtime-compile -- \
  --metal-path ../../../core \
  metadata/subtensor.scale dist/runtime/subtensor
```

### CLI options

| Option | Behavior |
|---|---|
| `-h`, `--help` | Print usage text and exit |
| `--force` | Replace an existing non-empty output directory via staged rename with backup rollback |
| `--prefix <name>` | Override the C identifier stem prefix (default derives from `spec_name`, stripping a leading `node-`/`node_`) |
| `--crate-name <name>` | Override the base Cargo package name (default `bittensor-<spec-name>`) |
| `--metal-path <dir>` | Path to Bittensor Metal's `core/` directory (relative to `<output-dir>` or absolute) |
| `--metal-git <url>` | Git repository URL for Bittensor Metal dependencies |
| `--metal-rev <rev>` | Git revision or tag (requires `--metal-git`) |
| `--rust-only` | Emit only the standalone Rust `interface/` package |
| `--c-only` | Emit only the C header, `c/`, and `link_root/` packages |

### Output layout

For `node-subtensor`, default options derive the C stem `subtensor` and base
package name `bittensor-node-subtensor`:

- `bittensor_subtensor.h` — typed C11/C++17 header (includes `bittensor.h`)
- `interface/` (`bittensor-node-subtensor`) — standalone `#![no_std]`, `#![forbid(unsafe_code)]` Rust package (76 files) with its own `Cargo.toml`
- `c/` (`bittensor-node-subtensor-c`) — standalone package defining generated C exports
- `link_root/` (`bittensor-node-subtensor-link-root`) — standalone static-library root bundling base and generated exports

- **Pinned fixture:** `metadata/subtensor.scale` is `node-subtensor` Finney
  mainnet spec `607` (`spec_version: 607`, `transaction_version: 3`,
  `542,765` B, `994` types, `32` pallets, `588` storage entries, `14`
  extensions, RFC-0078 digest
  `916027197bbc2040c9c723a2eac651e4899d59a8860f5f99659a6871a3cad752`), producing
  **2,278** generated C exports (**2,742** combined with the **464** base
  exports) and all **439** pallet calls in `bittensor-node-subtensor`.
- **C prefixes:** functions `bt_<stem>_*`, types `Bt<Stem>*`, macros
  `BT_<STEM>_*` (for `node-subtensor`: `bt_subtensor_*`, `BtSubtensor*`,
  `BT_SUBTENSOR_*`).

## Using the generated interface

### Rust

Depend on `bittensor-node-subtensor` (`interface/`) directly—no `c/`,
`link_root/`, or `Metadata` workspace needed:

```rust
use bittensor_node_subtensor::calls::subtensor_module::AddStake;
use bittensor_node_subtensor::types::{AccountId32, NetUid, TaoBalance};

let call = AddStake {
    hotkey: AccountId32(hotkey),
    netuid: NetUid::new(1),
    amount_staked: TaoBalance(1_000_000_000),
};
let mut wire = [0_u8; AddStake::ENCODED_BYTES];
let written = call.encode_into(&mut wire)?;
```

`bittensor-node-subtensor` exports `calls` (all 439 calls plus
`calls::RuntimeCall`), `extensions::TransactionExtensions`, `extrinsic`
(`encode_bare`, `encode_signed_{ed25519,sr25519,ecdsa}`,
`encode_signed_raw_address_{ed25519,sr25519,ecdsa}`,
`sign_{ed25519,sr25519,ecdsa}`, `decode`), `storage`, `constants`, `events`,
`errors`, `apis`, `views`, `custom`, `cursor`, `types`, `error`, and `runtime`.

### C11 / C++17

Install the combined headers (`bittensor.h` + `bittensor_subtensor.h`), static
and shared libraries (`libbittensor_subtensor`), and CMake/pkg-config files into
`dist/`:

```sh
tools/verify.sh runtime-artifacts --host-only --prefix dist
```

(Omit `--host-only` to also install Cortex-M33 soft- and hard-float static
archives.) Then link via CMake (`find_package(BittensorSubtensor 0.1 REQUIRED)`
and `BittensorSubtensor::subtensor`, `::subtensor_static`, or
`::subtensor_shared`) or pkg-config (`pkg-config --cflags --libs
bittensor-subtensor`):

```c
#include "bittensor_subtensor.h"
```

Or build the static archive directly from any freshly generated `link_root/`
(Cargo emits `libbittensor_node_subtensor_link_root.a`; `tools/verify.sh
runtime-artifacts` installs it as `libbittensor_subtensor.a` alongside the
shared library):

```sh
cargo rustc --release \
  --manifest-path dist/runtime/subtensor/link_root/Cargo.toml \
  --crate-type staticlib
```

Link the generated Subtensor library **alone**—it already bundles all base `bt_*`
exports alongside `bt_subtensor_*`. See
[`docs/examples/subtensor_add_stake.c`](examples/subtensor_add_stake.c) and
[`docs/examples/subtensor_set_weights.c`](examples/subtensor_set_weights.c) for
complete compiled examples.

## How types map

- **Reachable closure only:** calls, storage entries, constants, events, pallet
  errors, runtime APIs, view functions, custom values, and extrinsic extensions
  define the emitted closure; unreachable registry types are omitted.
- **Verbatim names and base-type reuse:** named types keep verbatim upstream
  scale-info names and remain nominal across newtypes (`TaoBalance` and
  `AlphaBalance` are distinct). Generated C headers reuse base types directly
  (`BtAccountId32`, `BtH160`, `BtH256`, `BtU256`, `BtNetUid`,
  `BtNetUidStorageIndex`, `BtRuntimeOptionalEra`, `BtU128`, `BtI128`, `BtBool`,
  `BtSlice`) instead of emitting duplicates. Compact wrappers and single-field
  union arms are unwrapped directly to their inner carrier.
- **Native Rust carriers:** generated Rust uses `Option<T>`, `Result<T, E>`,
  `bool`, `&[T]`, `&[u8]`, `&str`, unsplit structs, core `Era`/`NetUid`/`NetUidStorageIndex`,
  and zero-copy `Cursor<'a, T>` implementing `Iterator<Item = Result<T, DecodeError>>`.
- **Zero-copy dynamic outputs:** fixed types decode directly; dynamic
  composites, variants, and sequences return validated borrowed views and
  copyable cursors over the input SCALE bytes without allocating.
- **Typed dynamic C inputs:** compact fields take native integers, sequences
  take typed borrowed slices (`ptr`, `len`), strings take UTF-8 `BtSlice`, bit
  sequences take bit count plus canonical packed bytes, and variants take tagged
  unions using SCALE indices.
- **Extrinsics & extensions:** generated `extrinsic` encoders and signers
  (`bt_subtensor_extrinsic_{ed25519,sr25519,ecdsa}_{encode,sign}`,
  `*_raw_address_encode`, and Rust `extrinsic::*`) take typed
  `TransactionExtensions` aggregates with zero `Metadata` workspace.
  `CheckSpecVersion` and `CheckTxVersion` encode directly from the compiled
  runtime identity; `.implicit` fields are ignored when attaching an existing
  signature (C callers may zero-init them).
- **Cursor end states:** C sequence cursors set `out_has_item = BT_BOOL_FALSE`
  and leave `out_item` unchanged; C extrinsic cursors set
  `out_has_value = BT_BOOL_FALSE` and clear `out_part`; Rust cursors return
  `None`.

## Runtime identity and upgrades

`bittensor_node_subtensor::runtime` exports `NAME`, `SPEC_VERSION`,
`TRANSACTION_VERSION`, and `METADATA_HASH` (BLAKE2b-256 of the exact Metadata
V16 bytes; mirrored in C as `BT_SUBTENSOR_SPEC_VERSION`,
`BT_SUBTENSOR_TRANSACTION_VERSION`, and `BT_SUBTENSOR_METADATA_HASH`).
Generated functions take no metadata handle or workspace.

**Any byte change in `metadata.scale` requires regeneration.** Because type
names follow scale-info paths rather than numeric TypeIds, harmless registry
reorders keep generated signatures stable.

For runtime-independent code (or hardware signers that verify untrusted
metadata via RFC-0078 proofs), use the base `bittensor-metadata` and
`bittensor-runtime` crates; see
[C interface](C_API.md#retained-subtensor-construction).

## Verification

```sh
tools/verify.sh runtime-golden     # Regenerate and diff against tests/runtime/golden/subtensor/
tools/verify.sh runtime-kat        # Run generated Rust, C11, and C++17 KATs
tools/verify.sh runtime-artifacts                        # Build, install-smoke, and verify export sets across all targets
tools/verify.sh runtime-artifacts --host-only --prefix dist  # Install host generated libraries + CMake/pkg-config
tools/verify.sh docs-examples      # Compile and run documentation examples
```
