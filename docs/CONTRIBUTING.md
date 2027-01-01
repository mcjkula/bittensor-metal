# Contributing

## Toolchain

Use Rust 1.100.0 (`rust-toolchain.toml`). Before opening a change, run:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --release --locked --workspace
```

This repository also follows PlainStyle (local `plainstyle check` and
`plainstyle audit` gates run by maintainers). `.clang-format` configures
formatting for `include/bittensor.h`.

## Workspace layout

Ten `#![no_std]`, `#![forbid(unsafe_code)]` crates under `core/` own all
protocol logic, with `zeroize` (no default features) as the sole external
dependency.

Only five crates contain `unsafe`:

- `core/timing` (`bittensor-timing`) — constant-time barriers, AArch64 `dit`/`sb`, volatile stack wipe
- `core/c` (`bittensor-c`) — handwritten C ABI exports
- `tests/runtime/golden/subtensor/c` (`bittensor-node-subtensor-c`) — generated C exports (standalone package)
- `tools/release/constant_time_c` (`constant_time_c`) — constant-time measurement entry points
- `tests/allocators` (`allocators`) — dev-only allocator helpers

Static archives build from `core/link_root` (`bittensor-link-root`) and
generated `link_root/` (`bittensor-node-subtensor-link-root`), whose
`#[panic_handler]` calls the undefined symbol
`bt_panic_path_survived_optimization` so any surviving panic path fails the
link.

## Verification

All checks run locally via `tools/verify.sh` (pass specific steps or run with
no arguments for the full suite):

| Step | What it checks |
|---|---|
| `conformance` / `conformance-be` | C KATs natively and on big-endian `s390x` under QEMU |
| `header-binding` / `header-portability` | C11/C++17 header ABI match across all 10 targets |
| `c-api-negative` | Compile-fail type-safety checks on the C header |
| `c-consumer-smoke` / `c-consumer-qemu` | CMake/pkg-config consumers on host and Cortex-M33 QEMU (`eabi`/`eabihf`) |
| `freestanding-matrix` / `freestanding-link` | Cross-target archives, link-time panic trap, and M33 `wipe_stack` depth checks |
| `wasm32-check` | Compiles `bittensor-timing` and all ten protocol crates for `wasm32-unknown-unknown` (debug and release) |
| `runtime-golden` / `runtime-kat` / `runtime-artifacts` | Generated Subtensor diff, Rust/C/C++ KATs, and combined archive exports |
| `docs-examples` | Compiles and runs all examples under `docs/examples/` |
| `miri` | Runs Miri across every `unsafe` workspace crate |
| `upstream` | Differential oracles against upstream Rust/JS crates (`fips204`, `fips205`, `p384`, `fn-dsa`, `schnorrkel`, `subxt`, `alloy`, etc.) |
| `fuzz-canary` / `fuzz` | Verifies fuzzer crash capture and runs `tests/fuzz/` targets |
| `constant-time` | Five-process Welch t-test constant-time harness |
| `bench` / `bench-compare` / `budget` | Host benchmarks, comparator suite, and M33 QEMU instruction/stack budget |
| `release-artifacts` / `source-package` / `package-version` | Installed prefix layout, offline vendored tarball, and version pins |

Quick smoke run during development:

```sh
tools/verify.sh conformance header-binding header-portability c-api-negative docs-examples
tools/verify.sh miri
```

## Patch guidelines

- Keep protocol logic in its owning Rust crate; `core/c` only validates FFI
  boundaries and delegates.
- Keep `include/bittensor.h`, `core/c`, tests, examples, and docs in sync in
  the same change.
- Use upstream Substrate, Subtensor, scale-info, and cryptographic names.
- Add upstream test vectors for any wire or cryptographic change.
- Never silently drop or default malformed external input; return a typed error.
- Before removing any security check, prove via a mutation that a retained test
  catches the failure.
- Measure performance changes in release builds (`--release --locked`).

Report security issues privately via [Security](SECURITY.md).
