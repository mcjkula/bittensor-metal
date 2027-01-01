//! Child-trie and multi-key `LayoutV1` storage read proof exports.
//!
//! Link-isolated from single-key `bt_metadata_storage_proof_verify` so callers using only single
//! main-trie proofs pay zero code size for child-trie or indexed multi-key verification.

use core::ptr::{self, NonNull};

use bittensor_metadata::trie::{self, IndexError, Lookup, ProofIndex, node, verify};

use crate::admission;
use crate::metadata::storage::{self, LentNodes};
use crate::range::{Extent, Separated};
use crate::slice::{self, OptionalSliceMutSlice, Scratch, Slice, SliceSlice, UnalignedElements};
use crate::status::Status;

/// Writes the workspace bytes needed to index `node_count` proof nodes for multi-key verification.
///
/// # Safety
///
/// `out_len`, when not null and aligned, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_metadata_proof_index_workspace_len(
    node_count: usize,
    out_len: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { proof_index_workspace_len(node_count, out_len) })
}

/// Resolves the 32-byte root of default child trie `child_storage_key` from `proof_nodes` against
/// `*state_root`.
///
/// Returns `BT_STATUS_METADATA_STORAGE_ABSENT` when the child trie is absent, leaving
/// `out_child_root` unchanged.
///
/// # Safety
///
/// `state_root`, when not null, is readable; `child_storage_key`, `proof_nodes`, and every node
/// lend readable bytes; `out_child_root`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_metadata_child_storage_root_verify(
    state_root: Option<NonNull<[u8; node::HASH_BYTES]>>,
    child_storage_key: Slice,
    proof_nodes: SliceSlice,
    out_child_root: Option<NonNull<[u8; node::HASH_BYTES]>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        child_storage_root_verify(state_root, child_storage_key, proof_nodes, out_child_root)
    })
}

/// Verifies `key` inside default child trie `child_storage_key` from `proof_nodes` against
/// `*state_root` and lends the authenticated value inside `proof_nodes` in `out_value`.
///
/// Returns `BT_STATUS_METADATA_STORAGE_ABSENT` when either the child trie or `key` is absent.
///
/// # Safety
///
/// `state_root`, when not null, is readable; `child_storage_key`, `key`, `proof_nodes`, and every
/// node lend readable bytes; `out_value`, when not null and aligned, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_metadata_child_storage_proof_verify(
    state_root: Option<NonNull<[u8; node::HASH_BYTES]>>,
    child_storage_key: Slice,
    key: Slice,
    proof_nodes: SliceSlice,
    out_value: Option<NonNull<Slice>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        child_storage_proof_verify(state_root, child_storage_key, key, proof_nodes, out_value)
    })
}

/// Verifies every key in `keys` against `*state_root` using one `ProofIndex` built in `workspace`,
/// writing each present/absent result into `out_values` only after all keys succeed.
///
/// # Safety
///
/// `state_root`, `keys`, `proof_nodes`, and every nested slice lend readable bytes; `workspace`
/// and `out_values` describe disjoint writable caller memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_metadata_storage_proof_verify_many(
    state_root: Option<NonNull<[u8; node::HASH_BYTES]>>,
    keys: SliceSlice,
    proof_nodes: SliceSlice,
    workspace: Scratch,
    out_values: OptionalSliceMutSlice,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        storage_proof_verify_many(state_root, keys, proof_nodes, workspace, out_values)
    })
}

/// Resolves default child trie `child_storage_key` once against `*state_root` using `workspace`
/// and verifies every key in `keys` into `out_values`.
///
/// Returns `BT_STATUS_METADATA_STORAGE_ABSENT` when the child trie itself is absent, leaving
/// `out_values` untouched.
///
/// # Safety
///
/// `state_root`, `child_storage_key`, `keys`, `proof_nodes`, and every nested slice lend readable
/// bytes; `workspace` and `out_values` describe disjoint writable caller memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_metadata_child_storage_proof_verify_many(
    state_root: Option<NonNull<[u8; node::HASH_BYTES]>>,
    child_storage_key: Slice,
    keys: SliceSlice,
    proof_nodes: SliceSlice,
    workspace: Scratch,
    out_values: OptionalSliceMutSlice,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        child_storage_proof_verify_many(
            state_root,
            child_storage_key,
            keys,
            proof_nodes,
            workspace,
            out_values,
        )
    })
}

