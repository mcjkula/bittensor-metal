# Safety

Metal operates exclusively on caller-owned memory—no allocator, locks, global
state, filesystem, network, clock, or RNG.

## Memory and panic guarantees

- **Zero `unsafe` in protocol crates:** all ten core crates and the generated
  `bittensor-node-subtensor` crate set `#![forbid(unsafe_code)]`.
- **Safe C boundary:** `bittensor-c` (`core/c`) validates nullness, alignment,
  checked length arithmetic, and pairwise non-overlap before forming any `&mut`,
  accepts uninitialized outputs and scratch, and writes out-parameters with
  `write_unaligned` only after fallible work succeeds. All workspace `unsafe`
  crates (`bittensor-timing`, `bittensor-c`, `constant_time_c`, dev-only
  `allocators`) are verified under Miri (`tools/verify.sh miri`).
- **Link-time panic trap:** both `dev` and `release` enable
  `overflow-checks = true` and `panic = "abort"`. `bittensor-link-root` and
  generated `bittensor-node-subtensor-link-root` define a `#[panic_handler]`
  referencing the undefined symbol `bt_panic_path_survived_optimization`, so
  any surviving panic path breaks the link on every target.
- **Bounded traversal:** SCALE and Metadata nesting caps at depth 64
  (root = 0); JSON caps at 8 open containers.
- **Handle lifetimes and consumption:** keep `BtMetadata` and its backing bytes
  at a stable address while borrowed. Retained signing transitions transfer
  ownership; terminal success marks handles and copied cursors
  `BT_STATUS_CONSUMED`. Reusing or overwriting backing memory ends the prior
  lifetime—discard all dependent handles and cursors first (Metal does not
  track generations across reuse).
- **Reentrancy:** calls are reentrant and thread-safe when writable buffers are
  disjoint and borrowed inputs stay immutable.

## Secrets and constant-time discipline

Callers supply all private keys, seeds, nonces, and signing entropy and remain
responsible for storing and wiping their own buffers. Every secret type and
secret-holding scratch type implements `Zeroize`, `Drop`, and `ZeroizeOnDrop`,
and redacts `fmt::Debug` (public-input verification scratches implement
`Zeroize`). Metal also wipes internal secret locals and bounded stack frames
(`bittensor_timing::wipe_stack`, verified against Cortex-M33 call depths by
`tools/verify.sh freestanding-link`).

| Component | Timing model | Notes |
|---|---|---|
| Ed25519 / sr25519 signing | Constant-time | Fixed-base tables, CT scalar ops; ZIP-215 public verification may vary with public inputs. |
| secp256k1 / NIST P-384 ECDSA signing | Constant-time | Fixed limb schedule and 4-bit CT generator windows; RFC 6979 retries on invalid `k`/`r`/`s` as specified; canonical low-S enforced. |
| ML-KEM-768 | Constant-time | Fixed-loop noise and polynomial arithmetic; matrix rejection sampling depends only on public `rho`. Implicit rejection uses branchless selection. |
| ML-DSA-65 / ML-DSA-44 (FIPS 204) | Constant-time secret ops | Caller-owned signing and keygen scratch wiped on return and `Drop`; verification enforces Subtensor XOF bounds (`<= 894` B `RejNTTPoly`, `<= 221` B `SampleInBall`). |
| ML-DSA-87 (FIPS 204) | Public-input verification | Verification only; caller-owned `VerifyScratch` implements explicit `Zeroize` and enforces Subtensor XOF bounds (`<= 894` B `RejNTTPoly`, `<= 221` B `SampleInBall`). |
| SLH-DSA-SHAKE-128s (FIPS 205) | Constant-time secret ops | Fixed-step 15-hash WOTS+ signing with branchless digit capture, secret Keccak permutations, iterative zero-recursion treehash, dead-stack wipe. |
| Falcon-512 / 1024 | Constant-time pure integer | Pure-integer CT IEEE-754 `fpr` (`0` FPU instructions, no `libm`); caller scratch wiped on return and `Drop`; mandatory post-sign verify self-check. |
| XChaCha20-Poly1305 / AES-GCM / BLS12-381 | Constant-time secret ops | Tag verified with `bittensor_timing::eql` before writing plaintext. |
| BIP-39 mnemonic conversion | **Variable-time** | Word lookup and variable word lengths branch on secret words; pass a pre-derived mini-secret if a CT boundary is needed. |
| Readable `VersionedOrder` | **Variable-time** | Decimal formatting can leak digit counts before publication. |

