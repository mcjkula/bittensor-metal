# Runtime generation

`runtime_compile` turns a validated Metadata V16 file (up to 16 MiB) into a
typed C11/C++17 header and three `no_std` Rust packages. Generated code uses
static dispatch and resolved layouts over the core crates—there is no runtime
metadata resolver or fallback registry.

## Generate

```sh
cargo run --locked --release -p runtime_compile -- metadata/subtensor.scale dist/runtime/subtensor
```

Output (prefixes derive from the metadata's `spec_name`, e.g. `node_subtensor`):

- `bittensor_metal_<spec_name>.h` — typed C11/C++17 header (includes the base header)
- `interface/` (`runtime_interface`) — `no_std`, `#![forbid(unsafe_code)]` Rust crate
- `c/` (`runtime_interface_c`) — generated C exports
- `link_root/` (`runtime_interface_link_root`) — static-library root bundling base and generated exports

- **Pinned fixture:** `metadata/subtensor.scale` is `node-subtensor` Release 499
  (`spec_version: 499`, `transaction_version: 2`, `463,315` B, `887` types,
  `29` pallets, `473` storage entries, `13` extensions, RFC-0078 digest
  `dcef2e368f985b65aedd843aa5e2fb9fc35ac4fd767b8eedd81d09d1475e713f`), producing
  `1,897` generated C exports (`2,358` combined with the `461` base exports).
- **C prefixes:** functions `bittensor_metal_<spec_name>_*`, types
  `BittensorMetal<SpecName>*`, macros `BITTENSOR_METAL_<SPEC_NAME>_*`.

## Using the generated interface

### Rust

Depend on `runtime_interface` (`interface/`) directly—no `c/` or `link_root/`
needed:

```rust
use runtime_interface::calls::subtensor_module::add_stake;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

let arguments = add_stake::Arguments {
    hotkey: AccountId32 { value: hotkey },
    netuid: NetUid { value: 1 },
    amount_staked: TaoBalance { value: 1_000_000_000 },
};
let mut wire = [0_u8; add_stake::Arguments::ENCODED_BYTES];
let _rest = arguments.encode_into(&mut wire)?;
```

### C11 / C++17

Include the generated header (which pulls in `bittensor_metal.h`) and link the
single combined static archive from `runtime_interface_link_root`:

```sh
cargo rustc --locked --release -p runtime_interface_link_root --crate-type staticlib
```

```c
#include "bittensor_metal_node_subtensor.h"
```

Link `runtime_interface_link_root` **alone**—it already bundles all base
`bittensor_metal_*` exports alongside the generated ones. See
[`docs/examples/subtensor_add_stake.c`](examples/subtensor_add_stake.c) and
[`docs/examples/subtensor_set_weights.c`](examples/subtensor_set_weights.c) for
complete compiled examples.

## How types map

- **Reachable closure only:** calls, storage entries, constants, events, pallet
  errors, runtime APIs, view functions, custom values, and extrinsic extensions
  define the emitted closure; unreachable registry types are omitted.
- **Nominal identity:** named types follow their full scale-info path and stay
  distinct across newtypes (e.g. `TaoBalance` and `AlphaBalance` are not
  interchangeable). Unambiguous generic suffixes (`Info`, `Data`, `State`) are
  stripped in Rust names; C keeps verbatim scale-info spelling.
- **Zero-copy dynamic outputs:** fixed types decode directly; dynamic composites,
  variants, and sequences return validated borrowed views and copyable cursors
  over the input SCALE bytes—nothing allocates or materializes a tree.
- **Typed dynamic inputs:** compact values take integers, sequences take typed
  borrowed slices, strings take UTF-8 slices, bit sequences take bit count plus
  canonical packed bytes, and variants take tagged unions using SCALE indices.
- **Extrinsics & extensions:** generated `extrinsic_{ed25519,sr25519,ecdsa}_encode`
  and `*_raw_address_encode` take typed `TransactionExtensions` aggregates.
  `CheckSpecVersion` and `CheckTxVersion` encode directly from the compiled
  runtime identity; `.implicit` fields are ignored when attaching an existing
  signature (C callers may zero-init them).
- **Cursor end states:** sequence cursors set `out_has_item = false` and leave
  `out_item` unchanged; extrinsic cursors set `out_has_value = false` and clear
  `out_part`.

## Runtime identity and upgrades

`runtime_interface::runtime` exports `NAME`, `SPEC_VERSION`,
`TRANSACTION_VERSION`, and `METADATA_HASH` (mirrored as C constants). Generated
functions take no metadata handle or workspace.

**Any byte change in `metadata.scale` requires regeneration.** Because type
names follow full scale-info paths rather than numeric TypeIds, harmless
registry reorders keep generated signatures stable.

For runtime-independent code (or hardware signers that verify untrusted
metadata via RFC-0078 proofs), use the base `metadata` and `runtime` crates;
see [C interface](C_API.md#retained-subtensor-construction).

## Verification

```sh
tools/verify.sh runtime-golden     # Regenerate and diff against tests/runtime/golden/subtensor/
tools/verify.sh runtime-kat        # Run generated Rust, C11, and C++17 KATs
tools/verify.sh runtime-artifacts  # Build and verify export sets across all targets
tools/verify.sh docs-examples      # Compile and run documentation examples
```
