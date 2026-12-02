//! The exports that read a proof value handle: the fields its proof's digest commits to, its
//! root type and encoding, and the value and type path cursors that start on it.

use core::ptr::NonNull;

use metadata::registry::TypeId;
use metadata::registry::path::Path;

use crate::admission;
use crate::metadata::cursor::{self, ProofValueWalk, TypePathCursor, TypePathWalk, ValueCursor};
use crate::metadata::handle::{self, AdmittedProofValueCursor, ProofValueCursor};
use crate::metadata::proof_transaction;
use crate::range::{Extent, Separated, SingleCheck};
use crate::slice::{self, Slice};
use crate::status::Status;

/// Writes the runtime name the proof of `value` commits to, to `out_spec_name`.
///
/// # Safety
///
/// `value`, when not null, is a handle `bittensor_metal_metadata_proof_value_init` wrote, whose
/// buffers are unchanged; `out_spec_name`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_value_spec_name(
    value: Option<NonNull<ProofValueCursor>>,
    out_spec_name: Option<NonNull<Slice>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        lend_bytes(value, out_spec_name, AdmittedProofValueCursor::spec_name)
    })
}

/// Writes the runtime version the proof of `value` commits to, to `out_spec_version`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_value_spec_name`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_value_spec_version(
    value: Option<NonNull<ProofValueCursor>>,
    output_spec_version: Option<NonNull<u32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        report(value, output_spec_version, AdmittedProofValueCursor::spec_version)
    })
}

/// Writes the SS58 address prefix the proof of `value` commits to, to `output_base58_prefix`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_value_spec_name`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_value_base58_prefix(
    value: Option<NonNull<ProofValueCursor>>,
    output_base58_prefix: Option<NonNull<u16>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        report(value, output_base58_prefix, AdmittedProofValueCursor::base58_prefix)
    })
}

/// Writes the token decimals the proof of `value` commits to, to `output_decimals`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_value_spec_name`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_value_decimals(
    value: Option<NonNull<ProofValueCursor>>,
    output_decimals: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        report(value, output_decimals, AdmittedProofValueCursor::decimals)
    })
}

/// Writes the token symbol the proof of `value` commits to, to `out_token_symbol`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_value_spec_name`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_value_token_symbol(
    value: Option<NonNull<ProofValueCursor>>,
    out_token_symbol: Option<NonNull<Slice>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        lend_bytes(value, out_token_symbol, AdmittedProofValueCursor::token_symbol)
    })
}

/// Writes the root type of `value` to `out_root_per_id`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_value_spec_name`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_value_root_per_id(
    value: Option<NonNull<ProofValueCursor>>,
    output_root_per_id: Option<NonNull<u32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { report(value, output_root_per_id, root_per_id) })
}

/// Lends the encoding of `value` in `output_encoded`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_value_spec_name`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_value_encoded(
    value: Option<NonNull<ProofValueCursor>>,
    output_encoded: Option<NonNull<Slice>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { lend(value, output_encoded, AdmittedProofValueCursor::encoded) })
}

/// Starts `out_cursor` on the encoding of `value`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_value_spec_name`], with `out_cursor` for the output.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_value_cursor_init(
    value: Option<NonNull<ProofValueCursor>>,
    out_cursor: Option<NonNull<ValueCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { cursor_init(value, out_cursor) })
}

/// Starts `out_cursor` at the first segment of the path of the root type of `value`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_value_cursor_init`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_value_root_path_cursor_init(
    value: Option<NonNull<ProofValueCursor>>,
    out_cursor: Option<NonNull<TypePathCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { type_path_init(value, None, out_cursor) })
}

/// Starts `out_cursor` at the first segment of the path of `type_id`, a type the proof of
/// `value` holds.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_value_cursor_init`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_value_type_path_cursor_type_init(
    value: Option<NonNull<ProofValueCursor>>,
    type_id: u32,
    out_cursor: Option<NonNull<TypePathCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { type_path_init(value, Some(TypeId::new(type_id)), out_cursor) })
}

/// Admits a proof value handle with the writable buffers of a call.
///
/// # Safety
///
/// `carrier`, when not null and aligned, addresses a workspace that
/// `bittensor_metal_metadata_proof_value_init` filled.
#[inline]
pub(crate) unsafe fn admitted_value<const WRITABLE: usize>(
    carrier: Option<NonNull<ProofValueCursor>>,
    writable: [Extent; WRITABLE],
) -> Result<(AdmittedProofValueCursor, Separated), Status> {
    // SAFETY: the caller's guarantee passes on.
    unsafe { admitted_value_slices(carrier, &writable) }
}

