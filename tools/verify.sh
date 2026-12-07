#!/bin/sh
# The project's own steps: each needs a tool outside the pinned toolchain or
# applies to this project alone.
#
#   tools/verify.sh [step [argument...]]...
#
# Runs the named steps in order and stops at the first failure; with no step,
# runs every step except the Pico 2 steps. A word that is not a step name is
# an argument of the step before it. Exit 0 pass, 1 fail, 2 a tool or an
# input could not be found.

set -u

steps='runtime-golden runtime-kat runtime-artifacts header-binding header-portability conformance conformance-be c-api-negative docs-examples c-fixtures
  c-consumer-smoke c-consumer-qemu freestanding-matrix freestanding-link release-artifacts source-package package-version
  constant-time budget bench bench-compare miri fuzz fuzz-canary upstream'
pico_steps=''
nightly=nightly-2026-08-20
toolchain=1.100.0
fuzz_dir=tests/fuzz

root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd) || exit 2
cd "$root" || exit 2
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)

say() {
  printf 'verify: %s\n' "$*" >&2
}

cannot() {
  say "$*"
  exit 2
}

require() {
  for tool in "$@"; do
    command -v "$tool" >/dev/null 2>&1 || cannot "$tool is not installed"
  done
}

# Runs the tests of the package $2 with the arguments after it under the
# nightly, under Miri when $1 is `miri` and natively when it is `native`. The
# allocators use `allocator_api`, stable in the pinned toolchain and not yet in
# that nightly.
nightly_test() {
  mode=$1
  package=$2
  shift 2
  if [ "$mode" = miri ]; then
    set -- miri test --locked -p "$package" "$@"
  else
    set -- test --locked -p "$package" "$@"
  fi
  if [ "$package" = allocators ]; then
    gate='-Zcrate-attr=feature(allocator_api) -Aunstable-features'
    RUSTFLAGS=$gate RUSTDOCFLAGS=$gate cargo "+$nightly" "$@"
  else
    cargo "+$nightly" "$@"
  fi
}

# miri: the tests of every package with unsafe code, under Miri. Each test
# target first runs natively once, which reports the time of every test. The
# tests of all targets are then packed into one shard per CPU, longest first,
# each into the shard with the least time so far; a test counts at least the
# millisecond the report resolves, so the quick tests spread over the shards. A shard runs, for each
# target it holds, one libtest process that runs its tests one at a time, so a
# fixture it opens once serves each of its tests. Every shard and the doc tests
# of each package run at once; every log is printed, and the step fails when
# any of them failed.
step_miri() (
  [ $# -eq 0 ] || cannot "miri takes no argument"
  require awk cargo rustup sort sysctl
  rustup run "$nightly" cargo miri --version >/dev/null 2>&1 || cannot "$nightly has no miri"
  count=${MIRI_JOBS:-$(sysctl -n hw.ncpu)} || cannot "no CPU count"
  if [ -z "${MIRI_JOBS:-}" ] && [ "$count" -gt 4 ]; then count=4; fi
  logs=$(mktemp -d) || cannot "no scratch directory"
  trap 'rm -rf "$logs"' 0
  trap 'rm -rf "$logs"; exit 130' INT
  trap 'rm -rf "$logs"; exit 143' TERM
  targets='timing:--lib c:--lib c:--test:suite allocators:--lib constant_time_c:--lib'
  for target in $targets; do
    nightly_test native $(printf '%s' "$target" | tr ':' ' ') -- \
      -Z unstable-options --report-time >"$logs/$target.native" 2>&1 || {
      cat "$logs/$target.native"
      say "native tests of $target failed"
      return 1
    }
    nightly_test miri $(printf '%s' "$target" | tr ':' ' ') -- --list --format terse \
      >"$logs/$target.list" || return 1
    awk -v target="$target" '
      FNR == NR && $1 == "test" && $3 == "..." && $4 == "ok" {
        cost[$2] = substr($5, 2, length($5) - 3)
      }
      FNR != NR && sub(/: test$/, "") { print cost[$0] + 0.001, target, $0 }
    ' "$logs/$target.native" "$logs/$target.list" >>"$logs/costs" || return 1
  done
  LC_ALL=C sort -k1,1gr -k2,2 -k3,3 "$logs/costs" | awk -v count="$count" '{
    least = 0
    for (shard = 1; shard < count; shard++) if (load[shard] < load[least]) least = shard
    load[least] += $1
    print least, $2, $3
  }' >"$logs/shards"
  pids=''
  shard=0
  while [ "$shard" -lt "$count" ]; do
    log="$logs/shard.$shard.log"
    (
      status=0
      for target in $targets; do
        names=$(awk -v shard="$shard" -v target="$target" \
          '$1 == shard && $2 == target { print $3 }' "$logs/shards")
        [ -n "$names" ] || continue
        nightly_test miri $(printf '%s' "$target" | tr ':' ' ') -- --exact --test-threads=1 \
          -Z unstable-options --report-time $names || status=1
      done
      exit "$status"
    ) >"$log" 2>&1 &
    pids="$pids $!=$log"
    shard=$((shard + 1))
  done
  for package in timing c allocators constant_time_c; do
    log="$logs/$package.doc.log"
    nightly_test miri "$package" --doc >"$log" 2>&1 &
    pids="$pids $!=$log"
  done
  failed=''
  for entry in $pids; do
    wait "${entry%%=*}" || failed="$failed ${entry#*=}"
  done
  for entry in $pids; do
    say "${entry#*=}"
    cat "${entry#*=}"
  done
  [ -z "$failed" ] || {
    say "failed:$failed"
    return 1
  }
)

# Builds the fuzz targets named, every target when none is named.
fuzz_build() {
  require cargo rustup
  cargo "+$nightly" fuzz --version >/dev/null 2>&1 ||
    cannot "cargo-fuzz is not installed for $nightly"
  cargo "+$nightly" fuzz build --fuzz-dir "$fuzz_dir" "$@"
}

# fuzz [target...]: every fuzz target of tests/fuzz but the canary, each for
# 60 s from its seed corpus; every target when none is named. The inputs a
# run adds go to a scratch directory, removed when every run passes and kept
# with the failing input otherwise.
step_fuzz() (
  fuzz_build || return 1
  targets=$*
  [ -n "$targets" ] ||
    targets=$(cargo "+$nightly" fuzz list --fuzz-dir "$fuzz_dir") || return 1
  scratch=$(mktemp -d) || cannot "no scratch directory"
  keep_scratch=0
  trap '[ "$keep_scratch" -eq 1 ] || rm -rf "$scratch"' 0
  trap 'rm -rf "$scratch"; exit 130' INT
  trap 'rm -rf "$scratch"; exit 143' TERM
  for target in $targets; do
    [ "$target" = canary ] && continue
    [ -d "$fuzz_dir/corpus/$target" ] || cannot "no seed corpus for $target"
    mkdir "$scratch/$target" || return 1
    cargo "+$nightly" fuzz run --fuzz-dir "$fuzz_dir" "$target" \
      "$scratch/$target" "$fuzz_dir/corpus/$target" -- \
      -max_total_time=60 -artifact_prefix="$scratch/$target-" || {
      keep_scratch=1
      say "fuzz target $target failed; its runs are in $scratch"
      return 1
    }
  done
)

# fuzz-canary: the canary target fails on a generated input with its own
# message naming a nonzero byte and saves that input; the saved input begins
# with that byte and fails the same way when run again. Any other failure, or
# none, fails the step.
step_fuzz_canary() (
  [ $# -eq 0 ] || cannot "fuzz-canary takes no argument"
  fuzz_build canary || return 1
  scratch=$(mktemp -d) || cannot "no scratch directory"
  keep_scratch=0
  trap '[ "$keep_scratch" -eq 1 ] || rm -rf "$scratch"' 0
  trap 'rm -rf "$scratch"; exit 130' INT
  trap 'rm -rf "$scratch"; exit 143' TERM
  mkdir "$scratch/corpus" || return 1
  cargo "+$nightly" fuzz run --fuzz-dir "$fuzz_dir" canary "$scratch/corpus" \
    -- -max_total_time=60 -artifact_prefix="$scratch/" >"$scratch/run.log" 2>&1
  status=$?
  cat "$scratch/run.log" >&2
  canary_failed "$scratch" "$status" || {
    keep_scratch=1
    say "the canary did not fail as it must; its run is in $scratch"
    return 1
  }
)

# Checks the canary run in the scratch directory $1, which exited with $2.
canary_failed() {
  [ "$2" -ne 0 ] || return 1
  byte=$(sed -n 's/.*fuzz canary: nonzero input byte 0x\([0-9a-f][0-9a-f]\)$/\1/p' \
    "$1/run.log")
  [ "$(printf '%s\n' "$byte" | grep -c .)" -eq 1 ] || return 1
  saved=$(sed -n 's/.*Test unit written to \(.*\)$/\1/p' "$1/run.log")
  [ "$(printf '%s\n' "$saved" | grep -c .)" -eq 1 ] || return 1
  case $saved in "$1"/crash-*) ;; *) return 1 ;; esac
  [ -f "$saved" ] || return 1
  [ "$(od -An -tx1 -N1 "$saved" | tr -d ' \n')" = "$byte" ] || return 1
  cargo "+$nightly" fuzz run --fuzz-dir "$fuzz_dir" canary "$saved" \
    >"$1/replay.log" 2>&1 && return 1
  cat "$1/replay.log" >&2
  grep -q "fuzz canary: nonzero input byte 0x$byte\$" "$1/replay.log"
}

# upstream [cargo test options]: the independent implementations in the oracle workspace.
step_upstream() {
  require cargo
  cargo "+$toolchain" test --locked --release --manifest-path tests/oracle/Cargo.toml -p upstream "$@"
}