/// [`bt_metadata_proof_index_workspace_len`] with `?`.
///
/// # Safety
///
/// As [`bt_metadata_proof_index_workspace_len`].
unsafe fn proof_index_workspace_len(
    node_count: usize,
    out_len: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let output = slice::aligned(out_len).map_err(Status::pointer)?;
    let required = trie::index_workspace_len(node_count).ok_or(Status::InvalidArgument)?;
    // SAFETY: `output` is admitted and aligned.
    unsafe { admission::put(output, required) };
    Ok(())
}

/// Checks every nested slice extent of `nested` against already-validated `writable` extents.
///
/// # Safety
///
/// `nested` describes readable `Slice` descriptors.
unsafe fn check_nested_slices(
    writable: &[Extent],
    nested: SliceSlice,
    mut separated: Separated,
) -> Result<Separated, Status> {
    // SAFETY: caller guarantees `nested` addresses readable `Slice` entries.
    let descriptors =
        unsafe { UnalignedElements::try_new(nested.ptr, nested.len) }.map_err(Status::extent)?;
    for item in descriptors {
        separated = admission::check_one_borrowed(writable, item.extent(), separated)?;
    }
    Ok(separated)
}

/// [`bt_metadata_child_storage_root_verify`] with `?`.
///
/// # Safety
///
/// As [`bt_metadata_child_storage_root_verify`].
unsafe fn child_storage_root_verify(
    state_root: Option<NonNull<[u8; node::HASH_BYTES]>>,
    child_storage_key: Slice,
    proof_nodes: SliceSlice,
    out_child_root: Option<NonNull<[u8; node::HASH_BYTES]>>,
) -> Result<(), Status> {
    let writable = [Extent::pointee(out_child_root)];
    let lent = [Extent::pointee(state_root), child_storage_key.extent(), proof_nodes.extent()];
    let separated = admission::validate_writable(&writable)?;
    let separated = admission::check_borrowed_slices(&writable, &lent, separated)?;
    // SAFETY: `proof_nodes` extent was validated above.
    let Separated { .. } = unsafe { check_nested_slices(&writable, proof_nodes, separated) }?;
    let root = admission::admitted(state_root)?;
    let output = admission::admitted(out_child_root)?;
    // SAFETY: caller lends readable slices and key bytes.
    let slices = unsafe { storage::slices_of(proof_nodes) }?;
    // SAFETY: caller lends `child_storage_key` readable for the call.
    let child_key = unsafe { admission::input(child_storage_key) }?;
    // SAFETY: `root` is admitted with alignment 1.
    let root = unsafe { root.as_ref() };
    let nodes = LentNodes::new(slices);
    match verify::child_root(root, child_key, &nodes) {
        Ok(Some(found)) => {
            // SAFETY: `output` is admitted and separated from every input.
            unsafe { admission::put(output, found) };
            Ok(())
        }
        Ok(None) => Err(Status::MetadataStorageAbsent),
        Err(failure) => Err(storage::trie_status(failure)),
    }
}

/// [`bt_metadata_child_storage_proof_verify`] with `?`.
///
/// # Safety
///
/// As [`bt_metadata_child_storage_proof_verify`].
unsafe fn child_storage_proof_verify(
    state_root: Option<NonNull<[u8; node::HASH_BYTES]>>,
    child_storage_key: Slice,
    key: Slice,
    proof_nodes: SliceSlice,
    out_value: Option<NonNull<Slice>>,
) -> Result<(), Status> {
    let writable = [Extent::pointee(out_value)];
    let lent = [
        Extent::pointee(state_root),
        child_storage_key.extent(),
        key.extent(),
        proof_nodes.extent(),
    ];
    let separated = admission::validate_writable(&writable)?;
    let separated = admission::check_borrowed_slices(&writable, &lent, separated)?;
    // SAFETY: `proof_nodes` extent was validated above.
    let Separated { .. } = unsafe { check_nested_slices(&writable, proof_nodes, separated) }?;
    let root = admission::admitted(state_root)?;
    let output = slice::aligned(out_value).map_err(Status::pointer)?;
    // SAFETY: caller lends readable slices and key bytes.
    let slices = unsafe { storage::slices_of(proof_nodes) }?;
    // SAFETY: caller lends readable child key bytes.
    let child_key = unsafe { admission::input(child_storage_key) }?;
    // SAFETY: caller lends readable key bytes.
    let key_bytes = unsafe { admission::input(key) }?;
    // SAFETY: `root` is admitted with alignment 1.
    let root = unsafe { root.as_ref() };
    let nodes = LentNodes::new(slices);
    match verify::child_proof_nodes(root, child_key, key_bytes, &nodes) {
        Ok(Some(value)) => {
            // SAFETY: `output` is admitted, aligned, and separated from every input.
            unsafe { admission::put(output, Slice { ptr: value.as_ptr(), len: value.len() }) };
            Ok(())
        }
        Ok(None) => Err(Status::MetadataStorageAbsent),
        Err(failure) => Err(storage::trie_status(failure)),
    }
}