/// Admits a proof value handle with one writable extent without staging `[Extent; 1]` or
/// `[Extent; 3]` on the stack.
///
/// # Safety
///
/// As [`admitted_value`].
// reason: leaf single-output admission keeps proof value getters within the 32-36B stack and
// instruction budget on Cortex-M33.
#[inline(never)]
pub(crate) unsafe fn admitted_value_one(
    carrier: Option<NonNull<ProofValueCursor>>,
    writable: Extent,
) -> Result<(AdmittedProofValueCursor, Separated), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let bound = unsafe { handle::admit_proof_value(carrier) }?;
    let check = SingleCheck::new(writable).map_err(Status::ranges)?;
    let separated = bound.check_single(&check).map_err(Status::ranges)?.finish();
    Ok((bound, separated))
}

/// Admits a proof value handle with `writable` buffers from a slice.
///
/// # Safety
///
/// As [`admitted_value`].
// reason: one slice implementation replaces three const-generic copies (610 bytes of
// Cortex-M33 PR1 link code).
#[inline(never)]
pub(crate) unsafe fn admitted_value_slices(
    carrier: Option<NonNull<ProofValueCursor>>,
    writable: &[Extent],
) -> Result<(AdmittedProofValueCursor, Separated), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let bound = unsafe { handle::admit_proof_value(carrier) }?;
    let separated = match writable {
        [first, second] => SingleCheck::new(*first)
            .and_then(|check| check.without(*second))
            .map(SingleCheck::finish)
            .map_err(Status::ranges)?,
        _ => admission::validate_writable(writable)?,
    };
    let separated = bound.separate_retained(writable, separated)?;
    Ok((bound, separated))
}

/// Returns the root type id of an admitted proof value.
const fn root_per_id(bound: &AdmittedProofValueCursor) -> u32 {
    bound.root_type_id().get()
}

/// Writes what `field` reads from an admitted proof value to an out-parameter whose admission
/// failures map to invalid argument.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_value_spec_name`].
unsafe fn report<T, F: FnOnce(&AdmittedProofValueCursor) -> T>(
    carrier: Option<NonNull<ProofValueCursor>>,
    output: Option<NonNull<T>>,
    field: F,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (bound, _) = unsafe { admitted_value_one(carrier, Extent::pointee(output)) }?;
    let output = admission::admitted(output)?;
    let read = field(&bound);
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(output, read) };
    Ok(())
}

/// Lends what `field` reads from an admitted proof value in a slice out-parameter.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_value_spec_name`].
unsafe fn lend<F: FnOnce(&AdmittedProofValueCursor) -> Slice>(
    carrier: Option<NonNull<ProofValueCursor>>,
    output: Option<NonNull<Slice>>,
    field: F,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (bound, _) = unsafe { admitted_value_one(carrier, Extent::pointee(output)) }?;
    let output = slice::aligned(output).map_err(Status::pointer)?;
    let lent = field(&bound);
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(output, lent) };
    Ok(())
}

/// Lends the proof bytes `field` reads from an admitted proof value in a slice out-parameter.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_value_spec_name`].
unsafe fn lend_bytes<'call>(
    carrier: Option<NonNull<ProofValueCursor>>,
    output: Option<NonNull<Slice>>,
    field: unsafe fn(&AdmittedProofValueCursor) -> Result<&'call [u8], Status>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (bound, _) = unsafe { admitted_value_one(carrier, Extent::pointee(output)) }?;
    let output = slice::aligned(output).map_err(Status::pointer)?;
    // SAFETY: the handle is admitted and its envelope stays as init left it.
    let bytes = unsafe { field(&bound) }?;
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(output, lent(bytes)) };
    Ok(())
}