# The C steps. Each builds what it needs from the Rust workspace: the `link_root` static
# library, the hosted shared library linked from it, and the fixtures of `c_fixtures`.

c_warnings='-Wall -Wextra -Wpedantic -Wconversion -Wcast-qual -Werror'
# The pinned Arm GNU toolchain, with newlib; Homebrew's has no C library.
arm_cc=$root/references/arm-gnu-toolchain/bin/arm-none-eabi-gcc
arm_cxx=$root/references/arm-gnu-toolchain/bin/arm-none-eabi-g++
arm_objdump=$root/references/arm-gnu-toolchain/bin/arm-none-eabi-objdump
arm_readelf=$root/references/arm-gnu-toolchain/bin/arm-none-eabi-readelf
cxx_warnings="$c_warnings -Wno-nullability-completeness"

# Homebrew's LLVM clang: it has the RISC-V targets and produces the expected clang diagnostics
# for `c-api-negative`.
llvm_clang() {
  require brew
  llvm=$(brew --prefix llvm) || cannot "Homebrew has no llvm"
  require "$llvm/bin/clang" "$llvm/bin/clang++"
  printf '%s/bin/clang%s\n' "$llvm" "${1:-}"
}

# The host's Rust triple, and the LLVM tools of the pinned toolchain.
host_triple() {
  rustc "+$toolchain" -vV | sed -n 's/^host: //p'
}

llvm_tool() {
  printf '%s/lib/rustlib/%s/bin/%s\n' "$(rustc "+$toolchain" --print sysroot)" "$(host_triple)" "$1"
}

# A scratch directory inside the checkout, which the Linux machine sees at the same path.
scratch_dir() {
  mkdir -p "$root/target" || return 1
  mktemp -d "$root/target/verify.XXXXXX"
}

# The functions the header declares, one per line.
header_exports() {
  grep -o 'bittensor_metal_[a-z0-9_]*(' include/bittensor_metal.h | tr -d '(' | sort -u
}

# The `bittensor_metal_` functions an archive or object defines, one per line.
defined_exports() {
  "$(llvm_tool llvm-nm)" -P -g --defined-only "$@" 2>/dev/null |
    awk '$2 == "T" { print $1 }' | sed 's/^_//' | grep '^bittensor_metal_' | sort -u
}

# Builds `link_root` for the triple $1 into the archive $2. Arguments before `--` go to
# `CARGO_TARGET_<TRIPLE>_RUSTFLAGS`; arguments after `--` go only to `cargo rustc` for `link_root`.
build_archive() {
  build_link_archive link_root "$@"
}

# Builds the link package $1 for $2 into the archive $3. Arguments before `--` go to
# `CARGO_TARGET_<TRIPLE>_RUSTFLAGS`; arguments after `--` go only to `cargo rustc` for `$1`.
build_link_archive() {
  link_package=$1
  triple=$2
  archive=$3
  shift 3
  rustup target add --toolchain "$toolchain" "$triple" >/dev/null 2>&1 ||
    cannot "rustup cannot add $triple"
  sysroot=$(rustc "+$toolchain" --print sysroot)
  commit=$(rustc "+$toolchain" -vV | sed -n 's/^commit-hash: //p')
  flags="--remap-path-prefix=$root=/bittensor-metal"
  flags="$flags --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo"
  flags="$flags --remap-path-prefix=$sysroot/lib/rustlib/src/rust=/rustc/$commit"
  while [ $# -gt 0 ] && [ "$1" != -- ]; do
    flags="$flags $1"
    shift
  done
  [ $# -gt 0 ] && shift
  case $triple in
    aarch64-unknown-linux-*) flags="$flags -C target-feature=+dit,+sb" ;;
  esac
  variable=CARGO_TARGET_$(printf '%s' "$triple" | tr 'a-z.-' 'A-Z__')_RUSTFLAGS
  if [ $# -gt 0 ]; then
    artifacts=$(env "$variable=$flags" cargo "+$toolchain" rustc --locked --release \
      -p "$link_package" --target "$triple" --crate-type staticlib \
      --message-format=json-render-diagnostics -- "$@") || return 1
  else
    artifacts=$(env "$variable=$flags" cargo "+$toolchain" rustc --locked --release \
      -p "$link_package" --target "$triple" --crate-type staticlib \
      --message-format=json-render-diagnostics) || return 1
  fi
  built=$(printf '%s\n' "$artifacts" | jq -r --arg package "$link_package" \
    'select(.reason == "compiler-artifact" and .target.name == $package) | .filenames[]') ||
    return 1
  [ -n "$built" ] && [ -f "$built" ] || {
    say "$link_package does not build for $triple"
    return 1
  }
  mkdir -p "$(dirname "$archive")" && cp "$built" "$archive"
}

# Leaves the memory routines of the ELF archive $1 to the program's C library.
localize_memory_routines() {
  localize=
  for name in memcpy memmove memset memcmp bcmp; do
    localize="$localize --localize-symbol=$name"
  done
  for name in cpy move set clr; do
    for width in '' 4 8; do
      localize="$localize --localize-symbol=__aeabi_mem$name$width"
    done
  done
  "$(llvm_tool llvm-objcopy)" $localize "$1"
}

# Publishes the pinned LLVM input at a content-addressed path shared by both hosts.
m33_frame_attributes() (
  require link
  temporary=$(mktemp /tmp/bittensor-metal-m33-attributes.XXXXXX) || return 1
  trap 'rm -f "$temporary"' 0
  printf '%s\n' \
    'bittensor_metal_shield_transaction_inner_account,frame-pointer=none' \
    'bittensor_metal_shield_transaction_next_key,frame-pointer=none' \
    'bittensor_metal_shield_transaction_next_key_expires_at,frame-pointer=none' \
    'bittensor_metal_shield_transaction_outer_account,frame-pointer=none' \
    'bittensor_metal_shield_transaction_outer_death_exclusive,frame-pointer=none' \
    'bittensor_metal_shield_transaction_outer_encoded_header,frame-pointer=none' \
    'bittensor_metal_shield_transaction_outer_number,frame-pointer=none' \
    'bittensor_metal_shield_transaction_outer_period,frame-pointer=none' \
    'bittensor_metal_subtensor_versioned_order_signing_form,frame-pointer=none' \
    'bittensor_metal_subtensor_weights_derive,frame-pointer=none' \
    'bittensor_metal_crypto_bip39_english_prefix_range,frame-pointer=none' \
    'bittensor_metal_metadata_proof_transaction_spec_name,frame-pointer=none' \
    'bittensor_metal_metadata_proof_transaction_token_symbol,frame-pointer=none' \
    'bittensor_metal_metadata_proof_value_encoded,frame-pointer=none' \
    'bittensor_metal_metadata_proof_value_root_per_id,frame-pointer=none' \
    'bittensor_metal_metadata_spec_version,frame-pointer=none' \
    'bittensor_metal_metadata_ss58_prefix,frame-pointer=none' \
    'bittensor_metal_metadata_transaction_version,frame-pointer=none' \
    'bittensor_metal_scale_array_encode,frame-pointer=none' \
    'bittensor_metal_scale_bool_decode,frame-pointer=none' \
    'bittensor_metal_scale_bool_sequence_decode,frame-pointer=none' \
    'bittensor_metal_scale_i128_sequence_decode,frame-pointer=none' \
    'bittensor_metal_scale_i8_sequence_encode,frame-pointer=none' \
    'bittensor_metal_scale_string_decode,frame-pointer=none' \
    'bittensor_metal_scale_u128_sequence_decode,frame-pointer=none' \
    'bittensor_metal_subtensor_mechanism_storage_index_decode,frame-pointer=none' \
    'bittensor_metal_subtensor_signing_transaction_account,frame-pointer=none' \
    'bittensor_metal_subtensor_versioned_order_init,frame-pointer=none' \
    'bittensor_metal_timelock_round_derive,frame-pointer=none' \
    'bittensor_metal_metadata_proof_value_type_path_cursor_type_init,frame-pointer=none' \
    'bittensor_metal_metadata_value_encode,frame-pointer=none' \
    'bittensor_metal_metadata_value_encoder_cursor_bit_sequence_push,frame-pointer=none' \
    'bittensor_metal_runtime_extrinsic_cursor_next,frame-pointer=none' \
    'bittensor_metal_shield_encrypted_transaction_outer_call_type_path_cursor_type_init,frame-pointer=none' \
    'bittensor_metal_shield_transaction_outer_extension,frame-pointer=none' \
    'bittensor_metal_shield_transaction_outer_extension_value_cursor_init,frame-pointer=none' \
    'bittensor_metal_shield_transaction_outer_implicit_value_cursor_init,frame-pointer=none' \
    'bittensor_metal_metadata_proof_transaction_type_path_cursor_type_init,frame-pointer=none' \
    'bittensor_metal_shield_transaction_type_path_cursor_next,frame-pointer=none' \
    'bittensor_metal_shield_transaction_value_cursor_next,frame-pointer=none' \
    'bittensor_metal_shield_transaction_value_cursor_next_many,frame-pointer=none' \
    'bittensor_metal_subtensor_versioned_order_value_cursor_next,frame-pointer=none' \
    'bittensor_metal_subtensor_versioned_order_value_cursor_next_many,frame-pointer=none' \
    'bittensor_metal_metadata_proof_value_init,frame-pointer=none' \
    'bittensor_metal_metadata_type_path_cursor_next,frame-pointer=none' \
    'bittensor_metal_metadata_value_cursor_next,frame-pointer=none' \
    'bittensor_metal_metadata_value_cursor_next_many,frame-pointer=none' \
    'bittensor_metal_metadata_value_cursor_type_init,frame-pointer=none' \
    'bittensor_metal_metadata_value_encoder_cursor_type_init,frame-pointer=none' \
    'bittensor_metal_metadata_proof_transaction_workspace_align,frame-pointer=none' \
    'bittensor_metal_metadata_proof_value_workspace_align,frame-pointer=none' \
    'bittensor_metal_metadata_workspace_align,frame-pointer=none' \
    'bittensor_metal_scale_bool_encode,frame-pointer=none' \
    'bittensor_metal_scale_i16_decode,frame-pointer=none' \
    'bittensor_metal_scale_i16_encode,frame-pointer=none' \
    'bittensor_metal_scale_i32_decode,frame-pointer=none' \
    'bittensor_metal_scale_i32_encode,frame-pointer=none' \
    'bittensor_metal_scale_i64_decode,frame-pointer=none' \
    'bittensor_metal_scale_i64_encode,frame-pointer=none' \
    'bittensor_metal_scale_i8_decode,frame-pointer=none' \
    'bittensor_metal_scale_i8_encode,frame-pointer=none' \
    'bittensor_metal_scale_u16_decode,frame-pointer=none' \
    'bittensor_metal_scale_u16_encode,frame-pointer=none' \
    'bittensor_metal_scale_u32_decode,frame-pointer=none' \
    'bittensor_metal_scale_u32_encode,frame-pointer=none' \
    'bittensor_metal_scale_u64_decode,frame-pointer=none' \
    'bittensor_metal_scale_u64_encode,frame-pointer=none' \
    'bittensor_metal_scale_u8_decode,frame-pointer=none' \
    'bittensor_metal_scale_u8_encode,frame-pointer=none' \
    'bittensor_metal_shield_ciphertext_size,frame-pointer=none' \
    'bittensor_metal_shield_scratch_align,frame-pointer=none' \
    'bittensor_metal_shield_scratch_len,frame-pointer=none' \
    'bittensor_metal_shield_transaction_workspace_align,frame-pointer=none' \
    'bittensor_metal_subtensor_mechanism_storage_index_encode,frame-pointer=none' \
    'bittensor_metal_subtensor_signing_transaction_workspace_align,frame-pointer=none' \
    'bittensor_metal_subtensor_weights_derive_scratch_len,frame-pointer=none' \
    'bittensor_metal_timelock_ciphertext_size,frame-pointer=none' \
    'bittensor_metal_timelock_decrypt_scratch_align,frame-pointer=none' \
    'bittensor_metal_timelock_decrypt_scratch_len,frame-pointer=none' \
    'bittensor_metal_timelock_pulse_scratch_align,frame-pointer=none' \
    'bittensor_metal_timelock_pulse_scratch_len,frame-pointer=none' \
    'bittensor_metal_timelock_scratch_align,frame-pointer=none' \
    'bittensor_metal_timelock_scratch_len,frame-pointer=none' \
    'bittensor_metal_scale_u128_from_u64,frame-pointer=none' \
    'bittensor_metal_scale_u256_from_u64,frame-pointer=none' \
    'bittensor_metal_scale_u64_from_u128,frame-pointer=none' \
    'bittensor_metal_scale_u64_from_u256,frame-pointer=none' \
    'bittensor_metal_status_name,frame-pointer=none' \
    'bittensor_metal_version,frame-pointer=none' \
    'bittensor_metal_crypto_bip39_english_word,frame-pointer=none' \
    'bittensor_metal_scale_compact_u64_encode,frame-pointer=none' \
    'bittensor_metal_scale_i8_sequence_decode,frame-pointer=none' \
    'bittensor_metal_scale_i16_sequence_decode,frame-pointer=none' \
    'bittensor_metal_scale_i32_sequence_decode,frame-pointer=none' \
    'bittensor_metal_scale_i64_sequence_decode,frame-pointer=none' \
    'bittensor_metal_scale_u16_sequence_decode,frame-pointer=none' \
    'bittensor_metal_scale_u64_sequence_decode,frame-pointer=none' >"$temporary" || return 1
  if command -v sha256sum >/dev/null 2>&1; then
    digest=$(sha256sum "$temporary") || return 1
  else
    require shasum
    digest=$(shasum -a 256 "$temporary") || return 1
  fi
  attributes="/tmp/bittensor-metal-frame-pointers-${digest%% *}.csv"
  chmod 0444 "$temporary" || return 1
  if [ ! -e "$attributes" ]; then
    link "$temporary" "$attributes" 2>/dev/null || [ -e "$attributes" ] || return 1
  fi
  [ -O "$attributes" ] && [ -f "$attributes" ] && [ ! -L "$attributes" ] &&
    [ ! -w "$attributes" ] && cmp -s "$temporary" "$attributes" ||
    cannot "invalid LLVM frame attribute input at $attributes"
  printf '%s\n' "$attributes"
)

# Builds the Cortex-M33 archive of the float ABI $1, soft or hard, into $2, as it is installed.
build_cortex_m33() (
  case $1 in
    soft) cortex_target=thumbv8m.main-none-eabi ;;
    hard) cortex_target=thumbv8m.main-none-eabihf ;;
  esac
  attributes=$(m33_frame_attributes) || return 1
  unset CARGO_ENCODED_RUSTFLAGS RUSTFLAGS
  build_archive "$cortex_target" "$2" -C target-cpu=cortex-m33 \
    -- "--codegen=llvm-args=--forceattrs-csv-path=$attributes" &&
    localize_memory_routines "$2"
)