/// Verifies every key in `key_slices` against `root` and `lookup` in two failure-atomic passes
/// (pass 1 validates all keys; pass 2 writes `out_values`).
///
/// # Safety
///
/// Every slice in `key_slices` lends readable bytes; `out_values` is admitted, aligned, separated,
/// and has length equal to `key_slices.len()`.
unsafe fn verify_many_atomic<'bytes, L: Lookup<'bytes>>(
    root: &[u8; node::HASH_BYTES],
    key_slices: &[Slice],
    lookup: &L,
    out_values: OptionalSliceMutSlice,
    separated: Separated,
) -> Result<(), Status> {
    for &key_slice in key_slices {
        // SAFETY: `key_slices` extents were admitted by the caller.
        let key_bytes = unsafe { admission::input(key_slice) }?;
        let _: Option<&[u8]> =
            verify::proof_nodes(root, key_bytes, lookup).map_err(storage::trie_status)?;
    }
    // SAFETY: `out_values` is admitted, aligned, separated, and all-zero is valid for
    // `OptionalSlice`; pass 1 already verified every key so writing cannot violate failure
    // atomicity.
    let out_slots = unsafe {
        admission::zeroed_mut_slice(out_values.ptr, out_values.len, key_slices.len(), separated)
    }?;
    // reason: `out_slots` was created with length `key_slices.len()`, so both sides match.
    for (slot, &key_slice) in out_slots.iter_mut().zip(key_slices) {
        // SAFETY: `key_slices` extents were admitted by the caller.
        let key_bytes = unsafe { admission::input(key_slice) }?;
        let found = verify::proof_nodes(root, key_bytes, lookup).map_err(storage::trie_status)?;
        match found {
            Some(bytes) => {
                slot.value = Slice { ptr: bytes.as_ptr(), len: bytes.len() };
                slot.present = 1;
            }
            None => {
                slot.value = Slice { ptr: ptr::null(), len: 0 };
                slot.present = 0;
            }
        }
    }
    Ok(())
}

/// Maps a [`ProofIndex::try_new`] error to a C API [`Status`].
const fn index_status(failure: IndexError) -> Status {
    match failure {
        IndexError::InsufficientWorkspace => Status::InsufficientWorkspace,
        IndexError::InvalidProofNodeLengths | IndexError::Overflow => Status::InvalidArgument,
    }
}

/// [`bt_metadata_storage_proof_verify_many`] with `?`.
///
/// # Safety
///
/// As [`bt_metadata_storage_proof_verify_many`].
unsafe fn storage_proof_verify_many(
    state_root: Option<NonNull<[u8; node::HASH_BYTES]>>,
    keys: SliceSlice,
    proof_nodes: SliceSlice,
    workspace: Scratch,
    out_values: OptionalSliceMutSlice,
) -> Result<(), Status> {
    let writable = [workspace.extent(), out_values.extent()];
    let lent = [Extent::pointee(state_root), keys.extent(), proof_nodes.extent()];
    let separated = admission::validate_writable(&writable)?;
    let separated = admission::check_borrowed_slices(&writable, &lent, separated)?;
    // SAFETY: `keys` extent was validated above.
    let separated = unsafe { check_nested_slices(&writable, keys, separated) }?;
    // SAFETY: `proof_nodes` extent was validated above.
    let separated = unsafe { check_nested_slices(&writable, proof_nodes, separated) }?;
    let root = admission::admitted(state_root)?;
    // SAFETY: caller lends readable key descriptors.
    let key_slices = unsafe { storage::slices_of(keys) }?;
    // SAFETY: caller lends readable proof node descriptors.
    let node_slices = unsafe { storage::slices_of(proof_nodes) }?;
    admission::admitted_elements(out_values.ptr.cast_const(), out_values.len)?;
    if out_values.len != key_slices.len() {
        return Err(Status::InvalidArgument);
    }
    let required = trie::index_workspace_len(node_slices.len()).ok_or(Status::InvalidArgument)?;
    if workspace.len < required {
        return Err(Status::InsufficientWorkspace);
    }
    // SAFETY: `workspace` is separated from every input and `out_values`.
    let ws_bytes = unsafe { admission::output_zeroed(workspace.bytes(), required, separated) }?;
    let nodes = LentNodes::new(node_slices);
    let index = ProofIndex::try_new(&nodes, ws_bytes).map_err(index_status)?;
    // SAFETY: `root` is admitted with alignment 1.
    let root = unsafe { root.as_ref() };
    // SAFETY: all slices and `out_values` are admitted and separated.
    unsafe { verify_many_atomic(root, key_slices, &index, out_values, separated) }
}