/// Starts a value cursor on a proof value.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_value_cursor_init`].
unsafe fn cursor_init(
    carrier: Option<NonNull<ProofValueCursor>>,
    output: Option<NonNull<ValueCursor>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (bound, _) = unsafe { admitted_value_one(carrier, Extent::pointee(output)) }?;
    let output = slice::aligned(output).map_err(Status::pointer)?;
    // SAFETY: the handle is admitted and its value stays as init left it.
    let encoded = unsafe { admission::input(bound.encoded()) }?;
    // SAFETY: `aligned` checked the carrier's alignment, which the state's does not exceed, and
    // its extent, which holds the state; the caller guarantees it is writable.
    unsafe { ProofValueWalk::write_start(output, bound.address(), encoded, bound.root_type_id()) };
    Ok(())
}

/// Starts a type path walk over `type_id`, or the root type when `None`, of a proof value.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_value_type_path_cursor_type_init`].
unsafe fn type_path_init(
    carrier: Option<NonNull<ProofValueCursor>>,
    type_id: Option<TypeId>,
    output: Option<NonNull<TypePathCursor>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (bound, _) = unsafe { admitted_value_one(carrier, Extent::pointee(output)) }?;
    let selected = match type_id {
        Some(selected) => selected,
        None => bound.root_type_id(),
    };
    // SAFETY: the handle is admitted and its buffers stay as init left them.
    let leaf_view = unsafe { bound.leaf_view() }?;
    let _: Path<'_> = leaf_view.path(selected).map_err(proof_transaction::proof_path_status)?;
    let output = slice::aligned(output).map_err(Status::pointer)?;
    let walk = TypePathWalk::new(bound.address(), cursor::PROOF_VALUE_TYPE_PATH_TAG, selected);
    // SAFETY: `aligned` checked the carrier's alignment and extent; the caller guarantees it is
    // writable and separated from every buffer.
    unsafe {
        output.write_bytes(0, 1);
    }
    // SAFETY: `TypePathCursor` holds `TypePathWalk` at alignment 8 and `out` is aligned and
    // writable.
    unsafe {
        output.cast::<TypePathWalk>().write(walk);
    }
    Ok(())
}

/// The slice that lends `bytes` to the caller.
const fn lent(bytes: &[u8]) -> Slice {
    Slice { ptr: bytes.as_ptr(), len: bytes.len() }
}

#[cfg(test)]
mod tests {
    extern crate alloc;
    extern crate std;

    use alloc::vec::Vec;
    use core::ptr;
    use std::sync;

    use vectors::metadata_proof;

    use super::*;
    use crate::metadata::node::CursorNode;
    use crate::metadata::tests::{self, Carrier, Opened, Proven};
    use crate::metadata::{open, path, value};

    /// The root type of the call the current vector proves.
    const ROOT: u32 = 47;

    /// The path of that root type.
    const ROOT_PATH: [&[u8]; 2] = [b"node_subtensor_runtime", b"RuntimeCall"];

    /// `BITTENSOR_METAL_FALSE`.
    const FALSE: u8 = 0;

    /// Offset of the handle address in a proof value cursor, after the two words of the tag.
    const VALUE_OWNER: usize = 2 * size_of::<u32>();

    /// Offset of the value's address in a proof value cursor, after the handle address.
    const VALUE_SOURCE: usize = VALUE_OWNER + size_of::<usize>();

