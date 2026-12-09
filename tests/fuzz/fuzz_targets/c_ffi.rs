//! C FFI boundary over arbitrary slices, lengths, null pointers, and overlapping/disjoint ranges:
//! checks admission invariants, overlap rejection, and round-trip safety across C exports.

#![no_main]

use core::ptr::{self, NonNull};

use c::crypto::account_ids::AccountId32;
use c::crypto::ss58::{bittensor_metal_crypto_ss58_decode, bittensor_metal_crypto_ss58_encode};
use c::crypto::{
    bittensor_metal_crypto_blake2_256_hash, bittensor_metal_crypto_sha2_256_hash,
    bittensor_metal_crypto_zeroize,
};
use c::rpc::hex::{bittensor_metal_rpc_hex_decode, bittensor_metal_rpc_hex_encode};
use c::scale::{bittensor_metal_scale_compact_u64_decode, bittensor_metal_scale_compact_u64_encode};
use c::slice::{MutSlice, Slice};
use c::status::Status;
use fuzz::Input;

/// Size of the shared arena used to test arbitrary disjoint and overlapping sub-slices.
const ARENA_BYTES: usize = 256;

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let mut input = Input::new(data);
    let mut arena = [0_u8; ARENA_BYTES];
    let payload = input.slice(ARENA_BYTES);
    arena[..payload.len()].copy_from_slice(payload);

    let in_off = usize::try_from(input.value_in(0, ARENA_BYTES as u64)).unwrap_or(0);
    let in_len = usize::try_from(input.value_in(0, (ARENA_BYTES - in_off) as u64)).unwrap_or(0);
    let out_off = usize::try_from(input.value_in(0, ARENA_BYTES as u64)).unwrap_or(0);
    let out_len = usize::try_from(input.value_in(0, (ARENA_BYTES - out_off) as u64)).unwrap_or(0);
    let flags = input.value();

    let overlaps = ranges_overlap(in_off, in_len, out_off, out_len);

    // Null-with-nonzero-len must always be rejected with InvalidArgument.
    let null_nonzero = Slice { ptr: ptr::null(), len: in_len.max(1) };
    let mut written = 0_usize;
    let mut small = [0_u8; 32];
    // SAFETY: null slice with nonzero length is rejected before access; output buffers are live.
    let status = unsafe {
        bittensor_metal_rpc_hex_encode(
            null_nonzero,
            MutSlice { ptr: small.as_mut_ptr(), len: small.len() },
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!(status, Status::InvalidArgument);

    // Hex encode over fuzzed sub-slices of the shared arena (including overlaps).
    let base = arena.as_mut_ptr();
    let in_slice = if (flags & 1) != 0 && in_len == 0 {
        Slice { ptr: ptr::null(), len: 0 }
    } else {
        // SAFETY: `in_off <= ARENA_BYTES` and `in_off + in_len <= ARENA_BYTES`.
        Slice { ptr: unsafe { base.add(in_off) }, len: in_len }
    };
    let out_slice = if (flags & 2) != 0 && out_len == 0 {
        MutSlice { ptr: ptr::null_mut(), len: 0 }
    } else {
        // SAFETY: `out_off <= ARENA_BYTES` and `out_off + out_len <= ARENA_BYTES`.
        MutSlice { ptr: unsafe { base.add(out_off) }, len: out_len }
    };
    let mut hex_written = 0_usize;
    // SAFETY: pointers address live sub-ranges of `arena` or null for empty slices; overlapping
    // ranges are detected and rejected by `separate` before any read/write.
    let hex_status = unsafe {
        bittensor_metal_rpc_hex_encode(in_slice, out_slice, Some(NonNull::from(&mut hex_written)))
    };
    if overlaps {
        assert_eq!(hex_status, Status::OverlappingRanges);
    }

    // Hex decode over fuzzed sub-slices of the shared arena.
    let mut dec_written = 0_usize;
    // SAFETY: pointers address live sub-ranges of `arena` or null for empty slices.
    let dec_status = unsafe {
        bittensor_metal_rpc_hex_decode(in_slice, out_slice, Some(NonNull::from(&mut dec_written)))
    };
    if overlaps {
        assert_eq!(dec_status, Status::OverlappingRanges);
    }

    // Hash exports with arbitrary input slices and overlapping/disjoint 32-byte output.
    let mut digest = [0_u8; 32];
    // SAFETY: `in_slice` addresses live `arena` bytes and `digest` is distinct writable storage.
    let blake_status = unsafe {
        bittensor_metal_crypto_blake2_256_hash(in_slice, Some(NonNull::from(&mut digest)))
    };
    assert_eq!(blake_status, Status::Ok);
    // SAFETY: `in_slice` addresses live `arena` bytes and `digest` is distinct writable storage.
    let sha_status =
        unsafe { bittensor_metal_crypto_sha2_256_hash(in_slice, Some(NonNull::from(&mut digest))) };
    assert_eq!(sha_status, Status::Ok);

    // Compact u64 encode/decode round-trip and arbitrary decode.
    let compact_value = input.value();
    let mut compact_buf = [0_u8; 9];
    let mut compact_len = 0_usize;
    let out_cap = usize::try_from(input.value_in(0, 9)).unwrap_or(0);
    // SAFETY: `compact_buf` holds `out_cap <= 9` writable bytes; `compact_len` is distinct.
    let enc_status = unsafe {
        bittensor_metal_scale_compact_u64_encode(
            compact_value,
            MutSlice { ptr: compact_buf.as_mut_ptr(), len: out_cap },
            Some(NonNull::from(&mut compact_len)),
        )
    };
    if enc_status == Status::Ok {
        let mut decoded = 0_u64;
        let mut consumed = 0_usize;
        // SAFETY: `compact_buf[..compact_len]` is readable; out-params are distinct.
        let dec_ok = unsafe {
            bittensor_metal_scale_compact_u64_decode(
                Slice { ptr: compact_buf.as_ptr(), len: compact_len },
                Some(NonNull::from(&mut decoded)),
                Some(NonNull::from(&mut consumed)),
            )
        };
        assert_eq!(dec_ok, Status::Ok);
        assert_eq!(decoded, compact_value);
        assert_eq!(consumed, compact_len);
    }
    let mut decoded_any = 0_u64;
    let mut consumed_any = 0_usize;
    // SAFETY: `in_slice` is readable and out-params are distinct.
    let _ = unsafe {
        bittensor_metal_scale_compact_u64_decode(
            in_slice,
            Some(NonNull::from(&mut decoded_any)),
            Some(NonNull::from(&mut consumed_any)),
        )
    };

    // SS58 decode over arbitrary input and encode/decode round-trip.
    let mut account = AccountId32 { bytes: [0_u8; 32] };
    let mut prefix = 0_u16;
    // SAFETY: `in_slice` is readable; `account` and `prefix` are distinct writable storage.
    let _ = unsafe {
        bittensor_metal_crypto_ss58_decode(
            in_slice,
            Some(NonNull::from(&mut account)),
            Some(NonNull::from(&mut prefix)),
        )
    };
    let mut ss58_buf = [0_u8; 64];
    let mut ss58_len = 0_usize;
    let ss58_prefix = u16::try_from(input.value_in(0, u64::from(u16::MAX))).unwrap_or(0);
    // SAFETY: `account`, `ss58_buf`, and `ss58_len` are distinct live buffers.
    let ss58_status = unsafe {
        bittensor_metal_crypto_ss58_encode(
            Some(NonNull::from(&account)),
            ss58_prefix,
            MutSlice { ptr: ss58_buf.as_mut_ptr(), len: ss58_buf.len() },
            Some(NonNull::from(&mut ss58_len)),
        )
    };
    if ss58_status == Status::Ok {
        let mut rt_account = AccountId32 { bytes: [0_u8; 32] };
        let mut rt_prefix = 0_u16;
        // SAFETY: `ss58_buf[..ss58_len]` is readable; outputs are distinct.
        let rt_status = unsafe {
            bittensor_metal_crypto_ss58_decode(
                Slice { ptr: ss58_buf.as_ptr(), len: ss58_len },
                Some(NonNull::from(&mut rt_account)),
                Some(NonNull::from(&mut rt_prefix)),
            )
        };
        assert_eq!(rt_status, Status::Ok);
        assert_eq!(rt_account.bytes, account.bytes);
        assert_eq!(rt_prefix, ss58_prefix);
    }

    // Zeroize over fuzzed output slice.
    // SAFETY: `out_slice` addresses live `arena` bytes or null with len 0.
    let z_status = unsafe { bittensor_metal_crypto_zeroize(out_slice) };
    assert_eq!(z_status, Status::Ok);
});

/// Returns whether two non-empty ranges `[a_start, a_start + a_len)` and `[b_start, b_start + b_len)` overlap.
const fn ranges_overlap(a_start: usize, a_len: usize, b_start: usize, b_len: usize) -> bool {
    if a_len == 0 || b_len == 0 {
        return false;
    }
    a_start < b_start + b_len && b_start < a_start + a_len
}