**sr25519 soft derivation note:** sibling soft keys share a deterministic nonce
seed derived from the parent nonce; signing still binds context, message,
public key, and fresh caller entropy.

### AArch64 `dit` and `sb`

`bittensor-timing` selects hardware `DIT` and `SB` at compile time when both
target features `+dit` and `+sb` are enabled (default on Apple Silicon) and
selects the portable compiler timing barrier when compiled without them (stock
Linux arm64, Graviton2, Raspberry Pi 4/5), on non-AArch64 targets, under Miri,
or on WebAssembly. A binary compiled with `+dit,+sb` executes those
instructions unconditionally. To opt in on Linux arm64 CPUs with `FEAT_DIT`,
export:

```sh
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUSTFLAGS='-C target-feature=+dit,+sb'
```

When active, the guard sets `DIT`, emits `SB`, holds an `#[inline(never)]`
boundary so secret arithmetic cannot migrate past restoration, and restores
prior state on return, error, or nesting.

### WebAssembly (`wasm32`)

On `wasm32-unknown-unknown`, `bittensor-timing` uses the volatile portable
barrier (`barrier_portable`) and
`core::sync::atomic::compiler_fence(Ordering::SeqCst)` without hardware
`DIT`/`SB` or inline assembly. WebAssembly runtimes, linear memory, and JIT
compilers do not provide constant-time execution or stack-wipe guarantees;
`wasm32` builds are for public-input host operations (decoding, proof
generation, transaction assembly, signature verification), not secret-key
custody.

## Trust boundary

Metal validates syntax, cryptographic integrity, and proof consistency. The
application decides which chain, state root, metadata, node, and transport to
trust.

- **RFC-0078 proofs:** `SigningTransaction` binds the proof's reconstructed
  metadata digest into canonical mode-1 `CheckMetadataHash` (`Some(digest)`),
  so the runtime rejects any transaction whose digest disagrees with the
  reviewed proof. This does **not** prove chain finality or canonicality before
  signing; compare the proof digest against an application pin if required.
  RFC-0078 does not authenticate `CheckTxVersion`.
- **Header and storage proofs:** mortal `SigningTransaction` verifies the
  header hash against the era implicit and checks `System.LastRuntimeUpgrade`
  against that header's state root.
  `HashedAccounts::{Accounts,MlDsaAccounts,EvmAliases}` and
  `MevShield::{NextKey,NextKeyExpiresAt}` use pinned Subtensor storage keys and
  byte grammars. Proof verification proves state-root agreement, not finality
  or unchanged runtime semantics after an upgrade.
- **MEV Shield:** validates `NextKey` (canonical ML-KEM-768 key), exclusive
  expiry against outer header number, `32,768` B / `8,192` B carrier bounds,
  `MAX_SHIELD_ERA_PERIOD = 8`, selected-profile bounds, and same-account
  successor authority transitions. An immortal inner transaction never relaxes
  outer mortality or key-expiry checks.
- **`VersionedOrder`:** RAW `V1`/`V2` signatures cover their order grammar and
  domain fields, not a metadata digest. `VersionedOrder::Authorized` is never
  detached-signed.
- **`btauth/1`:** `"hashed"` and `"hashed-ed25519"` bind `138 B` `BTHMSG01`
  envelopes and reject post-quantum profiles.
- **GRANDPA finality and warp sync:** justification verification checks
  authority membership, duplicate-voter rejection, strict `> 2/3` supermajority
  weight, ancestry hash-chain linkage, GHOST target agreement, and all precommit
  signatures (classical Ed25519 or `subtensor_pq_consensus` PQ/legacy). Warp
  sync advances only on `delay == 0` `ScheduledChange` digests, rejects
  unauthenticated `ForcedChange` digests, and enforces Subtensor PQ
  anti-downgrade laws. Finality verification starts from a caller-trusted
  checkpoint authority set (`set_id`, encoded authority list) and does not
  replace checkpoint distribution or equivocation detection across forks.
- **Fail closed:** malformed input returns a named error—never a silent
  fallback or default value. Live-state checks (nonces, balances, rate limits)
  remain node dispatch checks.

## Outside software tests

Unit tests, Miri, fuzzing, and stack checks do not cover:

- power, electromagnetic, or shared-hardware side channels;
- compiler-introduced microarchitectural timing variance;
- cache or speculative-execution leakage;
- voltage, clock, or radiation fault injection;
- unmeasured boards, memory maps, or toolchain versions.

Report vulnerabilities privately via [Security](SECURITY.md).