    /// The envelope of the current vector's call and the call, generated once per process.
    #[expect(
        clippy::disallowed_types,
        reason = "made once per test process and only read; its handles stay at its address"
    )]
    static CALL_PROOF: sync::OnceLock<(Vec<u8>, Vec<u8>)> = sync::OnceLock::new();

    /// The current vector's call proved as a value of the pinned metadata's call type, opened
    /// once per process.
    #[expect(
        clippy::disallowed_types,
        reason = "made once per test process and only read; its handles stay at its address"
    )]
    static PROVEN: sync::OnceLock<Proven> = sync::OnceLock::new();

    /// The envelope of the current vector's call, proved as a value of the pinned metadata's
    /// call type, and the call.
    fn call_proof() -> (Vec<u8>, Vec<u8>) {
        CALL_PROOF.get_or_init(generated_call_proof).clone()
    }

    /// The envelope of the current vector's call and the call, as [`call_proof`] lends them.
    fn generated_call_proof() -> (Vec<u8>, Vec<u8>) {
        let opened = Opened::pinned();
        let row = metadata_proof::CURRENT.rows().next().unwrap();
        let cell = row.get("call").unwrap();
        let mut call = alloc::vec![0_u8; cell.byte_len()];
        cell.parse_bytes_into(&mut call).unwrap();
        (tests::envelope_of(opened, opened.metadata().call_ty(), &call), call)
    }

    /// The current vector's call proved as a value of the pinned metadata's call type, in a
    /// handle of its own.
    fn fresh_proven() -> Proven {
        let (envelope, call) = call_proof();
        let (status, _, value) = Proven::open(envelope, call);
        assert_eq!(status, Status::Ok);
        value
    }

    /// The pinned metadata and the shared proof value of the current vector's call, for a test
    /// that only reads them.
    fn proven() -> (&'static Opened, &'static Proven) {
        (Opened::pinned(), PROVEN.get_or_init(fresh_proven))
    }

    /// Reads one `T` of `value` through `read` into an output that starts as `initial`.
    fn read<T>(
        value: &Proven,
        initial: T,
        export: unsafe extern "C" fn(
            Option<NonNull<ProofValueCursor>>,
            Option<NonNull<T>>,
        ) -> Status,
    ) -> (Status, T) {
        let mut output = initial;
        // SAFETY: the handle is one init wrote; the output is valid for a write.
        let status = unsafe { export(value.handle(), Some(NonNull::from(&mut output))) };
        (status, output)
    }

    /// The bytes a slice lends.
    fn bytes_of(lent: Slice) -> &'static [u8] {
        // SAFETY: every slice a test reads lends bytes a fixture of the test owns.
        unsafe { admission::input(lent) }.unwrap()
    }

    /// Reads every segment of the path `cursor` walks.
    fn segments(cursor: &mut Carrier) -> Vec<&'static [u8]> {
        let mut found = Vec::new();
        loop {
            let mut segment = Slice { ptr: ptr::null(), len: 0 };
            let mut has_value = FALSE;
            // SAFETY: every buffer outlives the call; the cursor is one an init wrote.
            let status = unsafe {
                path::bittensor_metal_metadata_type_path_cursor_next(
                    cursor.as_ptr(),
                    Some(NonNull::from(&mut segment)),
                    Some(NonNull::from(&mut has_value)),
                )
            };
            assert_eq!(status, Status::Ok);
            if has_value == FALSE {
                return found;
            }
            found.push(bytes_of(segment));
        }
    }

    /// Takes one value cursor step into `node` and `has_value`.
    fn next(cursor: &mut Carrier, node: &mut CursorNode, has_value: &mut u8) -> Status {
        // SAFETY: every buffer outlives the call; the cursor is tested as given.
        unsafe {
            value::bittensor_metal_metadata_value_cursor_next(
                cursor.as_ptr(),
                Some(NonNull::from(node)),
                Some(NonNull::from(has_value)),
            )
        }
    }

    /// Starts a value cursor on `value`.
    fn cursor_of(value: &Proven) -> (Status, Carrier) {
        let mut cursor = Carrier::of::<ValueCursor>(tests::MARKER);
        // SAFETY: the handle is tested as given; the output is valid for a write.
        let status = unsafe {
            bittensor_metal_metadata_proof_value_cursor_init(value.handle(), cursor.as_ptr())
        };
        (status, cursor)
    }

    /// Starts a type path cursor on `type_id` of `value`.
    fn path_init(value: &Proven, type_id: u32, cursor: &mut Carrier) -> Status {
        // SAFETY: every buffer outlives the call; the handle is one init wrote.
        unsafe {
            bittensor_metal_metadata_proof_value_type_path_cursor_type_init(
                value.handle(),
                type_id,
                cursor.as_ptr(),
            )
        }
    }

    #[test]
    fn a_proof_value_reports_its_root_identity_and_bytes() {
        let (opened, value) = proven();
        let metadata = opened.metadata();
        let empty = Slice { ptr: ptr::null(), len: 0 };
        let (status, name) = read(value, empty, bittensor_metal_metadata_proof_value_spec_name);
        assert_eq!((status, bytes_of(name)), (Status::Ok, metadata.spec_name()));
        let version = read(value, 0, bittensor_metal_metadata_proof_value_spec_version);
        assert_eq!(version, (Status::Ok, metadata.spec_version()));
        let prefix = read(value, 0, bittensor_metal_metadata_proof_value_base58_prefix);
        assert_eq!(prefix, (Status::Ok, metadata.ss58_prefix()));
        let decimals = read(value, 0, bittensor_metal_metadata_proof_value_decimals);
        assert_eq!(decimals, (Status::Ok, tests::DECIMALS));
        let (symbol_status, symbol) =
            read(value, empty, bittensor_metal_metadata_proof_value_token_symbol);
        assert_eq!((symbol_status, bytes_of(symbol)), (Status::Ok, tests::TOKEN_SYMBOL));
        let root = read(value, 0, bittensor_metal_metadata_proof_value_root_per_id);
        assert_eq!(root, (Status::Ok, ROOT));
        let (encoded_status, encoded) =
            read(value, empty, bittensor_metal_metadata_proof_value_encoded);
        let expected_encoded = (Status::Ok, value.encoded().as_ptr(), value.encoded().len());
        assert_eq!((encoded_status, encoded.ptr, encoded.len), expected_encoded);
        let mut digest = [0_u8; 32];
        let row = metadata_proof::CURRENT.rows().next().unwrap();
        let expected: [u8; 32] = row.get("digest").unwrap().parse_bytes().unwrap();
        // SAFETY: the handle is one init wrote; the output is valid for a write.
        let read_digest = unsafe {
            open::bittensor_metal_metadata_proof_value_digest(
                value.handle(),
                Some(NonNull::from(&mut digest)),
            )
        };
        assert_eq!((read_digest, digest), (Status::Ok, expected));
        let mut root_path = Carrier::of::<TypePathCursor>(tests::MARKER);
        // SAFETY: as above.
        let started = unsafe {
            bittensor_metal_metadata_proof_value_root_path_cursor_init(
                value.handle(),
                root_path.as_ptr(),
            )
        };
        assert_eq!(started, Status::Ok);
        assert_eq!(segments(&mut root_path), ROOT_PATH);
        let mut missing = Carrier::of::<TypePathCursor>(tests::MARKER);
        assert_eq!(path_init(value, u32::MAX, &mut missing), Status::MetadataProofIncomplete);
        assert_eq!(missing, Carrier::of::<TypePathCursor>(tests::MARKER));
    }

    #[test]
    fn every_byte_a_proof_value_retains_rejects_an_output() {
        let (_, value) = proven();
        let sections = [
            (value.workspace_bytes().as_ptr(), value.workspace_bytes().len()),
            (value.envelope().as_ptr(), value.envelope().len()),
            (value.encoded().as_ptr(), value.encoded().len()),
        ];
        let before = (
            Vec::from(value.envelope()),
            Vec::from(value.encoded()),
            Vec::from(value.workspace_bytes()),
        );
        for (start, len) in sections {
            for index in 0..len {
                let output = NonNull::new(start.wrapping_add(index).cast_mut());
                // SAFETY: the output lies in a retained buffer; the export rejects it unwritten.
                let status = unsafe {
                    bittensor_metal_metadata_proof_value_decimals(value.handle(), output)
                };
                assert_eq!(status, Status::OverlappingRanges);
            }
        }
        let after = (
            Vec::from(value.envelope()),
            Vec::from(value.encoded()),
            Vec::from(value.workspace_bytes()),
        );
        assert_eq!(after, before);
    }

    #[test]
    fn copies_of_a_proof_value_cursor_walk_the_same_nodes_with_their_paths() {
        let (_, value) = proven();
        let (status, mut cursor) = cursor_of(value);
        assert_eq!(status, Status::Ok);
        let mut copy = cursor.clone();
        let mut count = 0_usize;
        loop {
            let (mut node, mut has_value) = (CursorNode::ZERO, FALSE);
            let (mut copied, mut copied_has_value) = (CursorNode::ZERO, FALSE);
            assert_eq!(next(&mut cursor, &mut node, &mut has_value), Status::Ok);
            assert_eq!(next(&mut copy, &mut copied, &mut copied_has_value), Status::Ok);
            assert_eq!(has_value, copied_has_value);
            if has_value == FALSE {
                break;
            }
            assert_eq!((node.type_id, node.depth), (copied.type_id, copied.depth));
            assert_eq!(
                (node.value.kind, node.value.child_count),
                (copied.value.kind, copied.value.child_count)
            );
            assert_eq!(
                (node.encoded.ptr, node.encoded.len),
                (copied.encoded.ptr, copied.encoded.len)
            );
            let mut path = Carrier::of::<TypePathCursor>(0);
            assert_eq!(path_init(value, node.type_id, &mut path), Status::Ok);
            let _: Vec<&[u8]> = segments(&mut path);
            count += 1;
        }
        assert_ne!(count, 0);
    }

    #[test]
    fn forged_moved_and_consumed_proof_value_cursors_are_rejected() {
        let mut value = fresh_proven();
        let mut moved = Carrier::copied(value.workspace_bytes());
        let moved_address = moved.as_ptr::<u8>().unwrap().expose_provenance().get();
        let mut digest = [tests::MARKER; 32];
        // SAFETY: the moved copy is readable; the export rejects it.
        let digest_status = unsafe {
            open::bittensor_metal_metadata_proof_value_digest(
                moved.as_ptr(),
                Some(NonNull::from(&mut digest)),
            )
        };
        assert_eq!((digest_status, digest), (Status::InvalidArgument, [tests::MARKER; 32]));
        let mut untouched = Carrier::of::<ValueCursor>(tests::MARKER);
        // SAFETY: as above.
        let moved_init = unsafe {
            bittensor_metal_metadata_proof_value_cursor_init(moved.as_ptr(), untouched.as_ptr())
        };
        assert_eq!(
            (moved_init, &untouched),
            (Status::InvalidArgument, &Carrier::of::<ValueCursor>(tests::MARKER))
        );
        let (_, cursor) = cursor_of(&value);
        let mut root_path = Carrier::of::<TypePathCursor>(0);
        // SAFETY: as above.
        let started = unsafe {
            bittensor_metal_metadata_proof_value_root_path_cursor_init(
                value.handle(),
                root_path.as_ptr(),
            )
        };
        assert_eq!(started, Status::Ok);
        let mut forgeries = Vec::new();
        for word in [0, value.address() + 1, moved_address] {
            let mut forged_path = root_path.clone();
            forged_path.put::<usize>(0, word);
            forgeries.push((forged_path, true));
            let mut forged_cursor = cursor.clone();
            forged_cursor.put::<usize>(VALUE_OWNER, word);
            forgeries.push((forged_cursor, false));
        }
        let mut forged_source = cursor.clone();
        forged_source.put::<usize>(VALUE_SOURCE, value.envelope().as_ptr().addr());
        forgeries.push((forged_source, false));
        for (forged, is_path) in forgeries {
            let mut stepped = forged.clone();
            let mut has_value = tests::MARKER;
            let status = if is_path {
                let mut segment = Slice { ptr: ptr::null(), len: 0xA5 };
                // SAFETY: every buffer outlives the call; the cursor is tested as given.
                unsafe {
                    path::bittensor_metal_metadata_type_path_cursor_next(
                        stepped.as_ptr(),
                        Some(NonNull::from(&mut segment)),
                        Some(NonNull::from(&mut has_value)),
                    )
                }
            } else {
                let mut node = CursorNode::ZERO;
                next(&mut stepped, &mut node, &mut has_value)
            };
            assert_eq!(
                (status, has_value, &stepped),
                (Status::InvalidArgument, tests::MARKER, &forged)
            );
        }
        let mut walking = cursor.clone();
        value.consume();
        let mut node = CursorNode::ZERO;
        let mut has_value = tests::MARKER;
        assert_eq!(next(&mut walking, &mut node, &mut has_value), Status::Consumed);
        assert_eq!(
            read(&value, 0, bittensor_metal_metadata_proof_value_decimals).0,
            Status::Consumed
        );
    }

    #[test]
    fn a_proof_value_rejects_a_wrong_root_an_open_closure_and_trailing_bytes() {
        let (_, value) = proven();
        let mut wrong_root = Vec::from(value.envelope());
        wrong_root[2] = 0xFD;
        wrong_root[3] = 0xFF;
        let mut open_closure = Vec::from(value.encoded());
        open_closure[1] = open_closure[1].wrapping_add(1);
        let mut trailing = Vec::from(value.encoded());
        trailing.push(0);
        let cases = [
            (wrong_root, Vec::from(value.encoded()), Status::MetadataMalformed),
            (Vec::from(value.envelope()), open_closure, Status::MetadataProofIncomplete),
            (Vec::from(value.envelope()), trailing, Status::RuntimeEncodeMismatch),
        ];
        for (envelope, encoded, expected) in cases {
            let (status, required, _) =
                Proven::open_in(envelope, encoded, value.workspace_bytes().len());
            assert_eq!((status, required), (expected, tests::UNREPORTED));
        }
    }
}