/// [`bt_metadata_child_storage_proof_verify_many`] with `?`.
///
/// # Safety
///
/// As [`bt_metadata_child_storage_proof_verify_many`].
unsafe fn child_storage_proof_verify_many(
    state_root: Option<NonNull<[u8; node::HASH_BYTES]>>,
    child_storage_key: Slice,
    keys: SliceSlice,
    proof_nodes: SliceSlice,
    workspace: Scratch,
    out_values: OptionalSliceMutSlice,
) -> Result<(), Status> {
    let writable = [workspace.extent(), out_values.extent()];
    let lent = [
        Extent::pointee(state_root),
        child_storage_key.extent(),
        keys.extent(),
        proof_nodes.extent(),
    ];
    let separated = admission::validate_writable(&writable)?;
    let separated = admission::check_borrowed_slices(&writable, &lent, separated)?;
    // SAFETY: `keys` extent was validated above.
    let separated = unsafe { check_nested_slices(&writable, keys, separated) }?;
    // SAFETY: `proof_nodes` extent was validated above.
    let separated = unsafe { check_nested_slices(&writable, proof_nodes, separated) }?;
    let root = admission::admitted(state_root)?;
    // SAFETY: caller lends readable child key bytes.
    let child_key = unsafe { admission::input(child_storage_key) }?;
    // SAFETY: caller lends readable key descriptors.
    let key_slices = unsafe { storage::slices_of(keys) }?;
    // SAFETY: caller lends readable proof node descriptors.
    let node_slices = unsafe { storage::slices_of(proof_nodes) }?;
    admission::admitted_elements(out_values.ptr.cast_const(), out_values.len)?;
    if out_values.len != key_slices.len() {
        return Err(Status::InvalidArgument);
    }
    let required = trie::index_workspace_len(node_slices.len()).ok_or(Status::InvalidArgument)?;
    if workspace.len < required {
        return Err(Status::InsufficientWorkspace);
    }
    // SAFETY: `workspace` is separated from every input and `out_values`.
    let ws_bytes = unsafe { admission::output_zeroed(workspace.bytes(), required, separated) }?;
    let nodes = LentNodes::new(node_slices);
    let index = ProofIndex::try_new(&nodes, ws_bytes).map_err(index_status)?;
    // SAFETY: `root` is admitted with alignment 1.
    let root = unsafe { root.as_ref() };
    let child_root = match verify::child_root(root, child_key, &index) {
        Ok(Some(found)) => found,
        Ok(None) => return Err(Status::MetadataStorageAbsent),
        Err(failure) => return Err(storage::trie_status(failure)),
    };
    // SAFETY: all slices and `out_values` are admitted and separated.
    unsafe { verify_many_atomic(&child_root, key_slices, &index, out_values, separated) }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;
    use core::mem;

    use bittensor_crypto::hash;

    use super::*;
    use crate::slice::OptionalSlice;

    fn lent(bytes: &[u8]) -> Slice {
        Slice { ptr: bytes.as_ptr(), len: bytes.len() }
    }

    fn leaf_v1(key: &[u8], value: &[u8]) -> Vec<u8> {
        let mut encoded = Vec::new();
        let nibbles = key.len() * 2;
        encoded.push(0x40 + u8::try_from(nibbles).expect("short test key"));
        encoded.extend_from_slice(key);
        encoded.push(u8::try_from(value.len() << 2).expect("short test value"));
        encoded.extend_from_slice(value);
        encoded
    }

    fn child_fixture() -> ([u8; 32], [u8; 32], Vec<u8>, Vec<u8>) {
        let child_node = leaf_v1(b"ck", b"cval");
        let mut child_root = [0_u8; 32];
        hash::blake2_256(&child_node, &mut child_root);
        let mut prefixed = Vec::new();
        prefixed.extend_from_slice(trie::DEFAULT_CHILD_STORAGE_KEY_PREFIX);
        prefixed.extend_from_slice(b"sub");
        let main_node = leaf_v1(&prefixed, &child_root);
        let mut state_root = [0_u8; 32];
        hash::blake2_256(&main_node, &mut state_root);
        (state_root, child_root, main_node, child_node)
    }

    #[test]
    #[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
    fn child_storage_root_and_single_proof_verify() {
        let (state_root, expected_child_root, main_node, child_node) = child_fixture();
        let nodes = [lent(&main_node), lent(&child_node)];
        let proof = SliceSlice { ptr: nodes.as_ptr(), len: nodes.len() };

        let mut out_root = mem::MaybeUninit::<[u8; 32]>::uninit();
        // SAFETY: disjoint buffers.
        let root_status = unsafe {
            bt_metadata_child_storage_root_verify(
                Some(NonNull::from(&state_root)),
                lent(b"sub"),
                proof,
                NonNull::new(out_root.as_mut_ptr()),
            )
        };
        assert_eq!(root_status, Status::Ok);
        // SAFETY: initialized on Ok.
        let got_root = unsafe { out_root.assume_init() };
        assert_eq!(got_root, expected_child_root);

        let mut out_val = mem::MaybeUninit::<Slice>::uninit();
        // SAFETY: disjoint buffers.
        let val_status = unsafe {
            bt_metadata_child_storage_proof_verify(
                Some(NonNull::from(&state_root)),
                lent(b"sub"),
                lent(b"ck"),
                proof,
                NonNull::new(out_val.as_mut_ptr()),
            )
        };
        assert_eq!(val_status, Status::Ok);
        // SAFETY: initialized on Ok, borrows `child_node`.
        let found = unsafe { out_val.assume_init() };
        // SAFETY: `found` points into `child_node`.
        let found_bytes = unsafe { core::slice::from_raw_parts(found.ptr, found.len) };
        assert_eq!(found_bytes, b"cval");

        // SAFETY: absent child key returns MetadataStorageAbsent.
        let absent = unsafe {
            bt_metadata_child_storage_proof_verify(
                Some(NonNull::from(&state_root)),
                lent(b"sub"),
                lent(b"missing"),
                proof,
                NonNull::new(out_val.as_mut_ptr()),
            )
        };
        assert_eq!(absent, Status::MetadataStorageAbsent);
    }

    #[test]
    #[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
    fn proof_verify_many_works_and_preserves_failure_atomicity() {
        let (state_root, _, main_node, child_node) = child_fixture();
        let nodes = [lent(&main_node), lent(&child_node)];
        let proof = SliceSlice { ptr: nodes.as_ptr(), len: nodes.len() };

        let mut ws_len = 0_usize;
        // SAFETY: valid aligned pointer.
        let len_status = unsafe {
            bt_metadata_proof_index_workspace_len(nodes.len(), Some(NonNull::from(&mut ws_len)))
        };
        assert_eq!(len_status, Status::Ok);
        let mut ws = alloc::vec![mem::MaybeUninit::<u8>::uninit(); ws_len];
        let keys = [lent(b"ck"), lent(b"missing")];
        let mut results = [
            OptionalSlice { value: Slice { ptr: ptr::null(), len: 99 }, present: 7 },
            OptionalSlice { value: Slice { ptr: ptr::null(), len: 99 }, present: 7 },
        ];
        // SAFETY: all buffers are disjoint.
        let status = unsafe {
            bt_metadata_child_storage_proof_verify_many(
                Some(NonNull::from(&state_root)),
                lent(b"sub"),
                SliceSlice { ptr: keys.as_ptr(), len: keys.len() },
                proof,
                Scratch { ptr: ws.as_mut_ptr().cast(), len: ws_len },
                OptionalSliceMutSlice { ptr: results.as_mut_ptr(), len: results.len() },
            )
        };
        assert_eq!(status, Status::Ok);
        assert_eq!(results[0].present, 1);
        // SAFETY: borrows `child_node`.
        let first_bytes =
            unsafe { core::slice::from_raw_parts(results[0].value.ptr, results[0].value.len) };
        assert_eq!(first_bytes, b"cval");
        assert_eq!(results[1].present, 0);
        assert_eq!(results[1].value.len, 0);

        let bad_root = [0xFF_u8; 32];
        let saved = results;
        // SAFETY: failure must leave `results` untouched.
        let fail = unsafe {
            bt_metadata_storage_proof_verify_many(
                Some(NonNull::from(&bad_root)),
                SliceSlice { ptr: keys.as_ptr(), len: keys.len() },
                proof,
                Scratch { ptr: ws.as_mut_ptr().cast(), len: ws_len },
                OptionalSliceMutSlice { ptr: results.as_mut_ptr(), len: results.len() },
            )
        };
        assert_eq!(fail, Status::MetadataMalformed);
        assert_eq!(results[0].present, saved[0].present);
        assert_eq!(results[0].value.len, saved[0].value.len);
        assert_eq!(results[1].present, saved[1].present);
    }
}