# Links the shared library $2 from the hosted archive $1, exporting the archive's C functions.
link_shared() {
  list=$(dirname "$2")/exports.list
  case $(uname -s) in
    Darwin)
      defined_exports "$1" | sed 's/^/_/' >"$list"
      cc -dynamiclib -Wl,-force_load,"$1" -Wl,-exported_symbols_list,"$list" -Wl,-dead_strip \
        -Wl,-install_name,@rpath/libbittensor_metal.0.dylib \
        -Wl,-current_version,"$version" -Wl,-compatibility_version,"$version" -o "$2"
      ;;
    *)
      {
        printf 'BITTENSOR_METAL_0 {\n  global:\n'
        defined_exports "$1" | sed 's/^\(.*\)$/    \1;/'
        printf '  local:\n    *;\n};\n'
      } >"$list"
      cc -shared -Wl,--whole-archive "$1" -Wl,--no-whole-archive -Wl,--version-script="$list" \
        -Wl,--no-undefined -Wl,--gc-sections -Wl,-soname,libbittensor_metal.so.0 -o "$2"
      ;;
  esac
  status=$?
  rm -f "$list"
  return "$status"
}

# Writes the CMake and pkg-config files of the library directory $2 under the prefix $1, for the
# target $3; $4 is TRUE for a directory that holds the static library alone.
package_files() {
  major=${version%%.*}
  minor=${version#*.}
  minor=${minor%%.*}
  cflags=
  [ "$4" = TRUE ] && cflags=-DBITTENSOR_METAL_STATIC
  mkdir -p "$1/$2/cmake/BittensorMetal" "$1/$2/pkgconfig" || return 1
  for template in cmake/BittensorMetalConfig.cmake cmake/BittensorMetalConfigVersion.cmake \
    pkgconfig/bittensor-metal.pc; do
    case $template in
      cmake/*) installed=$1/$2/cmake/BittensorMetal/${template#cmake/} ;;
      *) installed=$1/$2/$template ;;
    esac
    sed -e "s|@BITTENSOR_METAL_VERSION@|$version|g" \
      -e "s|@BITTENSOR_METAL_VERSION_MAJOR@|$major|g" \
      -e "s|@BITTENSOR_METAL_VERSION_MINOR@|$minor|g" \
      -e "s|@BITTENSOR_METAL_TARGET@|$3|g" \
      -e "s|@BITTENSOR_METAL_LIBDIR@|$2|g" \
      -e "s|@BITTENSOR_METAL_LINK_NAME@|bittensor_metal|g" \
      -e "s|@BITTENSOR_METAL_CFLAGS@|$cflags|g" \
      -e "s|@BITTENSOR_METAL_STATIC_ONLY@|$4|g" \
      "tools/package/$template.in" >"$installed" || return 1
  done
}

# Installs the header, the license, the hosted static and shared libraries and both Cortex-M33
# static libraries under the prefix $1, each library directory with its CMake and pkg-config
# files. The export set of the archive must equal that of the shared library and the set the
# header declares.
install_tree() {
  require cargo rustup jq cc
  prefix=$1
  host=$(host_triple)
  mkdir -p "$prefix/include" "$prefix/lib" "$prefix/share/licenses/bittensor-metal" || return 1
  cp include/bittensor_metal.h "$prefix/include/" || return 1
  cp LICENSE "$prefix/share/licenses/bittensor-metal/" || return 1
  build_archive "$host" "$prefix/lib/libbittensor_metal.a" || return 1
  case $(uname -s) in
    Darwin)
      shared=libbittensor_metal.$version.dylib
      link_shared "$prefix/lib/libbittensor_metal.a" "$prefix/lib/$shared" || return 1
      cp "$prefix/lib/$shared" "$prefix/lib/libbittensor_metal.${version%%.*}.dylib" &&
        cp "$prefix/lib/$shared" "$prefix/lib/libbittensor_metal.dylib" || return 1
      ;;
    *)
      localize_memory_routines "$prefix/lib/libbittensor_metal.a" || return 1
      shared=libbittensor_metal.so.$version
      link_shared "$prefix/lib/libbittensor_metal.a" "$prefix/lib/$shared" || return 1
      ln -s "$shared" "$prefix/lib/libbittensor_metal.so.${version%%.*}" &&
        ln -s "libbittensor_metal.so.${version%%.*}" "$prefix/lib/libbittensor_metal.so" ||
        return 1
      ;;
  esac
  package_files "$prefix" lib "$host" FALSE || return 1
  for abi in soft hard; do
    directory=lib-cortex-m33-$abi-float
    build_cortex_m33 "$abi" "$prefix/$directory/libbittensor_metal.a" || return 1
    triple=thumbv8m.main-none-eabi
    [ "$abi" = hard ] && triple=thumbv8m.main-none-eabihf
    package_files "$prefix" "$directory" "$triple" TRUE || return 1
  done
  export_sets_agree "$prefix/lib/libbittensor_metal.a" "$prefix/lib/$shared"
}

# The export set of the archive $1 equals that of the shared library $2 and the set the header
# declares.
export_sets_agree() (
  sets=$(mktemp -d) || return 1
  trap 'rm -rf "$sets"' 0
  trap 'rm -rf "$sets"; exit 130' INT
  trap 'rm -rf "$sets"; exit 143' TERM
  defined_exports "$1" >"$sets/archive"
  case $(uname -s) in
    Darwin) "$(llvm_tool llvm-nm)" -P -g --defined-only "$2" ;;
    *) "$(llvm_tool llvm-nm)" -P -D --defined-only "$2" ;;
  esac | awk '$2 == "T" { print $1 }' | sed -e 's/^_//' -e 's/@.*//' | sort -u >"$sets/shared"
  header_exports >"$sets/header"
  status=0
  cmp -s "$sets/archive" "$sets/shared" || {
    say "the shared library does not export the archive's functions"
    status=1
  }
  cmp -s "$sets/archive" "$sets/header" || {
    say "the archive's exports differ from the header's declarations"
    status=1
  }
  say "exports: $(wc -l <"$sets/archive" | tr -d ' ') defined," \
    "$(wc -l <"$sets/header" | tr -d ' ') declared"
  return "$status"
)

# Writes the fixtures into the directory $1.
write_fixtures() {
  cargo "+$toolchain" run --locked --release -q -p c_fixtures -- "$1"
}

# Compiles the C or C++ source $2 into the object $3 with the compiler $1 and the flags that
# follow.
compile() {
  compiler=$1
  source=$2
  object=$3
  shift 3
  "$compiler" "$@" -c "$source" -o "$object"
}

# header-binding: bind the header against the host archive and compare the
# declared export set with every target archive.
step_header_binding() (
  [ $# -eq 0 ] || cannot "header-binding takes no argument"
  require cargo rustup jq
  work=$(mktemp -d) || return 1
  trap 'rm -rf "$work"' 0
  build_archive "$(host_triple)" "$work/host.a" || return 1
  BITTENSOR_METAL_NM="$(llvm_tool llvm-nm)" BITTENSOR_METAL_ARCHIVE="$work/host.a" \
    cargo "+$toolchain" test --locked --release --manifest-path tests/oracle/Cargo.toml \
    -p header_binding -- --nocapture || return 1
  build_matrix "$work" || return 1
  build_archive x86_64-unknown-linux-gnu "$work/linux-x86_64.a" || return 1
  build_archive x86_64-pc-windows-msvc "$work/windows-x86_64.lib" || return 1
  header_exports >"$work/declared" || return 1
  for built_archive in "$work"/*.a "$work"/*.lib; do
    defined_exports "$built_archive" >"$work/defined" || return 1
    diff -u "$work/declared" "$work/defined" || {
      say "the exports of $(basename "$built_archive") differ from the header"
      return 1
    }
    say "$(basename "$built_archive"): $(wc -l <"$work/defined" | tr -d ' ') exports"
  done
)

# header-portability: the header compiles as C11 and C++17 for the host, for Windows (syntax
# only) and for both Cortex-M33 ABIs with GNU Arm. C11 under the MSVC target needs `sal.h` of
# the Windows SDK, so Windows C11 is checked with the MinGW target.
step_header_portability() (
  [ $# -eq 0 ] || cannot "header-portability takes no argument"
  require cc c++ clang "$arm_cc" "$arm_cxx"
  work=$(mktemp -d) || return 1
  trap 'rm -rf "$work"' 0
  trap 'rm -rf "$work"; exit 130' INT
  trap 'rm -rf "$work"; exit 143' TERM
  source=tests/conformance/headers.c
  compile cc "$source" "$work/host-c.o" -std=c11 $c_warnings -Iinclude || return 1
  compile c++ "$source" "$work/host-cpp.o" -std=c++17 $cxx_warnings -Iinclude -x c++ || return 1
  for windows in x86_64-w64-windows-gnu x86_64-pc-windows-msvc; do
    clang --target="$windows" -fsyntax-only -std=c++17 $cxx_warnings -Iinclude -x c++ \
      "$source" || return 1
  done
  clang --target=x86_64-w64-windows-gnu -fsyntax-only -std=c11 $c_warnings -Iinclude \
    "$source" || return 1
  for abi in soft hard; do
    arm="-mcpu=cortex-m33 -mthumb -mfloat-abi=$abi -mfpu=fpv5-sp-d16"
    compile "$arm_cc" "$source" "$work/thumb-$abi-c.o" $arm -std=c11 $c_warnings -Iinclude ||
      return 1
    compile "$arm_cxx" "$source" "$work/thumb-$abi-cpp.o" $arm -std=c++17 \
      $c_warnings -Iinclude -x c++ || return 1
  done
)

# conformance: the C KATs of `c_api_kat.cmake`, linked against the hosted static library and
# run.
step_conformance() {
  [ $# -eq 0 ] || cannot "conformance takes no argument"
  require cargo rustup jq cc
  run_conformance cc "$(host_triple)"
}

# conformance-be: the same C KATs on s390x under QEMU user mode.
step_conformance_be() {
  [ $# -eq 0 ] || cannot "conformance-be takes no argument"
  if [ "$(uname -s)" = Darwin ]; then
    require orb
    orb run -m ubuntu env 'CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUSTFLAGS=-Ctarget-feature=+dit,+sb' \
      sh tools/verify.sh conformance-be
  else
    require cargo rustup jq s390x-linux-gnu-gcc qemu-s390x
    run_conformance s390x-linux-gnu-gcc s390x-unknown-linux-gnu qemu-s390x -L /usr/s390x-linux-gnu
  fi
}

run_conformance() (
  c_compiler=$1
  target=$2
  shift 2
  work=$(mktemp -d) || return 1
  trap 'rm -rf "$work"' 0
  write_fixtures "$work/fixtures" || return 1
  build_archive "$target" "$work/libbittensor_metal.a" || return 1
  objects=
  for source in $(sed -n 's|.*{CMAKE_CURRENT_LIST_DIR}/\.\./\(.*\.c\)$|tests/conformance/\1|p' \
    tests/conformance/cmake/c_api_kat.cmake) "$work/fixtures/c_fixtures.c"; do
    object=$work/$(basename "$source").o
    compile "$c_compiler" "$source" "$object" -std=c11 $c_warnings -DBITTENSOR_METAL_STATIC -Iinclude \
      -I"$work/fixtures" || return 1
    objects="$objects $object"
  done
  "$c_compiler" $objects "$work/libbittensor_metal.a" -o "$work/c_api_kat" || return 1
  "$@" "$work/c_api_kat"
)

# c-api-negative: each fixture of `tests/c_api_negative/` fails to compile with its expected
# message; the buffer fixtures as C11 and as C++17. The fixtures over the generated header
# compile against its golden copy.
step_c_api_negative() (
  [ $# -eq 0 ] || cannot "c-api-negative takes no argument"
  clang=$(llvm_clang) || return 2
  clangxx=$(llvm_clang ++) || return 2
  work=$(mktemp -d) || return 1
  trap 'rm -rf "$work"' 0
  trap 'rm -rf "$work"; exit 130' INT
  trap 'rm -rf "$work"; exit 143' TERM
  generated=-Itests/runtime/golden/subtensor
  while IFS='	' read -r source extra message; do
    [ -n "$source" ] || continue
    [ "$extra" = generated ] && include=$generated || include=
    negative "$clang" "$work" "tests/c_api_negative/$source" "$message" -std=c11 $c_warnings \
      -Iinclude $include || return 1
  done <<'EOF'
account_id_digest.c		const uint8_t *' (aka 'const unsigned char *') to parameter of type 'const BittensorMetalAccountId32 *
signature_scheme.c		const BittensorMetalEd25519Signature *' (aka 'const struct BittensorMetalEd25519Signature *') to parameter of type 'const BittensorMetalSr25519Signature *
runtime_newtype.c	generated	BittensorMetalNodeSubtensorSubtensorRuntimeCommonCurrencyAlphaBalance *' (aka 'struct BittensorMetalNodeSubtensorSubtensorRuntimeCommonCurrencyAlphaBalance *') to parameter of type 'BittensorMetalNodeSubtensorSubtensorRuntimeCommonCurrencyTaoBalance *
runtime_netuid_mechid.c	generated	passing 'BittensorMetalNodeSubtensorSubtensorRuntimeCommonNetUid' (aka 'struct BittensorMetalNodeSubtensorSubtensorRuntimeCommonNetUid') to parameter of incompatible type 'BittensorMetalNodeSubtensorSubtensorRuntimeCommonMechId'
netuid_index.c		const BittensorMetalNetUid *' (aka 'const struct BittensorMetalNetUid *') to parameter of type 'const BittensorMetalNetUidStorageIndex *
h160_u256.c		const BittensorMetalU256 *' (aka 'const struct BittensorMetalU256 *') to parameter of type 'const BittensorMetalH160 *
access_list_slices.c		passing 'BittensorMetalH256Slice' (aka 'struct BittensorMetalH256Slice') to parameter of incompatible type 'BittensorMetalH160Slice'
uid_weight.c		passing 'BittensorMetalWeightSlice' (aka 'struct BittensorMetalWeightSlice') to parameter of incompatible type 'BittensorMetalUidSlice'
btauth_signature.c		const BittensorMetalEd25519Signature *' (aka 'const struct BittensorMetalEd25519Signature *') to parameter of type 'const BittensorMetalSr25519Signature *
runtime_dynamic.c	generated	assigning to 'BittensorMetalNodeSubtensorSubtensorModuleSetWeightsWeightsInput' (aka 'struct BittensorMetalNodeSubtensorSubtensorModuleSetWeightsWeightsInput') from incompatible type 'BittensorMetalNodeSubtensorSubtensorModuleSetWeightsDestsInput'
runtime_view.c	generated	assigning to 'BittensorMetalNodeSubtensorSubtensorModuleActiveCursor' (aka 'struct BittensorMetalNodeSubtensorSubtensorModuleActiveCursor') from incompatible type 'BittensorMetalNodeSubtensorSystemExtrinsicDataCursor'
metadata_encoder_fixed_arity.c		too many arguments to function call, expected 2, have 3
runtime_call_preimages.c		initializing 'BittensorMetalSubtensorCallPreimageInputSlice' (aka 'struct BittensorMetalSubtensorCallPreimageInputSlice') with an expression of incompatible type 'BittensorMetalSliceSlice'
EOF
  while IFS='	' read -r source c_message cpp_message cpp_note; do
    [ -n "$source" ] || continue
    negative "$clang" "$work" "tests/c_api_negative/$source" "$c_message" -x c -std=c11 \
      $c_warnings -Iinclude || return 1
    negative "$clangxx" "$work" "tests/c_api_negative/$source" "$cpp_message" -x c++ -std=c++17 \
      $cxx_warnings -Iinclude || return 1
    grep -qF -- "$cpp_note" "$work/negative.log" || {
      cat "$work/negative.log" >&2
      say "$source as C++ does not note: $cpp_note"
      return 1
    }
  done <<'EOF'
buffer_pointer.c	array size is negative	no matching function for call to 'buffer'	could not match 'uint8_t[N]' (aka 'unsigned char[N]') against 'uint8_t *'
buffer_non_byte.c	array size is negative	no matching function for call to 'buffer'	could not match 'uint8_t' (aka 'unsigned char') against 'uint16_t'
slice_non_byte.c	incompatible pointer types initializing 'const uint8_t *'	call to deleted function 'slice'	candidate function [with T = unsigned short] has been explicitly deleted
scratch_output.c	passing 'BittensorMetalMutSlice' (aka 'struct BittensorMetalMutSlice') to parameter of incompatible type 'BittensorMetalScratch'	no matching function for call to 'bittensor_metal_shield_encrypt'	no known conversion from 'BittensorMetalMutSlice' (aka 'struct BittensorMetalMutSlice') to 'BittensorMetalScratch' (aka 'struct BittensorMetalScratch') for 4th argument
EOF
)

# Compiles the source $3 with the compiler $1 and the flags that follow, in the directory $2;
# the compile must exit 1 with the message $4 on standard error.
negative() {
  compiler=$1
  work=$2
  file=$3
  message=$4
  shift 4
  "$compiler" "$@" -c "$file" -o "$work/negative.o" 2>"$work/negative.log"
  status=$?
  [ "$status" -eq 1 ] && grep -qF -- "$message" "$work/negative.log" && return 0
  cat "$work/negative.log" >&2
  say "$file: exit $status, expected 1 with: $message"
  return 1
}

# docs-examples: each example of `docs/examples/` with its driver, as C11 and as C++17, linked
# against its hosted static library and run. The Subtensor examples use the golden generated
# header and the generated runtime archive.
step_docs_examples() (
  [ $# -eq 0 ] || cannot "docs-examples takes no argument"
  require cargo rustup jq cc c++
  work=$(mktemp -d) || return 1
  trap 'rm -rf "$work"' 0
  write_fixtures "$work/fixtures" || return 1
  build_archive "$(host_triple)" "$work/libbittensor_metal.a" || return 1
  build_link_archive runtime_interface_link_root "$(host_triple)" \
    "$work/libbittensor_metal_node_subtensor.a" || return 1
  compile cc "$work/fixtures/c_fixtures.c" "$work/c_fixtures.o" -std=c11 $c_warnings \
    -Iinclude -I"$work/fixtures" || return 1
  for example in subtensor_add_stake subtensor_set_weights metadata_call_encode \
    metadata_value_cursor_next; do
    example_archive=$work/libbittensor_metal.a
    case $example in
      subtensor_*) example_archive=$work/libbittensor_metal_node_subtensor.a ;;
    esac
    sources=docs/examples/$example.c
    [ "$example" = subtensor_add_stake ] ||
      sources="$sources tests/conformance/${example}_main.c"
    for language in c cpp; do
      if [ "$language" = c ]; then
        compiler=cc
        flags="-x c -std=c11 $c_warnings"
      else
        compiler=c++
        flags="-x c++ -std=c++17 $cxx_warnings"
      fi
      objects=
      for source in $sources; do
        object=$work/$language-$(basename "$source").o
        compile "$compiler" "$source" "$object" $flags -DBITTENSOR_METAL_STATIC -Iinclude \
          -Itests/runtime/golden/subtensor -I"$work/fixtures" || return 1
        objects="$objects $object"
      done
      [ "$example" = metadata_value_cursor_next ] && objects="$objects $work/c_fixtures.o"
      linker=cc
      [ "$language" = cpp ] && linker="c++ -nostdlib++"
      program=$work/$example-$language
      $linker $objects "$example_archive" -o "$program" || return 1
      if [ "$example" = metadata_call_encode ]; then
        "$program" metadata/subtensor.scale || return 1
      else
        "$program" || return 1
      fi
    done
  done
)

# runtime-kat: runs the 78 Rust generated-runtime tests and the C/C++ generated tests against
# `runtime_interface_link_root`.
step_runtime_kat() (
  [ $# -eq 0 ] || cannot "runtime-kat takes no argument"
  require cargo rustup jq cc c++ clang clang++
  work=$(mktemp -d) || return 1
  trap 'rm -rf "$work"' 0
  cargo "+$toolchain" test --locked --release -p runtime_kat || return 1
  build_link_archive runtime_interface_link_root "$(host_triple)" \
    "$work/libbittensor_metal_node_subtensor.a" || return 1
  clang++ -std=c++17 -fsyntax-only $cxx_warnings -x c++ -Iinclude \
    -Itests/runtime/golden/subtensor \
    tests/runtime/golden/subtensor/bittensor_metal_node_subtensor.h || return 1
  clang -std=c11 -fsyntax-only $c_warnings -Iinclude \
    -Itests/runtime/golden/subtensor tests/conformance/generated_call_shapes.c || return 1
  clang++ -std=c++17 -fsyntax-only $cxx_warnings -x c++ -Iinclude \
    -Itests/runtime/golden/subtensor tests/conformance/generated_call_shapes.c || return 1
  c++ -std=c++17 -nostdlib++ $cxx_warnings -DBITTENSOR_METAL_STATIC -Iinclude \
    -Itests/runtime/golden/subtensor tests/runtime/generated_cpp_link.cpp \
    "$work/libbittensor_metal_node_subtensor.a" -o "$work/generated_cpp_link" || return 1
  "$work/generated_cpp_link" || return 1
  cat >"$work/generated_sign_driver.c" <<'EOF'
#include <stdint.h>
#include <stddef.h>
#include <string.h>
#include "bittensor_metal.h"
#include "bittensor_metal_node_subtensor.h"

extern int generated_sr25519_sign(
    const BittensorMetalSr25519Keypair *keypair,
    const BittensorMetalSr25519SigningEntropy *entropy,
    BittensorMetalSlice expected);
extern int generated_compact_unit_index_caller(void);
extern int generated_compact_header_caller(void);
extern int generated_crowdloan_create_caller(void);

int main(void) {
  BittensorMetalSr25519MiniSecret mini;
  memset(&mini, 0, sizeof mini);
  mini.bytes[0] = 1u;
  BittensorMetalSr25519Keypair kp;
  if (bittensor_metal_crypto_sr25519_keypair_from_mini_secret(&mini, &kp) !=
      BITTENSOR_METAL_STATUS_OK) return 1;
  BittensorMetalSr25519SigningEntropy entropy;
  memset(&entropy, 0x22, sizeof entropy);
  BittensorMetalNodeSubtensorTransactionExtensions extensions = {0};
  BittensorMetalNodeSubtensorNodeSubtensorRuntimeRuntimeCall call = {0};
  extensions.check_mortality.value.value.kind =
      BITTENSOR_METAL_NODE_SUBTENSOR_SP_RUNTIME_GENERIC_ERA_ERA_MORTAL38;
  extensions.check_nonce.value.value = 30765u;
  extensions.check_metadata_hash.value.mode.kind =
      BITTENSOR_METAL_NODE_SUBTENSOR_FRAME_METADATA_HASH_EXTENSION_MODE_DISABLED;
  extensions.check_metadata_hash.implicit.kind =
      BITTENSOR_METAL_NODE_SUBTENSOR_EXTRINSIC_CHECK_METADATA_HASH_IMPLICIT_INPUT_NONE;
  call.kind = BITTENSOR_METAL_NODE_SUBTENSOR_NODE_SUBTENSOR_RUNTIME_RUNTIME_CALL_SUBTENSOR_MODULE;
  call.value.subtensor_module.value.kind =
      BITTENSOR_METAL_NODE_SUBTENSOR_PALLET_SUBTENSOR_PALLET_CALL_ADD_STAKE;
  for (size_t i = 0; i < 32u; ++i)
    call.value.subtensor_module.value.value.add_stake.hotkey.value[i] = (uint8_t)i;
  call.value.subtensor_module.value.value.add_stake.netuid.value = 1u;
  call.value.subtensor_module.value.value.add_stake.amount_staked.value = UINT64_C(1000000000);
  uint8_t expected[192];
  size_t expected_len = 0u;
  if (bittensor_metal_node_subtensor_extrinsic_sr25519_sign(
          &extensions, &call, &kp, &entropy, BITTENSOR_METAL_BUF(expected), &expected_len) !=
      BITTENSOR_METAL_STATUS_OK) return 2;
  if (generated_sr25519_sign(&kp, &entropy, (BittensorMetalSlice){expected, expected_len}) != 0)
    return 3;
  if (generated_compact_unit_index_caller() != 0) return 4;
  if (generated_compact_header_caller() != 0) return 5;
  if (generated_crowdloan_create_caller() != 0) return 6;
  return 0;
}
EOF
  cc -std=c11 $c_warnings -ffunction-sections -DBITTENSOR_METAL_STATIC -Iinclude \
    -Itests/runtime/golden/subtensor -c tests/runtime/generated_sign.c -o "$work/generated_sign.o" ||
    return 1
  cc -std=c11 $c_warnings -ffunction-sections -DBITTENSOR_METAL_STATIC -Iinclude \
    -Itests/runtime/golden/subtensor -c "$work/generated_sign_driver.c" -o "$work/driver.o" ||
    return 1
  case $(uname -s) in
    Darwin) strip_flag=-Wl,-dead_strip ;;
    *) strip_flag=-Wl,--gc-sections ;;
  esac
  cc $strip_flag "$work/driver.o" "$work/generated_sign.o" \
    "$work/libbittensor_metal_node_subtensor.a" -o "$work/generated_sign" || return 1
  "$work/generated_sign"
)

# runtime-artifacts: builds the generated static libraries for every triple and the hosted shared
# library, verifying every export set equals the base plus generated header declarations.
step_runtime_artifacts() (
  [ $# -eq 0 ] || cannot "runtime-artifacts takes no argument"
  require cargo rustup jq cc diff
  work=$(mktemp -d) || return 1
  trap 'rm -rf "$work"' 0
  {
    header_exports
    grep -o 'bittensor_metal_node_subtensor_[a-z0-9_]*(' \
      tests/runtime/golden/subtensor/bittensor_metal_node_subtensor.h | tr -d '('
  } | sort -u >"$work/declared" || return 1
  host=$(host_triple)
  build_link_archive runtime_interface_link_root "$host" "$work/host.a" || return 1
  case $(uname -s) in
    Darwin)
      shared=$work/libbittensor_metal_node_subtensor.$version.dylib
      link_shared "$work/host.a" "$shared" || return 1
      "$(llvm_tool llvm-nm)" -P -g --defined-only "$shared" |
        awk '$2 == "T" { print $1 }' | sed 's/^_//' | grep '^bittensor_metal_' | sort -u \
        >"$work/shared" || return 1
      ;;
    *)
      localize_memory_routines "$work/host.a" || return 1
      shared=$work/libbittensor_metal_node_subtensor.so.$version
      link_shared "$work/host.a" "$shared" || return 1
      "$(llvm_tool llvm-nm)" -P -D --defined-only "$shared" |
        awk '$2 == "T" { print $1 }' | sed 's/@.*//' | grep '^bittensor_metal_' | sort -u \
        >"$work/shared" || return 1
      ;;
  esac
  diff -u "$work/declared" "$work/shared" || {
    say "the generated shared library exports differ from the headers"
    return 1
  }
  if [ "$(uname -s)" = Darwin ]; then
    build_link_archive runtime_interface_link_root thumbv8m.main-none-eabi "$work/m33-soft.a" \
      -C target-cpu=cortex-m33 && localize_memory_routines "$work/m33-soft.a" || return 1
    build_link_archive runtime_interface_link_root thumbv8m.main-none-eabihf "$work/m33-hard.a" \
      -C target-cpu=cortex-m33 && localize_memory_routines "$work/m33-hard.a" || return 1
    build_link_archive runtime_interface_link_root riscv32imac-unknown-none-elf "$work/rv32.a" ||
      return 1
    build_link_archive runtime_interface_link_root riscv64gc-unknown-none-elf "$work/rv64.a" ||
      return 1
    build_link_archive runtime_interface_link_root x86_64-unknown-linux-musl "$work/x86_64.a" ||
      return 1
    build_link_archive runtime_interface_link_root x86_64-unknown-linux-musl "$work/x86_64-v3.a" \
      -C target-cpu=x86-64-v3 || return 1
    build_link_archive runtime_interface_link_root s390x-unknown-linux-gnu "$work/s390x.a" ||
      return 1
    build_link_archive runtime_interface_link_root x86_64-unknown-linux-gnu "$work/linux-x86_64.a" ||
      return 1
    build_link_archive runtime_interface_link_root x86_64-pc-windows-msvc "$work/windows-x86_64.lib" ||
      return 1
  fi
  for built_archive in "$work"/*.a "$work"/*.lib; do
    [ -f "$built_archive" ] || continue
    defined_exports "$built_archive" >"$work/defined" || return 1
    diff -u "$work/declared" "$work/defined" || {
      say "generated exports of $(basename "$built_archive") differ from the headers"
      return 1
    }
    say "$(basename "$built_archive"): $(wc -l <"$work/defined" | tr -d ' ') exports"
  done
  if [ "$(uname -s)" = Darwin ]; then
    require orb
    say "runtime-artifacts in the x86-64 Linux machine"
    orb run -m ubuntu-x86 sh tools/verify.sh runtime-artifacts || return 1
  fi
)

# package-version: verifies workspace version, toolchain pin and metadata pin test.
step_package_version() {
  [ $# -eq 0 ] || cannot "package-version takes no argument"
  require cargo grep
  [ -n "$version" ] || cannot "no workspace version in Cargo.toml"
  grep -q "^channel = \"$toolchain\"$" rust-toolchain.toml || {
    say "rust-toolchain.toml does not pin $toolchain"
    return 1
  }
  cargo "+$toolchain" test --locked --release -p metadata --test suite pin::
}

# constant-time [samples_per_process]: runs five host constant-time processes and Welch analyzer.
step_constant_time() (
  [ $# -le 1 ] || cannot "constant-time takes at most one sample count"
  require cargo rustup
  samples=${1:-200000}
  work=$(mktemp -d) || return 1
  trap 'rm -rf "$work"' 0
  cargo "+$toolchain" build --locked --release -q -p constant_time_host -p constant_time_analyze ||
    return 1
  for process in 1 2 3 4 5; do
    seed=$((0x105000 + process))
    cargo "+$toolchain" run --locked --release -q -p constant_time_host -- \
      "$work/process-$process" "$samples" "$seed" >/dev/null || return 1
  done
  cargo "+$toolchain" run --locked --release -q -p constant_time_analyze -- \
    "$work/process-1" "$work/process-2" "$work/process-3" "$work/process-4" "$work/process-5"
)

# budget [--record]: measures Cortex-M33 instruction counts and per-call peak stack for
# `kat_full` and `retained` across soft and hard float ABIs under QEMU, and compares them against
# `tests/freestanding/qemu/budget-baseline.tsv` (or records the baseline with `--record`).
step_budget() (
  record=0
  case $# in
    0) ;;
    1)
      [ "$1" = --record ] || cannot "budget takes optional --record"
      record=1
      ;;
    *) cannot "budget takes optional --record" ;;
  esac
  baseline=tests/freestanding/qemu/budget-baseline.tsv
  if [ "$record" -eq 0 ] && [ ! -f "$baseline" ]; then
    cannot "no budget baseline at $baseline"
  fi
  require cargo rustup jq cc pkg-config "$arm_cc" "$arm_cxx" "$arm_readelf" qemu-system-arm
  pkg_flags=$(pkg-config --cflags --libs glib-2.0 capstone) ||
    cannot "pkg-config needs glib-2.0 and capstone"
  work=$(mktemp -d) || return 1
  trap 'rm -rf "$work"' 0
  measure_bin=$(cargo "+$toolchain" build --locked --release -p measure --message-format=json |
    jq -r 'select(.reason == "compiler-artifact" and .target.name == "measure") | .executable // empty' |
    tail -n 1)
  [ -x "$measure_bin" ] || cannot "could not locate measure executable"
  case $(uname -s) in
    Darwin)
      plugin=$work/transcript.dylib
      extra_inc=
      [ -d /opt/homebrew/include ] && extra_inc=-I/opt/homebrew/include
      cc -std=gnu11 -O2 -Wall -Wextra -Werror -dynamiclib -undefined dynamic_lookup \
        $extra_inc $pkg_flags tests/freestanding/qemu/transcript.c -o "$plugin" || return 1
      ;;
    *)
      plugin=$work/transcript.so
      cc -std=gnu11 -O2 -Wall -Wextra -Werror -shared -fPIC \
        $pkg_flags tests/freestanding/qemu/transcript.c -o "$plugin" || return 1
      ;;
  esac
  write_fixtures "$work/fixtures" || return 1
  grep -q '^static uint64_t instructions()' tests/bench/retained.cpp || {
    say "tests/bench/retained.cpp is missing instructions()"
    return 1
  }
  {
    sed -e '/^static uint64_t instructions()/,$d' \
      -e '/^#include <libproc\.h>$/d' \
      -e '/^#include <pthread\.h>$/d' \
      -e '/^#include "process_usage\.h"$/d' \
      tests/bench/retained.cpp
    cat tests/freestanding/qemu/retained_stack.inc
  } >"$work/retained.cpp" || return 1
  for abi in hard soft; do
    built=$work/$abi
    mkdir -p "$built/retained" "$built/index-kat" "$built/index-retained" || return 1
    archive=$built/libbittensor_metal.a
    build_cortex_m33 "$abi" "$archive" || return 1
    target="-mcpu=cortex-m33 -mthumb -mfpu=fpv5-sp-d16 -mfloat-abi=$abi"
    kat_objects=
    for source in $(sed -n 's|.*{CMAKE_CURRENT_LIST_DIR}/\.\./\(.*\.c\)$|tests/conformance/\1|p' \
      tests/conformance/cmake/c_api_kat.cmake) "$work/fixtures/c_fixtures.c"; do
      object=$built/$(basename "$source" .c).o
      compile "$arm_cc" "$source" "$object" $target -O2 -ffunction-sections -fdata-sections \
        -std=c11 -DBITTENSOR_METAL_STATIC -Itests/conformance -I"$work/fixtures" -Iinclude ||
        return 1
      kat_objects="$kat_objects $object"
    done
    compile "$arm_cc" tests/freestanding/qemu/start.S "$built/start.o" $target || return 1
    "$arm_cc" $target -nostartfiles --specs=rdimon.specs -Ttests/freestanding/qemu/mps2-an505.ld \
      -Wl,--gc-sections,--emit-relocs,-z,noexecstack \
      $kat_objects "$built/start.o" "$archive" -o "$built/kat_full.elf" || return 1
    retained_abi=softfp
    [ "$abi" = hard ] && retained_abi=hard
    retained_flags="-mcpu=cortex-m33 -mthumb -march=armv8-m.main+fp+dsp -mcmse -mfloat-abi=$retained_abi -O2 -ffunction-sections -fdata-sections -DBITTENSOR_METAL_STATIC -Iinclude -I$work/fixtures"
    compile "$arm_cc" "$work/fixtures/c_fixtures.c" "$built/retained/fixtures.o" \
      $retained_flags -std=c11 || return 1
    compile "$arm_cxx" "$work/retained.cpp" "$built/retained/retained.o" \
      $retained_flags -std=c++17 -fno-exceptions -fno-rtti || return 1
    compile "$arm_cc" tests/freestanding/qemu/start.S "$built/retained/start.o" \
      $retained_flags || return 1
    "$arm_cxx" $retained_flags -nostartfiles --specs=rdimon.specs \
      -Ttests/freestanding/qemu/mps2-an505.ld -Wl,--gc-sections,--emit-relocs,-z,noexecstack \
      "$built/retained/retained.o" "$built/retained/fixtures.o" "$built/retained/start.o" \
      "$archive" -o "$built/retained/retained.elf" || return 1
    for program in kat_full retained; do
      if [ "$program" = kat_full ]; then
        elf=$built/kat_full.elf
        index_dir=$built/index-kat
      else
        elf=$built/retained/retained.elf
        index_dir=$built/index-retained
      fi
      limits=$("$measure_bin" index-elf --readelf "$arm_readelf" --elf "$elf" \
        --out-dir "$index_dir") || return 1
      stack_limit=${limits%% *}
      stack_top=${limits#* }
      transcript=$built/$program.transcript
      plugin_args="file=$plugin,symbols=$index_dir/symbols.tsv,callsites=$index_dir/callsites.tsv,output=$transcript,stack-limit=$stack_limit,stack-top=$stack_top"
      qemu-system-arm -M mps2-an505 -nographic -no-reboot \
        -semihosting-config enable=on,target=native \
        -kernel "$elf" -plugin "$plugin_args" >"$built/$program.qemu.log" 2>&1 || {
        cat "$built/$program.qemu.log" >&2
        say "qemu failed for $abi/$program"
        return 1
      }
    done
  done
  "$measure_bin" summarize-budget \
    --entry "hard/kat_full=$work/hard/kat_full.transcript" \
    --entry "hard/retained=$work/hard/retained.transcript" \
    --entry "soft/kat_full=$work/soft/kat_full.transcript" \
    --entry "soft/retained=$work/soft/retained.transcript" >"$work/candidate.tsv" || return 1
  if [ "$record" -eq 1 ]; then
    cp "$work/candidate.tsv" "$baseline" || return 1
    say "recorded $baseline"
    return 0
  fi
  "$measure_bin" check-budget --baseline "$baseline" --candidate "$work/candidate.tsv"
)

# bench [case...]: runs the host Rust benchmark suite.
step_bench() {
  require cargo rustup
  cargo "+$toolchain" run --locked --release -q -p bench -- "$@"
}

# bench-compare [runner args...]: runs the Rust comparison harness.
step_bench_compare() (
  require cargo rustup jq
  work=$(mktemp -d) || return 1
  trap 'rm -rf "$work"' 0
  build_archive "$(host_triple)" "$work/liblink_root.a" || return 1
  cargo "+$toolchain" build --locked --release -p bench >/dev/null || return 1
  bench_bin=$(cargo "+$toolchain" build --locked --release -p bench --message-format=json |
    jq -r 'select(.reason == "compiler-artifact" and .target.name == "bench") | .executable // empty' |
    tail -n 1)
  [ -x "$bench_bin" ] || cannot "could not locate bench executable"
  cargo "+$toolchain" run --locked --release --manifest-path tests/bench/compare/runner/Cargo.toml -- \
    --metal-bench "$bench_bin" \
    --metal-library "$work/liblink_root.a" \
    --metal-source tests/bench/metal/src/main.rs \
    --metal-manifest Cargo.toml "$@"
)

# runtime-golden: the generated interface of the pinned metadata, written by `runtime_compile`
# into a scratch directory, its Rust formatted by the pinned rustfmt with the carried
# `rustfmt.toml`, then compared byte for byte with the golden under tests/runtime/golden/subtensor/:
# the C header and the packages `interface/`, `c/` and `link_root/`.
step_runtime_golden() (
  [ $# -eq 0 ] || cannot "runtime-golden takes no argument"
  require cargo rustup diff
  work=$(mktemp -d) || return 1
  trap 'rm -rf "$work"' 0
  trap 'rm -rf "$work"; exit 130' INT
  trap 'rm -rf "$work"; exit 143' TERM
  cargo "+$toolchain" run --locked -q -p runtime_compile -- metadata/subtensor.scale "$work" &&
    rustup run "$toolchain" rustfmt --edition 2024 --config-path rustfmt.toml \
      "$work/interface/src/lib.rs" "$work/c/src/lib.rs" "$work/link_root/src/lib.rs" &&
    diff -r -q "$work" tests/runtime/golden/subtensor || {
    say "the generated interface differs from its golden"
    return 1
  }
)

# c-fixtures [directory]: writes `c_fixtures.h` and `c_fixtures.c` into the directory, or into
# a scratch directory removed afterwards.
step_c_fixtures() (
  [ $# -le 1 ] || cannot "c-fixtures takes at most one directory"
  require cargo rustup
  if [ $# -eq 1 ]; then
    write_fixtures "$1"
    return
  fi
  work=$(mktemp -d) || return 1
  trap 'rm -rf "$work"' 0
  trap 'rm -rf "$work"; exit 130' INT
  trap 'rm -rf "$work"; exit 143' TERM
  write_fixtures "$work"
)

# c-consumer-smoke [fixtures]: the CMake consumers of `tests/conformance/cmake` against the
# static and the shared library of an installed prefix, and a pkg-config consumer, built and
# run; on macOS, then the same in the x86-64 Linux machine. The fixtures are written to a scratch
# directory, unless a directory of them is named.
step_c_consumer_smoke() (
  [ $# -le 1 ] || cannot "c-consumer-smoke takes at most one fixtures directory"
  require cargo rustup jq cc c++ cmake ctest pkg-config
  work=$(scratch_dir) || return 1
  trap 'rm -rf "$work"' 0
  trap 'rm -rf "$work"; exit 130' INT
  trap 'rm -rf "$work"; exit 143' TERM
  fixtures=${1:-$work/fixtures}
  [ $# -eq 1 ] || write_fixtures "$fixtures" || return 1
  install_tree "$work/prefix" || return 1
  build=$work/cmake
  cmake -S tests/conformance/cmake -B "$build" -DBITTENSOR_METAL_C_FIXTURES="$fixtures" \
    -DCMAKE_PREFIX_PATH="$work/prefix" -DBITTENSOR_METAL_REQUIRED_VERSION="$version" \
    >"$work/configure.log" 2>&1 || {
    cat "$work/configure.log" >&2
    return 1
  }
  cmake --build "$build" >"$work/build.log" 2>&1 || {
    cat "$work/build.log" >&2
    return 1
  }
  ctest --test-dir "$build" -C Release --output-on-failure --no-tests=error || return 1
  compile cc tests/conformance/c_consumer.c "$work/c_consumer.o" -std=c11 $c_warnings \
    $(PKG_CONFIG_PATH="$work/prefix/lib/pkgconfig" pkg-config --cflags bittensor-metal) ||
    return 1
  cc "$work/c_consumer.o" \
    $(PKG_CONFIG_PATH="$work/prefix/lib/pkgconfig" pkg-config --libs bittensor-metal) \
    -o "$work/pkg-config-consumer" || return 1
  DYLD_LIBRARY_PATH=$work/prefix/lib LD_LIBRARY_PATH=$work/prefix/lib \
    "$work/pkg-config-consumer" || return 1
  if [ "$(uname -s)" = Darwin ]; then
    require orb
    say "c-consumer-smoke in the x86-64 Linux machine"
    orb run -m ubuntu-x86 sh tools/verify.sh c-consumer-smoke "$fixtures" || return 1
  fi
)

# c-consumer-qemu: the C KATs built with GNU Arm against each Cortex-M33 archive of an
# installed prefix and run on the mps2-an505 machine of QEMU.
step_c_consumer_qemu() (
  [ $# -eq 0 ] || cannot "c-consumer-qemu takes no argument"
  require cargo rustup jq cmake ctest "$arm_cc" qemu-system-arm
  work=$(mktemp -d) || return 1
  trap 'rm -rf "$work"' 0
  trap 'rm -rf "$work"; exit 130' INT
  trap 'rm -rf "$work"; exit 143' TERM
  write_fixtures "$work/fixtures" || return 1
  install_tree "$work/prefix" || return 1
  for abi in soft hard; do
    build=$work/qemu-$abi
    cmake -S tests/freestanding/qemu -B "$build" \
      -DCMAKE_TOOLCHAIN_FILE="$root/tests/freestanding/qemu/toolchain.cmake" \
      -DCMAKE_C_COMPILER="$arm_cc" \
      -DCMAKE_ASM_COMPILER="$arm_cc" \
      -DBITTENSOR_METAL_FLOAT_ABI="$abi" -DBITTENSOR_METAL_QEMU=qemu-system-arm \
      -DBittensorMetal_DIR="$work/prefix/lib-cortex-m33-$abi-float/cmake/BittensorMetal" \
      -DBITTENSOR_METAL_REQUIRED_VERSION="$version" \
      -DBITTENSOR_METAL_C_FIXTURES="$work/fixtures" >"$work/configure-$abi.log" 2>&1 || {
      cat "$work/configure-$abi.log" >&2
      return 1
    }
    cmake --build "$build" --target c_api_kat >"$work/build-$abi.log" 2>&1 || {
      cat "$work/build-$abi.log" >&2
      return 1
    }
    ctest --test-dir "$build" --output-on-failure --no-tests=error || return 1
  done
)

# freestanding-matrix: the static library compiles for both Cortex-M33 ABIs, both RISC-V
# triples, x86-64 (baseline and v3) and big-endian s390x.
step_freestanding_matrix() (
  [ $# -eq 0 ] || cannot "freestanding-matrix takes no argument"
  require cargo rustup jq
  work=$(mktemp -d) || return 1
  trap 'rm -rf "$work"' 0
  build_matrix "$work"
)

build_matrix() {
  build_cortex_m33 soft "$1/cortex-m33-soft.a" || return 1
  build_cortex_m33 hard "$1/cortex-m33-hard.a" || return 1
  build_archive riscv32imac-unknown-none-elf "$1/riscv32.a" || return 1
  build_archive riscv64gc-unknown-none-elf "$1/riscv64.a" || return 1
  build_archive x86_64-unknown-linux-musl "$1/x86_64.a" || return 1
  build_archive x86_64-unknown-linux-musl "$1/x86_64-v3.a" -C target-cpu=x86-64-v3 ||
    return 1
  build_archive s390x-unknown-linux-gnu "$1/s390x.a"
}

# freestanding-link: a C program that takes the address of every export the header declares
# links with no undefined symbol: with GNU Arm and the whole archive for
# both Cortex-M33 ABIs, and with `rust-lld` for both RISC-V triples. A panic path left in the
# library fails the link (the panic proof). Each linked Cortex-M33 ELF also passes
# `measure check-wipe-stack`, verifying every `timing::wipe_stack` call site's depth and MSP
# headroom. The RISC-V links pull only the objects the exports need: Rust's rv64
# `compiler_builtins` holds soft-float compiler-rt objects that no export calls and that a
# double-float link refuses (S27).
step_freestanding_link() (
  [ $# -eq 0 ] || cannot "freestanding-link takes no argument"
  require cargo rustup jq "$arm_cc" "$arm_objdump"
  riscv_cc=$(llvm_clang) || return 2
  measure_bin=$(cargo "+$toolchain" build --locked --release -p measure --message-format=json |
    jq -r 'select(.reason == "compiler-artifact" and .target.name == "measure") | .executable // empty' |
    tail -n 1)
  [ -x "$measure_bin" ] || cannot "could not locate measure executable"
  work=$(mktemp -d) || return 1
  trap 'rm -rf "$work"' 0
  trap 'rm -rf "$work"; exit 130' INT
  trap 'rm -rf "$work"; exit 143' TERM
  {
    printf '#include <stdint.h>\n#include "bittensor_metal.h"\n'
    printf 'volatile uintptr_t link_probe_sink;\nvoid _start(void);\n'
    printf 'void _start(void) {\n  uintptr_t symbols = 0;\n'
    header_exports | while read -r name; do
      printf '  symbols ^= (uintptr_t)&%s;\n' "$name"
    done
    printf '  link_probe_sink = symbols;\n  for (;;) {\n  }\n}\n'
  } >"$work/probe.c"
  say "the probe takes $(grep -c 'symbols ^=' "$work/probe.c") exports"
  for abi in soft hard; do
    build_cortex_m33 "$abi" "$work/cortex-m33-$abi.a" || return 1
    arm="-mcpu=cortex-m33 -mthumb -mfloat-abi=$abi -mfpu=fpv5-sp-d16"
    compile "$arm_cc" "$work/probe.c" "$work/probe-$abi.o" $arm -std=c11 -ffreestanding -O0 \
      -Iinclude || return 1
    "$arm_cc" $arm -nostartfiles -Wl,--no-undefined -Wl,-e,_start "$work/probe-$abi.o" \
      -Wl,--whole-archive "$work/cortex-m33-$abi.a" -Wl,--no-whole-archive \
      -o "$work/cortex-m33-$abi.elf" || return 1
    "$measure_bin" check-wipe-stack --objdump "$arm_objdump" \
      --elf "$work/cortex-m33-$abi.elf" || return 1
  done
  for width in 32 64; do
    if [ "$width" = 32 ]; then
      triple=riscv32imac-unknown-none-elf
      target='--target=riscv32-unknown-elf -march=rv32imac -mabi=ilp32'
    else
      triple=riscv64gc-unknown-none-elf
      target='--target=riscv64-unknown-elf -march=rv64gc -mabi=lp64d -mcmodel=medany'
    fi
    build_archive "$triple" "$work/riscv$width.a" || return 1
    compile "$riscv_cc" "$work/probe.c" "$work/probe-riscv$width.o" $target -std=c11 \
      -ffreestanding -O0 -Iinclude || return 1
    "$(llvm_tool rust-lld)" -flavor gnu --no-undefined -e _start "$work/probe-riscv$width.o" \
      "$work/riscv$width.a" -o "$work/riscv$width.elf" || return 1
  done
)

# release-artifacts [--prefix <directory>]: installs the header, the license, the hosted static
# and shared libraries, both Cortex-M33 static libraries and their CMake and pkg-config files
# under the prefix, or under a scratch prefix removed afterwards.
step_release_artifacts() (
  case $# in
    0)
      work=$(mktemp -d) || return 1
      trap 'rm -rf "$work"' 0
      trap 'rm -rf "$work"; exit 130' INT
      trap 'rm -rf "$work"; exit 143' TERM
      install_tree "$work"
      ;;
    2)
      [ "$1" = --prefix ] || cannot "release-artifacts takes --prefix <directory>"
      install_tree "$2"
      ;;
    *) cannot "release-artifacts takes --prefix <directory>" ;;
  esac
)

# source-package [--output <archive>]: builds the deterministic ustar archive of every
# tracked file plus the vendored dependencies of Cargo.lock. Without --output, builds two
# archives independently and checks that they are byte-identical.
step_source_package() (
  require cargo rustup git cmp
  work=$(mktemp -d) || return 1
  trap 'rm -rf "$work"' 0
  cargo "+$toolchain" vendor --locked --versioned-dirs "$work/vendor" >/dev/null || return 1
  case $# in
    0)
      cargo "+$toolchain" run --locked --release -q -p source_package -- \
        --root "$root" \
        --vendor "$work/vendor" \
        --prefix "bittensor-metal-$version" \
        --output "$work/a.tar" || return 1
      cargo "+$toolchain" run --locked --release -q -p source_package -- \
        --root "$root" \
        --vendor "$work/vendor" \
        --prefix "bittensor-metal-$version" \
        --output "$work/b.tar" || return 1
      cmp -s "$work/a.tar" "$work/b.tar" || {
        say "source-package output is not reproducible"
        return 1
      }
      ;;
    2)
      [ "$1" = --output ] || cannot "source-package takes optional --output <archive>"
      cargo "+$toolchain" run --locked --release -q -p source_package -- \
        --root "$root" \
        --vendor "$work/vendor" \
        --prefix "bittensor-metal-$version" \
        --output "$2"
      ;;
    *) cannot "source-package takes optional --output <archive>" ;;
  esac
)

is_step() {
  for name in $steps $pico_steps; do
    [ "$name" = "$1" ] && return 0
  done
  return 1
}

run() {
  step=$1
  shift
  say "step $step"
  "step_$(printf '%s' "$step" | tr - _)" "$@"
  status=$?
  [ "$status" -eq 0 ] && return 0
  [ "$status" -eq 2 ] && exit 2
  say "step $step failed"
  exit 1
}

if [ $# -eq 0 ]; then
  for step in $steps; do
    run "$step"
  done
  exit 0
fi

is_step "$1" || cannot "unknown step: $1"
current=$1
shift
arguments=
for word in "$@"; do
  if is_step "$word"; then
    run "$current" $arguments
    current=$word
    arguments=
  else
    arguments="$arguments $word"
  fi
done
run "$current" $arguments
